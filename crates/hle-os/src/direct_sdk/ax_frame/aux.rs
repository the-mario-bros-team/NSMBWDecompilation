//! Each auxiliary bus has a callback, an argument and three dirty bytes.
//! The third bus has a shorter bank stride. Reload live fields on entry.
use super::{call, compare, restore_frame, save, sda, store, word, Cpu, Mem};

const BASE: u32 = 0x8037_8d20;
const STRIDES: [u32; 3] = [0x600, 0x600, 0x480];
const STACK: [u32; 3] = [0x30, 0x14, 8];
const FILL: u32 = 0x5178;
const READ: u32 = 0x5174;
const WRITE: u32 = 0x5170;

fn callback(c: &Cpu, bus: usize) -> u32 {
    sda(c, 0x5140 + 4 * bus as u32)
}
fn flags(c: &Cpu, bus: usize) -> u32 {
    sda(c, 0x5134 + 4 * bus as u32)
}

fn bank(c: &Cpu, bus: usize) -> u32 {
    if bus == 0 {
        c.gpr[8]
    } else {
        c.gpr[31].wrapping_add(bus as u32 * 0x1200)
    }
}

pub(super) fn present<const B: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, callback(c, B))?;
    c.gpr[0] = target;
    compare(c, (target as i32).cmp(&0));
    Some(c.pc + if target == 0 { 40 } else { 12 })
}

pub(super) fn pointer<const B: usize, const INPUT: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = word(m, sda(c, if INPUT { WRITE } else { READ }))?;
    let base = BASE + B as u32 * 0x1200;
    let address = base.wrapping_add(index.wrapping_mul(STRIDES[B]));
    store(m, c.gpr[3], address)?;
    c.gpr[4] = base;
    c.gpr[0] = address;
    Some(c.lr & !3)
}

pub(super) fn null(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3], 0)?;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

struct Banks {
    write: u32,
    read: u32,
}

impl Banks {
    fn capture(c: &Cpu, m: &Mem) -> Option<Self> {
        Some(Self {
            write: word(m, sda(c, WRITE))?,
            read: word(m, sda(c, READ))?,
        })
    }
    fn addresses(index: u32) -> [u32; 3] {
        std::array::from_fn(|i| {
            (BASE + i as u32 * 0x1200).wrapping_add(index.wrapping_mul(STRIDES[i]))
        })
    }
}

pub(super) fn enter_aux(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    // Saving registers can change either bank index through a RAM mirror.
    m.ram(sda(c, READ), 8)?;
    m.ram(sda(c, 0x516c), 24)?;
    m.ram(callback(c, 0), 4)?;
    save::<3>(c, m, 96)?;
    let slots = Banks::capture(c, m).unwrap();
    let target = word(m, callback(c, 0)).unwrap();
    let [wa, wb, wc] = Banks::addresses(slots.write);
    let [ra, rb, rc] = Banks::addresses(slots.read);
    for (off, value) in [
        (0x5158, wa),
        (0x5160, wb),
        (0x515c, ra),
        (0x5164, rb),
        (0x5168, wc),
        (0x516c, rc),
    ] {
        m.write_u32(sda(c, off), value).unwrap();
    }
    c.gpr[31] = BASE;
    c.gpr[0] = rc;
    c.gpr[3..10].copy_from_slice(&[wc, BASE + 0x2400, rb, ra, slots.read, BASE, slots.write]);
    compare(c, (target as i32).cmp(&0));
    Some(if target == 0 {
        0x801a_0a1c
    } else {
        0x801a_0970
    })
}

pub(super) fn layout<const B: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, sda(c, 0x5118))?;
    c.gpr[0] = mode;
    compare(c, mode.cmp(&2));
    Some(if mode == 2 {
        [0x801a_097c, 0x801a_0a78, 0x801a_0bd0][B]
    } else {
        [0x801a_09d0, 0x801a_0ad0, 0x801a_0b80][B]
    })
}

pub(super) fn prepare<const B: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = word(m, sda(c, FILL))?;
    let base = bank(c, B).wrapping_add(index.wrapping_mul(STRIDES[B]));
    let out = c.gpr[1].wrapping_add(STACK[B]);
    m.ram(out, 12)?;
    let mid = base.wrapping_add(0x180);
    let end = base.wrapping_add(0x300);
    m.write_u32(out, base).unwrap();
    m.write_u32(out + 4, mid).unwrap();
    m.write_u32(out + 8, end).unwrap();
    c.gpr[0] = end;
    c.gpr[3..6].copy_from_slice(&[base, 0x480, mid]);
    call(c, 0x801a_c440, if B == 0 { 40 } else { 44 })
}

struct Hook {
    target: u32,
    arg: u32,
}

impl Hook {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        Some(Self {
            target: word(m, addr)?,
            arg: word(m, addr.wrapping_sub(12))?,
        })
    }
}

pub(super) fn invoke<const B: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let hook = Hook::read(m, callback(c, B))?;
    c.gpr[3] = c.gpr[1].wrapping_add(STACK[B]);
    c.gpr[4] = hook.arg;
    c.gpr[12] = hook.target;
    c.ctr = hook.target;
    call(c, hook.target & !3, 20)
}

pub(super) fn sync<const B: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[1].wrapping_add(STACK[B]))?;
    c.gpr[4] = 0x480;
    call(c, 0x801a_c4d0, 12)
}

pub(super) fn dirty<const B: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = word(m, sda(c, FILL))?;
    let table = flags(c, B);
    let flag = m.ram(table.wrapping_add(index), 1)?[0];
    c.gpr[0] = flag.into();
    c.gpr[3] = index;
    c.gpr[30] = table;
    compare(c, flag.cmp(&0));
    Some(if flag == 0 {
        [0x801a_0a60, 0x801a_0b68, 0x801a_0c24][B]
    } else {
        c.pc + 20
    })
}

pub(super) fn clear<const B: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[3].wrapping_mul(STRIDES[B]);
    let base = bank(c, B);
    let dest = base.wrapping_add(offset);
    c.gpr[0] = if B == 0 { offset } else { base };
    c.gpr[3..6].copy_from_slice(&[dest, 0, STRIDES[B]]);
    c.gpr[29] = dest;
    call(c, 0x8000_46b4, if B == 0 { 24 } else { 28 })
}

pub(super) fn flush<const B: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = STRIDES[B];
    call(c, 0x801a_c470, 12)
}

fn reset_flag(c: &Cpu, m: &mut Mem) -> Option<()> {
    let index = word(m, sda(c, FILL))?;
    let addr = c.gpr[30].wrapping_add(index);
    m.ram(addr, 1)?;
    m.write_u8(addr, 0).unwrap();
    Some(())
}

pub(super) fn probe<const B: usize, const RESET: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = callback(c, B);
    m.ram(slot, 4)?;
    if RESET {
        reset_flag(c, m)?;
        c.gpr[3] = 0;
    }
    let target = word(m, slot).unwrap();
    c.gpr[0] = target;
    compare(c, (target as i32).cmp(&0));
    Some(match (B, target == 0) {
        (1, true) => 0x801a_0b20,
        (1, false) => 0x801a_0a6c,
        (_, true) => 0x801a_0bd0,
        (_, false) => 0x801a_0b74,
    })
}

pub(super) fn recheck(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, callback(c, 2))?;
    c.gpr[0] = target;
    compare(c, (target as i32).cmp(&0));
    Some(if target == 0 {
        0x801a_0bdc
    } else {
        0x801a_0c24
    })
}

pub(super) fn rotate<const RESET: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(sda(c, FILL), 12)?;
    m.ram(c.gpr[1].wrapping_add(84), 20)?;
    if RESET {
        reset_flag(c, m)?;
    }
    let banks = Banks::capture(c, m).unwrap();
    let write = banks.write.wrapping_add(1);
    let read = banks.read.wrapping_add(1);
    let fill = word(m, sda(c, FILL)).unwrap().wrapping_add(1);
    m.write_u32(sda(c, WRITE), write % 3).unwrap();
    m.write_u32(sda(c, READ), read % 3).unwrap();
    m.write_u32(sda(c, FILL), fill % 3).unwrap();
    c.gpr[3..8].copy_from_slice(&[fill, read % 3, read, write % 3, write]);
    let target = restore_frame::<3>(c, m, 96).unwrap();
    // The longer path reaches the block size limit just before the return.
    Some(if RESET { 0x801a_0c98 } else { target })
}

pub(super) fn install<const B: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = callback(c, B);
    let arg = addr.wrapping_sub(12);
    m.ram(addr, 4)?;
    m.ram(arg, 4)?;
    let target = c.gpr[31];
    m.write_u32(addr, target).unwrap();
    m.write_u32(arg, c.gpr[30]).unwrap();
    c.gpr[31] = c.gpr[3];
    compare(c, (target as i32).cmp(&0));
    Some(c.pc + if target == 0 { 20 } else { 36 })
}

pub(super) fn mark<const B: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = flags(c, B);
    c.gpr[4] = 1;
    c.gpr[5] = 3;
    call(c, 0x8000_46b4, 16)
}

pub(super) fn read_pair<const B: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = callback(c, B);
    let target = word(m, addr)?;
    let arg = addr.wrapping_sub(12);
    m.ram(arg, 4)?;
    m.ram(c.gpr[4], 4)?;
    store(m, c.gpr[3], target)?;
    // An output pointer can name the live argument field.
    let value = word(m, arg).unwrap();
    m.write_u32(c.gpr[4], value).unwrap();
    c.gpr[0] = value;
    Some(c.lr & !3)
}

#[test]
fn banks_and_hook_own_their_fields_after_ram_is_dropped() {
    let (banks, hook) = {
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        let mut c = Cpu::new();
        c.gpr[13] = 0x8002_0000;
        m.write_u32(sda(&c, WRITE), 1).unwrap();
        m.write_u32(sda(&c, READ), 2).unwrap();
        let slot = callback(&c, 2);
        m.write_u32(slot, 45).unwrap();
        m.write_u32(slot - 12, 62).unwrap();
        (
            Banks::capture(&c, &m).unwrap(),
            Hook::read(&m, slot).unwrap(),
        )
    };
    assert_eq!((banks.write, banks.read), (1, 2));
    assert_eq!((hook.target, hook.arg), (45, 62));
    assert_eq!(
        Banks::addresses(banks.read),
        [BASE + 0xc00, BASE + 0x1e00, BASE + 0x2d00]
    );
}
