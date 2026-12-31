//! Compare USB transfers with CPU steps, including watched stack aliases.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;

const STACK: u32 = 0x8002_0800;
const BLOCK: u32 = 0x9001_0400;
const DEVICE: u32 = 0x8004_0200;
const SDA: u32 = 0x8005_0000;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for a in [STACK - 128, BLOCK, DEVICE, SDA - 0x6000, STATE - 128] {
        m.mark_code(a, 8192).unwrap();
    }
    m
}
fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        8,
        40,
        255,
        256,
        0x2000,
        0x2100,
        0x2200,
        0xffff,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let n = i % 4;
    let block = BLOCK + i % 32;
    let device = DEVICE + n;
    let sp = STACK + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = block;
    c.gpr[5] = v;
    c.gpr[13] = SDA;
    c.gpr[27] = block;
    c.gpr[28] = block;
    c.gpr[29] = block;
    c.gpr[30] = device;
    c.gpr[31] = device;
    for off in (0..=60).step_by(4) {
        m.write_u32(sp + off, seed.wrapping_add(off)).unwrap();
    }
    for base in [STATE, device] {
        m.write_u32(base, seed).unwrap();
        for off in [16, 17, 18, 28, 29, 41, 43, 56, 72] {
            m.write_u8(base + off, v as u8).unwrap();
        }
        for off in [52, 68] {
            m.write_u16(base + off, v as u16).unwrap();
        }
    }
    m.write_u16(block, v as u16).unwrap();
    m.write_u16(block + 2, seed as u16).unwrap();
    m.write_u16(block + 4, v as u16).unwrap();
    m.write_u16(0x803d_16ce, v as u16).unwrap();
    m.write_u8(SDA - 0x4b17, v as u8).unwrap();
    m.write_u8(SDA - 0x4b0c, v as u8).unwrap();
    m.write_u32(SDA - 0x4b10, v).unwrap();
    m.write_u32(SDA - 0x4b00, device).unwrap();
    m.write_u32(SDA - 0x4afc, seed).unwrap();
    m.write_u32(device + 4, v).unwrap();
    m.write_u32(block + 12, seed).unwrap();
    match pc & 0xffff {
        0x8da0 => {
            c.gpr[3] = if i < 32 {
                block
            } else {
                (sp - 20 + n) | MIRROR
            }
        }
        0x8fcc | 0x92c0 | 0x93b0 => c.gpr[4] = v,
        0x900c => c.gpr[31] = v,
        0x98ac | 0x9984 => {
            c.gpr[31] = v;
            c.gpr[3] = block;
        }
        0x9084 | 0x9238 | 0x9718 | 0x97a0 => c.gpr[3] = block,
        0x90ac | 0x9260 | 0x97c8 => c.gpr[30] = device + 0x2220,
        0x9740 => c.gpr[31] = device + 0x2220,
        0x94c0 => c.gpr[30] = device + 0x2220,
        0x9530 if i >= 32 => c.gpr[4] = STATE | MIRROR,
        0x95d0 => c.gpr[30] = v,
        0x9678 if i >= 32 => c.gpr[13] = (sp + 0x5db8 + 9 + n) | MIRROR,
        0x9804 if i >= 32 => c.gpr[13] = (sp + 0x5db8 + 25 + n) | MIRROR,
        0x98ec | 0x99c4 => {
            c.gpr[29] = if i < 32 {
                device + 0x2220
            } else {
                (sp + 8 + n + 0x2220) | MIRROR
            }
        }
        0x9b50 => {
            c.gpr[3] = if i < 32 {
                block
            } else {
                (SDA - 0x4b00 + n) | MIRROR
            }
        }
        0x9b70 if i >= 32 => c.gpr[13] = (sp + 0x4b00 - 16 + n) | MIRROR,
        0x9b88 => c.gpr[3] = device,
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
fn recorded_packets() {
    recorded(0x801f_8bc0..0x801f_8f70, 19, memory, select, differential)
}
#[test]
fn recorded_callbacks() {
    recorded(0x801f_8f70..0x801f_9490, 42, memory, select, differential)
}
#[test]
fn recorded_setup() {
    recorded(0x801f_9490..0x801f_9840, 34, memory, select, differential)
}
#[test]
fn recorded_writes() {
    recorded(0x801f_9840..0x801f_9b50, 24, memory, select, differential)
}
#[test]
fn recorded_transport() {
    recorded(0x801f_9b50..0x801f_9e10, 12, memory, select, differential)
}

#[test]
fn read_and_write_buffers_preserve_padding_and_packet_type() {
    let mut m = memory();
    for i in 0..32 {
        let base = BLOCK + i;
        m.ram_mut(base, 48).unwrap().fill(0x5a);
        let mut c = Cpu::new();
        c.gpr[3] = base;
        c.gpr[31] = 0x1234_5678;
        assert_eq!(write::copy::<27>(&mut c, &mut m), Some(COPY));
        assert_eq!(half(&m, base), Some(0x5a5a));
        assert_eq!(half(&m, base + 2), Some(0x5678));
        assert_eq!(c.gpr[5], 0x1234_5678);
        let offset = half(&m, base + 4).unwrap() as u32;
        assert!(offset < 32);
        assert_eq!(c.gpr[3], base + 8 + offset);
        assert_eq!(c.gpr[3] % 32, 0);
        c.gpr[3] = base;
        assert_eq!(read::prepare::<true, 29>(&mut c, &mut m), Some(0x801f_73b0));
        assert_eq!(c.gpr[29], c.gpr[27]);
        assert_eq!(half(&m, base), Some(0x1100));
        assert_eq!(half(&m, base + 2), Some(0));
        assert_eq!(half(&m, base + 6), Some(0x5a5a));
    }
}
#[test]
fn late_faults_leave_state_untouched() {
    let mut m = memory();
    let mut c = setup(0x801f_9084, 0, &mut m);
    c.gpr[3] = END - 5;
    decline(read::prepare::<false, 29>, &mut c, &mut m);
    decline(write::copy::<28>, &mut c, &mut m);
    c.gpr[3] = END - 3;
    decline(host::register, &mut c, &mut m);
    c.gpr[29] = END - 5;
    decline(read::copy::<false>, &mut c, &mut m);
    c.gpr[29] = END + 0x2220;
    decline(write::control, &mut c, &mut m);
    c.gpr[4] = END - 27;
    decline(setup::defaults, &mut c, &mut m);
    c.gpr[30] = END - 41;
    decline(setup::bind, &mut c, &mut m);
    c.gpr[13] = END + 0x4b17;
    decline(setup::reset, &mut c, &mut m);
    c.gpr[1] = END - 39;
    decline(read::armed, &mut c, &mut m);
    decline(setup::finish::<32, 28, 0>, &mut c, &mut m);
}
#[test]
fn overlapping_control_transfer_reads_after_stack_store() {
    let mut m = memory();
    let mut c = setup(0x801f_98ec, 0, &mut m);
    c.gpr[26] = 0x1234_5678;
    c.gpr[29] = (STACK + 9 + 0x2220) | MIRROR;
    m.write_u8(STACK + 12, 0xab).unwrap();
    assert_eq!(write::control(&mut c, &mut m), Some(0x801e_fe60));
    assert_eq!(c.gpr[3], 0x3456_78ab);
}
#[test]
fn completion_counter_wraps_only_in_memory() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[30] = STATE;
    m.write_u8(STATE + 56, 255).unwrap();
    assert_eq!(write::increment::<56>(&mut c, &mut m), Some(ENABLE));
    assert_eq!(byte(&m, STATE + 56), Some(0));
    assert_eq!(c.gpr[0], 256);
    assert_eq!(write::decrement::<56>(&mut c, &mut m), Some(ENABLE));
    assert_eq!(byte(&m, STATE + 56), Some(255));
    assert_eq!(c.gpr[0], u32::MAX);
}
