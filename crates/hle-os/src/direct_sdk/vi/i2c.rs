//! Encoder serial interface. Read each pin word again after a transition.
use super::*;
use wait::NOW;

const BASE: u32 = 0xcd80_0000;
const OUT: u32 = 0xc0;
const DIR: u32 = 0xc4;
const INPUT: u32 = 0xc8;
const DATA: u32 = 0x8000;
const CLOCK: u32 = 0x4000;
const POLARITY: u32 = 0x60f8;
const READY: u32 = 0x4e10;

struct Pins(u32);
impl Pins {
    fn checked(m: &Mem, base: u32, first: u32, last: u32) -> Option<Self> {
        if base != BASE {
            m.ram(base.wrapping_add(first), (last - first + 4) as usize)?;
        }
        Some(Self(base))
    }
    fn update(&self, m: &mut Mem, off: u32, clear: u32, set: u32) -> u32 {
        let addr = self.0.wrapping_add(off);
        let value = (m.read_u32(addr).unwrap() & !clear) | set;
        m.write_u32(addr, value).unwrap();
        value
    }
    fn release(&self, m: &mut Mem) -> u32 {
        self.update(m, OUT, DATA, 0);
        self.update(m, DIR, DATA, DATA | CLOCK);
        self.update(m, OUT, CLOCK, 0)
    }
}

struct Transfer {
    address: u32,
    source: u32,
    remaining: u32,
}
pub(super) fn request<const PAYLOAD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let args = Transfer {
        address: c.gpr[3],
        source: c.gpr[4],
        remaining: c.gpr[5],
    };
    let flag = get(c, m, if PAYLOAD { READY } else { POLARITY })?;
    c.gpr[29] = args.address;
    c.gpr[0] = flag;
    if PAYLOAD {
        c.gpr[26] = args.source;
        c.gpr[27] = args.remaining;
        branch(c, (flag as i32).cmp(&0), flag != 0, 0x801b_e898, 24)
    } else {
        branch(c, (flag as i32).cmp(&0), flag != 0, 0x801b_e54c, 16)
    }
}
pub(super) fn initialize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    check_words(c, m, &[POLARITY, READY])?;
    write(c, m, POLARITY, 1);
    write(c, m, READY, 1);
    c.gpr[0] = 1;
    call(c, 0x801b_1140, c.pc + 16)
}
pub(super) fn drive<const START: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = get(c, m, POLARITY)?;
    Pins(BASE).update(m, DIR, DATA, DATA | CLOCK);
    c.gpr[0] = level;
    if START {
        Pins(BASE).update(m, OUT, CLOCK, CLOCK);
        c.gpr[4] = BASE;
        c.gpr[28] = c.gpr[3];
        branch(c, (level as i32).cmp(&0), level != 0, 0x801b_e8e0, 52)
    } else {
        c.gpr[3] = BASE;
        branch(c, (level as i32).cmp(&0), level != 0, 0x801b_ec74, 32)
    }
}
pub(super) fn address(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, 0x801b_e510, c.pc + 8)
}
pub(super) fn payload(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = Pins(BASE).update(m, DIR, DATA, DATA | CLOCK);
    c.gpr[31] = BASE;
    c.gpr[24] = 2;
    c.gpr[25] = 0;
    Some(0x801b_ec38)
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Pins(BASE).update(m, OUT, CLOCK, 0);
    c.gpr[31] = BASE;
    c.gpr[30] = 0;
    c.gpr[27] = 2;
    c.gpr[28] = 0;
    test_bit::<0x801b_e604, 36>(c, m)
}
pub(super) fn fetch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let b = byte(m, c.gpr[26])?;
    c.gpr[29] = b;
    c.gpr[30] = 0;
    c.gpr[26] = c.gpr[26].wrapping_add(1);
    test_bit::<0x801b_ea1c, 20>(c, m)
}
pub(super) fn test_bit<const ZERO: u32, const NEXT: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[29] & 0x80;
    c.gpr[0] = bit;
    branch(c, bit.cmp(&0), bit == 0, ZERO, NEXT)
}
pub(super) fn high<const NEXT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pins = Pins::checked(m, c.gpr[31], OUT, OUT)?;
    c.gpr[0] = pins.update(m, OUT, DATA, DATA);
    Some(NEXT)
}

// A zero register index denotes a literal device address in this group.
pub(super) fn edge<const REG: usize, const BIT: u32, const SET: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let base = if REG == 0 { BASE } else { c.gpr[REG] };
    let pins = Pins::checked(m, base, OUT, OUT)?;
    c.gpr[0] = pins.update(m, OUT, BIT, if SET { BIT } else { 0 });
    if REG == 0 {
        c.gpr[3] = BASE;
    }
    call(
        c,
        NOW,
        c.pc + 16 + 4 * u32::from(SET) + 4 * u32::from(REG == 0),
    )
}
pub(super) fn advance<const NEXT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pins = Pins::checked(m, c.gpr[31], OUT, OUT)?;
    c.gpr[0] = pins.update(m, OUT, CLOCK, 0);
    let count = c.gpr[30].wrapping_add(1) as i32;
    c.gpr[30] = count as u32;
    c.gpr[29] = (c.gpr[29] << 1) & 0xfe;
    branch(c, count.cmp(&8), count < 8, NEXT, 28)
}
pub(super) fn listen<const FIXED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pins = Pins::checked(m, if FIXED { BASE } else { c.gpr[31] }, DIR, DIR)?;
    c.gpr[0] = pins.update(m, DIR, DATA, CLOCK);
    if FIXED {
        c.gpr[3] = BASE;
    }
    call(c, NOW, c.pc + if FIXED { 24 } else { 20 })
}
pub(super) fn polarity<const NEXT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = get(c, m, POLARITY)?;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v != 1, NEXT, 12)
}
pub(super) fn ack<const FIXED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pins = Pins::checked(m, if FIXED { BASE } else { c.gpr[31] }, INPUT, INPUT)?;
    let bit = (m.read_u32(pins.0.wrapping_add(INPUT)).unwrap() >> 15) & 1;
    c.gpr[0] = bit;
    if FIXED {
        c.gpr[3] = BASE;
    }
    branch(
        c,
        bit.cmp(&0),
        bit == 0,
        if FIXED { 0x801b_e7e8 } else { 0x801b_ebec },
        if FIXED { 16 } else { 12 },
    )
}
pub(super) fn accepted(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = Pins(BASE).release(m);
    c.gpr[3] = 1;
    c.gpr[4] = BASE;
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb8, c.pc + 60)
}
pub(super) fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pins = Pins::checked(m, c.gpr[31], OUT, DIR)?;
    c.gpr[0] = pins.release(m);
    let remaining = c.gpr[27].wrapping_sub(1) as i32;
    c.gpr[27] = remaining as u32;
    branch(c, remaining.cmp(&0), remaining != 0, 0x801b_e9d8, 52)
}
pub(super) fn stop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = Pins(BASE).update(m, OUT, DATA, DATA);
    c.gpr[3] = c.gpr[28];
    call(c, 0x801b_1180, c.pc + 28)
}
pub(super) fn done(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdac, c.pc + 12)
}
