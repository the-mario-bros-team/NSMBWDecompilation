//! Pixel engine settings and field-mode texture flushes.
use super::*;

struct PixelWord {
    gx: u32,
    addr: u32,
    value: u32,
    marker: Marker,
}
impl PixelWord {
    fn read(c: &Cpu, m: &Mem, offset: u32) -> Option<Self> {
        let gx = state(c, m)?;
        let addr = gx.wrapping_add(offset);
        Some(Self {
            gx,
            addr,
            value: word(m, addr)?,
            marker: Marker::checked(m, gx)?,
        })
    }
    fn send(self, c: &mut Cpu, m: &mut Mem, first: usize, mask: u32, bits: u32) -> Option<u32> {
        let v = replace(self.value, mask, bits);
        bp(m, v);
        m.write_u32(self.addr, v).unwrap();
        self.marker.clear(m);
        c.gpr[first..first + 4].copy_from_slice(&[DEVICE, 97, v, self.gx]);
        c.gpr[0] = 0;
        Some(c.lr & !3)
    }
}
pub(super) fn blend(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pixel = PixelWord::read(c, m, 0x220)?;
    let mode = c.gpr[3];
    let logic = mode.wrapping_sub(2).leading_zeros();
    let bits = (mode & 1)
        | ((logic >> 4) & 2)
        | (((mode == 3) as u32) << 11)
        | ((c.gpr[5] & 7) << 5)
        | ((c.gpr[4] & 7) << 8)
        | (c.gpr[6] << 12);
    let next = pixel.send(c, m, 7, 0xffe3, bits)?;
    c.gpr[8] = logic;
    Some(next)
}
pub(super) fn flag<const BIT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pixel = PixelWord::read(c, m, if BIT == 6 { 0x22c } else { 0x220 })?;
    let bits = c.gpr[3] << BIT;
    if BIT == 6 {
        let value = replace(pixel.value, 64, bits);
        m.write_u32(pixel.addr, value).unwrap();
        bp(m, value);
        pixel.marker.clear(m);
        c.gpr[3..8].copy_from_slice(&[value, DEVICE, 97, value, pixel.gx]);
        c.gpr[0] = 0;
        Some(c.lr & !3)
    } else {
        pixel.send(c, m, 4, 1 << BIT, bits)
    }
}
pub(super) fn depth(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bits = (c.gpr[3] & 1) | ((c.gpr[4] & 7) << 1) | (c.gpr[5] << 4);
    PixelWord::read(c, m, 0x228)?.send(c, m, 6, 31, bits)
}
pub(super) fn format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(0x22c);
    let old = word(m, addr)?;
    let offset = c.gpr[3] << 2;
    let table = 0x8034_1478u32;
    let id = word(m, table.wrapping_add(offset))?;
    let value = replace(old, 63, (id & 7) | (c.gpr[4] << 3));
    m.write_u32(addr, value).unwrap();
    c.gpr[9] = gx;
    c.gpr[6] = table;
    c.gpr[7] = offset;
    c.gpr[8] = old;
    c.gpr[0] = id;
    c.gpr[5] = value;
    branch(c, old.cmp(&value), old == value, 0x801c_8f44, 48)
}
pub(super) fn apply<const CHANGED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let lookup = c.gpr[6].wrapping_add(c.gpr[7]);
    m.ram(lookup, 4)?;
    if CHANGED {
        let gx = c.gpr[9];
        let value = word(m, gx.wrapping_add(0x22c))?;
        let addr = gx.wrapping_add(0x254);
        let dirty = gx.wrapping_add(DIRTY);
        let mode = word(m, addr)?;
        let flags = word(m, dirty)?;
        let count = c.gpr[3].wrapping_sub(2).leading_zeros();
        bp(m, value);
        m.write_u32(addr, replace(mode, 0x200, count << 4)).unwrap();
        m.write_u32(dirty, flags | 4).unwrap();
        c.gpr[5] = DEVICE;
        c.gpr[4] = count;
    }
    let id = word(m, lookup).unwrap();
    c.gpr[0] = id;
    compare(c, id.cmp(&4));
    Some(if id != 4 { 0x801c_8f7c } else { 0x801c_8f50 })
}
pub(super) fn finish_format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Marker::checked(m, c.gpr[9])?.clear(m);
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
pub(super) fn alpha(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bits = (c.gpr[4] & 255) | (c.gpr[3] << 8);
    PixelWord::read(c, m, 0x224)?.send(c, m, 5, 511, bits)
}
pub(super) fn mask(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let marker = Marker::checked(m, gx)?;
    let value = 0x4400_0000 | (c.gpr[4] & 1) | ((c.gpr[3] & 1) << 1);
    bp(m, value);
    marker.clear(m);
    c.gpr[5] = DEVICE;
    c.gpr[0] = 0;
    c.gpr[6] = value;
    c.gpr[3] = gx;
    Some(c.lr & !3)
}
pub(super) fn field(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let gx = after_store(m, slot(c), top.wrapping_sub(32), top)?;
    let addr = gx.wrapping_add(0x7c);
    m.ram(addr, 4)?;
    push::<32, 29>(c, m)?;
    let value = replace(word(m, addr).unwrap(), 1 << 22, c.gpr[4] << 22);
    m.write_u32(addr, value).unwrap();
    bp(m, value);
    c.gpr[0] = value;
    c.gpr[5] = gx;
    c.gpr[31] = DEVICE;
    c.gpr[30] = 97;
    c.gpr[29] = c.gpr[3];
    call(c, 0x801c_8220, 0x801c_9074)
}
pub(super) fn field_mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = port(m, c.gpr[31])?;
    let value = c.gpr[29] | 0x6800_0000;
    m.write_u8(dst, c.gpr[30] as u8).unwrap();
    m.write_u32(dst, value).unwrap();
    c.gpr[0] = value;
    call(c, 0x801c_8220, 0x801c_9084)
}
