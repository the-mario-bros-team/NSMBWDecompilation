//! Controller event dispatch. Each handler receives one checked payload.
use super::*;

// The packet offset is read after the frame stores. Predict both bytes
// separately, since even a single saved byte can change the payload address.
fn saved_offset(c: &Cpu, m: &Mem, sp: u32) -> Option<u32> {
    let source = m.ram(c.gpr[3].wrapping_add(4), 2)?;
    let mut bytes: [u8; 2] = source.try_into().ok()?;
    for (dst, value) in [
        (sp, c.gpr[1]),
        (sp + 68, c.lr),
        (sp + 60, c.gpr[31]),
        (sp + 56, c.gpr[30]),
        (sp + 52, c.gpr[29]),
        (sp + 48, c.gpr[28]),
    ] {
        for (i, b) in m.ram(dst, 4)?.iter().enumerate() {
            if let Some(j) = source.iter().position(|p| std::ptr::eq(p, b)) {
                bytes[j] = value.to_be_bytes()[i];
            }
        }
    }
    Some(u16::from_be_bytes(bytes).into())
}
struct Header {
    event: u32,
    length: u32,
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(64);
    m.ram(sp, 72)?;
    let offset = saved_offset(c, m, sp)?;
    let base = c.gpr[3].wrapping_add(offset);
    let p = base.wrapping_add(8);
    m.ram(STATE, 1)?;
    m.ram(p, 2)?;
    push::<64, 28>(c, m)?;
    let state = byte(m, STATE).unwrap();
    let header = Header {
        event: byte(m, p).unwrap(),
        length: byte(m, p + 1).unwrap(),
    };
    c.gpr[0] = state;
    c.gpr[4] = header.length;
    c.gpr[5] = offset;
    c.gpr[7] = base;
    c.gpr[3] = header.event;
    branch(c, state.cmp(&0), state != 0, 0x8020_a710, 64)
}
pub(super) fn reset(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3];
    branch(c, v.cmp(&14), v == 14, 0x8020_a710, 8)
}
pub(super) fn is<const CODE: i32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&CODE), v == CODE, TARGET, 8)
}
pub(super) fn at_least<const CODE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&CODE), v >= CODE, TARGET, 8)
}
pub(super) fn payload<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[7].wrapping_add(10);
    call(c, TARGET, c.pc + 8)
}
pub(super) fn auth(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[7];
    let handle = le(m, p.wrapping_add(11))?;
    let status = byte(m, p.wrapping_add(10))?;
    c.gpr[0] = handle;
    c.gpr[3] = handle;
    c.gpr[4] = status;
    call(c, 0x8020_8d80, c.pc + 28)
}
pub(super) fn name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[7].wrapping_add(10);
    let addr = c.gpr[1].wrapping_add(32);
    let status = byte(m, p)?;
    let last = reverse::<6>(m, p.wrapping_add(1), addr)?;
    c.gpr[30] = status;
    c.gpr[0] = last;
    c.gpr[3] = addr;
    c.gpr[31] = p.wrapping_add(7);
    c.gpr[5] = c.gpr[4].wrapping_sub(7) & 65535;
    c.gpr[6] = status;
    c.gpr[4] = c.gpr[31];
    call(c, 0x8020_5a3c, c.pc + 80)
}
pub(super) fn notify_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = c.gpr[30];
    c.gpr[3] = c.gpr[1].wrapping_add(32);
    call(c, 0x8020_8a98, c.pc + 16)
}
pub(super) fn role(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[7].wrapping_add(10);
    m.ram(p, 8)?;
    let status = byte(m, p)?;
    let last = reverse::<6>(m, p + 1, c.gpr[1].wrapping_add(24))?;
    c.gpr[29] = status;
    c.gpr[0] = last;
    c.gpr[31] = byte(m, p + 7).unwrap();
    branch(c, status.cmp(&0), status != 0, 0x8020_aa54, 64)
}
pub(super) fn update_role(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    c.gpr[3] = c.gpr[1].wrapping_add(24);
    call(c, 0x8021_569c, c.pc + 12)
}
pub(super) fn notify_role(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[5] = c.gpr[31];
    c.gpr[4] = c.gpr[1].wrapping_add(24);
    call(c, 0x8020_1320, c.pc + 16)
}
struct ModeChange {
    status: u32,
    handle: u32,
    mode: u32,
    interval: u32,
}
pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[7].wrapping_add(10);
    m.ram(p, 6)?;
    let high = byte(m, p + 2)?;
    let interval_hi = byte(m, p + 5)?;
    let low = byte(m, p + 1)?;
    let interval_lo = byte(m, p + 4)?;
    let mode = byte(m, p + 3)?;
    let change = ModeChange {
        status: byte(m, p)?,
        handle: low | (high << 8),
        mode,
        interval: interval_lo | (interval_hi << 8),
    };
    c.gpr[3] = change.status;
    c.gpr[0] = change.interval;
    c.gpr[4] = change.handle;
    c.gpr[5] = change.mode;
    c.gpr[30] = change.mode;
    c.gpr[31] = change.handle;
    c.gpr[28] = change.status;
    c.gpr[29] = change.interval;
    call(c, 0x8020_6ae4, c.pc + 64)
}
pub(super) fn notify_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = c.gpr[30];
    c.gpr[6] = c.gpr[29];
    call(c, 0x8020_669c, c.pc + 20)
}
pub(super) fn update_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[29];
    call(c, 0x8020_f710, c.pc + 16)
}
pub(super) fn empty<const EQ: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[7].wrapping_add(10))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), (v == 0) == EQ, 0x8020_ac58, 12)
}
pub(super) fn stored(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[7].wrapping_add(9);
    put(m, p, 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = p;
    call(c, 0x8020_3e5c, c.pc + 16)
}
pub(super) fn clock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[7].wrapping_add(11);
    m.ram(p, 4)?;
    let high = byte(m, p + 1)?;
    let upper = byte(m, p + 3)?;
    let low = byte(m, p)?;
    let offset = byte(m, p + 2)? | (upper << 8);
    let handle = (low | (high << 8)) & 0xfff;
    c.gpr[3] = handle;
    c.gpr[0] = offset;
    c.gpr[4] = offset;
    c.gpr[5] = low;
    c.gpr[29] = handle;
    c.gpr[28] = offset;
    call(c, 0x8020_1284, c.pc + 52)
}
pub(super) fn save_clock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[28];
    call(c, 0x8020_a060, c.pc + 12)
}
