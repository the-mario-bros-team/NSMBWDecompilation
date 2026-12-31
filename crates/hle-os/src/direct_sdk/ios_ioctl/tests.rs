//! Differential and fault-retry checks for IOS read, ioctl and ioctlv blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;

const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const PACKET: u32 = 0x8004_0200;
const SDA: u32 = 0x8008_0000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [0x0000_0000, STACK - 1024, SLOT, PACKET, SDA - 0x6000] {
        m.mark_code(addr, 16384).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        8,
        9,
        16,
        20,
        255,
        65535,
        0x7fff_ffff,
        0x8000_0000,
        u32::MAX,
    ][i as usize % 16];
    let sp = STACK + n;
    let slot = SLOT + n;
    let p = PACKET + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = slot;
    c.gpr[4] = p;
    c.gpr[5] = p;
    c.gpr[13] = SDA + n;
    c.gpr[29] = p;
    c.gpr[30] = v;
    c.gpr[31] = slot;
    for addr in [sp, p, slot, SDA + n - 0x5d18] {
        for off in (0..=100).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        for off in [0, 4, 8, 12, 24, 32, 36, 40] {
            m.write_u32(addr + off, v).unwrap();
        }
    }
    m.write_u32(sp + 8, p).unwrap();
    match pc & 65535 {
        0x5010 if i % 2 == 1 => c.gpr[1] = (STACK & 0x0fff_ffff) + n,
        0x505c | 0x5558 | 0x5690 | 0x5904 | 0x59ec | 0x595c | 0x5a44 => c.gpr[3] = v,
        0x5070 | 0x56a4 | 0x5a00 => {
            c.gpr[31] = v;
            if i >= 32 {
                c.gpr[1] = (slot + 24) | MIRROR;
            }
        }
        0x556c | 0x5918 => {
            c.gpr[31] = v;
            if (32..48).contains(&i) {
                c.gpr[1] = (slot + 24) | MIRROR;
                c.gpr[29] = slot - 4;
                c.gpr[30] = p;
            } else if i >= 48 {
                c.gpr[1] = (SLOT + 25) | MIRROR;
                c.gpr[3] = SLOT;
                m.write_u32(SLOT + 36, 0).unwrap();
                c.gpr[29] = 0x0090_0102;
                c.gpr[30] = 0x1000_0000 | n;
            }
        }
        0x509c | 0x5598 | 0x56d0 if i < 32 => m.write_u32(sp + 8, v).unwrap(),
        0x50c0 => c.gpr[28] = v,
        0x5514 | 0x5654 | 0x58c4 | 0x59b4 => {
            c.gpr[1] = if i < 32 {
                [
                    0,
                    1,
                    0x7fff_fff7,
                    0x7fff_fff8,
                    0xffff_fff7,
                    0xffff_fff8,
                    0xffff_fff9,
                    u32::MAX,
                ][i as usize % 8]
            } else {
                seed
            };
        }
        0x55b0 | 0x5700 => c.gpr[27] = v,
        0x55c4 | 0x55c8 => c.gpr[25] = v,
        0x5604 | 0x573c => c.gpr[31] = v,
        0x56e8 => c.gpr[29] = v,
        _ => {}
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
        for _ in 0..len {
            assert!(expected.step(oracle).is_ok(), "oracle {pc:x} case {i}");
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for j in 0..32 {
            assert_eq!(c.gpr[j], expected.gpr[j], "r{j} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "lr {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_ios_ioctl() {
    recorded(0x8022_5010..0x8022_5d80, 63, memory, select, differential)
}

#[test]
fn request_pointer_is_reloaded_across_mirror_overlaps() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.pc = 0x8022_556c;
    c.gpr[1] = (SLOT + 24) | MIRROR;
    c.gpr[3] = SLOT;
    c.gpr[23] = 9;
    c.gpr[29] = SLOT - 4;
    c.gpr[30] = PACKET;
    c.gpr[31] = 0;
    m.write_u32(PACKET + 40, 17).unwrap();
    assert_eq!(
        init::<6, true, 23, 31, 0x8022_561c>(&mut c, &mut m),
        Some(0x8022_5598)
    );
    assert_eq!(c.gpr[4], PACKET);
    assert_eq!(word(&m, PACKET + 40), Some(0));
    assert_eq!(word(&m, SLOT + 32), Some(PACKET));
    assert_eq!(word(&m, SLOT), Some(6));
    assert_eq!(word(&m, SLOT + 8), Some(9));

    c.pc = 0x8022_5918;
    c.gpr[1] = (SLOT + 25) | MIRROR;
    c.gpr[3] = SLOT;
    c.gpr[24] = 11;
    c.gpr[29] = 0x0090_0102;
    c.gpr[30] = 0x1000_0000;
    c.gpr[31] = 1;
    m.write_u32(SLOT + 36, 0).unwrap();
    m.write_u32(SLOT + 0x38, 99).unwrap();
    assert_eq!(
        init::<7, true, 24, 31, 0x8022_5978>(&mut c, &mut m),
        Some(0x8022_5978)
    );
    assert_eq!(c.gpr[4], SLOT + 0x10);
    assert_eq!(word(&m, SLOT + 0x38), Some(0));
}

#[test]
fn bad_addresses_decline_without_partial_writes() {
    let mut c = Cpu::new();
    let mut m = memory();

    c.gpr[1] = END - 4;
    decline(read_entry, &mut c, &mut m);

    c.gpr[1] = END - 10;
    decline(allocated, &mut c, &mut m);
    decline(request::<5, 31>, &mut c, &mut m);
    decline(prepare_vectors::<25>, &mut c, &mut m);
    decline(submit::<true>, &mut c, &mut m);

    c.gpr[13] = END + HEAP_OFFSET;
    decline(allocate, &mut c, &mut m);

    c.gpr[1] = (SLOT + 24) | MIRROR;
    c.gpr[3] = SLOT;
    c.gpr[29] = END - 37;
    c.gpr[30] = PACKET;
    decline(init::<6, true, 23, 31, 0x8022_561c>, &mut c, &mut m);

    c.gpr[29] = SLOT - 4;
    c.gpr[30] = END - 41;
    decline(init::<6, true, 23, 31, 0x8022_561c>, &mut c, &mut m);

    c.gpr[1] = STACK;
    c.gpr[3] = END - 32;
    decline(init::<3, false, 31, 30, 0x8022_50f4>, &mut c, &mut m);

    c.gpr[31] = END - 16;
    decline(read_args, &mut c, &mut m);

    c.gpr[5] = END - 14;
    decline(ioctl_cmd::<24, 27>, &mut c, &mut m);

    c.gpr[5] = END - 28;
    decline(ioctl_out::<true, 25, 28>, &mut c, &mut m);

    c.gpr[5] = END - 20;
    decline(ioctl_in::<true, 27, 28>, &mut c, &mut m);
}
