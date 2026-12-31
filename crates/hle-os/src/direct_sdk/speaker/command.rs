//! A command occupies twelve big-endian words. Preserve all stack bytes
//! outside the selected fields, including padding copied into the queue.
use super::{call, Cpu, Mem, COPY, DISABLE};

pub(in super::super) struct Command {
    pub(in super::super) id: u32,
    pub(in super::super) body: [u32; 10],
    pub(in super::super) callback: u32,
}

impl Command {
    pub(in super::super) fn read(m: &Mem, address: u32) -> Option<Self> {
        let bytes = m.ram(address, 48)?;
        let at = |i: usize| u32::from_be_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap());
        Some(Self {
            id: at(0),
            body: std::array::from_fn(|i| at(i + 1)),
            callback: at(11),
        })
    }

    // The caller has checked the whole destination before touching RAM.
    pub(in super::super) fn publish(&self, m: &mut Mem, dst: u32) {
        m.write_u32(dst, self.id).unwrap();
        for (i, value) in self.body.iter().enumerate() {
            m.write_u32(dst + 4 + 4 * i as u32, *value).unwrap();
        }
        m.write_u32(dst + 44, self.callback).unwrap();
    }
}

pub(super) fn simple<const SLOT: u32, const ID: u32, const DATA: u8>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let src = c.gpr[1].wrapping_add(SLOT);
    m.ram(src, 96)?;
    if DATA == 0 {
        m.write_u8(src + 4, DATA).unwrap();
        m.write_u16(src + 26, 1).unwrap();
    } else {
        m.write_u16(src + 26, 1).unwrap();
        m.write_u8(src + 4, DATA).unwrap();
    }
    m.write_u32(src, ID).unwrap();
    m.write_u32(src + 44, 0).unwrap();
    let record = Command::read(m, src).unwrap();
    record.publish(m, src + 48);
    c.gpr[27] = record.id;
    for i in 0..9 {
        c.gpr[11 - i] = record.body[i];
    }
    c.gpr[0] = record.body[9];
    c.gpr[12] = record.callback;
    call(c, DISABLE, c.pc + if DATA == 0 { 120 } else { 124 })
}

pub(super) fn completion(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[1].wrapping_add(0x158);
    m.ram(src, 96)?;
    m.write_u8(src + 4, 0).unwrap();
    m.write_u16(src + 26, 1).unwrap();
    m.write_u32(src, 0x15).unwrap();
    m.write_u32(src + 44, c.gpr[28]).unwrap();
    m.write_u32(src + 40, 0).unwrap();
    let record = Command::read(m, src).unwrap();
    record.publish(m, src + 48);
    c.gpr[12] = record.id;
    for i in 0..8 {
        c.gpr[10 - i] = record.body[i];
    }
    c.gpr[0] = record.body[8];
    c.gpr[11] = 0;
    call(c, DISABLE, c.pc + 120)
}

// Register writes begin with a stack-local register number, size and payload.
// Each of the three copies is dispatched separately before staging.
pub(super) fn prepare<const SLOT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let (address, reg, size, len) = match SLOT {
        0x308 => (0x20, 0x04a2_0009, 0xd, 64),
        0x2a8 => (0x1c, 0x04a2_0001, 0xb, 68),
        0x218 => (0x18, 0x04a2_0001, 0xa, 68),
        0x68 => (0x14, 0x04a2_0008, 8, 60),
        _ => return None,
    };
    m.ram(sp, (SLOT + 48) as usize)?;
    let dst = sp + SLOT;
    let bytes = if SLOT == 0x218 { 7 } else { 1 };
    if SLOT == 0x68 {
        m.write_u32(sp + address, reg).unwrap();
        m.write_u8(sp + 9, 1).unwrap();
    } else {
        let (offset, value) = match SLOT {
            0x308 => (0xe, 1),
            0x2a8 => (0xc, 0x80),
            _ => (0x30, m.ram(c.gpr[13].wrapping_sub(0x4bc9), 1)?[0]),
        };
        m.write_u8(sp + offset, value).unwrap();
        m.write_u32(sp + address, reg).unwrap();
    }
    m.write_u8(sp + size, bytes).unwrap();
    m.write_u32(dst, 0x16).unwrap();
    m.write_u16(dst + 26, 0x15).unwrap();
    m.write_u32(dst + 44, if SLOT == 0x68 { c.gpr[28] } else { 0 })
        .unwrap();
    if SLOT == 0x68 {
        c.gpr[0] = 0x15;
        c.gpr[6] = 0x16;
        c.gpr[7] = 1;
    } else {
        c.gpr[0] = 0;
        c.gpr[6] = 0x15;
        c.gpr[7] = 0x16;
        if SLOT == 0x308 {
            c.gpr[8] = reg;
            c.gpr[9] = 1;
        } else {
            c.gpr[8] = bytes as u32;
        }
    }
    c.gpr[3..6].copy_from_slice(&[dst + 4, sp + address, 4]);
    call(c, COPY, c.pc + len)
}

pub(super) fn copy<const DST: u32, const SRC: u32, const LEN: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let sp = c.gpr[1];
    c.gpr[3..6].copy_from_slice(&[sp.wrapping_add(DST), sp.wrapping_add(SRC), LEN]);
    call(c, COPY, c.pc + 16)
}

pub(super) fn stage<const SRC: u32, const DST: u32, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let sp = c.gpr[1];
    let dst = sp.wrapping_add(DST);
    let record = Command::read(m, sp.wrapping_add(SRC))?;
    m.ram(dst, 48)?;
    record.publish(m, dst);
    c.gpr[REG] = record.id;
    for i in 0..10 {
        c.gpr[12 - i] = record.body[i];
    }
    c.gpr[0] = record.callback;
    call(c, DISABLE, c.pc + 100)
}

#[test]
fn command_keeps_all_words_after_ram_is_dropped() {
    let record = {
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        for i in 0..12 {
            m.write_u32(0x8001_0001 + 4 * i, i + 13).unwrap();
        }
        Command::read(&m, 0xc001_0001).unwrap()
    };
    assert_eq!((record.id, record.callback), (13, 24));
    assert_eq!(record.body, std::array::from_fn(|i| 14 + i as u32));
}
