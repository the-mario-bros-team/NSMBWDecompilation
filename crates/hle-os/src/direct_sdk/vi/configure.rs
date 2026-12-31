//! TV mode selection, the video configuration record and signed scan window.
use super::window::{quotient, shift_carry, sign, Trim};
use super::*;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0x8034_0068;
    c.gpr[30] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 16)
}
pub(super) fn field(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[30])?;
    let old = word(m, DISPLAY + 36)?;
    c.gpr[4] = DISPLAY;
    c.gpr[5] = mode;
    c.gpr[29] = c.gpr[3];
    c.gpr[0] = old;
    c.gpr[3] = mode & 3;
    branch(c, old.cmp(&(mode & 3)), old == mode & 3, 0x801b_d2d0, 32)
}
pub(super) fn format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[30])?;
    let boot = word(m, BOOT)?;
    let format = mode >> 2;
    c.gpr[0] = mode;
    c.gpr[3] = 0x8000_0000;
    c.gpr[27] = boot;
    c.gpr[28] = format;
    branch(c, format.cmp(&4), format != 4, 0x801b_d350, 24)
}
pub(super) fn equal<const R: usize, const VALUE: u32, const DEST: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R];
    branch(c, v.cmp(&VALUE), v == VALUE, DEST, 8)
}
pub(super) fn boot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, DISPLAY + 40, c.gpr[27])?;
    c.gpr[3] = DISPLAY;
    Some(0x801b_d3d8)
}
pub(super) fn left(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let x = half(m, c.gpr[30].wrapping_add(10))?;
    m.write_u16(DISPLAY, x).unwrap();
    let mode = word(m, DISPLAY + 36).unwrap();
    c.gpr[4] = 0x8039_0000;
    c.gpr[0] = mode;
    c.gpr[3] = DISPLAY;
    branch(c, mode.cmp(&1), mode != 1, 0x801b_d400, 28)
}

struct DisplayMode {
    origin: u16,
    visible: u16,
    width: u16,
    height: u16,
    layout: u32,
}
impl DisplayMode {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        m.ram(addr, 24)?;
        Some(Self {
            origin: half(m, addr + 12)?,
            visible: half(m, addr + 14)?,
            width: half(m, addr + 4)?,
            height: half(m, addr + 8)?,
            layout: word(m, addr + 20)?,
        })
    }
    fn commit(&self, m: &mut Mem) {
        for (offset, value) in [
            (2, self.origin),
            (4, self.visible),
            (18, self.width),
            (20, self.height),
        ] {
            m.write_u16(DISPLAY + offset, value).unwrap();
        }
        m.write_u32(DISPLAY + 32, self.layout).unwrap();
        for (offset, value) in [(26, self.width), (28, self.height), (22, 0), (24, 0)] {
            m.write_u16(DISPLAY + offset, value).unwrap();
        }
    }
}
pub(super) fn record(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = DisplayMode::read(m, c.gpr[30])?;
    let field = word(m, DISPLAY + 36)?;
    mode.commit(m);
    c.gpr[8] = mode.origin.into();
    c.gpr[7] = DISPLAY;
    c.gpr[6] = mode.visible.into();
    c.gpr[4] = mode.width.into();
    c.gpr[9] = field;
    c.gpr[0] = 0;
    c.gpr[5] = mode.height.into();
    c.gpr[3] = mode.layout;
    branch(c, field.cmp(&2), field != 2, 0x801b_d454, 80)
}
pub(super) fn timing(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, DISPLAY + 36)?;
    let format = word(m, DISPLAY + 40)?;
    m.write_u16(DISPLAY + 6, c.gpr[5] as u16).unwrap();
    m.write_u32(DISPLAY + 68, (field == 3) as u32).unwrap();
    c.gpr[30] = 0x8039_0000;
    c.gpr[31] = DISPLAY;
    c.gpr[4] = field;
    c.gpr[0] = format << 2;
    c.gpr[3] = (format << 2).wrapping_add(field);
    call(c, 0x801b_c480, c.pc + 48)
}
pub(super) fn offset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let left = half(m, c.gpr[30].wrapping_sub(0x520))? as i16 as i32;
    let visible = u32::from(half(m, c.gpr[31].wrapping_add(4))?);
    let panel = half(m, sda(c, 0x4e94))? as i16 as i32;
    let timing = c.gpr[3].wrapping_add(2);
    m.ram(timing, 2)?;
    store(m, c.gpr[31].wrapping_add(84), c.gpr[3])?;
    let x = left + panel;
    let max = 720u32.wrapping_sub(visible) as i32;
    c.gpr[4] = x as u32;
    c.gpr[30] = c.gpr[3];
    c.gpr[5] = visible;
    c.gpr[0] = panel as u32;
    c.gpr[8] = max as u32;
    c.gpr[6] = half(m, timing).unwrap().into();
    carry(c, visible <= 720);
    branch(c, x.cmp(&max), x <= max, 0x801b_d4cc, 44)
}
pub(super) fn origin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let extra = half(m, sda(c, 0x4e92))? as i16 as i32;
    let lines = half(m, DISPLAY + 2)?;
    let zeros = word(m, DISPLAY + 32)?.leading_zeros();
    let x = c.gpr[4];
    let clipped = x & !sign(x);
    let y = lines as i16 as i32 + extra;
    let parity = u32::from(lines & 1);
    m.write_u16(DISPLAY + 8, clipped as u16).unwrap();
    c.gpr[0] = zeros;
    c.gpr[8] = clipped;
    c.gpr[5] = DISPLAY;
    c.gpr[10] = extra as u32;
    c.gpr[7] = y as u32;
    c.gpr[4] = zeros >> 5;
    c.gpr[12] = parity;
    c.gpr[9] = parity;
    c.gpr[11] = (zeros >> 5) + 1;
    carry(c, shift_carry(x));
    branch(
        c,
        y.cmp(&(parity as i32)),
        y <= parity as i32,
        0x801b_d514,
        68,
    )
}
pub(super) fn trim(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let origin = half(m, DISPLAY + 2)? as i16 as i32 as u32;
    let height = u32::from(half(m, DISPLAY + 6)?);
    let trim = Trim::calculate(
        origin,
        c.gpr[10],
        c.gpr[6] as i16 as i32 as u32,
        height as i16 as i32 as u32,
        c.gpr[12],
    );
    m.write_u16(DISPLAY + 10, c.gpr[7] as u16).unwrap();
    let top = trim.top & sign(trim.top);
    let bottom = trim.bottom & trim.mask;
    c.gpr[9] = top;
    c.gpr[4] = DISPLAY;
    c.gpr[5] = quotient(top, c.gpr[11]);
    c.gpr[7] = trim.mask;
    c.gpr[0] = height.wrapping_add(top);
    c.gpr[28] = trim.bottom;
    c.gpr[6] = half(m, DISPLAY + 28).unwrap().into();
    c.gpr[8] = half(m, DISPLAY + 24).unwrap().into();
    c.gpr[31] = bottom;
    c.gpr[10] = top;
    c.gpr[12] = bottom;
    carry(c, shift_carry(trim.top));
    Some(c.pc + 128)
}
pub(super) fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[4];
    let src = c.gpr[3].wrapping_add(24);
    m.ram(addr, 18)?;
    m.ram(src, 2)?;
    let top = c.gpr[8].wrapping_sub(quotient(c.gpr[9], c.gpr[11]));
    let bottom = c.gpr[6]
        .wrapping_add(c.gpr[5])
        .wrapping_sub(quotient(c.gpr[31], c.gpr[11]));
    m.write_u16(addr + 12, c.gpr[0].wrapping_sub(c.gpr[12]) as u16)
        .unwrap();
    m.write_u16(addr + 14, top as u16).unwrap();
    m.write_u16(addr + 16, bottom as u16).unwrap();
    let lines = u32::from(half(m, src).unwrap());
    let parity = lines & 1;
    c.gpr[0] = parity;
    c.gpr[7] = lines >> 1;
    c.gpr[5] = lines;
    c.gpr[6] = top;
    c.gpr[4] = 0;
    branch(c, parity.cmp(&0), parity == 0, 0x801b_d5dc, 68)
}
pub(super) fn width(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[6] = half(m, c.gpr[3].wrapping_add(26))?.into();
    Some(0x801b_d5e0)
}
