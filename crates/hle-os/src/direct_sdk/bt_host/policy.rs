//! ACL policy bits and role-change lookup.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[30] = 0x8034_8240;
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    call(c, 0x8020_37a4, c.pc + 48)
}
pub(super) fn mask(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(native::policy(m, c.gpr[29])?);
    c.gpr[4] = v;
    c.gpr[31] = c.gpr[3];
    branch(c, v.cmp(&0), v == 0, 0x8020_0c30, 16)
}
pub(super) fn first_bit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4] & 1;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_0b58, 8)
}
pub(super) fn bit<const BIT: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let policy = u32::from(native::policy(m, c.gpr[29])?);
    let v = policy & BIT;
    c.gpr[3] = policy;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, TARGET, 12)
}
pub(super) fn capability<const REG: usize, const BIT: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = native::feature(m, c.gpr[REG])? & BIT;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, TARGET, 12)
}
pub(super) fn first<const SLOT: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = active(m, FIRST)?;
    c.gpr[3] = BTM;
    c.gpr[30] = 0;
    c.gpr[SLOT] = FIRST;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, TARGET, 28)
}
struct LinkPolicy {
    handle: u16,
    mask: u16,
}
pub(super) fn set(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let policy = LinkPolicy {
        handle: native::handle(m, c.gpr[31])?,
        mask: native::policy(m, c.gpr[29])?,
    };
    c.gpr[3] = policy.handle.into();
    c.gpr[4] = policy.mask.into();
    call(c, 0x8020_e01c, c.pc + 12)
}
pub(super) fn status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[0] = v;
    c.gpr[3] = 3;
    branch(c, v.cmp(&0), v == 0, 0x8020_0ca8, 12)
}
pub(super) fn started(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(0x8020_0ca8)
}
pub(super) fn role(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[4] as i32;
    c.gpr[25] = c.gpr[3];
    c.gpr[26] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    branch(c, p.cmp(&0), p == 0, 0x8020_1350, 20)
}
pub(super) fn address(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[26];
    Some(0x8020_135c)
}
pub(super) fn missing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = 0;
    c.gpr[3] = BTM;
    c.gpr[31] = BTM + 0x624;
    compare(c, std::cmp::Ordering::Equal);
    Some(0x8020_14fc)
}
