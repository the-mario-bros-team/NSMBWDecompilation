//! Vertical timing and black-field updates.
use super::upload::Pending;
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    m.ram(sp, 28)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp + 12, c.gpr[31]).unwrap();
    let blank = word(m, sp + 24).unwrap();
    m.write_u32(sp + 8, c.gpr[30]).unwrap();
    let field = word(m, DISPLAY + 36).unwrap();
    let idx = field.wrapping_sub(2);
    c.gpr[1] = sp;
    c.gpr[11] = field;
    c.gpr[12] = blank;
    c.gpr[0] = idx;
    branch(c, idx.cmp(&1), idx > 1, 0x801b_d114, 40)
}
pub(super) fn parity(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let odd = (c.gpr[3] as i32) % 2;
    c.gpr[11] = 2;
    c.gpr[30] = 1;
    c.gpr[31] = c.gpr[3] >> 31;
    c.gpr[0] = odd as u32;
    branch(c, odd.cmp(&0), odd != 0, 0x801b_d168, 28)
}
pub(super) fn lines(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let height = c.gpr[11].wrapping_mul(c.gpr[6]);
    let after = height
        .wrapping_sub(c.gpr[4])
        .wrapping_sub(c.gpr[3])
        .wrapping_mul(c.gpr[30]);
    let before = c.gpr[30].wrapping_mul(c.gpr[3]);
    c.gpr[0] = c.gpr[7].wrapping_add(before) & 65535;
    c.gpr[31] = after;
    c.gpr[3] = c.gpr[8].wrapping_add(before) & 65535;
    c.gpr[6] = c.gpr[9].wrapping_add(after) & 65535;
    c.gpr[7] = c.gpr[10].wrapping_add(after) & 65535;
    Some(0x801b_d19c)
}
pub(super) fn height(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rows = window::quotient(c.gpr[4], c.gpr[11]);
    c.gpr[4] = rows;
    c.gpr[11] = rows & 65535;
    let blank = c.gpr[12] as i32;
    branch(c, blank.cmp(&0), blank == 0, 0x801b_d1d8, 16)
}
fn publish(c: &mut Cpu, m: &mut Mem) -> Option<Pending> {
    let mut mask = Pending::read(c, m)?;
    for bit in [0x8000_0000, 0x100_0000, 0x200_0000] {
        mask.high |= bit;
        mask.publish(c, m);
    }
    c.gpr[8] = VALUES;
    c.gpr[10] = 0x8039_0000;
    c.gpr[5] = mask.low;
    c.gpr[4] = mask.high;
    Some(mask)
}
pub(super) fn black(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[5];
    publish(c, m)?;
    let offset = ((c.gpr[11] & 65535) << 1).wrapping_sub(2);
    c.gpr[6] = c.gpr[6].wrapping_add(2) & 65535;
    c.gpr[7] = c.gpr[7].wrapping_add(2) & 65535;
    c.gpr[0] = c.gpr[0].wrapping_add(offset) & 65535;
    c.gpr[3] = c.gpr[3].wrapping_add(offset) & 65535;
    c.gpr[11] = 0;
    c.gpr[9] = base;
    Some(c.pc + 128)
}
pub(super) fn visible(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sync = c.gpr[5] | ((c.gpr[11] & 65535) << 4);
    let mut mask = publish(c, m)?;
    mask.high |= 0x40_0000;
    mask.publish(c, m);
    m.write_u16(VALUES, sync as u16).unwrap();
    write(c, m, 0x4e84, mask.low);
    m.write_u16(VALUES + 14, c.gpr[0] as u16).unwrap();
    m.write_u16(VALUES + 12, c.gpr[6] as u16).unwrap();
    c.gpr[4] = mask.high | 0x80_0000;
    c.gpr[9] = sync;
    Some(c.pc + 128)
}
pub(super) fn end<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let values = c.gpr[8];
    let sync = c.gpr[10].wrapping_sub(0x598);
    m.ram(sp, 16)?;
    m.ram(values, 20)?;
    m.ram(sda(c, 0x4e88), 4)?;
    if FIRST {
        m.ram(sync, 2)?;
        let mut mask = Pending::read(c, m)?;
        mask.high = c.gpr[4] | 0x40_0000;
        mask.publish(c, m);
        m.write_u16(sync, c.gpr[9] as u16).unwrap();
        write(c, m, 0x4e84, mask.low);
        m.write_u16(values + 14, c.gpr[0] as u16).unwrap();
        m.write_u16(values + 12, c.gpr[6] as u16).unwrap();
        c.gpr[5] = mask.low;
        c.gpr[4] = mask.high | 0x80_0000;
    }
    m.write_u16(values + 18, c.gpr[3] as u16).unwrap();
    m.write_u16(values + 16, c.gpr[7] as u16).unwrap();
    write(c, m, 0x4e88, c.gpr[4]);
    c.gpr[31] = word(m, sp + 12).unwrap();
    c.gpr[30] = word(m, sp + 8).unwrap();
    c.gpr[1] = sp + 16;
    Some(c.lr & !3)
}

struct Timing {
    sync: u32,
    lines: [u32; 5],
}
impl Timing {
    fn read(m: &Mem, src: u32) -> Self {
        Self {
            sync: byte(m, src).unwrap(),
            lines: std::array::from_fn(|i| half(m, src + 2 + i as u32 * 2).unwrap().into()),
        }
    }
}
fn prepare(c: &mut Cpu, m: &mut Mem, black: bool) -> Option<u32> {
    let src = if black {
        word(m, DISPLAY + 84)?
    } else {
        c.gpr[30]
    };
    let arg = c.gpr[1].wrapping_add(8);
    m.ram(arg, 4)?;
    m.ram(src, 12)?;
    let value = if black {
        m.write_u32(DISPLAY + 64, c.gpr[30]).unwrap();
        c.gpr[31] = c.gpr[3];
        c.gpr[30]
    } else {
        word(m, DISPLAY + 64).unwrap()
    };
    m.write_u32(arg, value).unwrap();
    // The outgoing argument may overlap the timing table.
    let timing = Timing::read(m, src);
    c.gpr[3] = half(m, DISPLAY + 10).unwrap().into();
    c.gpr[4] = half(m, DISPLAY + if black { 6 } else { 12 })
        .unwrap()
        .into();
    c.gpr[5] = timing.sync;
    c.gpr[6..11].copy_from_slice(&timing.lines);
    if !black {
        c.gpr[0] = value;
    }
    call(c, 0x801b_d0e0, c.pc + if black { 60 } else { 52 })
}
pub(super) fn configure(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    prepare(c, m, false)
}
pub(super) fn set_black(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    prepare(c, m, true)
}
