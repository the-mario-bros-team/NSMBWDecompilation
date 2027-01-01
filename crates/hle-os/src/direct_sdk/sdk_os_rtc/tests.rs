//! Differential checks across all 151 OS ROM/SRAM, thread and STM blocks
//! plus standalone fault-retry, aliasing and arithmetic edge-case tests.

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{XER_CA, XER_SO};

const STACK: u32 = 0x8002_1000;
const NODE: u32 = 0x8004_0200;
const CTX: u32 = 0x9001_0200;
const SDA: u32 = 0x8008_0000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for (addr, len) in [
        (0x8000_0000, 0x4000),
        (STACK - 0x1000, 0x4000),
        (0x8004_0000, 0x4000),
        (SDA - 0x7000, 0x8000),
        (0x8038_e500, 0x2000),
        (0x8042_f000, 0x2000),
        (0x9001_0000, 0x4000),
    ] {
        m.mark_code(addr, len).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let vals = [
        0,
        1,
        2,
        3,
        4,
        7,
        8,
        16,
        31,
        32,
        33,
        63,
        0x7fff_ffff,
        0x8000_0000,
        u32::MAX - 2,
        u32::MAX,
    ];
    let v = vals[i as usize % vals.len()];
    let sp = STACK + n;
    let node = NODE + n;
    let ctx = CTX + n;
    let sda = SDA + n;

    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = [0, 1, 2, 3, u32::MAX, seed][i as usize % 6];
    c.cr = !seed;
    c.xer = [0, XER_CA, XER_SO, XER_CA | XER_SO][i as usize % 4];
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = node;
    c.gpr[4] = node;
    c.gpr[5] = v;
    c.gpr[6] = ctx + 0x100 + n;
    c.gpr[7] = v;
    c.gpr[8] = ctx;
    c.gpr[9] = v;
    c.gpr[13] = sda;
    c.gpr[26] = v;
    c.gpr[27] = ctx + 0x400;
    c.gpr[28] = [0, 4, 8, 32, 0x100, 0x200][i as usize % 6];
    c.gpr[29] = node;
    c.gpr[30] = node;
    c.gpr[31] = node;

    for addr in [sp, node, ctx, sda - 0x6180, sda - 0x5000] {
        for off in (0..0x380).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
    }
    m.write_u32(0x8000_00d8, node).unwrap();
    m.write_u32(0x8000_00dc, node).unwrap();
    m.write_u32(0x8000_00e0, if i & 1 == 0 { 0 } else { node })
        .unwrap();
    m.write_u32(0x8000_00e4, node).unwrap();
    m.write_u32(0x8000_3130, seed).unwrap();
    m.write_u32(0x8000_3134, !seed).unwrap();
    m.write_u32(0x8038_e5d0, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(0x8038_e928, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(node, if i & 1 == 0 { 0 } else { ctx }).unwrap();
    m.write_u32(node + 4, if i & 2 == 0 { 0 } else { ctx })
        .unwrap();
    m.write_u16(node + 0x2c8, (i % 5) as u16).unwrap();
    m.write_u32(node + 0x2cc, v).unwrap();
    m.write_u32(node + 0x2d0, v).unwrap();
    m.write_u32(node + 0x2dc, ctx).unwrap();
    m.write_u32(node + 0x2e0, if i & 1 == 0 { 0 } else { ctx })
        .unwrap();
    m.write_u32(node + 0x2e4, if i & 2 == 0 { 0 } else { ctx })
        .unwrap();
    m.write_u32(node + 0x308, ctx).unwrap();
    m.write_u32(sda - 0x6150, 0x801b_4810 + (i % 3) * 4)
        .unwrap();
    for off in [
        0x4f4c, 0x4f50, 0x4f54, 0x4f58, 0x4f5c, 0x4f60, 0x4f64, 0x4f68, 0x4f70, 0x4f78, 0x4f7c,
        0x4f80,
    ] {
        m.write_u32(sda - off, if i & 1 == 0 { 0 } else { v })
            .unwrap();
    }

    match pc {
        0x801b_4348 | 0x801b_4368 | 0x801b_43a0 | 0x801b_43b0 | 0x801b_43d4 | 0x801b_43e8
        | 0x801b_43fc | 0x801b_4e84 | 0x801b_687c | 0x801b_68a4 | 0x801b_68f4 | 0x801b_6b0c => {
            c.gpr[3] = v;
        }
        0x801b_4410 => {
            c.gpr[31] = v;
        }
        0x801b_4500 => {
            c.gpr[4] = if i >= 48 { node | MIRROR } else { node };
            c.gpr[30] = [0, 1, 10, 11, 12, 13, 14, 15][i as usize % 8];
            c.gpr[31] = if i & 1 == 0 {
                u32::from(m.read_u16(node + 0x30 + (c.gpr[30] << 1)).unwrap())
            } else {
                v
            };
        }
        0x801b_483c => {
            c.gpr[30] = if i & 1 == 0 { 0 } else { v };
        }
        0x801b_485c => {
            c.gpr[31] = [0x801b_4810, 0x801b_480c, 0x801b_4814, 0, u32::MAX, seed][i as usize % 6];
        }
        0x801b_490c => {
            c.gpr[29] = 0x8000_0000;
            if i >= 48 {
                c.gpr[13] = (0x8042_fc3c + 0x6150) | MIRROR;
            }
        }
        0x801b_4944 | 0x801b_494c => {
            c.gpr[29] = 0x8000_0000;
            c.gpr[3] = ctx.wrapping_add([0, 4, 8, 64, u32::MAX][i as usize % 5]);
        }
        0x801b_4960 => {
            let delta = [
                -5i32,
                -4,
                -3,
                -2,
                -1,
                0,
                1,
                2,
                3,
                4,
                28,
                32,
                33,
                36,
                i32::MIN,
                i32::MAX,
            ][i as usize % 16] as u32;
            c.gpr[8] = seed;
            c.gpr[3] = seed.wrapping_add(delta);
        }
        0x801b_4984 | 0x801b_4990 | 0x801b_499c => {
            c.gpr[4] = v;
            c.gpr[5] = vals[(i as usize + 3) % vals.len()];
        }
        0x801b_49b0 | 0x801b_49f4 => {
            c.gpr[8] = ctx;
            c.gpr[6] = ctx.wrapping_add(v);
            c.gpr[3] = ctx.wrapping_add(v);
        }
        0x801b_4af4 if i >= 48 => {
            c.gpr[13] = ((sp + 0x24) + 0x4f80) | MIRROR;
        }
        0x801b_4c10 | 0x801b_4c24 => {
            c.gpr[6] = v;
        }
        0x801b_4ca0 => {
            if i >= 48 {
                c.gpr[3] = ((sp - 8) - 0x2c8) | MIRROR;
            }
        }
        0x801b_4ce0 => {
            let prio = i % 32;
            c.gpr[31] = prio;
            let q = 0x8038_ec50 + (prio << 3);
            m.write_u32(q + 4, if i & 1 == 0 { 0 } else { node })
                .unwrap();
            if i >= 48 {
                c.gpr[30] = ((q + 4) - 0x2dc) | MIRROR;
            }
        }
        0x801b_4d10 => {
            if i >= 48 {
                c.gpr[13] = ((ctx + 4) + 0x4f78) | MIRROR;
            }
        }
        0x801b_4e50 | 0x801b_4e70 => {
            c.gpr[4] = v;
            c.gpr[31] = vals[(i as usize + 5) % vals.len()];
        }
        0x801b_5144 | 0x801b_515c => {
            c.gpr[8] = [
                -1i32 as u32,
                0,
                1,
                16,
                31,
                32,
                i32::MIN as u32,
                i32::MAX as u32,
            ][i as usize % 8];
        }
        0x801b_516c => {
            c.gpr[8] = v;
            if i >= 48 {
                c.gpr[6] = (node + 0x2f8) | MIRROR;
            }
        }
        0x801b_51bc if i >= 48 => {
            c.gpr[27] = (node + 0x310) | MIRROR;
            c.gpr[28] = 0;
        }
        0x801b_5364 => {
            c.gpr[5] = ctx;
        }
        0x801b_58e8 => {
            c.gpr[4] = v;
        }
        0x801b_58f0 => {
            let prio = i % 32;
            c.gpr[5] = prio;
            let q = 0x8038_ec50 + (prio << 3);
            m.write_u32(q + 4, if i & 1 == 0 { 0 } else { node })
                .unwrap();
            if i >= 48 {
                c.gpr[29] = ((q + 4) - 0x2dc) | MIRROR;
            }
        }
        0x801b_5920 if i >= 48 => {
            c.gpr[13] = ((ctx + 4) + 0x4f78) | MIRROR;
        }
        0x801b_5cac if i >= 48 => {
            c.gpr[30] = (node + 0x2dc) | MIRROR;
        }
        0x801b_5cd4 | 0x801b_5cec => {
            c.gpr[5] = v;
        }
        0x801b_6620 if i >= 48 => {
            c.gpr[13] = (0x8000_3134 + 0x6148) | MIRROR;
        }
        0x801b_6660 | 0x801b_6750 => {
            c.gpr[31] = if i & 1 == 0 { 0 } else { v };
        }
        0x801b_66f4 => {
            c.gpr[29] = [0x801b_6bd0, 0x801b_6bcc, 0x801b_6bd4, 0, u32::MAX, seed][i as usize % 6];
        }
        0x801b_67e4 => {
            c.gpr[29] = [0x801b_6be0, 0x801b_6bdc, 0x801b_6be4, 0, u32::MAX, seed][i as usize % 6];
        }
        0x801b_6820 if i >= 48 => {
            c.gpr[13] = ((sp - 4) + 0x4f64) | MIRROR;
        }
        0x801b_6914 if i >= 48 => {
            c.gpr[13] = ((sp + 0x14) + 0x4f64) | MIRROR;
        }
        0x801b_6a40 if i >= 48 => {
            c.gpr[13] = ((sp - 4) + 0x4f64) | MIRROR;
        }
        0x801b_6aa0 if i >= 48 => {
            c.gpr[13] = (0x8038_f3c0 + 0x4f60) | MIRROR;
        }
        _ => {}
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64u32 {
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
        for _ in 0..len {
            assert!(expected.step(oracle).is_ok(), "oracle {pc:x} case {i}");
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_os_rtc() {
    recorded(0x801b_4310..0x801b_6d60, 151, memory, select, differential);
}

#[test]
fn decline_late_faults_and_mmio_without_side_effects() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = NODE;
    c.gpr[4] = NODE;
    c.gpr[13] = SDA;
    c.gpr[29] = NODE;
    c.gpr[30] = NODE;
    c.gpr[31] = NODE;

    // Late read/write faults after earlier stores must leave RAM and CPU untouched.
    for bad in [END, 0xcc00_0000] {
        // wireless_compare: valid base stores at +0x44/+0x48, bad lhz at entry+0x1c.
        c.gpr[4] = NODE;
        c.gpr[30] = (bad.wrapping_sub(NODE + 0x30)) >> 1;
        decline(rom_sram::wireless_compare, &mut c, &mut m);

        // invoke_switch_cb: valid thread/stack stores, bad SDA callback load.
        c.gpr[30] = NODE;
        c.gpr[29] = 0x8000_0000;
        c.gpr[13] = bad.wrapping_add(0x6150);
        decline(thread_init::invoke_switch_cb, &mut c, &mut m);

        // init_queues_head: valid SDA stores, bad queue base.
        c.gpr[13] = SDA;
        c.gpr[31] = bad.wrapping_sub(0x318);
        decline(thread_init::init_queues_head, &mut c, &mut m);

        // finish / init_stm_finish: valid SDA store, bad stack epilogue.
        c.gpr[1] = bad;
        decline(thread_init::finish, &mut c, &mut m);
        decline(state_stm::init_stm_finish, &mut c, &mut m);

        // set_prio_enter / promote_enter: valid stack push, bad thread load.
        c.gpr[1] = STACK;
        c.gpr[3] = bad.wrapping_sub(0x2c8);
        decline(thread_sched::set_prio_enter, &mut c, &mut m);
        c.gpr[3] = bad.wrapping_sub(0x2cc);
        decline(thread_sched::promote_enter, &mut c, &mut m);

        // enqueue_tail: valid thread fields, bad queue tail or SDA mask.
        c.gpr[3] = NODE;
        c.gpr[30] = NODE;
        m.write_u32(NODE + 0x2dc, bad.wrapping_sub(4)).unwrap();
        decline(enqueue_tail::<30, 0x801b_4e2c>, &mut c, &mut m);
        m.write_u32(NODE + 0x2dc, CTX).unwrap();
        c.gpr[13] = bad.wrapping_add(0x4f78);
        decline(enqueue_tail::<30, 0x801b_4e2c>, &mut c, &mut m);

        // create_init_fields / create_setup_stack: bad stack target after thread writes.
        c.gpr[13] = SDA;
        c.gpr[3] = NODE;
        c.gpr[6] = bad.wrapping_add(8);
        decline(thread_ops::create_init_fields, &mut c, &mut m);
        c.gpr[31] = NODE;
        c.gpr[27] = bad;
        c.gpr[28] = 0;
        decline(thread_ops::create_setup_stack, &mut c, &mut m);

        // sleep_setup: valid current thread, bad queue pointer.
        m.write_u32(0x8000_00e4, NODE).unwrap();
        c.gpr[30] = bad;
        decline(thread_ops::sleep_setup, &mut c, &mut m);

        // init_stm_enter / vi_dim_enter / vi_dim_ioctl: valid stack/buf, bad SDA.
        c.gpr[1] = STACK;
        c.gpr[13] = bad.wrapping_add(0x4f64);
        decline(state_stm::init_stm_enter, &mut c, &mut m);
        decline(state_stm::vi_dim_enter, &mut c, &mut m);
        c.gpr[13] = bad.wrapping_add(0x4f60);
        decline(state_stm::vi_dim_ioctl, &mut c, &mut m);
    }
}

#[test]
fn special_arithmetic_and_aliasing_semantics() {
    let mut m = memory();

    // srawi + addze sets XER[CA] when rounded is -1, -2, or -3.
    for delta in [-4i32, -5, -6] {
        let mut c = Cpu::new();
        c.pc = 0x801b_4960;
        c.gpr[8] = 0x1000;
        c.gpr[3] = 0x1000u32.wrapping_add(delta as u32);
        assert_eq!(
            thread_init::clear_stack_words(&mut c, &mut m),
            Some(0x801b_49f4)
        );
        assert_eq!(c.gpr[0], 0);
        assert_eq!(c.xer & XER_CA, XER_CA);
    }

    // subfic + slw sets XER[CA] iff prio <= 31 and shifts out to 0 for prio == 32.
    let mut c = Cpu::new();
    c.lr = 0x8010_0003;
    c.gpr[3] = NODE;
    c.gpr[13] = SDA;
    m.write_u32(NODE + 0x2d0, 32).unwrap();
    m.write_u32(SDA - 0x4f78, 0xffff_ffff).unwrap();
    assert_eq!(
        thread_sched::unset_run_clear(&mut c, &mut m),
        Some(0x8010_0000)
    );
    assert_eq!(c.xer & XER_CA, 0);
    assert_eq!(word(&m, SDA - 0x4f78), Some(0xffff_ffff));

    // addic. clears XER[CA] on 0 -> -1 and sets XER[CA] on 1 -> 0.
    c.pc = 0x801b_5880;
    c.gpr[29] = NODE;
    m.write_u32(NODE + 0x2cc, 0).unwrap();
    assert_eq!(
        thread_ops::resume_dec_suspend(&mut c, &mut m),
        Some(0x801b_5894)
    );
    assert_eq!(c.xer & XER_CA, 0);
    assert_eq!(c.gpr[0], u32::MAX);
    m.write_u32(NODE + 0x2cc, 1).unwrap();
    assert_eq!(
        thread_ops::resume_dec_suspend(&mut c, &mut m),
        Some(0x801b_58a0)
    );
    assert_eq!(c.xer & XER_CA, XER_CA);
    assert_eq!(c.gpr[0], 0);

    // Mirror aliasing in sleep_setup: stw r30, 0x2dc(cur) feeds lwz r5, 0(r30).
    c.pc = 0x801b_5cac;
    m.write_u32(0x8000_00e4, NODE).unwrap();
    m.write_u32(NODE + 0x2dc, 0x1111_2222).unwrap();
    let mirrored = (NODE + 0x2dc) | MIRROR;
    c.gpr[30] = mirrored;
    assert_eq!(thread_ops::sleep_setup(&mut c, &mut m), Some(0x801b_5cd4));
    assert_eq!(c.gpr[5], mirrored);
}
