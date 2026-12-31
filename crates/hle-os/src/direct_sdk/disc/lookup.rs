//! File system table entries have three big-endian words. Directory
//! entries use the last word as the end of their subtree.
use super::*;

const STRINGS: u32 = 0x4d7c;
const COUNT: u32 = 0x4d80;
const LOCALE: u32 = 0x8035_0e30;

pub(super) fn boot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = sda(c, TABLE);
    m.ram(table, 4)?;
    m.ram(0x8000_0038, 4)?;
    store(m, sda(c, 0x4d74), 0x8000_0000)?;
    let addr = word(m, 0x8000_0038).unwrap();
    m.write_u32(table, addr).unwrap();
    c.gpr[3] = addr;
    branch(c, (addr as i32).cmp(&0), addr == 0, c.lr & !3, 24)
}

pub(super) fn strings(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = field(m, c.gpr[3], 8)?;
    let strings = c.gpr[3].wrapping_add(count.wrapping_mul(12));
    let base = sda(c, COUNT);
    m.ram(base, 8)?;
    m.write_u32(base, count).unwrap();
    m.write_u32(base + 4, strings).unwrap();
    c.gpr[0] = strings;
    Some(c.lr & !3)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dir = word(m, sda(c, 0x4d90))?;
    let ch = byte(m, c.gpr[3])? as i8 as i32;
    c.gpr[26] = c.gpr[3];
    c.gpr[31] = LOCALE;
    c.gpr[29] = dir;
    c.gpr[28] = c.gpr[3];
    c.gpr[30] = 0x8034_0000;
    c.gpr[0] = ch as u32;
    branch(c, ch.cmp(&0), ch != 0, 0x801c_a6c0, 36)
}

pub(super) fn character(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[26])? as i8 as i32;
    c.gpr[0] = ch as u32;
    branch(c, ch.cmp(&0), ch != 0, 0x801c_a6c0, 12)
}

pub(super) fn root(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = 0;
    c.gpr[26] = c.gpr[26].wrapping_add(1);
    Some(0x801c_a6ac)
}

pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[23] = c.gpr[26];
    Some(0x801c_a814)
}

pub(super) fn scan<const NEXT: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[23].wrapping_add(u32::from(NEXT));
    let ch = byte(m, addr)? as i8 as i32;
    c.gpr[23] = addr;
    c.gpr[0] = ch as u32;
    compare(c, ch.cmp(&0));
    Some(if ch == 0 { 0x801c_a828 } else { 0x801c_a820 })
}

struct Directory {
    entries: u32,
    strings: u32,
    end: u32,
}

pub(super) fn directory(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[23])? as i8 as i32 as u32;
    let entries = word(m, sda(c, TABLE))?;
    let dir = Directory {
        entries,
        strings: word(m, sda(c, STRINGS))?,
        end: field(m, entries, c.gpr[29].wrapping_mul(12).wrapping_add(8))?,
    };
    let locale = field(m, c.gpr[31], 56)?;
    c.gpr[0] = dir.strings;
    c.gpr[3] = c.gpr[29].wrapping_add(1);
    c.gpr[7] = dir.entries;
    c.gpr[8] = c.gpr[23].wrapping_sub(c.gpr[26]);
    c.gpr[5] = ch.wrapping_neg() | ch;
    c.gpr[4] = dir.end;
    c.gpr[25] = u32::from(ch != 0);
    c.gpr[10] = locale;
    Some(0x801c_a944)
}

pub(super) fn entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[7].wrapping_add(c.gpr[3].wrapping_mul(12));
    let tag = word(m, addr)?;
    let kind = tag & 0xff00_0000;
    c.gpr[5] = addr;
    c.gpr[9] = tag;
    c.gpr[6] = kind;
    branch(c, (kind as i32).cmp(&0), kind != 0, 0x801c_a878, 16)
}

pub(super) fn name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[9] &= 0x00ff_ffff;
    c.gpr[11] = c.gpr[26];
    c.gpr[12] = c.gpr[0].wrapping_add(c.gpr[9]);
    Some(0x801c_a8f8)
}

pub(super) fn disc_byte(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[12])?;
    let code = ch as i8 as i32 as u32;
    c.gpr[9] = ch;
    c.gpr[29] = 1;
    c.gpr[12] = c.gpr[12].wrapping_add(1);
    c.gpr[24] = code;
    branch(c, code.cmp(&255), code > 255, 0x801c_a8a4, 24)
}

pub(super) fn valid<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[REG] = 0;
    compare(c, 0.cmp(&0));
    Some(c.pc + 16)
}

pub(super) fn path_byte(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = field(m, c.gpr[10], 16)?;
    let folded = byte(m, table.wrapping_add(c.gpr[24]))?;
    let ch = byte(m, c.gpr[11])?;
    let code = ch as i8 as i32 as u32;
    c.gpr[9] = ch;
    c.gpr[24] = folded;
    c.gpr[23] = 1;
    c.gpr[11] = c.gpr[11].wrapping_add(1);
    c.gpr[29] = code;
    branch(c, code.cmp(&255), code > 255, 0x801c_a8d4, 32)
}

pub(super) fn equal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = field(m, c.gpr[10], 16)?;
    let folded = byte(m, table.wrapping_add(c.gpr[29]))?;
    c.gpr[9] = table;
    c.gpr[29] = folded;
    branch(
        c,
        (folded as i32).cmp(&(c.gpr[24] as i32)),
        folded == c.gpr[24],
        0x801c_a8f8,
        16,
    )
}

pub(super) fn matched<const VALUE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[9] = VALUE;
    Some(0x801c_a928)
}

pub(super) fn end(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[12])? as i8 as i32;
    c.gpr[9] = ch as u32;
    branch(c, ch.cmp(&0), ch != 0, 0x801c_a888, 12)
}

pub(super) fn slash(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[11])? as i8 as i32;
    c.gpr[9] = ch as u32;
    branch(c, ch.cmp(&47), ch == 47, 0x801c_a91c, 16)
}

pub(super) fn skip(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = field(m, c.gpr[5], 8)?;
    Some(0x801c_a944)
}

pub(super) fn next<const INC: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(u32::from(INC));
    let order = c.gpr[3].cmp(&c.gpr[4]);
    compare(c, order);
    Some(if order.is_lt() {
        0x801c_a860
    } else {
        0x801c_a94c
    })
}

pub(super) fn missing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = u32::MAX;
    Some(0x801c_a970)
}

pub(super) fn descend(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[8].wrapping_add(c.gpr[26]);
    c.gpr[29] = c.gpr[3];
    c.gpr[26] = c.gpr[4].wrapping_add(1);
    Some(0x801c_a6ac)
}

pub(super) fn negative(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[3] as i32;
    branch(c, index.cmp(&0), index < 0, 0x801c_a9b8, 8)
}

pub(super) fn bounds(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = word(m, sda(c, COUNT))?;
    c.gpr[0] = count;
    branch(c, c.gpr[3].cmp(&count), c.gpr[3] >= count, 0x801c_a9b8, 12)
}

pub(super) fn file(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = word(m, sda(c, TABLE))?;
    let offset = c.gpr[3].wrapping_mul(12);
    let kind = field(m, table, offset)? & 0xff00_0000;
    c.gpr[7] = offset;
    c.gpr[3] = table;
    c.gpr[0] = kind;
    branch(c, (kind as i32).cmp(&0), kind == 0, 0x801c_a9c0, 20)
}

pub(super) fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let shift = word(m, sda(c, 0x4d28))? & 63;
    let entry = c.gpr[3].wrapping_add(c.gpr[7]);
    let position = field(m, entry, 4)?;
    let start = position.checked_shr(shift).unwrap_or(0);
    let dst = c.gpr[4].wrapping_add(48);
    let status = c.gpr[4].wrapping_add(12);
    m.ram(status, 4)?;
    m.ram(dst, 12)?;
    // The start write can redirect the table or change the length itself.
    let base = after_store(m, sda(c, TABLE), dst, start)?;
    let len = after_store(m, base.wrapping_add(c.gpr[7]).wrapping_add(8), dst, start)?;
    m.write_u32(dst, start).unwrap();
    m.write_u32(dst + 4, len).unwrap();
    m.write_u32(dst + 8, 0).unwrap();
    m.write_u32(status, 0).unwrap();
    c.gpr[3] = 1;
    c.gpr[5] = len;
    c.gpr[6] = position;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
