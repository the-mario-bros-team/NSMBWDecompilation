//! Report-type commands use a ring pointer instead of a controller pointer.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<128, 29>(c, m)?;
    let sp = c.gpr[1];
    let flag = c.gpr[5];
    let combined = flag | flag.wrapping_neg();
    let mask = ((combined as i32) >> 31) as u32;
    let mode = 4 & !mask;
    m.write_u32(sp + 56, 18).unwrap();
    m.write_u16(sp + 82, 2).unwrap();
    m.write_u8(sp + 60, mode as u8).unwrap();
    m.write_u32(sp + 100, c.gpr[6]).unwrap();
    c.gpr[0] = mode;
    c.gpr[8] = 18;
    c.gpr[7] = 2;
    c.gpr[5] = mask;
    c.gpr[30] = c.gpr[3];
    c.xer = (c.xer & !XER_CA)
        | if combined & 0x7fff_ffff != 0 {
            XER_CA
        } else {
            0
        };
    let format = c.gpr[4];
    branch(c, format.cmp(&15), format > 15, 0x801e_4d74, 80)
}
pub(super) fn dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[4] << 2;
    let target = word(m, 0x8034_3e4cu32.wrapping_add(off))?;
    c.gpr[0] = off;
    c.gpr[3] = target;
    c.ctr = target;
    Some(target & !3)
}
pub(super) fn id<const ID: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[1].wrapping_add(61), ID)?;
    c.gpr[0] = ID;
    Some(0x801e_4d74)
}
pub(super) fn stage(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let record = Command::read(m, c.gpr[1].wrapping_add(56))?;
    let dest = c.gpr[1].wrapping_add(8);
    m.ram(dest, 48)?;
    record.publish(m, dest);
    c.gpr[31] = record.id;
    for (i, w) in record.body.into_iter().enumerate() {
        c.gpr[12 - i] = w;
    }
    c.gpr[0] = record.callback;
    call(c, DISABLE, c.pc + 100)
}
pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pair = m.ram(c.gpr[30], 2)?;
    let tail = u32::from(pair[0]);
    let delta = u32::from(pair[1]).wrapping_sub(tail);
    let n = delta as i8 as i32;
    c.gpr[4] = tail;
    c.gpr[0] = delta;
    c.gpr[29] = n as u32;
    branch(c, n.cmp(&0), n >= 0, 0x801e_4e00, 20)
}
pub(super) fn room(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = word(m, c.gpr[30].wrapping_add(8))?;
    let limit = size.wrapping_sub(1);
    let used = c.gpr[29];
    c.gpr[3] = size;
    c.gpr[0] = limit;
    branch(c, limit.cmp(&used), limit != used, 0x801e_4e24, 16)
}

struct Slot {
    offset: u32,
    destination: u32,
}
impl Slot {
    fn read(m: &Mem, ring: u32) -> Option<Self> {
        let head = byte(m, ring.wrapping_add(1))? as i8;
        let offset = (i32::from(head) * 48) as u32;
        let base = word(m, ring.wrapping_add(4))?;
        Some(Self {
            offset,
            destination: base.wrapping_add(offset),
        })
    }
}
pub(super) fn transfer<const SEND: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = Slot::read(m, c.gpr[30])?;
    c.gpr[0] = slot.offset;
    c.gpr[4] = if SEND { c.gpr[1].wrapping_add(8) } else { 0 };
    c.gpr[3] = slot.destination;
    c.gpr[5] = 48;
    call(c, if SEND { COPY } else { ZERO }, c.pc + 32)
}
pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ring = c.gpr[30];
    let addr = ring.wrapping_add(1);
    let head = byte(m, addr)? as i8 as u32;
    let limit = word(m, ring.wrapping_add(8))?.wrapping_sub(1);
    let delta = head.wrapping_sub(limit);
    let mask = u32::from(delta == 0).wrapping_neg();
    let next = head.wrapping_add(1) & !mask;
    m.write_u8(addr, next as u8).unwrap();
    c.gpr[0] = next;
    c.gpr[3] = c.gpr[31];
    c.gpr[4..7].copy_from_slice(&[mask, delta, head]);
    c.xer = (c.xer & !XER_CA) | (mask & XER_CA);
    call(c, RESTORE, c.pc + 52)
}
pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pc = pop::<128, 29>(c, m)?;
    c.gpr[3] = 1;
    Some(pc)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    call(c, DISABLE, c.pc + 28)
}
pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ring = c.gpr[30];
    m.ram(ring, 12)?;
    let size = word(m, ring + 8)?;
    m.write_u8(ring, 0).unwrap();
    let base = word(m, ring + 4).unwrap();
    m.write_u8(ring + 1, 0).unwrap();
    c.gpr[0] = size;
    c.gpr[4] = 0;
    c.gpr[31] = c.gpr[3];
    c.gpr[5] = size.wrapping_mul(48);
    c.gpr[3] = base;
    call(c, ZERO, c.pc + 36)
}
