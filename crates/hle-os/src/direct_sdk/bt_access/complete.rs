//! Connection results, completion callbacks and inquiry clock offsets.
use super::*;
const FIND_HANDLE: u32 = 0x8020_23a8;
pub(super) fn lookup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    call(c, FIND_HANDLE, c.pc + 12)
}
pub(super) fn found<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, LEVEL)?;
    c.gpr[4] = BTM;
    c.gpr[31] = c.gpr[3];
    c.gpr[0] = v;
    branch(c, v.cmp(&4), v < 4, TARGET, 24)
}
pub(super) fn global<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = byte(m, BTM + OFFSET)?;
    c.gpr[4] = BTM;
    test(c, v, false, TARGET, 20)
}
pub(super) fn status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[30];
    branch(c, v.cmp(&12), v != 12, 0x8020_8f6c, 8)
}
struct DeviceFields {
    address: u32,
    class: u32,
    name: u32,
}
impl DeviceFields {
    fn at(p: u32) -> Self {
        Self {
            address: p.wrapping_add(28),
            class: p.wrapping_add(34),
            name: p.wrapping_add(53),
        }
    }
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let device = DeviceFields::at(c.gpr[31]);
    c.gpr[6] = c.gpr[30];
    c.gpr[3] = device.address;
    c.gpr[4] = device.class;
    c.gpr[5] = device.name;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 24)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let flags = base.wrapping_add(0x81);
    m.ram(flags, 1)?;
    records::set_state(m, base, 0)?;
    let v = records::required(m, base).unwrap();
    c.gpr[29] = 0;
    c.gpr[3] = v;
    test(c, v & 64, false, 0x8020_8fc8, 20)
}
pub(super) fn resume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = records::mark(m, c.gpr[31], records::Update::Authenticated)?;
    c.gpr[3] = c.gpr[31];
    call(c, EXECUTE, c.pc + 20)
}
pub(super) fn callback<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = records::callback(m, c.gpr[31])?;
    c.gpr[0] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, TARGET, 12)
}
struct Completion {
    callback: u32,
    context: u32,
}
pub(super) fn deliver(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    let event = Completion {
        callback: records::callback(m, p)?,
        context: records::context(m, p)?,
    };
    c.gpr[12] = event.callback;
    c.gpr[5] = c.gpr[4] & 255;
    c.gpr[3] = p.wrapping_add(28);
    c.gpr[4] = event.context;
    c.ctr = event.callback;
    call(c, event.callback & !3, c.pc + 24)
}
pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    records::clear(m, c.gpr[31])?;
    c.gpr[0] = 0;
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdbc, c.pc + 16)
}
pub(super) fn connection(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(3..7, 27);
    call(c, FIND, c.pc + 20)
}
pub(super) fn assign(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (next, flags) = records::assign(m, c.gpr[31])?;
    c.gpr[4] = BTM;
    c.gpr[3] = next;
    test(c, flags & 64, false, 0x8020_9480, 44)
}
pub(super) fn service(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = records::required(m, c.gpr[31])?;
    test(c, flags & 64, false, 0x8020_96d0, 12)
}
pub(super) fn handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = records::connect(m, c.gpr[31], c.gpr[28] as u16)?;
    let status = c.gpr[30] as i32;
    branch(c, status.cmp(&0), status == 0, 0x8020_96f4, 24)
}
pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = records::mode(m)?;
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&3), v != 3, 0x8020_9714, 20)
}
pub(super) fn name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = records::reset_name(m, c.gpr[31])?;
    test(c, flags & 8, false, 0x8020_9734, 20)
}
pub(super) fn clock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[4];
    call(c, FIND_HANDLE, c.pc + 24)
}
pub(super) fn offset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[31] = records::clock(m, c.gpr[3], c.gpr[31])?;
    c.gpr[3] = c.gpr[3].wrapping_add(28);
    call(c, 0x8020_4b6c, c.pc + 16)
}
