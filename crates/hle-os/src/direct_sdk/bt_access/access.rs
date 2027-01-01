//! Service lookup and access callbacks for L2CAP and multiplexed channels.
use super::*;
use records::service::{self, TABLE};

pub(super) fn lookup<const MX: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if MX {
        c.gpr.copy_within(3..10, 24);
    } else {
        c.gpr[31] = NAMES;
        c.gpr.copy_within(3..8, 24);
    }
    call(c, FIND, c.pc + 32)
}
pub(super) fn found<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[REG] = p;
    branch(c, (p as i32).cmp(&0), p != 0, TARGET, 12)
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(TABLE + 14, 1)?;
    records::set_handle(m, c.gpr[30], c.gpr[26] as u16)?;
    let bit = service::flags(m, TABLE).unwrap() & 128;
    c.gpr[3] = 0;
    c.gpr[4] = TABLE;
    c.ctr = 4;
    test(c, bit, false, 0x8020_8238, 40)
}
pub(super) fn port<const REG: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let port = service::port(m, c.gpr[REG])?;
    let want = c.gpr[25];
    c.gpr[0] = port;
    branch(c, port.cmp(&want), port != want, TARGET, 12)
}
pub(super) fn advance<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let next = c.gpr[REG].wrapping_add(service::STRIDE);
    let active = service::flags(m, next)? & 128;
    c.gpr[REG] = next;
    test(c, active, false, TARGET, 16)
}
pub(super) fn bind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let service = c.gpr[4];
    let flags = service.wrapping_add(14);
    m.ram(flags, 1)?;
    m.ram(TABLE + 14, 1)?;
    records::bind(m, c.gpr[30], service)?;
    c.gpr[29] = service::flags(m, service).unwrap();
    let active = service::flags(m, TABLE).unwrap() & 128;
    c.gpr[3] = BTM;
    c.gpr[7] = TABLE;
    c.gpr[6] = 0;
    c.gpr[5] = 0;
    c.ctr = 6;
    test(c, active, false, 0x8020_83b4, 48)
}
pub(super) fn occupied(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = service::flags(m, c.gpr[7])? & 128;
    test(c, active, false, 0x8020_83b4, 12)
}
pub(super) fn different<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let candidate = service::port(m, c.gpr[7])?;
    let original = service::port(m, c.gpr[4])?;
    c.gpr[3] = candidate;
    c.gpr[0] = original;
    branch(
        c,
        candidate.cmp(&original),
        candidate != original,
        TARGET,
        16,
    )
}
pub(super) fn compare_slot<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (original, candidate) = (c.gpr[4], c.gpr[7]);
    branch(
        c,
        original.cmp(&candidate),
        original != candidate,
        TARGET,
        8,
    )
}
pub(super) fn seen<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[6] = 1;
    Some(TARGET)
}
pub(super) fn next_group(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[5].wrapping_add(3);
    c.gpr[7] = c.gpr[7].wrapping_add(service::STRIDE);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x8020_837c } else { c.pc + 12 })
}
pub(super) fn missing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = 0;
    compare(c, std::cmp::Ordering::Equal);
    Some(0x8020_84d0)
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[12] = c.gpr[28];
    c.gpr[3] = c.gpr[24];
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.ctr = c.gpr[28];
    call(c, c.ctr & !3, c.pc + 24)
}
pub(super) fn done(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x8020_85a8)
}

pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30];
    m.ram(p, 0x82)?;
    m.ram(LEVEL, 1)?;
    let req = records::Request {
        callback: c.gpr[28],
        context: 0,
        required: c.gpr[29] as u8,
        origin: c.gpr[27] as u8,
    };
    records::request::<false>(m, p, req)?;
    let v = byte(m, LEVEL).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = BTM;
    branch(c, v.cmp(&4), v < 4, 0x8020_851c, 40)
}
pub(super) fn flags(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    test(c, c.gpr[29] & 1, false, 0x8020_8568, 8)
}
pub(super) fn status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[5] = v;
    c.gpr[25] = c.gpr[3];
    branch(c, v.cmp(&1), v == 1, 0x8020_85a4, 16)
}
pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let context = records::context(m, c.gpr[30])?;
    c.gpr[12] = c.gpr[28];
    c.gpr[3] = c.gpr[24];
    c.gpr[4] = context;
    c.ctr = c.gpr[28];
    call(c, c.ctr & !3, c.pc + 20)
}
pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    records::clear(m, c.gpr[30])?;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[25];
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb4, c.pc + 20)
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = service::flags(m, TABLE)? & 128;
    c.gpr[3] = BTM;
    c.gpr[4] = 0;
    c.gpr[5] = TABLE;
    c.ctr = 8;
    test(c, flag, false, 0x8020_86a0, 36)
}
pub(super) fn identity<const OFF: u32, const REG: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = match OFF {
        0 => service::protocol(m, c.gpr[5])?,
        8 => service::incoming(m, c.gpr[5])?,
        _ => return None,
    };
    let want = c.gpr[REG];
    c.gpr[0] = v;
    branch(c, v.cmp(&want), v != want, 0x8020_86f4, 12)
}
pub(super) fn link(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    let service = c.gpr[5];
    let flags = service.wrapping_add(14);
    m.ram(p, 0x82)?;
    m.ram(flags, 1)?;
    // The service pointer store can change the flags in a mirrored record.
    records::bind(m, p, service).unwrap();
    let req = records::Request {
        callback: c.gpr[29],
        context: c.gpr[30],
        required: service::flags(m, service).unwrap() as u8,
        origin: c.gpr[26] as u8,
    };
    let v = records::request::<true>(m, p, req).unwrap();
    c.gpr[3] = p;
    c.gpr[0] = v;
    call(c, EXECUTE, c.pc + 44)
}
