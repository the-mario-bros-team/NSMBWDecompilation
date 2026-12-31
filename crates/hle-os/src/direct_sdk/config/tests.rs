//! Synthetic RAM and optional CPU comparisons for the E1 configuration path.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const STACK: u32 = 0x8002_0100;
const FILE: u32 = 0x9003_0100;
const DESC: u32 = 0x8004_0100;
const KEYS: u32 = 0x9005_0100;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;
const SDA: u32 = 0x8006_5000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK, FILE, DESC, KEYS, AREA, SDA - 0x4c30, 0x8000_3800] {
        m.mark_code(addr - 128, 1024).unwrap();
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
        5,
        11,
        12,
        32,
        64,
        96,
        128,
        160,
        192,
        224,
        255,
        0x3fff,
        0x4000,
        0x4001,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        seed,
    ][i as usize % 23];
    let sp = STACK + n;
    let file = FILE + n;
    let desc = DESC + n;
    let key = KEYS + n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 11;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = v;
    c.gpr[5] = file;
    c.gpr[6] = v;
    c.gpr[13] = SDA;
    c.gpr[21] = v;
    c.gpr[23] = i;
    c.gpr[24] = key;
    c.gpr[25] = file;
    c.gpr[26] = v;
    c.gpr[27] = key;
    c.gpr[28] = v;
    c.gpr[29] = file;
    c.gpr[30] = file;
    c.gpr[31] = desc;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cr = seed;
    c.xer = !seed;
    for addr in [sp, file, desc, key, AREA + 0x150, SDA - 0x4c30] {
        for j in (0..128).step_by(4) {
            m.write_u32(addr + j, seed ^ j).unwrap();
        }
    }
    m.write_u8(sp + 8, v as u8).unwrap();
    m.write_u8(sp + 16, v as u8).unwrap();
    m.write_u32(sp + 24, v).unwrap();
    m.write_u32(sp + 32, file).unwrap();
    m.write_u32(SDA - BIAS, v).unwrap();
    m.write_u32(SDA - COUNT, i).unwrap();
    m.write_u8(SDA - 0x4c30, v as u8).unwrap();
    m.write_u8(SDA - 0x4c1a, v as u8).unwrap();
    m.write_u8(AREA + 0x15a, v as u8).unwrap();
    m.write_u32(AREA + 0x15c, v).unwrap();
    m.write_u16(key, i as u16).unwrap();
    m.write_u32(key + 4, i).unwrap();
    m.write_u8(file, v as u8).unwrap();
    m.write_u32(desc + 16, v).unwrap();
    match pc & 0xffff {
        0xb934 => m
            .write_u32(desc + 0x16c, if n == 1 { BUFFER } else { v })
            .unwrap(),
        0xbab8 => {
            c.gpr[30] = AREA;
            if i >= 32 {
                c.gpr[29] = (AREA | MIRROR) + 0x154 - (i & 1);
            }
        }
        0xbbf0 => m
            .write_u32(
                AREA + 0x174 + (v & 255) * 4,
                if i % 2 == 0 { v } else { seed },
            )
            .unwrap(),
        0xbc24 => c.gpr[4] = desc,
        0xbe70 if i >= 32 => c.gpr[13] = (sp | MIRROR) + 36 + 0x4c30,
        0xbfec => m.write_u16(file + 2 * i, v as u16).unwrap(),
        0xc1c0 | 0xc1e4 => c.gpr[3] = if i >= 32 { (desc | MIRROR) + 16 } else { file },
        0xc23c if i >= 32 => c.gpr[31] = (sp | MIRROR) - 8,
        0xc6f8 | 0xc900 | 0xc9e0 | 0xcac0 => {
            c.gpr[29] = i;
            c.gpr[3] = 128;
            m.write_u16(file + 128 - i * 2, v as u16).unwrap();
        }
        0xc710 | 0xc918 | 0xc9f8 | 0xcad8 => c.gpr[0] = i,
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
fn recorded_reload() {
    recorded(0x801d_b840..0x801d_beb0, 43, memory, select, differential);
}
#[test]
fn recorded_directory() {
    recorded(0x801d_beb0..0x801d_c100, 36, memory, select, differential);
}
#[test]
fn recorded_descriptor() {
    recorded(0x801d_c100..0x801d_c280, 17, memory, select, differential);
}
#[test]
fn recorded_array() {
    recorded(0x801d_c6a0..0x801d_c780, 14, memory, select, differential);
}
#[test]
fn recorded_scalar() {
    recorded(0x801d_c8b0..0x801d_cb50, 30, memory, select, differential);
}
#[test]
fn recorded_settings() {
    recorded(0x801d_d1d0..0x801d_d6d0, 51, memory, select, differential);
}

#[test]
fn file_length_bounds_include_the_trailer() {
    let mut m = memory();
    for (size, valid) in [
        (0, false),
        (11, false),
        (12, true),
        (CAPACITY, true),
        (CAPACITY + 1, false),
        (u32::MAX, false),
    ] {
        let mut c = example(0x801d_bec4, 1, &mut m);
        c.gpr[4] = size;
        assert_eq!(
            parse::bounds(&mut c, &mut m),
            Some(if valid { 0x801d_bee0 } else { 0x801d_c0dc })
        );
        assert_eq!(c.gpr[26], size);
    }
}

#[test]
fn reload_uses_the_current_slot_and_result() {
    let mut m = memory();
    let mut c = example(0x801d_ba2c, 0, &mut m);
    c.gpr[3] = FILE;
    c.gpr[5] = KEYS;
    assert_eq!(reload::prepare(&mut c, &mut m), Some(FILL));
    assert_eq!(word(&m, AREA + 0x15c), Some(KEYS));
    for (slot, addr, size) in [(0, FILE, CAPACITY), (1, 0x8000_3800, 256)] {
        m.write_u8(AREA + 0x15a, slot).unwrap();
        c.pc = 0x801d_bb3c;
        assert_eq!(reload::read(&mut c, &mut m), Some(0x801d_8a60));
        assert_eq!((c.gpr[4], c.gpr[5], c.lr), (addr, size, 0x801d_bb74));
        c.pc = 0x801d_bbf0;
        c.gpr[3] = size - 1;
        assert_eq!(reload::received(&mut c, &mut m), Some(0x801d_bc4c));
    }
}

#[test]
fn mirrored_header_precedes_slot_selection() {
    let mut m = memory();
    let mut c = example(0x801d_bab8, 33, &mut m);
    m.write_u32(AREA + 0x164 + 8 * 4, KEYS).unwrap();
    assert_eq!(reload::first_open(&mut c, &mut m), Some(0x801d_9750));
    assert_eq!(c.gpr[3], KEYS);
    assert_eq!(byte(&m, AREA + 0x15a), Some(8));
}

#[test]
fn variable_sizes_are_big_endian_and_inclusive() {
    let mut m = memory();
    let mut c = example(0x801d_c1e4, 0, &mut m);
    c.gpr[3] = FILE;
    c.gpr[6] = 32;
    m.write_u16(FILE, u16::MAX).unwrap();
    m.write_u32(DESC + 28, 0).unwrap();
    assert_eq!(item::array::<2>(&mut c, &mut m), Some(0x801d_c214));
    assert_eq!(word(&m, DESC + 16), Some(65536));
    assert_eq!(word(&m, DESC + 24), Some(FILE + 2));
    assert_eq!(word(&m, DESC + 28), Some(2));
}

#[test]
fn incomplete_records_decline_before_storing() {
    let mut m = memory();
    let mut c = example(0x801d_c12c, 1, &mut m);
    c.gpr[31] = END - 24;
    decline(item::decode, &mut c, &mut m);
    c.pc = 0x801d_bab8;
    c.gpr[30] = END - 0x160;
    m.write_u8(END - 6, 0).unwrap();
    decline(reload::first_open, &mut c, &mut m);
    c.pc = 0x801d_bc24;
    c.gpr[4] = DESC;
    c.gpr[5] = END;
    decline(reload::close, &mut c, &mut m);
}

#[test]
fn signed_display_offset_rounds_down_to_even() {
    let mut m = memory();
    for v in [-33_i8, -32, -1, 0, 1, 31, 32, 33] {
        let mut c = example(0x801d_d288, 0, &mut m);
        m.write_u8(STACK + 8, v as u8).unwrap();
        m.write_u32(STACK + 20, KEYS | 3).unwrap();
        assert_eq!(settings::offset(&mut c, &mut m), Some(KEYS));
        assert_eq!(c.gpr[3] as i32, i32::from(v) & !1);
    }
}

#[test]
fn directory_publish_preserves_name_count() {
    let mut m = memory();
    let mut c = example(0x801d_c0c4, 0, &mut m);
    m.write_u32(SDA - COUNT, 37).unwrap();
    c.gpr[31] = FILE + 100;
    c.gpr[30] = 4;
    c.gpr[28] = 24;
    assert_eq!(parse::commit(&mut c, &mut m), Some(0x801d_c0e0));
    assert_eq!(word(&m, SDA - BIAS), Some(100));
    assert_eq!(word(&m, SDA - COUNT), Some(37));
    assert_eq!(word(&m, SDA - 0x4c28), Some(4));
    assert_eq!(word(&m, SDA - 0x4c2c), Some(24));
}
