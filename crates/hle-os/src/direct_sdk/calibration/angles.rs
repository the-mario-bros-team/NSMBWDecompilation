//! Sensor angle calls and floating-point frame. Singles set both lanes,
//! while a double load or a move changes only the first lane.
use super::{call, compare, signed, word, Cpu, Mem};
use guest_cpu::{
    fp::{self, round_single as round},
    MSR_FP, MSR_FP_FORCE,
};

const ATAN: u32 = 0x802e_7c14;
const TAN: u32 = 0x802e_8590;

pub(super) fn available(c: &Cpu) -> Option<()> {
    (c.msr & (MSR_FP | MSR_FP_FORCE) != 0).then_some(())
}

pub(super) fn single(m: &Mem, a: u32) -> Option<f64> {
    Some(f64::from_bits(fp::single_to_double(word(m, a)?)))
}

pub(super) fn double(m: &Mem, a: u32) -> Option<f64> {
    Some(f64::from_be_bytes(m.ram(a, 8)?.try_into().ok()?))
}

// Callers check all the involved RAM ranges before the first store.
pub(super) fn put(m: &mut Mem, a: u32, value: f64) {
    m.write_u32(a, fp::double_to_single(value.to_bits()))
        .unwrap();
}

// The CPU uses the first NaN payload when both inputs are NaNs. A host
// add or multiply may commute its operands during register allocation.
pub(super) fn add(a: f64, b: f64) -> f64 {
    round(if a.is_nan() { a } else { a + b })
}

pub(super) fn mul(a: f64, b: f64) -> f64 {
    round(if a.is_nan() { a } else { a * fp::force25(b) })
}

pub(super) fn save(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    if c.gqr(0) & 7 >= 4 {
        return None;
    }
    let start = c.gpr[1].wrapping_add(0xd0);
    m.ram(start, 64)?;
    for i in (0..4).rev() {
        let reg = c.fpr[28 + i];
        let addr = start + 16 * i as u32;
        m.write_u64(addr, reg[0].to_bits()).unwrap();
        put(m, addr + 8, reg[0]);
        put(m, addr + 12, reg[1]);
    }
    call(c, 0x802d_cd44, c.pc + 36)
}

pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    if (c.gqr(0) >> 16) & 7 >= 4 {
        return None;
    }
    let start = c.gpr[1].wrapping_add(0xd0);
    m.ram(start, 64)?;
    for i in (0..4).rev() {
        let addr = start + 16 * i as u32;
        c.fpr[28 + i] = [double(m, addr).unwrap(), single(m, addr + 12).unwrap()];
    }
    c.gpr[11] = start;
    call(c, 0x802d_cd90, c.pc + 40)
}

pub(super) fn averages(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let scale = single(m, c.gpr[2].wrapping_sub(0x4d84))?;
    let reference = double(m, c.gpr[2].wrapping_sub(0x4d78))?;
    c.fpr[0] = [scale; 2];
    c.fpr[1][0] = reference;
    for reg in &mut c.fpr[30..32] {
        *reg = [mul(reg[0], scale); 2];
    }
    call(c, ATAN, c.pc + 20)
}

pub(super) fn angle<const X: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[2].wrapping_sub(if X { 0x4d80 } else { 0x4d70 });
    let numerator = single(m, base)?;
    let denominator = single(m, base.wrapping_add(4))?;
    c.fpr[29] = [round(c.fpr[1][0]); 2];
    c.fpr[2] = [numerator; 2];
    c.fpr[0] = [denominator; 2];
    let average = c.fpr[if X { 30 } else { 31 }][0];
    c.fpr[1] = [round(add(numerator, average) / denominator); 2];
    call(c, ATAN, c.pc + 24)
}

pub(super) fn delta_x(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let reference = double(m, c.gpr[2].wrapping_sub(0x4d68))?;
    let x = round(c.fpr[1][0]);
    c.fpr[0] = [x; 2];
    c.fpr[1][0] = reference;
    c.fpr[28] = [round(x - c.fpr[29][0]); 2];
    call(c, ATAN, c.pc + 16)
}

pub(super) fn delta_y(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let y = round(c.fpr[1][0]);
    c.fpr[0] = [y; 2];
    c.fpr[1][0] = c.fpr[28][0];
    c.fpr[29] = [round(y - c.fpr[29][0]); 2];
    c.gpr[16] = c.gpr[26] << 2;
    c.gpr[17] = c.gpr[30];
    call(c, TAN, c.pc + 24)
}

pub(super) fn offset_x(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let gain = single(m, c.gpr[2].wrapping_sub(0x4d60))?;
    let scale = single(m, c.gpr[2].wrapping_sub(0x4d7c))?;
    let dst = c.gpr[17].wrapping_add(c.gpr[16]);
    m.ram(dst, 4)?;
    let tangent = round(c.fpr[1][0]);
    let adjusted = mul(gain, tangent);
    let result = mul(scale, adjusted);
    c.fpr[0] = [result; 2];
    c.fpr[1][0] = c.fpr[29][0];
    c.fpr[2] = [adjusted; 2];
    c.fpr[3] = [tangent; 2];
    c.gpr[15] = c.gpr[30].wrapping_add(16);
    put(m, dst, result);
    call(c, TAN, c.pc + 36)
}

pub(super) fn offset_y(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let gain = single(m, c.gpr[2].wrapping_sub(0x4d60))?;
    let scale = single(m, c.gpr[2].wrapping_sub(0x4d6c))?;
    let dst = c.gpr[15].wrapping_add(c.gpr[16]);
    m.ram(dst, 4)?;
    let tangent = round(c.fpr[1][0]);
    let adjusted = mul(gain, tangent);
    let result = mul(scale, adjusted);
    c.fpr[0] = [result; 2];
    c.fpr[1][0] = c.fpr[30][0];
    c.fpr[2][0] = c.fpr[31][0];
    c.fpr[3] = [adjusted; 2];
    c.fpr[4] = [tangent; 2];
    put(m, dst, result);
    c.gpr[3] = c.gpr[31].wrapping_add(0x130);
    c.cr |= 1 << 25;
    Some(c.pc + 40)
}

pub(super) fn delta_report(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[1][0] = c.fpr[28][0];
    c.fpr[2][0] = c.fpr[29][0];
    c.gpr[3] = c.gpr[31].wrapping_add(0x150);
    c.cr |= 1 << 25;
    Some(c.pc + 16)
}

pub(super) fn offset_report(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let x = single(m, c.gpr[17].wrapping_add(c.gpr[16]))?;
    let y = single(m, c.gpr[15].wrapping_add(c.gpr[16]))?;
    c.fpr[1] = [x; 2];
    c.fpr[2] = [y; 2];
    c.gpr[3] = c.gpr[31].wrapping_add(0x170);
    c.cr |= 1 << 25;
    Some(c.pc + 16)
}

pub(super) fn slope<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sp = c.gpr[1];
    let slot = c.gpr[16];
    let index = if FIRST { 0 } else { (c.gpr[15] & 255) * 4 };
    let y = if FIRST {
        sp.wrapping_add(0x38)
    } else {
        c.gpr[23]
    };
    let x = if FIRST {
        sp.wrapping_add(0x48)
    } else {
        c.gpr[24]
    };
    let cy = c.gpr[20].wrapping_add(slot);
    let cx = c.gpr[21].wrapping_add(slot);
    for addr in [cy, cx, y.wrapping_add(index), x.wrapping_add(index)] {
        m.ram(addr, 4)?;
    }
    if FIRST {
        let base = c.gpr[2];
        let seed = single(m, base.wrapping_sub(0x4d88))?;
        let total = c.gpr[30].wrapping_add(64);
        let dst = total.wrapping_add(slot);
        m.ram(dst, 4)?;
        m.ram(base.wrapping_sub(0x4d5c), 20)?;
        put(m, dst, seed);
        c.fpr[29][0] = double(m, base.wrapping_sub(0x4d50)).unwrap();
        c.fpr[31] = [single(m, base.wrapping_sub(0x4d5c)).unwrap(); 2];
        c.fpr[30] = [single(m, base.wrapping_sub(0x4d58)).unwrap(); 2];
        c.gpr[15] = 0;
        c.gpr[17] = sp.wrapping_add(0x28);
        c.gpr[18] = sp.wrapping_add(0x18);
        c.gpr[22..27].copy_from_slice(&[total, y, x, sp.wrapping_add(8), sp.wrapping_add(16)]);
    }
    let origin_y = single(m, cy).unwrap();
    let point_y = single(m, y.wrapping_add(index)).unwrap();
    let point_x = single(m, x.wrapping_add(index)).unwrap();
    let origin_x = single(m, cx).unwrap();
    let dy = round(point_y - origin_y);
    let dx = round(point_x - origin_x);
    c.gpr[19] = index;
    c.fpr[3] = [point_y; 2];
    c.fpr[2] = [dy; 2];
    c.fpr[0] = [dx; 2];
    c.fpr[1] = [round(dy / dx); 2];
    call(c, ATAN, c.pc + if FIRST { 88 } else { 36 })
}

pub(super) fn reference(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let index = (c.gpr[15] & 255) * 2;
    let y = signed(m, c.gpr[25].wrapping_add(index))? ^ 0x8000_0000;
    let x = signed(m, c.gpr[26].wrapping_add(index))? ^ 0x8000_0000;
    let scratch = c.gpr[1].wrapping_add(0x78);
    let dst = c.gpr[17].wrapping_add(c.gpr[19]);
    m.ram(scratch, 16)?;
    m.ram(dst, 4)?;
    m.write_u32(scratch + 4, y).unwrap();
    m.write_u32(scratch + 12, x).unwrap();
    let bias = c.fpr[29][0];
    let dy = round(round(double(m, scratch).unwrap() - bias) - c.fpr[31][0]);
    let dx = round(round(double(m, scratch + 8).unwrap() - bias) - c.fpr[30][0]);
    let measured = round(c.fpr[1][0]);
    put(m, dst, measured);
    c.gpr[3] = y;
    c.gpr[0] = x;
    c.fpr[2] = [measured; 2];
    c.fpr[0] = [dx; 2];
    c.fpr[1] = [round(dy / dx); 2];
    call(c, ATAN, c.pc + 68)
}

pub(super) fn accumulate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let i = c.gpr[19];
    let angle = single(m, c.gpr[17].wrapping_add(i))?;
    let dst = c.gpr[22].wrapping_add(c.gpr[16]);
    let total = single(m, dst)?;
    let other = c.gpr[18].wrapping_add(i);
    m.ram(other, 4)?;
    let reference = round(c.fpr[1][0]);
    let delta = round(angle - reference);
    let sum = add(total, delta);
    put(m, other, reference);
    put(m, dst, sum);
    c.fpr[2] = [reference; 2];
    c.fpr[1] = [delta; 2];
    c.fpr[0] = [sum; 2];
    let next = c.gpr[15].wrapping_add(1);
    c.gpr[15] = next;
    compare(c, next.cmp(&4));
    Some(if next < 4 { 0x801e_5d4c } else { c.pc + 40 })
}

pub(super) fn roll(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[30].wrapping_add(64);
    let dst = base.wrapping_add(c.gpr[29]);
    let scale = single(m, c.gpr[2].wrapping_sub(0x4d84))?;
    let result = mul(single(m, dst)?, scale);
    put(m, dst, result);
    c.gpr[4] = base;
    c.gpr[3] = c.gpr[31].wrapping_add(0x1c0);
    c.fpr[0] = [scale; 2];
    c.fpr[1] = [result; 2];
    c.cr |= 1 << 25;
    Some(c.pc + 28)
}
