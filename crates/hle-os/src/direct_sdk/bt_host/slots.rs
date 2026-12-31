//! HID device slot lookup and registration.
use super::*;

const NAMES: u32 = 0x8034_7f80;
pub(super) fn first_peer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = HID;
    c.gpr[30] = NAMES;
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = 0;
    compare_address(c, 44)
}
pub(super) fn peer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare_address(c, 20)
}
fn compare_address(c: &mut Cpu, resume: u32) -> Option<u32> {
    let offset = (c.gpr[28] & 255) * 32;
    c.gpr[29] = offset;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[31].wrapping_add(offset + 24);
    call(c, 0x801f_a3d8, c.pc + resume)
}
pub(super) fn advance<const IDX: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let i = c.gpr[IDX].wrapping_add(1);
    c.gpr[IDX] = i;
    branch(c, i.cmp(&16), i < 16, TARGET, 12)
}
pub(super) fn first_free(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let busy = byte(m, HID + 40)?;
    c.gpr[4] = HID;
    c.gpr[29] = 0;
    c.ctr = 16;
    c.gpr[3] = HID;
    c.gpr[0] = busy;
    branch(c, busy.cmp(&0), busy != 0, 0x801f_ffbc, 40)
}
pub(super) fn free(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[4].wrapping_add((c.gpr[29] & 255) * 32);
    let busy = byte(m, p.wrapping_add(40))?;
    c.gpr[3] = p;
    c.gpr[0] = busy;
    branch(c, busy.cmp(&0), busy != 0, 0x801f_ffbc, 20)
}
pub(super) fn assign(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[27];
    c.gpr[3] = c.gpr[3].wrapping_add(24);
    call(c, COPY_ADDRESS, c.pc + 12)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = c.gpr[29].wrapping_add(1);
    count_down(c, 0x801f_ff98, 8)
}
pub(super) fn found(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdc0, c.pc + 12)
}
pub(super) fn arguments(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = events::level(c, m)?;
    c.gpr.copy_within(3..9, 26);
    c.gpr[0] = v;
    branch(c, v.cmp(&5), v < 5, 0x8020_00cc, 36)
}
struct Device {
    handle: u8,
    attributes: u16,
    subclass: u8,
    application: u8,
}
pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[26];
    m.ram(p, 25)?;
    let dev = Device {
        handle: c.gpr[27] as u8,
        attributes: c.gpr[28] as u16,
        subclass: c.gpr[30] as u8,
        application: c.gpr[31] as u8,
    };
    m.write_u8(p + 22, dev.handle).unwrap();
    m.write_u8(p + 24, 1).unwrap();
    m.write_u16(p + 14, dev.attributes).unwrap();
    m.write_u8(p + 19, dev.subclass).unwrap();
    m.write_u8(p + 21, dev.application).unwrap();
    c.gpr[0] = 1;
    let params = c.gpr[29] as i32;
    branch(c, params.cmp(&0), params == 0, 0x8020_0124, 32)
}
pub(super) fn start_dump(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[13].wrapping_sub(0x4ae8), 1)?;
    push::<32, 29>(c, m)?;
    let v = events::level(c, m).unwrap();
    c.gpr[0] = v;
    c.gpr[30] = NAMES;
    branch(c, v.cmp(&5), v < 5, 0x8020_01c8, 44)
}
pub(super) fn table(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = events::level(c, m)?;
    c.gpr[3] = 0x803d_0000;
    c.gpr[29] = 0;
    c.gpr[31] = HID;
    c.gpr[0] = v;
    branch(c, v.cmp(&5), v < 5, 0x8020_0200, 24)
}
