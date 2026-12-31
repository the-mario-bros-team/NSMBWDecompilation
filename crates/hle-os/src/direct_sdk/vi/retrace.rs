//! Acknowledgements, interrupted context and callback exchange.
use super::*;

const ASSERTED: u32 = 0x8000;
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = Registers(VI).read(m, 0x30);
    c.gpr[28] = c.gpr[4];
    c.gpr[30] = SCAN;
    c.gpr[3] = value;
    c.gpr[5] = DEVICE;
    c.gpr[6] = 0;
    c.gpr[0] = value & ASSERTED;
    branch(c, c.gpr[0].cmp(&0), c.gpr[0] == 0, 0x801b_bc10, 32)
}
pub(super) fn sample<const INDEX: u32, const ACK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = 0x30 + INDEX * 4;
    if ACK {
        let base = c.gpr[if INDEX == 1 { 5 } else { 4 }];
        Registers::checked(m, base, off - 4, off - 4)?.write(m, off - 4, c.gpr[3] & 0x7fff);
        c.gpr[6] |= 1 << (INDEX - 1);
    }
    let value = Registers(VI).read(m, off);
    c.gpr[4] = DEVICE;
    c.gpr[3] = value;
    c.gpr[0] = value & ASSERTED;
    let skip = 0x801b_bc10 + INDEX * 28;
    compare(c, c.gpr[0].cmp(&0));
    Some(if c.gpr[0] == 0 { skip } else { skip - 12 })
}
pub(super) fn position(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = Registers(VI).read(m, 0x3c);
    c.gpr[3] = DEVICE;
    let flag = c.gpr[6] & 4;
    branch(c, flag.cmp(&0), flag != 0, 0x801b_bc7c, 16)
}
pub(super) fn field(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = c.gpr[6] & 8;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x801b_bcf8, 8)
}
pub(super) fn tick(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = get(c, m, COUNT)?;
    let next = old.wrapping_add(1);
    write(c, m, COUNT, next);
    c.gpr[0] = next;
    c.gpr[4] = old;
    c.gpr[3] = c.gpr[1].wrapping_add(16);
    call(c, 0x801a_cf80, c.pc + 20)
}
pub(super) fn context<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(16);
    call(c, TARGET, c.pc + 8)
}
pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = get(c, m, CALLBACK)?;
    c.gpr[12] = ptr;
    branch(c, (ptr as i32).cmp(&0), ptr == 0, 0x801b_bd2c, 12)
}
pub(super) fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = get(c, m, COUNT)?;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 12)
}
pub(super) fn change(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = get(c, m, 0x4e80)?;
    c.gpr[0] = field;
    branch(c, field.cmp(&1), field != 1, 0x801b_be00, 12)
}
pub(super) fn wake(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = sda(c, QUEUE);
    call(c, 0x801b_5d80, c.pc + 8)
}
pub(super) fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    call(c, 0x801a_cd40, c.pc + 8)
}
pub(super) fn save(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(sda(c, CALLBACK), 4)?;
    push::<16, 30>(c, m)?;
    // Save slots may alias the callback pointer.
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = get(c, m, CALLBACK).unwrap();
    call(c, 0x801b_1140, c.pc + 32)
}
pub(super) fn swap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, CALLBACK), c.gpr[30])?;
    call(c, 0x801b_1180, c.pc + 8)
}
pub(super) fn previous(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = c.gpr[31];
    let target = pop::<16, 30>(c, m)?;
    c.gpr[3] = old;
    Some(target)
}
