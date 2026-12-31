//! Region selection and revision-dependent vertex attribute bits.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, 0x801c_7220, c.pc + 36)
}
pub(super) fn mip(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = c.gpr[29];
    call(c, 0x801c_7250, c.pc + 12)
}
pub(super) fn region(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let unit = c.gpr[30];
    let sign = unit >> 31;
    let adjusted = (unit << 29).wrapping_sub(sign);
    c.gpr[4] = adjusted;
    c.gpr[5] = sign;
    c.gpr[0] = adjusted.rotate_left(3);
    c.gpr[30] = c.gpr[0].wrapping_add(sign);
    let kind = c.gpr[31].wrapping_sub(8);
    branch(c, kind.cmp(&2), kind <= 2, 0x801c_1a78, 32)
}
pub(super) fn format(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[31] as i32;
    branch(c, kind.cmp(&6), kind != 6, 0x801c_1a8c, 8)
}
pub(super) fn level(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = c.gpr[3] & 255;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x801c_1aa8, 8)
}
pub(super) fn address(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = state(c, m)?
        .wrapping_add(c.gpr[30] << 4)
        .wrapping_add(0x258);
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = addr;
    Some(next)
}

struct AttributeBank {
    base: u32,
    dst: u32,
    command: u8,
}
impl AttributeBank {
    fn check(m: &Mem, base: u32, dst: u32, command: u8) -> Option<Self> {
        m.ram(base, 76)?;
        Some(Self { base, dst, command })
    }
    fn update(&self, m: &mut Mem, index: u32) -> u32 {
        mark(m, self.base + 28 + index * 4, 1 << 30);
        mark(m, self.base + 60 + index * 4, 1 << 31)
    }
    fn publish(&self, m: &mut Mem, index: u32, id: u32) -> u32 {
        m.write_u8(self.dst, self.command).unwrap();
        m.write_u8(self.dst, id as u8).unwrap();
        // The destination may be RAM and overlap the selected attribute word.
        let value = word(m, self.base + 60 + index * 4).unwrap();
        m.write_u32(self.dst, value).unwrap();
        value
    }
}

pub(super) fn revision<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (base, dst, cmd, start) = if FIRST {
        (state(c, m)?, FIFO, 8, 0u32)
    } else {
        (c.gpr[6], port(m, c.gpr[4], 4)?, c.gpr[5] as u8, c.gpr[7])
    };
    let bank = AttributeBank::check(m, base, dst, cmd)?;
    for i in 0..2 {
        bank.update(m, i);
        c.gpr[0] = bank.publish(m, i, start.wrapping_add(i) | 128);
    }
    if FIRST {
        c.gpr[6] = base;
        c.gpr[5] = 8;
        c.gpr[4] = DEVICE;
        c.ctr = 2;
    } else {
        c.gpr[0] = bank.update(m, 2);
    }
    c.gpr[3] = start.wrapping_add(2) | 128;
    c.gpr[7] = start.wrapping_add(3);
    Some(c.pc + 128)
}

pub(super) fn advance<const UPDATE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bank = AttributeBank::check(m, c.gpr[6], port(m, c.gpr[4], 4)?, c.gpr[5] as u8)?;
    if UPDATE {
        bank.update(m, 2);
    }
    bank.publish(m, 2, c.gpr[3]);
    bank.update(m, 3);
    c.gpr[3] = c.gpr[7] | 128;
    c.gpr[0] = bank.publish(m, 3, c.gpr[3]);
    c.gpr[6] += 16;
    c.gpr[7] = c.gpr[7].wrapping_add(1);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801c_1c98 } else { 0x801c_1d60 })
}
pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    xf(m, 0x1000);
    m.write_u32(FIFO, 63).unwrap();
    xf(m, 0x1012);
    m.write_u32(FIFO, 1).unwrap();
    bp(m, 0x5800_000f);
    c.gpr[0] = 97;
    c.gpr[3..9].copy_from_slice(&[88, 0x5800_000f, 0x1012, 1, DEVICE, 16]);
    Some(c.lr & !3)
}
