//! Texture tile dimensions and single-level storage size.
use super::*;

pub(super) fn format(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let fmt = c.gpr[5];
    branch(c, fmt.cmp(&60), fmt > 60, 0x801c_6be4, 8)
}

pub(super) fn lookup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[5] << 2;
    let dest = word(m, 0x8034_11d8u32.wrapping_add(offset))?;
    c.gpr[8] = dest;
    c.gpr[0] = offset;
    c.ctr = dest;
    Some(dest & !3)
}

pub(super) fn tile<const WIDTH: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[10] = WIDTH;
    c.gpr[0] = 2;
    Some(0x801c_6bec)
}

pub(super) fn wide<const FIRST: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let format = c.gpr[5];
    if FIRST {
        branch(c, format.cmp(&6), format == 6, 0x801c_6bfc, 8)
    } else {
        branch(c, format.cmp(&22), format != 22, 0x801c_6c04, 8)
    }
}

pub(super) fn double(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = 64;
    Some(0x801c_6c08)
}

pub(super) fn levels<const SMALL: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if SMALL {
        c.gpr[11] = 32;
    }
    let mip = c.gpr[6];
    branch(
        c,
        mip.cmp(&1),
        mip != 1,
        0x801c_6c90,
        if SMALL { 12 } else { 8 },
    )
}

struct TileCount {
    tiles: u32,
    carry: bool,
}

impl TileCount {
    fn new(pixels: u32, exponent: u32) -> Self {
        let n = exponent & 63;
        let rounded = pixels.wrapping_add(shift(1, n)).wrapping_sub(1);
        let lost = rounded & shift(1, n).wrapping_sub(1);
        Self {
            tiles: ((rounded as i32) >> n.min(31)) as u32,
            carry: (rounded as i32) < 0 && lost != 0,
        }
    }
}

pub(super) fn size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let x = TileCount::new(c.gpr[3], c.gpr[10]);
    let y = TileCount::new(c.gpr[4], c.gpr[0]);
    let row = c.gpr[11].wrapping_mul(x.tiles);
    let bytes = row.wrapping_mul(y.tiles);
    c.gpr[6] = 1;
    c.gpr[5] = x.tiles;
    c.gpr[3] = bytes;
    c.gpr[4] = row;
    c.gpr[0] = y.tiles;
    c.gpr[12] = bytes;
    carry(c, y.carry);
    Some(c.lr & !3)
}
