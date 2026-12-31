//! Connection callback records. The stack slots contain live padding.
//! The register number and length can change across the two copy calls.
use super::{call, compare, half, word, Command, Cpu, Mem, COPY, DISABLE, RESTORE, TABLE};

const COMPLETE: u32 = 0x801d_fd10;

pub(super) fn controller(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[3] << 2;
    let control = word(m, TABLE.wrapping_add(offset))?;
    c.gpr[0] = offset;
    c.gpr[5] = TABLE;
    c.gpr[27] = c.gpr[3];
    c.gpr[26] = c.gpr[4];
    c.gpr[29] = control;
    let status = c.gpr[4] as i32;
    compare(c, status.cmp(&-1));
    Some(if status == -1 { 0x801e_06dc } else { c.pc + 32 })
}

pub(super) fn connected(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let link = c.gpr[29].wrapping_add(0x8bc);
    let active = u32::from(c.gpr[26] == 0);
    m.ram(link, 0x28)?;
    m.write_u32(link + 0x24, active).unwrap();
    m.write_u32(link, 0).unwrap();
    c.gpr[4] = active;
    c.gpr[0] = 0;
    call(c, RESTORE, c.pc + 24)
}

pub(super) fn length(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[26] as i32;
    c.gpr[31] = 0x2a;
    compare(c, status.cmp(&0));
    Some(c.pc + if status != 0 { 16 } else { 12 })
}

pub(super) fn version(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let live = word(m, c.gpr[29].wrapping_add(0x8e0))?;
    let mask = u32::from(c.gpr[26] == 0).wrapping_neg();
    c.gpr[0] = live;
    c.gpr[3..6].copy_from_slice(&[0x8034_3bdc, 0x8034_3c14, mask]);
    c.gpr[28] = mask & 0x176c;
    // The branch tests CR6 from the live flag, while CR0 describes the register.
    compare(c, (live as i32).cmp(&0));
    c.cr = (c.cr & !0xf0) | (c.cr_field(0) << 4);
    let register = c.gpr[28];
    compare(c, register.cmp(&0));
    Some(c.pc + if live == 0 { 48 } else { 44 })
}

pub(super) fn device(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = u32::from(m.ram(c.gpr[29].wrapping_add(0x8c1), 1)?[0]);
    c.gpr[0] = kind;
    c.gpr[3] = 1;
    compare(c, kind.cmp(&3));
    Some(c.pc + if kind == 3 { 20 } else { 16 })
}

pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[29];
    let sampling = m.ram(control.wrapping_add(0x98e), 1)?[0];
    let shift = c.gpr[27] & 63;
    c.gpr[27] = c.gpr[3].checked_shl(shift).unwrap_or(0) & 255;
    c.gpr[30] = 0x801e_0000;
    c.gpr[3..7].copy_from_slice(&[
        control.wrapping_add(0x160),
        0,
        u32::from(sampling),
        COMPLETE,
    ]);
    call(c, 0x801e_4c50, c.pc + 32)
}

pub(super) fn control<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[1].wrapping_add(if FIRST { 0x200 } else { 0x1a0 });
    m.ram(src, 96)?;
    let (id, callback) = if FIRST {
        m.write_u16(src + 26, 1).unwrap();
        m.write_u8(src + 4, 0).unwrap();
        (0x1a, c.gpr[30].wrapping_sub(0x2f0))
    } else {
        m.write_u8(src + 4, (c.gpr[27] << 4) as u8).unwrap();
        m.write_u16(src + 26, 1).unwrap();
        (0x11, COMPLETE)
    };
    m.write_u32(src, id).unwrap();
    m.write_u32(src + 44, callback).unwrap();
    let command = Command::read(m, src).unwrap();
    command.publish(m, src + 48);
    c.gpr[if FIRST { 30 } else { 27 }] = command.id;
    c.gpr[12] = command.callback;
    for i in 0..9 {
        c.gpr[11 - i] = command.body[i];
    }
    c.gpr[0] = command.body[9];
    call(c, DISABLE, c.pc + if FIRST { 124 } else { 128 })
}

struct ReadRequest {
    register: u32,
    length: u16,
    callback: u32,
}

impl ReadRequest {
    fn new(c: &Cpu, slot: u32) -> Self {
        if slot == 0x80 {
            Self {
                register: c.gpr[28],
                length: c.gpr[31] as u16,
                callback: 0x801d_fc40,
            }
        } else {
            Self {
                register: if slot == 0x140 { 0x2a } else { 0x62 },
                length: 0x38,
                callback: COMPLETE,
            }
        }
    }
}

#[test]
fn handshake_captures_the_register_and_low_half_length() {
    let request = {
        let mut c = Cpu::new();
        c.gpr[28] = 0x176c;
        c.gpr[31] = 0xffff_0014;
        ReadRequest::new(&c, 0x80)
    };
    assert_eq!(request.register, 0x176c);
    assert_eq!(request.length, 0x14);
    assert_eq!(request.callback, 0x801d_fc40);
}

// Local stack slots for the source arguments of the two guest copies.
fn fields(slot: u32) -> (u32, u32) {
    match slot {
        0x140 => (0x18, 12),
        0xe0 => (0x14, 10),
        0x80 => (0x10, 8),
        _ => unreachable!(),
    }
}

pub(super) fn prepare<const SLOT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let request = ReadRequest::new(c, SLOT);
    let (register, length) = fields(SLOT);
    m.ram(sp, (SLOT + 48) as usize)?;
    m.write_u32(sp + register, request.register).unwrap();
    m.write_u16(sp + length, request.length).unwrap();
    m.write_u32(sp + SLOT, 0x17).unwrap();
    m.write_u16(sp + SLOT + 26, 6).unwrap();
    m.write_u32(sp + SLOT + 44, request.callback).unwrap();
    c.gpr[0] = 6;
    c.gpr[3..8].copy_from_slice(&[sp + SLOT + 4, sp + register, 4, request.callback, 0x17]);
    if SLOT != 0x80 {
        c.gpr[8] = u32::from(request.length);
    }
    call(c, COPY, c.pc + if SLOT == 0x80 { 52 } else { 60 })
}

pub(super) fn size<const SLOT: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let (_, length) = fields(SLOT);
    c.gpr[3..6].copy_from_slice(&[sp.wrapping_add(SLOT + 8), sp.wrapping_add(length), 2]);
    call(c, COPY, c.pc + 16)
}

pub(super) fn read<const SLOT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let (register, length) = fields(SLOT);
    m.ram(sp, (SLOT + 96) as usize)?;
    let src = sp + SLOT;
    let buffer = c.gpr[29].wrapping_add(0x934);
    let len = half(m, sp + length).unwrap();
    m.write_u16(src + 32, len).unwrap();
    let address = word(m, sp + register).unwrap();
    m.write_u32(src + 28, buffer).unwrap();
    m.write_u32(src + 36, address).unwrap();
    let command = Command::read(m, src).unwrap();
    command.publish(m, src + 48);
    c.gpr[27] = buffer;
    c.gpr[12] = address;
    c.gpr[11] = command.id;
    for i in 0..6 {
        c.gpr[10 - i] = command.body[i];
    }
    c.gpr[4] = command.body[7];
    c.gpr[3] = command.body[9];
    c.gpr[0] = command.callback;
    call(c, DISABLE, c.pc + 116)
}

pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[1].wrapping_add(0x20);
    m.ram(src, 96)?;
    m.write_u8(src + 4, 0).unwrap();
    m.write_u16(src + 26, 1).unwrap();
    m.write_u32(src, 0x15).unwrap();
    m.write_u32(src + 44, 0).unwrap();
    m.write_u32(src + 40, 0).unwrap();
    let command = Command::read(m, src).unwrap();
    command.publish(m, src + 48);
    c.gpr[12] = command.id;
    c.gpr[11] = 0;
    for i in 0..8 {
        c.gpr[10 - i] = command.body[i];
    }
    c.gpr[0] = command.body[8];
    call(c, DISABLE, c.pc + 120)
}
