pub const TEXT_VMADDR: u64 = 0x1_0000_0000;
pub const CODE_OFFSET: u64 = 0x100;
pub const TEXT_SIZE: u64 = 0x4000;

pub fn movz_x(reg: u32, imm: u16) -> u32 {
    0xD280_0000 | ((imm as u32) << 5) | reg
}

pub fn svc(imm: u16) -> u32 {
    0xD400_0001 | ((imm as u32) << 5)
}

pub fn minimal_macho(code: &[u32]) -> Vec<u8> {
    let total = CODE_OFFSET as usize + code.len() * 4;
    assert!(total <= TEXT_SIZE as usize);

    let mut bytes = vec![0u8; total];

    write_u32(&mut bytes, 0, 0xfeed_facf);
    write_u32(&mut bytes, 4, 0x0100_000c);
    write_u32(&mut bytes, 8, 0);
    write_u32(&mut bytes, 12, 2);
    write_u32(&mut bytes, 16, 2);
    write_u32(&mut bytes, 20, 72 + 24);
    write_u32(&mut bytes, 24, 0);
    write_u32(&mut bytes, 28, 0);

    write_u32(&mut bytes, 32, 0x19);
    write_u32(&mut bytes, 36, 72);
    bytes[40..56].copy_from_slice(b"__TEXT\0\0\0\0\0\0\0\0\0\0");
    write_u64(&mut bytes, 56, TEXT_VMADDR);
    write_u64(&mut bytes, 64, TEXT_SIZE);
    write_u64(&mut bytes, 72, 0);
    write_u64(&mut bytes, 80, total as u64);
    write_u32(&mut bytes, 88, 7);
    write_u32(&mut bytes, 92, 5);
    write_u32(&mut bytes, 96, 0);
    write_u32(&mut bytes, 100, 0);

    write_u32(&mut bytes, 104, 0x8000_0028);
    write_u32(&mut bytes, 108, 24);
    write_u64(&mut bytes, 112, CODE_OFFSET);
    write_u64(&mut bytes, 120, 0);

    for (index, instruction) in code.iter().enumerate() {
        let offset = CODE_OFFSET as usize + index * 4;
        write_u32(&mut bytes, offset, *instruction);
    }

    bytes
}

pub fn write_u32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

pub fn write_u64(bytes: &mut [u8], offset: usize, value: u64) {
    bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}
