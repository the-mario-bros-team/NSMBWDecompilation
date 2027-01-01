//! Service descriptors and registration callbacks.
use super::*;
use crate::direct_sdk::bt_access::records::{
    self,
    service::{self, TABLE},
};
const LEVEL: u32 = BTM + 0x27c0;
pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3];
    let dst = BTM + 0x190c;
    m.ram(src, 24)?;
    m.ram(dst, 24)?;
    m.ram(LEVEL, 1)?;
    push::<16, 32>(c, m)?;
    let level = byte(m, LEVEL).unwrap();
    let api = records::register(m, src).unwrap();
    c.gpr[5] = api[0];
    c.gpr[4] = api[4];
    c.gpr[0] = api[5];
    c.gpr[6] = BTM;
    branch(c, level.cmp(&4), level < 4, 0x8020_7760, 80)
}
pub(super) fn parameters(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(LEVEL, 1)?;
    push::<32, 29>(c, m)?;
    let level = byte(m, LEVEL).unwrap();
    c.gpr[0] = level;
    c.gpr[6] = BTM;
    c.gpr.copy_within(3..6, 29);
    branch(c, level.cmp(&3), level < 3, 0x8020_7870, 56)
}
pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, BTM + 0x64e)?;
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v <= 1, 0x8020_788c, 20)
}
pub(super) fn set(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, 0x8020_e2c8, c.pc + 8)
}
pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 32, 2)?;
    m.write_u8(BTM + 32, c.gpr[29] as u8).unwrap();
    m.write_u8(BTM + 33, c.gpr[31] as u8).unwrap();
    c.gpr[6] = BTM;
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[31];
    c.gpr[3] = BTM + 34;
    call(c, COPY, c.pc + 32)
}
pub(super) fn search(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = service::flags(m, TABLE)? & 128;
    c.gpr[10] = BTM;
    c.gpr[31] = 0x8034_8e10;
    c.gpr[11] = 65536;
    c.gpr.copy_within(3..10, 20);
    c.gpr[28] = 65535;
    c.gpr[30] = TABLE;
    c.gpr[27] = 0;
    c.gpr[29] = 0;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_7984, 76)
}
pub(super) fn busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = service::flags(m, c.gpr[30])? & 128;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_7984, 12)
}
pub(super) fn match_port(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = service::port(m, c.gpr[30])?;
    let want = c.gpr[24];
    c.gpr[0] = p;
    branch(c, p.cmp(&want), p != want, 0x8020_7994, 12)
}
pub(super) fn match_protocol(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = service::protocol(m, c.gpr[30])?;
    let want = c.gpr[25];
    c.gpr[0] = id;
    branch(c, id.cmp(&want), id != want, 0x8020_7994, 12)
}
pub(super) fn match_id(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let role = service::id(m, c.gpr[30])?;
    let want = c.gpr[22];
    c.gpr[0] = role;
    branch(c, want.cmp(&role), want != role, 0x8020_7994, 12)
}
pub(super) fn compare_name<const OFFSET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[21];
    c.gpr[4] = c.gpr[30].wrapping_add(OFFSET);
    c.gpr[5] = 21;
    call(c, 0x802e_1bd0, c.pc + 16)
}
pub(super) fn found(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = 1;
    Some(0x8020_79a4)
}
pub(super) fn next<const SAVE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if SAVE {
        c.gpr[27] = 1;
        c.gpr[28] = c.gpr[29];
    }
    let i = c.gpr[29].wrapping_add(1);
    c.gpr[29] = i;
    c.gpr[30] = c.gpr[30].wrapping_add(service::STRIDE);
    branch(
        c,
        i.cmp(&24),
        i < 24,
        0x8020_791c,
        if SAVE { 24 } else { 16 },
    )
}
pub(super) fn index(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[29] & 65535;
    c.gpr[0] = i;
    branch(c, i.cmp(&24), i < 24, 0x8020_79d4, 12)
}
fn write_service(c: &Cpu, m: &mut Mem, p: u32) -> Option<()> {
    service::set(m, p, c.gpr[24] as u16, c.gpr[22] as u8, c.gpr[25])
}
pub(super) fn new_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = (c.gpr[28] & 65535) * service::STRIDE;
    write_service(c, m, TABLE + offset)?;
    c.gpr[0] = offset;
    c.gpr[3] = BTM + offset;
    c.gpr[29] = c.gpr[28];
    c.gpr[30] = TABLE + offset;
    let v = c.gpr[20] as i32;
    branch(c, v.cmp(&0), v == 0, 0x8020_7a0c, 48)
}
pub(super) fn replace(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    write_service(c, m, c.gpr[30])?;
    let v = c.gpr[20] as i32;
    branch(c, v.cmp(&0), v == 0, 0x8020_7a0c, 20)
}
pub(super) fn name<const OUTGOING: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30];
    let label = if OUTGOING { 16 } else { 38 };
    let flags = service::channel(m, p, OUTGOING, c.gpr[26])?;
    c.gpr[4] = c.gpr[21];
    c.gpr[3] = p + label;
    c.gpr[5] = 21;
    c.gpr[0] = flags;
    call(c, 0x802e_19f8, c.pc + 32)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(LEVEL, 1)?;
    let flags = service::publish(m, c.gpr[30], c.gpr[23] as u8)?;
    let v = byte(m, LEVEL).unwrap();
    c.gpr[4] = flags;
    c.gpr[0] = v;
    c.gpr[3] = BTM;
    branch(c, v.cmp(&3), v < 3, 0x8020_7a78, 36)
}
pub(super) fn trace(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, LEVEL)?;
    c.gpr[3] = BTM;
    c.gpr[0] = level;
    branch(c, level.cmp(&3), level < 3, 0x8020_7ad4, 20)
}
pub(super) fn done(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(64);
    c.gpr[3] = c.gpr[27];
    call(c, 0x802d_cda4, c.pc + 12)
}
