//! Texture coordinate selection, post-transform parameters and matrix indices.
use super::*;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[10] = 0;
    c.gpr[12] = 0;
    c.gpr[11] = 5;
    let input = c.gpr[5];
    branch(c, input.cmp(&20), input > 20, 0x801c_4878, 20)
}

pub(super) fn select_source(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[5] << 2;
    let dest = word(m, 0x8034_1054u32.wrapping_add(offset))?;
    c.gpr[0] = offset;
    c.gpr[9] = dest;
    c.ctr = dest;
    Some(dest & !3)
}

pub(super) fn source<const ROW: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = ROW;
    Some(0x801c_4878)
}

pub(super) fn kind<const LAST: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if LAST {
        c.gpr[11] = 12;
    }
    let kind = c.gpr[4].wrapping_sub(2);
    c.gpr[9] = kind;
    branch(
        c,
        kind.cmp(&7),
        kind <= 7,
        0x801c_48c4,
        if LAST { 16 } else { 12 },
    )
}

pub(super) fn encode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[10] = ((c.gpr[12] & 1) << 2) | ((c.gpr[11] & 31) << 7);
    Some(0x801c_4914)
}

struct Coordinate {
    transform: u32,
    post: u32,
    dirty_bit: u32,
}

impl Coordinate {
    fn from_args(c: &Cpu) -> Self {
        let shift = c.gpr[3] & 63;
        Self {
            transform: c.gpr[10],
            post: (c.gpr[8].wrapping_sub(64) & 63) | ((c.gpr[7] & 1) << 8),
            dirty_bit: 0x1_0000u32.checked_shl(shift).unwrap_or(0),
        }
    }
}

pub(super) fn store_coord(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let slot = c.gpr[3];
    let base = gx.wrapping_add(slot << 2);
    let record = Coordinate::from_args(c);
    let flags = gx.wrapping_add(DIRTY);
    let post = base.wrapping_add(0xe8);
    m.ram(flags, 4)?;
    m.ram(post, 4)?;
    store(m, base.wrapping_add(0xc8), record.transform)?;
    // An out-of-range slot may alias the dirty word itself.
    let before = word(m, flags).unwrap();
    let after = before | record.dirty_bit;
    m.write_u32(flags, after).unwrap();
    m.write_u32(post, record.post).unwrap();
    c.gpr[9] = gx;
    c.gpr[4] = record.post;
    c.gpr[0] = after;
    c.gpr[5] = before;
    c.gpr[8] = base;
    branch(c, (slot as i32).cmp(&0), slot == 0, 0x801c_4988, 64)
}

pub(super) fn matrix<const INDEX: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (offset, shift) = if INDEX < 4 {
        (0x80, 6 * (INDEX + 1))
    } else {
        (0x84, 6 * (INDEX - 4))
    };
    let gx = c.gpr[9];
    let addr = gx.wrapping_add(offset);
    let old = word(m, addr)?;
    if INDEX == 7 {
        m.ram(gx.wrapping_add(DIRTY), 4)?;
    }
    let value = (old & !(63 << shift)) | ((c.gpr[6] & 63) << shift);
    m.write_u32(addr, value).unwrap();
    if INDEX == 7 {
        return mark(c, m);
    }
    c.gpr[0] = value;
    Some(0x801c_4a04)
}

pub(super) fn mark(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[9].wrapping_add(DIRTY);
    let flags = word(m, addr)? | 0x0400_0000;
    m.write_u32(addr, flags).unwrap();
    c.gpr[0] = flags;
    Some(c.lr & !3)
}

pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let mode = gx.wrapping_add(MODE);
    let flags = gx.wrapping_add(DIRTY);
    let value = (word(m, mode)? & !15) | (c.gpr[3] & 15);
    let pending = word(m, flags)? | 0x0200_0004;
    m.write_u32(mode, value).unwrap();
    m.write_u32(flags, pending).unwrap();
    c.gpr[4] = gx;
    c.gpr[0] = pending;
    Some(c.lr & !3)
}

pub(super) fn misc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    m.ram(gx, 6)?;
    let count = c.gpr[4] as u16;
    let empty = u16::from(count == 0);
    m.write_u16(gx + 4, count).unwrap();
    m.write_u16(gx, empty).unwrap();
    m.write_u16(gx + 2, 1).unwrap();
    c.gpr[5] = gx;
    c.gpr[0] = 1;
    c.gpr[3] = empty.into();
    branch(c, count.cmp(&0), count == 0, c.lr & !3, 36)
}
