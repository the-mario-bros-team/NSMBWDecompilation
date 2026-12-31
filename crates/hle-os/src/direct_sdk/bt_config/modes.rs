//! Discoverability and connectability settings.
use super::*;

const SEND: u32 = 0x8020_e784;
struct ScanWindow {
    interval: u32,
    window: u32,
}
impl ScanWindow {
    fn current(c: &Cpu) -> Self {
        Self {
            interval: c.gpr[28],
            window: c.gpr[29],
        }
    }
}
pub(super) fn discover(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[3];
    c.gpr[31] = mode;
    c.gpr[27] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    c.gpr[30] = 0;
    branch(c, (mode as i32).cmp(&0), mode == 0, 0x8020_4180, 24)
}
pub(super) fn connect(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[3];
    c.gpr[31] = BTM;
    c.gpr.copy_within(3..6, 27);
    c.gpr[30] = 0;
    branch(c, (mode as i32).cmp(&0), mode == 0, 0x8020_45fc, 32)
}
pub(super) fn state<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, BTM + 0x64e)?;
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&3), v >= 3, TARGET, 20)
}
pub(super) fn interval<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[5] as i32;
    c.gpr[REG] = 18;
    branch(c, v.cmp(&0), v != 0, TARGET, 12)
}
pub(super) fn window<const REG: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, LEVEL)?;
    c.gpr[REG] = 0x800;
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&3), v < 3, TARGET, 24)
}
pub(super) fn saved_interval(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, BTM + 0x16a0)?);
    let want = c.gpr[27];
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, want.cmp(&v), want != v, 0x8020_42b4, 20)
}
pub(super) fn saved_window(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[3].wrapping_add(0x16a2))?);
    let want = c.gpr[28];
    c.gpr[0] = v;
    branch(c, want.cmp(&v), want == v, 0x8020_42ec, 12)
}
pub(super) fn connection(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, BTM + 0x169a)?);
    c.gpr[4] = BTM;
    masked(c, v, false, 0x8020_4318, 20)
}
pub(super) fn publish<const CONNECTABLE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    write_half(m, BTM + 0x1698, c.gpr[31])?;
    if CONNECTABLE {
        c.gpr[0] = c.gpr[30] | 2;
        c.gpr[30] = c.gpr[0] & 255;
    }
    c.gpr[5] = BTM;
    c.gpr[4] = c.gpr[30] & 255;
    call(c, SEND, c.pc + if CONNECTABLE { 28 } else { 20 })
}
pub(super) fn class(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    let major = byte(m, p)?;
    let minor = byte(m, p.wrapping_add(1))?;
    let mode = c.gpr[31] & 1;
    let flags = (major << 8) | (minor & 0xe0);
    c.gpr[4] = flags;
    c.gpr[6] = mode;
    c.gpr[5] = minor;
    masked(c, mode ^ ((flags >> 5) & 1), false, 0x8020_43a4, 40)
}
pub(super) fn done<const SIZE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[11] = c.gpr[1].wrapping_add(SIZE);
    call(c, 0x802d_cdc0, c.pc + 12)
}
pub(super) fn enabled(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[27];
    branch(c, v.cmp(&1), v != 1, 0x8020_46a0, 8)
}
pub(super) fn minimum<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[REG];
    branch(c, v.cmp(&18), v < 18, 0x8020_4694, 8)
}
pub(super) fn maximum<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[REG];
    branch(c, v.cmp(&4096), v > 4096, 0x8020_4694, 8)
}
pub(super) fn range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let s = ScanWindow::current(c);
    branch(
        c,
        s.interval.cmp(&s.window),
        s.interval <= s.window,
        0x8020_469c,
        8,
    )
}
pub(super) fn conn_interval<const ENABLE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[31].wrapping_add(0x169c))?);
    let want = ScanWindow::current(c).interval;
    if ENABLE {
        c.gpr[30] |= 2;
    }
    c.gpr[0] = v;
    branch(
        c,
        want.cmp(&v),
        want != v,
        0x8020_46b8,
        if ENABLE { 16 } else { 12 },
    )
}
pub(super) fn conn_window(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[31].wrapping_add(0x169e))?);
    let want = ScanWindow::current(c).window;
    c.gpr[0] = v;
    branch(c, want.cmp(&v), want == v, 0x8020_46e8, 12)
}
pub(super) fn discovery(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[31].wrapping_add(0x1698))?);
    masked(c, v, false, 0x8020_470c, 12)
}
pub(super) fn send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    write_half(m, c.gpr[31].wrapping_add(0x169a), c.gpr[27])?;
    c.gpr[4] = c.gpr[30] & 255;
    call(c, SEND, c.pc + 12)
}
