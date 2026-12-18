use std::ffi::c_int;
use std::ptr::NonNull;

pub mod prot {
    pub const READ: u8 = 1;
    pub const WRITE: u8 = 2;
    pub const EXEC: u8 = 4;
    pub const READ_WRITE: u8 = READ | WRITE;
    pub const READ_EXEC: u8 = READ | EXEC;
    pub const READ_WRITE_EXEC: u8 = READ | WRITE | EXEC;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitReason {
    None,
    Stopped,
    BudgetExpired,
    SupervisorCall,
    Breakpoint,
    MemoryFault,
    IllegalInstruction,
    Halt,
    Unknown(i32),
}

impl ExitReason {
    fn from_raw(raw: c_int) -> Self {
        match raw {
            0 => Self::None,
            1 => Self::Stopped,
            2 => Self::BudgetExpired,
            3 => Self::SupervisorCall,
            4 => Self::Breakpoint,
            5 => Self::MemoryFault,
            6 => Self::IllegalInstruction,
            7 => Self::Halt,
            other => Self::Unknown(other),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CpuState {
    pub x: [u64; 31],
    pub sp: u64,
    pub pc: u64,
    pub nzcv: u32,
    pub v: [[u64; 2]; 32],
    pub fpcr: u32,
    pub fpsr: u32,
    pub tpidr_el0: u64,
    pub tpidrro_el0: u64,
}

#[repr(C)]
struct FrostCpu {
    _private: [u8; 0],
}

unsafe extern "C" {
    fn frost_cpu_new() -> *mut FrostCpu;
    fn frost_cpu_create_vcpu(sibling: *mut FrostCpu) -> *mut FrostCpu;
    fn frost_cpu_free(cpu: *mut FrostCpu);
    fn frost_cpu_map(cpu: *mut FrostCpu, addr: u64, size: u64, prot: u8) -> c_int;
    fn frost_cpu_unmap(cpu: *mut FrostCpu, addr: u64, size: u64) -> c_int;
    fn frost_cpu_protect(cpu: *mut FrostCpu, addr: u64, size: u64, prot: u8) -> c_int;
    fn frost_cpu_write(cpu: *mut FrostCpu, addr: u64, data: *const u8, len: usize) -> c_int;
    fn frost_cpu_read(cpu: *mut FrostCpu, addr: u64, out: *mut u8, len: usize) -> c_int;
    fn frost_cpu_invalidate(cpu: *mut FrostCpu, addr: u64, size: u64);
    fn frost_cpu_reset(cpu: *mut FrostCpu);
    fn frost_cpu_run(cpu: *mut FrostCpu) -> c_int;
    fn frost_cpu_run_budget(cpu: *mut FrostCpu, budget: u64) -> c_int;
    fn frost_cpu_step(cpu: *mut FrostCpu) -> c_int;
    fn frost_cpu_stop(cpu: *mut FrostCpu);
    fn frost_cpu_exit_reason(cpu: *const FrostCpu) -> c_int;
    fn frost_cpu_fault_address(cpu: *const FrostCpu) -> u64;
    fn frost_cpu_trap_immediate(cpu: *const FrostCpu) -> u16;
    fn frost_cpu_set_pc(cpu: *mut FrostCpu, pc: u64);
    fn frost_cpu_get_pc(cpu: *const FrostCpu) -> u64;
    fn frost_cpu_set_sp(cpu: *mut FrostCpu, sp: u64);
    fn frost_cpu_get_sp(cpu: *const FrostCpu) -> u64;
    fn frost_cpu_set_x(cpu: *mut FrostCpu, reg: u32, value: u64);
    fn frost_cpu_get_x(cpu: *const FrostCpu, reg: u32) -> u64;
    fn frost_cpu_set_nzcv(cpu: *mut FrostCpu, nzcv: u32);
    fn frost_cpu_get_nzcv(cpu: *const FrostCpu) -> u32;
    fn frost_cpu_get_state(cpu: *const FrostCpu, out: *mut CpuState);
    fn frost_cpu_set_state(cpu: *mut FrostCpu, state: *const CpuState);
}

pub struct Cpu {
    raw: NonNull<FrostCpu>,
}

impl Cpu {
    pub fn new() -> Option<Self> {
        let raw = unsafe { frost_cpu_new() };
        NonNull::new(raw).map(|raw| Self { raw })
    }

    pub fn create_vcpu(&self) -> Option<Self> {
        let raw = unsafe { frost_cpu_create_vcpu(self.raw.as_ptr()) };
        NonNull::new(raw).map(|raw| Self { raw })
    }

    pub fn map(&self, address: u64, size: u64, protection: u8) -> bool {
        unsafe { frost_cpu_map(self.raw.as_ptr(), address, size, protection) != 0 }
    }

    pub fn unmap(&self, address: u64, size: u64) -> bool {
        unsafe { frost_cpu_unmap(self.raw.as_ptr(), address, size) != 0 }
    }

    pub fn protect(&self, address: u64, size: u64, protection: u8) -> bool {
        unsafe { frost_cpu_protect(self.raw.as_ptr(), address, size, protection) != 0 }
    }

    pub fn write(&self, address: u64, data: &[u8]) -> bool {
        if data.is_empty() {
            return true;
        }
        unsafe { frost_cpu_write(self.raw.as_ptr(), address, data.as_ptr(), data.len()) != 0 }
    }

    pub fn read(&self, address: u64, out: &mut [u8]) -> bool {
        if out.is_empty() {
            return true;
        }
        unsafe { frost_cpu_read(self.raw.as_ptr(), address, out.as_mut_ptr(), out.len()) != 0 }
    }

    pub fn invalidate(&self, address: u64, size: u64) {
        unsafe { frost_cpu_invalidate(self.raw.as_ptr(), address, size) }
    }

    pub fn reset(&self) {
        unsafe { frost_cpu_reset(self.raw.as_ptr()) }
    }

    pub fn run(&self) -> ExitReason {
        ExitReason::from_raw(unsafe { frost_cpu_run(self.raw.as_ptr()) })
    }

    pub fn run_budget(&self, budget: u64) -> ExitReason {
        ExitReason::from_raw(unsafe { frost_cpu_run_budget(self.raw.as_ptr(), budget) })
    }

    pub fn step(&self) -> ExitReason {
        ExitReason::from_raw(unsafe { frost_cpu_step(self.raw.as_ptr()) })
    }

    pub fn stop(&self) {
        unsafe { frost_cpu_stop(self.raw.as_ptr()) }
    }

    pub fn exit_reason(&self) -> ExitReason {
        ExitReason::from_raw(unsafe { frost_cpu_exit_reason(self.raw.as_ptr()) })
    }

    pub fn fault_address(&self) -> u64 {
        unsafe { frost_cpu_fault_address(self.raw.as_ptr()) }
    }

    pub fn trap_immediate(&self) -> u16 {
        unsafe { frost_cpu_trap_immediate(self.raw.as_ptr()) }
    }

    pub fn set_pc(&self, pc: u64) {
        unsafe { frost_cpu_set_pc(self.raw.as_ptr(), pc) }
    }

    pub fn pc(&self) -> u64 {
        unsafe { frost_cpu_get_pc(self.raw.as_ptr()) }
    }

    pub fn set_sp(&self, sp: u64) {
        unsafe { frost_cpu_set_sp(self.raw.as_ptr(), sp) }
    }

    pub fn sp(&self) -> u64 {
        unsafe { frost_cpu_get_sp(self.raw.as_ptr()) }
    }

    pub fn set_x(&self, reg: u32, value: u64) {
        assert!(reg <= 30, "x register index must be 0..=30");
        unsafe { frost_cpu_set_x(self.raw.as_ptr(), reg, value) }
    }

    pub fn x(&self, reg: u32) -> u64 {
        assert!(reg <= 30, "x register index must be 0..=30");
        unsafe { frost_cpu_get_x(self.raw.as_ptr(), reg) }
    }

    pub fn set_nzcv(&self, nzcv: u32) {
        unsafe { frost_cpu_set_nzcv(self.raw.as_ptr(), nzcv) }
    }

    pub fn nzcv(&self) -> u32 {
        unsafe { frost_cpu_get_nzcv(self.raw.as_ptr()) }
    }

    pub fn state(&self) -> CpuState {
        let mut state = CpuState::default();
        unsafe { frost_cpu_get_state(self.raw.as_ptr(), &mut state) }
        state
    }

    pub fn set_state(&self, state: &CpuState) {
        unsafe { frost_cpu_set_state(self.raw.as_ptr(), state) }
    }
}

impl Drop for Cpu {
    fn drop(&mut self) {
        unsafe { frost_cpu_free(self.raw.as_ptr()) }
    }
}
