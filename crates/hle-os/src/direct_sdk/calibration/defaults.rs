//! Default corner and accelerometer fields. Maintain halfword and byte
//! writes separately so watches and overlapping reads see the same state.
use super::{byte, compare, signed, word, Cpu, Mem, TABLE};

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let constants = c.gpr[2].wrapping_sub(0x4d98);
    let index = c.gpr[3] << 2;
    let slot = TABLE.wrapping_add(index);
    let table = m.ram(slot, 4)?.as_ptr_range();
    m.ram(sp, 20)?;
    let scratch = m.ram(sp + 16, 4)?.as_ptr_range();
    // The first stack write precedes the table lookup. Leave any
    // self-redirecting slot to the compiled path, even through a mirror.
    if scratch.start < table.end && table.start < scratch.end {
        return None;
    }
    let control = word(m, slot)?;
    m.ram(control, 0x978)?;
    m.ram(constants, 12)?;
    let x = word(m, constants).unwrap();
    m.write_u32(sp + 16, x).unwrap();
    let y = word(m, constants + 8).unwrap();
    m.write_u32(sp + 8, y).unwrap();
    let data = crate::direct_sdk::wpad::output::destination(m, control).unwrap();
    let x0 = signed(m, sp + 16).unwrap();
    m.write_u16(control + 0x854, x0 as u16).unwrap();
    let y0 = signed(m, sp + 8).unwrap();
    m.write_u16(control + 0x856, y0 as u16).unwrap();
    let other_x = word(m, constants + 4).unwrap();
    let points = byte(m, control + 0x8ca).unwrap();
    m.write_u16(control + 0x858, points as u16).unwrap();
    let x1 = signed(m, sp + 18).unwrap();
    m.write_u8(control + 0x85a, 0).unwrap();
    let y1 = signed(m, sp + 10).unwrap();
    let status = c.gpr[4] as i32;
    compare(c, status.cmp(&0));
    c.gpr[26] = c.gpr[3];
    c.gpr[27..].copy_from_slice(&[data, control, index, 0x803a_1a60, 0x8034_3e90]);
    c.gpr[0] = 0x4330_0000;
    c.gpr[3..9].copy_from_slice(&[y1, x1, 0x27c, 0x212, 3, 2]);
    c.gpr[10..13].copy_from_slice(&[1, 0, other_x]);
    Some(c.pc + 128)
}

pub(super) fn rest(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let control = c.gpr[28];
    let constants = c.gpr[2].wrapping_sub(0x4d8c);
    m.ram(sp, 0x84)?;
    m.ram(control, 0x8cb)?;
    m.ram(constants, 4)?;
    m.write_u16(control + 0x85c, c.gpr[4] as u16).unwrap();
    let other_y = word(m, constants).unwrap();
    m.write_u16(control + 0x85e, c.gpr[3] as u16).unwrap();
    let points = byte(m, control + 0x8ca).unwrap();
    m.write_u16(control + 0x860, points as u16).unwrap();
    m.write_u32(sp + 20, c.gpr[12]).unwrap();
    m.write_u32(sp + 12, other_y).unwrap();
    let x2 = signed(m, sp + 20).unwrap();
    m.write_u8(control + 0x862, c.gpr[10] as u8).unwrap();
    let y2 = signed(m, sp + 12).unwrap();
    m.write_u16(control + 0x864, x2 as u16).unwrap();
    let x3 = signed(m, sp + 22).unwrap();
    m.write_u16(control + 0x866, y2 as u16).unwrap();
    let y3 = signed(m, sp + 14).unwrap();
    let count = byte(m, control + 0x8ca).unwrap();
    m.write_u16(control + 0x868, count as u16).unwrap();
    m.write_u8(control + 0x86a, c.gpr[8] as u8).unwrap();
    m.write_u16(control + 0x86c, x3 as u16).unwrap();
    m.write_u16(control + 0x86e, y3 as u16).unwrap();
    let last = byte(m, control + 0x8ca).unwrap();
    m.write_u16(control + 0x870, last as u16).unwrap();
    m.write_u8(control + 0x872, c.gpr[7] as u8).unwrap();
    for axis in 0..6 {
        let value = if axis < 3 { c.gpr[6] } else { c.gpr[5] };
        m.write_u16(control + 0x874 + axis * 2, value as u16)
            .unwrap();
    }
    m.write_u8(control + 0x881, c.gpr[11] as u8).unwrap();
    m.write_u32(sp + 0x78, c.gpr[0]).unwrap();
    m.write_u32(sp + 0x80, c.gpr[0]).unwrap();
    m.write_u8(control + 0x880, c.gpr[11] as u8).unwrap();
    c.gpr[3] = last;
    c.gpr[4] = x3;
    c.gpr[9] = count;
    Some(c.pc + 128)
}

pub(super) fn firmware(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[28].wrapping_add(0x8e0))?;
    c.gpr[0] = flag;
    compare(c, (flag as i32).cmp(&0));
    Some(if flag != 0 { 0x801e_5a68 } else { c.pc + 12 })
}

pub(super) fn axes(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[17];
    let dst = c.gpr[28].wrapping_add(0x874);
    m.ram(src, 9)?;
    m.ram(dst, 12)?;
    let mut high = 0;
    for i in 0..6 {
        let axis = i % 3;
        let start = src + (i / 3) * 4;
        let low = byte(m, start + 3).unwrap() >> (4 - axis * 2);
        high = byte(m, start + axis).unwrap();
        m.write_u16(dst + i * 2, ((high << 2) | (low & 3)) as u16)
            .unwrap();
    }
    c.gpr[3] = high;
    c.gpr[0] = byte(m, src + 8).unwrap() & 127;
    Some(c.pc + 128)
}

pub(super) fn volume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[17].wrapping_add(8);
    let dst = c.gpr[28].wrapping_add(0x880);
    m.ram(src, 1)?;
    m.ram(dst, 2)?;
    m.write_u8(dst + 1, c.gpr[0] as u8).unwrap();
    c.gpr[0] = byte(m, src).unwrap() & 128;
    m.write_u8(dst, c.gpr[0] as u8).unwrap();
    Some(0x801e_602c)
}

pub(super) fn report<const FIELD: u32, const LABEL: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[28].wrapping_add(FIELD);
    let values = [
        signed(m, base)?,
        signed(m, base.wrapping_add(2))?,
        signed(m, base.wrapping_add(4))?,
    ];
    c.gpr[4..7].copy_from_slice(&values);
    c.gpr[3] = c.gpr[31].wrapping_add(LABEL);
    c.cr &= !(1 << 25);
    Some(c.pc + 20)
}

pub(super) fn volume_report(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pair = m.ram(c.gpr[28].wrapping_add(0x880), 2)?;
    c.gpr[4] = u32::from(pair[1]);
    c.gpr[5] = u32::from(pair[0]);
    c.gpr[3] = c.gpr[31].wrapping_add(0x240);
    c.cr &= !(1 << 25);
    Some(c.pc + 16)
}
