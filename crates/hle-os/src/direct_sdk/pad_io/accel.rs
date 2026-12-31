//! Accelerometer reports use low bits from the button field.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let keys = buttons(m, c.gpr[4])?;
    let off = (c.gpr[3] & 255) << 2;
    let ctrl = word(m, TABLE + off)?;
    let out = c.gpr[5];
    let kind = ctrl.wrapping_add(DEVICE);
    let format = ctrl.wrapping_add(FORMAT);
    m.ram(out, 41)?;
    m.ram(kind, 1)?;
    m.ram(format, 4)?;
    m.write_u16(out, keys).unwrap();
    let device = byte(m, kind).unwrap();
    m.write_u8(out + 40, device as u8).unwrap();
    let mode = word(m, format).unwrap();
    c.gpr[6] = ctrl;
    c.gpr[7] = TABLE;
    c.gpr[0] = mode;
    c.gpr[8] = off;
    branch(c, mode.cmp(&1), mode > 1, 0x801e_8314, 56)
}
pub(super) fn success(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[5].wrapping_add(41), 0)?;
    c.gpr[0] = 0;
    Some(0x801e_831c)
}
struct Axis {
    high: u32,
    low: u32,
    center: i32,
}
impl Axis {
    fn delta(&self) -> u32 {
        (((self.high << 2) | self.low) as i32 - self.center) as u32
    }
}
pub(super) fn axes(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[4];
    let dst = c.gpr[5].wrapping_add(2);
    let flag = c.gpr[6].wrapping_add(0x848);
    let off = (c.gpr[3] & 255) << 2;
    m.ram(src.wrapping_add(1), 4)?;
    m.ram(dst, 4)?;
    let bit = byte(m, src.wrapping_add(1))? >> 7;
    // Predict any redirection of the calibration table before writing.
    let ctrl = after_store(m, TABLE + off, flag, bit)?;
    let trim = ctrl.wrapping_add(0x874);
    m.ram(trim, 4)?;
    m.write_u32(flag, bit).unwrap();
    let x = Axis {
        high: byte(m, src.wrapping_add(3)).unwrap(),
        low: (byte(m, src.wrapping_add(1)).unwrap() >> 5) & 3,
        center: half(m, trim).unwrap() as i16 as i32,
    };
    m.write_u16(dst, x.delta() as u16).unwrap();
    let y = Axis {
        high: byte(m, src.wrapping_add(4)).unwrap(),
        low: (byte(m, src.wrapping_add(2)).unwrap() >> 4) & 2,
        center: half(m, trim + 2).unwrap() as i16 as i32,
    };
    m.write_u16(dst + 2, y.delta() as u16).unwrap();
    c.gpr[0] = y.delta();
    c.gpr[7] = y.center as u32;
    c.gpr[8] = off;
    c.gpr[3] = ctrl;
    c.gpr[6] = y.high << 2;
    Some(c.pc + 128)
}
pub(super) fn z(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[4];
    let z = Axis {
        high: byte(m, src.wrapping_add(5))?,
        low: (byte(m, src.wrapping_add(2))? >> 5) & 2,
        center: half(m, c.gpr[3].wrapping_add(0x878))? as i16 as i32,
    };
    m.ram(c.gpr[5].wrapping_add(6), 2)?;
    m.write_u16(c.gpr[5].wrapping_add(6), z.delta() as u16)
        .unwrap();
    c.gpr[6] = z.center as u32;
    c.gpr[0] = z.delta();
    c.gpr[4] = z.high << 2;
    c.gpr[3] = z.high << 2;
    Some(c.lr & !3)
}
