use std::fmt;

use crate::frost_cpu::{Cpu, ExitReason, prot};
use crate::macho::{self, MachOError};

const PAGE_SIZE: u64 = 4096;
const DEFAULT_STACK_SIZE: u64 = 1024 * 1024;
// FrostJIT reserves at least 512 GiB of guest address space. Keep the stack
// below that limit.
const STACK_TOP: u64 = 0x70_0000_0000;
const INTERPRETER_BUDGET: u64 = 1_000_000;
const DARWIN_EXIT: u64 = 1;
const DARWIN_SVC_IMMEDIATE: u16 = 0x80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode {
    Jit,
    Interpreter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunResult {
    pub exit_code: i32,
}

#[derive(Debug)]
pub enum RunError {
    MachO(MachOError),
    CpuUnavailable,
    MapFailed {
        name: String,
        address: u64,
        size: u64,
    },
    WriteFailed {
        name: String,
        address: u64,
        size: u64,
    },
    ProtectFailed {
        name: String,
        address: u64,
        size: u64,
    },
    StackMapFailed {
        address: u64,
        size: u64,
    },
    AddressOverflow {
        context: &'static str,
    },
    UnsupportedEvent {
        reason: ExitReason,
        pc: u64,
    },
    UnsupportedTrap {
        immediate: u16,
        pc: u64,
    },
    UnsupportedSyscall {
        number: u64,
        pc: u64,
    },
    MemoryFault {
        address: u64,
        pc: u64,
    },
    IllegalInstruction {
        pc: u64,
    },
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MachO(error) => error.fmt(f),
            Self::CpuUnavailable => write!(f, "could not create an ARM64 CPU"),
            Self::MapFailed {
                name,
                address,
                size,
            } => {
                write!(
                    f,
                    "could not map segment {name} at 0x{address:x} ({size} bytes)"
                )
            }
            Self::WriteFailed {
                name,
                address,
                size,
            } => {
                write!(
                    f,
                    "could not write segment {name} at 0x{address:x} ({size} bytes)"
                )
            }
            Self::ProtectFailed {
                name,
                address,
                size,
            } => {
                write!(
                    f,
                    "could not protect segment {name} at 0x{address:x} ({size} bytes)"
                )
            }
            Self::StackMapFailed { address, size } => {
                write!(f, "could not map stack at 0x{address:x} ({size} bytes)")
            }
            Self::AddressOverflow { context } => write!(f, "{context} address overflows 64 bits"),
            Self::UnsupportedEvent { reason, pc } => {
                write!(f, "unexpected CPU event {reason:?} at pc 0x{pc:x}")
            }
            Self::UnsupportedTrap { immediate, pc } => {
                write!(f, "unsupported trap #0x{immediate:x} at pc 0x{pc:x}")
            }
            Self::UnsupportedSyscall { number, pc } => {
                write!(f, "unsupported Darwin syscall {number} at pc 0x{pc:x}")
            }
            Self::MemoryFault { address, pc } => {
                write!(f, "memory fault at 0x{address:x} (pc 0x{pc:x})")
            }
            Self::IllegalInstruction { pc } => write!(f, "illegal instruction at pc 0x{pc:x}"),
        }
    }
}

impl std::error::Error for RunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::MachO(error) => Some(error),
            _ => None,
        }
    }
}

pub fn run_macho(bytes: &[u8], mode: RunMode) -> Result<RunResult, RunError> {
    let image = macho::parse(bytes).map_err(RunError::MachO)?;
    let cpu = Cpu::new().ok_or(RunError::CpuUnavailable)?;

    for segment in &image.segments {
        if segment.vmsize == 0 || segment.initprot == 0 {
            continue;
        }
        let base = segment.vmaddr & !(PAGE_SIZE - 1);
        let end = align_up(
            segment
                .vmaddr
                .checked_add(segment.vmsize)
                .ok_or(RunError::AddressOverflow { context: "segment" })?,
            PAGE_SIZE,
        )
        .ok_or(RunError::AddressOverflow { context: "segment" })?;
        let size = end - base;

        if !cpu.map(base, size, prot::READ_WRITE) {
            return Err(RunError::MapFailed {
                name: segment.name.clone(),
                address: base,
                size,
            });
        }
        if segment.filesize > 0 {
            let start = segment.fileoff as usize;
            let end = start + segment.filesize as usize;
            if !cpu.write(segment.vmaddr, &bytes[start..end]) {
                return Err(RunError::WriteFailed {
                    name: segment.name.clone(),
                    address: segment.vmaddr,
                    size: segment.filesize,
                });
            }
        }
        if !cpu.protect(base, size, segment.initprot) {
            return Err(RunError::ProtectFailed {
                name: segment.name.clone(),
                address: base,
                size,
            });
        }
    }

    let requested_stack = if image.stack_size == 0 {
        DEFAULT_STACK_SIZE
    } else {
        image.stack_size
    };
    let stack_size = align_up(requested_stack, PAGE_SIZE)
        .ok_or(RunError::AddressOverflow { context: "stack" })?;
    let stack_top = STACK_TOP & !0xf;
    let stack_base = stack_top
        .checked_sub(stack_size)
        .ok_or(RunError::AddressOverflow { context: "stack" })?;
    if !cpu.map(stack_base, stack_size, prot::READ_WRITE) {
        return Err(RunError::StackMapFailed {
            address: stack_base,
            size: stack_size,
        });
    }

    cpu.set_pc(image.entry);
    cpu.set_sp(stack_top);

    loop {
        let reason = match mode {
            RunMode::Jit => cpu.run(),
            RunMode::Interpreter => cpu.run_budget(INTERPRETER_BUDGET),
        };
        match reason {
            ExitReason::SupervisorCall => {
                let immediate = cpu.trap_immediate();
                if immediate != DARWIN_SVC_IMMEDIATE {
                    return Err(RunError::UnsupportedTrap {
                        immediate,
                        pc: cpu.pc(),
                    });
                }
                let number = cpu.x(16);
                if number == DARWIN_EXIT {
                    return Ok(RunResult {
                        exit_code: cpu.x(0) as i32,
                    });
                }
                return Err(RunError::UnsupportedSyscall {
                    number,
                    pc: cpu.pc(),
                });
            }
            ExitReason::MemoryFault => {
                return Err(RunError::MemoryFault {
                    address: cpu.fault_address(),
                    pc: cpu.pc(),
                });
            }
            ExitReason::IllegalInstruction => {
                return Err(RunError::IllegalInstruction { pc: cpu.pc() });
            }
            other => {
                return Err(RunError::UnsupportedEvent {
                    reason: other,
                    pc: cpu.pc(),
                });
            }
        }
    }
}

fn align_up(value: u64, alignment: u64) -> Option<u64> {
    let mask = alignment - 1;
    value.checked_add(mask).map(|value| value & !mask)
}
