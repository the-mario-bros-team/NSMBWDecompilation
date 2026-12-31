//! Burst timing pairs and scan-out stride.
use super::upload::Pending;
use super::*;

struct Burst {
    delay: u32,
    width: u32,
}
impl Burst {
    fn read(m: &Mem, src: u32, index: u32) -> Self {
        Self {
            delay: u32::from(half(m, src + 16 + 2 * index).unwrap()) << 5,
            width: byte(m, src + 12 + index).unwrap(),
        }
    }
    fn value(&self) -> u32 {
        self.delay | self.width
    }
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[30];
    let record = c.gpr[31];
    m.ram(src, 22)?;
    m.ram(record, 36)?;
    let mut mask = Pending::read(c, m)?;
    let a = Burst::read(m, src, 0);
    write(c, m, 0x4e84, mask.low);
    let mode = word(m, record + 32).unwrap();
    let width = u32::from(half(m, record + 18).unwrap());
    mask.high |= 0x10_0000;
    write(c, m, 0x4e88, mask.high);
    let pan = half(m, record + 22).unwrap();
    m.write_u16(VALUES + 22, a.value() as u16).unwrap();
    // Reload the mask and remaining fields after each potentially aliased store.
    mask = Pending::read(c, m).unwrap();
    let b = Burst::read(m, src, 2);
    write(c, m, 0x4e84, mask.low);
    let visible = half(m, record + 26).unwrap();
    mask.high |= 0x20_0000;
    write(c, m, 0x4e88, mask.high);
    m.write_u16(VALUES + 20, b.value() as u16).unwrap();
    c.gpr[5] = get(c, m, 0x4e88).unwrap();
    c.gpr[6] = half(m, src + 18).unwrap().into();
    c.gpr[4] = (width + 15) >> 4;
    c.gpr[3] = VALUES;
    c.gpr[0] = visible.into();
    c.gpr[9] = pan.into();
    c.gpr[7] = b.width;
    carry(c, false);
    compare(c, (mode as i32).cmp(&0));
    Some(c.pc + 128)
}
pub(super) fn second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[30];
    let dst = c.gpr[3];
    let stride = c.gpr[31].wrapping_add(44);
    m.ram(src, 24)?;
    m.ram(dst, 28)?;
    m.ram(stride, 1)?;
    let mut mask = Pending::read(c, m)?;
    let a = Burst {
        width: byte(m, src + 13).unwrap(),
        delay: c.gpr[6] << 5,
    };
    mask.high = c.gpr[5] | 0x4_0000;
    mask.publish(c, m);
    m.write_u16(dst + 26, a.value() as u16).unwrap();
    mask = Pending::read(c, m).unwrap();
    let b = Burst::read(m, src, 3);
    write(c, m, 0x4e84, mask.low);
    m.write_u16(dst + 24, b.value() as u16).unwrap();
    mask.high |= 0x8_0000;
    write(c, m, 0x4e88, mask.high);
    m.write_u8(stride, c.gpr[4] as u8).unwrap();
    c.gpr[8] = b.width;
    c.gpr[5] = mask.high;
    c.gpr[7] = b.delay;
    c.gpr[6] = b.value();
    Some(if c.cr & 0x2000_0000 == 0 {
        0x801b_d870
    } else {
        c.pc + 80
    })
}
pub(super) fn stride(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = get(c, m, 0x4e70)?;
    let mut mask = Pending::read(c, m)?;
    let stride = (c.gpr[4] << 1) & 255;
    let pan = ((c.gpr[9] as i32) % 16) as u32;
    let total = c.gpr[0].wrapping_add(pan & 255).wrapping_add(15) as i32;
    let shifted = (total >> 4) as u32;
    let rounded = (total / 16) as u32;
    let packed = stride | ((rounded & 255) << 8);
    m.write_u8(DISPLAY + 45, stride as u8).unwrap();
    mask.low |= 0x0800_0000;
    write(c, m, 0x4e84, mask.low);
    m.write_u8(DISPLAY + 60, pan as u8).unwrap();
    m.write_u8(DISPLAY + 46, rounded as u8).unwrap();
    m.write_u16(VALUES + 72, packed as u16).unwrap();
    write(c, m, 0x4e88, mask.high);
    c.gpr[10] = stride;
    c.gpr[3] = DISPLAY;
    c.gpr[6] = rounded;
    c.gpr[4] = active;
    c.gpr[5] = mask.high;
    c.gpr[9] = pan;
    c.gpr[7] = VALUES;
    c.gpr[8] = shifted;
    c.gpr[0] = packed;
    carry(c, (-15..0).contains(&total));
    branch(c, (active as i32).cmp(&0), active == 0, 0x801b_d8f8, 116)
}
