//! Per-channel reset. The connect callback at +0x8a4 survives reset.
//! The two long store sequences stop at the original block size limit.
use super::{call, word, Cpu, Mem, CLEAR, COPY, DISABLE, RESTORE, TABLE};

const TIME: u32 = 0x801b_5fb0;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let channel = c.gpr[3];
    let offset = channel << 2;
    let control = word(m, TABLE.wrapping_add(offset))?;
    m.ram(control, 0x914)?;
    for field in [
        0x850, 0x8d4, 0x89c, 0x8a0, 0x8a8, 0x8ac, 0x8b0, 0x8b4, 0x8b8,
    ] {
        m.write_u32(control + field, 0).unwrap();
    }
    m.write_u32(control + 0x8bc, u32::MAX).unwrap();
    m.write_u8(control + 0x8c1, 0xfd).unwrap();
    m.write_u8(control + 0x8c2, 0).unwrap();
    m.write_u8(control + 0x911, 0).unwrap();
    m.write_u16(control + 0x912, 0).unwrap();
    m.write_u8(control + 0x8c0, 0).unwrap();
    m.write_u8(control + 0x8ca, 12).unwrap();
    m.write_u8(control + 0x8cb, 0).unwrap();
    m.write_u8(control + 0x8cc, 0).unwrap();
    for field in [0x8f8, 0x8fe, 0x8fa, 0x900, 0x8fc] {
        m.write_u16(control + field, 0).unwrap();
    }
    c.gpr[0] = offset;
    c.gpr[4] = TABLE;
    c.gpr[26..].copy_from_slice(&[channel, control, 0, u32::MAX, 0xfd, 12]);
    Some(c.pc + 128)
}

pub(super) fn clock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[27].wrapping_add(0x902);
    m.ram(dst, 2)?;
    m.write_u16(dst, c.gpr[28] as u16).unwrap();
    call(c, TIME, c.pc + 8)
}

pub(super) fn sample(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[27].wrapping_add(0x8f0);
    m.ram(dst, 8)?;
    m.write_u32(dst + 4, c.gpr[4]).unwrap();
    m.write_u32(dst, c.gpr[3]).unwrap();
    call(c, TIME, c.pc + 12)
}

pub(super) fn timeouts(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[27];
    let fill = c.gpr[28];
    let byte = fill as u8;
    m.ram(control, 0x994)?;
    m.write_u32(control + 0x90c, c.gpr[4]).unwrap();
    m.write_u32(control + 0x908, c.gpr[3]).unwrap();
    m.write_u8(control + 0x910, byte).unwrap();
    m.write_u8(control + 0x8c9, byte).unwrap();
    for field in [0x8c4, 0x974, 0x978] {
        m.write_u32(control + field, fill).unwrap();
    }
    m.write_u16(control + 0x980, fill as u16).unwrap();
    m.write_u32(control + 0x97c, fill).unwrap();
    m.write_u8(control + 0x8c3, c.gpr[29] as u8).unwrap();
    for field in [0x8d8, 0x8dc, 0x8e0] {
        m.write_u32(control + field, fill).unwrap();
    }
    m.write_u8(control + 0x8cd, 1).unwrap();
    for field in [0x8ce, 0x8cf, 0x982, 0x983] {
        m.write_u8(control + field, byte).unwrap();
    }
    m.write_u16(control + 0x984, fill as u16).unwrap();
    m.write_u8(control + 0x986, 1).unwrap();
    m.write_u8(control + 0x98c, byte).unwrap();
    m.write_u32(control + 0x988, fill).unwrap();
    m.write_u8(control + 0x98e, byte).unwrap();
    m.write_u8(control + 0x98f, 4).unwrap();
    m.write_u8(control + 0x990, c.gpr[30] as u8).unwrap();
    m.write_u8(control + 0x991, byte).unwrap();
    m.write_u16(control + 0x992, fill as u16).unwrap();
    c.gpr[0] = 4;
    c.gpr[3..7].copy_from_slice(&[control + 0x838, 0, 24, 1]);
    Some(c.pc + 128)
}

pub(super) fn clear<const OFFSET: u32, const SIZE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27].wrapping_add(OFFSET);
    c.gpr[4] = 0;
    c.gpr[5] = SIZE;
    call(c, CLEAR, c.pc + 16)
}

pub(super) fn reports(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[27];
    let state = control.wrapping_add(0x8c8);
    m.ram(state, 1)?;
    m.write_u8(state, c.gpr[28] as u8).unwrap();
    c.gpr[3..6].copy_from_slice(&[control.wrapping_add(0xa0), 0, 0xc0]);
    call(c, CLEAR, c.pc + 20)
}

pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[27];
    m.ram(control, 0x12a)?;
    for field in [0xc9, 0x129] {
        m.write_u8(control + field, c.gpr[29] as u8).unwrap();
    }
    c.gpr[3..6].copy_from_slice(&[control + 0x40, control + 0xa0, 0x60]);
    call(c, COPY, c.pc + 24)
}

pub(super) fn rings(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[27];
    m.ram(control, 0x5f8)?;
    m.write_u32(control + 0x38, c.gpr[29]).unwrap();
    m.write_u32(control + 0x3c, c.gpr[29]).unwrap();
    m.write_u32(control + 0x164, control + 0x16c).unwrap();
    m.write_u32(control + 0x168, 24).unwrap();
    m.write_u32(control + 0x5f0, control + 0x5f8).unwrap();
    m.write_u32(control + 0x5f4, c.gpr[31]).unwrap();
    c.gpr[0] = control + 0x5f8;
    c.gpr[3] = 24;
    c.gpr[4] = control + 0x16c;
    call(c, DISABLE, c.pc + 40)
}

struct Ring {
    base: u32,
    capacity: u32,
}

impl Ring {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        Some(Self {
            capacity: word(m, addr.wrapping_add(8))?,
            base: word(m, addr.wrapping_add(4))?,
        })
    }
}

pub(super) fn flush<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ring = c.gpr[27].wrapping_add(OFFSET);
    m.ram(ring, 12)?;
    m.write_u8(ring, c.gpr[28] as u8).unwrap();
    m.write_u8(ring + 1, c.gpr[28] as u8).unwrap();
    // The interrupt lock can change either buffer since rings() ran.
    let fields = Ring::read(m, ring).unwrap();
    c.gpr[29] = c.gpr[3];
    c.gpr[0] = fields.capacity;
    c.gpr[3..6].copy_from_slice(&[fields.base, 0, fields.capacity.wrapping_mul(48)]);
    call(c, CLEAR, c.pc + 32)
}

pub(super) fn unlock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, RESTORE, c.pc + 8)
}

pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    call(c, 0x801e_a7f0, c.pc + 8)
}

pub(super) fn leave(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = c.gpr[13].wrapping_sub(0x4c08);
    let channel = first.wrapping_add(c.gpr[26]);
    m.ram(channel, 5)?;
    m.write_u8(channel, c.gpr[28] as u8).unwrap();
    m.write_u8(channel + 4, c.gpr[28] as u8).unwrap();
    c.gpr[4] = first;
    c.gpr[3] = first.wrapping_add(4);
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdbc, c.pc + 24)
}

#[test]
fn ring_owns_its_fields_after_source_ram_is_dropped() {
    let ring = {
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        m.write_u32(0x8001_0005, 0x9000_1000).unwrap();
        m.write_u32(0x8001_0009, 24).unwrap();
        Ring::read(&m, 0xc001_0001).unwrap()
    };
    assert_eq!((ring.base, ring.capacity), (0x9000_1000, 24));
}
