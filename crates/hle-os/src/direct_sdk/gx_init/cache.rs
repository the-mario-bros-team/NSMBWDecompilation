//! Initialize texture and palette regions, then issue the startup commands.
use super::*;

const TABLE: u32 = 0x8034_0d50;

struct Region {
    even: u32,
    odd: u32,
}
impl Region {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        Some(Self {
            even: word(m, addr)?,
            odd: word(m, addr.wrapping_add(32))?,
        })
    }
    fn init(self, c: &mut Cpu, object: u32, mip: u32, bytes: u32) -> Option<u32> {
        invoke(
            c,
            0x801c_75f0,
            &[object, mip, self.even, 0, self.odd, 0],
            bytes,
        )
    }
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let region = Region::read(m, TABLE)?;
    let gx = c.gpr[30];
    c.gpr[28] = TABLE;
    c.gpr[29] = gx.wrapping_add(0x258);
    c.gpr[27] = gx.wrapping_add(0x2d8);
    c.gpr[30] = gx.wrapping_add(0x358);
    c.gpr[26] = 0;
    region.init(c, c.gpr[29], 0, 52)
}

pub(super) fn region<const R: usize, const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let current = Region::read(m, c.gpr[28].wrapping_add(OFFSET))?;
    current.init(c, c.gpr[R], u32::from(OFFSET == 128), 28)
}

pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[26].wrapping_add(1);
    c.gpr[26] = n;
    for r in [29, 27, 30] {
        c.gpr[r] = c.gpr[r].wrapping_add(16);
    }
    c.gpr[28] = c.gpr[28].wrapping_add(4);
    branch(c, n.cmp(&8), n < 8, 0x801c_2138, 28)
}

pub(super) fn palette<const FIRST: bool, const LARGE: bool>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    if FIRST {
        c.gpr[29] = c.gpr[31].wrapping_add(0x3d8);
        c.gpr[27] = 0;
        c.gpr[28] = if LARGE { 0xe0000 } else { 0xc0000 };
    }
    let mut addr = c.gpr[29];
    if LARGE {
        c.gpr[0] = c.gpr[27].wrapping_add(16) << 4;
        addr = addr.wrapping_add(c.gpr[0]);
    }
    let size = if LARGE { 64 } else { 16 };
    let bytes = if FIRST { 28 } else { 16 };
    invoke(
        c,
        0x801c_76a0,
        &[addr, c.gpr[28], size],
        bytes + if LARGE { 8 } else { 0 },
    )
}

pub(super) fn advance<const LARGE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[27].wrapping_add(1);
    c.gpr[27] = n;
    if !LARGE {
        c.gpr[29] = c.gpr[29].wrapping_add(16);
    }
    c.gpr[28] = c.gpr[28].wrapping_add(if LARGE { 0x8000 } else { 0x2000 });
    let (limit, target) = if LARGE {
        (4, 0x801c_21e4)
    } else {
        (16, 0x801c_21b4)
    };
    branch(c, n.cmp(&limit), n < limit, target, 20)
}

pub(super) fn flush(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let reg = word(m, c.gpr[13].wrapping_sub(0x4dec))?.wrapping_add(6);
    let state = c.gpr[31].wrapping_add(0x5f4);
    if reg != 0xcc00_0006 {
        m.ram(reg, 2)?;
    }
    m.ram(state, 4)?;
    m.write_u16(reg, 0).unwrap();
    let mask = word(m, state).unwrap() & !0xf0;
    m.write_u32(state, mask).unwrap();
    m.write_u8(FIFO, 8).unwrap();
    m.write_u8(FIFO, 32).unwrap();
    m.write_u32(FIFO, mask).unwrap();
    m.write_u8(FIFO, 16).unwrap();
    m.write_u32(FIFO, 0x1006).unwrap();
    m.write_u32(FIFO, 0).unwrap();
    for value in [0x2300_0000, 0x2400_0000, 0x6700_0000] {
        m.write_u8(FIFO, 97).unwrap();
        m.write_u32(FIFO, value).unwrap();
    }
    c.gpr[0] = 0x6700_0000;
    invoke(
        c,
        0x801c_81f0,
        &[
            0,
            0x2400_0000,
            0x2300_0000,
            97,
            16,
            mask,
            FIFO + 0x8000,
            8,
            0,
        ],
        120,
    )
}
