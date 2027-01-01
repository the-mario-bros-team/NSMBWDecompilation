//! Acknowledgement records and pending command callbacks.
use super::*;
use crate::direct_sdk::wpad::output;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = (c.gpr[3] & 255) << 2;
    let control = word(m, TABLE + off)?;
    c.gpr[25] = TABLE;
    c.gpr[31] = PARSERS;
    c.gpr[24] = off;
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[4];
    c.gpr[30] = control;
    c.gpr[28] = c.gpr[5];
    call(c, DISABLE, c.pc + 40)
}
pub(super) fn message(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = c.gpr[31].wrapping_add(0x520);
    c.cr &= !(1 << 25);
    Some(c.pc + 12)
}
pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = word(m, c.gpr[25].wrapping_add(c.gpr[24]))?;
    let sample = SampleBuffer::read(m, control, false)?;
    c.gpr[4] = sample.data();
    c.gpr[3] = c.gpr[28];
    c.gpr[5] = STRIDE;
    c.gpr[0] = sample.offset;
    call(c, COPY, c.pc + 40)
}
pub(super) fn buttons(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let raw = super::buttons(m, c.gpr[27])?;
    let dst = c.gpr[28];
    let prior = half(m, dst)?;
    let kind = byte(m, dst.wrapping_add(40))?;
    let device = c.gpr[30].wrapping_add(DEVICE);
    m.ram(device, 1)?;
    m.write_u16(dst, raw | (prior & 0x6000)).unwrap();
    let current = byte(m, device).unwrap();
    c.gpr[0] = kind;
    c.gpr[3] = current;
    c.gpr[4] = prior.into();
    branch(c, kind.cmp(&current), kind == current, 0x801e_742c, 44)
}

struct Reply {
    command: u32,
    error: u32,
}
pub(super) fn result(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[27];
    let reply = Reply {
        error: byte(m, src.wrapping_add(4))?,
        command: byte(m, src.wrapping_add(3))?,
    };
    let mask = u32::from(reply.error == 0).wrapping_neg();
    c.gpr[5] = reply.error;
    c.gpr[0] = (-3i32) as u32;
    c.gpr[24] = reply.command;
    c.gpr[3] = c.gpr[31].wrapping_add(0x530);
    c.gpr[4] = reply.command;
    c.gpr[6] = mask;
    c.gpr[25] = c.gpr[0] & !mask;
    c.cr &= !(1 << 25);
    Some(c.pc + 40)
}
pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = output::report_id(m, c.gpr[30])?;
    let cmd = c.gpr[24];
    c.gpr[0] = v;
    branch(c, v.cmp(&cmd), v != cmd, 0x801e_7494, 12)
}
pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = output::callback(m, c.gpr[30])? as i32;
    c.gpr[12] = cb as u32;
    branch(c, cb.cmp(&0), cb == 0, 0x801e_7488, 12)
}
pub(super) fn invoke(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = c.gpr[25];
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 16)
}
pub(super) fn clear<const CALLBACK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = c.gpr[30].wrapping_add(0x8bc);
    m.ram(status, 4)?;
    if CALLBACK {
        output::clear_callback(m, c.gpr[30])?;
    }
    m.write_u32(status, 0).unwrap();
    c.gpr[0] = 0;
    Some(0x801e_74a0)
}
