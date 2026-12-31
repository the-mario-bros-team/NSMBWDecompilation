//! L2CAP channel state transitions and callback routing.
use super::*;

pub(super) fn dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = word(m, c.gpr[3].wrapping_add(4))?;
    c.gpr[0] = state;
    branch(c, state.cmp(&8), state > 8, c.lr & !3, 12)
}

pub(super) fn jump<const INDEX: usize, const DEST: usize, const TABLE: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let offset = c.gpr[INDEX] << 2;
    let target = word(m, TABLE.wrapping_add(offset))?;
    c.gpr[0] = offset;
    c.gpr[DEST] = target;
    c.ctr = target;
    Some(target & !3)
}

const NAMES: u32 = 0x8034_a950;

struct ChannelEvent {
    service: u32,
    level: u32,
    close: u32,
    cid: u16,
}

impl ChannelEvent {
    fn load(m: &Mem, p: u32) -> Option<Self> {
        let service = word(m, p.wrapping_add(48))?;
        let level = byte(m, TRACE)?;
        let close = word(m, service.wrapping_add(24))?;
        let cid = half(m, p.wrapping_add(20))?;
        Some(Self {
            service,
            level,
            close,
            cid,
        })
    }

    fn route(self, c: &mut Cpu, target: u32, len: u32) -> Option<u32> {
        c.gpr[6] = BASE;
        c.gpr[7] = self.service;
        c.gpr[0] = self.level;
        branch(c, self.level.cmp(&4), self.level < 4, target, len)
    }
}

pub(super) fn closed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    let service = word(m, p.wrapping_add(48))?;
    let level = byte(m, TRACE)?;
    let close = word(m, service.wrapping_add(24))?;
    let connect = word(m, service.wrapping_add(8))?;
    let cid = half(m, p.wrapping_add(20))?;
    let event = ChannelEvent {
        service,
        level,
        close,
        cid,
    };
    c.gpr[31] = NAMES;
    c.gpr[27] = close;
    c.gpr[28] = p;
    c.gpr[30] = connect;
    c.gpr[29] = cid.into();
    c.gpr[25] = c.gpr[4];
    c.gpr[26] = c.gpr[5];
    event.route(c, 0x8021_32e8, 52)
}

pub(super) fn limit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let event = c.gpr[25];
    branch(c, event.cmp(&30), event > 30, 0x8021_3508, 8)
}

pub(super) fn verify_link(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[28];
    let link = word(m, p.wrapping_add(16))?;
    let field = p.wrapping_add(4);
    let service = p.wrapping_add(48);
    let handle = link.wrapping_add(40);
    // The state and service fields are in one record, but the two
    // referenced halfwords may overlap the state through a RAM mirror.
    let target = word(m, service)?.wrapping_add(2);
    m.ram(handle, 2)?;
    m.ram(target, 2)?;
    store(m, field, 2)?;
    let id = half(m, handle).unwrap();
    let psm = half(m, target).unwrap();
    c.gpr[0] = 2;
    c.gpr[3..8].copy_from_slice(&[link.wrapping_add(42), psm.into(), id.into(), 0, 0x8021_4aa8]);
    call(c, 0x8020_815c, c.pc + 44)
}

pub(super) fn incoming(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(TRACE, 1)?;
    push::<32, 29>(c, m)?;
    let level = byte(m, TRACE).unwrap();
    c.gpr[0] = level;
    c.gpr[6] = BASE;
    c.gpr.copy_within(3..6, 29);
    branch(c, level.cmp(&4), level < 4, 0x8021_36dc, 52)
}

pub(super) fn event<const REG: usize, const MAX: u32, const END: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let n = c.gpr[REG].wrapping_sub(3);
    c.gpr[0] = n;
    branch(c, n.cmp(&MAX), n > MAX, END, 12)
}

pub(super) fn arm<const SLOT: usize, const STATE: u32, const SECONDS: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let p = c.gpr[SLOT];
    store(m, p.wrapping_add(4), STATE)?;
    c.gpr[0] = STATE;
    c.gpr[3..6].copy_from_slice(&[p.wrapping_add(24), 3, SECONDS]);
    call(c, 0x801f_a320, c.pc + 24)
}

pub(super) fn trace<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, TRACE)?;
    c.gpr[3] = BASE;
    c.gpr[0] = level;
    branch(c, level.cmp(&3), level < 3, TARGET, 16)
}

pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[29];
    let service = word(m, p.wrapping_add(48))?;
    let link = word(m, p.wrapping_add(16))?;
    let dest = word(m, service.wrapping_add(4))?;
    let cid = half(m, p.wrapping_add(20))?;
    let psm = half(m, service.wrapping_add(2))?;
    let id = byte(m, p.wrapping_add(54))?;
    c.gpr[3..7].copy_from_slice(&[link.wrapping_add(42), cid.into(), psm.into(), id]);
    c.gpr[12] = dest;
    c.ctr = dest;
    call(c, dest & !3, c.pc + 36)
}

pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let event = ChannelEvent::load(m, c.gpr[3])?;
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = event.close;
    c.gpr[27] = c.gpr[4];
    c.gpr[29] = event.cid.into();
    c.gpr[28] = c.gpr[5];
    event.route(c, 0x8021_3a90, 40)
}

pub(super) fn payload(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[28] as i32;
    branch(c, p.cmp(&0), p == 0, 0x8021_3b10, 8)
}

pub(super) fn reply(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    call(c, 0x8021_6e58, c.pc + 16)
}

pub(super) fn configuring(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let event = ChannelEvent::load(m, c.gpr[3])?;
    c.gpr[31] = NAMES;
    c.gpr[28] = event.close;
    c.gpr[30] = c.gpr[5];
    c.gpr[27] = event.cid.into();
    c.gpr[29] = c.gpr[3];
    c.gpr[26] = c.gpr[4];
    event.route(c, 0x8021_3c6c, 48)
}

pub(super) fn config<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn failed(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[3] & 255;
    c.gpr[0] = status;
    branch(c, status.cmp(&0), status == 0, 0x8021_3d28, 8)
}

pub(super) fn callback<const SLOT: usize, const DATA: usize, const OFFSET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let p = c.gpr[SLOT];
    let service = word(m, p.wrapping_add(48))?;
    let id = half(m, p.wrapping_add(20))?;
    let dest = word(m, service.wrapping_add(OFFSET))?;
    c.gpr[5] = service;
    c.gpr[4] = c.gpr[DATA];
    c.gpr[3] = id.into();
    c.gpr[12] = dest;
    c.ctr = dest;
    call(c, dest & !3, c.pc + 24)
}

pub(super) fn mark<const BIT: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[29].wrapping_add(52);
    let bits = byte(m, p)? | BIT;
    put(m, p, bits)?;
    let other = bits & (3 ^ BIT);
    c.gpr[0] = other;
    c.gpr[3] = bits;
    branch(c, other.cmp(&0), other == 0, TARGET, 20)
}

pub(super) fn stop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[29];
    store(m, p.wrapping_add(4), 6)?;
    c.gpr[0] = 6;
    c.gpr[3] = p.wrapping_add(24);
    call(c, 0x801f_a390, c.pc + 16)
}

pub(super) fn flush(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = 0;
    call(c, 0x8021_4578, c.pc + 12)
}

pub(super) fn restart(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(24);
    c.gpr[4] = 3;
    c.gpr[5] = 30;
    call(c, 0x801f_a320, c.pc + 16)
}

pub(super) fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let event = ChannelEvent::load(m, c.gpr[3])?;
    c.gpr[30] = NAMES;
    c.gpr[29] = event.close;
    c.gpr[31] = c.gpr[3];
    c.gpr[28] = event.cid.into();
    c.gpr[26] = c.gpr[4];
    c.gpr[27] = c.gpr[5];
    event.route(c, 0x8021_4034, 48)
}

pub(super) fn forward(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = half(m, c.gpr[31].wrapping_add(20))?;
    m.ram(c.gpr[27], 2)?;
    m.write_u16(c.gpr[27], id).unwrap();
    c.gpr[0] = id.into();
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = c.gpr[27];
    call(c, 0x8021_4578, c.pc + 20)
}
