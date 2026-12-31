//! Level-of-detail clamping and single-precision fixed-point fields.
use super::*;

fn condition(c: &mut Cpu, value: f64, bound: [f64; 2]) -> u32 {
    let code = fp::compare(value, bound[0]);
    c.fpr[0] = bound;
    c.cr = (c.cr & 0x0fff_ffff) | (code << 28);
    c.fpscr = (c.fpscr & !0xf000) | (code << 12);
    code
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let low = constant(c, m, 0x4e78)?;
    let sp = c.gpr[1].wrapping_sub(16);
    store(m, sp, c.gpr[1])?;
    c.gpr[1] = sp;
    let code = condition(c, c.fpr[3][0], low);
    Some(if code != 8 { 0x801c_7008 } else { c.pc + 16 })
}

pub(super) fn limit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let high = constant(c, m, 0x4e70)?;
    if condition(c, c.fpr[3][0], high) == 4 {
        c.cr |= 2 << 28;
    }
    Some(c.pc + 12)
}

fn fixed(scale: f64, value: f64) -> [f64; 2] {
    let v = product(scale, value);
    [f64::from_bits(fp::to_int_bits(v, 1)), v]
}

pub(super) fn bias(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let scale = constant(c, m, 0x4e6c)?;
    let min = constant(c, m, 0x4e68)?;
    let obj = c.gpr[3];
    let old = word(m, obj)?;
    let temp = c.gpr[1].wrapping_add(8);
    let table = c.gpr[13].wrapping_sub(0x6088);
    let index = table.wrapping_add(c.gpr[4]);
    m.ram(index, 1)?;
    m.ram(temp, 8)?;
    let pair = fixed(scale[0], c.fpr[3][0]);
    m.write_u64(temp, pair[0].to_bits()).unwrap();
    let value = word(m, temp + 4).unwrap();
    let linear = c.gpr[5].wrapping_sub(1).leading_zeros();
    let first = (old & !0x1_fe10) | ((value & 255) << 9) | ((linear >> 1) & 16);
    m.write_u32(obj, first).unwrap();
    // A mirrored table byte can observe the first mode store.
    let filter = byte(m, index).unwrap();
    let next = (first & !0x1e0) | ((filter & 7) << 5) | (u32::from(c.gpr[7] == 0) << 8);
    let mode = (next & !0x003e_0000) | ((c.gpr[8] & 3) << 19) | ((c.gpr[6] & 1) << 21);
    m.write_u32(obj, mode).unwrap();
    c.fpr[4] = scale;
    c.fpr[3] = pair;
    c.gpr[0] = mode;
    c.gpr[9] = linear;
    c.gpr[10] = next;
    c.gpr[5] = table;
    c.gpr[7] = value;
    c.gpr[4] = filter;
    let code = condition(c, c.fpr[1][0], min);
    Some(if code != 8 { 0x801c_7080 } else { c.pc + 92 })
}

pub(super) fn upper<const R: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let high = constant(c, m, 0x4e64)?;
    let code = condition(c, c.fpr[R][0], high);
    Some(if code != 4 { TARGET } else { c.pc + 12 })
}

pub(super) fn minimum(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let scale = constant(c, m, 0x4e88)?;
    let min = constant(c, m, 0x4e68)?;
    let pair = fixed(scale[0], c.fpr[1][0]);
    let temp = c.gpr[1].wrapping_add(8);
    m.ram(temp, 8)?;
    m.write_u64(temp, pair[0].to_bits()).unwrap();
    c.gpr[4] = word(m, temp + 4).unwrap();
    c.fpr[3] = scale;
    c.fpr[1] = pair;
    let code = condition(c, c.fpr[2][0], min);
    Some(if code != 8 { 0x801c_70b8 } else { c.pc + 32 })
}

pub(super) fn maximum(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let scale = constant(c, m, 0x4e88)?;
    let addr = c.gpr[3].wrapping_add(4);
    let old = word(m, addr)?;
    let temp = c.gpr[1].wrapping_add(8);
    m.ram(temp, 8)?;
    let pair = fixed(scale[0], c.fpr[2][0]);
    m.write_u64(temp, pair[0].to_bits()).unwrap();
    let value = word(m, temp + 4).unwrap();
    let mode = (old & 0xffff_0000) | (c.gpr[4] & 255) | ((value & 255) << 8);
    m.write_u32(addr, mode).unwrap();
    c.fpr[0] = pair;
    c.gpr[0] = mode;
    c.gpr[4] = value;
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(c.lr & !3)
}
