//! MSL `long2str` integer formatting (`0x802d_fa74..0x802d_fcb4`).

use super::{branch, byte, put, word, Cpu, Mem};

pub(super) fn entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[4].wrapping_sub(1);
    put(m, p, 0)?;
    let v = c.gpr[3] as i32;
    c.gpr[8] = 0;
    c.gpr[6] = p;
    c.gpr[7] = 0;
    branch(c, v.cmp(&0), v != 0, 0x802d_fab8, 24)
}

pub(super) fn decimal_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ord = (c.gpr[3] as i32).cmp(&0);
    c.gpr[0] = 10;
    branch(c, ord, !ord.is_lt(), 0x802d_fb48, 12)
}

fn divide_digit(c: &mut Cpu, next: u32) -> Option<u32> {
    let radix = c.gpr[0];
    let val = c.gpr[3];
    let quot = val.checked_div(radix).unwrap_or(0);
    let prod = quot.wrapping_mul(radix);
    let rem = val.wrapping_sub(prod);
    c.gpr[9] = prod;
    c.gpr[11] = rem;
    c.gpr[3] = quot;
    let ord = (rem as i32).cmp(&10);
    branch(c, ord, !ord.is_lt(), 0x802d_fb68, next)
}

pub(super) fn hex_digit_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[5].wrapping_add(1), 0)?;
    c.gpr[0] = 16;
    divide_digit(c, 36)
}

pub(super) fn digit_step(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    divide_digit(c, 24)
}

pub(super) fn ascii_decimal_digit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[11].wrapping_add(48);
    Some(0x802d_fb80)
}

pub(super) fn ascii_hex_case(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let spec = byte(m, c.gpr[5].wrapping_add(5))?;
    c.gpr[9] = spec;
    c.gpr[10] = c.gpr[11].wrapping_add(55);
    branch(c, spec.cmp(&0x78), spec != 0x78, 0x802d_fb7c, 16)
}

pub(super) fn emit_digit<const LOWER_HEX: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[6].wrapping_sub(1);
    let ch = if LOWER_HEX {
        c.gpr[11].wrapping_add(87)
    } else {
        c.gpr[11]
    };
    put(m, dst, ch)?;
    if LOWER_HEX {
        c.gpr[10] = ch;
        c.gpr[11] = ch;
    }
    let val = c.gpr[3] as i32;
    c.gpr[6] = dst;
    c.gpr[7] = c.gpr[7].wrapping_add(1);
    branch(
        c,
        val.cmp(&0),
        val != 0,
        0x802d_fb48,
        if LOWER_HEX { 28 } else { 20 },
    )
}

pub(super) fn check_precision_limit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prec = word(m, c.gpr[5].wrapping_add(0xc))?;
    let total = prec.wrapping_add(c.gpr[4].wrapping_sub(c.gpr[6]));
    c.gpr[9] = prec;
    c.gpr[3] = total;
    let ord = (total as i32).cmp(&509);
    branch(c, ord, !ord.is_gt(), 0x802d_fc30, 20)
}

pub(super) fn zero_pad_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 48;
    Some(0x802d_fc40)
}

pub(super) fn zero_pad_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prec = word(m, c.gpr[5].wrapping_add(0xc))?;
    c.gpr[3] = prec;
    let ord = (c.gpr[7] as i32).cmp(&(prec as i32));
    branch(c, ord, ord.is_lt(), 0x802d_fc38, 12)
}
