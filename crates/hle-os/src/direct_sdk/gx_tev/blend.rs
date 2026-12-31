//! Color and alpha combiners for a single texture stage.
use super::*;

pub(super) fn mask<const UPDATE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let addr = gx.wrapping_add(0x174);
    let mut v = word(m, addr)?;
    if UPDATE {
        v = replace(v, 255, c.gpr[3]);
        m.write_u32(addr, v).unwrap();
        c.gpr[7] = gx;
        c.gpr[6] = v;
        c.gpr[5] = 97;
    } else {
        c.gpr[5] = gx;
    }
    bp(m, v);
    marker.clear(m);
    c.gpr[3] = v;
    c.gpr[4] = DEVICE;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
pub(super) fn preset(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = 0x8034_1400;
    let stage = c.gpr[3] as i32;
    branch(c, stage.cmp(&0), stage != 0, 0x801c_8278, 16)
}
pub(super) fn tables(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[4] << 2;
    c.gpr[6] = index;
    c.gpr[4] = c.gpr[5];
    c.gpr[0] = c.gpr[5].wrapping_add(40);
    c.gpr[8] = c.gpr[5].wrapping_add(index);
    c.gpr[9] = c.gpr[0].wrapping_add(index);
    Some(0x801c_828c)
}

struct Stage {
    gx: u32,
    base: u32,
}
impl Stage {
    fn read(c: &Cpu, m: &Mem) -> Option<Self> {
        let gx = state(c, m)?;
        Some(Self {
            gx,
            base: gx.wrapping_add(c.gpr[3] << 2),
        })
    }
}
pub(super) fn apply(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let Stage { gx, base } = Stage::read(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let ca = base.wrapping_add(0x180);
    let aa = base.wrapping_add(0x1c0);
    let color = replace(word(m, ca)?, 0xff_ffff, word(m, c.gpr[8])?);
    m.ram(aa, 4)?;
    m.ram(c.gpr[9], 4)?;
    bp(m, color);
    m.write_u32(ca, color).unwrap();
    // The alpha lookup may alias the newly committed color word.
    let input = word(m, c.gpr[9]).unwrap();
    let alpha = replace(word(m, aa).unwrap(), 0xff_fff0, input);
    bp(m, alpha);
    m.write_u32(aa, alpha).unwrap();
    marker.clear(m);
    c.gpr[0] = 0;
    c.gpr[3] = input;
    c.gpr[4] = DEVICE;
    c.gpr[5] = 97;
    c.gpr[6] = base;
    c.gpr[7] = gx;
    c.gpr[8] = alpha;
    Some(c.lr & !3)
}
pub(super) fn inputs<const ALPHA: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let Stage { gx, base } = Stage::read(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let addr = base.wrapping_add(if ALPHA { 0x1c0 } else { 0x180 });
    let bits = if ALPHA { 3 } else { 4 };
    let mut combiner = word(m, addr)?;
    for i in 0..4 {
        let shift = 16 - bits * (i + 1);
        combiner = replace(combiner, ((1 << bits) - 1) << shift, c.gpr[4 + i] << shift);
    }
    bp(m, combiner);
    m.write_u32(addr, combiner).unwrap();
    marker.clear(m);
    c.gpr[0] = 0;
    c.gpr[3] = DEVICE;
    c.gpr[8] = 97;
    c.gpr[9] = combiner;
    c.gpr[10] = base;
    c.gpr[11] = gx;
    Some(c.lr & !3)
}
pub(super) fn operation<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let Stage { gx, base } = Stage::read(c, m)?;
    let v = word(m, base.wrapping_add(OFF))?;
    let mode = c.gpr[4] as i32;
    c.gpr[0] = c.gpr[3] << 2;
    c.gpr[10] = gx;
    c.gpr[9] = base;
    c.gpr[11] = replace(v, 1 << 18, c.gpr[4] << 18);
    branch(c, mode.cmp(&1), mode > 1, c.pc + 40, 28)
}
pub(super) fn bias(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = replace(
        c.gpr[11],
        0x33_0000,
        ((c.gpr[6] & 3) << 20) | ((c.gpr[5] & 3) << 16),
    );
    Some(c.pc + 20)
}
pub(super) fn output<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[9].wrapping_add(OFF);
    let marker = Marker::checked(m, c.gpr[10])?;
    m.ram(addr, 4)?;
    let v = replace(
        c.gpr[11],
        0xc8_0000,
        ((c.gpr[7] & 1) << 19) | (c.gpr[8] << 22),
    );
    bp(m, v);
    m.write_u32(addr, v).unwrap();
    marker.clear(m);
    c.gpr[0] = 0;
    c.gpr[3] = DEVICE;
    c.gpr[11] = v;
    Some(c.lr & !3)
}
