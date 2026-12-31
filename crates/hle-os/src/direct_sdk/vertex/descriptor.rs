//! Selector tables, two packed descriptor words and the normal flags.
use super::*;

const GET: u32 = 0x801c_3e20;
const TAIL: u32 = 0x801c_39d4;
const OUTPUT: u32 = 0x801c_3fcc;

pub(super) fn bounds<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let attr = c.gpr[3];
    branch(c, attr.cmp(&25), attr > 25, TARGET, 8)
}

fn set(m: &mut Mem, addr: u32, shift: u32, mask: u32, value: u32) -> Option<u32> {
    let packed = (word(m, addr)? & !(mask << shift)) | ((value & mask) << shift);
    m.write_u32(addr, packed).unwrap();
    Some(packed)
}

pub(super) fn single<const OFFSET: u32, const SHIFT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let packed = set(m, base.wrapping_add(OFFSET), SHIFT, 3, c.gpr[4])?;
    c.gpr[3] = base;
    c.gpr[0] = packed;
    Some(TAIL)
}

pub(super) fn normal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let addr = base.wrapping_add(0x520);
    m.ram(addr, 6)?;
    m.write_u8(addr + 4, 1).unwrap();
    m.write_u8(addr + 5, 0).unwrap();
    m.write_u32(addr, c.gpr[4]).unwrap();
    c.gpr[5] = base;
    c.gpr[3] = 1;
    c.gpr[0] = 0;
    Some(TAIL)
}

pub(super) fn has_normal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let v = byte(m, base.wrapping_add(NORMAL))?;
    c.gpr[4] = base;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, 0x801c_39f0, 16)
}

pub(super) fn flag<const BASE: usize, const OFFSET: u32, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = byte(m, c.gpr[BASE].wrapping_add(OFFSET))?;
    c.gpr[0] = value;
    branch(c, value.cmp(&0), (value == 0) == ZERO, TARGET, 12)
}

pub(super) fn apply_normal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let normal = field(m, base, 0x520)?;
    let packed = set(m, base.wrapping_add(LOW), 11, 3, normal)?;
    c.gpr[5] = base;
    c.gpr[0] = normal;
    c.gpr[3] = packed;
    Some(0x801c_3a14)
}

pub(super) fn finish<const BASE: usize, const CLEAR: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let base = c.gpr[BASE];
    let dirty = base.wrapping_add(DIRTY);
    let flags = word(m, dirty)? | 8;
    if CLEAR {
        set(m, base.wrapping_add(LOW), 11, 3, 0)?;
    }
    m.write_u32(dirty, flags).unwrap();
    c.gpr[0] = flags;
    Some(c.lr & !3)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[5] = state(c, m)?;
    c.gpr[7] = 0;
    c.gpr[8] = 1;
    c.gpr[4] = 0x8034_0000;
    Some(0x801c_3bec)
}

struct Descriptor {
    attribute: u32,
    mode: u32,
}

pub(super) fn entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let desc = Descriptor {
        attribute: word(m, c.gpr[3])?,
        mode: field(m, c.gpr[3], 4)?,
    };
    c.gpr[6] = desc.attribute;
    c.gpr[0] = desc.mode;
    branch(
        c,
        desc.attribute.cmp(&25),
        desc.attribute > 25,
        0x801c_3be8,
        16,
    )
}

pub(super) fn write<const OFFSET: u32, const SHIFT: u32, const MASK: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let last = OFFSET == HIGH && SHIFT == 14;
    if last {
        m.ram(c.gpr[3].wrapping_add(8), 4)?;
    }
    c.gpr[6] = set(m, c.gpr[5].wrapping_add(OFFSET), SHIFT, MASK, c.gpr[0])?;
    if last {
        next::<false, true>(c, m)
    } else {
        Some(0x801c_3be8)
    }
}

pub(super) fn reset<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[5].wrapping_add(OFFSET), c.gpr[7])?;
    Some(0x801c_3be8)
}

pub(super) fn save(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    m.ram(sp, 16)?;
    let base = after_store(m, state_ptr(c), sp, top)?;
    let addr = base.wrapping_add(4);
    m.ram(addr, 2)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp + 12, c.gpr[31]).unwrap();
    let size = u32::from(half(m, addr).unwrap());
    c.gpr[1] = sp;
    c.gpr[3] = base;
    c.gpr[0] = size;
    branch(c, size.cmp(&0), size == 0, 0x801c_3e10, 24)
}

pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[31] = field(m, c.gpr[1], 12)?;
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(c.lr & !3)
}

pub(super) fn read<const OFFSET: u32, const SHIFT: u32, const MASK: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let base = state(c, m)?;
    let v = field(m, base, OFFSET)?;
    c.gpr[3] = base;
    c.gpr[0] = (v >> SHIFT) & MASK;
    Some(OUTPUT)
}

pub(super) fn read_flag<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let v = byte(m, base.wrapping_add(OFFSET))?;
    c.gpr[3] = base;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, c.pc + 28, 16)
}

pub(super) fn none(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    Some(OUTPUT)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[4], c.gpr[0])?;
    Some(c.lr & !3)
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let out = c.gpr[3];
    m.ram(out, 4)?;
    push::<32, 29>(c, m)?;
    m.write_u32(out, 0).unwrap();
    c.gpr[31] = 0;
    c.gpr[30] = 0;
    c.gpr[29] = out;
    c.gpr[4] = out.wrapping_add(4);
    c.gpr[3] = 0;
    call(c, GET, c.pc + 56)
}

pub(super) fn get(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[29].wrapping_add(c.gpr[31]);
    store(m, addr, c.gpr[30])?;
    c.gpr[4] = addr.wrapping_add(4);
    c.gpr[3] = c.gpr[30];
    call(c, GET, c.pc + 20)
}

pub(super) fn last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[29].wrapping_add(c.gpr[30] << 3);
    store(m, addr, 25)?;
    c.gpr[3] = 25;
    c.gpr[0] = 25;
    c.gpr[4] = addr.wrapping_add(4);
    call(c, GET, c.pc + 28)
}

pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let low = base.wrapping_add(LOW);
    let flags = base.wrapping_add(NORMAL);
    let dirty = base.wrapping_add(DIRTY);
    let mask = word(m, dirty)? | 8;
    m.ram(low, 8)?;
    m.ram(flags, 2)?;
    m.write_u32(low, 0x200).unwrap();
    m.write_u32(low + 4, 0).unwrap();
    m.write_u8(flags, 0).unwrap();
    m.write_u8(flags + 1, 0).unwrap();
    m.write_u32(dirty, mask).unwrap();
    c.gpr[5] = base;
    c.gpr[0] = mask;
    c.gpr[3] = 0x200;
    c.gpr[4] = 0;
    Some(c.lr & !3)
}
