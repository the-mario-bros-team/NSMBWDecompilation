//! Completion resumes with the current command and observes stores
//! through RAM mirrors before checking cancellation or invoking a client.
use super::records::Command;
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = 0x8039_0c00;
    call(c, DISABLE, c.pc + 40)
}

pub(super) fn log(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = word(m, sda(c, HISTORY_INDEX))?;
    let offset = index.wrapping_sub(1).wrapping_mul(20);
    let record = HISTORY.wrapping_add(offset);
    store(m, record.wrapping_add(40), c.gpr[31])?;
    c.gpr[4] = record;
    c.gpr[5] = HISTORY;
    c.gpr[0] = offset;
    call(c, RESTORE, c.pc + 32)
}

pub(super) fn transfer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    Some(c.pc + 32)
}

pub(super) fn bits<const MASK: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31] & MASK;
    c.gpr[0] = value;
    branch(c, value.cmp(&0), value == 0, TARGET, 8)
}

pub(super) fn size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cmd = word(m, sda(c, ACTIVE))?;
    let bytes = Command::field(m, cmd, 28)?;
    c.gpr[3] = cmd;
    c.gpr[4] = bytes;
    Some(0x801c_e54c)
}

pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cmd = word(m, sda(c, ACTIVE))?;
    let addr = cmd.wrapping_add(32);
    let pending = sda(c, 0x4d40);
    let done = Command::field(m, cmd, 32)?;
    m.ram(pending, 4)?;
    m.write_u32(addr, done.wrapping_add(c.gpr[4])).unwrap();
    let flag = word(m, pending).unwrap() as i32;
    c.gpr[3] = cmd;
    c.gpr[0] = flag as u32;
    branch(c, flag.cmp(&0), flag == 0, 0x801c_e5c8, 28)
}

pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let code = word(m, sda(c, COMMAND))?;
    store(m, sda(c, 0x4d48), 0)?;
    c.gpr[29] = 0;
    c.gpr[0] = code;
    branch(c, code.cmp(&16), code != 16, 0x801c_e640, 20)
}

pub(super) fn normal(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    compare(c, 0.cmp(&0));
    Some(0x801c_e70c)
}

pub(super) fn progress(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cmd = word(m, sda(c, ACTIVE))?;
    let done = Command::field(m, cmd, 32)?;
    let total = Command::field(m, cmd, 20)?;
    c.gpr[3] = cmd;
    c.gpr[4] = done;
    c.gpr[0] = total;
    branch(c, done.cmp(&total), done == total, 0x801c_ea24, 20)
}

pub(super) fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[3].wrapping_add(12);
    let slot = c.gpr[3].wrapping_add(40);
    m.ram(state, 4)?;
    m.ram(slot, 4)?;
    store(m, sda(c, ACTIVE), c.gpr[30].wrapping_add(0x4b20))?;
    m.write_u32(state, 0).unwrap();
    let callback = word(m, slot).unwrap();
    c.gpr[0] = 0;
    c.gpr[12] = callback;
    branch(c, (callback as i32).cmp(&0), callback == 0, 0x801c_ea50, 28)
}

pub(super) fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bytes = Command::field(m, c.gpr[3], 32)?;
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = bytes;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 16)
}
