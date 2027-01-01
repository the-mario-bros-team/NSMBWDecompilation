//! The recorded WPAD connection path. Device matching, reset, payload
//! copies and queue locking can yield independently.
use super::{call, compare, half, word, Command, Cpu, Mem, COPY, DISABLE, RESET, TABLE};

pub(super) fn device(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = m.ram(c.gpr[3].wrapping_add(0x56), 1)?[0];
    let status = c.gpr[4];
    c.gpr[31] = 0x8034_3a68;
    c.gpr[30] = c.gpr[3];
    c.gpr[28] = status;
    c.gpr[27] = u32::from(id);
    c.gpr[3] = 0x8034_3c38;
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5e6c);
    compare(c, (status as i32).cmp(&0));
    Some(c.pc + if status == 0 { 40 } else { 36 })
}

pub(super) fn label(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5e74);
    c.cr &= !(1 << 25);
    Some(c.pc + 8)
}

pub(super) fn connected(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[28] as i32;
    compare(c, status.cmp(&0));
    Some(if status == 0 { 0x801e_0abc } else { c.pc + 8 })
}

pub(super) fn assign(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x801e_0700, c.pc + 8)
}

pub(super) fn assigned(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let channel = c.gpr[3] as i32;
    c.gpr[28] = c.gpr[3];
    compare(c, channel.cmp(&0));
    Some(if channel < 0 { 0x801e_0cbc } else { c.pc + 12 })
}

pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = 0x8039_f340u32;
    let slot = flags.wrapping_add(c.gpr[27]);
    m.ram(slot, 1)?;
    m.write_u8(slot, c.gpr[3] as u8).unwrap();
    c.gpr[4] = flags;
    call(c, RESET, c.pc + 16)
}

pub(super) fn name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[28] << 2;
    let control = word(m, TABLE.wrapping_add(offset))?;
    c.gpr[0] = offset;
    c.gpr[29] = control;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[31].wrapping_add(0x1e4);
    c.gpr[5] = 16;
    call(c, 0x802d_f098, c.pc + 32)
}

pub(super) fn matched(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = c.gpr[3] as i32;
    compare(c, result.cmp(&0));
    Some(c.pc + if result == 0 { 8 } else { 24 })
}

pub(super) fn format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[29].wrapping_add(0x8b8);
    m.ram(base, 10)?;
    m.write_u8(base + 9, 0).unwrap();
    m.write_u32(base, 0).unwrap();
    c.gpr[0] = 0;
    Some(0x801e_0910)
}

pub(super) fn prepare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let control = c.gpr[29];
    m.ram(sp, 64)?;
    m.ram(control, 0x991)?;
    m.write_u8(control + 0x8c3, c.gpr[27] as u8).unwrap();
    m.write_u32(control + 0x8d8, 1).unwrap();
    m.write_u32(control + 0x8bc, 0).unwrap();
    crate::direct_sdk::wpad::input::connected(m, control);
    m.write_u8(control + 0x986, 0).unwrap();
    m.write_u8(control + 0x98d, 0).unwrap();
    let kind = m.ram(control + 0x8c1, 1).unwrap()[0];
    m.write_u8(control + 0x990, kind).unwrap();
    m.write_u32(sp + 12, 6000).unwrap();
    m.write_u16(sp + 8, 1).unwrap();
    m.write_u32(sp + 16, 0x17).unwrap();
    m.write_u16(sp + 0x2a, 6).unwrap();
    m.write_u32(sp + 0x3c, 0x801d_fe00).unwrap();
    c.gpr[0] = 6;
    c.gpr[3..11].copy_from_slice(&[
        sp + 20,
        sp + 12,
        4,
        0x801d_fe00,
        0x17,
        6000,
        u32::from(kind),
        1,
    ]);
    call(c, COPY, c.pc + 100)
}

pub(super) fn size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    c.gpr[3..6].copy_from_slice(&[sp.wrapping_add(24), sp.wrapping_add(8), 2]);
    call(c, COPY, c.pc + 16)
}

pub(super) fn stage(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp, 0x70)?;
    let destination = c.gpr[29].wrapping_add(0x934);
    let length = half(m, sp + 8).unwrap();
    m.write_u16(sp + 0x30, length).unwrap();
    let register = word(m, sp + 12).unwrap();
    m.write_u32(sp + 0x2c, destination).unwrap();
    m.write_u32(sp + 0x34, register).unwrap();
    let record = Command::read(m, sp + 16).unwrap();
    record.publish(m, sp + 0x40);
    c.gpr[30] = destination;
    c.gpr[12] = register;
    c.gpr[11] = record.id;
    for i in 0..6 {
        c.gpr[10 - i] = record.body[i];
    }
    c.gpr[4] = record.body[7];
    c.gpr[3] = record.body[9];
    c.gpr[0] = record.callback;
    call(c, DISABLE, c.pc + 116)
}
