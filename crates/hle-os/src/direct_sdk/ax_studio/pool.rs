//! E1 voice pool initialization. Each pass samples the live base and
//! count. Separate halfword stores preserve guest ordering and watches.
use super::{call, compare, save, sda, word, Cpu, Mem};

const COUNT: u32 = 0x506c;
const PARAMS: u32 = 0x5078;
const PAIRS: u32 = 0x5074;
const VOICES: u32 = 0x5070;
const DEFAULTS: u32 = 0x18a8_0024;

struct Record {
    voice: u32,
    params: u32,
    pairs: u32,
}

impl Record {
    fn read(c: &Cpu, m: &Mem) -> Option<Self> {
        Some(Self {
            voice: word(m, sda(c, VOICES))?.wrapping_add(c.gpr[25]),
            params: word(m, sda(c, PARAMS))?.wrapping_add(c.gpr[27]),
            pairs: word(m, sda(c, PAIRS))?.wrapping_add(c.gpr[26]),
        })
    }
}

fn initialize(m: &mut Mem, voice: u32, clear: u32, flags: u32) {
    m.write_u16(voice + 0x38, clear as u16).unwrap();
    m.write_u16(voice + 0x6c, clear as u16).unwrap();
    m.write_u32(voice + 0x1c, flags).unwrap();
    for off in [0xe2, 0xea, 0xfe, 0x13c, 0x132, 0x134, 0x136, 0x138, 0x13a] {
        m.write_u16(voice + off, clear as u16).unwrap();
    }
}

pub(super) fn default_record(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let voice = c.gpr[3];
    m.ram(voice, 0x13e)?;
    initialize(m, voice, 0, DEFAULTS);
    c.gpr[0] = DEFAULTS;
    c.gpr[4] = DEFAULTS & 0xffff_0000;
    c.gpr[5] = 0;
    Some(c.lr & !3)
}

pub(super) fn pool_addresses(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = sda(c, PARAMS);
    m.ram(base, 16)?;
    let addresses = [0x8037_ce20, 0x8038_4620, 0x8038_5e20];
    m.write_u32(base + 12, 96).unwrap();
    for (i, addr) in addresses.into_iter().enumerate() {
        m.write_u32(base + 4 * i as u32, addr).unwrap();
    }
    c.gpr[0] = 96;
    c.gpr[3] = addresses[2];
    c.gpr[4] = addresses[1];
    c.gpr[5] = addresses[0];
    Some(0x801a_2ea0)
}

pub(super) fn enter_pool(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    save::<0>(c, m, 48)?;
    c.gpr[0] = c.lr;
    c.gpr[11] = top;
    call(c, 0x802d_cd6c, 20)
}

pub(super) fn seed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let clock = word(m, 0x8000_00f8)?;
    let words = word(m, sda(c, COUNT))?.wrapping_mul(80);
    let base = word(m, sda(c, PARAMS))?;
    let slot = sda(c, 0x5064);
    m.ram(slot, 8)?;
    let high = ((0x8904_fd51u64 * u64::from(clock)) >> 32) as u32;
    let ticks = (((clock - high) >> 1) + high) >> 9;
    m.write_u32(slot, 0).unwrap();
    m.write_u32(slot + 4, ticks).unwrap();
    c.gpr[0] = ticks;
    c.gpr[3..8].copy_from_slice(&[0, clock, high, words, base]);
    compare(c, (words as i32).cmp(&0));
    Some(if words == 0 { 0x801a_2f44 } else { 0x801a_2ef8 })
}

pub(super) fn groups<const R: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[R] >> 3;
    c.ctr = n;
    c.gpr[0] = n;
    compare(c, n.cmp(&0));
    Some(c.pc + if n == 0 { 60 } else { 12 })
}

pub(super) fn zero_group<const R: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[R];
    m.ram(dst, 32)?;
    for i in 0..8 {
        m.write_u32(dst + 4 * i, c.gpr[3]).unwrap();
    }
    c.gpr[R] = dst.wrapping_add(32);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr == 0 { c.pc + 40 } else { c.pc })
}

pub(super) fn remainder<const R: usize, const NEXT: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let left = c.gpr[R] & 7;
    c.gpr[R] = left;
    compare(c, left.cmp(&0));
    Some(if left == 0 { NEXT } else { c.pc + 8 })
}

pub(super) fn pair_count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = word(m, sda(c, COUNT))?;
    let base = word(m, sda(c, PAIRS))?;
    let words = n << 4;
    c.gpr[0] = n;
    c.gpr[3..6].copy_from_slice(&[0, base, words]);
    compare(c, (words as i32).cmp(&0));
    Some(if words == 0 { 0x801a_2fa4 } else { 0x801a_2f58 })
}

pub(super) fn record_count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = word(m, sda(c, COUNT))?;
    let base = word(m, sda(c, VOICES))?;
    let words = n.wrapping_mul(90);
    c.gpr[0] = n;
    c.gpr[3..6].copy_from_slice(&[0, base, words]);
    compare(c, (words as i32).cmp(&0));
    Some(if words == 0 { 0x801a_300c } else { 0x801a_2fbc })
}

pub(super) fn first(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = DEFAULTS & 0xffff_0000;
    c.gpr[25..].copy_from_slice(&[0, 0, 0, 0, DEFAULTS, 1, 0]);
    Some(0x801a_30fc)
}

pub(super) fn record(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let row = Record::read(c, m)?;
    let field = sda(c, COUNT);
    m.ram(field, 4)?;
    m.ram(row.voice, 0x13e)?;
    m.write_u32(row.voice + 0x18, c.gpr[31]).unwrap();
    m.write_u32(row.voice + 0x24, row.pairs).unwrap();
    initialize(m, row.voice, c.gpr[28], c.gpr[29]);
    // A mirrored record may have overwritten the count.
    let count = word(m, field).unwrap();
    let last = count.wrapping_sub(1);
    c.gpr[0] = last;
    c.gpr[3..7].copy_from_slice(&[row.voice, count, row.params, row.pairs]);
    let order = c.gpr[31].cmp(&last);
    compare(c, order);
    Some(if order.is_eq() {
        0x801a_3090
    } else {
        0x801a_30a4
    })
}

pub(super) fn last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let params = c.gpr[5];
    let link = c.gpr[3].wrapping_add(0x28);
    m.ram(params, 4)?;
    m.ram(link, 4)?;
    for dst in [params + 2, params, link + 2, link] {
        m.write_u16(dst, c.gpr[28] as u16).unwrap();
    }
    Some(0x801a_30bc)
}

fn split(m: &mut Mem, dest: u32, value: u32) {
    m.write_u16(dest, (value >> 16) as u16).unwrap();
    m.write_u16(dest + 2, value as u16).unwrap();
}

pub(super) fn link<const NEXT: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let voice = c.gpr[3];
    let params = c.gpr[5];
    let pairs = c.gpr[6];
    m.ram(voice, 0x72)?;
    m.ram(params, 0x4a)?;
    if NEXT {
        let next = params.wrapping_add(0x140);
        split(m, voice + 0x28, next);
        split(m, params, next);
    }
    split(m, voice + 0x2c, params);
    split(m, params + 4, params);
    split(m, voice + 0x6e, pairs);
    split(m, params + 0x46, pairs);
    m.write_u32(voice + 12, c.gpr[30]).unwrap();
    c.gpr[0] = params >> 16;
    c.gpr[4] = pairs >> 16;
    call(c, 0x801a_0240, if NEXT { 72 } else { 48 })
}

pub(super) fn next<const ADVANCE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = word(m, sda(c, COUNT))?;
    if ADVANCE {
        c.gpr[25] = c.gpr[25].wrapping_add(0x168);
        c.gpr[26] = c.gpr[26].wrapping_add(0x40);
        c.gpr[27] = c.gpr[27].wrapping_add(0x140);
        c.gpr[31] = c.gpr[31].wrapping_add(1);
    }
    c.gpr[0] = count;
    let order = c.gpr[31].cmp(&count);
    compare(c, order);
    Some(if order.is_lt() {
        0x801a_3030
    } else {
        0x801a_3108
    })
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, sda(c, PARAMS))?;
    c.gpr[4] = c.gpr[0].wrapping_mul(320);
    call(c, 0x801a_c470, 12)
}

pub(super) fn leave_pool(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb8, 8)
}

#[test]
fn record_owns_the_three_adjusted_addresses_after_ram_is_dropped() {
    let row = {
        let mut c = Cpu::new();
        c.gpr[13] = 0x8002_0000;
        c.gpr[25..28].copy_from_slice(&[0x168, 0x40, 0x140]);
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        m.write_u32(sda(&c, VOICES), 0x9000_0000).unwrap();
        m.write_u32(sda(&c, PARAMS), 0x8000_1000).unwrap();
        m.write_u32(sda(&c, PAIRS), 0xffff_fff0).unwrap();
        Record::read(&c, &m).unwrap()
    };
    assert_eq!(
        (row.voice, row.params, row.pairs),
        (0x9000_0168, 0x8000_1140, 0x30)
    );
}
