//! Ambient, material and channel-control state with ordered dirty updates.
use super::*;

pub(super) fn load<const INDEX: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let rgba = word(m, c.gpr[4])?;
    c.gpr[7] = rgba;
    c.gpr[8] = INDEX;
    Some(TARGET)
}

pub(super) fn color<const MATERIAL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let index = c.gpr[8];
    let base = gx.wrapping_add(index << 2);
    let dst = base.wrapping_add(if MATERIAL { 0xb0 } else { 0xa8 });
    let flags = gx.wrapping_add(DIRTY);
    let mask = shift(if MATERIAL { 0x400 } else { 0x100 }, index);
    let old = word(m, flags)?;
    m.ram(dst, 4)?;
    m.write_u32(flags, old | mask).unwrap();
    m.write_u32(dst, c.gpr[7]).unwrap();
    c.gpr[6] = gx;
    c.gpr[3] = base;
    c.gpr[0] = old | mask;
    c.gpr[5] = old;
    c.gpr[4] = mask;
    Some(c.lr & !3)
}

pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let mode = gx.wrapping_add(0x254);
    let flags = gx.wrapping_add(DIRTY);
    let value = (word(m, mode)? & !0x70) | ((c.gpr[3] & 7) << 4);
    let pending = word(m, flags)? | 0x0100_0004;
    m.write_u32(mode, value).unwrap();
    m.write_u32(flags, pending).unwrap();
    c.gpr[4] = gx;
    c.gpr[0] = pending;
    Some(c.lr & !3)
}

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[9] as i32;
    c.gpr[10] = ((c.gpr[4] & 1) << 1) | (c.gpr[6] & 1) | ((c.gpr[5] & 1) << 6);
    c.gpr[11] = c.gpr[3] & 3;
    branch(c, mode.cmp(&0), mode != 0, 0x801c_6b10, 28)
}

struct Lighting {
    lights: u32,
    diffuse: u32,
    attenuation: u32,
}

impl Lighting {
    fn pack(&self, base: u32) -> u32 {
        (base & !0x7fbc)
            | ((self.diffuse & 3) << 7)
            | (u32::from(self.attenuation != 2) << 9)
            | (u32::from(self.attenuation != 0) << 10)
            | ((self.lights & 15) << 2)
            | ((self.lights & 0xf0) << 7)
    }
}

pub(super) fn control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let light = Lighting {
        lights: c.gpr[7],
        diffuse: c.gpr[8],
        attenuation: c.gpr[9],
    };
    let value = light.pack(c.gpr[10]);
    let index = c.gpr[11];
    let slot = gx.wrapping_add(index << 2).wrapping_add(0xb8);
    let flags = gx.wrapping_add(DIRTY);
    m.ram(flags, 4)?;
    store(m, slot, value)?;
    // The indexed channel store can reach the same physical word.
    let old = word(m, flags).unwrap();
    let bits = old | shift(0x1000, index);
    m.write_u32(flags, bits).unwrap();
    c.gpr[5] = gx;
    c.gpr[4] = old;
    c.gpr[0] = bits;
    c.gpr[10] = value;
    carry(c, light.attenuation <= 2);
    let channel = c.gpr[3] as i32;
    branch(c, channel.cmp(&4), channel != 4, 0x801c_6b78, 84)
}

pub(super) fn alpha<const SECOND: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = c.gpr[5];
    let addr = gx.wrapping_add(if SECOND { 0xc4 } else { 0xc0 });
    let flags = gx.wrapping_add(DIRTY);
    let value = word(m, flags)? | if SECOND { 0xa000 } else { 0x5000 };
    store(m, addr, c.gpr[10])?;
    m.write_u32(flags, value).unwrap();
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn paired(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let channel = c.gpr[3] as i32;
    branch(c, channel.cmp(&5), channel != 5, c.lr & !3, 8)
}
