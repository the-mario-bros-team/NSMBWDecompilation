//! Texture descriptor construction and field access.
use super::*;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let [object, image, width, height, format, s, t, mip] = std::array::from_fn(|i| c.gpr[i + 3]);
    c.gpr[24..32].copy_from_slice(&[s, t, mip, image, width, height, format, object]);
    c.gpr[4] = 0;
    c.gpr[5] = 32;
    call(c, 0x8000_46b4, c.pc + 44)
}

pub(super) fn wrap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[31];
    let mode = (word(m, dst)? & !15) | (c.gpr[24] & 3) | ((c.gpr[25] & 3) << 2);
    m.write_u32(dst, mode | 16).unwrap();
    c.gpr[0] = mode;
    c.gpr[4] = mode | 16;
    let mip = c.gpr[26] as i32;
    branch(c, mip.cmp(&0), mip == 0, 0x801c_6e78, 28)
}

struct Image {
    width: u32,
    height: u32,
    format: u32,
    address: u32,
}

impl Image {
    fn dimensions(&self, old: u32) -> u32 {
        (old & 0xff00_0000)
            | (self.width.wrapping_sub(1) & 1023)
            | ((self.height.wrapping_sub(1) & 1023) << 10)
            | ((self.format & 15) << 20)
    }
}

pub(super) fn image(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[31];
    m.ram(obj, 24)?;
    let image = Image {
        width: c.gpr[28],
        height: c.gpr[29],
        format: c.gpr[30],
        address: c.gpr[27],
    };
    let size = image.dimensions(word(m, obj + 8)?);
    let addr = (word(m, obj + 12)? & 0xff00_0000) | ((image.address >> 5) & 0xff_ffff);
    m.write_u32(obj, (c.gpr[4] & !0xe0) | 0x80).unwrap();
    m.write_u32(obj + 20, image.format).unwrap();
    m.write_u32(obj + 8, size).unwrap();
    m.write_u32(obj + 12, addr).unwrap();
    let fmt = image.format & 15;
    c.gpr[0] = addr;
    c.gpr[4] = size;
    c.gpr[5] = fmt;
    c.gpr[3] = image.height.wrapping_sub(1);
    branch(c, fmt.cmp(&14), fmt > 14, 0x801c_6f38, 68)
}

pub(super) fn lookup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[5] << 2;
    let dest = word(m, 0x8034_13c0u32.wrapping_add(offset))?;
    c.gpr[3] = dest;
    c.gpr[0] = offset;
    c.ctr = dest;
    Some(dest & !3)
}

pub(super) fn tile<const KIND: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(30), KIND)?;
    c.gpr[0] = KIND;
    c.gpr[6] = 2;
    c.gpr[7] = 2;
    Some(0x801c_6f48)
}

pub(super) fn finish_image(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[31].wrapping_add(28);
    m.ram(addr, 4)?;
    let flags = byte(m, addr + 3)?;
    let width = c.gpr[28].wrapping_add(shift(1, c.gpr[6])).wrapping_sub(1);
    let height = c.gpr[29].wrapping_add(shift(1, c.gpr[7]));
    let last = height.wrapping_sub(1);
    let columns = ((width as i32) >> (c.gpr[6] & 63).min(31)) as u32;
    let rows = ((last as i32) >> (c.gpr[7] & 63).min(31)) as u32;
    let carry = (last as i32) < 0 && last & shift(1, c.gpr[7]).wrapping_sub(1) != 0;
    let tiles = columns.wrapping_mul(rows) & 0x7fff;
    m.write_u8(addr + 3, (flags | 2) as u8).unwrap();
    m.write_u16(addr, tiles as u16).unwrap();
    c.xer = (c.xer & !guest_cpu::XER_CA) | if carry { guest_cpu::XER_CA } else { 0 };
    c.gpr[5] = 1;
    c.gpr[0] = tiles;
    c.gpr[3] = height;
    c.gpr[11] = c.gpr[1].wrapping_add(64);
    c.gpr[4] = columns;
    call(c, 0x802d_cdb4, c.pc + 68)
}

pub(super) fn format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3].wrapping_add(20))?;
    Some(c.lr & !3)
}

pub(super) fn mipmap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = byte(m, c.gpr[3].wrapping_add(31))?;
    c.gpr[3] = c.gpr[0] & 1;
    Some(c.lr & !3)
}
