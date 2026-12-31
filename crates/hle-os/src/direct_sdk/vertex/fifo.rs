//! Vertex command emission. Check all RAM operands before the first
//! device write. Only the fixed GX FIFO may receive device accesses.
use super::*;

const DEVICE: u32 = FIFO + 0x8000;

fn command(m: &mut Mem, register: u8, value: u32) {
    m.write_u8(FIFO, 8).unwrap();
    m.write_u8(FIFO, register).unwrap();
    m.write_u32(FIFO, value).unwrap();
}

struct DescriptorWords {
    low: u32,
    high: u32,
}

impl DescriptorWords {
    fn load(m: &Mem, base: u32) -> Option<Self> {
        Some(Self {
            low: field(m, base, LOW)?,
            high: field(m, base, HIGH)?,
        })
    }
}

pub(super) fn descriptor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let desc = DescriptorWords::load(m, base)?;
    let nbt = byte(m, base.wrapping_add(NBT))?;
    command(m, 0x50, desc.low);
    command(m, 0x60, desc.high);
    c.gpr[5] = DEVICE;
    c.gpr[6] = 8;
    c.gpr[4] = desc.low;
    c.gpr[3] = base;
    c.gpr[0] = nbt;
    branch(c, nbt.cmp(&0), nbt == 0, 0x801c_3c88, 64)
}

pub(super) fn spec(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let normal = u32::from(byte(m, base.wrapping_add(NORMAL))? != 0);
    let desc = DescriptorWords::load(m, base)?;
    let dirty = base.wrapping_add(2);
    m.ram(dirty, 2)?;
    // Each color or texture coordinate consumes two descriptor bits.
    let colors = (33 - ((desc.low >> 13) & 15).leading_zeros()) >> 1;
    let textures = (33 - (desc.high & 0xffff).leading_zeros()) >> 1;
    let counts = (textures << 4) | colors;
    let spec = counts | (normal << 2);
    m.write_u8(FIFO, 0x10).unwrap();
    m.write_u32(FIFO, 0x1008).unwrap();
    m.write_u32(FIFO, spec).unwrap();
    m.write_u16(dirty, 1).unwrap();
    c.gpr[4] = spec;
    c.gpr[0] = 1;
    c.gpr[8] = normal;
    c.gpr[6] = DEVICE;
    c.gpr[5] = counts;
    c.gpr[7] = colors;
    // The final subtraction uses 33 minus a leading-zero count of at most 32.
    c.xer |= 1 << 29;
    Some(c.lr & !3)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = state(c, m)?;
    let formats = byte(m, base.wrapping_add(FORMATS))?;
    c.gpr[8] = base;
    c.gpr[9] = 0;
    c.gpr[6] = 8;
    c.gpr[5] = DEVICE;
    c.gpr[10] = formats;
    c.gpr[7] = base;
    test(c, m)
}

pub(super) fn test(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[10] & 1;
    c.gpr[0] = bit;
    compare(c, bit.cmp(&0));
    Some(if bit == 0 { 0x801c_447c } else { 0x801c_4440 })
}

pub(super) fn write(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let port = c.gpr[5].wrapping_sub(0x8000);
    if port != FIFO {
        m.ram(port, 4)?;
    }
    let base = c.gpr[7];
    let words = [VAT_A, VAT_B, VAT_C].map(|offset| base.wrapping_add(offset));
    for addr in words {
        m.ram(addr, 4)?;
    }
    // A resumed block can have a RAM destination that aliases a later word.
    for ((addr, register), out) in words.into_iter().zip([0x70, 0x80, 0x90]).zip([4, 3, 0]) {
        m.write_u8(port, c.gpr[6] as u8).unwrap();
        m.write_u8(port, (c.gpr[9] | register) as u8).unwrap();
        let v = word(m, addr).unwrap();
        m.write_u32(port, v).unwrap();
        c.gpr[out] = v;
    }
    advance(c, m)
}

pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[10] >>= 1;
    c.gpr[9] = c.gpr[9].wrapping_add(1);
    c.gpr[7] = c.gpr[7].wrapping_add(4);
    let remaining = c.gpr[10];
    compare(c, remaining.cmp(&0));
    Some(if remaining != 0 {
        0x801c_4438
    } else {
        0x801c_448c
    })
}

pub(super) fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mask = c.gpr[8].wrapping_add(FORMATS);
    m.ram(mask, 1)?;
    m.write_u8(FIFO, 0).unwrap();
    m.write_u8(mask, 0).unwrap();
    c.gpr[3] = DEVICE;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn array(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = c.gpr[3].wrapping_sub(9);
    let address = c.gpr[4] & 0x3fff_ffff;
    command(m, (index | 0xa0) as u8, address);
    command(m, (index | 0xb0) as u8, c.gpr[5]);
    c.gpr[6] = DEVICE;
    c.gpr[8] = index;
    c.gpr[7] = 8;
    c.gpr[0] = index | 0xb0;
    c.gpr[3] = address;
    Some(c.lr & !3)
}

pub(super) fn invalidate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u8(FIFO, 0x48).unwrap();
    c.gpr[3] = DEVICE;
    c.gpr[0] = 0x48;
    Some(c.lr & !3)
}
