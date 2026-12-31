//! Completion context and indirect callback. Check the source of each
//! reload before writing, then read in guest order even through aliases.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tag = c.gpr[4].wrapping_add(12);
    m.ram(tag, 4)?;
    push::<16, 31>(c, m)?;
    let value = word(m, tag).unwrap();
    let adjusted = value.wrapping_add(0x0115_0000);
    c.gpr[0] = adjusted;
    c.gpr[31] = c.gpr[4];
    c.gpr[5] = value;
    branch(
        c,
        adjusted.cmp(&(MAGIC & 0xffff)),
        value == MAGIC,
        0x801d_10a4,
        36,
    )
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[4], 4)?;
    put(m, sda(c, BUSY), 0)?;
    let addr = word(m, c.gpr[4]).unwrap();
    c.gpr[6] = 0;
    c.gpr[0] = addr;
    branch(c, (addr as i32).cmp(&0), addr == 0, 0x801d_10f8, 20)
}

pub(super) fn flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, sda(c, PENDING))?;
    put(m, sda(c, CALLBACK), 1)?;
    c.gpr[0] = flag;
    c.gpr[5] = 1;
    branch(c, flag.cmp(&1), flag != 1, 0x801d_10d4, 20)
}

pub(super) fn success(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3] & 1;
    c.gpr[0] = bit;
    branch(c, bit.cmp(&0), bit == 0, 0x801d_10e4, 8)
}

pub(super) fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[4], 4)?;
    store(m, sda(c, LAST_READ), 0)?;
    c.gpr[0] = 0;
    c.gpr[12] = word(m, c.gpr[4]).unwrap();
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 20)
}

pub(super) fn release<const CALLED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = c.gpr[31].wrapping_add(8);
    m.ram(active, 1)?;
    m.ram(c.gpr[1], 24)?;
    if CALLED {
        put(m, sda(c, CALLBACK), 0)?;
    }
    m.write_u8(active, 0).unwrap();
    c.gpr[3] = 0;
    pop::<16, 31>(c, m)
}
