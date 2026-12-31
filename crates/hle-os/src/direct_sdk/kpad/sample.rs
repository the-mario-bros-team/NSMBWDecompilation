//! Sampling callback. Never carry a ring snapshot across controller calls.
use super::{byte, call, compare, half, save, word, Cpu, Mem, CHANNELS, INLINE, SLOT, STRIDE};

struct Ring {
    cursor: u32,
    extra: u32,
}
impl Ring {
    fn read(m: &Mem, channel: u32, offset: u32) -> Option<Self> {
        let extra = word(m, channel.wrapping_add(0x4c0))?;
        let cursor = byte(m, channel.wrapping_add(offset))?;
        Some(Self { cursor, extra })
    }
    fn capacity(&self) -> u32 {
        self.extra.wrapping_add(INLINE)
    }
    fn compare(&self, c: &mut Cpu, reg: usize) -> bool {
        let total = self.capacity();
        c.gpr[0] = total;
        c.gpr[3] = self.extra;
        c.gpr[reg] = self.cursor;
        compare(c, self.cursor.cmp(&total));
        self.cursor < total
    }
}

pub(super) fn frame(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save(c, m, c.gpr[1].wrapping_add(64), 2)?;
    call(c, 0x802d_cd74, c.pc + 20)
}

pub(super) fn probe(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[2].wrapping_sub(0x4ce0);
    let axes = word(m, src)?;
    let z = half(m, src.wrapping_add(4))?;
    let sp = c.gpr[1];
    m.ram(sp, 36)?;
    m.write_u32(sp + 24, 0x4330_0000).unwrap();
    m.write_u32(sp + 32, 0x4330_0000).unwrap();
    m.write_u32(sp + 12, axes).unwrap();
    m.write_u16(sp + 16, z).unwrap();
    let offset = c.gpr[3].wrapping_mul(STRIDE);
    c.gpr[0] = z.into();
    c.gpr[4..8].copy_from_slice(&[sp + 8, axes, offset, 0x4330_0000]);
    c.gpr[28] = c.gpr[3];
    c.gpr[30] = CHANNELS.wrapping_add(offset);
    c.gpr[31] = CHANNELS;
    call(c, 0x801e_0f40, c.pc + 60)
}

pub(super) fn link(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&-1));
    Some(if c.gpr[3] == u32::MAX {
        0x801e_e958
    } else {
        c.pc + 8
    })
}

pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ring = Ring::read(m, c.gpr[30], 0x13a)?;
    Some(if ring.compare(c, 27) {
        0x801e_e2b0
    } else {
        c.pc + 20
    })
}

pub(super) fn index<const RESET: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if RESET {
        c.gpr[27] = 0;
    }
    compare(c, c.gpr[27].cmp(&INLINE));
    Some(if c.gpr[27] < INLINE {
        0x801e_e2cc
    } else {
        0x801e_e2b8
    })
}

pub(super) fn external(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slots = word(m, c.gpr[30].wrapping_add(0x4bc))?;
    let offset = c.gpr[27].wrapping_sub(INLINE).wrapping_mul(SLOT);
    c.gpr[0] = offset;
    c.gpr[3] = slots;
    c.gpr[29] = slots.wrapping_add(offset);
    Some(0x801e_e2d8)
}

pub(super) fn receive<const LOCAL: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if LOCAL {
        let offset = c.gpr[27].wrapping_mul(SLOT);
        c.gpr[0] = offset;
        c.gpr[29] = c.gpr[30].wrapping_add(offset).wrapping_add(0x13c);
    }
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = c.gpr[29];
    call(c, 0x801e_18d0, 0x801e_e2e4)
}

pub(super) fn format(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    call(c, 0x801e_1150, c.pc + 8)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let channel = c.gpr[30];
    let id = c.gpr[29].wrapping_add(54);
    m.ram(id, 1)?;
    m.ram(channel, 0x4c4)?;
    m.write_u8(id, c.gpr[3] as u8).unwrap();
    m.write_u8(channel + 0x13a, c.gpr[27].wrapping_add(1) as u8)
        .unwrap();
    // The report itself can overlap the count or the capacity word.
    let ring = Ring::read(m, channel, 0x13b).unwrap();
    Some(if ring.compare(c, 4) {
        c.pc + 32
    } else {
        0x801e_e314
    })
}

pub(super) fn increment(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let channel = c.gpr[30];
    let probe = c.gpr[1].wrapping_add(8);
    m.ram(channel, 0x574)?;
    m.ram(probe, 4)?;
    m.write_u8(channel + 0x13b, c.gpr[4].wrapping_add(1) as u8)
        .unwrap();
    let device = word(m, probe).unwrap();
    let last = word(m, channel + 0x570).unwrap();
    c.gpr[0] = last;
    c.gpr[3] = device;
    compare(c, device.cmp(&last));
    Some(if device == last {
        0x801e_e334
    } else {
        c.pc + 24
    })
}

pub(super) fn flag<const FIELD: u32, const ZERO: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = byte(m, c.gpr[30].wrapping_add(FIELD))?;
    c.gpr[0] = value;
    compare(c, value.cmp(&0));
    Some(if value == 0 { ZERO } else { c.pc + 12 })
}

pub(super) fn kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[0] = kind;
    compare(c, (kind as i32).cmp(&16));
    Some(if kind == 16 { 0x801e_e5a8 } else { c.pc + 12 })
}

pub(super) fn test<const REG: usize, const VALUE: i32, const EQUAL: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG] as i32;
    compare(c, value.cmp(&VALUE));
    Some(if value == VALUE { EQUAL } else { c.pc + 8 })
}

pub(super) fn standard(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = 0;
    Some(0x801e_e5ac)
}

pub(super) fn query(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    call(c, 0x801e_38d0, c.pc + 8)
}

pub(super) fn selector(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = 0x8034_5770u32;
    let entry = table.wrapping_add(c.gpr[27] << 1);
    let tag = byte(m, entry)?;
    c.gpr[4] = 0;
    c.gpr[3] = table;
    c.gpr[27] = entry;
    c.gpr[0] = tag;
    compare(c, 0u32.cmp(&tag));
    Some(if tag == 0 { 0x801e_e66c } else { c.pc + 32 })
}

pub(super) fn matches(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let expected = byte(m, c.gpr[27].wrapping_add(1))?;
    let id = byte(m, c.gpr[29].wrapping_add(54))?;
    c.gpr[4] = expected;
    c.gpr[0] = id;
    compare(c, id.cmp(&expected));
    Some(if id == expected {
        0x801e_e684
    } else {
        c.pc + 16
    })
}

pub(super) fn device(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[0] = kind;
    compare(c, kind.cmp(&3));
    Some(if kind != 3 { 0x801e_e958 } else { c.pc + 12 })
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[30].wrapping_add(0x54c))?;
    c.gpr[12] = target;
    compare(c, (target as i32).cmp(&0));
    Some(if target == 0 { 0x801e_e970 } else { c.pc + 12 })
}
