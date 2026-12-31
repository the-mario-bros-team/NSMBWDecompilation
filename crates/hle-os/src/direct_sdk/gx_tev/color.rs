//! Constant colors, swap tables and depth-texture inputs.
use super::*;
struct ColorPair {
    red_alpha: u32,
    blue_green: u32,
}
impl ColorPair {
    fn new(index: u32, rgba: u32, constant: bool) -> Self {
        let [r, g, b, a] = rgba.to_be_bytes().map(u32::from);
        let tag = (0xe000_0000u32.wrapping_add(index << 25)) | ((constant as u32) << 23);
        Self {
            red_alpha: tag | r | (a << 12),
            blue_green: tag | 0x0100_0000 | b | (g << 12),
        }
    }
}
pub(super) fn set<const CONSTANT: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let rgba = word(m, c.gpr[4])?;
    let pair = ColorPair::new(c.gpr[3], rgba, CONSTANT);
    bp(m, pair.red_alpha);
    bp(m, pair.blue_green);
    if CONSTANT {
        c.gpr[9] = rgba;
        c.gpr[8] = pair.red_alpha;
        c.gpr[7] = 8;
    } else {
        bp(m, pair.blue_green);
        bp(m, pair.blue_green);
        c.gpr[8] = rgba;
        c.gpr[7] = pair.red_alpha;
    }
    c.gpr[6] = pair.blue_green;
    c.gpr[5] = 97;
    c.gpr[4] = DEVICE;
    c.gpr[3] = gx;
    c.gpr[0] = 0;
    marker.clear(m);
    Some(c.lr & !3)
}

pub(super) fn pair(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let stage = c.gpr[3];
    c.gpr[0] = (stage << 1) & !3;
    c.gpr[5] = gx;
    c.gpr[3] = gx.wrapping_add(c.gpr[0]);
    branch(c, (stage & 1).cmp(&0), stage & 1 == 0, c.pc + 36, 20)
}
pub(super) fn odd<const SHIFT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x200);
    let v = replace(word(m, addr)?, 31 << SHIFT, c.gpr[4] << SHIFT);
    m.write_u32(addr, v).unwrap();
    c.gpr[0] = v;
    Some(c.pc + 28)
}
pub(super) fn publish<const SHIFT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x200);
    let marker = Marker::checked(m, c.gpr[5])?;
    let mut v = word(m, addr)?;
    if SHIFT != 0 {
        v = replace(v, 31 << SHIFT, c.gpr[4] << SHIFT);
        m.write_u32(addr, v).unwrap();
    }
    bp(m, v);
    marker.clear(m);
    c.gpr[3] = v;
    c.gpr[4] = DEVICE;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
fn swap_word(old: u32, first: u32, second: u32) -> u32 {
    replace(old, 15, (first & 3) | (second << 2))
}
pub(super) fn swap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let stage = gx.wrapping_add(c.gpr[3] << 2);
    let addr = stage.wrapping_add(0x1c0);
    let v = swap_word(word(m, addr)?, c.gpr[4], c.gpr[5]);
    m.write_u32(addr, v).unwrap();
    bp(m, v);
    marker.clear(m);
    c.gpr[9] = gx;
    c.gpr[8] = stage;
    c.gpr[7] = v;
    c.gpr[6] = DEVICE;
    c.gpr[3] = v;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
pub(super) fn table(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(16);
    let frame = m.ram(sp, 16)?;
    let ptr = m.ram(slot(c), 4)?;
    // Do not speculate about a state pointer redirected by a frame save.
    if frame.iter().any(|x| ptr.iter().any(|y| std::ptr::eq(x, y))) {
        return None;
    }
    let gx = state(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let offset = c.gpr[3] << 3;
    let addr = gx.wrapping_add(0x200).wrapping_add(offset);
    m.ram(addr, 8)?;
    m.write_u32(sp, c.gpr[1]).unwrap();
    m.write_u32(sp + 12, c.gpr[31]).unwrap();
    m.write_u32(sp + 8, c.gpr[30]).unwrap();
    let first = swap_word(word(m, addr).unwrap(), c.gpr[4], c.gpr[5]);
    m.write_u32(addr, first).unwrap();
    bp(m, first);
    let second = swap_word(word(m, addr + 4).unwrap(), c.gpr[6], c.gpr[7]);
    m.write_u32(addr + 4, second).unwrap();
    bp(m, second);
    marker.clear(m);
    c.gpr[31] = word(m, sp + 12).unwrap();
    c.gpr[30] = word(m, sp + 8).unwrap();
    c.gpr[12] = c.gpr[3] << 1;
    c.gpr[11] = offset;
    c.gpr[10] = first;
    c.gpr[9] = 97;
    c.gpr[8] = DEVICE;
    c.gpr[4] = offset.wrapping_add(4);
    c.gpr[3] = second;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
pub(super) fn alpha(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let v = 0xf300_0000
        | (c.gpr[4] & 255)
        | ((c.gpr[7] & 255) << 8)
        | ((c.gpr[3] & 7) << 16)
        | ((c.gpr[6] & 7) << 19)
        | ((c.gpr[5] & 3) << 22);
    bp(m, v);
    marker.clear(m);
    c.gpr[8] = DEVICE;
    c.gpr[0] = 0;
    c.gpr[9] = v;
    c.gpr[4] = gx;
    Some(c.lr & !3)
}
pub(super) fn depth(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = 0xf400_0000 | (c.gpr[5] & 0xff_ffff);
    c.gpr[0] = 0xf4;
    let format = c.gpr[4] as i32;
    branch(c, format.cmp(&17), format == 17, 0x801c_872c, 24)
}
pub(super) fn size<const SIZE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = SIZE;
    Some(0x801c_8748)
}
pub(super) fn submit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let v = 0xf500_0000 | (c.gpr[5] & 3) | ((c.gpr[3] & 3) << 2);
    bp(m, c.gpr[7]);
    bp(m, v);
    marker.clear(m);
    c.gpr[4] = DEVICE;
    c.gpr[0] = 0;
    c.gpr[6] = v;
    c.gpr[5] = 0xf5;
    c.gpr[3] = gx;
    Some(c.lr & !3)
}
