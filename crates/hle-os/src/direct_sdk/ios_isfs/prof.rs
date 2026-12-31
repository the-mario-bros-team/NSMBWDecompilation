//! IPC request profiler initialization, queueing, acknowledgement and reply matching.
use super::*;

pub(super) fn init_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda0 = c.gpr[13].wrapping_sub(0x4ab8);
    let sda1 = c.gpr[13].wrapping_sub(0x4ab4);
    m.ram(sda0, 4)?;
    m.ram(sda1, 4)?;
    m.ram(REQ_ADDRS, 44)?;
    m.ram(REQ_CMDS, 44)?;
    m.write_u32(sda0, 0).unwrap();
    m.write_u32(sda1, 0).unwrap();
    for off in (0..44).step_by(4) {
        m.write_u32(REQ_ADDRS + off, 0).unwrap();
        m.write_u32(REQ_CMDS + off, u32::MAX).unwrap();
    }
    c.gpr[0] = 2;
    c.gpr[3] = u32::MAX;
    c.gpr[4] = 0;
    c.gpr[5] = REQ_ADDRS;
    c.gpr[6] = REQ_CMDS;
    c.ctr = 2;
    Some(c.pc + 128)
}

pub(super) fn init_loop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let r4 = c.gpr[4];
    let r5 = c.gpr[5];
    let r6 = c.gpr[6];
    m.ram(r5, 64)?;
    m.ram(r6, 60)?;
    for off in (0..60).step_by(4) {
        m.write_u32(r5 + off, r4).unwrap();
        m.write_u32(r6 + off, r3).unwrap();
    }
    m.write_u32(r5 + 60, r4).unwrap();
    c.gpr[5] = r5.wrapping_add(64);
    Some(c.pc + 128)
}

pub(super) fn init_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let r4 = c.gpr[4];
    let p5 = c.gpr[5].wrapping_add(0x2c);
    let p6 = c.gpr[6].wrapping_add(0x2c);
    m.ram(p5, 20)?;
    m.ram(p6, 20)?;
    for off in (0..20).step_by(4) {
        m.write_u32(p5 + off, r4).unwrap();
        m.write_u32(p6 + off, r3).unwrap();
    }
    c.gpr[5] = c.gpr[5].wrapping_add(64);
    c.gpr[6] = c.gpr[6].wrapping_add(64);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x8022_62d8 } else { c.pc + 52 })
}

pub(super) fn init_end(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[6].wrapping_add(0x3c), c.gpr[3])?;
    c.gpr[6] = c.gpr[6].wrapping_add(64);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x8022_62d8 } else { c.pc + 12 })
}

pub(super) fn queue_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda0 = c.gpr[13].wrapping_sub(0x4ab8);
    let sda1 = c.gpr[13].wrapping_sub(0x4ab4);
    let queued = word(m, sda0)?.wrapping_add(1);
    let pending = word(m, sda1)?.wrapping_add(1);
    m.ram(REQ_ADDRS, 4)?;
    m.write_u32(sda0, queued).unwrap();
    m.write_u32(sda1, pending).unwrap();
    // Reload after both counter stores in case r13 aliases the request table.
    let slot = word(m, REQ_ADDRS).unwrap();
    c.gpr[6] = queued;
    c.gpr[5] = pending;
    c.gpr[8] = REQ_ADDRS;
    c.gpr[9] = REQ_CMDS;
    c.gpr[7] = 0;
    c.ctr = 32;
    c.gpr[0] = slot;
    branch(c, (slot as i32).cmp(&0), slot != 0, 0x8022_63e0, 68)
}

pub(super) fn queue_addr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = word(m, c.gpr[8])?;
    c.gpr[0] = slot;
    branch(c, (slot as i32).cmp(&0), slot != 0, 0x8022_63e0, 12)
}

pub(super) fn queue_cmd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cmd = word(m, c.gpr[9])?;
    c.gpr[0] = cmd;
    branch(
        c,
        (cmd as i32).cmp(&-1),
        (cmd as i32) != -1,
        0x8022_63e0,
        12,
    )
}

pub(super) fn queue_store(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[7] << 2;
    let p_addr = REQ_ADDRS.wrapping_add(off);
    let p_cmd = REQ_CMDS.wrapping_add(off);
    m.ram(p_addr, 4)?;
    m.ram(p_cmd, 4)?;
    m.write_u32(p_addr, c.gpr[3]).unwrap();
    m.write_u32(p_cmd, c.gpr[4]).unwrap();
    c.gpr[6] = REQ_ADDRS;
    c.gpr[5] = REQ_CMDS;
    c.gpr[0] = off;
    Some(c.lr & !3)
}

pub(super) fn step_loop<const A: usize, const B: usize, const IDX: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[A] = c.gpr[A].wrapping_add(4);
    c.gpr[B] = c.gpr[B].wrapping_add(4);
    c.gpr[IDX] = c.gpr[IDX].wrapping_add(1);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { TARGET } else { c.pc + 16 })
}

pub(super) fn ack(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x4ab4);
    let prev = word(m, addr)?;
    let next = prev.wrapping_sub(1);
    m.write_u32(addr, next).unwrap();
    c.gpr[3] = prev;
    c.gpr[0] = next;
    Some(c.lr & !3)
}

pub(super) fn reply_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda0 = c.gpr[13].wrapping_sub(0x4ab8);
    let count = word(m, sda0)?.wrapping_sub(1);
    m.ram(REQ_ADDRS, 4)?;
    m.write_u32(sda0, count).unwrap();
    // Reload after the counter store in case r13 aliases the request table.
    let slot = word(m, REQ_ADDRS).unwrap();
    c.gpr[5] = 0;
    c.gpr[6] = REQ_ADDRS;
    c.gpr[7] = REQ_CMDS;
    c.ctr = 32;
    c.gpr[0] = slot;
    branch(c, c.gpr[3].cmp(&slot), c.gpr[3] != slot, 0x8022_6478, 52)
}

pub(super) fn reply_addr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = word(m, c.gpr[6])?;
    c.gpr[0] = slot;
    branch(c, c.gpr[3].cmp(&slot), c.gpr[3] != slot, 0x8022_6478, 12)
}

pub(super) fn reply_cmd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cmd = word(m, c.gpr[7])?;
    c.gpr[0] = cmd;
    branch(
        c,
        (c.gpr[4] as i32).cmp(&(cmd as i32)),
        c.gpr[4] != cmd,
        0x8022_6478,
        12,
    )
}

pub(super) fn reply_clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[5] << 2;
    let p_addr = REQ_ADDRS.wrapping_add(off);
    let p_cmd = REQ_CMDS.wrapping_add(off);
    m.ram(p_addr, 4)?;
    m.ram(p_cmd, 4)?;
    m.write_u32(p_addr, 0).unwrap();
    m.write_u32(p_cmd, u32::MAX).unwrap();
    c.gpr[0] = u32::MAX;
    c.gpr[3] = REQ_CMDS;
    c.gpr[4] = REQ_ADDRS;
    c.gpr[5] = 0;
    c.gpr[6] = off;
    Some(c.lr & !3)
}
