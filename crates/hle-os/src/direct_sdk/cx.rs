//! E1 streaming LZ header, cursor and return paths around the token loop in lz.
use super::{branch, byte, put, store, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_6880, 13) => (0xc177_d1c9_8352_9be7, init),
        (0x801d_6b60, 5) => (0x7ede_239b_810d_c7b7, begin),
        (0x801d_6b74, 2) => (0xf712_e9ed_2bf1_c743, full),
        (0x801d_6b7c, 4) => (0xb68a_4c44_22fa_8812, magic),
        (0x801d_6b94, 4) => (0xf8ee_ddd0_9d81_1cbd, kind),
        (0x801d_6bac, 6) => (0xdf93_6b84_6bf4_8e7d, cursor),
        (0x801d_6bc8, 6) => (0x99b7_a642_f199_d809, decrement),
        (0x801d_6c00, 2) => (0x3143_2d69_e1ef_4dd5, extended),
        (0x801d_6c08, 12) => (0x179d_f498_5eea_bf3a, accumulate),
        (0x801d_6c24, 5) => (0x7887_da4f_c02c_1a60, skip),
        (0x801d_6c38, 3) => (0x19cc_0950_3013_ef87, size),
        (0x801d_6c44, 3) => (0x3416_f9e6_70e0_485e, consume::<true>),
        (0x801d_6c48, 2) => (0x83e6_cea1_e1b4_3e2e, consume::<false>),
        (0x801d_6c60, 3) => (0xc8ce_9b4c_2d37_39e4, remaining),
        (0x801d_6c6c, 2) => (0x800f_f12b_754d_b5a7, limited),
        (0x801d_6c84, 3) => (0xb7e1_6c22_3fd0_70ca, advance),
        (0x801d_6cac, 5) => (0x3e24_85b6_45f7_4551, token),
        (0x801d_6ef4, 3) => (0x9ba7_c4d4_46e8_6182, limit),
        (0x801d_6f00, 2) => (0x0363_7968_fcf2_a2a5, trailing),
        (0x801d_6f10, 4) => (0x5e40_956e_2a1f_0c34, finish::<true>),
        (0x801d_6f14, 3) => (0x92db_4b04_fa6f_e47c, finish::<false>),
        (0x801d_8150, 8) => (0x7a8b_5acd_9294_8cca, read_size),
        (0x801d_8188, 2) => (0x8259_8c53_41aa_9915, result),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

struct Header {
    input: u32,
    output: u32,
    limit: u32,
}
impl Header {
    fn at(c: &Cpu) -> Self {
        let base = c.gpr[3];
        Self {
            input: base.wrapping_add(19),
            output: base.wrapping_add(4),
            limit: base.wrapping_add(8),
        }
    }
}
struct Cursor {
    source: u32,
    left: u32,
    consumed: u32,
}
impl Cursor {
    fn read(c: &Cpu) -> Self {
        Self {
            source: c.gpr[9],
            left: c.gpr[10],
            consumed: c.gpr[12],
        }
    }
    fn next(self, c: &mut Cpu) {
        c.gpr[9] = self.source.wrapping_add(1);
        c.gpr[12] = self.consumed.wrapping_add(1);
    }
}
fn carry(c: &mut Cpu, set: bool) {
    c.xer = (c.xer & !XER_CA) | if set { XER_CA } else { 0 };
}
fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    m.ram(base, 21)?;
    m.write_u32(base, c.gpr[4]).unwrap();
    m.write_u32(base + 4, 0).unwrap();
    m.write_u8(base + 17, 0).unwrap();
    m.write_u8(base + 18, 0).unwrap();
    m.write_u32(base + 12, 0).unwrap();
    m.write_u8(base + 16, 3).unwrap();
    m.write_u8(base + 19, 8).unwrap();
    m.write_u8(base + 20, 0).unwrap();
    m.write_u32(base + 8, 0).unwrap();
    c.gpr[6] = 0;
    c.gpr[5] = 3;
    c.gpr[0] = 8;
    Some(c.lr & !3)
}
fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(16);
    let input = Header::at(c).input;
    m.ram(sp, 16)?;
    m.ram(input, 1)?;
    m.write_u32(sp, c.gpr[1]).unwrap();
    m.write_u32(sp + 12, c.gpr[31]).unwrap();
    let n = byte(m, input).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = n;
    branch(c, n.cmp(&0), n == 0, 0x801d_6cac, 20)
}
fn full(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[0];
    branch(c, n.cmp(&8), n != 8, 0x801d_6bac, 8)
}
fn magic(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = byte(m, c.gpr[4])?;
    let tag = first & 0xf0;
    c.gpr[6] = first;
    c.gpr[0] = tag;
    branch(c, tag.cmp(&16), tag == 16, 0x801d_6b94, 16)
}
fn kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = c.gpr[6] & 15;
    put(m, c.gpr[3].wrapping_add(20), v)?;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v <= 1, 0x801d_6bac, 16)
}
fn cursor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[11] = word(m, Header::at(c).limit)?;
    c.gpr[10] = c.gpr[5];
    c.gpr[9] = c.gpr[4];
    c.gpr[12] = 0;
    c.gpr[6] = 0;
    Some(0x801d_6c60)
}
fn decrement(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = Header::at(c).input;
    let count = byte(m, addr)?;
    let n = count.wrapping_sub(1) & 255;
    put(m, addr, n)?;
    c.gpr[7] = count;
    c.gpr[0] = n;
    branch(c, n.cmp(&3), n > 3, 0x801d_6c00, 24)
}
fn extended(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[0];
    branch(c, n.cmp(&6), n > 6, 0x801d_6c24, 8)
}
fn accumulate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let header = Header::at(c);
    let pos = Cursor::read(c);
    let b = byte(m, pos.source)?;
    let prior = word(m, header.output)?;
    let n = byte(m, header.input)?;
    let shift = 6u32.wrapping_sub(c.gpr[0]).wrapping_mul(8) & 63;
    store(m, header.output, prior | b.checked_shl(shift).unwrap_or(0))?;
    carry(c, c.gpr[0] <= 6);
    c.gpr[0] = n;
    c.gpr[7] = b;
    c.gpr[8] = prior;
    pos.next(c);
    branch(c, n.cmp(&4), n != 4, 0x801d_6c48, 48)
}
fn skip(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = byte(m, Header::at(c).input)?;
    c.gpr[0] = n;
    Cursor::read(c).next(c);
    branch(c, n.cmp(&4), n != 4, 0x801d_6c48, 20)
}
fn size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = word(m, Header::at(c).output)? as i32;
    c.gpr[0] = size as u32;
    branch(c, size.cmp(&0), size <= 0, 0x801d_6c48, 12)
}
fn consume<const RESET: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if RESET {
        put(m, Header::at(c).input, c.gpr[6])?;
    }
    let count = Cursor::read(c).left;
    carry(c, count != 0);
    let left = count.wrapping_sub(1) as i32;
    c.gpr[10] = left as u32;
    branch(
        c,
        left.cmp(&0),
        left != 0,
        0x801d_6c60,
        if RESET { 12 } else { 8 },
    )
}
fn remaining(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = byte(m, Header::at(c).input)?;
    c.gpr[0] = n;
    branch(c, n.cmp(&0), n != 0, 0x801d_6bc8, 12)
}
fn limited(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[11] as i32;
    branch(c, value.cmp(&0), value <= 0, 0x801d_6c84, 8)
}
fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[12];
    let left = c.gpr[5].wrapping_sub(count) as i32;
    c.gpr[5] = left as u32;
    c.gpr[4] = c.gpr[4].wrapping_add(count);
    branch(c, left.cmp(&0), left != 0, 0x801d_6cac, 12)
}
fn token(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    c.gpr[6] = 1;
    c.gpr[11] = 3;
    c.gpr[8] = 8;
    Some(0x801d_6ee8)
}
fn limit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bound = word(m, Header::at(c).limit)? as i32;
    c.gpr[0] = bound as u32;
    branch(c, bound.cmp(&0), bound != 0, 0x801d_6f10, 12)
}
fn trailing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let left = c.gpr[5];
    branch(c, left.cmp(&32), left <= 32, 0x801d_6f10, 8)
}
fn finish<const ZERO: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[31] = word(m, c.gpr[1].wrapping_add(12))?;
    if ZERO {
        c.gpr[3] = 0;
    }
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(c.lr & !3)
}
fn read_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let raw = word(m, c.gpr[3])?;
    let size = raw.swap_bytes() >> 8;
    c.gpr[5] = raw;
    c.gpr[4] = raw.swap_bytes() & 0xffff_0000;
    c.gpr[0] = size;
    branch(c, size.cmp(&0), size != 0, 0x801d_8188, 32)
}
fn result(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[0];
    Some(c.lr & !3)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{decline, NoIo};
    use super::*;
    const BASE: u32 = 0x8001_0100;
    const END: u32 = 0x8180_0000;
    #[test]
    fn context_initializes_exactly_twenty_one_bytes() {
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        let addr = END - 21;
        m.write_u8(addr - 1, 42).unwrap();
        c.gpr[3] = addr;
        c.gpr[4] = BASE;
        assert_eq!(init(&mut c, &mut m), Some(0));
        assert_eq!(word(&m, addr), Some(BASE));
        assert_eq!(m.ram(addr + 16, 5).unwrap(), &[3, 0, 0, 8, 0]);
        assert_eq!(byte(&m, addr - 1), Some(42));
        c.gpr[3] += 1;
        m.track_writes();
        decline(init, &mut c, &mut m);
    }
    #[test]
    fn missing_header_defers_before_stack_save() {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        let mut c = Cpu::new();
        c.gpr[1] = BASE;
        c.gpr[3] = END - 19;
        decline(begin, &mut c, &mut m);
    }
    #[test]
    fn size_lives_in_three_little_endian_bytes() {
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        m.write_u32(BASE, 0x1034_5612).unwrap();
        c.gpr[3] = BASE;
        assert_eq!(read_size(&mut c, &mut m), Some(0x801d_8188));
        assert_eq!(c.gpr[0], 0x12_5634);
        assert_eq!(c.gpr[4], 0x1256_0000);
    }
    #[test]
    fn partial_length_does_not_consume_on_fault() {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        let mut c = Cpu::new();
        c.gpr[3] = END - 19;
        c.gpr[9] = BASE;
        decline(accumulate, &mut c, &mut m);
        c.gpr[3] = BASE;
        c.gpr[9] = END;
        decline(accumulate, &mut c, &mut m);
    }
}
