//! Publish preloaded texture registers while preserving partial packets.
use super::*;

struct RegisterIds {
    mode: u32,
    level: u32,
    image: u32,
    even: u32,
    odd: u32,
    base: u32,
}

impl RegisterIds {
    fn read(m: &Mem, addr: u32) -> Self {
        let id = |off| byte(m, addr + off).unwrap();
        Self {
            mode: id(0),
            level: id(8),
            image: id(16),
            even: id(24),
            odd: id(32),
            base: id(40),
        }
    }
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    let cache = c.gpr[4];
    let unit = c.gpr[5];
    let table = c.gpr[13].wrapping_sub(0x60c0).wrapping_add(unit);
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    m.ram(obj, 12)?;
    m.ram(cache, 4)?;
    m.ram(table, 41)?;
    m.ram(sp, 40)?;
    // Mode is read before the nonvolatile register saves. The other
    // fields see those writes when the object overlaps the frame.
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    let mode = word(m, obj).unwrap();
    for i in (28..=31).rev() {
        m.write_u32(sp + 16 + (i - 28) * 4, c.gpr[i as usize])
            .unwrap();
    }
    let ids = RegisterIds::read(m, table);
    c.gpr[1] = sp;
    c.gpr[0] = ids.odd;
    c.gpr[11] = tag(word(m, obj + 4).unwrap(), ids.level);
    c.gpr[10] = ids.image;
    c.gpr[9] = tag(word(m, obj + 8).unwrap(), ids.image);
    c.gpr[12] = tag(mode, ids.mode);
    c.gpr[8] = ids.even;
    m.write_u8(FIFO, 97).unwrap();
    c.gpr[7] = tag(word(m, cache).unwrap(), ids.even);
    c.gpr[6] = c.gpr[13].wrapping_sub(0x6098);
    c.gpr[31] = unit;
    c.gpr[30] = obj;
    c.gpr[29] = DEVICE;
    c.gpr[28] = 97;
    c.gpr[5] = ids.base;
    Some(c.pc + 128)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    let cache = c.gpr[4];
    let dst = port(m, c.gpr[29])?;
    let cmd = c.gpr[28];
    m.ram(obj, 32)?;
    m.ram(cache, 8)?;
    m.write_u32(dst, c.gpr[12]).unwrap();
    let odd = tag(word(m, cache + 4).unwrap(), c.gpr[0]);
    m.write_u8(dst, cmd as u8).unwrap();
    let flag = byte(m, obj + 31).unwrap() & 2;
    m.write_u32(dst, c.gpr[11]).unwrap();
    let base = tag(word(m, obj + 12).unwrap(), c.gpr[5]);
    for value in [c.gpr[9], c.gpr[7], odd] {
        send(m, dst, cmd, value);
    }
    m.write_u8(dst, cmd as u8).unwrap();
    for (addr, value) in [
        (obj, c.gpr[12]),
        (obj + 4, c.gpr[11]),
        (obj + 8, c.gpr[9]),
        (cache, c.gpr[7]),
        (cache + 4, odd),
        (obj + 12, base),
    ] {
        m.write_u32(addr, value).unwrap();
    }
    m.write_u32(dst, base).unwrap();
    c.gpr[6] = odd;
    c.gpr[0] = base;
    branch(c, flag.cmp(&0), flag != 0, 0x801c_7464, 96)
}

pub(super) fn finish_load(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let image = word(m, c.gpr[30].wrapping_add(8))?;
    let mode = word(m, c.gpr[30])?;
    let indexed = gx.wrapping_add(c.gpr[31] << 2);
    let first = indexed.wrapping_add(0x564);
    let second = indexed.wrapping_add(0x584);
    let dirty = gx.wrapping_add(DIRTY);
    let flag = gx.wrapping_add(2);
    m.ram(c.gpr[1], 40)?;
    m.ram(first, 4)?;
    m.ram(second, 4)?;
    m.ram(dirty, 4)?;
    m.ram(flag, 2)?;
    m.write_u32(first, image).unwrap();
    m.write_u32(second, mode).unwrap();
    let next = word(m, dirty).unwrap() | 1;
    m.write_u32(dirty, next).unwrap();
    m.write_u16(flag, 0).unwrap();
    c.gpr[6] = gx;
    c.gpr[3] = next;
    c.gpr[5] = image;
    c.gpr[4] = indexed;
    pop::<32, 28>(c, m)
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let gx = after_store(m, slot(c), top.wrapping_sub(16), top)?;
    let addr = gx.wrapping_add(0x518);
    m.ram(addr, 4)?;
    push::<16, 30>(c, m)?;
    let target = word(m, addr).unwrap();
    c.gpr[5] = gx;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 44)
}

pub(super) fn preloaded(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = c.gpr[30];
    c.gpr[5] = c.gpr[31];
    call(c, 0x801c_7350, c.pc + 16)
}
