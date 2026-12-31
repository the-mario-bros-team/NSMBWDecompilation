//! Initial scan window, signed trim and field-height records.
use super::*;

fn signed_half(m: &Mem, addr: u32) -> u32 {
    half(m, addr).unwrap() as i16 as i32 as u32
}
pub(super) fn sign(v: u32) -> u32 {
    ((v as i32) >> 31) as u32
}
pub(super) fn shift_carry(v: u32) -> bool {
    v > 0x8000_0000
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let display = c.gpr[31];
    let timing = c.gpr[3].wrapping_add(2);
    let origin = c.gpr[30].wrapping_sub(0x520);
    let format = word(m, display.wrapping_add(40))?;
    let panel = sda(c, 0x4e94);
    m.ram(display, 88)?;
    m.ram(timing, 2)?;
    m.ram(panel, 2)?;
    m.ram(origin, 2)?;
    check_words(c, m, &[0x4e4c, 0x4e50])?;
    m.write_u16(SCAN + 0x7a, c.gpr[29] as u16).unwrap();
    let left = 40u32.wrapping_add(signed_half(m, panel));
    m.write_u32(display + 84, c.gpr[3]).unwrap();
    write(c, m, 0x4e4c, c.gpr[3]);
    write(c, m, 0x4e50, format);
    m.write_u16(display + 4, 640).unwrap();
    let height = half(m, timing).unwrap() << 1;
    m.write_u16(display + 6, height).unwrap();
    m.write_u16(origin, 40).unwrap();
    m.write_u16(display + 2, 0).unwrap();
    c.gpr[7] = half(m, timing).unwrap().into();
    c.gpr[6] = 40;
    c.gpr[5] = 0;
    c.gpr[8] = format;
    c.gpr[4] = left;
    c.gpr[0] = height.into();
    c.gpr[9] = 80;
    carry(c, true);
    branch(
        c,
        (left as i32).cmp(&80),
        left as i32 <= 80,
        0x801b_ca64,
        104,
    )
}
pub(super) fn origin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let extra = half(m, sda(c, 0x4e92))? as i16 as i32 as u32;
    let lines = half(m, DISPLAY + 2)?;
    let scale = word(m, DISPLAY + 32)?.leading_zeros() >> 5;
    let odd = u32::from(lines & 1);
    let x = c.gpr[4];
    let clipped = x & !sign(x);
    let y = (lines as i16 as i32 as u32).wrapping_add(extra);
    m.write_u16(DISPLAY + 8, clipped as u16).unwrap();
    c.gpr[0] = odd;
    c.gpr[9] = clipped;
    c.gpr[5] = scale + 1;
    c.gpr[8] = extra;
    c.gpr[6] = odd;
    c.gpr[4] = scale;
    c.gpr[10] = y;
    carry(c, shift_carry(x));
    branch(
        c,
        (y as i32).cmp(&(odd as i32)),
        y as i32 <= odd as i32,
        0x801b_caac,
        68,
    )
}

pub(super) struct Trim {
    pub(super) top: u32,
    pub(super) bottom: u32,
    pub(super) mask: u32,
    positive: u32,
}
impl Trim {
    pub(super) fn calculate(origin: u32, extra: u32, lines: u32, height: u32, parity: u32) -> Self {
        let top = origin.wrapping_add(extra);
        let bottom = top
            .wrapping_add(height)
            .wrapping_sub((lines << 1).wrapping_sub(parity));
        let positive = bottom.wrapping_neg() & !bottom;
        Self {
            top: top.wrapping_sub(parity),
            bottom,
            mask: sign(positive),
            positive,
        }
    }
}
pub(super) fn clamp(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let origin = signed_half(m, DISPLAY + 2);
    let raw = half(m, DISPLAY + 6)?;
    let height = raw as i16 as i32 as u32;
    let lines = c.gpr[7] as i16 as i32 as u32;
    let trim = Trim::calculate(origin, c.gpr[8], lines, height, c.gpr[6]);
    m.write_u16(DISPLAY + 10, c.gpr[0] as u16).unwrap();
    c.gpr[4] = DISPLAY;
    c.gpr[7] = raw.into();
    c.gpr[9] = 640;
    c.gpr[11] = origin.wrapping_add(c.gpr[8]);
    c.gpr[26] = trim.top;
    c.gpr[25] = trim.top;
    c.gpr[12] = sign(trim.top);
    c.gpr[30] = trim.top & sign(trim.top);
    c.gpr[31] = c.gpr[30];
    c.gpr[24] = trim.bottom;
    c.gpr[27] = trim.mask;
    c.gpr[10] = trim.mask;
    c.gpr[6] = trim.positive;
    c.gpr[8] = trim.bottom & trim.mask;
    carry(c, shift_carry(trim.positive));
    Some(c.pc + 128)
}
// Broadway leaves the dividend sign mask for divide-by-zero or signed overflow.
pub(super) fn quotient(v: u32, scale: u32) -> u32 {
    (v as i32)
        .checked_div(scale as i32)
        .map_or_else(|| sign(v), |n| n as u32)
}
pub(super) fn dimensions(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[4];
    let timing = c.gpr[3].wrapping_add(2);
    m.ram(dst, 45)?;
    m.ram(timing, 2)?;
    let trimmed = c.gpr[7].wrapping_add(c.gpr[31]).wrapping_sub(c.gpr[8]);
    m.write_u16(dst + 12, trimmed as u16).unwrap();
    let bottom = u32::from(half(m, dst + 28).unwrap());
    let top = u32::from(half(m, dst + 24).unwrap());
    let scale = c.gpr[5];
    let lower = c.gpr[24] & c.gpr[10];
    let adjusted = quotient(c.gpr[25] & sign(c.gpr[25]), scale);
    let first = top.wrapping_sub(quotient(c.gpr[30], scale));
    let last = bottom.wrapping_add(adjusted);
    m.write_u16(dst + 18, c.gpr[9] as u16).unwrap();
    m.write_u16(dst + 14, first as u16).unwrap();
    m.write_u16(dst + 16, last.wrapping_sub(quotient(lower, scale)) as u16)
        .unwrap();
    let height = half(m, timing).unwrap() << 1;
    m.write_u16(dst + 20, height).unwrap();
    m.write_u16(dst + 22, 0).unwrap();
    m.write_u16(dst + 24, 0).unwrap();
    m.write_u16(dst + 26, c.gpr[9] as u16).unwrap();
    let new_height = half(m, timing).unwrap() << 1;
    m.write_u16(dst + 28, new_height).unwrap();
    m.write_u32(dst + 32, 0).unwrap();
    m.write_u8(dst + 44, 40).unwrap();
    c.gpr[6] = 40;
    c.gpr[7] = last;
    c.gpr[0] = 1;
    c.gpr[26] = lower;
    c.gpr[10] = adjusted;
    c.gpr[11] = bottom;
    c.gpr[12] = top;
    c.gpr[29] = 0;
    c.gpr[8] = first;
    c.gpr[5] = new_height.into();
    c.gpr[3] = sda(c, QUEUE);
    carry(c, shift_carry(c.gpr[25]));
    Some(c.pc + 128)
}
pub(super) fn queue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[4];
    m.ram(addr, 72)?;
    m.write_u8(addr + 45, c.gpr[6] as u8).unwrap();
    m.write_u8(addr + 46, c.gpr[6] as u8).unwrap();
    m.write_u8(addr + 60, c.gpr[29] as u8).unwrap();
    m.write_u32(addr + 64, c.gpr[0]).unwrap();
    m.write_u32(addr + 68, c.gpr[29]).unwrap();
    call(c, 0x801b_4b20, c.pc + 24)
}
