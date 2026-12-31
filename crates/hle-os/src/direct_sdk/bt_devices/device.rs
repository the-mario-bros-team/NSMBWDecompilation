//! Open and input callbacks for HID control records.
use super::*;

pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    let event = c.gpr[4] as i32;
    branch(c, event.cmp(&0), event == 0, 0x801f_e63c, 36)
}
pub(super) fn handle<const REG: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = half(m, c.gpr[4].wrapping_add(6))? as u32;
    c.gpr[0] = id;
    c.gpr[REG] = id & 255;
    Some(TARGET)
}
pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = 0;
    c.gpr[5] = 8;
    call(c, ZERO, c.pc + 16)
}
pub(super) fn address(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[1].wrapping_add(15), c.gpr[30])?;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = c.gpr[29].wrapping_add(8);
    call(c, COPY, c.pc + 16)
}
struct OpenDevice {
    handle: u32,
    attributes: u32,
    mode: u16,
    protocol: u32,
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fields = c.gpr[29].wrapping_add(14);
    let n = byte(m, HID + 0x22d)? + 1;
    m.ram(fields, 9)?;
    m.write_u8(HID + 0x22d, n as u8).unwrap();
    let info = OpenDevice {
        handle: byte(m, fields + 8).unwrap(),
        attributes: byte(m, fields + 5).unwrap(),
        mode: half(m, fields).unwrap(),
        protocol: byte(m, fields + 7).unwrap(),
    };
    c.gpr[31] = HID;
    c.gpr[3] = info.handle;
    c.gpr[0] = n;
    c.gpr[4] = info.attributes;
    c.gpr[5] = info.mode.into();
    c.gpr[6] = info.protocol;
    call(c, 0x801f_6a40, c.pc + 40)
}
pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = byte(m, c.gpr[29].wrapping_add(27))?;
    c.gpr[5] = value;
    branch(c, value.cmp(&0), value == 0, 0x801f_e6f4, 12)
}
pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[29].wrapping_add(26);
    let target = after_byte(m, c.gpr[31].wrapping_add(0x224), field, 1)?;
    m.write_u8(field, 1).unwrap();
    c.gpr[0] = 1;
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    c.gpr[3] = 2;
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 28)
}
pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 40)?;
    put(m, c.gpr[29].wrapping_add(25), 0)?;
    pop::<32, 29>(c, m)
}
pub(super) fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 30>(c, m)?;
    let event = c.gpr[4] as i32;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    branch(c, event.cmp(&0), event == 0, 0x801f_e764, 36)
}
pub(super) fn trace(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, c.gpr[13].wrapping_sub(0x4ae8))?;
    c.gpr[0] = level;
    branch(c, level.cmp(&4), level < 4, 0x801f_e784, 12)
}
pub(super) fn protocol(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = byte(m, c.gpr[30].wrapping_add(21))?;
    c.gpr[0] = id;
    branch(c, id.cmp(&0), id == 0, 0x801f_e7a4, 12)
}
pub(super) fn route(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[5] = c.gpr[31];
    c.gpr[4] = 0x170b;
    call(c, 0x801f_f970, c.pc + 16)
}

struct Input {
    handle: u16,
    length: u16,
    offset: u16,
    mode: u32,
    attributes: u32,
    protocol: u32,
}
// A pointer in the event can overlap the back chain or saved LR. Predict
// those two stores before deciding whether all derived reads are in RAM.
fn saved_pointer(c: &Cpu, m: &Mem, sp: u32) -> Option<u32> {
    let source = m.ram(c.gpr[4].wrapping_add(12), 4)?;
    let mut bytes: [u8; 4] = source.try_into().ok()?;
    for (dst, value) in [(sp, c.gpr[1]), (sp + 20, c.lr)] {
        for (i, b) in m.ram(dst, 4)?.iter().enumerate() {
            if let Some(j) = source.iter().position(|p| std::ptr::eq(p, b)) {
                bytes[j] = value.to_be_bytes()[i];
            }
        }
    }
    Some(u32::from_be_bytes(bytes))
}
pub(super) fn data(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(16);
    m.ram(sp, 24)?;
    let ptr = saved_pointer(c, m, sp)?;
    let header = ptr.wrapping_add(2);
    let handle = c.gpr[4].wrapping_add(6);
    let fields = c.gpr[3].wrapping_add(19);
    m.ram(header, 4)?;
    m.ram(handle, 2)?;
    m.ram(fields, 9)?;
    push::<16, 32>(c, m)?;
    m.write_u32(sp + 8, ptr).unwrap();
    let report = Input {
        offset: half(m, header + 2).unwrap(),
        handle: half(m, handle).unwrap(),
        length: half(m, header).unwrap(),
        mode: byte(m, fields + 8).unwrap(),
        attributes: byte(m, fields).unwrap(),
        protocol: byte(m, fields + 2).unwrap(),
    };
    c.gpr[0] = report.offset.into();
    c.gpr[8] = report.protocol;
    c.gpr[5] = report.length.into();
    c.gpr[3] = u32::from(report.handle & 255);
    c.gpr[4] = ptr.wrapping_add(8 + u32::from(report.offset));
    c.gpr[6] = report.mode;
    c.gpr[7] = report.attributes;
    call(c, 0x801f_6a00, c.pc + 64)
}
pub(super) fn release(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x801f_aaf0, c.pc + 8)
}
