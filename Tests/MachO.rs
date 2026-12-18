#[path = "Support/mod.rs"]
mod support;

use machcompat::macho::{self, MachOError};

#[test]
fn parses_minimal_arm64_executable() {
    let code = [support::movz_x(0, 42), support::svc(0x80)];
    let bytes = support::minimal_macho(&code);
    let image = macho::parse(&bytes).expect("minimal Mach-O should parse");

    assert_eq!(image.segments.len(), 1);
    let text = &image.segments[0];
    assert_eq!(text.name, "__TEXT");
    assert_eq!(text.vmaddr, support::TEXT_VMADDR);
    assert_eq!(text.vmsize, support::TEXT_SIZE);
    assert_eq!(text.initprot, 5);
    assert_eq!(image.entry, support::TEXT_VMADDR + support::CODE_OFFSET);
    assert_eq!(image.stack_size, 0);
}

#[test]
fn rejects_bad_magic() {
    let bytes = [0u8; 32];
    assert!(matches!(
        macho::parse(&bytes),
        Err(MachOError::BadMagic { magic: 0 })
    ));
}

#[test]
fn rejects_x86_64() {
    let code = [support::movz_x(0, 42), support::svc(0x80)];
    let mut bytes = support::minimal_macho(&code);
    support::write_u32(&mut bytes, 4, 0x0100_0007);
    assert!(matches!(
        macho::parse(&bytes),
        Err(MachOError::UnsupportedCpuType {
            cpu_type: 0x0100_0007
        })
    ));
}

#[test]
fn rejects_truncated_load_commands() {
    let code = [support::movz_x(0, 42), support::svc(0x80)];
    let bytes = support::minimal_macho(&code);
    assert!(matches!(
        macho::parse(&bytes[..40]),
        Err(MachOError::LoadCommandsOutOfBounds { .. })
    ));
}

#[test]
fn rejects_dynamic_binary_commands() {
    let code = [support::movz_x(0, 42), support::svc(0x80)];
    let mut bytes = support::minimal_macho(&code);
    support::write_u32(&mut bytes, 104, 0x0c);
    assert!(matches!(
        macho::parse(&bytes),
        Err(MachOError::UnsupportedLoadCommand { command: 0x0c, .. })
    ));
}

#[test]
fn rejects_dyld_info_with_fixups() {
    let code = [support::movz_x(0, 42), support::svc(0x80)];
    let mut bytes = support::minimal_macho(&code);
    support::write_u32(&mut bytes, 16, 3);
    support::write_u32(&mut bytes, 20, 72 + 24 + 48);
    support::write_u32(&mut bytes, 128, 0x8000_0022);
    support::write_u32(&mut bytes, 132, 48);
    support::write_u32(&mut bytes, 148, 1);
    assert!(matches!(
        macho::parse(&bytes),
        Err(MachOError::UnsupportedLoadCommand {
            command: 0x8000_0022,
            ..
        })
    ));
}

#[test]
fn rejects_missing_entry_point() {
    let code = [support::movz_x(0, 42), support::svc(0x80)];
    let mut bytes = support::minimal_macho(&code);
    support::write_u32(&mut bytes, 104, 0x1b);
    assert!(matches!(
        macho::parse(&bytes),
        Err(MachOError::MissingEntryPoint)
    ));
}
