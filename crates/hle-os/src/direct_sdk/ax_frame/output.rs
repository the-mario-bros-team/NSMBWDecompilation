//! AX output timing, ring routes and interrupt boundaries. Preserve the
//! order of timestamp writes and fetch fresh cursors after nested calls.
use super::{call, compare, restore_frame, save, sda, store, word, Cpu, Mem, FRAME_CALLBACK, TIME};
use guest_cpu::XER_CA;

const MODE: u32 = 0x50f8;
const STATE: u32 = 0x50d8;
const DMA: u32 = 0x50d0;
const WRITE: u32 = 0x5100;
const READ: u32 = 0x5104;
const MAIL: u32 = 0x801d_5720;
const OUTPUT: u32 = 0x801a_1940;

pub(super) fn enter_output(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save::<3>(c, m, 48)?;
    c.gpr[31] = 0x8037_bfa0;
    call(c, TIME, 36)
}

pub(super) fn start_time(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    m.ram(base, 8)?;
    m.write_u32(base, c.gpr[3]).unwrap();
    m.write_u32(base + 4, c.gpr[4]).unwrap();
    c.gpr[5] = base;
    call(c, 0x8019_f1a0, 16)
}

pub(super) fn budget(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, sda(c, MODE))?;
    let words = c.gpr[3] >> 2;
    let left = 96u32.wrapping_sub(words);
    c.xer = (c.xer & !XER_CA) | if words <= 96 { XER_CA } else { 0 };
    c.gpr[0] = mode;
    c.gpr[3] = left;
    c.gpr[30] = left.wrapping_mul(3797);
    compare(c, mode.cmp(&1));
    Some(if mode == 1 { 0x801a_198c } else { 0x801a_1998 })
}

pub(super) fn set_budget(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x5f50;
    call(c, 0x801a_2b10, 8)
}

pub(super) fn send_header(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = c.gpr[3];
    c.gpr[4] = 0xbabe_0000;
    c.gpr[3] = 0xbabe_0080;
    call(c, MAIL, 16)
}

pub(super) fn poll(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] as i32;
    compare(c, value.cmp(&0));
    Some(if value == 0 { c.pc + 8 } else { c.pc - 4 })
}

pub(super) fn send_buffer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, MAIL, 8)
}

// After the initial sample, the low word is always stored first.
fn stamp(c: &Cpu, m: &mut Mem, base: u32, offset: u32) -> Option<()> {
    let addr = base.wrapping_add(offset);
    m.ram(addr, 8)?;
    m.write_u32(addr + 4, c.gpr[4]).unwrap();
    m.write_u32(addr, c.gpr[3]).unwrap();
    Some(())
}

pub(super) fn stamp_and_call<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    stamp(c, m, c.gpr[31], OFFSET)?;
    c.gpr[29] = c.gpr[31];
    call(c, TARGET, 16)
}

pub(super) fn after_aux(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    stamp(c, m, c.gpr[29], 16)?;
    call(c, TIME, 12)
}

pub(super) fn check_frame_callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, sda(c, FRAME_CALLBACK))?;
    stamp(c, m, c.gpr[29], 24)?;
    c.gpr[12] = target;
    compare(c, (target as i32).cmp(&0));
    Some(if target == 0 {
        0x801a_1a1c
    } else {
        0x801a_1a14
    })
}

pub(super) fn invoke_frame(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, 8)
}

struct Routes {
    buffers: [u32; 4],
    next: u32,
    size: u32,
}

impl Routes {
    fn capture(c: &Cpu, m: &Mem) -> Option<Self> {
        let index = word(m, sda(c, WRITE))?;
        let size = word(m, sda(c, 0x50fc))?;
        let base = c.gpr[31].wrapping_add(64).wrapping_add(index << 1);
        Some(Self {
            buffers: std::array::from_fn(|i| base.wrapping_add(i as u32 * 0x168)),
            next: index.wrapping_add(18),
            size,
        })
    }
}

pub(super) fn routes(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let routes = Routes::capture(c, m)?;
    let out = c.gpr[1].wrapping_add(8);
    m.ram(out, 16)?;
    stamp(c, m, c.gpr[31], 32)?;
    for (i, addr) in routes.buffers.iter().enumerate() {
        m.write_u32(out + 4 * i as u32, *addr).unwrap();
    }
    c.gpr[8] = c.gpr[31];
    c.gpr[7] = routes.next;
    c.gpr[6] = routes.buffers[0];
    c.gpr[5] = routes.buffers[1];
    c.gpr[4] = routes.buffers[2];
    c.gpr[0] = routes.buffers[3];
    let order = (routes.next as i32).cmp(&(routes.size as i32));
    compare(c, order);
    Some(if order.is_lt() {
        0x801a_1a6c
    } else {
        0x801a_1a68
    })
}

pub(super) fn cursors<const WRAP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let read = word(m, sda(c, READ))?;
    let write = word(m, sda(c, WRITE))?;
    if WRAP {
        c.gpr[7] = 0;
    }
    c.gpr[3] = write;
    c.gpr[4] = read;
    let order = (read as i32).cmp(&(write as i32));
    compare(c, order);
    Some(if order.is_lt() {
        0x801a_1a8c
    } else {
        0x801a_1a7c
    })
}

pub(super) fn overrun(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let end = c.gpr[3].wrapping_add(18);
    c.gpr[0] = end;
    let order = (c.gpr[4] as i32).cmp(&(end as i32));
    compare(c, order);
    Some(if order.is_lt() {
        0x801a_1a88
    } else {
        0x801a_1a8c
    })
}

pub(super) fn mix<const MOVE_READ: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let read = sda(c, READ);
    let write = sda(c, WRITE);
    let dma = sda(c, DMA);
    m.ram(write, 4)?;
    m.ram(dma, 4)?;
    if MOVE_READ {
        store(m, read, c.gpr[7])?;
    }
    let offset = word(m, dma).unwrap().wrapping_mul(0x180);
    m.write_u32(write, c.gpr[7]).unwrap();
    c.gpr[0] = offset;
    c.gpr[29] = c.gpr[31].wrapping_add(0x8e0);
    c.gpr[3] = c.gpr[31].wrapping_add(0x5e0);
    c.gpr[4] = c.gpr[29].wrapping_add(offset);
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    call(c, 0x801a_0e90, if MOVE_READ { 36 } else { 32 })
}

pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, sda(c, MODE))?;
    let addr = sda(c, DMA);
    let old = word(m, addr)?;
    let next = old.wrapping_add(1);
    m.write_u32(addr, next).unwrap();
    c.gpr[0] = next;
    c.gpr[3] = old;
    compare(c, mode.cmp(&1));
    Some(if mode == 1 { 0x801a_1ac4 } else { 0x801a_1ae8 })
}

pub(super) fn program_dma(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = sda(c, DMA);
    let index = word(m, addr)? & 1;
    m.write_u32(addr, index).unwrap();
    c.gpr[0] = index * 0x180;
    c.gpr[3] = c.gpr[29].wrapping_add(c.gpr[0]);
    c.gpr[4] = 0x180;
    call(c, 0x8019_f100, 32)
}

pub(super) fn counter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[29].wrapping_add(48), c.gpr[3])?;
    call(c, 0x801a_3370, 8)
}

pub(super) fn check_trace(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3];
    compare(c, (ptr as i32).cmp(&0));
    Some(if ptr == 0 { 0x801a_1b80 } else { 0x801a_1b2c })
}

pub(super) fn leave_output(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let result = c.gpr[30];
    let next = restore_frame::<3>(c, m, 48)?;
    c.gpr[3] = result;
    Some(next)
}

pub(super) fn interrupt<const RESUME: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = sda(c, if RESUME { STATE } else { 0x50e4 });
    m.ram(slot, 4)?;
    save::<0>(c, m, 16)?;
    let value = word(m, slot).unwrap();
    c.gpr[0] = value;
    if RESUME {
        compare(c, value.cmp(&2));
        Some(if value == 2 { 0x801a_1c78 } else { 0x801a_1c9c })
    } else {
        compare(c, (value as i32).cmp(&1));
        Some(if value == 1 { 0x801a_1c40 } else { 0x801a_1bb8 })
    }
}

pub(super) fn state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = word(m, sda(c, STATE))?;
    c.gpr[0] = state;
    compare(c, state.cmp(&1));
    Some(if state == 1 { 0x801a_1bc4 } else { 0x801a_1bd4 })
}

pub(super) fn dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, STATE), 0)?;
    c.gpr[0] = 0;
    call(c, OUTPUT, 12)
}

pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, sda(c, MODE))?;
    c.gpr[0] = mode;
    compare(c, mode.cmp(&1));
    Some(if mode == 1 { 0x801a_1bf4 } else { 0x801a_1c40 })
}

pub(super) fn return_interrupt<const RESUME: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if RESUME {
        m.ram(c.gpr[1].wrapping_add(16), 8)?;
        store(m, sda(c, STATE), 1)?;
    }
    restore_frame::<0>(c, m, 16)
}

pub(super) fn initialized(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, 0x50e0), 1)?;
    c.gpr[0] = 1;
    Some(c.lr & !3)
}

#[test]
fn route_snapshot_preserves_wrapped_addresses_after_ram_is_dropped() {
    let captured = {
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        let mut c = Cpu::new();
        c.gpr[13] = 0x8002_0000;
        c.gpr[31] = u32::MAX - 63;
        m.write_u32(sda(&c, WRITE), u32::MAX).unwrap();
        m.write_u32(sda(&c, 0x50fc), 180).unwrap();
        Routes::capture(&c, &m).unwrap()
    };
    assert_eq!(captured.buffers, [0xffff_fffe, 0x166, 0x2ce, 0x436]);
    assert_eq!((captured.next, captured.size), (17, 180));
}
