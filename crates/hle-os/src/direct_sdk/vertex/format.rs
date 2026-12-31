//! Vertex attribute table (VAT). Colors have no fraction field.
//! Texture coordinate four splits between the B and C words.
use super::*;

const GET: u32 = 0x801c_44a0;

struct Format {
    count: u32,
    kind: u32,
    fraction: u32,
}

impl Format {
    fn pack(&self, previous: u32, shift: u32, inline_fraction: bool) -> u32 {
        let mask = if inline_fraction { 511 } else { 15 };
        let bits = (self.count & 1) | ((self.kind & 7) << 1) | ((self.fraction & 31) << 4);
        (previous & !(mask << shift)) | ((bits & mask) << shift)
    }
}

pub(super) fn select<const GETTER: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let offset = c.gpr[3] << 2;
    let attr = c.gpr[4].wrapping_sub(9);
    c.gpr[0] = attr;
    if GETTER {
        c.gpr[4] = base;
        c.gpr[3] = base.wrapping_add(offset);
    } else {
        c.gpr[8] = base.wrapping_add(offset);
        c.gpr[4] = offset;
    }
    branch(
        c,
        attr.cmp(&16),
        attr > 16,
        if GETTER { 0x801c_46e4 } else { 0x801c_4220 },
        24,
    )
}

pub(super) fn list(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let offset = c.gpr[3] << 2;
    c.gpr[6] = base;
    c.gpr[0] = offset;
    c.gpr[5] = 0x8034_0000;
    c.gpr[8] = base.wrapping_add(offset);
    Some(0x801c_43dc)
}

pub(super) fn entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[4];
    let attr = word(m, addr)?;
    let value = Format {
        fraction: byte(m, addr.wrapping_add(12))?,
        kind: field(m, addr, 8)?,
        count: field(m, addr, 4)?,
    };
    let index = attr.wrapping_sub(9);
    c.gpr[6] = attr;
    c.gpr[7] = value.fraction;
    c.gpr[0] = index;
    c.gpr[10] = value.kind;
    c.gpr[9] = value.count;
    branch(c, index.cmp(&16), index > 16, 0x801c_43d8, 28)
}

fn tail(list: bool) -> Option<u32> {
    Some(if list { 0x801c_43d8 } else { 0x801c_4220 })
}

pub(super) fn normal<const LIST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[8].wrapping_add(VAT_A);
    let kind = c.gpr[if LIST { 10 } else { 6 }];
    let count = c.gpr[if LIST { 9 } else { 5 }] as i32;
    let packed = (word(m, addr)? & !0x1c00) | ((kind & 7) << 10);
    m.write_u32(addr, packed).unwrap();
    c.gpr[0] = packed;
    branch(c, count.cmp(&2), count != 2, c.pc + 40, 20)
}

pub(super) fn count<const LIST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[8].wrapping_add(VAT_A);
    let count = c.gpr[if LIST { 9 } else { 5 }];
    let packed = (word(m, addr)? & 0x7fff_fdff) | ((count & 1) << 9);
    m.write_u32(addr, packed).unwrap();
    c.gpr[0] = packed;
    tail(LIST)
}

pub(super) fn write<const OFFSET: u32, const SHIFT: u32, const LIST: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = Format {
        count: c.gpr[if LIST { 9 } else { 5 }],
        kind: c.gpr[if LIST { 10 } else { 6 }],
        fraction: c.gpr[7],
    };
    let addr = c.gpr[8].wrapping_add(OFFSET);
    let color = OFFSET == VAT_A && matches!(SHIFT, 13 | 17);
    let split = OFFSET == VAT_B && SHIFT == 27;
    let packed = value.pack(word(m, addr)?, SHIFT, !color && !split);
    if OFFSET == VAT_C && SHIFT == 23 {
        // The last setter also reads another guest field in this block.
        // Check the actual post-store destination before changing the VAT.
        if LIST {
            m.ram(c.gpr[4].wrapping_add(16), 4)?;
        } else {
            let base = after_store(m, state_ptr(c), addr, packed)?;
            m.ram(base.wrapping_add(FORMATS), 5)?;
        }
        m.write_u32(addr, packed).unwrap();
        return if LIST {
            next::<true, true>(c, m)
        } else {
            dirty(c, m)
        };
    }
    if split {
        let second = c.gpr[8].wrapping_add(VAT_C);
        let high = (word(m, second)? & !31) | (value.fraction & 31);
        m.write_u32(addr, packed).unwrap();
        m.write_u32(second, high).unwrap();
        c.gpr[0] = high;
    } else {
        m.write_u32(addr, packed).unwrap();
        c.gpr[0] = packed;
    }
    tail(LIST)
}

pub(super) fn dirty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let flags = base.wrapping_add(DIRTY);
    let mask = base.wrapping_add(FORMATS);
    let old = word(m, flags)?;
    let formats = byte(m, mask)?;
    let bit = 1u8.checked_shl(c.gpr[3] & 63).unwrap_or(0);
    let updated = formats | u32::from(bit);
    m.write_u32(flags, old | 16).unwrap();
    m.write_u8(mask, updated as u8).unwrap();
    c.gpr[5] = base;
    c.gpr[0] = updated;
    c.gpr[3] = formats;
    c.gpr[4] = old;
    Some(c.lr & !3)
}

pub(super) fn read<const OFFSET: u32, const SHIFT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(OFFSET);
    let color = OFFSET == VAT_A && matches!(SHIFT, 13 | 17);
    let split = OFFSET == VAT_B && SHIFT == 27;
    let fraction = if split {
        c.gpr[3].wrapping_add(VAT_C)
    } else {
        addr
    };
    let count = (word(m, addr)? >> SHIFT) & 1;
    m.ram(fraction, 4)?;
    m.ram(c.gpr[5], 4)?;
    m.ram(c.gpr[6], 4)?;
    m.ram(c.gpr[7], 1)?;
    // Outputs may be aliases of each other or the packed input.
    m.write_u32(c.gpr[5], count).unwrap();
    let kind = (word(m, addr).unwrap() >> (SHIFT + 1)) & 7;
    m.write_u32(c.gpr[6], kind).unwrap();
    let bits = if color {
        0
    } else {
        let shift = if split { 0 } else { SHIFT + 4 };
        (word(m, fraction).unwrap() >> shift) & 31
    };
    m.write_u8(c.gpr[7], bits as u8).unwrap();
    if color {
        c.gpr[4] = count;
        c.gpr[3] = kind;
    }
    c.gpr[0] = bits;
    Some(c.lr & !3)
}

pub(super) fn get_count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = (field(m, c.gpr[3], VAT_A)? >> 9) & 1;
    store(m, c.gpr[5], count)?;
    c.gpr[0] = count;
    branch(c, count.cmp(&1), count != 1, 0x801c_4520, 20)
}

pub(super) fn get_kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = (field(m, c.gpr[3], VAT_A)? >> 10) & 7;
    store(m, c.gpr[6], kind)?;
    c.gpr[0] = kind;
    branch(c, kind.cmp(&1), kind == 1, 0x801c_4540, 20)
}

pub(super) fn zero(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[7], 0)?;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let out = c.gpr[4];
    m.ram(out, 4)?;
    push::<32, 29>(c, m)?;
    c.gpr[31] = 9;
    c.gpr[30] = out;
    c.gpr[29] = c.gpr[3];
    get(c, m)
}

pub(super) fn get(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let out = c.gpr[30];
    store(m, out, c.gpr[31])?;
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = out.wrapping_add(4);
    c.gpr[6] = out.wrapping_add(8);
    c.gpr[7] = out.wrapping_add(12);
    call(c, GET, 0x801c_4740)
}
