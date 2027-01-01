//! Ready and busy transitions. The history ring records command and read
//! ranges separately. Timestamp and result writes follow their own calls.
use super::records::Command;
use super::*;

pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = sda(c, PAUSED);
    m.ram(addr, 4)?;
    push::<16, 31>(c, m)?;
    let value = word(m, addr).unwrap() as i32;
    c.gpr[0] = value as u32;
    branch(c, value.cmp(&0), value == 0, 0x801c_da40, 28)
}

pub(super) fn idle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, ACTIVE), 0)?;
    c.gpr[0] = 0;
    Some(0x801c_dd18)
}

pub(super) fn activate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, sda(c, 0x4d54))? as i32;
    store(m, sda(c, ACTIVE), c.gpr[3])?;
    c.gpr[0] = flag as u32;
    branch(c, flag.cmp(&0), flag == 0, 0x801c_daa4, 16)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let code = Command::field(m, c.gpr[3], 8)?;
    store(m, sda(c, COMMAND), code)?;
    c.gpr[0] = code;
    branch(c, code.cmp(&32), code == 32, 0x801c_dad0, 20)
}

pub(super) fn kind<const REG: usize, const VALUE: u32, const EQ: bool, const DEST: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let opcode = word(m, sda(c, COMMAND))?;
    c.gpr[REG] = opcode;
    branch(c, opcode.cmp(&VALUE), (opcode == VALUE) == EQ, DEST, 12)
}

pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, 0x4d4c), 0)?;
    c.gpr[0] = 0;
    compare(c, 0.cmp(&0));
    Some(0x801c_dcc0)
}

pub(super) fn resume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, sda(c, 0x4cf0))?;
    c.gpr[0] = mode;
    branch(c, mode.cmp(&2), mode == 2, 0x801c_dcd8, 12)
}

pub(super) fn dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = sda(c, ACTIVE);
    m.ram(active, 4)?;
    store(m, c.gpr[3].wrapping_add(12), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = word(m, active).unwrap();
    call(c, BUSY, c.pc + 16)
}

pub(super) fn busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let code = c.gpr[3].wrapping_add(8);
    m.ram(code, 4)?;
    store(m, sda(c, 0x4ccc), BUSY)?;
    let value = word(m, code).unwrap();
    c.gpr[4] = BUSY;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = value;
    branch(c, value.cmp(&42), value > 42, 0x801c_ddfc, 28)
}

pub(super) fn jump<const R: usize, const OUT: usize, const TABLE_ADDR: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let offset = c.gpr[R] << 2;
    let addr = field(m, TABLE_ADDR, offset)?;
    c.gpr[OUT] = addr;
    c.gpr[0] = offset;
    c.ctr = addr;
    Some(addr & !3)
}

pub(super) fn range(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = Command::field(m, c.gpr[3], 20)?;
    let position = Command::field(m, c.gpr[3], 16)?;
    c.gpr[26] = size;
    c.gpr[27] = position;
    call(c, DISABLE, c.pc + 12)
}

pub(super) fn index(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = word(m, sda(c, HISTORY_INDEX))?;
    c.gpr[0] = index;
    c.gpr[31] = c.gpr[3];
    branch(c, index.cmp(&5), index < 5, c.pc + 24, 16)
}

struct HistoryEntry {
    command: u32,
    position: u32,
    length: u32,
}

pub(super) fn log<const READ: bool, const WRAP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cursor = sda(c, HISTORY_INDEX);
    let index = if WRAP { 0 } else { word(m, cursor)? };
    let offset = index.wrapping_mul(20);
    let base = HISTORY.wrapping_add(offset);
    let dest = base.wrapping_add(28);
    let entry = HistoryEntry {
        command: c.gpr[if READ { 26 } else { 30 }],
        position: c.gpr[27],
        length: c.gpr[if READ { 30 } else { 26 }],
    };
    m.ram(dest, 12)?;
    if WRAP {
        store(m, cursor, 0)?;
    }
    m.write_u32(dest, entry.command).unwrap();
    m.write_u32(dest + 4, entry.position).unwrap();
    m.write_u32(dest + 8, entry.length).unwrap();
    c.gpr[0] = offset;
    c.gpr[28] = HISTORY;
    c.gpr[3] = base;
    c.gpr[4] = base;
    call(c, 0x801b_5fa0, c.pc + if WRAP { 68 } else { 60 })
}

pub(super) fn timestamp(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = sda(c, HISTORY_INDEX);
    let index = word(m, addr)?;
    let offset = index.wrapping_mul(20);
    let base = c.gpr[28].wrapping_add(offset);
    let dest = base.wrapping_add(44);
    m.ram(dest, 4)?;
    let next = index.wrapping_add(1);
    m.write_u32(addr, next).unwrap();
    m.write_u32(dest, c.gpr[3]).unwrap();
    c.gpr[0] = next;
    c.gpr[4] = base;
    c.gpr[5] = offset;
    c.gpr[3] = c.gpr[31];
    call(c, RESTORE, c.pc + 36)
}

pub(super) fn check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let code = Command::field(m, c.gpr[29], 8)?;
    c.gpr[0] = code;
    branch(c, code.cmp(&42), code > 42, 0x801c_e2b0, 12)
}

pub(super) fn empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = Command::field(m, c.gpr[29], 20)?;
    c.gpr[0] = size;
    branch(c, (size as i32).cmp(&0), size != 0, 0x801c_de88, 12)
}

pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, 0x801d_3700, c.pc + 8)
}

const MAX_CHUNK: u32 = 0x80000;
pub(super) fn remaining(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let done = Command::field(m, c.gpr[29], 32)?;
    let total = Command::field(m, c.gpr[29], 20)?;
    let pending = total.wrapping_sub(done);
    c.gpr[4] = done;
    c.gpr[0] = MAX_CHUNK;
    c.gpr[3] = total;
    c.gpr[30] = pending;
    branch(
        c,
        pending.cmp(&MAX_CHUNK),
        pending <= MAX_CHUNK,
        0x801c_deac,
        24,
    )
}

pub(super) fn chunk<const FULL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[29];
    let done = Command::field(m, addr, 32)?;
    let position = Command::field(m, addr, 16)?;
    let code = Command::field(m, addr, 8)?;
    let size = if FULL { MAX_CHUNK } else { c.gpr[30] };
    store(m, addr.wrapping_add(28), size)?;
    c.gpr[30] = size;
    c.gpr[0] = done >> 2;
    c.gpr[3] = position;
    c.gpr[26] = code;
    c.gpr[27] = position.wrapping_add(done >> 2);
    call(c, DISABLE, 0x801c_dec8)
}

struct Transfer {
    done: u32,
    buffer: u32,
    position: u32,
    size: u32,
}

pub(super) fn read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[29];
    let x = Transfer {
        done: Command::field(m, addr, 32)?,
        buffer: Command::field(m, addr, 24)?,
        position: Command::field(m, addr, 16)?,
        size: Command::field(m, addr, 28)?,
    };
    c.gpr[3] = x.buffer.wrapping_add(x.done);
    c.gpr[6] = CALLBACK;
    c.gpr[7] = x.buffer;
    c.gpr[0] = x.done >> 2;
    c.gpr[5] = x.position.wrapping_add(x.done >> 2);
    c.gpr[4] = x.size;
    call(c, 0x801d_2f20, c.pc + 40)
}

pub(super) fn inquiry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buffer = Command::field(m, c.gpr[29], 24)?;
    store(m, c.gpr[29].wrapping_add(28), 32)?;
    c.gpr[0] = 32;
    c.gpr[4] = CALLBACK;
    c.gpr[3] = buffer;
    call(c, 0x801d_2470, c.pc + 24)
}
