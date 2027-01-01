//! Archive records, lookup branches, guest aliases and retry checks.
use super::*;
use crate::direct_sdk::checks::{check, recorded, NoIo};

const OBJECT: u32 = 0x8001_0200;
const TABLE: u32 = 0x8001_0500;
const TEXT: u32 = 0x9002_0800;
const STACK: u32 = 0x8004_0800;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(TABLE, 1024).unwrap();
    m.mark_code(STACK - 512, 1024).unwrap();
    m
}

fn setup(m: &mut Mem, pc: u32, i: u32) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let tag = [0, 0x0100_0001, 0x8000_0002, 3][(i & 3) as usize];
    let index = (i >> 2) & 3;
    let shift = (i >> 4) & 3;
    let table = TABLE + shift;
    let obj = OBJECT + shift;
    let text = TEXT + shift;
    let stack = STACK + shift;
    let ch = [0, b'/', b'.', b'a', 0x80, 0xff, b'A', b'X'][(i & 7) as usize];
    c.pc = pc;
    c.cr = seed.rotate_left(11);
    c.xer = seed;
    c.lr = !seed;
    c.calls = 3;
    c.cycles = 17;
    c.gpr = std::array::from_fn(|r| seed.rotate_right(r as u32));
    c.gpr[0] = [0, 1, 46, 47, seed][(i % 5) as usize];
    c.gpr[1] = stack;
    c.gpr[3] = obj;
    c.gpr[4] = text;
    c.gpr[5] = obj + 64;
    c.gpr[6] = table;
    c.gpr[7] = 3;
    c.gpr[8] = text;
    c.gpr[9] = index;
    c.gpr[10] = table;
    c.gpr[11] = c.gpr[0];
    c.gpr[12] = text;
    c.gpr[26] = obj;
    c.gpr[28] = text;
    c.gpr[29] = table;
    c.gpr[30] = index;
    c.gpr[31] = index;
    for (k, v) in [obj + 100, table, obj, 4, text, 64, index]
        .into_iter()
        .enumerate()
    {
        m.write_u32(obj + k as u32 * 4, v).unwrap();
    }
    for j in 0..4u32 {
        let at = table + j * 12;
        m.write_u32(at, tag).unwrap();
        m.write_u32(at + 4, seed).unwrap();
        m.write_u32(at + 8, !seed).unwrap();
        m.write_u8(text + j, ch).unwrap();
        m.write_u8(text + 128 + j, (seed >> (j * 8)) as u8).unwrap();
    }
    m.write_u32(obj + 80, text + 128).unwrap();
    m.write_u32(obj + 100, seed).unwrap();
    m.write_u32(table + 56, obj + 64).unwrap();
    m.write_u32(stack + 164, seed).unwrap();
    for j in 0..13 {
        m.write_u32(stack + j * 4, seed.wrapping_add(j)).unwrap();
    }
    let overlap = (table + index * 12 + (i % 24) - 8) | MIRROR;
    match pc {
        0x8019_f728 => c.gpr[3] = seed,
        0x8019_f960 => {
            c.gpr[3] = index;
            c.gpr[28] = table;
        }
        0x8019_f978 => {
            c.gpr[3] = index * 12;
            c.gpr[28] = table;
            c.gpr[29] = overlap;
        }
        0x8019_f9b0..=0x8019_f9bc => c.gpr[4] = if i & 1 == 0 { index } else { seed },
        0x8019_f9c8 => c.gpr[4] = index,
        0x8019_f9e0 => {
            c.gpr[4] = index * 12;
            c.gpr[5] = overlap;
        }
        0x8019_fa00 if i >= 32 => {
            c.gpr[3] = (stack - 40 + (i & 31)) | MIRROR;
            c.gpr[4] = (stack - 32 + (i & 31)) | MIRROR;
        }
        0x8019_fbc8 => {
            c.gpr[30] = if i & 1 == 0 {
                byte(m, text + 128 + index).unwrap()
            } else {
                seed
            }
        }
        0x8019_fc34 => c.gpr[9] = if i & 1 == 0 { u32::MAX } else { index },
        0x802b_76f0 => c.gpr[3] = seed,
        0x802b_7700 => m.write_u32(table + 16, index).unwrap(),
        0x802b_7728 | 0x802b_7734 => c.gpr[30] = (stack + (i & 31)) | MIRROR,
        _ => {}
    }
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
        let mut c = setup(m, pc, i);
        let mut expected = setup(oracle, pc, i);
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in 0..len {
            expected
                .step(oracle)
                .unwrap_or_else(|err| panic!("CPU {pc:x} case {i}: {err:?}"));
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "PC {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        assert_eq!(c.gpr, expected.gpr, "GPR {pc:x} case {i}");
        assert_eq!(c.cr, expected.cr, "CR {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_archive_paths() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let has = |prefix| profile.lines().any(|row| row.starts_with(prefix));
    if !has("8019f700\t") {
        return;
    }
    let expanded = has("8019f9b0\t");
    recorded(
        0x8019_f700..0x8019_fe98,
        if expanded { 71 } else { 38 },
        memory,
        select,
        differential,
    );
    recorded(
        0x802b_76c0..0x802b_7760,
        if expanded { 11 } else { 7 },
        memory,
        select,
        differential,
    );
}

fn run(pc: u32, c: &mut Cpu, m: &mut Mem) -> u32 {
    c.pc = pc;
    let (_, handler) = (2..=32).find_map(|len| arc::lookup(pc, len)).unwrap();
    handler(c, m).unwrap()
}

fn mount(m: &mut Mem, c: &mut Cpu) {
    let base = TABLE - 32;
    let names = TABLE + 48;
    m.write_u32(base + 4, 32).unwrap();
    m.write_u32(base + 8, 80).unwrap();
    m.write_u32(base + 12, 128).unwrap();
    // Root, a directory with one file, and a sibling in the root.
    for (i, val) in [
        0x0100_0000,
        0,
        4,
        0x0100_0001,
        0,
        3,
        5,
        128,
        16,
        10,
        144,
        24,
    ]
    .into_iter()
    .enumerate()
    {
        m.write_u32(TABLE + i as u32 * 4, val).unwrap();
    }
    let strings = b"\0dir\0item\0test\0";
    m.ram_mut(names, strings.len())
        .unwrap()
        .copy_from_slice(strings);
    c.gpr[1] = STACK;
    c.gpr[30] = base;
    c.gpr[31] = OBJECT;
    c.pc = 0x8019_f6a4;
    assert_eq!(arc::mount(c, m), Some(0));
    assert_eq!(word(m, OBJECT + 16), Some(names));
}

#[test]
fn file_info_tracks_table_reuse_and_mirrored_edits() {
    let _session = guest_cpu::direct::Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = memory();
    let mut c = Cpu::new();
    mount(&mut m, &mut c);
    let info = TEXT + 40;
    for (index, success) in [
        (u32::MAX, false),
        (4, false),
        (1, false),
        (2, true),
        (3, true),
    ] {
        c.gpr[3] = OBJECT | MIRROR;
        c.gpr[4] = index;
        c.gpr[5] = info;
        let mut pc = 0x8019_f9b0;
        for _ in 0..4 {
            pc = run(pc, &mut c, &mut m);
            if pc == 0 {
                break;
            }
        }
        assert_eq!(pc, 0);
        assert_eq!(c.gpr[3], u32::from(success));
        if success {
            assert_eq!(word(&m, info), Some(OBJECT | MIRROR));
            let offset = if index == 2 { 128 } else { 144 };
            assert_eq!(word(&m, info + 4), Some(offset));
            c.gpr[3] = info;
            assert_eq!(run(0x8019_fe50, &mut c, &mut m), 0);
            assert_eq!(c.gpr[3], TABLE - 32 + offset);
        }
    }
    let entry = TABLE + 24;
    for tag in [0x0100_0005, 5, 0xff00_0005] {
        m.raw_write_u32(entry | MIRROR, tag);
        c.gpr[4] = 2;
        c.gpr[6] = TABLE;
        let expected = if tag == 5 { 0x8019_f9e0 } else { 0x8019_f9d8 };
        assert_eq!(run(0x8019_f9c8, &mut c, &mut m), expected);
        c.gpr[10] = TABLE | MIRROR;
        c.gpr[9] = 2;
        assert_eq!(
            run(0x8019_fc18, &mut c, &mut m),
            if tag == 5 { 0x8019_fc34 } else { 0x8019_fc2c }
        );
    }
    m.raw_write_u32((TABLE + 20) | MIRROR, 17);
    c.gpr[12] = TABLE + 12;
    assert_eq!(run(0x8019_fc2c, &mut c, &mut m), 0x8019_fc38);
    assert_eq!(c.gpr[9], 17);
    m.raw_write_u32((TABLE + 16) | MIRROR, 3);
    c.gpr[9] = 1;
    assert_eq!(run(0x8019_fa94, &mut c, &mut m), 0x8019_fc64);
    assert_eq!(c.gpr[3], 3);
}

#[test]
fn failed_record_access_leaves_stack_registers_and_output_untouched() {
    use crate::direct_sdk::checks::decline;
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = OBJECT;
    c.gpr[4] = 0xcc00_0000;
    c.pc = 0x8019_fa00;
    decline(arc::lookup(c.pc, 13).unwrap().1, &mut c, &mut m);
    c.gpr[26] = OBJECT;
    c.gpr[28] = TABLE;
    c.gpr[29] = 0x817f_fff8;
    c.gpr[3] = 12;
    c.pc = 0x8019_f978;
    decline(arc::lookup(c.pc, 9).unwrap().1, &mut c, &mut m);
    c.gpr[29] = TEXT;
    c.gpr[28] = 0x817f_fff8 - 12;
    decline(arc::lookup(c.pc, 9).unwrap().1, &mut c, &mut m);
    c.gpr[1] = 0x817f_fff0;
    c.pc = 0x802b_7740;
    decline(arc::lookup(c.pc, 8).unwrap().1, &mut c, &mut m);
}

#[test]
fn directory_walk_uses_whole_components_and_the_active_locale() {
    let _session =
        guest_cpu::direct::Session::start_with_native(&[], false, false, select).unwrap();
    let mut m = memory();
    let mut c = Cpu::new();
    mount(&mut m, &mut c);
    m.write_u32(0x8035_0e68, TEXT + 256).unwrap();
    m.write_u32(TEXT + 272, TEXT + 512).unwrap();
    for ch in 0..=255u8 {
        m.write_u8(TEXT + 512 + u32::from(ch), ch.to_ascii_lowercase())
            .unwrap();
    }

    // The scanner's loop back edge is a single branch. Exercise that
    // instruction via the CPU, as the dispatcher does on real inputs.
    let back = 0x8019_fae8;
    let displacement = 0x8019_fad0u32.wrapping_sub(back);
    m.write_u32(back, (18 << 26) | (displacement & 0x03ff_fffc))
        .unwrap();
    for (dir, path, expected) in [
        (0, "", 0),
        (0, "dIR", 1),
        (0, "dir/Item", 2),
        (0, "./dir/./ITEM", 2),
        (0, "test", 3),
        (0, "dir/../test", 3),
        (1, "item", 2),
        (1, ".", 1),
        (1, "..", 0),
        (1, "/test", 3),
        (0, "dir/items", u32::MAX),
        (0, "dir/ite", u32::MAX),
        (0, "test/", u32::MAX),
        (0, "item", u32::MAX),
    ] {
        m.raw_write_u32((OBJECT + 24) | MIRROR, dir);
        m.ram_mut(TEXT, path.len())
            .unwrap()
            .copy_from_slice(path.as_bytes());
        m.write_u8(TEXT + path.len() as u32, 0).unwrap();
        c.gpr[1] = STACK;
        c.gpr[3] = OBJECT;
        c.gpr[4] = TEXT;
        let saved = c.gpr[28..].to_vec();
        c.pc = 0x8019_fa00;
        for _ in 0..512 {
            if c.pc == 0 {
                break;
            } else if c.pc == back {
                c.step(&mut m).unwrap();
            } else {
                c.pc = run(c.pc, &mut c, &mut m);
            }
        }
        assert_eq!(c.pc, 0, "{path}");
        assert_eq!(c.gpr[3], expected, "{path}");
        assert_eq!(c.gpr[1], STACK);
        assert_eq!(c.gpr[28..], saved);
    }
}
