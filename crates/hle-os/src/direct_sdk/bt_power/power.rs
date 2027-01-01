//! Per-link power requests, service slots and negotiated mode ranges.
use super::*;
pub(super) fn request(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let hint = c.gpr[3];
    c.gpr[27] = hint;
    c.gpr[26] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    branch(c, hint.cmp(&2), hint < 2, 0x8020_5d18, 20)
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = native::mode(m, c.gpr[5])?;
    let used = native::active(m, BTM + 52)?;
    c.gpr[0] = used;
    c.gpr[3] = BTM;
    c.gpr[29] = 0;
    c.gpr[31] = mode & !16;
    c.gpr[30] = BTM + 52;
    branch(c, used.cmp(&0), used == 0, 0x8020_5d64, 36)
}
pub(super) fn empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = native::active(m, c.gpr[30])?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_5d64, 12)
}
pub(super) fn peer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[26];
    c.gpr[3] = c.gpr[30].wrapping_add(8);
    c.gpr[5] = 6;
    call(c, 0x802d_f098, c.pc + 16)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[29].wrapping_add(1);
    c.gpr[29] = i;
    c.gpr[30] = c.gpr[30].wrapping_add(STRIDE);
    branch(c, i.cmp(&4), i < 4, 0x8020_5d40, 16)
}
pub(super) fn index(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[29] & 255;
    c.gpr[30] = i;
    branch(c, i.cmp(&4), i != 4, 0x8020_5d88, 12)
}
pub(super) fn pool(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[30].wrapping_mul(SIZE);
    let mode = c.gpr[31] & 255;
    c.gpr[0] = offset;
    c.gpr[4] = BTM.wrapping_add(offset);
    c.gpr[3] = mode;
    c.gpr[29] = POOL.wrapping_add(offset);
    branch(c, mode.cmp(&0), mode == 0, 0x8020_5dd0, 28)
}
pub(super) fn local(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[26] = c.gpr[3].wrapping_sub(1);
    call(c, 0x8020_37a4, c.pc + 8)
}
pub(super) fn supports(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let masks = c.gpr[2].wrapping_sub(0x4c7c);
    let p = masks.wrapping_add(c.gpr[26]);
    let bit = byte(m, p.wrapping_sub(4))?;
    let mask = byte(m, p)?;
    let v = mask & native::feature(m, c.gpr[3].wrapping_add(bit))?;
    c.gpr[4] = mask;
    c.gpr[5] = masks;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, 0x8020_5dd0, 28)
}
pub(super) fn different(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = native::state(m, c.gpr[29])?;
    let new = c.gpr[31] & 255;
    c.gpr[0] = old;
    c.gpr[3] = new;
    branch(c, new.cmp(&old), new != old, 0x8020_5e0c, 16)
}
pub(super) fn anonymous(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[27];
    branch(c, v.cmp(&128), v == 128, 0x8020_5e64, 8)
}
pub(super) fn registered(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = BTM + (c.gpr[27] & 255) * 8;
    let bit = native::mask(m, base)? & 1;
    c.gpr[3] = base;
    c.gpr[0] = bit;
    branch(c, bit.cmp(&0), bit == 0, 0x8020_5e64, 28)
}
pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (state, mode, attempt, dst) = native::install(m, c.gpr[29], c.gpr[28], c.gpr[27])?;
    c.gpr[4] = attempt;
    c.gpr[5] = dst;
    c.gpr[3] = mode;
    c.gpr[0] = state;
    branch(c, state.cmp(&1), state == 1, 0x8020_5e8c, 64)
}
pub(super) fn waiting(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0];
    branch(c, v.cmp(&4), v == 4, 0x8020_5e8c, 8)
}
pub(super) fn idle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = native::pending(m, BTM)?;
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&4), v == 4, 0x8020_5e94, 20)
}
pub(super) fn queued(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 13;
    Some(0x8020_5ea4)
}
pub(super) fn send(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[28];
    call(c, 0x8020_63b8, c.pc + 16)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = native::source(m)?;
    c.gpr[3] = BTM;
    c.gpr[12] = 0;
    c.gpr[0] = v;
    branch(c, v.cmp(&128), v == 128, 0x8020_5fa4, 24)
}
pub(super) fn listener(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3].wrapping_add((c.gpr[0] & 255) * 8);
    let v = native::mask(m, p)? & 2;
    c.gpr[0] = v;
    c.gpr[3] = p;
    branch(c, v.cmp(&0), v == 0, 0x8020_5fa4, 20)
}
pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    native::reset(m)?;
    c.gpr[3] = BTM;
    c.gpr[0] = 0;
    c.gpr[4] = 4;
    let cb = c.gpr[12] as i32;
    branch(c, cb.cmp(&0), cb == 0, c.lr & !3, 36)
}
pub(super) fn allocate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    let off = c.gpr[3].wrapping_mul(SIZE);
    c.gpr[0] = off;
    c.gpr[4] = 0;
    c.gpr[5] = SIZE;
    c.gpr[3] = POOL.wrapping_add(off);
    c.gpr[31] = c.gpr[3];
    call(c, CLEAR, c.pc + 52)
}
pub(super) fn finish_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 24)?;
    native::allocate(m, c.gpr[31])?;
    pop::<16, 31>(c, m)
}
pub(super) fn merge(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[5];
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = p;
    c.gpr[28] = c.gpr[6];
    c.gpr[7] = 0;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8020_62c8, 24)
}
pub(super) fn forced(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = native::mode(m, c.gpr[5])? & 16;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_62c8, 12)
}
pub(super) fn first_range(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = native::mask(m, BTM)? & 1;
    c.gpr[31] = BTM;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = 0;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_631c, 28)
}
pub(super) fn enabled(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = native::mask(m, c.gpr[31])? & 1;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_631c, 12)
}
pub(super) fn range(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = native::mode(m, c.gpr[30])?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, 0x8020_62f8, 12)
}
pub(super) fn compare_ranges(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[7];
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[28];
    call(c, 0x8020_603c, c.pc + 16)
}
pub(super) fn advance<const MERGED: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if MERGED {
        c.gpr[7] = c.gpr[28];
    }
    c.gpr[29] = c.gpr[29].wrapping_add(1);
    c.gpr[30] = c.gpr[30].wrapping_add(10);
    c.gpr[31] = c.gpr[31].wrapping_add(8);
    let i = c.gpr[29] as i32;
    branch(
        c,
        i.cmp(&2),
        i < 2,
        0x8020_62d8,
        if MERGED { 24 } else { 20 },
    )
}
pub(super) fn mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[26];
    branch(c, v.cmp(&128), v != 128, 0x8020_639c, 8)
}
pub(super) fn merged(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = native::mode(m, c.gpr[28])?;
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdbc, c.pc + 12)
}
