//! Packet queues, per-link windows and completion credits.
use super::*;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let packet = c.gpr[5] as i32;
    c.gpr[31] = 0x8034_b188;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = c.gpr[5];
    branch(c, packet.cmp(&0), packet == 0, 0x8021_5020, 24)
}

pub(super) fn queue_limit<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[if FIRST { 3 } else { 29 }];
    let queued = half(m, p.wrapping_add(76))?;
    let limit = half(m, p.wrapping_add(if FIRST { 58 } else { 62 }))?;
    c.gpr[if FIRST { 4 } else { 3 }] = queued.into();
    c.gpr[0] = limit.into();
    let (take, target) = if FIRST {
        (queued < limit, 0x8021_4fd0)
    } else {
        (queued > limit, 0x8021_4ff8)
    };
    branch(c, queued.cmp(&limit), take, target, 16)
}

pub(super) fn enqueue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tag = c.gpr[30].wrapping_add(6);
    m.ram(tag, 2)?;
    m.write_u16(tag, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = c.gpr[30];
    c.gpr[3] = c.gpr[29].wrapping_add(68);
    call(c, 0x801f_7670, c.pc + 20)
}

pub(super) fn power(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(42);
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    call(c, 0x8020_5ebc, c.pc + 12)
}

pub(super) fn context(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = CONTEXT;
    Some(0x8021_50dc)
}

pub(super) fn front(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = word(m, c.gpr[29].wrapping_add(68))?;
    c.gpr[3] = p;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8021_50f4, 12)
}

pub(super) fn dequeue(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(68);
    call(c, 0x801f_78f0, c.pc + 8)
}

pub(super) fn packet(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[30] = p;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8021_50f4, 12)
}

pub(super) fn send(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    call(c, 0x8021_4dfc, c.pc + 12)
}

pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = half(m, CONTEXT + 0x7b8)?;
    c.gpr[3] = CONTEXT;
    c.gpr[26] = 0;
    c.gpr[4] = n.into();
    branch(c, n.cmp(&0), n == 0, 0x8021_5350, 24)
}

pub(super) fn share(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let total = i32::from(half(m, CONTEXT + 2)?);
    let active = byte(m, CONTEXT + 8)?;
    let share = total.checked_div(c.gpr[4] as i32).unwrap_or(0) as u32;
    c.gpr[30] = BASE;
    c.gpr[29] = 0;
    c.gpr[3] = share;
    c.gpr[31] = 3;
    c.gpr[0] = active;
    c.gpr[28] = CONTEXT + 8;
    c.gpr[24] = 0x80000;
    c.gpr[25] = 0x8035_0000;
    c.gpr[23] = 0x51ec_0000;
    c.gpr[27] = share.wrapping_add(1) & 65535;
    branch(c, active.cmp(&0), active == 0, 0x8021_5340, 60)
}

pub(super) fn priority(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[26] as i32;
    branch(c, n.cmp(&0), n == 0, 0x8021_52bc, 8)
}

pub(super) fn window(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[28].wrapping_add(52);
    m.ram(p, 4)?;
    let ceiling = c.gpr[27] as u16;
    m.write_u16(p, ceiling).unwrap();
    m.write_u16(p + 2, ceiling).unwrap();
    Some(0x8021_52d0)
}

struct Thresholds {
    scaled: u16,
    low: u32,
    high: u16,
}

pub(super) fn thresholds(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[28];
    let ceiling = half(m, p.wrapping_add(52))?;
    let dest = p.wrapping_add(58);
    let trace = c.gpr[30].wrapping_add(0x4c40);
    m.ram(dest, 6)?;
    m.ram(trace, 1)?;
    // Keep the live multiplier and threshold register even on a mid-loop entry.
    let factor = c.gpr[23].wrapping_sub(0x7ae1) as i32;
    let high = ((i64::from(factor) * i64::from(ceiling) * 120) >> 32) as i32;
    let scaled = ((high >> 5) + i32::from(high < 0)) as u16;
    let carry = c.gpr[31] >= u32::from(scaled);
    let limits = Thresholds {
        scaled,
        low: if carry {
            0
        } else {
            u32::from(scaled).wrapping_sub(3)
        },
        high: scaled.wrapping_add(2),
    };
    m.write_u16(dest, limits.scaled).unwrap();
    m.write_u16(dest + 2, limits.low as u16).unwrap();
    m.write_u16(dest + 4, limits.high).unwrap();
    let level = byte(m, trace).unwrap();
    c.gpr[0] = level;
    c.gpr[3] = limits.low;
    c.gpr[4] = limits.scaled.into();
    c.xer = (c.xer & !guest_cpu::XER_CA) | if carry { guest_cpu::XER_CA } else { 0 };
    branch(c, level.cmp(&5), level < 5, 0x8021_5340, 76)
}

pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[29].wrapping_add(1);
    c.gpr[29] = index;
    c.gpr[28] = c.gpr[28].wrapping_add(92);
    branch(c, index.cmp(&4), index < 4, 0x8021_529c, 16)
}

pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = byte(m, c.gpr[3])?;
    c.gpr[28] = CONTEXT;
    c.gpr[31] = n;
    c.gpr[29] = c.gpr[3] + 1;
    c.gpr[30] = 0;
    c.gpr[27] = 0;
    Some(0x8021_5428)
}

struct Completion {
    handle: u16,
    amount: u16,
}

pub(super) fn completion(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[29];
    let data = m.ram(p, 4)?;
    let entry = Completion {
        handle: u16::from_le_bytes([data[0], data[1]]),
        amount: u16::from_le_bytes([data[2], data[3]]),
    };
    c.gpr[3] = entry.handle.into();
    c.gpr[0] = entry.amount.into();
    c.gpr[4] = entry.handle.into();
    c.gpr[5] = data[0].into();
    c.gpr[29] = p + 4;
    c.gpr[26] = entry.amount.into();
    call(c, 0x8021_6b34, c.pc + 48)
}

pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3].wrapping_add(52);
    m.ram(p, 4)?;
    let n = half(m, p + 2)?.wrapping_add(c.gpr[26] as u16);
    m.write_u16(p + 2, n).unwrap();
    let max = half(m, p).unwrap();
    c.gpr[0] = n.into();
    c.gpr[4] = max.into();
    branch(c, n.cmp(&max), n <= max, 0x8021_53f0, 28)
}

pub(super) fn outstanding(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let current = u32::from(half(m, c.gpr[3].wrapping_add(56))?);
    let done = c.gpr[26];
    c.gpr[0] = current;
    branch(c, current.cmp(&done), current <= done, 0x8021_5408, 12)
}

pub(super) fn subtract(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3].wrapping_add(56);
    m.ram(p, 2)?;
    let left = c.gpr[0].wrapping_sub(c.gpr[26]);
    m.write_u16(p, left as u16).unwrap();
    c.gpr[0] = left;
    Some(0x8021_540c)
}

pub(super) fn resume<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let total = c.gpr[28].wrapping_add(4);
    m.ram(total, 2)?;
    if CLEAR {
        let load = c.gpr[3].wrapping_add(56);
        m.ram(load, 2)?;
        m.write_u16(load, c.gpr[27] as u16).unwrap();
    }
    let n = u32::from(half(m, total).unwrap()).wrapping_add(c.gpr[26]);
    m.write_u16(total, n as u16).unwrap();
    c.gpr[0] = n;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    call(c, 0x8021_4f04, c.pc + if CLEAR { 28 } else { 24 })
}

pub(super) fn advance<const INC: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if INC {
        c.gpr[30] = c.gpr[30].wrapping_add(1);
    }
    let n = c.gpr[30] & 255;
    let count = c.gpr[31];
    c.gpr[0] = n;
    branch(
        c,
        n.cmp(&count),
        n < count,
        0x8021_5398,
        if INC { 16 } else { 12 },
    )
}

pub(super) fn buffers(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(CONTEXT + 2, 4)?;
    let n = c.gpr[3] as u16;
    m.write_u16(CONTEXT + 2, n).unwrap();
    m.write_u16(CONTEXT + 4, n).unwrap();
    c.gpr[4] = CONTEXT;
    Some(c.lr & !3)
}
