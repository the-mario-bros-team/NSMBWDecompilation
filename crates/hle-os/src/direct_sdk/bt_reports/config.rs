//! Configuration indications, confirmations and callback publication.
use super::*;

pub(super) fn indication(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(POOL, 1)?;
    push::<32, 28>(c, m)?;
    let used = byte(m, POOL).unwrap();
    c.gpr[0] = used;
    c.gpr[28] = c.gpr[3];
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = 0;
    c.gpr[31] = 0;
    c.gpr[5] = POOL;
    c.gpr[4] = POOL;
    c.ctr = 4;
    branch(c, used.cmp(&0), used == 0, 0x8021_12d8, 84)
}

pub(super) fn trace(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, POOL + 0x401)?;
    c.gpr[3] = POOL;
    c.gpr[0] = level;
    branch(c, level.cmp(&4), level < 4, 0x8021_1424, 20)
}

pub(super) fn has_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let present = byte(m, c.gpr[29].wrapping_add(2))?;
    c.gpr[0] = present;
    branch(c, present.cmp(&0), present == 0, 0x8021_143c, 12)
}

pub(super) fn size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = half(m, c.gpr[29].wrapping_add(4))?;
    c.gpr[0] = size.into();
    branch(c, size.cmp(&640), size <= 640, 0x8021_1448, 12)
}

struct Response {
    cid: u32,
    mtu: u16,
    config: u32,
}

pub(super) fn respond(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let reply = Response {
        cid: c.gpr[28],
        mtu: c.gpr[0] as u16,
        config: c.gpr[29],
    };
    let mtu = c.gpr[30].wrapping_add(8);
    m.ram(mtu, 2)?;
    m.ram(reply.config, 33)?;
    m.write_u16(mtu, reply.mtu).unwrap();
    m.write_u8(reply.config + 32, 0).unwrap();
    m.write_u8(reply.config + 2, 0).unwrap();
    m.write_u16(reply.config, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = reply.cid;
    c.gpr[4] = reply.config;
    call(c, 0x8021_2d1c, c.pc + 32)
}

pub(super) fn control<const CID: usize, const STATE: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let id = u32::from(half(m, c.gpr[STATE].wrapping_add(4))?);
    let requested = c.gpr[CID];
    c.gpr[0] = id;
    branch(c, requested.cmp(&id), requested != id, c.pc + 28, 12)
}

pub(super) fn mark<const STATE: usize, const BIT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[STATE].wrapping_add(1);
    let flags = byte(m, p)? | BIT;
    put(m, p, flags)?;
    c.gpr[0] = flags;
    Some(c.pc + 28)
}

pub(super) fn ready<const STATE: usize, const BIT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[STATE].wrapping_add(1);
    if BIT != 0 {
        let flags = byte(m, p)? | BIT;
        put(m, p, flags)?;
    }
    let completed = byte(m, p)? & 30;
    c.gpr[0] = completed;
    let end = if STATE == 30 {
        0x8021_14e8
    } else {
        0x8021_17fc
    };
    branch(
        c,
        completed.cmp(&30),
        completed != 30,
        end,
        if BIT == 0 { 16 } else { 28 },
    )
}

pub(super) fn confirmation(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, POOL + 0x401)?;
    c.gpr[5] = POOL;
    c.gpr[31] = 0x8034_9dd8;
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = 0;
    c.gpr[0] = level;
    branch(c, level.cmp(&4), level < 4, 0x8021_155c, 40)
}

pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let used = byte(m, POOL)?;
    c.gpr[3] = POOL;
    c.gpr[4] = POOL;
    c.gpr[0] = used;
    c.gpr[30] = 0;
    c.ctr = 4;
    branch(c, used.cmp(&0), used == 0, 0x8021_15ac, 44)
}

pub(super) fn result(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let code = half(m, c.gpr[28])?;
    c.gpr[0] = code.into();
    branch(c, code.cmp(&0), code == 0, 0x8021_177c, 12)
}

pub(super) fn opening(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = byte(m, c.gpr[29])?;
    c.gpr[0] = state;
    branch(c, state.cmp(&3), state != 3, 0x8021_17fc, 12)
}

pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = c.gpr[30] & 255;
    let offset = index * STRIDE;
    m.ram(POOL + offset + 10, 1)?;
    m.ram(POOL + 0x340, 4)?;
    put(m, c.gpr[29], 4)?;
    m.write_u8(POOL + offset + 10, 1).unwrap();
    // A mirrored state write can change the callback itself.
    let callback = word(m, POOL + 0x340).unwrap();
    c.gpr[3..7].copy_from_slice(&[index, 0, 0, 0]);
    c.gpr[0] = offset;
    c.gpr[12] = callback;
    c.ctr = callback;
    call(c, callback & !3, c.pc + 60)
}
