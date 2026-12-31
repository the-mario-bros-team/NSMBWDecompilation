//! Controller feature reply, packet types and default link policy.
use super::*;

const ACL: u32 = BTM + 0x654;
const SCO: u32 = BTM + 0x656;
const AVAILABLE: u32 = BTM + 0x1908;
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 1)?;
    let owner = word(m, BTM + 0x58c)?;
    store(m, BTM + 0x58c, 0)?;
    let status = byte(m, p).unwrap();
    c.gpr[31] = BTM;
    c.gpr[30] = 0x8034_8660;
    c.gpr[0] = status;
    c.gpr[28] = owner;
    branch(c, status.cmp(&0), status != 0, 0x8020_34e4, 40)
}

struct FeatureReply {
    first: u32,
    last: u32,
}
impl FeatureReply {
    fn publish(m: &mut Mem, src: u32, base: u32) -> Option<Self> {
        let dst = base.wrapping_add(0x640);
        m.ram(src, 8)?;
        m.ram(dst, 22)?;
        m.write_u8(dst + 14, 5).unwrap();
        // Copy one byte at a time. The report may overlap the controller table.
        let first = byte(m, src).unwrap();
        m.write_u8(dst, first as u8).unwrap();
        let mut last = first;
        for i in 1..8 {
            last = byte(m, src + i).unwrap();
            m.write_u8(dst + i, last as u8).unwrap();
        }
        m.write_u16(dst + 20, 24).unwrap();
        Some(Self { first, last })
    }
}
pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let reply = FeatureReply::publish(m, c.gpr[3].wrapping_add(1), c.gpr[31])?;
    c.gpr[0] = reply.last;
    c.gpr[4] = 24;
    let bit = reply.first & 1;
    branch(c, bit.cmp(&0), bit == 0, 0x8020_309c, 88)
}
pub(super) fn multi_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let p = base.wrapping_add(0x640);
    m.ram(p, 1)?;
    write_half(m, base.wrapping_add(0x654), c.gpr[4] | 0xc00)?;
    masked(c, byte(m, p).unwrap() & 2, false, 0x8020_30bc, 20)
}
pub(super) fn version(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 0x636, 1)?;
    let mask = half(m, ACL)? | 0xc000;
    m.write_u16(ACL, mask).unwrap();
    let v = byte(m, BTM + 0x636).unwrap();
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&3), v < 3, 0x8020_315c, 40)
}
pub(super) fn test<const INDEX: u32, const BIT: u32, const SET: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = byte(m, c.gpr[31].wrapping_add(0x640 + INDEX))?;
    masked(c, v & BIT, SET, TARGET, 12)
}
pub(super) fn test_saved<const INDEX: u32, const BIT: u32, const SET: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = byte(m, c.gpr[31].wrapping_add(0x640 + INDEX))?;
    c.gpr[3] = v;
    masked(c, v & BIT, SET, TARGET, 12)
}
pub(super) fn trace<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, LEVEL)?;
    c.gpr[4] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&5), v < 5, TARGET, 20)
}
pub(super) fn reset_sco(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[31].wrapping_add(0x641))?;
    m.ram(AVAILABLE, 1)?;
    write_half(m, SCO, 0)?;
    m.write_u8(AVAILABLE, 0).unwrap();
    c.gpr[3] = v;
    c.gpr[4] = BTM;
    c.gpr[5] = 0;
    masked(c, v & 8, false, 0x8020_31dc, 32)
}
pub(super) fn first_sco(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    write_half(m, c.gpr[4].wrapping_add(0x656), 1)?;
    c.gpr[0] = 1;
    let bit = c.gpr[3] & 16;
    branch(c, bit.cmp(&0), bit == 0, 0x8020_31bc, 16)
}
pub(super) fn second_sco(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31].wrapping_add(0x641);
    m.ram(p, 1)?;
    write_half(m, c.gpr[4].wrapping_add(0x656), c.gpr[0] | 2)?;
    masked(c, byte(m, p).unwrap() & 32, false, 0x8020_31dc, 20)
}
pub(super) fn extend_sco<const ADD: u16, const INDEX: u32, const BIT: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let p = c.gpr[31].wrapping_add(0x640 + INDEX);
    m.ram(p, 1)?;
    let mask = half(m, SCO)? | ADD;
    m.write_u16(SCO, mask).unwrap();
    c.gpr[3] = BTM;
    masked(c, byte(m, p).unwrap() & BIT, false, TARGET, 32)
}
pub(super) fn last_sco(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mask = half(m, SCO)? | 32;
    m.write_u16(SCO, mask).unwrap();
    c.gpr[3] = half(m, SCO).unwrap().into();
    c.gpr[4] = BTM;
    masked(c, c.gpr[3] & 0x38, false, 0x8020_32c0, 40)
}
pub(super) fn available(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[31].wrapping_add(0x645))?;
    put(m, c.gpr[4].wrapping_add(0x1908), 1)?;
    c.gpr[5] = v;
    masked(c, v & 32, false, 0x8020_3278, 20)
}
pub(super) fn high<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    masked(c, c.gpr[REG] & 128, true, TARGET, 8)
}
pub(super) fn policy<const BIT: u16, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mask = half(m, BTM + 0x4c4)? | BIT;
    m.write_u16(BTM + 0x4c4, mask).unwrap();
    c.gpr[3] = BTM;
    c.gpr[0] = mask.into();
    Some(TARGET)
}
pub(super) fn channel(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let saved = byte(m, BTM + 0x27be)?;
    c.gpr[4] = BTM;
    c.gpr[29] = saved;
    branch(c, saved.cmp(&255), saved == 255, 0x8020_3488, 20)
}
pub(super) fn enable<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    call(c, TARGET, c.pc + 8)
}
pub(super) fn listener(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, BTM + 0x568)?;
    c.gpr[3] = BTM;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_34cc, 20)
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[12] = c.gpr[28];
    c.gpr[3] = 0;
    c.ctr = c.gpr[28];
    call(c, c.ctr & !3, c.pc + 16)
}
