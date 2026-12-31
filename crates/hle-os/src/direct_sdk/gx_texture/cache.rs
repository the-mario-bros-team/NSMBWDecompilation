//! Texture cache and palette regions, callbacks and bank configuration.
use super::*;

struct CacheBank {
    address: u32,
    size: u32,
}

impl CacheBank {
    fn packed(self) -> u32 {
        let size = self.size & 7;
        ((self.address >> 5) & 0x7fff) | (size << 15) | (size << 18)
    }
}

pub(super) fn size<const N: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[6] = N;
    Some(TARGET)
}

pub(super) fn even(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let region = CacheBank {
        address: c.gpr[5],
        size: c.gpr[6],
    }
    .packed();
    store(m, c.gpr[3], region)?;
    c.gpr[0] = region;
    let size = c.gpr[8] as i32;
    branch(c, size.cmp(&0), size == 0, 0x801c_7658, 28)
}

pub(super) fn odd<const EMPTY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3];
    m.ram(addr, 14)?;
    let size = if EMPTY { 0 } else { c.gpr[6] };
    let region = CacheBank {
        address: c.gpr[7],
        size,
    }
    .packed();
    m.write_u8(addr + 12, c.gpr[4] as u8).unwrap();
    m.write_u8(addr + 13, 1).unwrap();
    m.write_u32(addr + 4, region).unwrap();
    c.gpr[6] = size;
    c.gpr[5] = region;
    c.gpr[0] = 1;
    Some(c.lr & !3)
}

pub(super) fn palette(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = (c.gpr[4].wrapping_sub(0x80000) >> 9) & 1023;
    let region = 0x6500_0000 | offset | ((c.gpr[5] & 0x7ff) << 10);
    store(m, c.gpr[3], region)?;
    c.gpr[0] = 0x65;
    c.gpr[4] = region;
    Some(c.lr & !3)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    call(c, 0x801c_8220, c.pc + 16)
}

pub(super) fn invalidate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    bp(m, 0x6600_1000);
    bp(m, 0x6600_1100);
    c.gpr[5] = DEVICE;
    c.gpr[3] = 0x6600_0000;
    c.gpr[6] = 97;
    c.gpr[4] = 0x6600_1000;
    c.gpr[0] = 0x6600_1100;
    call(c, 0x801c_8220, c.pc + 40)
}

pub(super) fn callback<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(OFFSET);
    let old = word(m, addr)?;
    m.write_u32(addr, c.gpr[3]).unwrap();
    c.gpr[4] = gx;
    c.gpr[0] = c.gpr[3];
    c.gpr[3] = old;
    Some(c.lr & !3)
}

pub(super) fn frame(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    m.ram(sp, 16)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp + 12, c.gpr[31]).unwrap();
    m.write_u32(sp + 8, c.gpr[30]).unwrap();
    c.gpr[1] = sp;
    let mode = c.gpr[3];
    branch(c, mode.cmp(&2), mode == 2, 0x801c_7a60, 20)
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    for value in [0x8c0d_8000, 0x900d_c000, 0x8d0d_8800, 0x910d_c800] {
        bp(m, value);
    }
    c.gpr[3] = DEVICE;
    c.gpr[0] = 97;
    c.gpr[4..13].copy_from_slice(&[
        0xb20e_0000,
        0xae0e_0000,
        0xb10e_0000,
        0xad0e_0000,
        0xb00e_0000,
        0xac0e_0000,
        0x930d_d800,
        0x8f0d_9800,
        0x920d_d000,
    ]);
    c.gpr[31] = 0x910d_c800;
    c.gpr[30] = 0x8e0d_9000;
    Some(c.pc + 128)
}

pub(super) fn middle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = port(m, c.gpr[3])?;
    for i in [30, 12, 11, 10] {
        send(m, dst, c.gpr[0], c.gpr[i]);
    }
    for (i, offset) in [
        (9, 0x6000),
        (8, 0x3c00),
        (7, 0x5800),
        (6, 0x3400),
        (5, 0x5000),
        (4, 0x2c00),
    ] {
        c.gpr[i] = c.gpr[i].wrapping_sub(offset);
        send(m, dst, c.gpr[0], c.gpr[i]);
    }
    c.gpr[5] = 0xaf0d_b800;
    c.gpr[4] = 0xb30d_dc00;
    send(m, dst, c.gpr[0], c.gpr[5]);
    Some(c.pc + 128)
}

pub(super) fn last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = port(m, c.gpr[3])?;
    send(m, dst, c.gpr[0], c.gpr[4]);
    Some(0x801c_7d80)
}

pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let saved = word(m, sp.wrapping_add(12))?;
    c.gpr[30] = word(m, sp.wrapping_add(8))?;
    c.gpr[31] = saved;
    c.gpr[1] = sp.wrapping_add(16);
    Some(c.lr & !3)
}
