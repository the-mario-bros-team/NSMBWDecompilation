//! Controller command framing and registration of the two device banks.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<272, 30>(c, m)?;
    c.gpr[31] = STRINGS;
    c.gpr[30] = c.gpr[3];
    trace(c, STRINGS + 0x8f8, 40)
}
pub(super) fn limit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let len = word(m, c.gpr[13].wrapping_sub(0x4b20))?;
    c.gpr[3] = len;
    c.gpr[0] = 251;
    branch(c, len.cmp(&251), len >= 251, 0x801f_4078, 16)
}
pub(super) fn address(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let address = word(m, c.gpr[13].wrapping_sub(0x4b28))?;
    let dst = c.gpr[1].wrapping_add(8);
    m.ram(dst, 4)?;
    for (i, b) in address.to_le_bytes().into_iter().enumerate() {
        m.write_u8(dst + i as u32, b).unwrap();
    }
    let len = c.gpr[3] & 255;
    c.gpr[0] = address >> 24;
    c.gpr[5] = 0;
    c.gpr[30] = len;
    c.gpr[4] = (address >> 8) & 255;
    c.gpr[3] = (address >> 16) & 255;
    let field = (if len == 0 { 2 } else { 4 }) | (c.xer >> 31);
    c.cr = (c.cr & !0xf0) | (field << 4);
    Some(if len == 0 { 0x801f_4178 } else { c.pc + 52 })
}
pub(super) fn groups(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[30] as i32;
    c.gpr[6] = c.gpr[30].wrapping_sub(8);
    branch(c, len.cmp(&8), len <= 8, 0x801f_4144, 12)
}
pub(super) fn negative(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0;
    Some(if c.cr_field(6) & 8 != 0 {
        0x801f_40d0
    } else {
        c.pc + 8
    })
}
pub(super) fn bound(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[30] as i32;
    c.gpr[3] = 0x8000_0000;
    c.gpr[0] = 0x7fff_fffe;
    branch(c, len.cmp(&0x7fff_fffe), len > 0x7fff_fffe, 0x801f_40d0, 16)
}
pub(super) fn positive(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 1;
    compare(c, 1.cmp(&0));
    Some(c.pc + 12)
}
pub(super) fn bulk(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let remaining = c.gpr[6];
    c.gpr[0] = remaining.wrapping_add(7) >> 3;
    c.gpr[7] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = c.gpr[31].wrapping_add(0xe8);
    c.ctr = c.gpr[0];
    branch(
        c,
        (remaining as i32).cmp(&0),
        remaining as i32 <= 0,
        0x801f_4144,
        28,
    )
}
pub(super) fn copy<const N: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cursor = if N == 8 { 7 } else { 6 };
    let base = c.gpr[4].wrapping_add(c.gpr[5]);
    let src = base.wrapping_add(8);
    let dst = c.gpr[cursor].wrapping_add(4);
    m.ram(src, N)?;
    m.ram(dst, N)?;
    // Byte pairs are interleaved even when the destination aliases a later read.
    let mut last = 0;
    for i in 0..N as u32 {
        last = byte(m, src + i).unwrap();
        m.write_u8(dst + i, last as u8).unwrap();
    }
    c.gpr[3] = base;
    c.gpr[0] = last;
    c.gpr[5] = c.gpr[5].wrapping_add(N as u32);
    c.gpr[cursor] = c.gpr[cursor].wrapping_add(N as u32);
    repeat(c, c.pc, if N == 8 { 80 } else { 24 })
}
pub(super) fn remainder(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let pos = c.gpr[5];
    let len = c.gpr[30];
    c.gpr[6] = c.gpr[1].wrapping_add(8).wrapping_add(pos);
    c.gpr[0] = len.wrapping_sub(pos);
    c.gpr[4] = c.gpr[31].wrapping_add(0xe8);
    c.ctr = c.gpr[0];
    let order = (pos as i32).cmp(&(len as i32));
    branch(c, order, !order.is_lt(), 0x801f_4178, 28)
}
pub(super) fn report(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4b24), c.gpr[30])?;
    c.gpr[4] = c.gpr[30];
    trace(c, c.gpr[31].wrapping_add(0x8d8), 16)
}
pub(super) fn submit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0xfc4c;
    c.gpr[0] = c.gpr[30].wrapping_add(4);
    c.gpr[6] = 0x801f_3dd0;
    c.gpr[4] = c.gpr[0] & 255;
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    call(c, 0x8020_37cc, c.pc + 36)
}
pub(super) fn append(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = STRINGS;
    trace(c, STRINGS + 0x938, 32)
}
struct CommandHeader {
    address: u32,
    length: u32,
}
impl CommandHeader {
    fn read(m: &Mem, src: u32) -> Option<Self> {
        let bytes = m.ram(src, 8)?;
        Some(Self {
            address: u32::from_le_bytes(bytes[..4].try_into().ok()?),
            length: u32::from_le_bytes(bytes[4..].try_into().ok()?),
        })
    }
}
pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[13].wrapping_sub(0x5048))? as i32;
    let src = c.gpr[31].wrapping_add(0xe8);
    let h = CommandHeader::read(m, src)?;
    let dest = c.gpr[13].wrapping_sub(0x4b28);
    m.ram(dest.wrapping_add(8), 4)?;
    store(m, dest, h.address)?;
    m.write_u32(dest.wrapping_add(8), h.length).unwrap();
    c.gpr[8] = src;
    c.gpr[0] = h.length;
    c.gpr[5] = h.address & !255;
    c.gpr[3] = h.length & !255;
    c.gpr[4] = h.address;
    c.gpr[6] = h.address >> 8;
    c.gpr[7] = (h.address >> 8) & !255;
    branch(c, mode.cmp(&0), mode == 0, 0x801f_430c, 104)
}
pub(super) fn prepare(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0xfc4f;
    c.gpr[6] = 0x801f_4030;
    c.gpr[0] = 0xfc4f;
    c.gpr[4] = 1;
    c.gpr[5] = c.gpr[13].wrapping_sub(0x4b44);
    call(c, 0x8020_37cc, c.pc + 32)
}
pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let src = c.gpr[2].wrapping_sub(0x4cc8);
    m.ram(sp, 40)?;
    m.ram(src, 7)?;
    // The three fields are sampled between successive frame saves.
    m.write_u32(sp, top).unwrap();
    let first = word(m, src).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    let second = half(m, src + 4).unwrap();
    m.write_u32(top - 4, c.gpr[31]).unwrap();
    let last = byte(m, src + 6).unwrap();
    for r in (28..31).rev() {
        m.write_u32(top - (32 - r as u32) * 4, c.gpr[r]).unwrap();
    }
    m.write_u32(sp + 12, first).unwrap();
    m.write_u16(sp + 8, second).unwrap();
    m.write_u8(sp + 10, last as u8).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = last;
    c.gpr[5] = first;
    c.gpr[4] = second.into();
    c.gpr[28] = STATE;
    trace(c, 0x8034_691c, 72)
}
pub(super) fn argument<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(OFFSET);
    call(c, TARGET, c.pc + 8)
}
pub(super) fn callback<const FN: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = FN;
    call(c, TARGET, c.pc + 12)
}
pub(super) fn power(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = 0x801f_6030;
    c.gpr[4] = c.gpr[28].wrapping_add(0x70a);
    c.gpr[3] = 3;
    call(c, 0x8020_5c30, c.pc + 20)
}
pub(super) fn mask(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8000;
    c.gpr[0] = 0x8000;
    call(c, 0x8020_3a04, c.pc + 16)
}
pub(super) fn constant<const VALUE: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = VALUE;
    call(c, TARGET, c.pc + 8)
}
pub(super) fn first<const OTHER: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[28];
    let offset = if OTHER { EXTRA } else { MAIN };
    let enabled = byte(m, base.wrapping_add(offset + 89))?;
    c.gpr[if OTHER { 31 } else { 30 }] = base;
    c.gpr[if OTHER { 30 } else { 31 }] = base.wrapping_add(offset + 64);
    c.gpr[29] = 0;
    c.gpr[0] = enabled;
    branch(
        c,
        enabled.cmp(&1),
        enabled != 1,
        if OTHER { 0x801f_444c } else { 0x801f_4418 },
        24,
    )
}
pub(super) fn probe<const OTHER: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (reg, offset, target) = if OTHER {
        (31, EXTRA, 0x801f_444c)
    } else {
        (30, MAIN, 0x801f_4418)
    };
    let enabled = byte(m, c.gpr[reg].wrapping_add(offset + 89))?;
    c.gpr[0] = enabled;
    branch(c, enabled.cmp(&1), enabled != 1, target, 12)
}
pub(super) fn advance<const OTHER: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (limit, target) = if OTHER {
        (6, 0x801f_4438)
    } else {
        (10, 0x801f_4404)
    };
    c.gpr[29] = c.gpr[29].wrapping_add(1);
    c.gpr[30] = c.gpr[30].wrapping_add(STRIDE);
    c.gpr[31] = c.gpr[31].wrapping_add(STRIDE);
    let n = c.gpr[29] as i32;
    branch(c, n.cmp(&limit), n < limit, target, 20)
}
pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x4b4c);
    m.ram(addr, 4)?;
    put(m, c.gpr[28].wrapping_add(0x708), 3)?;
    m.write_u32(addr, 1).unwrap();
    c.gpr[0] = 3;
    c.gpr[31] = 1;
    call(c, RESTORE, c.pc + 20)
}
pub(super) fn flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(STATE + 0x6ea, 2)?;
    m.write_u8(STATE + 0x6eb, 0).unwrap();
    m.write_u8(STATE + 0x6ea, c.gpr[31] as u8).unwrap();
    c.gpr[4] = STATE;
    c.gpr[0] = 0;
    call(c, RESTORE, c.pc + 24)
}
pub(super) fn enable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 1;
    call(c, 0x801f_cfcc, c.pc + 12)
}
