//! USB host registration, device selection and endpoint setup.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = 76;
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = HIGH;
    c.gpr[3] = STATE;
    call(c, 0x8000_46b4, c.pc + 44)
}
pub(super) fn registering(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30].wrapping_sub(0x2220);
    put(m, base.wrapping_add(41), 5)?;
    c.gpr[30] = base;
    c.gpr[0] = 5;
    call(c, ENABLE, c.pc + 16)
}
pub(super) fn flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = byte(m, c.gpr[13].wrapping_sub(0x4b17))?;
    c.gpr[0] = value;
    branch(c, value.cmp(&0), value != 0, 0x801f_94ec, 12)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x4b17);
    m.ram(flag, 1)?;
    put(m, c.gpr[30].wrapping_add(40), 0)?;
    m.write_u8(flag, 1).unwrap();
    c.gpr[3] = 0;
    c.gpr[0] = 1;
    call(c, 0x8022_47d0, c.pc + 20)
}
pub(super) fn lengths(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let custom = byte(m, c.gpr[13].wrapping_sub(0x4b0c))?;
    store(m, STATE + 36, c.gpr[31])?;
    c.gpr[0] = custom;
    c.gpr[4] = STATE;
    branch(c, custom.cmp(&1), custom != 1, 0x801f_9530, 24)
}
struct DeviceId {
    vendor: u32,
    product: u32,
}
pub(super) fn defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[4].wrapping_add(20);
    let setting = c.gpr[13].wrapping_sub(0x4b10);
    m.ram(base, 8)?;
    m.ram(setting, 4)?;
    m.ram(STATE + 16, 12)?;
    m.write_u32(base, 0x57e).unwrap();
    m.write_u32(base + 4, 0x305).unwrap();
    // Reload through the fixed state address after both stores.
    let mode = word(m, setting).unwrap();
    m.write_u8(STATE + 16, 0).unwrap();
    let product = word(m, STATE + 24).unwrap();
    m.write_u8(STATE + 17, 0).unwrap();
    let id = DeviceId {
        vendor: word(m, STATE + 20).unwrap(),
        product,
    };
    m.write_u8(STATE + 18, 0).unwrap();
    m.write_u8(STATE + 19, 0).unwrap();
    c.gpr[3] = 0;
    c.gpr[0] = id.vendor;
    c.gpr[6] = STATE;
    c.gpr[5] = id.product;
    branch(c, mode.cmp(&1), mode != 1, 0x801f_95b4, 64)
}
pub(super) fn endpoints(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[0] & 0xffff;
    c.gpr[5] &= 0xffff;
    c.gpr[3] = c.gpr[13].wrapping_sub(0x5dac);
    call(c, 0x801e_edb0, c.pc + 16)
}
pub(super) fn handle(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let handle = c.gpr[3] as i32;
    c.gpr[30] = c.gpr[3];
    branch(c, handle.cmp(&0), handle < 0, 0x801f_95d4, 12)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = c.gpr[30] as i32;
    store(m, c.gpr[13].wrapping_sub(0x5db4), c.gpr[30])?;
    branch(c, handle.cmp(&0), handle < 0, 0x801f_9680, 12)
}
pub(super) fn queues(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(STATE + 16, 4)?;
    for (i, v) in [2, 0x82, 0x81, 0].into_iter().enumerate() {
        m.write_u8(STATE + 16 + i as u32, v).unwrap();
    }
    c.gpr[30] = STATE;
    c.gpr[3] = STATE + 44;
    c.gpr[4] = 0x82;
    c.gpr[0] = 0x81;
    c.gpr[31] = 0;
    call(c, 0x801f_6f90, c.pc + 48)
}
pub(super) fn second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30].wrapping_add(56), c.gpr[31])?;
    c.gpr[3] = c.gpr[30].wrapping_add(60);
    call(c, 0x801f_6f90, c.pc + 12)
}
pub(super) fn create<const FIELD: u32, const SIZE: u32, const COUNT: u32, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    put(m, c.gpr[30].wrapping_add(FIELD), c.gpr[REG])?;
    c.gpr[3] = SIZE;
    c.gpr[4] = COUNT;
    c.gpr[5] = 1;
    c.gpr[6] = 0;
    call(c, 0x801f_7aa0, c.pc + 24)
}
pub(super) fn pools(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = byte(m, c.gpr[30].wrapping_add(28))?;
    put(m, c.gpr[30].wrapping_add(29), c.gpr[3])?;
    c.gpr[0] = first;
    branch(c, first.cmp(&255), first == 255, 0x801f_9680, 16)
}
pub(super) fn valid(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[3] & 255;
    c.gpr[0] = id;
    branch(c, id.cmp(&255), id != 255, 0x801f_9668, 12)
}
pub(super) fn registered(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30].wrapping_add(41), 4)?;
    c.gpr[0] = 4;
    call(c, ENABLE, c.pc + 12)
}
pub(super) fn finish<const SIZE: u32, const FIRST: usize, const VALUE: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    m.ram(c.gpr[1], SIZE as usize + 8)?;
    store(m, c.gpr[13].wrapping_sub(0x5db8), VALUE)?;
    pop::<SIZE, FIRST>(c, m)
}
pub(super) fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(STATE + 41, 1)?;
    push::<32, 28>(c, m)?;
    let status = byte(m, STATE + 41).unwrap();
    c.gpr[0] = status;
    c.gpr[31] = HIGH;
    c.gpr[30] = STATE;
    c.gpr[28] = c.gpr[4];
    branch(c, status.cmp(&4), status != 4, 0x801f_980c, 52)
}
pub(super) fn check<const FIELD: u32, const MISSING: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let id = byte(m, c.gpr[30].wrapping_add(FIELD))?;
    c.gpr[0] = id;
    branch(c, id.cmp(&255), (id == 255) == MISSING, TARGET, 12)
}
pub(super) fn bind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[30].wrapping_add(41);
    m.ram(state, 1)?;
    store(m, c.gpr[30].wrapping_add(32), c.gpr[28])?;
    m.write_u8(state, 2).unwrap();
    c.gpr[0] = 2;
    call(c, ENABLE, c.pc + 16)
}
pub(super) fn arm(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = byte(m, STATE + 29)?;
    put(m, STATE + 43, 1)?;
    c.gpr[30] = HIGH;
    c.gpr[0] = 1;
    c.gpr[31] = STATE;
    c.gpr[3] = id;
    call(c, GET, c.pc + 24)
}
