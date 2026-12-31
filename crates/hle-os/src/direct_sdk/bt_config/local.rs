//! Local name, address, class and page timeout.
use super::*;
pub(super) fn name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    let p = c.gpr[3];
    c.gpr[29] = p;
    branch(c, (p as i32).cmp(&0), p != 0, 0x8020_3528, 36)
}
pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, BTM + 0x64e)?;
    c.gpr[30] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v > 1, 0x8020_3544, 20)
}
pub(super) fn allocated(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[31] = p;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8020_3594, 12)
}
pub(super) fn same(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (dst, src) = (c.gpr[30], c.gpr[29]);
    branch(c, dst.cmp(&src), dst == src, 0x8020_3580, 8)
}
pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 0;
    c.gpr[5] = 32;
    call(c, CLEAR, c.pc + 16)
}
pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = 31;
    call(c, 0x802e_19f8, c.pc + 16)
}
pub(super) fn send(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = c.gpr[30];
    call(c, 0x8020_e60c, c.pc + 12)
}
pub(super) fn address(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    let cb = c.gpr[3] as i32;
    branch(c, cb.cmp(&0), cb == 0, 0x8020_366c, 20)
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = BTM;
    c.gpr[12] = c.gpr[3];
    c.ctr = c.gpr[3];
    c.gpr[3] = BTM + 0x630;
    call(c, c.ctr & !3, c.pc + 24)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[3])?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, c.lr & !3, 12)
}
pub(super) fn reverse(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3].wrapping_add(1);
    m.ram(src, 6)?;
    m.ram(BTM + 0x630, 6)?;
    for i in 0..6 {
        let value = byte(m, src + i).unwrap();
        m.write_u8(BTM + 0x635 - i, value as u8).unwrap();
        c.gpr[0] = value;
    }
    c.gpr[4] = BTM;
    Some(c.lr & !3)
}
pub(super) fn class(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[5] = 3;
    c.gpr[31] = BTM;
    c.gpr[30] = c.gpr[3];
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = BTM + 0x648;
    call(c, COPY, c.pc + 48)
}
pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[31].wrapping_add(0x64e))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v > 1, 0x8020_3758, 12)
}
pub(super) fn send_class(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[30];
    call(c, 0x8020_e924, c.pc + 8)
}
pub(super) fn get_class(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = BTM + 0x648;
    Some(c.lr & !3)
}
pub(super) fn listener(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = word(m, BTM + 0x568)?;
    store(m, BTM + 0x568, c.gpr[3])?;
    c.gpr[4] = BTM;
    c.gpr[0] = c.gpr[3];
    c.gpr[3] = old;
    Some(c.lr & !3)
}
pub(super) fn timeout(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(LEVEL, 1)?;
    push::<16, 31>(c, m)?;
    let v = byte(m, LEVEL).unwrap();
    c.gpr[0] = v;
    c.gpr[4] = BTM;
    c.gpr[31] = c.gpr[3];
    branch(c, v.cmp(&4), v < 4, 0x8020_3a44, 40)
}
struct PageTimeout {
    slots: u32,
    sign: u32,
    carry: bool,
}
impl PageTimeout {
    fn from_ticks(ticks: u32) -> Self {
        // Keep the signed high product to recover the discarded shift bits for XER.
        let scaled = ticks.wrapping_mul(625) as i32;
        let high = ((i64::from(scaled) * 0x1062_4dd3) >> 32) as i32;
        let sign = u32::from(high < 0);
        Self {
            slots: ((high >> 6) as u32).wrapping_add(sign),
            sign,
            carry: high < 0 && high & 63 != 0,
        }
    }
}
pub(super) fn convert(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let timeout = PageTimeout::from_ticks(c.gpr[31]);
    write_half(m, BTM + 0x64c, timeout.slots)?;
    c.gpr[0] = timeout.slots;
    c.gpr[3] = 2;
    c.gpr[4] = BTM;
    c.gpr[5] = timeout.sign;
    c.xer = (c.xer & !guest_cpu::XER_CA) | if timeout.carry { guest_cpu::XER_CA } else { 0 };
    call(c, ALLOC, c.pc + 48)
}
pub(super) fn write(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    call(c, 0x8020_e74c, c.pc + 8)
}
