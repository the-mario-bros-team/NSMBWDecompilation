use super::*;

#[test]
fn accounted_gx_tev_selectors_and_swap_table_preserve_shared_words() {
    use gx_registers::{RegisterState, TevSelection};

    const KCOLOR: u32 = 0x801c_8560;
    const KALPHA: u32 = 0x801c_85b0;
    const SWAP: u32 = 0x801c_8600;
    const TABLE: u32 = 0x801c_8640;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    const NOP: u32 = 0x6000_0000;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let field = |op, dst, src, shift: i32, low: i32, high: i32| {
        d(
            op,
            src,
            dst,
            shift << 11 | (31 - high) << 6 | (31 - low) << 1,
        )
    };
    let insert = |src, shift, high| field(20, 9, src, shift, shift, high);
    let state = d(32, 8, 2, -0x4ef8);
    let cache_base = |offset| d(14, 11, 8, offset);
    let add_index = d(31, 11, 11, (10 << 11) | (266 << 1));
    let load = |offset| d(32, 9, 11, offset);
    let store = |offset| d(36, 9, 11, offset);
    let load_indexed = d(31, 9, 11, (10 << 11) | (23 << 1));
    let store_indexed = d(31, 9, 11, (10 << 11) | (151 << 1));
    let fifo_base = d(15, 12, 0, 0xcc01);
    let cmd = d(14, 0, 0, 0x61);
    let send_cmd = d(38, 0, 12, -0x8000);
    let send_word = d(36, 9, 12, -0x8000);
    let zero = d(14, 0, 0, 0);
    let ack = d(44, 0, 8, 2);
    let selection = |even, odd| {
        [
            state,
            field(21, 10, 3, 1, 2, 31),
            cache_base(0x200),
            add_index,
            load(0),
            d(28, 3, 0, 1),
            0x4082_000c,
            insert(4, even, even + 4),
            0x4800_0008,
            insert(4, odd, odd + 4),
            store(0),
            fifo_base,
            cmd,
            send_cmd,
            load(0),
            send_word,
            zero,
            ack,
            NOP,
            BLR,
        ]
    };
    let kcolor = selection(4, 14);
    let kalpha = selection(9, 19);
    let swap = [
        state,
        field(21, 10, 3, 2, 2, 31),
        cache_base(0x1c0),
        load_indexed,
        insert(4, 0, 1),
        insert(5, 2, 3),
        store_indexed,
        fifo_base,
        cmd,
        send_cmd,
        load_indexed,
        send_word,
        zero,
        ack,
        BLR,
    ];
    let mut table = [NOP; 31];
    table[..22].copy_from_slice(&[
        state,
        field(21, 10, 3, 3, 3, 31),
        cache_base(0x200),
        add_index,
        load(0),
        insert(4, 0, 1),
        insert(5, 2, 3),
        store(0),
        fifo_base,
        cmd,
        send_cmd,
        load(0),
        send_word,
        load(4),
        insert(6, 0, 1),
        insert(7, 2, 3),
        store(4),
        send_cmd,
        load(4),
        send_word,
        zero,
        ack,
    ]);
    table[30] = BLR;
    type TevCall = (u32, [u32; 5], &'static [(u32, u32)]);
    let calls: [TevCall; 8] = [
        (KCOLOR, [0, 0x8000_003a, 0, 0, 0], &[(0x200, 0xf612_35a5)]),
        (KALPHA, [1, 0xabcd_002f, 0, 0, 0], &[(0x200, 0xf67a_35a5)]),
        (KCOLOR, [15, 0x0000_0025, 0, 0, 0], &[(0x21c, 0xfda9_7c91)]),
        (KALPHA, [14, 0x0000_0f1f, 0, 0, 0], &[(0x21c, 0xfda9_7e91)]),
        (SWAP, [0, 5, 2, 0, 0], &[(0x1c0, 0xc124_68a9)]),
        (SWAP, [15, 3, 0, 0, 0], &[(0x1fc, 0xdf13_57b3)]),
        (
            TABLE,
            [0, 2, 1, 3, 3],
            &[(0x200, 0xf67a_35a6), (0x204, 0xf755_aabf)],
        ),
        (
            TABLE,
            [3, 7, 0, 0, 5],
            &[(0x218, 0xfc76_5433), (0x21c, 0xfda9_7e94)],
        ),
    ];

    let mut fifo = vec![0; 30];
    for (_, _, cache) in calls {
        for &(_, word) in cache {
            fifo.push(0x61);
            fifo.extend(word.to_be_bytes());
        }
    }
    let padding = 96 - fifo.len();
    fifo.resize(96, 0);

    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-tev-select-ppc");
        let mut native = fixture.boot("gx-tev-select-native");
        for (entry, selection) in [
            (
                KCOLOR,
                RegisterState::TevSelection(TevSelection::KonstColor),
            ),
            (
                KALPHA,
                RegisterState::TevSelection(TevSelection::KonstAlpha),
            ),
            (SWAP, RegisterState::TevSelection(TevSelection::SwapMode)),
            (TABLE, RegisterState::SetTevSwapTable),
        ] {
            native.register_gx_register_state(entry, selection);
        }
        native.set_native_accounted(true, 12);
        let mut table = table;
        if reordered {
            // The second cache store runs before the first BP packet.
            table[8..17].rotate_left(5);
        }
        for system in [&mut ppc, &mut native] {
            for (entry, body) in [
                (KCOLOR, kcolor.as_slice()),
                (KALPHA, kalpha.as_slice()),
                (SWAP, swap.as_slice()),
                (TABLE, table.as_slice()),
            ] {
                for (i, &word) in body.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            for (offset, word) in [
                (0x200, 0xf612_3455),
                (0x204, 0xf755_aabb),
                (0x218, 0xfc76_543c),
                (0x21c, 0xfda8_bc91),
                (0x1c0, 0xc124_68ae),
                (0x1fc, 0xdf13_57b2),
                (4, 0xaabb_ccdd),
                (0x20c, 0x0bad_cafe),
            ] {
                system.mem.write_u32(BLOCK + offset, word).unwrap();
            }
            system.mem.ram_mut(RAM, 160).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 128).unwrap();
            system.mem.write_u32(PI_WP, RING + 96).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[2] = R2;
        }
        for (entry, args, cache) in calls {
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
                system.cpu.gpr[3..=7].copy_from_slice(&args);
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0000));
                for &(offset, value) in cache {
                    assert_eq!(system.mem.read_u32(BLOCK + offset), Ok(value));
                }
            }
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        for system in [&mut ppc, &mut native] {
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 64));
            assert_eq!(system.mem.ram(RAM + 96, 32), Some(&fifo[..32]));
            assert_eq!(system.mem.ram(RAM, 64), Some(&fifo[32..]));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(system.mem.read_u32(BLOCK + 4), Ok(0xaabb_ccdd));
            assert_eq!(system.mem.read_u32(BLOCK + 0x20c), Ok(0x0bad_cafe));
        }
        assert_eq!(native.native_report(), (if reordered { 6 } else { 8 }, 0));
    }
}

#[test]
fn accounted_gx_tev_order_matches_texture_selection_and_dirty_flag_order() {
    use gx_registers::RegisterState;

    const ENTRY: u32 = 0x801c_8790;
    const SOURCES: u32 = 0x8034_1450;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let field = |op, dst, src, shift: i32, low: i32, high: i32| {
        d(
            op,
            src,
            dst,
            shift << 11 | (31 - high) << 6 | (31 - low) << 1,
        )
    };
    let insert = |src, shift, high| field(20, 9, src, shift, shift, high);
    let bitwise = |dst, src, right, xo| d(31, src, dst, (right << 11) | (xo << 1));
    let branch = |opcode: u32, at: u32, target: u32| opcode | ((target - at) * 4);
    let bne = |at, target| branch(0x4082_0000, at, target);
    let beq = |at, target| branch(0x4182_0000, at, target);
    let jump = |at, target| branch(0x4800_0000, at, target);
    let mut body = [0x6000_0000; 87];
    let instructions = [
        d(32, 8, 2, -0x4ef8),
        field(21, 10, 3, 2, 2, 31),
        d(14, 11, 8, 0x5a4),
        d(31, 5, 11, (10 << 11) | (151 << 1)), // stwx map
        d(32, 9, 8, 0x5e8),
        d(14, 10, 0, 1),
        bitwise(10, 10, 3, 24), // slw
        d(11, 0, 4, 8),
        branch(0x4080_0000, 8, 11),
        bitwise(9, 9, 10, 444), // or
        jump(10, 13),
        bitwise(9, 9, 10, 60), // andc
        d(14, 4, 0, 0),
        d(36, 9, 8, 0x5e8),
        d(14, 10, 0, 0x100),
        bitwise(10, 5, 10, 60),
        d(10, 0, 10, 7),
        branch(0x4081_0000, 17, 19),
        d(14, 10, 0, 0),
        d(14, 11, 0, 0),
        d(11, 0, 5, 0xff),
        beq(21, 25),
        d(28, 5, 7, 0x100),
        bne(23, 25),
        d(14, 11, 0, 1),
        d(11, 0, 6, 0xff),
        bne(26, 29),
        d(14, 6, 0, 7),
        jump(28, 33),
        d(15, 9, 0, 0x8034),
        d(24, 9, 9, 0x1450),
        field(21, 6, 6, 2, 2, 31),
        d(31, 6, 9, (6 << 11) | (23 << 1)), // lwzx channel selector
        field(21, 12, 3, 1, 2, 2),
        d(14, 9, 8, 0x150),
        d(31, 12, 9, (12 << 11) | (266 << 1)), // add r12,r9,r12
        d(32, 9, 12, 0),
        d(28, 3, 0, 1),
        bne(38, 44),
        insert(10, 0, 2),
        insert(4, 3, 5),
        insert(11, 6, 6),
        insert(6, 7, 9),
        jump(43, 48),
        insert(10, 12, 14),
        insert(4, 15, 17),
        insert(11, 18, 18),
        insert(6, 19, 21),
        d(36, 9, 12, 0),
        d(15, 12, 0, 0xcc01),
        d(14, 7, 0, 0x61),
        d(38, 7, 12, -0x8000),
        d(36, 9, 12, -0x8000),
        d(14, 0, 0, 0),
        d(44, 0, 8, 2),
        d(32, 10, 8, 0x5fc),
        d(24, 10, 10, 1),
        d(36, 10, 8, 0x5fc),
        jump(58, 86),
    ];
    body[..instructions.len()].copy_from_slice(&instructions);
    body[86] = 0x4e80_0020;
    let calls = [
        ([0, 3, 5, 2], 0x1234_000bu32, 0x150, 0x28ab_ceddu32),
        ([1, 8, 0xff, 0xff], 0x1234_0009, 0x150, 0x28b8_0edd),
        ([2, u32::MAX, 0x104, 0], 0x1234_000d, 0x154, 0x294e_f1bc),
        ([3, 2, 8, 3], 0x1234_000d, 0x154, 0x294d_01bc),
    ];

    let mut stream = vec![0; 30];
    for (_, _, _, word) in calls {
        stream.push(0x61);
        stream.extend(word.to_be_bytes());
    }
    let padding = 64 - stream.len();
    stream.resize(64, 0);
    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-tev-order-ppc");
        let mut native = fixture.boot("gx-tev-order-native");
        native.register_gx_register_state(ENTRY, RegisterState::SetTevOrder);
        native.set_native_accounted(true, 8);
        let mut body = body;
        if reordered {
            body[54..58].rotate_left(1);
        }
        for system in [&mut ppc, &mut native] {
            for (i, word) in body.into_iter().enumerate() {
                system.mem.write_u32(ENTRY + 4 * i as u32, word).unwrap();
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            for (offset, word) in [
                (0x150, 0x28ab_cfff),
                (0x154, 0x294e_f055),
                (0x158, 0x1234_abcd),
                (0x5e8, 0x1234_000a),
                (0x5fc, 0x6100_0020),
                (0x5b4, 0x0bad_cafe),
            ] {
                system.mem.write_u32(BLOCK + offset, word).unwrap();
            }
            for (i, word) in [0xffff_ffe3, 0xaba0_0006, 0xdead_0005, 0xbeef_0001]
                .into_iter()
                .enumerate()
            {
                system.mem.write_u32(SOURCES + i as u32 * 4, word).unwrap();
            }
            system.mem.ram_mut(RAM, 96).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 64).unwrap();
            system.mem.write_u32(PI_WP, RING + 32).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[2] = R2;
        }
        for (args, enable, offset, word) in calls {
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
                system.cpu.gpr[3..=6].copy_from_slice(&args);
                system.cpu.pc = ENTRY;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0000));
                assert_eq!(
                    system.mem.read_u32(BLOCK + 0x5a4 + args[0] * 4),
                    Ok(args[2])
                );
                assert_eq!(system.mem.read_u32(BLOCK + 0x5e8), Ok(enable));
                assert_eq!(system.mem.read_u32(BLOCK + offset), Ok(word));
                assert_eq!(system.mem.read_u32(BLOCK + 0x5fc), Ok(0x6100_0021));
            }
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        for system in [&mut ppc, &mut native] {
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
            assert_eq!(system.mem.ram(RAM + 32, 32), Some(&stream[..32]));
            assert_eq!(system.mem.ram(RAM, 32), Some(&stream[32..]));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(system.mem.read_u32(BLOCK + 0x158), Ok(0x1234_abcd));
            assert_eq!(system.mem.read_u32(BLOCK + 0x5b4), Ok(0x0bad_cafe));
        }
        assert_eq!(native.native_report(), (if reordered { 0 } else { 4 }, 0));
    }
}

#[test]
fn accounted_gx_indirect_scale_and_order_follow_the_original_default_paths() {
    use gx_registers::RegisterState;

    const SCALE: u32 = 0x801c_7f40;
    const ORDER: u32 = 0x801c_8040;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    const DIRTY: u32 = 0x6100_0020;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let field = |op, dst, src, shift: i32, low: i32, high: i32| {
        d(
            op,
            src,
            dst,
            shift << 11 | (31 - high) << 6 | (31 - low) << 1,
        )
    };
    let insert = |dst, src, shift, high| field(20, dst, src, shift, shift, high);
    let branch = |opcode: u32, at: u32, target: u32| opcode | ((target - at) * 4);
    let beq = |at, target| branch(0x4182_0000, at, target);
    let bne = |at, target| branch(0x4082_0000, at, target);
    let bgt = |at, target| branch(0x4181_0000, at, target);
    let jump = |at, target| branch(0x4800_0000, at, target);
    let state = d(32, 8, 2, -0x4ef8);
    let fifo_base = d(15, 6, 0, 0xcc01);
    let cmd = d(14, 7, 0, 0x61);
    let send_cmd = d(38, 7, 6, -0x8000);
    let send_word = d(36, 9, 6, -0x8000);
    let zero = d(14, 0, 0, 0);
    let ack = d(44, 0, 8, 2);
    let add_index = d(31, 11, 11, (10 << 11) | (266 << 1));
    let mut scale = [0x6000_0000; 64];
    scale[..30].copy_from_slice(&[
        state,
        d(10, 0, 3, 3),
        bgt(2, 60),
        field(21, 10, 3, 1, 2, 2),
        d(14, 11, 8, 0x178),
        add_index,
        d(32, 9, 11, 0),
        d(14, 12, 0, 0x25),
        d(11, 0, 10, 0),
        beq(9, 11),
        d(14, 12, 0, 0x26),
        insert(9, 12, 24, 31),
        d(28, 3, 0, 1),
        bne(13, 22),
        d(14, 10, 0, 0),
        insert(10, 4, 0, 3),
        insert(10, 5, 4, 7),
        d(31, 9, 9, (10 << 11) | (444 << 1)),
        jump(18, 24),
        0x6000_0000,
        0x6000_0000,
        0x6000_0000,
        insert(9, 4, 8, 11),
        insert(9, 5, 12, 15),
        d(36, 9, 11, 0),
        fifo_base,
        cmd,
        send_cmd,
        send_word,
        jump(29, 60),
    ]);
    scale[60..].copy_from_slice(&[zero, ack, 0x6000_0000, BLR]);

    let mut order = [0x6000_0000; 50];
    order[..17].copy_from_slice(&[
        state,
        d(11, 0, 4, 0xff),
        bne(2, 4),
        d(14, 4, 0, 0),
        d(11, 0, 5, 0xff),
        bne(5, 7),
        d(14, 5, 0, 0),
        d(32, 9, 8, 0x170),
        d(10, 0, 3, 3),
        bgt(9, 36),
        d(11, 0, 3, 0),
        beq(11, 18),
        d(11, 0, 3, 1),
        beq(13, 22),
        d(11, 0, 3, 2),
        beq(15, 26),
        jump(16, 30),
    ]);
    for (at, shift) in [(18, 0), (22, 6), (26, 12), (30, 18)] {
        order[at..at + 3].copy_from_slice(&[
            insert(9, 5, shift, shift + 2),
            insert(9, 4, shift + 3, shift + 5),
            jump((at + 2) as u32, 34),
        ]);
    }
    order[34] = d(36, 9, 8, 0x170);
    order[36..46].copy_from_slice(&[
        fifo_base,
        cmd,
        send_cmd,
        send_word,
        d(32, 10, 8, 0x5fc),
        d(24, 10, 10, 3),
        d(36, 10, 8, 0x5fc),
        zero,
        ack,
        jump(45, 49),
    ]);
    order[49] = BLR;
    let calls = [
        (SCALE, [0, 0xfb, 0x39], 0x178, 0x2556_78dfu32, true),
        (SCALE, [1, 0x24, 0x72], 0x178, 0x2556_24df, true),
        (SCALE, [2, 0x17, 0xaf], 0x17c, 0x2643_21f7, true),
        (SCALE, [3, 0xff, 0x3a], 0x17c, 0x2643_aff7, true),
        (SCALE, [4, 9, 9], 0x17c, 0x2643_aff7, false),
        (ORDER, [0, 0xff, 3], 0x170, 0x27a4_c503, true),
        (ORDER, [1, 5, 0xff], 0x170, 0x27a4_ca03, true),
        (ORDER, [2, 0xab, 0xd2], 0x170, 0x27a5_aa03, true),
        (ORDER, [3, 7, 1], 0x170, 0x27e5_aa03, true),
        (ORDER, [u32::MAX, 7, 7], 0x170, 0x27e5_aa03, true),
    ];

    let mut expected_fifo = vec![0; 30];
    for (_, _, _, word, emitted) in calls {
        if emitted {
            expected_fifo.push(0x61);
            expected_fifo.extend(word.to_be_bytes());
        }
    }
    let padding = 96 - expected_fifo.len();
    expected_fifo.resize(96, 0);

    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-indirect-state-ppc");
        let mut native = fixture.boot("gx-indirect-state-native");
        native.register_gx_register_state(SCALE, RegisterState::SetIndirectScale);
        native.register_gx_register_state(ORDER, RegisterState::SetIndirectOrder);
        native.set_native_accounted(true, 12);
        let mut order = order;
        if reordered {
            order[40..45].rotate_right(2);
        }
        for system in [&mut ppc, &mut native] {
            for (entry, body) in [(SCALE, scale.as_slice()), (ORDER, order.as_slice())] {
                for (i, &word) in body.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            for (offset, word) in [
                (0x170, 0x27a4_c538),
                (0x174, 0xdead_beef),
                (0x178, 0x1156_78c5),
                (0x17c, 0xaa43_21a0),
                (0x180, 0xaabb_ccdd),
            ] {
                system.mem.write_u32(BLOCK + offset, word).unwrap();
            }
            system.mem.ram_mut(RAM, 160).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 128).unwrap();
            system.mem.write_u32(PI_WP, RING + 96).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[2] = R2;
        }
        for (entry, args, cache, word, _) in calls {
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
                system.mem.write_u32(BLOCK + 0x5fc, DIRTY).unwrap();
                system.cpu.gpr[3..=5].copy_from_slice(&args);
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0000));
                assert_eq!(system.mem.read_u32(BLOCK + cache), Ok(word));
                assert_eq!(
                    system.mem.read_u32(BLOCK + 0x5fc),
                    Ok(DIRTY | if entry == ORDER { 3 } else { 0 })
                );
            }
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        for system in [&mut ppc, &mut native] {
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 64));
            assert_eq!(system.mem.ram(RAM + 96, 32), Some(&expected_fifo[..32]));
            assert_eq!(system.mem.ram(RAM, 64), Some(&expected_fifo[32..]));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(system.mem.read_u32(BLOCK + 0x174), Ok(0xdead_beef));
            assert_eq!(system.mem.read_u32(BLOCK + 0x180), Ok(0xaabb_ccdd));
        }
        assert_eq!(native.native_report(), (if reordered { 5 } else { 10 }, 0));
    }
}

#[test]
fn accounted_gx_indirect_tev_uses_eabi_stack_arguments_and_the_guest_wrapper() {
    use gx_registers::RegisterState;

    const PACK: u32 = 0x801c_7d90;
    const DIRECT: u32 = 0x801c_8130;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const STACK: u32 = STATE + 0x100;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const NOP: u32 = 0x6000_0000;
    const BLR: u32 = 0x4e80_0020;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let insert = |src, shift: i32, high: i32| {
        d(
            20,
            src,
            3,
            shift << 11 | (31 - high) << 6 | (31 - shift) << 1,
        )
    };
    let pack = [
        d(32, 12, 2, -0x4ef8),
        d(34, 0, 1, 11), // p9: the low byte of the first EABI stack slot.
        d(32, 11, 1, 12),
        d(14, 3, 3, 0x10),
        d(21, 3, 3, (24 << 11) | (7 << 1)),
        insert(4, 0, 1),
        insert(5, 2, 3),
        insert(6, 4, 6),
        insert(7, 9, 12),
        insert(8, 13, 15),
        insert(9, 16, 18),
        insert(10, 20, 20),
        insert(0, 19, 19),
        insert(11, 7, 8),
        d(15, 11, 0, 0xcc01),
        d(14, 10, 0, 0x61),
        d(38, 10, 11, -0x8000),
        d(36, 3, 11, -0x8000),
        d(14, 0, 0, 0),
        d(44, 0, 12, 2),
        NOP,
        NOP,
        NOP,
        NOP,
        NOP,
        BLR,
    ];
    let mut direct = vec![d(37, 1, 1, -0x20), 0x7c08_02a6, d(36, 0, 1, 0x24)];
    direct.extend((4..=10).map(|r| d(14, r, 0, 0)));
    direct.extend([d(36, 4, 1, 8), d(36, 4, 1, 12)]);
    let call_site = DIRECT + 4 * direct.len() as u32;
    direct.push(0x4800_0001 | (PACK.wrapping_sub(call_site) & 0x03ff_fffc));
    direct.extend([d(32, 0, 1, 0x24), 0x7c08_03a6, d(14, 1, 1, 0x20), NOP, BLR]);
    assert_eq!(direct.len(), 18);

    let calls = [
        (
            PACK,
            [
                5,
                0xabcd_0003,
                0xffff_0002,
                0x1234_0005,
                0xabcd_000b,
                0x3003,
                0x2006,
                0x8000_0001,
            ],
            0xa1b2_c3d5,
            0xffff_fff6,
            0x151e_775bu32,
        ),
        (
            DIRECT,
            [7, 6, 5, 4, 3, 2, 1, 99],
            0x5a5a_5a5a,
            0xa5a5_a5a5,
            0x1700_0000,
        ),
        (PACK, [16, 0, 0, 0, 0, 0, 0, 0], 0, 0, 0x2000_0000),
    ];

    let mut stream = vec![0; 30];
    for (_, _, _, _, word) in calls {
        stream.push(0x61);
        stream.extend(word.to_be_bytes());
    }
    let padding = 64 - stream.len();
    stream.resize(64, 0);
    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-tev-indirect-ppc");
        let mut native = fixture.boot("gx-tev-indirect-native");
        native.register_gx_register_state(PACK, RegisterState::SetTevIndirect);
        native.set_native_accounted(true, 8);
        let mut pack = pack;
        if reordered {
            pack[16..20].rotate_right(2);
        }
        for system in [&mut ppc, &mut native] {
            for (entry, code) in [(PACK, pack.as_slice()), (DIRECT, direct.as_slice())] {
                for (i, &word) in code.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            system.mem.write_u32(STACK + 0x10, 0xc0de_cafe).unwrap();
            system.mem.write_u32(STACK - 0x24, 0x1234_abcd).unwrap();
            system.mem.ram_mut(RAM, 96).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 64).unwrap();
            system.mem.write_u32(PI_WP, RING + 32).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[1] = STACK | 0x4000_0000;
            system.cpu.gpr[2] = R2;
        }
        for (entry, args, p9, p10, _) in calls {
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
                system.mem.write_u32(STACK + 8, p9).unwrap();
                system.mem.write_u32(STACK + 12, p10).unwrap();
                system.cpu.gpr[3..=10].copy_from_slice(&args);
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.cpu.gpr[1], STACK | 0x4000_0000);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0000));
                assert_eq!(system.mem.read_u32(STACK + 8), Ok(p9));
                assert_eq!(system.mem.read_u32(STACK + 12), Ok(p10));
                if entry == DIRECT {
                    assert_eq!(system.mem.read_u32(STACK - 0x20), Ok(STACK | 0x4000_0000));
                    assert_eq!(system.mem.read_u32(STACK - 0x18), Ok(0));
                    assert_eq!(system.mem.read_u32(STACK - 0x14), Ok(0));
                    assert_eq!(system.mem.read_u32(STACK + 4), Ok(PARK));
                }
            }
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        for system in [&mut ppc, &mut native] {
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
            assert_eq!(system.mem.ram(RAM + 32, 32), Some(&stream[..32]));
            assert_eq!(system.mem.ram(RAM, 32), Some(&stream[32..]));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(system.mem.read_u32(STACK + 0x10), Ok(0xc0de_cafe));
            assert_eq!(system.mem.read_u32(STACK - 0x24), Ok(0x1234_abcd));
        }
        assert_eq!(native.native_report(), (if reordered { 0 } else { 2 }, 0));
    }
}
