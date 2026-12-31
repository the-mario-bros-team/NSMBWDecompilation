//! Copy rectangles, sample filters and display transfers.
use super::*;

struct Rectangle {
    origin: u32,
    extent: u32,
}

impl Rectangle {
    fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        let packed = |a: u32, b: u32| (a & 1023) | ((b & 1023) << 10);
        Self {
            origin: 0x4900_0000 | packed(x, y),
            extent: 0x4a00_0000 | packed(width.wrapping_sub(1), height.wrapping_sub(1)),
        }
    }
}

pub(super) fn source(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let dest = gx.wrapping_add(0x230);
    m.ram(dest, 8)?;
    let area = Rectangle::new(c.gpr[3], c.gpr[4], c.gpr[5], c.gpr[6]);
    m.write_u32(dest, area.origin).unwrap();
    m.write_u32(dest + 4, area.extent).unwrap();
    c.gpr[8] = gx;
    c.gpr[7] = area.origin;
    c.gpr[0] = 74;
    c.gpr[4] = 73;
    c.gpr[3] = area.extent;
    Some(c.lr & !3)
}

pub(super) fn stride(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let stride = 0x4d00_0000 | ((c.gpr[3] >> 4) & 1023);
    store(m, gx.wrapping_add(0x238), stride)?;
    c.gpr[0] = 77;
    c.gpr[4] = gx;
    c.gpr[3] = stride;
    carry(c, false);
    Some(c.lr & !3)
}

pub(super) fn field<const CLAMP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let display = gx.wrapping_add(CONTROL);
    let texture = gx.wrapping_add(0x24c);
    let (mask, a, b) = if CLAMP {
        let v = c.gpr[3] & 3;
        (3, v, v)
    } else {
        (0x3000, (c.gpr[3] & 3) << 12, 0)
    };
    let first = (word(m, display)? & !mask) | a;
    let second = (word(m, texture)? & !mask) | b;
    m.write_u32(display, first).unwrap();
    m.write_u32(texture, second).unwrap();
    c.gpr[4] = gx;
    c.gpr[0] = second;
    Some(c.lr & !3)
}

pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let flag = gx.wrapping_add(2);
    m.ram(flag, 2)?;
    let [r, g, b, a] = word(m, c.gpr[3])?.to_be_bytes().map(u32::from);
    let gb = 0x5000_0000 | b | (g << 8);
    let depth = 0x5100_0000 | (c.gpr[4] & 0xff_ffff);
    bp(m, 0x4f00_0000 | r | (a << 8));
    bp(m, gb);
    bp(m, depth);
    m.write_u16(flag, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3..11].copy_from_slice(&[gx, 80, depth, g, gb, b, DEVICE, 97]);
    Some(c.lr & !3)
}

pub(super) fn default_samples(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    for id in 1..=4 {
        bp(m, (id << 24) | 0x66_6666);
    }
    c.gpr[3] = 0x0266_6666;
    c.gpr[4] = 83;
    c.gpr[0] = 84;
    c.gpr[7..13].copy_from_slice(&[
        0x0366_6666,
        0x0466_6666,
        DEVICE,
        97,
        0x5300_0000,
        0x5400_0000,
    ]);
    let enabled = c.gpr[5] as i32;
    branch(c, enabled.cmp(&0), enabled == 0, 0x801c_60e0, 104)
}

struct VerticalFilter([u8; 7]);

impl VerticalFilter {
    fn pack(&self) -> (u32, u32) {
        let taps = self.0.map(|v| u32::from(v & 63));
        (
            taps[0] | (taps[1] << 6) | (taps[2] << 12) | (taps[3] << 18),
            taps[4] | (taps[5] << 6) | (taps[6] << 12),
        )
    }
}

pub(super) fn filter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let filter = VerticalFilter(m.ram(c.gpr[6], 7)?.try_into().ok()?);
    let (low, high) = filter.pack();
    c.gpr[11] = (c.gpr[11] & 0xff00_0000) | low;
    c.gpr[12] = (c.gpr[12] & !0x3ffff) | high;
    c.gpr[4] = filter.0[3].into();
    c.gpr[0] = filter.0[6].into();
    c.gpr[3] = filter.0[5].into();
    c.gpr[5] = filter.0[2].into();
    Some(0x801c_60fc)
}

pub(super) fn send_filter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let flag = gx.wrapping_add(2);
    m.ram(flag, 2)?;
    bp(m, c.gpr[11]);
    bp(m, c.gpr[12]);
    m.write_u16(flag, 0).unwrap();
    c.gpr[4] = DEVICE;
    c.gpr[5] = 97;
    c.gpr[0] = 0;
    c.gpr[3] = gx;
    Some(c.lr & !3)
}

pub(super) fn gamma(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let slot = gx.wrapping_add(CONTROL);
    let value = (word(m, slot)? & !0x180) | ((c.gpr[3] & 3) << 7);
    m.write_u32(slot, value).unwrap();
    c.gpr[4] = gx;
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn prepare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let depth = word(m, gx.wrapping_add(0x228))?;
    let blend = word(m, gx.wrapping_add(0x220))?;
    bp(m, depth | 15);
    bp(m, blend & !3);
    c.gpr[7] = gx;
    c.gpr[5] = DEVICE;
    c.gpr[0] = blend & !3;
    c.gpr[6] = blend;
    c.gpr[12] = 0;
    let enabled = c.gpr[4] as i32;
    branch(c, enabled.cmp(&0), enabled != 0, 0x801c_61a8, 56)
}

pub(super) fn compare_mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(0x22c);
    let mode = word(m, addr)?;
    let flag = (mode >> 6) & 1;
    c.gpr[5] = gx;
    c.gpr[7] = mode;
    c.gpr[10] = addr;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&1), flag != 1, 0x801c_61d8, 24)
}

struct DisplayCopy {
    origin: u32,
    extent: u32,
    stride: u32,
    address: u32,
    control: u32,
}

impl DisplayCopy {
    fn read(c: &Cpu, m: &Mem, gx: u32) -> Option<Self> {
        Some(Self {
            origin: word(m, gx.wrapping_add(0x230))?,
            extent: word(m, gx.wrapping_add(0x234))?,
            stride: word(m, gx.wrapping_add(0x238))?,
            address: 0x4b00_0000 | ((c.gpr[3] >> 5) & 0xff_ffff),
            control: 0x5200_4000
                | ((c.gpr[4] & 1) << 11)
                | (word(m, gx.wrapping_add(CONTROL))? & 0x00ff_f7ff),
        })
    }
}

pub(super) fn submit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let copy = DisplayCopy::read(c, m, gx)?;
    bp(m, c.gpr[7] & !64);
    for value in [copy.origin, copy.extent, copy.stride, copy.address] {
        bp(m, value);
    }
    m.write_u32(gx.wrapping_add(CONTROL), copy.control).unwrap();
    // This 32-instruction block ends between the command byte and payload.
    m.write_u8(FIFO, 97).unwrap();
    c.gpr[6] = copy.address;
    c.gpr[0] = 82;
    c.gpr[12] = 1;
    c.gpr[8] = DEVICE;
    c.gpr[9] = 97;
    c.gpr[11] = gx;
    c.gpr[3] = copy.control;
    c.gpr[7] = copy.origin;
    compare(c, (c.gpr[4] as i32).cmp(&0));
    Some(c.pc + 128)
}

fn port(c: &Cpu, m: &Mem) -> Option<u32> {
    let addr = c.gpr[8].wrapping_sub(0x8000);
    if addr != FIFO {
        m.ram(addr, 4)?;
    }
    Some(addr)
}

pub(super) fn control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = port(c, m)?;
    let value = word(m, c.gpr[11].wrapping_add(CONTROL))?;
    m.write_u32(dst, value).unwrap();
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x801c_6264 } else { c.pc + 12 })
}

pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = port(c, m)?;
    let depth = c.gpr[11].wrapping_add(0x228);
    let blend = c.gpr[11].wrapping_add(0x220);
    m.ram(depth, 4)?;
    m.ram(blend, 4)?;
    // A RAM port can overlap the state. Reload after each header.
    for addr in [depth, blend] {
        m.write_u8(dst, c.gpr[9] as u8).unwrap();
        c.gpr[0] = word(m, addr).unwrap();
        m.write_u32(dst, c.gpr[0]).unwrap();
    }
    let flush = c.gpr[12] as i32;
    branch(c, flush.cmp(&0), flush == 0, 0x801c_6280, 32)
}

pub(super) fn end(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[5].wrapping_add(2);
    m.ram(flag, 2)?;
    let mode = word(m, c.gpr[10])?;
    bp(m, mode);
    m.write_u16(flag, 0).unwrap();
    c.gpr[3] = DEVICE;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn bounds(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let flag = gx.wrapping_add(2);
    m.ram(flag, 2)?;
    bp(m, 0x5500_03ff);
    bp(m, 0x5600_03ff);
    m.write_u16(flag, 0).unwrap();
    c.gpr[5] = DEVICE;
    c.gpr[6] = 97;
    c.gpr[3] = gx;
    c.gpr[0] = 0;
    c.gpr[4] = 0x5600_03ff;
    Some(c.lr & !3)
}
