//! E1 light vectors, attenuation defaults and range tests.
use super::*;

pub(in crate::direct_sdk) mod record;

struct Vector([f64; 3]);

impl Vector {
    fn store(self, m: &mut Mem, addr: u32) {
        for (i, v) in self.0.into_iter().enumerate() {
            m.write_u32(addr + 4 * i as u32, fp::double_to_single(v.to_bits()))
                .unwrap();
        }
    }
}

pub(super) fn write<const OFFSET: u32, const COUNT: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let addr = c.gpr[3].wrapping_add(OFFSET);
    m.ram(addr, COUNT * 4)?;
    Vector([c.fpr[1][0], c.fpr[2][0], c.fpr[3][0]]).store(m, addr);
    if COUNT == 6 {
        Vector([c.fpr[4][0], c.fpr[5][0], c.fpr[6][0]]).store(m, addr + 12);
    }
    record::Light::observe(m, c.gpr[3]);
    Some(c.lr & !3)
}

// The inclusive checks combine the equality and range bits in CR0 only.
// FPSCR retains the original result, including unordered comparisons.
fn bounds(c: &mut Cpu, value: f64, threshold: [f64; 2], inclusive: u32) -> u32 {
    let code = fp::compare(value, threshold[0]);
    c.fpr[0] = threshold;
    c.fpscr = (c.fpscr & !0xf000) | (code << 12);
    let condition = code | if code & inclusive != 0 { 2 } else { 0 };
    c.cr = (c.cr & 0x0fff_ffff) | (condition << 28);
    code
}

pub(super) fn spot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let zero = after_store(m, c.gpr[2].wrapping_sub(0x4ec0), top.wrapping_sub(16), top)?;
    push::<16, 30>(c, m)?;
    bounds(c, c.fpr[1][0], single(zero), 8);
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    Some(c.pc + 40)
}

pub(super) fn maximum(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let max = constant(c, m, 0x4ebc)?;
    let code = bounds(c, c.fpr[1][0], max, 0);
    Some(if code != 4 { 0x801c_64ac } else { c.pc + 12 })
}

pub(super) fn angle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let scale = constant(c, m, 0x4eb8)?;
    let divisor = constant(c, m, 0x4eb4)?;
    let product = fp::round_single(scale[0] * fp::force25(c.fpr[1][0]));
    c.fpr[2] = scale;
    c.fpr[0] = divisor;
    c.fpr[1] = [fp::round_single(product / divisor[0]); 2];
    call(c, 0x802e_7fbc, c.pc + 20)
}

pub(super) fn round(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[5] = [fp::round_single(c.fpr[1][0]); 2];
    let mode = c.gpr[31] as i32;
    branch(c, mode.cmp(&1), mode == 1, 0x801c_64f8, 12)
}

pub(super) fn default_attenuation<const SPOT: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let zero = constant(c, m, 0x4ec0)?;
    let one = constant(c, m, 0x4ea8)?;
    let addr = if SPOT {
        m.ram(c.gpr[1], 24)?;
        c.gpr[30].wrapping_add(16)
    } else {
        c.gpr[3].wrapping_add(28)
    };
    m.ram(addr, 12)?;
    Vector([one[0], zero[0], zero[0]]).store(m, addr);
    record::Light::observe(m, if SPOT { c.gpr[30] } else { c.gpr[3] });
    if SPOT {
        c.fpr[1] = zero;
        c.fpr[3] = one;
        c.fpr[6][0] = zero[0];
        pop::<16, 30>(c, m)
    } else {
        c.fpr[3] = zero;
        c.fpr[5] = one;
        c.fpr[4][0] = zero[0];
        Some(c.lr & !3)
    }
}

pub(super) fn distance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let zero = constant(c, m, 0x4ec0)?;
    let code = bounds(c, c.fpr[1][0], zero, 0);
    Some(if code != 8 { 0x801c_6620 } else { c.pc + 12 })
}

pub(super) fn brightness<const HIGH: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let limit = constant(c, m, if HIGH { 0x4ea8 } else { 0x4ec0 })?;
    bounds(c, c.fpr[2][0], limit, if HIGH { 4 } else { 8 });
    Some(c.pc + 12)
}

pub(super) fn direction(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let addr = c.gpr[3].wrapping_add(52);
    m.ram(addr, 12)?;
    let vector = Vector([-c.fpr[1][0], -c.fpr[2][0], -c.fpr[3][0]]);
    [c.fpr[4][0], c.fpr[1][0], c.fpr[0][0]] = vector.0;
    vector.store(m, addr);
    record::Light::observe(m, c.gpr[3]);
    Some(c.lr & !3)
}

pub(super) fn color(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, c.gpr[4])?;
    store(m, c.gpr[3].wrapping_add(12), value)?;
    c.gpr[0] = value;
    record::Light::observe(m, c.gpr[3]);
    Some(c.lr & !3)
}
