use std::fmt;

const HEADER_SIZE: usize = 32;
const MH_MAGIC_64: u32 = 0xfeed_facf;
const MH_CIGAM_64: u32 = 0xcffa_edfe;
const CPU_TYPE_ARM64: u32 = 0x0100_000c;
const MH_EXECUTE: u32 = 2;
const LC_SEGMENT_64: u32 = 0x19;
const LC_MAIN: u32 = 0x8000_0028;
const SEGMENT_64_SIZE: usize = 72;
const SECTION_64_SIZE: usize = 80;
const ENTRY_POINT_SIZE: usize = 24;
const DYLINKER_SIZE: usize = 12;
const DYLD_INFO_SIZE: usize = 48;

const LC_LOAD_DYLIB: u32 = 0x0c;
const LC_LOAD_DYLINKER: u32 = 0x0e;
const LC_LAZY_LOAD_DYLIB: u32 = 0x20;
const LC_DYLD_INFO: u32 = 0x22;
const LC_LOAD_WEAK_DYLIB: u32 = 0x8000_0018;
const LC_REEXPORT_DYLIB: u32 = 0x8000_001f;
const LC_DYLD_INFO_ONLY: u32 = 0x8000_0022;
const LC_LOAD_UPWARD_DYLIB: u32 = 0x8000_0023;
const LC_DYLD_EXPORTS_TRIE: u32 = 0x8000_0033;
const LC_DYLD_CHAINED_FIXUPS: u32 = 0x8000_0034;
const LC_THREAD: u32 = 0x04;
const LC_UNIXTHREAD: u32 = 0x05;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub name: String,
    pub vmaddr: u64,
    pub vmsize: u64,
    pub fileoff: u64,
    pub filesize: u64,
    pub maxprot: u8,
    pub initprot: u8,
    pub flags: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachO {
    pub segments: Vec<Segment>,
    pub entry: u64,
    pub stack_size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachOError {
    TooSmall {
        needed: usize,
        found: usize,
    },
    BadMagic {
        magic: u32,
    },
    BigEndianNotSupported,
    UnsupportedCpuType {
        cpu_type: u32,
    },
    UnsupportedFileType {
        file_type: u32,
    },
    LoadCommandsOutOfBounds {
        end: usize,
        file_len: usize,
    },
    TruncatedLoadCommand {
        offset: usize,
        file_len: usize,
    },
    InvalidLoadCommandSize {
        offset: usize,
        size: u32,
    },
    LoadCommandsSizeMismatch {
        consumed: u64,
        declared: u64,
    },
    UnsupportedLoadCommand {
        offset: usize,
        command: u32,
    },
    TruncatedSegment {
        offset: usize,
    },
    InvalidSectionTable {
        offset: usize,
    },
    SegmentFileOutOfBounds {
        name: String,
        fileoff: u64,
        filesize: u64,
        file_len: usize,
    },
    SegmentAddressOverflow {
        name: String,
    },
    UnsupportedProtection {
        name: String,
        protection: i32,
    },
    MissingTextSegment,
    DuplicateEntryPoint,
    MissingEntryPoint,
    UnsupportedTextFileOffset {
        fileoff: u64,
    },
    EntryOutOfBounds {
        entryoff: u64,
        text_filesize: u64,
    },
    EntryAddressOverflow,
}

impl fmt::Display for MachOError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooSmall { needed, found } => {
                write!(
                    f,
                    "file is too small for a Mach-O header: need {needed} bytes, found {found}"
                )
            }
            Self::BadMagic { magic } => write!(f, "not a 64-bit Mach-O file (magic 0x{magic:08x})"),
            Self::BigEndianNotSupported => write!(f, "big-endian Mach-O files are not supported"),
            Self::UnsupportedCpuType { cpu_type } => {
                write!(f, "unsupported CPU type 0x{cpu_type:08x}; expected ARM64")
            }
            Self::UnsupportedFileType { file_type } => {
                write!(
                    f,
                    "unsupported Mach-O file type {file_type}; expected MH_EXECUTE"
                )
            }
            Self::LoadCommandsOutOfBounds { end, file_len } => {
                write!(
                    f,
                    "load commands end at byte {end}, past the {file_len}-byte file"
                )
            }
            Self::TruncatedLoadCommand { offset, file_len } => {
                write!(
                    f,
                    "truncated load command at byte {offset} (file length {file_len})"
                )
            }
            Self::InvalidLoadCommandSize { offset, size } => {
                write!(f, "invalid load command size {size} at byte {offset}")
            }
            Self::LoadCommandsSizeMismatch { consumed, declared } => {
                write!(
                    f,
                    "load command sizes total {consumed} bytes, but the header declares {declared}"
                )
            }
            Self::UnsupportedLoadCommand { offset, command } => {
                write!(
                    f,
                    "unsupported load command 0x{command:08x} at byte {offset}; dynamic Mach-O binaries are not supported yet"
                )
            }
            Self::TruncatedSegment { offset } => {
                write!(f, "truncated LC_SEGMENT_64 command at byte {offset}")
            }
            Self::InvalidSectionTable { offset } => {
                write!(
                    f,
                    "section table does not fit in the LC_SEGMENT_64 command at byte {offset}"
                )
            }
            Self::SegmentFileOutOfBounds {
                name,
                fileoff,
                filesize,
                file_len,
            } => {
                write!(
                    f,
                    "segment {name} file range [{fileoff}, {}) is outside the {file_len}-byte file",
                    fileoff.saturating_add(*filesize)
                )
            }
            Self::SegmentAddressOverflow { name } => {
                write!(f, "segment {name} virtual range overflows 64 bits")
            }
            Self::UnsupportedProtection { name, protection } => {
                write!(
                    f,
                    "segment {name} has unsupported protection 0x{protection:x}"
                )
            }
            Self::MissingTextSegment => write!(f, "Mach-O file has no __TEXT segment"),
            Self::DuplicateEntryPoint => write!(f, "Mach-O file has more than one LC_MAIN command"),
            Self::MissingEntryPoint => {
                write!(f, "Mach-O file has no LC_MAIN command (entry point)")
            }
            Self::UnsupportedTextFileOffset { fileoff } => {
                write!(f, "unsupported __TEXT file offset {fileoff}; expected 0")
            }
            Self::EntryOutOfBounds {
                entryoff,
                text_filesize,
            } => {
                write!(
                    f,
                    "LC_MAIN entry offset 0x{entryoff:x} is outside the {text_filesize}-byte __TEXT segment"
                )
            }
            Self::EntryAddressOverflow => write!(f, "entry point address overflows 64 bits"),
        }
    }
}

impl std::error::Error for MachOError {}

pub fn parse(bytes: &[u8]) -> Result<MachO, MachOError> {
    if bytes.len() < HEADER_SIZE {
        return Err(MachOError::TooSmall {
            needed: HEADER_SIZE,
            found: bytes.len(),
        });
    }

    let magic = read_u32(bytes, 0)?;
    if magic == MH_CIGAM_64 {
        return Err(MachOError::BigEndianNotSupported);
    }
    if magic != MH_MAGIC_64 {
        return Err(MachOError::BadMagic { magic });
    }

    let cpu_type = read_u32(bytes, 4)?;
    if cpu_type != CPU_TYPE_ARM64 {
        return Err(MachOError::UnsupportedCpuType { cpu_type });
    }

    let file_type = read_u32(bytes, 12)?;
    if file_type != MH_EXECUTE {
        return Err(MachOError::UnsupportedFileType { file_type });
    }

    let ncmds = read_u32(bytes, 16)?;
    let sizeofcmds = read_u32(bytes, 20)?;
    let commands_end = HEADER_SIZE.checked_add(sizeofcmds as usize).ok_or(
        MachOError::LoadCommandsOutOfBounds {
            end: usize::MAX,
            file_len: bytes.len(),
        },
    )?;
    if commands_end > bytes.len() {
        return Err(MachOError::LoadCommandsOutOfBounds {
            end: commands_end,
            file_len: bytes.len(),
        });
    }

    let mut cursor = HEADER_SIZE;
    let mut segments = Vec::new();
    let mut entry_point = None;

    for _ in 0..ncmds {
        if cursor.checked_add(8).is_none_or(|end| end > commands_end) {
            return Err(MachOError::TruncatedLoadCommand {
                offset: cursor,
                file_len: bytes.len(),
            });
        }

        let command = read_u32(bytes, cursor)?;
        let command_size = read_u32(bytes, cursor + 4)?;
        if command_size < 8 || command_size % 8 != 0 {
            return Err(MachOError::InvalidLoadCommandSize {
                offset: cursor,
                size: command_size,
            });
        }

        let command_end = cursor
            .checked_add(command_size as usize)
            .filter(|end| *end <= commands_end)
            .ok_or(MachOError::TruncatedLoadCommand {
                offset: cursor,
                file_len: bytes.len(),
            })?;

        match command {
            LC_SEGMENT_64 => {
                if command_size < SEGMENT_64_SIZE as u32 {
                    return Err(MachOError::TruncatedSegment { offset: cursor });
                }
                let segment = parse_segment(bytes, cursor, command_size, commands_end)?;
                segments.push(segment);
            }
            LC_MAIN => {
                if command_size < ENTRY_POINT_SIZE as u32 {
                    return Err(MachOError::TruncatedLoadCommand {
                        offset: cursor,
                        file_len: bytes.len(),
                    });
                }
                if entry_point.is_some() {
                    return Err(MachOError::DuplicateEntryPoint);
                }
                entry_point = Some((read_u64(bytes, cursor + 8)?, read_u64(bytes, cursor + 16)?));
            }
            LC_LOAD_DYLINKER => {
                // ld64.lld emits this command for executables with no imports.
                // It is harmless when there are no dylibs or fixups, and those
                // are rejected below.
                if command_size < DYLINKER_SIZE as u32 {
                    return Err(MachOError::TruncatedLoadCommand {
                        offset: cursor,
                        file_len: bytes.len(),
                    });
                }
            }
            LC_DYLD_INFO | LC_DYLD_INFO_ONLY => {
                if command_size < DYLD_INFO_SIZE as u32 {
                    return Err(MachOError::TruncatedLoadCommand {
                        offset: cursor,
                        file_len: bytes.len(),
                    });
                }
                let rebase_size = read_u32(bytes, cursor + 12)?;
                let bind_size = read_u32(bytes, cursor + 20)?;
                let weak_bind_size = read_u32(bytes, cursor + 28)?;
                let lazy_bind_size = read_u32(bytes, cursor + 36)?;
                if rebase_size != 0
                    || bind_size != 0
                    || weak_bind_size != 0
                    || lazy_bind_size != 0
                {
                    return Err(MachOError::UnsupportedLoadCommand {
                        offset: cursor,
                        command,
                    });
                }
            }
            LC_LOAD_DYLIB
            | LC_LAZY_LOAD_DYLIB
            | LC_LOAD_WEAK_DYLIB
            | LC_REEXPORT_DYLIB
            | LC_LOAD_UPWARD_DYLIB
            | LC_DYLD_EXPORTS_TRIE
            | LC_DYLD_CHAINED_FIXUPS
            | LC_THREAD
            | LC_UNIXTHREAD => {
                return Err(MachOError::UnsupportedLoadCommand {
                    offset: cursor,
                    command,
                });
            }
            _ => {
                // Metadata commands such as UUID, build version, symbols and
                // code signature do not change the bytes the CPU runs.
            }
        }

        cursor = command_end;
    }

    if cursor != commands_end {
        return Err(MachOError::LoadCommandsSizeMismatch {
            consumed: (cursor - HEADER_SIZE) as u64,
            declared: sizeofcmds as u64,
        });
    }

    let (entryoff, stack_size) = entry_point.ok_or(MachOError::MissingEntryPoint)?;
    let text = segments
        .iter()
        .find(|segment| segment.name == "__TEXT")
        .ok_or(MachOError::MissingTextSegment)?;
    if text.fileoff != 0 {
        return Err(MachOError::UnsupportedTextFileOffset {
            fileoff: text.fileoff,
        });
    }
    if entryoff >= text.filesize {
        return Err(MachOError::EntryOutOfBounds {
            entryoff,
            text_filesize: text.filesize,
        });
    }
    let entry = text
        .vmaddr
        .checked_add(entryoff)
        .ok_or(MachOError::EntryAddressOverflow)?;

    Ok(MachO {
        segments,
        entry,
        stack_size,
    })
}

fn parse_segment(
    bytes: &[u8],
    offset: usize,
    command_size: u32,
    commands_end: usize,
) -> Result<Segment, MachOError> {
    let name_bytes = &bytes[offset + 8..offset + 24];
    let name = name_bytes
        .iter()
        .take_while(|byte| **byte != 0)
        .map(|byte| *byte as char)
        .collect::<String>();
    let vmaddr = read_u64(bytes, offset + 24)?;
    let vmsize = read_u64(bytes, offset + 32)?;
    let fileoff = read_u64(bytes, offset + 40)?;
    let filesize = read_u64(bytes, offset + 48)?;
    let maxprot_raw = read_i32(bytes, offset + 56)?;
    let initprot_raw = read_i32(bytes, offset + 60)?;
    let nsects = read_u32(bytes, offset + 64)?;
    let flags = read_u32(bytes, offset + 68)?;

    if vmaddr.checked_add(vmsize).is_none() {
        return Err(MachOError::SegmentAddressOverflow { name });
    }

    let file_end =
        fileoff
            .checked_add(filesize)
            .ok_or_else(|| MachOError::SegmentFileOutOfBounds {
                name: name.clone(),
                fileoff,
                filesize,
                file_len: bytes.len(),
            })?;
    if file_end > bytes.len() as u64 {
        return Err(MachOError::SegmentFileOutOfBounds {
            name,
            fileoff,
            filesize,
            file_len: bytes.len(),
        });
    }

    let section_table_size = (nsects as usize)
        .checked_mul(SECTION_64_SIZE)
        .and_then(|size| size.checked_add(SEGMENT_64_SIZE))
        .ok_or(MachOError::InvalidSectionTable { offset })?;
    if section_table_size > command_size as usize || offset + section_table_size > commands_end {
        return Err(MachOError::InvalidSectionTable { offset });
    }

    let maxprot = protection_byte(&name, maxprot_raw)?;
    let initprot = protection_byte(&name, initprot_raw)?;

    Ok(Segment {
        name,
        vmaddr,
        vmsize,
        fileoff,
        filesize,
        maxprot,
        initprot,
        flags,
    })
}

fn protection_byte(name: &str, raw: i32) -> Result<u8, MachOError> {
    if !(0..=7).contains(&raw) {
        return Err(MachOError::UnsupportedProtection {
            name: name.to_string(),
            protection: raw,
        });
    }
    Ok(raw as u8)
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, MachOError> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or(MachOError::TruncatedLoadCommand {
            offset,
            file_len: bytes.len(),
        })?;
    Ok(u32::from_le_bytes(slice.try_into().expect("four bytes")))
}

fn read_u64(bytes: &[u8], offset: usize) -> Result<u64, MachOError> {
    let slice = bytes
        .get(offset..offset + 8)
        .ok_or(MachOError::TruncatedLoadCommand {
            offset,
            file_len: bytes.len(),
        })?;
    Ok(u64::from_le_bytes(slice.try_into().expect("eight bytes")))
}

fn read_i32(bytes: &[u8], offset: usize) -> Result<i32, MachOError> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or(MachOError::TruncatedLoadCommand {
            offset,
            file_len: bytes.len(),
        })?;
    Ok(i32::from_le_bytes(slice.try_into().expect("four bytes")))
}
