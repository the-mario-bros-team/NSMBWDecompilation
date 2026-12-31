//! Cable, TV standard, timer defaults and encoder update flags.
use super::*;

pub(super) fn cable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = Registers(VI).read(m, 0x6e);
    c.gpr[4] = DEVICE;
    c.gpr[0] = value;
    c.gpr[26] = value & 3;
    call(c, 0x801b_1180, c.pc + 16)
}
pub(super) fn changed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = get(c, m, 0x6110)?;
    let value = c.gpr[26] & 1;
    c.gpr[0] = old;
    c.gpr[26] = value;
    branch(c, value.cmp(&old), value == old, 0x801b_bef4, 16)
}
pub(super) fn select(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    call(c, 0x801b_eda0, c.pc + 8)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, 0x6110), c.gpr[26])?;
    call(c, 0x801b_1140, c.pc + 8)
}
pub(super) fn format<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = get(c, m, 0x4e50)?;
    c.gpr[5] = value;
    branch(c, value.cmp(&8), value > 8, TARGET, 12)
}
pub(super) fn standard<const R: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[R] = 0;
    Some(TARGET)
}
pub(super) fn cached(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = get(c, m, 0x610c)?;
    c.gpr[0] = value;
    branch(
        c,
        c.gpr[29].cmp(&value),
        c.gpr[29] == value,
        0x801b_c00c,
        12,
    )
}
pub(super) fn is<const R: usize, const VALUE: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R];
    branch(c, v.cmp(&VALUE), v != VALUE, TARGET, 8)
}
pub(super) fn filter(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, 0x801b_ee40, c.pc + 8)
}
pub(super) fn timers<const RESET: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = get(c, m, 0x4e1c)?;
    m.ram(sda(c, 0x610c), 4)?;
    if RESET {
        check_words(c, m, &[0x4eac, 0x4ea8, 0x4ea4, 0x4ea0])?;
        write(c, m, 0x4eac, 18000);
        write(c, m, 0x4ea8, 108000);
        write(c, m, 0x4ea4, 0);
        write(c, m, 0x4ea0, 0);
        c.gpr[3] = 0x20000;
    }
    write(c, m, 0x610c, c.gpr[29]);
    c.gpr[0] = flag;
    compare(c, (flag as i32).cmp(&0));
    Some(if flag == 0 { 0x801b_c0f0 } else { 0x801b_c01c })
}
pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = 1;
    Some(0x801b_c0dc)
}
pub(super) fn highest(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let zeros = get(c, m, 0x4e08)?.leading_zeros();
    let shift = 31u32.wrapping_sub(zeros);
    let bit = c.gpr[29].checked_shl(shift & 63).unwrap_or(0);
    c.gpr[0] = shift;
    c.gpr[26] = bit;
    carry(c, zeros <= 31);
    branch(c, (bit as i32).cmp(&16), bit == 16, 0x801b_c0b4, 24)
}
pub(super) fn pending<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut mask = get(c, m, 0x4e08)?;
    if CLEAR {
        mask &= !c.gpr[26];
        write(c, m, 0x4e08, mask);
    }
    c.gpr[0] = mask;
    compare(c, (mask as i32).cmp(&0));
    Some(if mask == 0 { 0x801b_c0e8 } else { 0x801b_c024 })
}
pub(super) fn post(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = get(c, m, 0x4e44)?;
    store(m, sda(c, 0x4e1c), 0)?;
    c.gpr[0] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x801b_c114, 20)
}
