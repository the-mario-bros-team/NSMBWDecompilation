//! Differential, aliasing and fault-retry checks for `nw4r::ut` blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;

const STACK: u32 = 0x8002_0800;
const OBJ: u32 = 0x8004_0200;
const OBJ2: u32 = 0x8005_0200;
const NODE2: u32 = 0x8006_0200;
const NODE3: u32 = 0x8007_0200;
const SDA: u32 = 0x8008_0000;
const ROM_TBL: u32 = 0x8034_c000;
const GLOBALS: u32 = 0x803d_a000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        STACK - 1024,
        OBJ,
        OBJ2,
        NODE2,
        NODE3,
        SDA - 0x6000,
        ROM_TBL,
        GLOBALS,
    ] {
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
        7,
        0x1f,
        0x20,
        0x3f,
        0x40,
        0x7f,
        0x80,
        0xff,
        0x1000_0000,
        0x7fff_ffff,
        0x8000_0000,
        u32::MAX,
    ][i as usize % 16];
    let sp = STACK + n;
    let obj = OBJ + n;
    let obj2 = OBJ2 + n;
    let node2 = NODE2 + n;
    let node3 = NODE3 + n;
    let sda = SDA + n;

    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = (seed & !3) | (i & 3);
    c.ctr = (seed & !3) | ((i >> 1) & 3);
    c.cr = !seed;
    c.xer = seed;
    c.calls = 5;
    c.cycles = 3;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));

    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = obj;
    c.gpr[4] = obj2;
    c.gpr[5] = node3;
    c.gpr[6] = obj;
    c.gpr[7] = v;
    c.gpr[13] = sda;
    c.gpr[22] = obj2;
    c.gpr[29] = obj;
    c.gpr[30] = obj;
    c.gpr[31] = obj2;

    for off in (0..=0x200).step_by(4) {
        let w = seed.rotate_left(off % 31) ^ off;
        m.write_u32(obj + off, w).unwrap();
        m.write_u32(obj2 + off, !w).unwrap();
        m.write_u32(node2 + off, w.wrapping_add(0x1234_5678))
            .unwrap();
        m.write_u32(node3 + off, !w ^ 0x55aa_33cc).unwrap();
    }
    for off in (0..=0x100).step_by(4) {
        m.write_u32(sp - 64 + off, seed.rotate_left(off % 31))
            .unwrap();
    }
    for off in (0..0x200).step_by(4) {
        m.write_u32(0x8034_cd80 + off, seed.rotate_left(off % 31) ^ off)
            .unwrap();
        m.write_u32(0x803d_a0a0 + off, !seed.rotate_left(off % 31) ^ off)
            .unwrap();
    }

    // Standard SDA fields used across nw4r::ut.
    m.write_u32(sda - 0x4a9c, obj2).unwrap();
    m.write_u8(sda - 0x4a48, v as u8).unwrap();
    m.write_u8(sda - 0x4a20, v as u8).unwrap();
    m.write_u8(sda - 0x4a1f, (v ^ 0x80) as u8).unwrap();
    m.write_u32(sda - 0x4a18, v).unwrap();
    m.write_u8(sda - 0x4a0c, v as u8).unwrap();

    // Standard list / link-list / stream object layout.
    let list_off = ((i % 4) * 8) as u16;
    m.write_u32(obj, if i & 1 == 0 { 0 } else { obj2 }).unwrap();
    m.write_u32(obj + 4, obj2).unwrap();
    m.write_u16(obj + 8, (i * 3) as u16).unwrap();
    m.write_u16(obj + 10, list_off).unwrap();
    m.write_u32(obj2, node2).unwrap();
    m.write_u32(obj2 + 4, node3).unwrap();
    m.write_u32(obj + 0x10, v).unwrap();
    m.write_u32(obj + 0x14, v).unwrap();
    m.write_u32(obj + 0x18, v.wrapping_add(i * 17)).unwrap();
    m.write_u8(obj + 0x6e, v as u8).unwrap();

    match pc {
        // Branch diversity for integer / register comparisons.
        0x8022_75a0 | 0x8022_75d8 | 0x8022_75fc | 0x8022_7684 | 0x8022_76a4 | 0x8022_76c8
        | 0x8022_777c | 0x8022_77ac | 0x8022_7910 | 0x8022_7a84 | 0x8022_7c80 | 0x8022_a244
        | 0x8022_a7ac | 0x8022_b5dc | 0x8022_b690 | 0x8023_3dac | 0x8023_3e08 => {
            c.gpr[3] = v;
        }
        0x8022_7730 | 0x8022_775c | 0x8022_78a0 | 0x8022_78a8 | 0x8022_78d4 | 0x8022_78f0
        | 0x8022_8ff0 | 0x8022_9d60 | 0x8022_9e48 => {
            c.gpr[4] = v;
        }
        0x8022_7628 | 0x8022_77c8 => c.gpr[30] = v,
        0x8022_9e20 => c.gpr[5] = v,
        0x8022_b64c => c.gpr[31] = v,
        0x8023_3ddc => c.gpr[0] = v,

        // Close-async stack push aliasing onto SDA heap pointer.
        0x8022_7a50 if i >= 48 => {
            c.gpr[1] = (sda - 0x4a9c + 12) | MIRROR;
        }

        // List blocks: valid links plus mirror aliasing cases.
        0x8022_8dfc if i >= 48 => {
            m.write_u16(obj + 10, 0x10).unwrap();
            c.gpr[4] = (obj + 8 - 0x10) | MIRROR;
        }
        0x8022_8e28 => {
            if i >= 56 {
                m.write_u16(obj + 10, 0).unwrap();
                m.write_u32(obj + 4, (obj + 4) | MIRROR).unwrap();
            } else if i >= 48 {
                m.write_u16(obj + 10, 0x10).unwrap();
                m.write_u32(obj + 4, obj2).unwrap();
                c.gpr[4] = (obj + 4 - 0x10) | MIRROR;
            }
        }
        0x8022_8f80 => {
            m.write_u32(obj2 + u32::from(list_off), v).unwrap();
        }
        0x8022_8fac => {
            m.write_u32(obj + 4, v).unwrap();
        }
        0x8022_8fd0 if i >= 48 => {
            c.gpr[6] = (obj + 8) | MIRROR;
        }
        0x8022_90c0 => {
            m.write_u32(obj2, obj).unwrap();
            m.write_u32(obj, node2).unwrap();
        }
        0x8022_90d0 => {
            m.write_u32(obj, obj2).unwrap();
            m.write_u32(obj + 4, if i >= 48 { obj | MIRROR } else { node2 })
                .unwrap();
            c.gpr[3] = if i >= 48 { obj } else { node3 };
            c.gpr[5] = if i & 1 == 0 { obj2 } else { node2 };
        }
        0x8022_90f8 => {
            c.gpr[6] = v;
            c.gpr[5] = if i & 1 == 0 { v } else { v.wrapping_add(1) };
        }
        0x8022_9160 => {
            m.write_u32(obj2, node2).unwrap();
            m.write_u32(node2 + 4, if i >= 48 { obj | MIRROR } else { node3 })
                .unwrap();
            c.gpr[5] = if i >= 48 { node3 } else { OBJ + 0x80 + n };
        }
        0x8022_9190 => {
            m.write_u32(obj2, node2).unwrap();
            m.write_u32(obj2 + 4, if i >= 48 { obj | MIRROR } else { node3 })
                .unwrap();
        }

        // FilePosition clamp blocks: full unsigned & high-word boundary diversity.
        0x8022_9d68 | 0x8022_9e50 => {
            let sizes = [
                0,
                1,
                10,
                100,
                0x7fff_ffff,
                0x8000_0000,
                u32::MAX - 1,
                u32::MAX,
            ];
            let deltas = [
                0,
                1,
                5,
                10,
                0x7fff_ffff,
                0x8000_0000,
                u32::MAX - 1,
                u32::MAX,
            ];
            m.write_u32(obj, sizes[i as usize % 8]).unwrap();
            m.write_u32(obj + 4, sizes[(i as usize / 8) % 8]).unwrap();
            c.gpr[4] = deltas[(i as usize + 3) % 8];
        }
        0x8022_9d94 | 0x8022_9e7c => {
            c.gpr[5] = [
                0,
                1,
                0x7fff_ffff,
                0x8000_0000,
                0x8000_0001,
                u32::MAX,
                seed,
                !seed,
            ][i as usize % 8];
            c.gpr[7] = v;
        }

        // DVD stream blocks: mirror aliasing onto flag / position / stack slots.
        0x8022_a1a0 if i >= 48 => {
            c.gpr[1] = (obj + 0x6e + 4) | MIRROR;
        }
        0x8022_a1f0 => {
            c.gpr[5] = v;
            if i >= 48 {
                c.gpr[1] = (obj + 0x14 + 8) | MIRROR;
            }
        }
        0x8022_a728 if i >= 48 => {
            c.gpr[31] = (sp + 0x14 - 0x6f) | MIRROR;
        }

        // Font / static-init / DirectPrint / Console aliasing and flag diversity.
        0x8022_b258 | 0x8022_b268 => {
            c.gpr[30] = 0x803e_0000;
            m.write_u8(0x803d_a0d8, v as u8).unwrap();
        }
        0x8022_b4c0 if i >= 48 => {
            c.gpr[3] = (0x8034_cda0 + (i % 3) * 4) | MIRROR;
        }
        0x8022_b5a0 if i >= 48 => {
            c.gpr[1] = (obj + 0x10 + 12) | MIRROR;
        }
        0x8022_bb80 if i >= 48 => {
            c.gpr[3] = (0x8034_ce68 + (i % 3) * 4) | MIRROR;
        }
        0x8022_c318 if i >= 48 => {
            c.gpr[31] = (sp + 0x14) | MIRROR;
        }
        0x8023_3110 if i >= 48 => {
            c.gpr[1] = (sda - 0x4a20 - 4) | MIRROR;
        }
        0x8023_317c if i >= 48 => {
            c.gpr[1] = (sda - 0x4a1f - 0x14) | MIRROR;
        }
        0x8023_31a0 if i >= 48 => {
            c.gpr[1] = (sda - 0x4a18 + 12) | MIRROR;
        }
        0x8023_323c if i >= 48 => {
            c.gpr[1] = (sda - 0x4a18 - 0x18) | MIRROR;
        }
        0x8023_3d54 if i >= 48 => {
            c.gpr[31] = (sda - 0x4a0c - ((i % 8) * 4)) | MIRROR;
        }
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
fn recorded_nw4r_ut() {
    recorded(0x8022_75a0..0x8023_3e10, 163, memory, select, differential);
}

#[test]
fn bad_addresses_decline_without_partial_writes() {
    let mut m = memory();

    // fs_io late-stage and unmapped faults.
    let mut c = setup(0x8022_75a0, 0, &mut m);
    c.gpr[1] = END;
    decline(fs_io::sync_enter, &mut c, &mut m);

    let mut c = setup(0x8022_75ec, 0, &mut m);
    c.gpr[13] = END + 0x4a9c;
    decline(fs_io::alloc_work, &mut c, &mut m);

    let mut c = setup(0x8022_76dc, 0, &mut m);
    c.gpr[3] = END - 0x108;
    decline(fs_io::async_copy_path, &mut c, &mut m);

    let mut c = setup(0x8022_7920, 0, &mut m);
    c.gpr[3] = END - 0x108;
    decline(fs_io::read_async_call, &mut c, &mut m);

    // Valid SP but unmapped SDA in close_async_enter must not write stack.
    let mut c = setup(0x8022_7a50, 0, &mut m);
    c.gpr[13] = END + 0x4a9c;
    decline(fs_io::close_async_enter, &mut c, &mut m);

    let mut c = setup(0x8022_7a94, 0, &mut m);
    c.gpr[3] = END - 0x108;
    decline(fs_io::close_async_call, &mut c, &mut m);

    // list pointer-chain and predicted-alias faults.
    let mut c = setup(0x8022_8dd0, 0, &mut m);
    c.gpr[3] = END - 8;
    decline(list::init, &mut c, &mut m);

    let mut c = setup(0x8022_8dfc, 0, &mut m);
    c.gpr[4] = END - 4;
    decline(list::append_empty, &mut c, &mut m);

    // Aliasing node onto list+4 overwrites tail with an unmapped pointer (END).
    let mut c = setup(0x8022_8e28, 0, &mut m);
    m.write_u16(OBJ + 10, 0x10).unwrap();
    m.write_u32(OBJ + 4, END).unwrap();
    c.gpr[3] = OBJ;
    c.gpr[4] = (OBJ + 4 - 0x10) | MIRROR;
    decline(list::append_nonempty, &mut c, &mut m);

    let mut c = setup(0x8022_8fd0, 0, &mut m);
    c.gpr[3] = END - 8;
    decline(list::remove_finish, &mut c, &mut m);

    let mut c = setup(0x8022_90d0, 0, &mut m);
    c.gpr[3] = END - 2;
    decline(list::link_erase_range_step, &mut c, &mut m);

    let mut c = setup(0x8022_9160, 0, &mut m);
    c.gpr[3] = END - 2;
    decline(list::link_insert, &mut c, &mut m);

    let mut c = setup(0x8022_9190, 0, &mut m);
    c.gpr[3] = END - 2;
    decline(list::link_erase_node, &mut c, &mut m);

    // stream multi-store and stack+field faults.
    let mut c = setup(0x8022_9d68, 0, &mut m);
    c.gpr[3] = END - 4;
    decline(stream::pos_clamp_high, &mut c, &mut m);

    let mut c = setup(0x8022_a004, 0, &mut m);
    c.gpr[3] = END - 0x68;
    decline(stream::dvd_ctor_fields, &mut c, &mut m);

    let mut c = setup(0x8022_a064, 0, &mut m);
    c.gpr[30] = END - 0x40;
    decline(stream::dvd_ctor_copy_info, &mut c, &mut m);

    let mut c = setup(0x8022_a0e4, 0, &mut m);
    c.gpr[30] = END - 0x60;
    decline(stream::dvd_ctor_seek, &mut c, &mut m);

    let mut c = setup(0x8022_a0f0, 0, &mut m);
    c.gpr[30] = END - 0x6e;
    decline(stream::dvd_ctor_leave, &mut c, &mut m);

    let mut c = setup(0x8022_a1a0, 0, &mut m);
    c.gpr[3] = END - 0x6e;
    decline(stream::dvd_close_enter, &mut c, &mut m);

    let mut c = setup(0x8022_a1f0, 0, &mut m);
    c.gpr[3] = END - 0x18;
    decline(stream::dvd_read_enter, &mut c, &mut m);

    let mut c = setup(0x8022_a63c, 0, &mut m);
    c.gpr[30] = END - 0x6f;
    decline(stream::locked_ctor_vtable, &mut c, &mut m);

    let mut c = setup(0x8022_a728, 0, &mut m);
    c.gpr[1] = END - 20;
    decline(stream::locked_close_exit, &mut c, &mut m);

    // font / sinit / DirectPrint / Console faults.
    let mut c = setup(0x8022_b4c0, 0, &mut m);
    c.gpr[3] = END - 0x18;
    decline(font::rom_font_ctor, &mut c, &mut m);

    let mut c = setup(0x8022_b5a0, 0, &mut m);
    c.gpr[3] = END - 0x10;
    decline(font::rom_font_load_enter, &mut c, &mut m);

    let mut c = setup(0x8022_bb80, 0, &mut m);
    c.gpr[3] = END - 0x18;
    decline(font::res_font_base_ctor, &mut c, &mut m);

    let mut c = setup(0x8022_c318, 0, &mut m);
    c.gpr[1] = END - 20;
    decline(font::res_font_ctor_exit, &mut c, &mut m);

    let mut c = setup(0x8023_3110, 0, &mut m);
    c.gpr[13] = END + 0x4a20;
    decline(font::sinit_check_first, &mut c, &mut m);

    let mut c = setup(0x8023_3148, 0, &mut m);
    c.gpr[13] = END + 0x4a1f;
    decline(font::sinit_check_second, &mut c, &mut m);

    let mut c = setup(0x8023_317c, 0, &mut m);
    c.gpr[1] = END - 0x14;
    decline(font::sinit_exit, &mut c, &mut m);

    let mut c = setup(0x8023_31a0, 0, &mut m);
    c.gpr[13] = END + 0x4a18;
    decline(font::direct_print_init_enter, &mut c, &mut m);

    let mut c = setup(0x8023_323c, 0, &mut m);
    c.gpr[1] = END - 0x18;
    decline(font::direct_print_pop::<true>, &mut c, &mut m);

    let mut c = setup(0x8023_3d54, 0, &mut m);
    c.gpr[31] = END - 0x24;
    decline(font::console_init_fields, &mut c, &mut m);

    let mut c = setup(0x8023_3de8, 0, &mut m);
    c.gpr[31] = END - 0x18;
    decline(font::console_reset_cursor, &mut c, &mut m);
}
