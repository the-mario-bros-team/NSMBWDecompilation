//! HID host device entries, output reports and completion messages.
use super::*;

pub(super) fn event(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[4].wrapping_add(16);
    m.ram(field, 2)?;
    push::<32, 30>(c, m)?;
    let sp = c.gpr[1];
    m.write_u8(sp + 22, 6).unwrap();
    m.write_u8(sp + 23, 255).unwrap();
    let code = half(m, field).unwrap();
    c.gpr[0] = code.into();
    c.gpr[5] = 6;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    branch(c, code.cmp(&12), code == 12, 0x801f_ef90, 56)
}
pub(super) fn kind(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let code = c.gpr[0] as i32;
    branch(c, code.cmp(&11), code >= 11, 0x801f_ef08, 8)
}
pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(16);
    c.gpr[4] = c.gpr[4].wrapping_add(8);
    call(c, COPY, c.pc + 12)
}
pub(super) fn available(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = byte(m, c.gpr[30].wrapping_add(22))?;
    c.gpr[3] = id;
    branch(c, id.cmp(&255), id != 255, 0x801f_ef7c, 12)
}
pub(super) fn find(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = half(m, c.gpr[31].wrapping_add(14))?.into();
    c.gpr[3] = c.gpr[31].wrapping_add(8);
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    call(c, 0x8020_ff70, c.pc + 16)
}
pub(super) fn status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, 0x801f_ef88, 8)
}
pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = byte(m, c.gpr[1].wrapping_add(8))?;
    let dst = c.gpr[1].wrapping_add(22);
    let src = c.gpr[31].wrapping_add(14);
    m.ram(dst, 2)?;
    m.ram(src, 6)?;
    m.write_u8(dst, 0).unwrap();
    m.write_u8(dst + 1, slot as u8).unwrap();
    c.gpr[4] = slot;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[30];
    c.gpr[6] = 0;
    c.gpr[5] = half(m, src).unwrap().into();
    c.gpr[7] = byte(m, src + 4).unwrap();
    c.gpr[8] = byte(m, src + 5).unwrap();
    call(c, 0x8020_0080, c.pc + 40)
}
pub(super) fn index(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = byte(m, c.gpr[1].wrapping_add(8))?;
    let slot = byte(m, c.gpr[30].wrapping_add(18))?;
    put(m, HID + handle + 0x214, slot)?;
    c.gpr[3] = HID + handle;
    c.gpr[0] = handle;
    c.gpr[4] = slot;
    Some(0x801f_ef88)
}
pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let event = half(m, c.gpr[31].wrapping_add(16))?;
    let target = word(m, HID + 0x224)?;
    c.gpr[5] = HID;
    c.gpr[4] = c.gpr[1].wrapping_add(16);
    c.gpr[3] = event.into();
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 28)
}

struct Output {
    handle: u32,
    command: u32,
    parameter: u32,
    length: u16,
    report: u32,
    buffer: u32,
}
pub(super) fn write(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[4].wrapping_add(8);
    let handle = c.gpr[3].wrapping_add(22);
    m.ram(src, 12)?;
    m.ram(handle, 1)?;
    push::<32, 29>(c, m)?;
    let result = c.gpr[1] + 8;
    m.write_u16(result, 0).unwrap();
    let saved = byte(m, src).unwrap();
    let id = byte(m, handle).unwrap();
    m.write_u8(result + 1, id as u8).unwrap();
    let out = Output {
        handle: byte(m, handle).unwrap(),
        command: byte(m, src).unwrap(),
        parameter: byte(m, src + 1).unwrap(),
        length: half(m, src + 4).unwrap(),
        report: byte(m, src + 2).unwrap(),
        buffer: word(m, src + 8).unwrap(),
    };
    c.gpr[0] = id;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    c.gpr[31] = saved;
    c.gpr[3] = out.handle;
    c.gpr[4] = out.command;
    c.gpr[5] = out.parameter;
    c.gpr[6] = out.length.into();
    c.gpr[7] = out.report;
    c.gpr[8] = out.buffer;
    call(c, 0x8021_022c, c.pc + 80)
}
pub(super) fn success(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[3] & 255;
    c.gpr[5] = status;
    branch(c, status.cmp(&0), status == 0, 0x801f_f21c, 8)
}
pub(super) fn report(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[30].wrapping_add(8))?;
    c.gpr[5] = v;
    branch(c, v.cmp(&10), v == 10, 0x801f_f250, 12)
}
pub(super) fn subtype(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[30].wrapping_add(9))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&5), v != 5, 0x801f_f284, 12)
}
pub(super) fn command(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[30].wrapping_add(8))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v == 1, 0x801f_f2b4, 12)
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let trace = c.gpr[13].wrapping_sub(0x4ae8);
    m.ram(trace, 1)?;
    push::<32, 28>(c, m)?;
    let level = byte(m, trace).unwrap();
    m.write_u32(c.gpr[1] + 8, c.gpr[6]).unwrap();
    c.gpr[0] = level;
    c.gpr[7] = 0x8034_7778;
    c.gpr[31] = 0x1710;
    c.gpr[30] = c.gpr[5];
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    branch(c, level.cmp(&5), level < 5, 0x801f_f3c4, 68)
}
pub(super) fn range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[29];
    branch(c, id.cmp(&8), id > 8, 0x801f_f550, 8)
}
pub(super) fn lookup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[29].wrapping_mul(4);
    let target = word(m, 0x8034_7c28u32.wrapping_add(offset))?;
    c.gpr[3] = target;
    c.gpr[0] = offset;
    c.ctr = target;
    Some(target & !3)
}
pub(super) fn tag<const TYPE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = TYPE;
    Some(0x801f_f550)
}
pub(super) fn supported(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[31];
    branch(c, id.cmp(&0x1710), id == 0x1710, 0x801f_f580, 8)
}
pub(super) fn send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3];
    let slot = c.gpr[1].wrapping_add(8);
    m.ram(ptr, 16)?;
    m.ram(slot, 4)?;
    m.write_u16(ptr, c.gpr[31] as u16).unwrap();
    m.write_u16(ptr + 6, c.gpr[28] as u16).unwrap();
    m.write_u32(ptr + 8, c.gpr[30]).unwrap();
    let data = word(m, slot).unwrap();
    m.write_u32(ptr + 12, data).unwrap();
    c.gpr[0] = data;
    call(c, SEND, c.pc + 24)
}
