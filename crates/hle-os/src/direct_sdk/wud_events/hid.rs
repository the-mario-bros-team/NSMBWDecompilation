//! Host events, connection handles and queue reports.
use super::*;

pub(super) fn update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x4b1c);
    m.ram(addr, 1)?;
    push::<16, 32>(c, m)?;
    let pending = byte(m, addr).unwrap();
    c.gpr[0] = pending;
    branch(c, pending.cmp(&0), pending == 0, 0x801f_63ec, 24)
}
pub(super) fn write_count<const TABLE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = (c.gpr[3] & 255) * 2;
    m.ram(TABLE + offset, 2)?;
    m.write_u16(TABLE + offset, c.gpr[4] as u16).unwrap();
    c.gpr[5] = TABLE;
    c.gpr[0] = offset;
    Some(c.lr & !3)
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[31] = 0x8034_7160;
    c.gpr[30] = STATE;
    c.gpr[29] = c.gpr[4];
    let kind = c.gpr[3];
    branch(c, kind.cmp(&15), kind > 15, 0x801f_69e0, 56)
}
pub(super) fn enabled(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[30].wrapping_add(0x740);
    let flags = word(m, addr)? | 1;
    store(m, addr, flags)?;
    c.gpr[0] = flags;
    Some(0x801f_69e0)
}
struct Connection {
    address: Address,
    handle: u32,
}
pub(super) fn opening(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let event = Connection {
        handle: byte(m, c.gpr[29].wrapping_add(7))?,
        address: Address::read(m, c.gpr[29])?,
    };
    c.gpr[4] = event.handle;
    event.address.publish(c, 5);
    trace(c, c.gpr[31].wrapping_add(60), 36)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = byte(m, c.gpr[29].wrapping_add(6))?;
    c.gpr[4] = status;
    branch(c, status.cmp(&0), status != 0, 0x801f_6674, 12)
}
pub(super) fn compare(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = c.gpr[3];
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = 6;
    c.gpr[3] = c.gpr[3].wrapping_add(64);
    call(c, 0x802d_f098, c.pc + 20)
}
pub(super) fn state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = byte(m, c.gpr[3].wrapping_add(89))?;
    c.gpr[28] = c.gpr[3];
    c.gpr[0] = state;
    branch(c, state.cmp(&12), state == 12, 0x801f_6580, 16)
}
pub(super) fn connect(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[28].wrapping_add(89);
    let source = c.gpr[29].wrapping_add(7);
    let handle = c.gpr[28].wrapping_add(86);
    let count = c.gpr[30].wrapping_add(0x6e4);
    for addr in [state, source, handle, count] {
        m.ram(addr, 1)?;
    }
    m.write_u8(state, 8).unwrap();
    let id = byte(m, source).unwrap();
    m.write_u8(handle, id as u8).unwrap();
    let old = byte(m, count).unwrap();
    m.write_u8(count, (old + 1) as u8).unwrap();
    c.gpr[0] = old + 1;
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = old;
    call(c, LOOKUP, c.pc + 36)
}
pub(super) fn associate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = byte(m, c.gpr[29].wrapping_add(7))?;
    c.gpr[4] = c.gpr[28].wrapping_add(64);
    call(c, 0x801f_6400, c.pc + 12)
}
pub(super) fn reset<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = byte(m, c.gpr[29].wrapping_add(7))?;
    c.gpr[4] = 0;
    call(c, TARGET, c.pc + 12)
}
pub(super) fn category(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = byte(m, c.gpr[28].wrapping_add(91))?;
    c.gpr[0] = kind;
    branch(c, kind.cmp(&3), kind == 3, 0x801f_6604, 12)
}
pub(super) fn standard(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[0];
    branch(c, kind.cmp(&1), kind != 1, 0x801f_6610, 8)
}
pub(super) fn interval(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28].wrapping_add(64);
    c.gpr[4] = 8;
    call(c, 0x801f_35c0, c.pc + 12)
}
pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[30].wrapping_add(0x6f0))?;
    c.gpr[12] = target;
    branch(c, (target as i32).cmp(&0), target == 0, 0x801f_69e0, 12)
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = 1;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 16)
}
pub(super) fn closing(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[29];
    m.ram(addr, 8)?;
    let last = byte(m, addr + 5)?;
    store(m, c.gpr[1].wrapping_add(8), last)?;
    c.gpr[0] = last;
    c.gpr[4] = byte(m, addr + 6).unwrap();
    c.gpr[5] = byte(m, addr + 7).unwrap();
    for i in 0..5 {
        c.gpr[6 + i] = byte(m, addr + i as u32).unwrap();
    }
    trace(c, c.gpr[31].wrapping_add(0xe4), 44)
}
pub(super) fn bind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = byte(m, c.gpr[29].wrapping_add(7))?;
    put(m, c.gpr[3].wrapping_add(86), id)?;
    c.gpr[0] = id;
    c.gpr[4] = c.gpr[3].wrapping_add(64);
    c.gpr[3] = id;
    call(c, 0x801f_6400, c.pc + 20)
}

pub(super) fn limits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[4];
    let dst = c.gpr[30].wrapping_add(0x744);
    let count = c.gpr[30].wrapping_add(0x6e5);
    m.ram(src, 6)?;
    m.ram(dst, 4)?;
    m.ram(count, 1)?;
    // Preserve interleaving when a report lives in the controller table.
    let first = half(m, src).unwrap();
    m.write_u16(dst, first).unwrap();
    let active = byte(m, count).unwrap();
    let second = half(m, src + 2).unwrap();
    m.write_u16(dst + 2, second).unwrap();
    let reported = u32::from(half(m, src + 4).unwrap());
    c.gpr[0] = reported;
    c.gpr[3] = active;
    branch(
        c,
        active.cmp(&reported),
        active >= reported,
        0x801f_6920,
        32,
    )
}
pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[29];
    c.gpr[28] = 0;
    Some(0x801f_6954)
}
pub(super) fn handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = byte(m, c.gpr[30].wrapping_add(6))?;
    c.gpr[3] = id;
    branch(c, id.cmp(&16), id >= 16, 0x801f_694c, 12)
}
pub(super) fn queued(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = half(m, c.gpr[30].wrapping_add(8))?.into();
    call(c, 0x801f_6440, c.pc + 8)
}
struct Outstanding {
    handle: u32,
    count: u16,
}
pub(super) fn outstanding(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let report = Outstanding {
        handle: byte(m, c.gpr[30].wrapping_add(6))?,
        count: half(m, c.gpr[30].wrapping_add(10))?,
    };
    c.gpr[3] = report.handle;
    c.gpr[4] = report.count.into();
    call(c, 0x801f_6460, c.pc + 12)
}
pub(super) fn cursor<const ADVANCE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = u32::from(half(m, c.gpr[29].wrapping_add(4))?);
    if ADVANCE {
        c.gpr[30] = c.gpr[30].wrapping_add(6);
        c.gpr[28] = c.gpr[28].wrapping_add(1);
    }
    c.gpr[0] = count;
    let index = c.gpr[28] as i32;
    branch(
        c,
        index.cmp(&(count as i32)),
        index < (count as i32),
        0x801f_692c,
        if ADVANCE { 20 } else { 12 },
    )
}
pub(super) fn protocol(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let protocol = c.gpr[8];
    c.gpr[6] = STATE;
    branch(c, protocol.cmp(&3), protocol != 3, 0x801f_6a24, 16)
}
pub(super) fn receive(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[6].wrapping_add(0x6ec))?;
    c.gpr[12] = target;
    branch(c, (target as i32).cmp(&0), target == 0, c.lr & !3, 12)
}
pub(super) fn deliver(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.ctr = c.gpr[12];
    Some(c.ctr & !3)
}
pub(super) fn open(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    trace(c, 0x8034_73d0, 12)
}
pub(super) fn frame(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(112);
    store(m, sp, c.gpr[1])?;
    c.gpr[1] = sp;
    Some(if c.cr & (1 << 25) == 0 {
        0x801f_6a98
    } else {
        c.pc + 8
    })
}
pub(super) fn arguments(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[1].wrapping_add(8);
    m.ram(dst, 32)?;
    for (i, v) in c.gpr[3..11].iter().enumerate() {
        m.write_u32(dst + i as u32 * 4, *v).unwrap();
    }
    c.gpr[1] = c.gpr[1].wrapping_add(112);
    Some(c.lr & !3)
}
