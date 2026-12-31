//! Free pool search and ordered pool selection.
use super::*;
pub(super) fn args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = GKI;
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[30] = ARENA;
    let size = c.gpr[3];
    branch(c, size.cmp(&0xfff3), size <= 0xfff3, 0x801f_7adc, 32)
}
pub(super) fn probe<const STEP: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = match STEP {
        0 => 0,
        1 => c.gpr[31],
        _ => c.gpr[31].wrapping_add(1),
    };
    let off = HIGH + (index & 255) * 4;
    let start = word(m, c.gpr[30].wrapping_add(off - 0x75e4))?;
    c.gpr[0] = start;
    c.gpr[31] = index;
    c.gpr[5] = off;
    if STEP == 0 {
        c.ctr = 3;
    }
    branch(
        c,
        (start as i32).cmp(&0),
        start == 0,
        0x801f_7b40,
        match STEP {
            0 => 36,
            1 => 24,
            _ => 28,
        },
    )
}
pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[31].wrapping_add(1);
    repeat(c, 0x801f_7ae8, 8)
}
pub(super) fn available(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[31] & 255;
    c.gpr[0] = index;
    branch(c, index.cmp(&9), index != 9, 0x801f_7b54, 12)
}
pub(super) fn size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[6] as i32;
    c.gpr[0] = (c.gpr[3].wrapping_add(3) & !3).wrapping_add(12);
    c.gpr[3] = c.gpr[0].wrapping_mul(c.gpr[4]);
    branch(c, ptr.cmp(&0), ptr != 0, 0x801f_7b74, 24)
}
pub(super) fn allocated(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3] as i32;
    c.gpr[6] = c.gpr[3];
    branch(c, ptr.cmp(&0), ptr == 0, 0x801f_7dcc, 12)
}
pub(super) fn init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[27];
    c.gpr[5] = c.gpr[28];
    c.gpr[3] = c.gpr[31] & 255;
    call(c, INIT_POOL, c.pc + 16)
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = byte(m, CONTROL - 0x7579)?;
    let offset = HIGH + (c.gpr[31] & 255) * 16;
    let size = half(m, ARENA + offset - 0x766c)?;
    c.gpr[3] = ARENA;
    c.gpr[5] = count;
    c.gpr[4] = 0;
    c.gpr[6] = offset;
    c.gpr[0] = offset - 0x766c;
    c.gpr[7] = size.into();
    c.ctr = count;
    branch(c, count.cmp(&0), count == 0, 0x801f_7bec, 52)
}
pub(super) fn compare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let i = byte(m, base.wrapping_add(c.gpr[4]).wrapping_add(HIGH - 0x7582))?;
    let offset = HIGH + i * 16;
    let size = half(m, base.wrapping_add(offset - 0x766c))? as u32;
    c.gpr[6] = offset;
    c.gpr[0] = size;
    let requested = c.gpr[7];
    branch(c, requested.cmp(&size), requested <= size, 0x801f_7bec, 36)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_add(1);
    repeat(c, 0x801f_7bc0, 8)
}
pub(super) fn position(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = (c.gpr[5] as i32).cmp(&(c.gpr[4] as i32));
    branch(c, order, !order.is_gt(), 0x801f_7d54, 8)
}
pub(super) fn distance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[5].wrapping_sub(c.gpr[4]) as i32;
    c.gpr[0] = n as u32;
    c.gpr[8] = c.gpr[4].wrapping_add(8);
    branch(c, n.cmp(&8), n <= 8, 0x801f_7d2c, 16)
}
pub(super) fn prepare(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[5].wrapping_sub(c.gpr[4]);
    c.ctr = c.gpr[0];
    let order = (c.gpr[5] as i32).cmp(&(c.gpr[4] as i32));
    branch(c, order, !order.is_gt(), 0x801f_7d54, 16)
}
pub(super) fn shift(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3].wrapping_add(c.gpr[5]).wrapping_add(HIGH);
    let id = byte(m, ptr.wrapping_sub(0x7583))?;
    put(m, ptr.wrapping_sub(0x7582), id)?;
    c.gpr[6] = ptr;
    c.gpr[5] = c.gpr[5].wrapping_sub(1);
    c.gpr[0] = id;
    repeat(c, 0x801f_7d3c, 24)
}
pub(super) fn place(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3].wrapping_add(HIGH);
    let address = base.wrapping_add(c.gpr[4]);
    let index = c.gpr[31] & 255;
    put(m, address.wrapping_sub(0x7582), index)?;
    c.gpr[0] = base;
    c.gpr[5] = index;
    c.gpr[4] = address;
    c.gpr[3] = ARENA;
    branch(c, index.cmp(&9), index >= 9, 0x801f_7db4, 36)
}
pub(super) fn access(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flags = c.gpr[29];
    branch(c, flags.cmp(&1), flags != 1, 0x801f_7d9c, 8)
}
pub(super) fn restrict(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3].wrapping_add(HIGH);
    let address = base.wrapping_sub(0x7584);
    let flags = half(m, address)? as u32;
    let new = flags | 1u32.checked_shl(c.gpr[5] & 63).unwrap_or(0);
    m.write_u16(address, new as u16).unwrap();
    c.gpr[4] = base;
    c.gpr[0] = new;
    c.gpr[3] = flags;
    Some(0x801f_7db4)
}
pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30].wrapping_add(HIGH);
    let slot = base.wrapping_sub(0x7579);
    let n = byte(m, slot)?;
    put(m, slot, n + 1)?;
    c.gpr[5] = base;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = n;
    c.gpr[0] = n + 1;
    Some(0x801f_7dd0)
}
