//! WPAD channel publication, configuration calls and sampling alarm.
use super::{call, compare, store, word, Cpu, Mem, DISABLE, RESET, RESTORE};

pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0x8039_e300;
    call(c, DISABLE, c.pc + 12)
}

pub(super) fn enable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    // This one fixed device word goes through the normal guest bus.
    // A successful read guarantees a mapped write of the same width.
    const REG: u32 = 0xcd00_00c0;
    let value = m.read_u32(REG).ok()? | 0x100;
    m.write_u32(REG, value).unwrap();
    c.gpr[4] = 0xcd00_0000;
    c.gpr[0] = value;
    call(c, RESTORE, c.pc + 20)
}

pub(super) fn flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x1040);
    m.ram(base, 16)?;
    for i in 0..16 {
        m.write_u8(base + i, 0xff).unwrap();
    }
    c.gpr[0] = u32::MAX;
    c.gpr[3] = 0x8034_3bd0;
    c.gpr[4] = base;
    c.cr &= !(1 << 25);
    Some(c.pc + 84)
}

struct Channel {
    index: u32,
    flags: [u32; 3],
    table: u32,
    control: u32,
    clear: u32,
}

impl Channel {
    fn capture(c: &Cpu, first: bool) -> Self {
        if first {
            let sda = c.gpr[13];
            Self {
                index: 0,
                flags: [
                    sda.wrapping_sub(0x4c04),
                    sda.wrapping_sub(0x4c08),
                    sda.wrapping_sub(0x4bd0),
                ],
                table: c.gpr[31].wrapping_add(0x30),
                control: c.gpr[31].wrapping_add(0x1060),
                clear: 0,
            }
        } else {
            Self {
                index: c.gpr[24],
                flags: [c.gpr[25], c.gpr[26], c.gpr[27]],
                table: c.gpr[28],
                control: c.gpr[29],
                clear: c.gpr[30],
            }
        }
    }
}

pub(super) fn publish<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = Channel::capture(c, FIRST);
    let callback = slot.control.wrapping_add(0x8a4);
    m.ram(slot.table, 4)?;
    m.ram(slot.flags[2], 1)?;
    m.ram(callback, 4)?;
    m.write_u32(slot.table, slot.control).unwrap();
    m.write_u8(slot.flags[2], slot.clear as u8).unwrap();
    m.write_u32(callback, slot.clear).unwrap();
    if FIRST {
        c.gpr[24] = slot.index;
        c.gpr[25..28].copy_from_slice(&slot.flags);
        c.gpr[28..31].copy_from_slice(&[slot.table, slot.control, slot.clear]);
    }
    c.gpr[3] = slot.index;
    call(c, RESET, c.pc + if FIRST { 48 } else { 20 })
}

pub(super) fn queue(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(0x8e4);
    call(c, 0x801b_4b20, c.pc + 8)
}

pub(super) fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[26], 1)?;
    m.ram(c.gpr[25], 1)?;
    m.write_u8(c.gpr[26], c.gpr[30] as u8).unwrap();
    m.write_u8(c.gpr[25], c.gpr[30] as u8).unwrap();
    for (reg, stride) in c.gpr[24..30].iter_mut().zip([1, 1, 1, 1, 4, 0x9c0]) {
        *reg = reg.wrapping_add(stride);
    }
    let index = c.gpr[24] as i32;
    compare(c, index.cmp(&4));
    Some(if index < 4 { 0x801d_f898 } else { c.pc + 40 })
}

fn put_byte(m: &mut Mem, addr: u32, value: u32) -> Option<()> {
    m.ram(addr, 1)?;
    m.write_u8(addr, value as u8).ok()
}

pub(super) fn default_level(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put_byte(m, c.gpr[13].wrapping_sub(0x4bc2), 5)?;
    c.gpr[0] = 5;
    call(c, 0x801a_b1d0, c.pc + 12)
}

pub(super) fn setting(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4bc0), c.gpr[3])?;
    call(c, 0x801a_b260, c.pc + 8)
}

pub(super) fn option(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put_byte(m, c.gpr[13].wrapping_sub(0x4bbc), c.gpr[3])?;
    call(c, 0x801d_d530, c.pc + 8)
}

pub(super) fn minimum(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] & 255;
    c.gpr[0] = value;
    compare(c, value.cmp(&1));
    Some(c.pc + if value < 1 { 12 } else { 16 })
}

pub(super) fn maximum(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[0];
    compare(c, value.cmp(&5));
    Some(c.pc + if value > 5 { 8 } else { 12 })
}

pub(super) fn level(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put_byte(m, c.gpr[13].wrapping_sub(0x4bc3), c.gpr[0])?;
    call(c, 0x801d_d610, c.pc + 8)
}

pub(super) fn toggle<const BYTE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let input = c.gpr[3] & 255;
    let flag = u32::from(input == 1);
    if BYTE {
        put_byte(m, c.gpr[13].wrapping_sub(0x4bc4), flag)?;
    } else {
        store(m, c.gpr[13].wrapping_sub(0x4bc8), flag)?;
    }
    c.gpr[0] = flag;
    c.gpr[3] = input;
    call(c, if BYTE { 0x801d_d5a0 } else { 0x801d_d670 }, c.pc + 24)
}

pub(super) fn volume(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let byte = c.gpr[3] & 255;
    c.gpr[6] = c.gpr[3];
    c.gpr[0] = byte;
    compare(c, byte.cmp(&0));
    Some(c.pc + if byte == 0 { 12 } else { 16 })
}

pub(super) fn clamp(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let byte = c.gpr[3] & 255;
    c.gpr[0] = byte;
    compare(c, byte.cmp(&127));
    Some(c.pc + if byte < 127 { 16 } else { 12 })
}

pub(super) fn configure(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[13].wrapping_sub(0x4c0e);
    let arg = c.gpr[13].wrapping_sub(0x5e90);
    m.ram(base, 0x46)?;
    m.ram(arg, 4)?;
    m.write_u8(base + 0x45, c.gpr[6] as u8).unwrap();
    let input = word(m, arg).unwrap();
    m.write_u16(base, 0).unwrap();
    m.write_u8(base + 2, 0).unwrap();
    m.write_u16(base + 4, 0).unwrap();
    m.write_u8(base + 0x43, 0).unwrap();
    m.write_u8(base + 0x44, 1).unwrap();
    m.write_u8(base + 0x42, 0xff).unwrap();
    m.write_u32(base + 0x36, 0).unwrap();
    c.gpr[0] = u32::MAX;
    c.gpr[3..6].copy_from_slice(&[input, 1, 0]);
    call(c, 0x801a_b1c0, c.pc + 52)
}

pub(super) fn hook<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[13].wrapping_sub(OFFSET))?;
    c.gpr[12] = target;
    compare(c, (target as i32).cmp(&0));
    Some(c.pc + if target == 0 { 20 } else { 12 })
}

pub(super) fn alarm(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, 0x801a_b2e0, c.pc + 8)
}

pub(super) fn period(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let clock = word(m, 0x8000_00f8)?;
    // Keep the high product live in r0 alongside the period in r8.
    let high = ((u64::from(clock >> 2) * 0x1062_4dd3) >> 32) as u32;
    c.gpr[0] = high;
    c.gpr[5] = c.gpr[3];
    c.gpr[6] = c.gpr[4];
    c.gpr[3] = c.gpr[31];
    c.gpr[7] = 0;
    c.gpr[8] = high >> 6;
    c.gpr[9] = 0x801d_f550;
    call(c, 0x801a_b5b0, c.pc + 56)
}

#[test]
fn published_channel_owns_all_addresses() {
    let slot = {
        let mut c = Cpu::new();
        c.gpr[13] = 0x8001_0000;
        c.gpr[31] = 0x8039_e300;
        Channel::capture(&c, true)
    };
    assert_eq!(slot.control, 0x8039_f360);
    assert_eq!(slot.table, super::TABLE);
    assert_eq!(slot.flags, [0x8000_b3fc, 0x8000_b3f8, 0x8000_b430]);
}
