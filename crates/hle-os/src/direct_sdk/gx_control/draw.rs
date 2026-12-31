//! Primitive submission and packed raster state.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = frame_pointer(c, m, 32, state_slot(c))?;
    let flags = gx.wrapping_add(DIRTY);
    m.ram(flags, 4)?;
    push::<32, 28>(c, m)?;
    let value = word(m, flags).unwrap() as i32;
    c.gpr[31] = gx;
    c.gpr[30] = c.gpr[5];
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    c.gpr[0] = value as u32;
    branch(c, value.cmp(&0), value == 0, 0x801c_55ac, 56)
}

pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[31])? as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, 0x801c_568c, 12)
}

pub(super) fn emit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 40)?;
    m.write_u8(FIFO, (c.gpr[29] | c.gpr[28]) as u8).unwrap();
    m.write_u16(FIFO, c.gpr[30] as u16).unwrap();
    c.gpr[3] = DEVICE;
    pop::<32, 28>(c, m)
}

struct RasterSize {
    size: u32,
    offset: u32,
}
impl RasterSize {
    fn pack(&self, word: u32, point: bool) -> u32 {
        let (size, offset) = if point { (8, 19) } else { (0, 16) };
        (word & !((255 << size) | (7 << offset)))
            | ((self.size & 255) << size)
            | ((self.offset & 7) << offset)
    }
}

pub(super) fn size<const POINT: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    m.ram(gx, 0x80)?;
    let raster = RasterSize {
        size: c.gpr[3],
        offset: c.gpr[4],
    };
    let value = raster.pack(word(m, gx + 0x7c)?, POINT);
    m.write_u32(gx + 0x7c, value).unwrap();
    bp(m, value);
    m.write_u16(gx + 2, 0).unwrap();
    c.gpr[8] = gx;
    c.gpr[5] = DEVICE;
    c.gpr[6] = 97;
    c.gpr[0] = 0;
    c.gpr[7] = value;
    c.gpr[3] = value;
    Some(c.lr & !3)
}

pub(super) fn offsets(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let base = gx.wrapping_add(c.gpr[3] << 2);
    let slot = base.wrapping_add(0x108);
    let flag = gx.wrapping_add(2);
    m.ram(flag, 2)?;
    let value = (word(m, slot)? & !0xc0000) | ((c.gpr[4] & 1) << 18) | ((c.gpr[5] & 1) << 19);
    m.write_u32(slot, value).unwrap();
    bp(m, value);
    m.write_u16(flag, 0).unwrap();
    c.gpr[9] = gx;
    c.gpr[0] = 0;
    c.gpr[6] = DEVICE;
    c.gpr[3] = value;
    c.gpr[8] = base;
    c.gpr[7] = value;
    Some(c.lr & !3)
}

pub(super) fn cull(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let mode = gx.wrapping_add(MODE);
    let dirty = gx.wrapping_add(DIRTY);
    let face = ((c.gpr[3] >> 1) & 1) | ((c.gpr[3] & 1) << 1);
    let value = (word(m, mode)? & !0xc000) | (face << 14);
    let bits = word(m, dirty)? | 4;
    m.write_u32(mode, value).unwrap();
    m.write_u32(dirty, bits).unwrap();
    c.gpr[4] = gx;
    c.gpr[5] = face;
    c.gpr[0] = bits;
    Some(c.lr & !3)
}

pub(super) fn planar(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let mode = gx.wrapping_add(MODE);
    let flag = gx.wrapping_add(2);
    m.ram(flag, 2)?;
    let value = (word(m, mode)? & !0x80000) | ((c.gpr[3] & 1) << 19);
    m.write_u32(mode, value).unwrap();
    bp(m, 0xfe08_0000);
    bp(m, value);
    m.write_u16(flag, 0).unwrap();
    c.gpr[7] = gx;
    c.gpr[5] = DEVICE;
    c.gpr[6] = 97;
    c.gpr[4] = 0xfe08_0000;
    c.gpr[0] = 0;
    c.gpr[3] = value;
    Some(c.lr & !3)
}
