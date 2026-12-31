//! Coordinate scale and bias derived from the selected texture unit.
use super::*;

pub(super) fn manual(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(0x5e4);
    let old = word(m, addr)?;
    let enabled = c.gpr[4] as i32;
    let mask = shift(1, c.gpr[3]);
    let cleared = old & !mask;
    let value = cleared | shift(c.gpr[4], c.gpr[3]);
    m.write_u32(addr, value).unwrap();
    c.gpr[9] = gx;
    c.gpr[0] = value;
    c.gpr[7] = mask;
    c.gpr[8] = old;
    c.gpr[4] = cleared;
    branch(c, enabled.cmp(&0), enabled == 0, c.lr & !3, 40)
}

pub(super) fn bias(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let index = c.gpr[3];
    let base = gx.wrapping_add(index << 2);
    let s = base.wrapping_add(0x108);
    let t = base.wrapping_add(0x128);
    let flags = gx.wrapping_add(0x5e4);
    let first = (word(m, s)? & !0x10000) | ((c.gpr[4] & 1) << 16);
    let second = (word(m, t)? & !0x10000) | ((c.gpr[5] & 1) << 16);
    m.ram(flags, 4)?;
    m.write_u32(s, first).unwrap();
    m.write_u32(t, second).unwrap();
    let bits = word(m, flags).unwrap();
    let selected = bits & shift(1, index);
    c.gpr[8] = gx;
    c.gpr[6] = first;
    c.gpr[0] = selected;
    c.gpr[7] = base;
    c.gpr[3] = bits;
    branch(c, (selected as i32).cmp(&0), selected == 0, c.lr & !3, 56)
}

struct Dimensions {
    width: u32,
    height: u32,
}
impl Dimensions {
    fn decode(value: u32) -> Self {
        Self {
            width: value & 1023,
            height: (value >> 10) & 1023,
        }
    }
}

pub(super) fn setup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let image = gx.wrapping_add(c.gpr[3] << 2);
    let coord = gx.wrapping_add(c.gpr[4] << 2);
    let s = coord.wrapping_add(0x108);
    let t = coord.wrapping_add(0x128);
    let mode = image.wrapping_add(0x584);
    let dim = Dimensions::decode(word(m, image.wrapping_add(0x564))?);
    let width = (word(m, s)? & 0xffff_0000) | dim.width;
    let height = (word(m, t)? & 0xffff_0000) | dim.height;
    m.ram(mode, 4)?;
    m.write_u32(s, width).unwrap();
    m.write_u32(t, height).unwrap();
    // The texcoord slots can overlap the cached wrap modes.
    let wrap = word(m, mode).unwrap();
    let leading = (wrap & 3).wrapping_sub(1).leading_zeros();
    let first = (width & !0x10000) | (u32::from(wrap & 3 == 1) << 16);
    let second = (height & !0x10000) | (u32::from((wrap >> 2) & 3 == 1) << 16);
    m.write_u32(s, first).unwrap();
    m.write_u32(t, second).unwrap();
    bp(m, first);
    m.write_u8(FIFO, 97).unwrap();
    c.gpr[11] = gx;
    c.gpr[6] = leading;
    c.gpr[0] = 0;
    c.gpr[5] = DEVICE;
    c.gpr[10] = image;
    c.gpr[9] = coord;
    c.gpr[3] = first;
    c.gpr[4] = 97;
    c.gpr[8] = first;
    c.gpr[7] = second;
    Some(c.pc + 128)
}

pub(super) fn finish_setup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, c.gpr[9].wrapping_add(0x128))?;
    let dst = port(m, c.gpr[5])?;
    let flag = c.gpr[11].wrapping_add(2);
    m.ram(flag, 2)?;
    m.write_u32(dst, value).unwrap();
    m.write_u16(flag, c.gpr[0] as u16).unwrap();
    c.gpr[3] = value;
    Some(c.lr & !3)
}

pub(super) fn mask(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let bits = word(m, gx.wrapping_add(0x5e4))?;
    c.gpr[29] = gx;
    c.gpr[0] = bits;
    branch(c, bits.cmp(&255), bits == 255, 0x801c_7a1c, 16)
}

pub(super) fn counts(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[29].wrapping_add(0x254))?;
    c.gpr[0] = mode;
    c.gpr[28] = 0;
    c.gpr[23] = 1;
    c.gpr[3] = (mode >> 10) & 15;
    c.gpr[27] = (mode >> 16) & 7;
    c.gpr[26] = c.gpr[3] + 1;
    Some(0x801c_7990)
}

pub(super) fn indirect(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (i, n) = (c.gpr[28], c.gpr[27]);
    branch(c, i.cmp(&n), i < n, 0x801c_7910, 8)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    c.gpr[28] = gx;
    c.gpr[27] = 0;
    c.gpr[23] = 1;
    c.gpr[31] = gx;
    c.gpr[30] = gx.wrapping_add(0x150);
    Some(0x801c_7a14)
}

pub(super) fn stage(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, c.gpr[31].wrapping_add(0x5a4))?;
    let i = c.gpr[27];
    c.gpr[0] = value;
    c.gpr[3] = (i << 1) & !3;
    c.gpr[25] = value & !0x100;
    branch(c, (i & 1).cmp(&0), i & 1 == 0, 0x801c_79d0, 20)
}

pub(super) fn index(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let order = word(m, c.gpr[30].wrapping_add(c.gpr[3]))?;
    c.gpr[0] = order;
    c.gpr[24] = (order >> 3) & 7;
    let unit = c.gpr[25];
    branch(c, unit.cmp(&255), unit == 255, 0x801c_7a0c, 16)
}

pub(super) fn skip<const ENABLE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (addr, index) = if ENABLE {
        (c.gpr[28].wrapping_add(0x5e8), c.gpr[27])
    } else {
        (c.gpr[29].wrapping_add(0x5e4), c.gpr[24])
    };
    let flags = word(m, addr)?;
    let bits = flags & shift(c.gpr[23], index);
    c.gpr[3] = flags;
    c.gpr[0] = bits;
    branch(
        c,
        (bits as i32).cmp(&0),
        (bits == 0) == ENABLE,
        0x801c_7a0c,
        16,
    )
}

pub(super) fn apply(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[25];
    c.gpr[4] = c.gpr[24];
    call(c, 0x801c_7840, c.pc + 12)
}

pub(super) fn next<const ADVANCE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if ADVANCE {
        c.gpr[31] = c.gpr[31].wrapping_add(4);
        c.gpr[27] = c.gpr[27].wrapping_add(1);
    }
    let (i, n) = (c.gpr[27], c.gpr[26]);
    branch(
        c,
        i.cmp(&n),
        i < n,
        0x801c_79b0,
        if ADVANCE { 16 } else { 8 },
    )
}
