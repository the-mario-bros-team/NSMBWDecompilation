//! Path traversal and case-insensitive name lookup for ARC.
use super::*;

fn signed(value: u32) -> u32 {
    value as i8 as i32 as u32
}

fn entry(c: &Cpu) -> u32 {
    c.gpr[10].wrapping_add(c.gpr[9].wrapping_mul(12))
}

pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(32);
    let owner = c.gpr[3];
    let mut frame = Edits::<5>::new();
    frame.stage(m, sp, 4, c.gpr[1])?;
    for r in (28..32).rev() {
        frame.stage(m, sp.wrapping_add((r as u32 - 24) * 4), 4, c.gpr[r])?;
    }
    let dir = u32::from_be_bytes(frame.read(m, owner.wrapping_add(24))?);
    let fst = u32::from_be_bytes(frame.read(m, owner.wrapping_add(4))?);
    let ch = signed(u32::from(frame.read::<1>(m, c.gpr[4])?[0]));
    frame.commit(m);
    if let Some(handle) = Handle::read(m, owner) {
        handle.bind(m);
    }
    c.gpr[1] = sp;
    c.gpr[6] = 0x8035_0e30;
    c.gpr[9] = dir;
    c.gpr[10] = fst;
    c.gpr[0] = ch;
    branch(c, (ch as i32).cmp(&0), ch != 0, 0x8019_fa3c, 52)
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = signed(byte(m, c.gpr[4])?);
    c.gpr[0] = ch;
    branch(c, (ch as i32).cmp(&0), ch != 0, 0x8019_fa3c, 12)
}

pub(super) fn unless<const REG: usize, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let ch = c.gpr[REG] as i32;
    branch(c, ch.cmp(&VALUE), ch != VALUE, TARGET, 8)
}

pub(super) fn lookahead<const OFFSET: u32, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let ch = signed(byte(m, c.gpr[4].wrapping_add(OFFSET))?) as i32;
    c.gpr[0] = ch as u32;
    branch(c, ch.cmp(&VALUE), ch != VALUE, TARGET, 16)
}

pub(super) fn root(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[9] = 0;
    c.gpr[4] = c.gpr[4].wrapping_add(1);
    Some(0x8019_fa28)
}

pub(super) fn here(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_add(2);
    Some(0x8019_fa28)
}

pub(super) fn parent<const CONTINUE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dir = entry(c);
    let parent = field::<4>(m, dir)?;
    c.gpr[0] = c.gpr[9].wrapping_mul(12);
    if CONTINUE {
        c.gpr[4] = c.gpr[4].wrapping_add(3);
        c.gpr[5] = dir;
        c.gpr[9] = parent;
        Some(0x8019_fa28)
    } else {
        c.gpr[3] = parent;
        Some(0x8019_fc64)
    }
}

pub(super) fn span(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[8] = c.gpr[4];
    Some(0x8019_fad4)
}

pub(super) fn scan<const ADVANCE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cursor = c.gpr[8].wrapping_add(u32::from(ADVANCE));
    let ch = signed(byte(m, cursor)?);
    c.gpr[8] = cursor;
    c.gpr[0] = ch;
    branch(
        c,
        (ch as i32).cmp(&0),
        ch == 0,
        0x8019_faec,
        if ADVANCE { 16 } else { 12 },
    )
}

pub(super) fn leaf(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    Some(0x8019_faf8)
}

pub(super) fn children<const DIRECTORY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let locale = word(m, c.gpr[6].wrapping_add(56))?;
    let end = field::<8>(m, entry(c))?;
    if DIRECTORY {
        c.gpr[0] = 1;
    }
    c.gpr[5] = locale;
    c.gpr[7] = end;
    c.gpr[8] = c.gpr[8].wrapping_sub(c.gpr[4]);
    c.gpr[9] = c.gpr[9].wrapping_add(1);
    Some(0x8019_fc38)
}

pub(super) fn candidate<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let at = if FIRST { entry(c) } else { c.gpr[29] };
    let tag = field::<0>(m, at)?;
    let kind = tag & 0xff00_0000;
    c.gpr[11] = kind;
    c.gpr[29] = at;
    c.gpr[30] = tag;
    branch(
        c,
        (kind as i32).cmp(&0),
        kind != 0,
        0x8019_fb34,
        if FIRST { 20 } else { 12 },
    )
}

pub(super) fn name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let owner = c.gpr[3];
    let names = Handle::read(m, owner)
        .map(|h| h.names)
        .or_else(|| word(m, owner.wrapping_add(16)))?;
    let address = names.wrapping_add(c.gpr[30] & 0x00ff_ffff);
    let ch = byte(m, address)?;
    c.gpr[11] = ch;
    c.gpr[12] = names;
    c.gpr[28] = address;
    branch(c, ch.cmp(&46), ch != 46, 0x8019_fb64, 24)
}

pub(super) fn dot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = signed(byte(m, c.gpr[28].wrapping_add(1))?);
    c.gpr[11] = ch;
    branch(c, (ch as i32).cmp(&0), ch != 0, 0x8019_fb64, 12)
}

pub(super) fn skip_dot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = c.gpr[29].wrapping_add(12);
    c.gpr[9] = c.gpr[9].wrapping_add(1);
    Some(0x8019_fb20)
}

pub(super) fn begin_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[12] = c.gpr[4];
    Some(0x8019_fbe0)
}

pub(super) fn next_name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[28])?;
    let value = signed(ch);
    c.gpr[11] = ch;
    c.gpr[31] = 1;
    c.gpr[28] = c.gpr[28].wrapping_add(1);
    c.gpr[30] = value;
    branch(c, value.cmp(&255), value > 255, 0x8019_fb8c, 24)
}

pub(super) fn ascii<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[REG] = 0;
    crate::direct_sdk::compare(c, std::cmp::Ordering::Equal);
    Some(TARGET)
}

// E1 uses the active guest locale. Bytes with the high bit set
// are compared as signed values instead of indexing this table.
fn lowercase(m: &Mem, locale: u32, ch: u32) -> Option<u32> {
    let map = word(m, locale.wrapping_add(16))?;
    byte(m, map.wrapping_add(ch))
}

pub(super) fn next_path<const FOLD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let name = if FOLD {
        lowercase(m, c.gpr[5], c.gpr[30])?
    } else {
        c.gpr[30]
    };
    let ch = byte(m, c.gpr[12])?;
    let value = signed(ch);
    c.gpr[30] = name;
    c.gpr[11] = ch;
    c.gpr[29] = 1;
    c.gpr[12] = c.gpr[12].wrapping_add(1);
    c.gpr[31] = value;
    branch(
        c,
        value.cmp(&255),
        value > 255,
        0x8019_fbbc,
        if FOLD { 32 } else { 24 },
    )
}

pub(super) fn equal<const FOLD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if FOLD {
        let map = word(m, c.gpr[5].wrapping_add(16))?;
        let ch = byte(m, map.wrapping_add(c.gpr[31]))?;
        c.gpr[11] = map;
        c.gpr[31] = ch;
    }
    let a = c.gpr[31] as i32;
    let b = c.gpr[30] as i32;
    branch(c, a.cmp(&b), a == b, 0x8019_fbe0, if FOLD { 16 } else { 8 })
}

pub(super) fn remaining(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = signed(byte(m, c.gpr[28])?);
    c.gpr[11] = ch;
    branch(c, (ch as i32).cmp(&0), ch != 0, 0x8019_fb70, 12)
}

pub(super) fn separator(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = signed(byte(m, c.gpr[12])?);
    c.gpr[11] = ch;
    branch(c, (ch as i32).cmp(&47), ch == 47, 0x8019_fc04, 16)
}

pub(super) fn matched<const YES: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = YES;
    Some(0x8019_fc10)
}

pub(super) fn prefix(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = 0;
    crate::direct_sdk::compare(c, std::cmp::Ordering::Less);
    Some(0x8019_fc18)
}

pub(super) fn skip(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let at = entry(c);
    let kind = field::<0>(m, at)? & 0xff00_0000;
    c.gpr[12] = at;
    c.gpr[11] = kind;
    branch(c, (kind as i32).cmp(&0), kind == 0, 0x8019_fc34, 20)
}

pub(super) fn skip_directory(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[9] = field::<8>(m, c.gpr[12])?;
    Some(0x8019_fc38)
}

pub(super) fn more<const ADVANCE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[9].wrapping_add(u32::from(ADVANCE));
    c.gpr[9] = index;
    let end = c.gpr[7];
    branch(
        c,
        index.cmp(&end),
        index < end,
        0x8019_fb18,
        if ADVANCE { 12 } else { 8 },
    )
}

pub(super) fn descend(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_add(c.gpr[8]).wrapping_add(1);
    Some(0x8019_fa28)
}

pub(super) fn missing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = u32::MAX;
    Some(0x8019_fc64)
}

pub(super) fn found(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[9];
    Some(0x8019_fc64)
}

pub(super) fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp.wrapping_add(16), 16)?;
    for r in 28..32 {
        c.gpr[r] = word(m, sp.wrapping_add((r as u32 - 24) * 4))?;
    }
    c.gpr[1] = sp.wrapping_add(32);
    Some(c.lr & !3)
}
