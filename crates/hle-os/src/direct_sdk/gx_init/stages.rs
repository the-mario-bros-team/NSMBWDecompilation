//! Initial GX stage registers. Slots share packed words, so read their
//! low bits at the point of use, including after earlier stores.
use super::*;

fn tagged(value: u32, id: u32) -> u32 {
    (value & 0xff_ffff) | (id << 24)
}

fn update(m: &mut Mem, addr: u32, id: u32) -> u32 {
    let value = tagged(word(m, addr).unwrap(), id);
    m.write_u32(addr, value).unwrap();
    value
}

struct Stage {
    channel: u32,
    pair: u32,
}

impl Stage {
    fn checked(m: &Mem, channel: u32, pair: u32) -> Option<Self> {
        m.ram(channel, 0x5a8)?;
        m.ram(pair, 0x204)?;
        Some(Self { channel, pair })
    }
    fn reset(&self, m: &mut Mem, zero: u32, mask: u32) {
        m.write_u32(self.channel + 0x180, zero).unwrap();
        self.tail(m, zero, mask);
    }
    fn tail(&self, m: &mut Mem, zero: u32, mask: u32) {
        m.write_u32(self.channel + 0x1c0, zero).unwrap();
        m.write_u32(self.pair + 0x150, zero).unwrap();
        m.write_u32(self.channel + 0x5a4, mask).unwrap();
    }
    fn tag(&self, m: &mut Mem, alpha: u32, constant: u32, order: u32) -> u32 {
        update(m, self.channel + 0x1c0, alpha);
        update(m, self.pair + 0x200, constant);
        update(m, self.pair + 0x150, order)
    }
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = word(m, c.gpr[2].wrapping_sub(0x4ef8))?;
    let stage = Stage::checked(m, gx, gx)?;
    m.write_u32(gx + 0x254, 0).unwrap();
    m.write_u32(gx + 0x174, 0x0f00_00ff).unwrap();
    m.write_u32(gx + 0x7c, 0x2200_0000).unwrap();
    stage.reset(m, 0, 255);
    c.gpr[3..13].copy_from_slice(&[gx, 0, 0xf6, 255, 0, 0, gx, 0xc0, 0xc1, 0]);
    c.gpr[0] = 40;
    c.gpr[26] = 2;
    c.gpr[27] = gx;
    c.ctr = 8;
    Some(c.pc + 128)
}

pub(super) fn even(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = c.gpr[26];
    let pair = c.gpr[3].wrapping_add((n << 1) & !3);
    let stage = Stage::checked(m, c.gpr[9], pair)?;
    let id = c.gpr[10];
    stage.reset(m, c.gpr[8], c.gpr[6]);
    update(m, stage.channel + 0x180, id);
    c.gpr[4] = stage.tag(m, id.wrapping_add(1), (n >> 1) + 0xf6, (n >> 1) + 40);
    m.write_u32(stage.channel + 0x184, c.gpr[8]).unwrap();
    let next = n.wrapping_add(1);
    c.gpr[7] = (next << 1) & !3;
    c.gpr[27] = c.gpr[3].wrapping_add(c.gpr[7]);
    c.gpr[12] = next >> 1;
    c.gpr[26] = next.wrapping_add(1);
    c.gpr[11] = id.wrapping_add(3);
    c.gpr[5] = c.gpr[12] + 0xf6;
    c.gpr[0] = c.gpr[12] + 40;
    c.gpr[10] = id.wrapping_add(2);
    Some(c.pc + 128)
}

pub(super) fn pair(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = Stage::checked(m, c.gpr[9], c.gpr[27])?;
    let second = Stage::checked(m, c.gpr[9].wrapping_add(4), c.gpr[3].wrapping_add(c.gpr[7]))?;
    let id = c.gpr[10];
    m.write_u32(first.channel + 0x180, tagged(c.gpr[4], id))
        .unwrap();
    first.tag(m, c.gpr[11], c.gpr[5], c.gpr[0]);
    second.reset(m, c.gpr[8], c.gpr[6]);
    update(m, second.channel + 0x180, id.wrapping_add(2));
    c.gpr[11] = id.wrapping_add(3);
    update(m, second.channel + 0x1c0, c.gpr[11]);
    c.gpr[5] = c.gpr[12].wrapping_add(0xf6);
    update(m, second.pair + 0x200, c.gpr[5]);
    c.gpr[4] = word(m, second.pair + 0x150).unwrap();
    c.gpr[10] = id.wrapping_add(4);
    c.gpr[27] = second.pair;
    c.gpr[0] = c.gpr[12].wrapping_add(40);
    c.gpr[9] += 8;
    Some(c.pc + 128)
}

fn repeat(c: &mut Cpu, target: u32, bytes: u32) -> Option<u32> {
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { target } else { c.pc + bytes })
}

pub(super) fn odd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let stage = Stage::checked(m, c.gpr[9].wrapping_add(4), c.gpr[27])?;
    stage.tail(m, c.gpr[8], c.gpr[6]);
    update(m, stage.channel + 0x180, c.gpr[10]);
    c.gpr[4] = stage.tag(m, c.gpr[11], c.gpr[5], c.gpr[0]);
    c.gpr[10] = c.gpr[10].wrapping_add(2);
    c.gpr[9] = c.gpr[9].wrapping_add(8);
    repeat(c, 0x801c_1ec8, 72)
}

pub(super) fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = tagged(c.gpr[4], c.gpr[0]);
    store(m, c.gpr[27].wrapping_add(0x150), value)?;
    c.gpr[4] = value;
    repeat(c, 0x801c_1ec8, 12)
}

pub(super) fn texture<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = c.gpr[3].wrapping_add(0x108);
    m.ram(table, if FIRST { 44 } else { 48 })?;
    if FIRST {
        store(m, c.gpr[31].wrapping_add(0x170), 0x2700_0000)?;
        c.gpr[5] = 48;
        c.ctr = 2;
    }
    for i in 0..if FIRST { 3 } else { 4 } {
        let id = c.gpr[5];
        c.gpr[4] = id << 24;
        c.gpr[0] = id.wrapping_add(1) << 24;
        m.write_u32(table + 4 * i, c.gpr[4]).unwrap();
        m.write_u32(table + 32 + 4 * i, c.gpr[0]).unwrap();
        c.gpr[5] = id.wrapping_add(2);
    }
    c.gpr[6] = if FIRST { 55 } else { c.gpr[5].wrapping_sub(1) };
    Some(c.pc + 128)
}

pub(super) fn advance<const LAST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if LAST {
        let table = c.gpr[3].wrapping_add(0x114);
        m.ram(table, 36)?;
        c.gpr[4] = c.gpr[5] << 24;
        c.gpr[0] = c.gpr[6] << 24;
        c.gpr[5] = c.gpr[5].wrapping_add(2);
        m.write_u32(table, c.gpr[4]).unwrap();
        m.write_u32(table + 32, c.gpr[0]).unwrap();
    }
    c.gpr[3] = c.gpr[3].wrapping_add(16);
    repeat(c, 0x801c_1fac, if LAST { 36 } else { 8 })
}

fn high(a: u32, b: u32) -> u32 {
    ((u64::from(a) * u64::from(b)) >> 32) as u32
}

pub(super) fn clock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let constants = c.gpr[2].wrapping_sub(0x4ef4);
    let gx = c.gpr[30];
    m.ram(constants, 8)?;
    m.ram(gx, 0x600)?;
    m.ram(0x8000_00f8, 4)?;
    let a = word(m, constants).unwrap();
    update(m, gx + 0x220, c.gpr[4]);
    let b = word(m, constants + 4).unwrap();
    c.gpr[8] = update(m, gx + 0x224, c.gpr[7]);
    c.gpr[7] = update(m, gx + 0x228, c.gpr[6]);
    c.gpr[6] = update(m, gx + 0x22c, c.gpr[5]);
    let flags = word(m, gx + 0x24c).unwrap() & !0x180;
    m.write_u32(gx + 0x24c, flags).unwrap();
    m.write_u32(gx + 0x560, a).unwrap();
    m.write_u32(gx + 0x55c, b).unwrap();
    m.write_u32(gx + 0x5fc, 0).unwrap();
    m.write_u8(gx + 0x5fb, 0).unwrap();
    c.fpr[1] = single(a);
    c.fpr[0] = single(b);
    c.gpr[5] = flags;
    c.gpr[3] = c.gpr[3].wrapping_add(0x4dd3);
    c.gpr[4] = 0x8000_0000;
    c.gpr[0] = high(c.gpr[3], word(m, 0x8000_00f8).unwrap());
    c.gpr[26] = c.gpr[0] >> 5;
    call(c, 0x801c_8220, c.pc + 112)
}

pub(super) fn refresh(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = (c.gpr[26] >> 11) | 0x6900_0400;
    m.write_u8(FIFO, 97).unwrap();
    m.write_u32(FIFO, value).unwrap();
    c.gpr[29] = FIFO + 0x8000;
    c.gpr[0] = value;
    c.gpr[28] = 97;
    call(c, 0x801c_8220, c.pc + 32)
}

pub(super) fn interval(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[29].wrapping_sub(0x8000);
    if addr != FIFO {
        m.ram(addr, 4)?;
    }
    let value = (high(0x3e10_0000 - 0x7c1f, c.gpr[26]) >> 10) | 0x4600_0200;
    m.write_u8(addr, c.gpr[28] as u8).unwrap();
    m.write_u32(addr, value).unwrap();
    c.gpr[3] = 0x3e10_0000;
    c.gpr[0] = value;
    call(c, 0x801c_1c80, c.pc + 36)
}
