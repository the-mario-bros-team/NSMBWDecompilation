//! Decode a single item into the caller's 32-byte descriptor.
use super::*;

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = 0;
    c.gpr[5] = 32;
    call(c, FILL, c.pc + 44)
}

struct ItemHeader {
    kind: u32,
    name: u32,
    length: u32,
    value: u32,
}
impl ItemHeader {
    fn load(m: &Mem, addr: u32) -> Option<Self> {
        let tag = byte(m, addr)?;
        let name = addr.wrapping_add(1);
        let length = (tag & 31) + 1;
        Some(Self {
            kind: tag & 0xe0,
            name,
            length,
            value: name.wrapping_add(length),
        })
    }
}

pub(super) fn decode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let h = ItemHeader::load(m, c.gpr[30])?;
    let dst = c.gpr[31].wrapping_add(12);
    m.ram(dst, 16)?;
    m.write_u32(dst + 8, h.name).unwrap();
    m.write_u32(dst, h.length).unwrap();
    m.write_u32(dst + 12, h.value).unwrap();
    c.gpr[0] = h.length;
    c.gpr[4] = h.name;
    c.gpr[3] = h.value;
    c.gpr[6] = h.kind;
    branch(c, h.kind.cmp(&96), h.kind == 96, 0x801d_c190, 48)
}

pub(super) fn kind<const TAG: i32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let tag = c.gpr[6] as i32;
    branch(c, tag.cmp(&TAG), tag == TAG, TARGET, 8)
}

pub(super) fn scalar<const LEN: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[31].wrapping_add(16), LEN)?;
    c.gpr[0] = LEN;
    Some(0x801d_c20c)
}

pub(super) fn array<const WIDTH: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3];
    let encoded = if WIDTH == 1 {
        byte(m, addr)?
    } else {
        u32::from(half(m, addr)?)
    };
    let dst = c.gpr[31].wrapping_add(16);
    m.ram(dst, 16)?;
    let previous = word(m, dst + 12)?;
    let size = previous.wrapping_add(WIDTH);
    let value = addr.wrapping_add(WIDTH);
    m.write_u32(dst, encoded + 1).unwrap();
    m.write_u32(dst + 8, value).unwrap();
    m.write_u32(dst + 12, size).unwrap();
    c.gpr[5] = encoded;
    c.gpr[4] = value;
    c.gpr[3] = previous;
    c.gpr[0] = size;
    if WIDTH == 1 {
        Some(0x801d_c20c)
    } else {
        variable(c, m)
    }
}

pub(super) fn variable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let tag = c.gpr[6];
    compare(c, tag.cmp(&64));
    Some(if tag == 64 { 0x801d_c21c } else { 0x801d_c214 })
}

pub(super) fn wide(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let tag = c.gpr[6];
    branch(c, tag.cmp(&32), tag != 32, 0x801d_c228, 8)
}

pub(super) fn flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(9), 64)?;
    c.gpr[0] = 64;
    Some(0x801d_c23c)
}

pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[31];
    let value = word(m, addr.wrapping_add(24))?;
    let size = word(m, addr.wrapping_add(16))?;
    put(m, addr.wrapping_add(8), c.gpr[6])?;
    c.gpr[3] = addr;
    c.gpr[4] = value;
    c.gpr[5] = size;
    call(c, COPY, c.pc + 20)
}

pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let name = word(m, base.wrapping_add(12))?;
    let size = word(m, base.wrapping_add(16))?;
    let extra = word(m, base.wrapping_add(28))?;
    let total = name.wrapping_add(size).wrapping_add(extra).wrapping_add(1);
    // A mirrored descriptor can overwrite a saved register or the return PC.
    m.ram(c.gpr[1], 24)?;
    store(m, base.wrapping_add(28), total)?;
    c.gpr[3] = u32::from(size != 0);
    c.gpr[4] = extra;
    pop::<16, 30>(c, m)
}
