//! Synthetic ring state, with optional full comparisons on recorded code.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const STACK: u32 = 0x8002_0800;
const RING: u32 = 0x9003_0100;
const RECORD: u32 = 0x8004_0100;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;
const SDA: u32 = 0x8006_8000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK, RING, RECORD, CONTEXTS, SDA - BUSY, SDA - HANDLE] {
        m.mark_code(addr - 128, 512).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let v = [
        0,
        1,
        2,
        3,
        4,
        31,
        32,
        127,
        128,
        255,
        MAGIC,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        seed,
        seed & !31,
    ][i as usize % 16];
    let sp = STACK + n;
    let ctx = RECORD + n;
    let base = RING + n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 11;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[0] = n;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = ctx;
    c.gpr[6] = ctx;
    c.gpr[7] = ctx;
    c.gpr[8] = ctx;
    c.gpr[9] = v;
    c.gpr[11] = v;
    c.gpr[13] = SDA;
    c.gpr[30] = v;
    c.gpr[31] = ctx;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cr = seed;
    c.xer = !seed;
    for addr in [sp, ctx, base, CONTEXTS, SDA - BUSY] {
        for j in (0..128).step_by(4) {
            m.write_u32(addr + j, seed ^ j).unwrap();
        }
    }
    m.write_u32(SDA - HANDLE, seed).unwrap();
    m.write_u32(SDA - COMMANDS, base).unwrap();
    m.write_u32(SDA - COMMAND_INDEX, v).unwrap();
    m.write_u32(SDA - CONTEXT_INDEX, n).unwrap();
    for field in [PENDING, READY, STARTED] {
        m.write_u8(SDA - field, v as u8).unwrap();
    }
    m.write_u8(CONTEXTS + n * 32 + 8, v as u8).unwrap();
    m.write_u32(ctx, v).unwrap();
    m.write_u32(ctx + 12, v).unwrap();
    match pc & 0xffff {
        0x1060 if i >= 32 => c.gpr[4] = (sp | MIRROR) - 16,
        0x10a4 if i >= 32 => c.gpr[4] = (SDA - BUSY) | MIRROR,
        0x10dc if i >= 32 => c.gpr[4] = (SDA - LAST_READ) | MIRROR,
        0x10f0 | 0x10f8 if i >= 32 => c.gpr[31] = (sp | MIRROR) + 12,
        0x2470 if i >= 32 => {
            c.gpr[1] = ((SDA - CONTEXT_INDEX) | MIRROR) + 4;
            c.gpr[31] = n;
        }
        0x2504 | 0x37bc => {
            c.gpr[8] = n;
            if pc & 0xffff == 0x37bc {
                c.gpr[4] = v;
            }
        }
        0x2fcc => {
            c.gpr[9] = ctx;
            c.gpr[10] = n;
        }
        0x2554 | 0x3018 | 0x3020 | 0x37e0 => {
            m.write_u32(SDA - COMMAND_INDEX, n).unwrap();
            c.gpr[4] = v;
            if i >= 32 && pc & 0xffff == 0x3020 {
                // The length store replaces the command base through a mirror.
                m.write_u32(SDA - COMMANDS, ((SDA - COMMANDS) | MIRROR) - 4 - 32 * n)
                    .unwrap();
                c.gpr[4] = base;
            }
        }
        0x3738 if i >= 32 => {
            // Tag replaces the low index byte. The resulting slot stays in RAM.
            m.write_u32(
                SDA - COMMANDS,
                ((SDA - CONTEXT_INDEX) | MIRROR) + 3 - 32 * n,
            )
            .unwrap();
        }
        _ => {}
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
    for i in 0..64 {
        let mut c = example(pc, i, m);
        let mut expected = example(pc, i, oracle);
        assert!(
            step(&mut expected, oracle).is_ok(),
            "oracle {pc:x} case {i}"
        );
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for reg in 0..32 {
            assert_eq!(c.gpr[reg], expected.gpr[reg], "r{reg} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    example(pc, 0, oracle);
    for r in [1, 3, 4, 5, 13, 24, 25, 27, 29, 30, 31] {
        c.gpr[r] = END + 0x40;
    }
    let mut expected = c.clone();
    let result = step(&mut expected, oracle);
    if result.is_ok() {
        // Some blocks still write fixed RAM even with invalid arguments.
        assert_eq!(run(&mut c, m), Some(expected.pc), "fixed RAM {pc:x}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        check(&c, &expected, m, oracle);
        return;
    }
    assert!(matches!(result, Err(Stop::Fault { .. })));
    decline(run, &mut c, m);
    assert!(step(&mut c, m) == result);
    check(&c, &expected, m, oracle);
}

#[test]
fn recorded_completion() {
    recorded(0x801d_1060..0x801d_1120, 7, memory, select, differential);
}
#[test]
fn recorded_initialization() {
    recorded(0x801d_1230..0x801d_14a0, 20, memory, select, differential);
}
#[test]
fn recorded_inquiry() {
    recorded(0x801d_2470..0x801d_25e0, 7, memory, select, differential);
}
#[test]
fn recorded_read() {
    recorded(0x801d_2f20..0x801d_30d0, 10, memory, select, differential);
}
#[test]
fn recorded_cover() {
    recorded(0x801d_36e0..0x801d_3870, 9, memory, select, differential);
}

#[test]
fn initialization_keeps_context_padding() {
    let mut m = memory();
    let mut c = example(0x801d_1364, 0, &mut m);
    for i in 0..4 {
        m.write_u32(CONTEXTS + i * STRIDE + 8, 0xffff_ffff).unwrap();
    }
    assert_eq!(init::contexts(&mut c, &mut m), Some(0x801d_13e4));
    for i in 0..4 {
        let slot = CONTEXTS + i * STRIDE;
        assert_eq!(word(&m, slot + 8), Some(0x00ff_ffff));
        assert_eq!(word(&m, slot + 12), Some(MAGIC));
        assert_eq!(word(&m, slot + 16), Some(i));
    }
    assert_eq!(byte(&m, SDA - READY), Some(1));
}

#[test]
fn read_wraps_both_rings_at_separate_boundaries() {
    let mut m = memory();
    let mut c = example(0x801d_2fe8, 0, &mut m);
    c.gpr[11] = 3;
    c.gpr[4] = 0x200;
    c.gpr[5] = 0x1800;
    m.write_u32(SDA - CONTEXT_INDEX, 4).unwrap();
    m.write_u32(SDA - COMMAND_INDEX, 3).unwrap();
    assert_eq!(
        command::advance::<true, true>(&mut c, &mut m),
        Some(0x801d_3018)
    );
    assert_eq!(word(&m, SDA - CONTEXT_INDEX), Some(0));
    assert_eq!(word(&m, SDA - COMMAND_INDEX), Some(4));
    assert_eq!(word(&m, SDA - LAST_READ), Some(0x200));
    c.pc = 0x801d_3018;
    assert_eq!(
        command::submit::<READ, true>(&mut c, &mut m),
        Some(0x8022_5500)
    );
    assert_eq!(word(&m, SDA - COMMAND_INDEX), Some(0));
    assert_eq!(byte(&m, RING), Some(READ));
    assert_eq!(word(&m, RING + 4), Some(0x200));
    assert_eq!(word(&m, RING + 8), Some(0x1800));
    assert_eq!(
        (c.gpr[5], c.gpr[10], c.lr),
        (RING, CONTEXTS + 96, 0x801d_308c)
    );
}

#[test]
fn command_length_redirects_offset_through_mirror() {
    let mut m = memory();
    let mut c = example(0x801d_3020, 0, &mut m);
    m.write_u32(SDA - COMMANDS, (SDA - COMMANDS - 4) | MIRROR)
        .unwrap();
    c.gpr[4] = RING;
    c.gpr[5] = 491;
    assert_eq!(
        command::submit::<READ, false>(&mut c, &mut m),
        Some(0x8022_5500)
    );
    assert_eq!(word(&m, RING + 8), Some(491));
    assert_eq!(c.gpr[5], RING);
}

#[test]
fn late_fault_precedes_any_ring_store() {
    let mut m = memory();
    let mut c = example(0x801d_3018, 0, &mut m);
    m.write_u32(SDA - COMMAND_INDEX, 4).unwrap();
    m.write_u32(SDA - COMMANDS, END - 8).unwrap();
    decline(command::submit::<READ, true>, &mut c, &mut m);
    assert_eq!(word(&m, SDA - COMMAND_INDEX), Some(4));
    m.write_u32(SDA - COMMANDS, (SDA - COMMANDS - 4) | MIRROR)
        .unwrap();
    c.gpr[4] = 0xcc00_0000;
    decline(command::submit::<READ, true>, &mut c, &mut m);
}

#[test]
fn occupied_or_corrupt_context_preserves_error_paths() {
    let mut m = memory();
    let mut c = example(0x801d_2f58, 0, &mut m);
    m.write_u8(CONTEXTS + 8, 2).unwrap();
    assert_eq!(command::read_context(&mut c, &mut m), Some(0x801d_2f8c));
    m.write_u8(CONTEXTS + 8, 0).unwrap();
    assert_eq!(command::read_context(&mut c, &mut m), Some(0x801d_2fac));
    c.pc = 0x801d_2fac;
    m.write_u32(CONTEXTS + 12, MAGIC ^ 1).unwrap();
    assert_eq!(magic::<8, 7>(&mut c, &mut m), Some(0x801d_2fbc));
    m.write_u32(CONTEXTS + 12, MAGIC).unwrap();
    assert_eq!(magic::<8, 7>(&mut c, &mut m), Some(0x801d_2fcc));
}

#[test]
fn callback_reloads_after_clear_and_releases_after_return() {
    let mut m = memory();
    let mut c = example(0x801d_10dc, 0, &mut m);
    m.write_u32(RECORD, RING + 3).unwrap();
    m.write_u8(RECORD + 8, 1).unwrap();
    m.write_u8(SDA - CALLBACK, 1).unwrap();
    assert_eq!(completion::invoke(&mut c, &mut m), Some(RING));
    assert_eq!((c.ctr, c.lr), (RING + 3, 0x801d_10f0));
    assert_eq!(byte(&m, RECORD + 8), Some(1));
    c.pc = c.lr;
    m.write_u32(STACK + 20, STACK + 7).unwrap();
    assert_eq!(completion::release::<true>(&mut c, &mut m), Some(STACK + 4));
    assert_eq!(byte(&m, RECORD + 8), Some(0));
    assert_eq!(byte(&m, SDA - CALLBACK), Some(0));
}

#[test]
fn invalid_context_and_stack_decline_without_publication() {
    let mut m = memory();
    let mut c = example(0x801d_2470, 0, &mut m);
    m.write_u32(SDA - CONTEXT_INDEX, (END - CONTEXTS) / STRIDE)
        .unwrap();
    decline(command::inquiry, &mut c, &mut m);
    c.pc = 0x801d_10f0;
    c.gpr[1] = END - 16;
    decline(completion::release::<true>, &mut c, &mut m);
}
