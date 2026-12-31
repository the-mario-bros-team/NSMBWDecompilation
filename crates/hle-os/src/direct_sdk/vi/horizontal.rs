//! Horizontal timing, scan mode, and scaling words.
use super::upload::Pending;
use super::*;

pub(super) fn width(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3];
    m.ram(src, 31)?;
    let mut mask = Pending::read(c, m)?;
    let width = half(m, src + 26).unwrap();
    m.write_u16(VALUES + 6, width).unwrap();
    let format = word(m, DISPLAY + 40).unwrap();
    mask.high |= 0x1000_0000;
    mask.publish(c, m);
    let low = byte(m, src + 30).unwrap();
    let high = byte(m, src + 29).unwrap();
    let sync = low | (high << 8);
    write(c, m, 0x4e84, mask.low);
    m.write_u16(VALUES + 4, sync as u16).unwrap();
    mask.high |= 0x2000_0000;
    write(c, m, 0x4e88, mask.high);
    c.gpr[7] = sync;
    c.gpr[9] = VALUES;
    c.gpr[6] = mask.low;
    c.gpr[0] = mask.high;
    c.gpr[8] = high;
    branch(c, format.cmp(&8), format != 8, 0x801b_d06c, 92)
}
pub(super) fn blank(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3];
    m.ram(src, 34)?;
    let mut mask = Pending::read(c, m)?;
    let width = u32::from(half(m, src + 32).unwrap());
    let end = byte(m, src + 31).unwrap();
    let start = byte(m, src + 28).unwrap();
    let x = c.gpr[4].wrapping_add(end).wrapping_sub(40);
    let margin = 720u32.wrapping_sub(c.gpr[5]);
    let right = c.gpr[4]
        .wrapping_add(width)
        .wrapping_add(40)
        .wrapping_sub(margin);
    let first = start | ((x << 7) & 0xff80);
    let second = (x >> 9) | (right << 1);
    mask.high |= 0x0400_0000;
    mask.publish(c, m);
    m.write_u16(VALUES + 10, first as u16).unwrap();
    write(c, m, 0x4e84, mask.low);
    m.write_u16(VALUES + 8, second as u16).unwrap();
    mask.high |= 0x0800_0000;
    write(c, m, 0x4e88, mask.high);
    carry(c, c.gpr[5] <= 720);
    c.gpr[0] = mask.high;
    c.gpr[6] = first;
    c.gpr[7] = x;
    c.gpr[5] = VALUES;
    c.gpr[4] = second;
    c.gpr[8] = right;
    c.gpr[3] = mask.low;
    Some(c.lr & !3)
}
pub(super) fn irq(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut mask = Pending::read(c, m)?;
    mask.high |= 0x40;
    write(c, m, 0x4e84, mask.low);
    let mode = word(m, DISPLAY + 36).unwrap();
    write(c, m, 0x4e88, mask.high);
    write(c, m, 0x4e84, mask.low);
    let control = half(m, VALUES + 2).unwrap();
    let width = c.gpr[6].wrapping_add(1);
    m.write_u16(VALUES + 50, width as u16).unwrap();
    let clock = half(m, VALUES + 0x6c).unwrap();
    let event = (c.gpr[7].wrapping_add(1) & 65535) | 0x1000;
    m.write_u16(VALUES + 48, event as u16).unwrap();
    mask.high |= 0x80;
    write(c, m, 0x4e88, mask.high);
    c.gpr[0] = mask.high;
    c.gpr[3..10].copy_from_slice(&[
        DISPLAY,
        control.into(),
        clock.into(),
        event,
        VALUES,
        width,
        mode,
    ]);
    let index = mode.wrapping_sub(2);
    branch(c, index.cmp(&1), index > 1, 0x801b_d670, 104)
}
pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let format = word(m, DISPLAY + 40)?;
    let stereo = word(m, DISPLAY + 68)?;
    let base = (c.gpr[4] & !12) | ((c.gpr[9] & 1) << 2);
    c.gpr[10] = c.gpr[5] & !1;
    c.gpr[4] = base;
    c.gpr[3] = base | (stereo << 3);
    c.gpr[6] = c.gpr[3] & !0x300;
    c.gpr[5] = format;
    c.gpr[8] = stereo;
    let index = format.wrapping_sub(1);
    c.gpr[0] = index;
    branch(c, index.cmp(&2), index > 2, 0x801b_d6b0, 56)
}
pub(super) fn clock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut mask = Pending::read(c, m)?;
    write(c, m, 0x4e84, mask.low);
    let width = half(m, DISPLAY + 26).unwrap();
    mask.high |= 0x4000_0000;
    write(c, m, 0x4e88, mask.high);
    let visible = half(m, DISPLAY + 4).unwrap();
    m.write_u16(VALUES + 2, c.gpr[6] as u16).unwrap();
    mask.low |= 0x200;
    write(c, m, 0x4e84, mask.low);
    m.write_u16(VALUES + 0x6c, c.gpr[10] as u16).unwrap();
    write(c, m, 0x4e88, mask.high);
    c.gpr[0] = mask.low;
    c.gpr[3] = mask.high;
    c.gpr[4] = VALUES;
    c.gpr[7] = width.into();
    c.gpr[5] = visible.into();
    let stereo = c.gpr[8] as i32;
    branch(c, stereo.cmp(&0), stereo == 0, 0x801b_d704, 80)
}
pub(super) fn compare(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] &= 65535;
    let width = c.gpr[7];
    let visible = c.gpr[5];
    branch(c, width.cmp(&visible), width >= visible, 0x801b_d760, 12)
}
pub(super) fn scale(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut mask = Pending::read(c, m)?;
    mask.low |= 0x0400_0000;
    mask.publish(c, m);
    let width = c.gpr[5];
    let ratio = width
        .wrapping_add((c.gpr[7] & 65535) << 8)
        .wrapping_sub(1)
        .checked_div(width)
        .unwrap_or(0)
        | 0x1000;
    m.write_u16(VALUES + 74, ratio as u16).unwrap();
    mask.low |= 0x80;
    write(c, m, 0x4e84, mask.low);
    m.write_u16(VALUES + 0x70, c.gpr[7] as u16).unwrap();
    write(c, m, 0x4e88, mask.high);
    c.gpr[0] = mask.low;
    c.gpr[3] = mask.high;
    c.gpr[4] = VALUES;
    c.gpr[6] = ratio;
    Some(0x801b_d784)
}
pub(super) fn update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let x = half(m, DISPLAY + 8)?;
    c.gpr[31] = DISPLAY;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = x.into();
    call(c, 0x801b_d000, c.pc + 20)
}
