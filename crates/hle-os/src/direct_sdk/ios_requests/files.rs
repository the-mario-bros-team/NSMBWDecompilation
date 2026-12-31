//! IOS open, close and read requests. Keep allocation, caching and submission separate.
use super::*;

fn output(c: &mut Cpu, target: u32, len: u32) -> Option<u32> {
    let (p, carry) = c.gpr[1].overflowing_add(8);
    c.gpr[0] = p;
    c.xer = (c.xer & !guest_cpu::XER_CA) | if carry { guest_cpu::XER_CA } else { 0 };
    branch(c, (p as i32).cmp(&0), p != 0, target, len)
}

pub(super) fn async_args<const READ_FILE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if READ_FILE {
        c.gpr.copy_within(3..7, 26);
        c.gpr[31] = c.gpr[7];
    } else {
        c.gpr.copy_within(3..6, 27);
        c.gpr[31] = c.gpr[6];
    }
    c.gpr[30] = 0;
    if READ_FILE {
        output(c, 0x8022_4f4c, 32)
    } else {
        output(c, 0x8022_4b88, 28)
    }
}

pub(super) fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[30] = 0;
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    output(c, 0x8022_4ca8, 48)
}

pub(super) fn close<const ASYNC: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if ASYNC {
        push::<32, 28>(c, m)?;
        c.gpr[31] = 0;
        c.gpr.copy_within(3..6, 28);
        output(c, 0x8022_4ddc, 52)
    } else {
        push::<32, 30>(c, m)?;
        c.gpr[31] = 0;
        c.gpr[30] = c.gpr[3];
        output(c, 0x8022_4e8c, 36)
    }
}

pub(super) fn allocate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x5d14))?;
    c.gpr[4] = 64;
    c.gpr[5] = 32;
    call(c, 0x8022_60b0, c.pc + 16)
}

pub(super) fn allocated<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    store(m, c.gpr[1].wrapping_add(8), p)?;
    branch(c, (p as i32).cmp(&0), p != 0, TARGET, 12)
}

struct Request {
    command: u32,
    descriptor: u32,
    callback: u32,
    argument: u32,
}

// Reload the stack pointer after each individual callback store. Simulate
// overlapping bytes first so a bad second destination leaves no partial request.
fn reload(m: &Mem, src: u32, bytes: &mut [u8; 4], dst: u32, value: u32) -> Option<u32> {
    let input = m.ram(src, 4)?;
    for (i, b) in m.ram(dst, 4)?.iter().enumerate() {
        if let Some(j) = input.iter().position(|v| std::ptr::eq(v, b)) {
            bytes[j] = value.to_be_bytes()[i];
        }
    }
    Some(u32::from_be_bytes(*bytes))
}

pub(super) fn init<const CMD: u32, const ASYNC: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let p = c.gpr[3];
    let out = c.gpr[1].wrapping_add(8);
    let request = Request {
        command: CMD,
        descriptor: match CMD {
            1 => 0,
            2 if ASYNC => c.gpr[28],
            2 => c.gpr[30],
            _ => c.gpr[26],
        },
        callback: if ASYNC { c.gpr[29] } else { 0 },
        argument: if !ASYNC {
            0
        } else if CMD == 2 {
            c.gpr[30]
        } else {
            c.gpr[31]
        },
    };
    m.ram(p, 36)?;
    let mut bytes = word(m, out)?.to_be_bytes();
    let first = reload(m, out, &mut bytes, p + 32, request.callback)?;
    let arg = first.wrapping_add(36);
    let second = reload(m, out, &mut bytes, arg, request.argument)?;
    let flags = second.wrapping_add(40);
    m.ram(flags, 4)?;
    m.write_u32(p + 32, request.callback).unwrap();
    m.write_u32(arg, request.argument).unwrap();
    m.write_u32(flags, 0).unwrap();
    m.write_u32(p, request.command).unwrap();
    m.write_u32(p + 8, request.descriptor).unwrap();
    c.gpr[5] = 0;
    c.gpr[0] = CMD;
    c.gpr[4] = second;
    let code = c.gpr[if CMD == 2 { 31 } else { 30 }] as i32;
    branch(c, code.cmp(&0), code != 0, TARGET, 44)
}

pub(super) fn request<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[31] = p;
    c.gpr[30] = 0;
    branch(c, (p as i32).cmp(&0), p != 0, TARGET, 16)
}

pub(super) fn path<const SRC: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC];
    c.gpr[4] = 64;
    Some(c.pc + 20)
}

pub(super) fn flush<const SRC: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3].wrapping_sub(c.gpr[SRC]).wrapping_add(1);
    c.gpr[3] = c.gpr[SRC];
    call(c, 0x801a_c470, c.pc + 16)
}

pub(super) fn args<const SRC: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[31].wrapping_add(12);
    m.ram(dst, 8)?;
    if SRC != 0 {
        c.gpr[0] = c.gpr[SRC] ^ 0x8000_0000;
    }
    m.write_u32(dst, c.gpr[0]).unwrap();
    m.write_u32(dst + 4, c.gpr[if SRC == 28 { 29 } else { 28 }])
        .unwrap();
    let status = c.gpr[30] as i32;
    branch(
        c,
        status.cmp(&0),
        status != 0,
        TARGET,
        if SRC == 0 { 16 } else { 20 },
    )
}

pub(super) fn submit<const ASYNC: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[4] = if ASYNC { c.gpr[29] } else { 0 };
    call(c, 0x8022_4910, c.pc + 12)
}

pub(super) fn done<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[3];
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, TARGET, c.pc + 16)
}

pub(super) fn invalidate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[28];
    call(c, INVALIDATE, c.pc + 12)
}

pub(super) fn null(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[27] as i32;
    branch(c, p.cmp(&0), p == 0, 0x8022_4fd0, 8)
}

pub(super) fn address(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[27] ^ 0x8000_0000;
    Some(0x8022_4fd4)
}
