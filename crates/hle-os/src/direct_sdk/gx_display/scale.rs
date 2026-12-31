//! Y scaling. Round each single operation, and keep the low double
//! and paired-single spill areas separate in the caller's frame.
use super::*;

const CONVERT: u32 = 0x802d_cc4c;

pub(super) fn unit<const LINES: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let bits = after_store(m, c.gpr[2].wrapping_sub(0x4ed0), top.wrapping_sub(16), top)?;
    if LINES {
        push::<16, 31>(c, m)?;
        c.gpr[31] = c.gpr[3];
    } else {
        push::<16, 32>(c, m)?;
    }
    c.fpr[0] = single(bits);
    c.fpr[1] = [fp::round_single(c.fpr[0][0] / c.fpr[1][0]); 2];
    call(c, CONVERT, c.pc + if LINES { 32 } else { 24 })
}

fn scaled(span: u32, divisor: u32) -> u32 {
    span.checked_div(divisor).unwrap_or(0).wrapping_add(1)
}

pub(super) fn lines<const RATIO: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let divisor = c.gpr[3] & 511;
    let span = c.gpr[if RATIO { 28 } else { 31 }].wrapping_sub(1) << 8;
    if RATIO {
        c.gpr[31] = span;
    }
    let range = divisor.wrapping_sub(129);
    c.gpr[0] = range;
    c.gpr[4] = divisor;
    c.gpr[3] = scaled(span, divisor);
    branch(
        c,
        range.cmp(&126),
        range > 126,
        if RATIO { 0x801c_5c88 } else { 0x801c_5b98 },
        32,
    )
}

pub(super) fn limit<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let lines = c.gpr[3];
    branch(c, lines.cmp(&1024), lines <= 1024, TARGET, 8)
}

pub(super) fn finish_lines(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = pop::<16, 31>(c, m)?;
    c.gpr[3] &= 65535;
    Some(target)
}

struct ScaleFrame {
    top: u32,
    base: u32,
}

impl ScaleFrame {
    fn checked(m: &Mem, base: u32) -> Option<Self> {
        m.ram(base, 120)?;
        Some(Self {
            top: base + 112,
            base,
        })
    }

    fn save(&self, c: &Cpu, m: &mut Mem) {
        for i in (28..=31).rev() {
            let addr = self.base + 48 + (i - 28) * 16;
            let [low, high] = c.fpr[i as usize].map(f64::to_bits);
            m.write_u64(addr, low).unwrap();
            m.write_u32(addr + 8, fp::double_to_single(low)).unwrap();
            m.write_u32(addr + 12, fp::double_to_single(high)).unwrap();
        }
    }

    fn convert(&self, m: &mut Mem, offset: u32, value: u32, bias: f64) -> f64 {
        let addr = self.base + offset;
        m.write_u32(addr, 0x4330_0000).unwrap();
        m.write_u32(addr + 4, value).unwrap();
        fp::round_single(f64::from_bits(m.read_u64(addr).unwrap()) - bias)
    }
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    // Integer quantization uses a different spill layout.
    if c.gqr(0) & 7 >= 4 {
        return None;
    }
    let frame = ScaleFrame::checked(m, c.gpr[1].wrapping_sub(112))?;
    let bias = c.gpr[2].wrapping_sub(0x4ec8);
    let unit = c.gpr[2].wrapping_sub(0x4ed0);
    m.ram(bias, 8)?;
    m.ram(unit, 4)?;
    m.write_u32(frame.base, frame.top).unwrap();
    let adjustment = f64::from_bits(m.read_u64(bias).unwrap());
    m.write_u32(frame.top + 4, c.lr).unwrap();
    let factor = single(word(m, unit).unwrap());
    frame.save(c, m);
    let target = frame.convert(m, 8, c.gpr[4], adjustment);
    let count = frame.convert(m, 16, c.gpr[3], adjustment);
    let ratio = fp::round_single(target / count);
    for i in (28..=31).rev() {
        m.write_u32(frame.base + 32 + (i - 28) * 4, c.gpr[i as usize])
            .unwrap();
    }
    c.gpr[1] = frame.base;
    c.gpr[0] = 0x4330_0000;
    c.fpr[3][0] = adjustment;
    c.fpr[0] = factor;
    c.fpr[1] = [fp::round_single(factor[0] / ratio); 2];
    c.fpr[2] = [target; 2];
    c.fpr[28] = [ratio; 2];
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    call(c, CONVERT, c.pc + 128)
}

pub(super) fn constants<const SECOND: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let bias = f64::from_be_bytes(m.ram(c.gpr[2].wrapping_sub(0x4ec8), 8)?.try_into().ok()?);
    let unit = constant(c, m, 0x4ed0)?;
    if SECOND {
        c.fpr[29][0] = c.fpr[28][0];
        c.fpr[30][0] = bias;
        c.fpr[31] = unit;
        Some(0x801c_5da4)
    } else {
        c.fpr[31][0] = bias;
        c.fpr[30] = unit;
        Some(0x801c_5d14)
    }
}

pub(super) fn adjust<const DECREASE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = c.gpr[3].cmp(&c.gpr[29]);
    if DECREASE {
        branch(c, order, order.is_gt(), 0x801c_5ca0, 8)
    } else {
        branch(c, order, order.is_lt(), 0x801c_5d2c, 8)
    }
}

pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    if (c.gqr(0) >> 16) & 7 >= 4 {
        return None;
    }
    let frame = ScaleFrame::checked(m, c.gpr[1])?;
    c.fpr[1][0] = c.fpr[29][0];
    for i in (28..=31).rev() {
        let addr = frame.base + 48 + (i - 28) * 16;
        // The scalar load replaces the low lane of the paired load.
        c.fpr[i as usize] = [
            f64::from_bits(m.read_u64(addr).unwrap()),
            single(word(m, addr + 12).unwrap())[1],
        ];
    }
    // The integer saves precede the floating-point area in this frame.
    for i in (28..=31).rev() {
        c.gpr[i as usize] = word(m, frame.base + 32 + (i - 28) * 4).unwrap();
    }
    finish::<112>(c, m)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    m.ram(gx, CONTROL as usize + 4)?;
    let divisor = c.gpr[3] & 511;
    let command = 0x4e00_0000 | divisor;
    let previous = word(m, gx + CONTROL)?;
    let control = (previous & !0x400) | (u32::from(divisor != 256) << 10);
    let height = (word(m, gx + 0x234)? >> 10) & 1023;
    bp(m, command);
    m.write_u16(gx + 2, 0).unwrap();
    m.write_u32(gx + CONTROL, control).unwrap();
    let span = height << 8;
    let range = divisor.wrapping_sub(129);
    c.gpr[4] = height + 1;
    c.gpr[0] = span;
    c.gpr[6] = command;
    c.gpr[5] = 78;
    c.gpr[8] = divisor;
    c.gpr[7] = gx;
    c.gpr[3] = scaled(span, divisor);
    carry(c, divisor <= 256);
    branch(c, range.cmp(&126), range > 126, 0x801c_5ea0, 112)
}
