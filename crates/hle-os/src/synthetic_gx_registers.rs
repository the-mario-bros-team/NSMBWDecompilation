use super::*;

#[test]
fn accounted_gx_blend_mode_and_field_mask_preserve_store_order() {
    use gx_registers::{PixelState, RegisterState};

    const BLEND: u32 = 0x801c_8dc0;
    const FIELD: u32 = 0x801c_8ff0;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    const NOP: u32 = 0x6000_0000;
    let d = |op: u32, register: u32, base: u32, displacement: i32| {
        op << 26 | register << 21 | base << 16 | (displacement as u32 & 0xffff)
    };
    let field_op = |op, out, source, shift: i32, lo: i32, hi: i32| {
        d(
            op,
            source,
            out,
            shift << 11 | (31 - hi) << 6 | (31 - lo) << 1,
        )
    };
    let insert = |out, source, shift, lo, hi| field_op(20, out, source, shift, lo, hi);
    let pointer = d(32, 8, 2, -0x4ef8);
    let mut blend = [
        pointer,
        d(32, 9, 8, 0x220),
        field_op(21, 10, 9, 0, 16, 31),
        insert(10, 9, 0, 2, 4),
        insert(10, 3, 0, 0, 0),
        insert(10, 4, 8, 8, 10),
        insert(10, 5, 5, 5, 7),
        insert(10, 6, 12, 12, 15),
        d(14, 6, 3, -3),
        d(31, 6, 6, 26 << 1),
        insert(10, 6, 6, 11, 11),
        d(14, 6, 3, -2),
        d(31, 6, 6, 26 << 1),
        insert(10, 6, 28, 1, 1),
        d(14, 7, 0, 0x61),
        d(38, 7, 12, 0),
        d(36, 10, 12, 0),
        d(36, 10, 8, 0x220),
        d(44, 11, 8, 2),
        BLR,
    ];
    let field = [
        pointer,
        d(15, 9, 0, 0x4400),
        insert(9, 3, 1, 1, 1),
        insert(9, 4, 0, 0, 0),
        d(14, 7, 0, 0x61),
        d(15, 6, 0, 0xcc01),
        d(38, 7, 6, -0x8000),
        d(36, 9, 6, -0x8000),
        d(14, 7, 0, 0),
        d(44, 7, 8, 2),
        NOP,
        NOP,
        BLR,
    ];
    let blend_args = |mode| [mode, 0xffff_00f4, 0x0000_00ea, 0x8000_002e];
    let calls = [
        (BLEND, blend_args(0), 0x41ab_e45cu32),
        (BLEND, blend_args(1), 0x41ab_e45d),
        (BLEND, blend_args(2), 0x41ab_e45e),
        (BLEND, blend_args(3), 0x41ab_ec5d),
        (BLEND, blend_args(u32::MAX), 0x41ab_e45d),
        (FIELD, [3, 0xffff_0002, 0, 0], 0x4400_0002),
        (FIELD, [2, 0xffff_0007, 0, 0], 0x4400_0001),
    ];
    let mut fifo = vec![0; 30];
    for (_, _, word) in calls {
        fifo.push(0x61);
        fifo.extend(word.to_be_bytes());
    }
    let padding = 96 - fifo.len();
    fifo.resize(96, 0);
    let gpu_state = |port: &mut gx::thread::GpuPort| {
        let mut snapshot = Snap::saver();
        port.snap(&mut snapshot);
        snapshot.into_bytes()
    };
    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-blend-ppc");
        let mut native = fixture.boot("gx-blend-native");
        native.register_gx_register_state(BLEND, RegisterState::Pixel(PixelState::BlendMode));
        native.register_gx_register_state(FIELD, RegisterState::SetFieldMask);
        native.set_native_accounted(true, 12);
        if reordered {
            // Same final values, but the guest updates the cached word first.
            blend[15..18].rotate_right(1);
        }
        let mut oracle = gx::thread::GpuPort::default();
        let mut restore = Snap::loader(gpu_state(&mut ppc.hw.borrow_mut().gpu));
        oracle.snap(&mut restore);
        restore.finish().unwrap();
        oracle.feed(&fifo, &ppc.mem, &mut Vec::new());
        let expected_gpu = gpu_state(&mut oracle);

        for system in [&mut ppc, &mut native] {
            for (entry, code) in [(BLEND, blend.as_slice()), (FIELD, field.as_slice())] {
                for (i, &word) in code.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            for (addr, word) in [
                (SLOT, BLOCK | 0x4000_0000),
                (BLOCK + 4, 0x1122_3344),
                (BLOCK + 0x21c, 0xaabb_ccdd),
                (BLOCK + 0x220, 0x41ab_fefe),
                (BLOCK + 0x224, 0x42fe_abba),
            ] {
                system.mem.write_u32(addr, word).unwrap();
            }
            system.mem.ram_mut(RAM, 128).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 128).unwrap();
            system.mem.write_u32(PI_WP, RING).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[2] = R2;
            system.cpu.gpr[11] = 0;
            system.cpu.gpr[12] = FIFO;
            let mut cached = 0x41ab_fefe;
            for (i, (entry, args, word)) in calls.into_iter().enumerate() {
                system.mem.write_u32(BLOCK, 0xadde_4321).unwrap();
                system.cpu.gpr[3..7].copy_from_slice(&args);
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xadde_0000));
                if entry == BLEND {
                    cached = word;
                }
                assert_eq!(system.mem.read_u32(BLOCK + 0x220), Ok(cached));
                let written = (30 + 5 * (i + 1)) / 32 * 32;
                assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + written as u32));
                assert_eq!(system.mem.ram(RAM, written), Some(&fifo[..written]));
                assert_eq!(
                    system.mem.ram(RAM + written as u32, 32),
                    Some([0xa5; 32].as_slice())
                );
            }
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.ram(RAM, 96), Some(fifo.as_slice()));
            assert_eq!(system.mem.ram(RAM + 96, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), expected_gpu);
            assert_eq!(system.mem.read_u32(BLOCK + 4), Ok(0x1122_3344));
            assert_eq!(system.mem.read_u32(BLOCK + 0x21c), Ok(0xaabb_ccdd));
            assert_eq!(system.mem.read_u32(BLOCK + 0x224), Ok(0x42fe_abba));
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.native_report(), (if reordered { 2 } else { 7 }, 0));
    }
}

#[test]
fn accounted_gx_pixel_state_preserves_cached_bits_and_fifo_order() {
    use gx_registers::{PixelState, RegisterState};

    const COLOR: u32 = 0x801c_8e10;
    const ALPHA: u32 = 0x801c_8e40;
    const Z_MODE: u32 = 0x801c_8e70;
    const Z_COMP: u32 = 0x801c_8eb0;
    const DITHER: u32 = 0x801c_8f90;
    const DST_ALPHA: u32 = 0x801c_8fc0;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const STATE_BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    const REGISTERS: [(u32, u32); 4] = [
        (0x220, 0x41e2_bfe8),
        (0x224, 0x42f0_ffaa),
        (0x228, 0x40a5_ccaa),
        (0x22c, 0x43f2_17d9),
    ];
    let d = |op: u32, reg: u32, base: u32, offset: i32| {
        op << 26 | reg << 21 | base << 16 | (offset as u32 & 0xffff)
    };
    let insert = |source, low, high, shift| {
        d(
            20,
            source,
            9,
            (shift << 11) | ((31 - high) << 6) | ((31 - low) << 1),
        )
    };
    let fixture = DiscFixture::new();
    for (watched, changed) in [(false, false), (true, false), (false, true)] {
        let cases = [
            (
                COLOR,
                0,
                [0xffff_fffe, 0, 0],
                0x41e2_bfe0,
                vec![insert(3, 3, 3, 3)],
            ),
            (
                ALPHA,
                0,
                [0xf000_0001, 0, 0],
                0x41e2_bff0,
                vec![insert(3, 4, 4, 4)],
            ),
            (
                Z_MODE,
                2,
                [0xffff_fffd, 0xa5a5_000e, 0x8000_0003],
                0x40a5_ccbd,
                vec![insert(3, 0, 0, 0), insert(4, 1, 3, 1), insert(5, 4, 4, 4)],
            ),
            (Z_COMP, 3, [2, 0, 0], 0x43f2_1799, vec![insert(3, 6, 6, 6)]),
            (
                DITHER,
                0,
                [0x8000_0001, 0, 0],
                if changed { 0x41e2_bff0 } else { 0x41e2_bff4 },
                vec![insert(3, 2, 2, if changed { 1 } else { 2 })],
            ),
            (
                DST_ALPHA,
                1,
                [2, 0x1234_565b, 0],
                0x42f0_fe5b,
                vec![insert(3, 8, 8, 8), insert(4, 0, 7, 0)],
            ),
        ];
        let mut ppc = fixture.boot("gx-pixel-ppc");
        let mut native = fixture.boot("gx-pixel-native");
        for (entry, setting) in [
            (COLOR, PixelState::ColorUpdate),
            (ALPHA, PixelState::AlphaUpdate),
            (Z_MODE, PixelState::ZMode),
            (Z_COMP, PixelState::ZCompareLocation),
            (DITHER, PixelState::Dither),
            (DST_ALPHA, PixelState::DestinationAlpha),
        ] {
            native.register_gx_register_state(entry, RegisterState::Pixel(setting));
        }
        native.set_native_accounted(true, 8);
        if watched {
            native.blocks.add_stops(&[Z_MODE + 4]);
            native.gx_trace_sites = vec![Z_MODE + 4];
        }
        let mut fifo = vec![0; 30];
        for (_, _, _, word, _) in &cases {
            fifo.push(0x61);
            fifo.extend(u32::to_be_bytes(*word));
        }
        let padding = 64 - fifo.len();
        fifo.resize(64, 0);
        let gpu_state = |port: &mut gx::thread::GpuPort| {
            let mut snapshot = Snap::saver();
            port.snap(&mut snapshot);
            snapshot.into_bytes()
        };
        let mut oracle = gx::thread::GpuPort::default();
        let mut restore = Snap::loader(gpu_state(&mut ppc.hw.borrow_mut().gpu));
        oracle.snap(&mut restore);
        restore.finish().unwrap();
        oracle.feed(&fifo, &ppc.mem, &mut Vec::new());
        let expected_gpu = gpu_state(&mut oracle);
        for system in [&mut ppc, &mut native] {
            for (entry, reg, _, _, insertions) in &cases {
                let address = REGISTERS[*reg].0 as i32;
                let mut code = vec![d(32, 8, 2, -0x4ef8), d(32, 9, 8, address)];
                code.extend_from_slice(insertions);
                code.push(d(36, 9, 8, address));
                if *entry == Z_COMP {
                    code.push(d(32, 9, 8, address));
                }
                code.extend([
                    d(15, 6, 0, 0xcc01),
                    d(14, 7, 0, 0x61),
                    d(38, 7, 6, -0x8000),
                    d(36, 9, 6, -0x8000),
                    d(14, 7, 0, 0),
                    d(44, 7, 8, 2),
                    BLR,
                ]);
                for (i, word) in code.into_iter().enumerate() {
                    system.mem.write_u32(*entry + 4 * i as u32, word).unwrap();
                }
            }
            for (off, word) in REGISTERS {
                system.mem.write_u32(STATE_BLOCK + off, word).unwrap();
            }
            for (addr, word) in [
                (SLOT, STATE_BLOCK | 0x4000_0000),
                (STATE_BLOCK + 4, 0x1122_3344),
                (STATE_BLOCK + 0x21c, 0xaabb_ccdd),
                (STATE_BLOCK + 0x230, 0xfe01_2233),
            ] {
                system.mem.write_u32(addr, word).unwrap();
            }
            system.mem.ram_mut(RAM, 96).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 96).unwrap();
            system.mem.write_u32(PI_WP, RING).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[2] = R2;
            let mut expected_regs = REGISTERS;
            for (entry, reg, args, word, _) in &cases {
                system.mem.write_u32(STATE_BLOCK, 0xadde_0001).unwrap();
                system.cpu.gpr[3..6].copy_from_slice(args);
                system.cpu.pc = *entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(STATE_BLOCK), Ok(0xadde_0000));
                expected_regs[*reg].1 = *word;
                for (off, expected) in expected_regs {
                    assert_eq!(system.mem.read_u32(STATE_BLOCK + off), Ok(expected));
                }
                assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
                assert_eq!(system.mem.ram(RAM, 32), Some(&fifo[..32]));
                assert_eq!(system.mem.ram(RAM + 32, 32), Some([0xa5; 32].as_slice()));
            }
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.ram(RAM, 64), Some(fifo.as_slice()));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), expected_gpu);
            assert_eq!(system.mem.read_u32(STATE_BLOCK + 4), Ok(0x1122_3344));
            assert_eq!(system.mem.read_u32(STATE_BLOCK + 0x21c), Ok(0xaabb_ccdd));
            assert_eq!(system.mem.read_u32(STATE_BLOCK + 0x230), Ok(0xfe01_2233));
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(
            native.native_report(),
            (6 - u64::from(watched || changed), 0)
        );
    }
}

#[test]
fn accounted_gx_clip_and_matrix_indices_preserve_cp_and_xf_packets() {
    use gx_registers::RegisterState;

    const CLIP: u32 = 0x801c_9d60;
    const INDEX: u32 = 0x801c_9d90;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const GX_STATE: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    const A: u32 = 0x1423_4567;
    const B: u32 = 0x8952_3412;
    const RAW_CLIP: u32 = 0x8040_0018;
    let d = |op: u32, reg: u32, base: u32, offset: i32| {
        op << 26 | reg << 21 | base << 16 | (offset as u32 & 0xffff)
    };
    let load_state = d(32, 8, 2, -0x4ef8);
    let clip = [
        load_state,
        d(15, 6, 0, 0xcc01),
        d(14, 7, 0, 0x10),
        d(38, 7, 6, -0x8000),
        d(14, 7, 0, 0x1005),
        d(36, 7, 6, -0x8000),
        d(36, 3, 6, -0x8000),
        d(14, 7, 0, 1),
        d(44, 7, 8, 2),
        BLR,
    ];
    let mut indices = vec![
        load_state,
        d(11, 0, 3, 5),
        0x4080_0014, // bge to the B register set
        d(14, 9, 0, 0x30),
        d(14, 10, 0, 0x1018),
        d(14, 11, 8, 0x80),
        0x4800_0010, // b to the shared write sequence
        d(14, 9, 0, 0x40),
        d(14, 10, 0, 0x1019),
        d(14, 11, 8, 0x84),
        d(15, 6, 0, 0xcc01),
        d(14, 7, 0, 8),
        d(38, 7, 6, -0x8000),
        d(38, 9, 6, -0x8000),
        d(32, 12, 11, 0),
        d(36, 12, 6, -0x8000),
        d(14, 7, 0, 0x10),
        d(38, 7, 6, -0x8000),
        d(36, 10, 6, -0x8000),
        d(32, 12, 11, 0),
        d(36, 12, 6, -0x8000),
        d(14, 7, 0, 1),
        d(44, 7, 8, 2),
    ];
    indices.resize(33, 0x6000_0000);
    indices.push(BLR);
    let fixture = DiscFixture::new();
    for watched in [false, true] {
        let mut ppc = fixture.boot("gx-registers-ppc");
        let mut native = fixture.boot("gx-registers-native");
        native.register_gx_register_state(CLIP, RegisterState::SetClipMode);
        native.register_gx_register_state(INDEX, RegisterState::SetMatrixIndex);
        native.set_native_accounted(true, 8);
        if watched {
            native.blocks.add_stops(&[CLIP + 8]);
            native.gx_trace_sites = vec![CLIP + 8];
        }
        let mut fifo = vec![0; 30];
        fifo.push(0x10);
        fifo.extend(0x1005u32.to_be_bytes());
        fifo.extend(RAW_CLIP.to_be_bytes());
        for (cp, xf, value) in [(0x30, 0x1018u32, A), (0x40, 0x1019, B)] {
            fifo.extend([0x08, cp]);
            fifo.extend(value.to_be_bytes());
            fifo.push(0x10);
            fifo.extend(xf.to_be_bytes());
            fifo.extend(value.to_be_bytes());
        }
        let padding = 96 - fifo.len();
        fifo.resize(96, 0);
        let gpu_state = |port: &mut gx::thread::GpuPort| {
            let mut snapshot = Snap::saver();
            port.snap(&mut snapshot);
            snapshot.into_bytes()
        };
        let mut oracle = gx::thread::GpuPort::default();
        let mut restore = Snap::loader(gpu_state(&mut ppc.hw.borrow_mut().gpu));
        oracle.snap(&mut restore);
        restore.finish().unwrap();
        oracle.feed(&fifo, &ppc.mem, &mut Vec::new());
        let expected_gpu = gpu_state(&mut oracle);

        for system in [&mut ppc, &mut native] {
            for (entry, instructions) in [(CLIP, clip.as_slice()), (INDEX, indices.as_slice())] {
                for (i, &word) in instructions.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            for (address, word) in [
                (SLOT, GX_STATE | 0x4000_0000),
                (GX_STATE, 0x3629_1100),
                (GX_STATE + 4, 0x1122_3344),
                (GX_STATE + 0x80, A),
                (GX_STATE + 0x84, B),
            ] {
                system.mem.write_u32(address, word).unwrap();
            }
            system.mem.ram_mut(RAM, 128).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 128).unwrap();
            system.mem.write_u32(PI_WP, RING).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[2] = R2;
            let call = |system: &mut System, pc, arg| {
                system.mem.write_u16(GX_STATE + 2, 0x1100).unwrap();
                system.cpu.gpr[3] = arg;
                system.cpu.pc = pc;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(GX_STATE), Ok(0x3629_0001));
            };
            call(system, CLIP, RAW_CLIP);
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
            assert_eq!(system.mem.ram(RAM, 32), Some(&fifo[..32]));
            call(system, INDEX, (-1i32) as u32);
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
            call(system, INDEX, 5);
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 64));
            assert_eq!(system.mem.ram(RAM, 64), Some(&fifo[..64]));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.ram(RAM, 96), Some(fifo.as_slice()));
            assert_eq!(system.mem.ram(RAM + 96, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), expected_gpu);
            assert_eq!(system.mem.read_u32(GX_STATE + 4), Ok(0x1122_3344));
            assert_eq!(system.mem.read_u32(GX_STATE + 0x80), Ok(A));
            assert_eq!(system.mem.read_u32(GX_STATE + 0x84), Ok(B));
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.native_report(), (3 - u64::from(watched), 0));
    }
}

#[test]
fn accounted_gx_alpha_compare_and_z_texture_match_powerpc_packets() {
    const ALPHA: u32 = 0x801c_86c0;
    const ZTEX: u32 = 0x801c_8700;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const STACK: u32 = STATE + 0x100;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    const NOP: u32 = 0x6000_0000;

    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let insert = |out, source, shift: i32, lo: i32, hi: i32| {
        d(
            20,
            source,
            out,
            shift << 11 | (31 - hi) << 6 | (31 - lo) << 1,
        )
    };
    let branch = |at: u32, target: u32| 0x4800_0000 | ((target - at) * 4);
    let conditional = |condition, at: u32, target: u32| condition | ((target - at) * 4);

    let state = d(32, 8, 2, -0x4ef8);
    let fifo_base = d(15, 12, 0, 0xcc01);
    let cmd = d(14, 10, 0, 0x61);
    let send_cmd = d(38, 10, 12, -0x8000);
    let send_word = |src| d(36, src, 12, -0x8000);
    let zero = d(14, 0, 0, 0);
    let ack = d(44, 0, 8, 2);
    let alpha = [
        state,
        fifo_base,
        cmd,
        d(15, 9, 0, 0xf300),
        insert(9, 3, 16, 16, 18),
        insert(9, 4, 0, 0, 7),
        insert(9, 5, 22, 22, 23),
        insert(9, 6, 19, 19, 21),
        insert(9, 7, 8, 8, 15),
        send_cmd,
        send_word(9),
        zero,
        ack,
        BLR,
    ];
    let ztex = [
        state,
        fifo_base,
        cmd,
        d(15, 11, 0, 0xf400),
        insert(11, 5, 0, 0, 23),
        send_cmd,
        send_word(11),
        d(11, 0, 4, 0x13),
        conditional(0x4182_0000, 8, 16), // beq: Z16
        conditional(0x4181_0000, 9, 13), // bgt: check Z24
        d(11, 0, 4, 0x11),
        conditional(0x4182_0000, 11, 18), // beq: Z8
        branch(12, 20),
        d(11, 0, 4, 0x16),
        conditional(0x4182_0000, 14, 20),
        branch(15, 20),
        d(14, 9, 0, 1),
        branch(17, 21),
        d(14, 9, 0, 0),
        branch(19, 21),
        d(14, 9, 0, 2),
        d(25, 9, 9, 0xf500),
        insert(9, 3, 2, 2, 3),
        send_cmd,
        send_word(9),
        zero,
        ack,
        NOP,
        NOP,
        NOP,
        NOP,
        NOP,
        BLR,
    ];
    let calls: [(u32, [u32; 5], &[u32]); 6] = [
        (
            ALPHA,
            [
                0xffff_0005,
                0x8888_00a7,
                0xf000_0002,
                0xdead_0003,
                0x9876_006c,
            ],
            &[0xf39d_6ca7],
        ),
        (ALPHA, [0; 5], &[0xf300_0000]),
        (
            ZTEX,
            [0xabcd_0001, 0x11, 0xffab_cdef, 0, 0],
            &[0xf4ab_cdef, 0xf500_0004],
        ),
        (
            ZTEX,
            [2, 0x13, 0xfeed_4321, 0, 0],
            &[0xf4ed_4321, 0xf500_0009],
        ),
        (
            ZTEX,
            [0x8000_0003, 0x16, 0xab00_0000, 0, 0],
            &[0xf400_0000, 0xf500_000e],
        ),
        (
            ZTEX,
            [0, u32::MAX, 0x1234_5678, 0, 0],
            &[0xf434_5678, 0xf500_0002],
        ),
    ];
    let mut fifo = vec![0; 30];
    for (_, _, packets) in calls {
        for word in packets {
            fifo.push(0x61);
            fifo.extend(word.to_be_bytes());
        }
    }
    let padding = 96 - fifo.len();
    fifo.resize(96, 0);

    let gpu_state = |port: &mut gx::thread::GpuPort| {
        let mut snapshot = Snap::saver();
        port.snap(&mut snapshot);
        snapshot.into_bytes()
    };
    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-alpha-ztex-ppc");
        let mut native = fixture.boot("gx-alpha-ztex-native");
        native.register_gx_register_state(ALPHA, gx_registers::RegisterState::SetAlphaCompare);
        native.register_gx_register_state(ZTEX, gx_registers::RegisterState::SetZTexture);
        native.set_native_accounted(true, 12);

        let mut oracle = gx::thread::GpuPort::default();
        let mut restore = Snap::loader(gpu_state(&mut ppc.hw.borrow_mut().gpu));
        oracle.snap(&mut restore);
        restore.finish().unwrap();
        oracle.feed(&fifo, &ppc.mem, &mut Vec::new());
        let expected_gpu = gpu_state(&mut oracle);

        let mut alpha = alpha;
        if reordered {
            alpha[9..13].rotate_left(2); // Acknowledge before issuing the packet.
        }
        for system in [&mut ppc, &mut native] {
            for (entry, body) in [(ALPHA, alpha.as_slice()), (ZTEX, ztex.as_slice())] {
                for (index, &word) in body.iter().enumerate() {
                    system
                        .mem
                        .write_u32(entry + 4 * index as u32, word)
                        .unwrap();
                }
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            system.mem.write_u32(BLOCK + 4, 0xaabb_ccdd).unwrap();
            system.mem.ram_mut(STACK - 8, 16).unwrap().fill(0x3f);
            system.mem.ram_mut(RAM, 128).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 128).unwrap();
            system.mem.write_u32(PI_WP, RING + 96).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[1] = STACK;
            system.cpu.gpr[2] = R2;
        }
        for (entry, args, _) in calls {
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
                system.cpu.gpr[3..=7].copy_from_slice(&args);
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0000));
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
            assert_eq!(system.mem.ram(STACK - 8, 16), Some([0x3f; 16].as_slice()));
            assert_eq!(system.mem.read_u32(BLOCK + 4), Ok(0xaabb_ccdd));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), expected_gpu);
        }
        assert_eq!(native.native_report(), (if reordered { 4 } else { 6 }, 0));
    }
}

#[test]
fn accounted_gx_tev_stages_preserve_each_other_and_the_fifo_order() {
    use gx_registers::{RegisterState, TevState};

    const COLOR_IN: u32 = 0x801c_82f0;
    const ALPHA_IN: u32 = 0x801c_8330;
    const COLOR_OP: u32 = 0x801c_8370;
    const ALPHA_OP: u32 = 0x801c_83d0;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let field = |op, out, src, shift: i32, first: i32, last: i32| {
        d(
            op,
            src,
            out,
            shift << 11 | (31 - last) << 6 | (31 - first) << 1,
        )
    };
    let insert = |src, shift, first, last| field(20, 9, src, shift, first, last);
    let slot = d(32, 11, 2, -0x4ef8);
    let stage_index = field(21, 10, 3, 2, 2, 31);
    let cache_load = d(31, 9, 12, (10 << 11) | (23 << 1));
    let cache_store = d(31, 9, 12, (10 << 11) | (151 << 1));
    let fifo_base = d(15, 6, 0, 0xcc01);
    let cmd = d(14, 7, 0, 0x61);
    let send_cmd = d(38, 7, 6, -0x8000);
    let send_word = d(36, 9, 6, -0x8000);
    let zero = d(14, 0, 0, 0);
    let ack = d(44, 0, 11, 2);
    let inputs = |offset, shift, bits| {
        [
            slot,
            stage_index,
            d(14, 12, 11, offset),
            cache_load,
            insert(4, shift + 3 * bits, shift + 3 * bits, shift + 4 * bits - 1),
            insert(5, shift + 2 * bits, shift + 2 * bits, shift + 3 * bits - 1),
            insert(6, shift + bits, shift + bits, shift + 2 * bits - 1),
            insert(7, shift, shift, shift + bits - 1),
            fifo_base,
            cmd,
            send_cmd,
            send_word,
            cache_store,
            zero,
            ack,
            BLR,
        ]
    };
    let operation = |offset| {
        [
            slot,
            stage_index,
            d(14, 12, 11, offset),
            cache_load,
            d(11, 0, 4, 2),
            0x4080_0010, // bge to comparison selector
            insert(5, 16, 16, 17),
            insert(6, 20, 20, 21),
            0x4800_000c, // b to shared fields
            d(25, 9, 9, 3),
            insert(4, 19, 20, 21),
            insert(4, 18, 18, 18),
            insert(7, 19, 19, 19),
            insert(8, 22, 22, 23),
            fifo_base,
            cmd,
            send_cmd,
            send_word,
            cache_store,
            zero,
            ack,
            BLR,
        ]
    };
    let color_in = inputs(0x180, 0, 4);
    let alpha_in = inputs(0x1c0, 4, 3);
    let color_op = operation(0x180);
    let alpha_op = operation(0x1c0);
    let calls = [
        (
            COLOR_IN,
            [0, 0x1234_000e, 0xf000_0002, 0x8000_000d, 0x1234_0128, 0],
            0x180,
            0xc0a5_e2d8u32,
        ),
        (
            ALPHA_IN,
            [15, 0xf000_0006, 0x0010_0007, 0x8000_0003, 0x1234_0004, 0],
            0x1fc,
            0xdfb2_ddcd,
        ),
        (COLOR_OP, [0, 1, 2, 3, 1, 2], 0x180, 0xc0be_e2d8),
        (
            ALPHA_OP,
            [15, 0xd, 0xf000_0000, u32::MAX, 0, 3],
            0x1fc,
            0xdfe7_ddcd,
        ),
        (COLOR_OP, [15, 0x8000_0000, 1, 2, 0, 0], 0x1bc, 0xde21_2222),
        (ALPHA_IN, [0, 1, 2, 3, 4, 0], 0x1c0, 0xc131_29cb),
    ];
    let mut fifo = vec![0; 30];
    for (_, _, _, word) in calls {
        fifo.push(0x61);
        fifo.extend(word.to_be_bytes());
    }
    let padding = 64 - fifo.len();
    fifo.resize(64, 0);

    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-tev-ppc");
        let mut native = fixture.boot("gx-tev-native");
        for (entry, setting) in [
            (COLOR_IN, TevState::ColorInputs),
            (ALPHA_IN, TevState::AlphaInputs),
            (COLOR_OP, TevState::ColorOp),
            (ALPHA_OP, TevState::AlphaOp),
        ] {
            native.register_gx_register_state(entry, RegisterState::Tev(setting));
        }
        native.set_native_accounted(true, 12);
        let mut color_in = color_in;
        if reordered {
            color_in[10..13].rotate_right(1);
        }
        for system in [&mut ppc, &mut native] {
            for (entry, code) in [
                (COLOR_IN, color_in.as_slice()),
                (ALPHA_IN, alpha_in.as_slice()),
                (COLOR_OP, color_op.as_slice()),
                (ALPHA_OP, alpha_op.as_slice()),
            ] {
                for (i, &word) in code.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            for (offset, word) in [
                (0x180, 0xc0a5_1234),
                (0x184, 0xc0de_cafe),
                (0x1bc, 0xde4e_2222),
                (0x1c0, 0xc131_567b),
                (0x1f8, 0x1234_abcd),
                (0x1fc, 0xdfb2_999d),
            ] {
                system.mem.write_u32(BLOCK + offset, word).unwrap();
            }
            system.mem.ram_mut(RAM, 128).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 96).unwrap();
            system.mem.write_u32(PI_WP, RING + 64).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[2] = R2;
        }
        for (pc, args, offset, word) in calls {
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
                system.cpu.gpr[3..=8].copy_from_slice(&args);
                system.cpu.pc = pc;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0000));
                assert_eq!(system.mem.read_u32(BLOCK + offset), Ok(word));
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
            assert_eq!(system.mem.ram(RAM + 64, 32), Some(&fifo[..32]));
            assert_eq!(system.mem.ram(RAM, 32), Some(&fifo[32..]));
            assert_eq!(system.mem.ram(RAM + 32, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(system.mem.read_u32(BLOCK + 0x184), Ok(0xc0de_cafe));
            assert_eq!(system.mem.read_u32(BLOCK + 0x1f8), Ok(0x1234_abcd));
        }
        assert_eq!(native.native_report(), (if reordered { 5 } else { 6 }, 0));
    }
}

#[test]
fn accounted_gx_line_point_and_texture_offsets_keep_neighboring_state() {
    use gx_registers::{PixelState, RegisterState};

    const LINE: u32 = 0x801c_57a0;
    const POINT: u32 = 0x801c_57e0;
    const OFFSET: u32 = 0x801c_5820;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let field = |op, out, src, shift: i32, bits: i32| {
        d(
            op,
            src,
            out,
            shift << 11 | (32 - shift - bits) << 6 | (31 - shift) << 1,
        )
    };
    let insert = |src, shift, bits| field(20, 9, src, shift, bits);
    let load_state = d(32, 8, 2, -0x4ef8);
    let load_lp = d(32, 9, 8, 0x7c);
    let fifo_base = d(15, 6, 0, 0xcc01);
    let cmd = d(14, 7, 0, 0x61);
    let send_cmd = d(38, 7, 6, -0x8000);
    let send_word = d(36, 9, 6, -0x8000);
    let zero = d(14, 0, 0, 0);
    let ack = d(44, 0, 8, 2);
    let size = |shift, offset_shift| {
        [
            load_state,
            load_lp,
            insert(3, shift, 8),
            insert(4, offset_shift, 3),
            d(36, 9, 8, 0x7c),
            fifo_base,
            cmd,
            send_cmd,
            load_lp,
            send_word,
            zero,
            ack,
            BLR,
        ]
    };
    let line = size(0, 16);
    let point = size(8, 19);
    let offset = [
        load_state,
        field(21, 7, 3, 2, 30),
        d(14, 10, 8, 0x108),
        d(31, 9, 10, (7 << 11) | (23 << 1)),
        insert(4, 18, 1),
        insert(5, 19, 1),
        d(31, 9, 10, (7 << 11) | (151 << 1)),
        fifo_base,
        cmd,
        send_cmd,
        send_word,
        zero,
        ack,
        0x6000_0000,
        BLR,
    ];
    let calls = [
        (LINE, [0xdead_001b, 0xfeab_0005, 0], 0x7c, 0x22cd_531bu32),
        (POINT, [0xaf80_0012, 0x1234_56ff, 0], 0x7c, 0x22fd_121b),
        (OFFSET, [0, 2, 0x1000_0003], 0x108, 0x3008_abcd),
        (OFFSET, [7, 1, 2], 0x124, 0x3e94_3210),
        (OFFSET, [u32::MAX, 1, 1], 0x104, 0x2e8c_7777),
        (LINE, [4, 0, 0], 0x7c, 0x22f8_1204),
    ];
    let mut fifo = vec![0; 30];
    for (_, _, _, word) in calls {
        fifo.push(0x61);
        fifo.extend(word.to_be_bytes());
    }
    let padding = 64 - fifo.len();
    fifo.resize(64, 0);

    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("gx-line-point-ppc");
    let mut native = fixture.boot("gx-line-point-native");
    for (entry, setting) in [
        (LINE, RegisterState::Pixel(PixelState::LineWidth)),
        (POINT, RegisterState::Pixel(PixelState::PointSize)),
        (OFFSET, RegisterState::EnableTexOffsets),
    ] {
        native.register_gx_register_state(entry, setting);
    }
    native.set_native_accounted(true, 12);
    for system in [&mut ppc, &mut native] {
        for (entry, code) in [
            (LINE, line.as_slice()),
            (POINT, point.as_slice()),
            (OFFSET, offset.as_slice()),
        ] {
            for (i, &word) in code.iter().enumerate() {
                system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
            }
        }
        system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
        for (offset, word) in [
            (0x7c, 0x22ce_537a),
            (0x80, 0xc0de_cafe),
            (0x104, 0x2e88_7777),
            (0x108, 0x3004_abcd),
            (0x10c, 0x1122_3344),
            (0x124, 0x3e9c_3210),
            (0x128, 0x1234_abcd),
        ] {
            system.mem.write_u32(BLOCK + offset, word).unwrap();
        }
        system.mem.ram_mut(RAM, 128).unwrap().fill(0xa5);
        system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
        system.mem.write_u32(0xcc00_300c, RING).unwrap();
        system.mem.write_u32(0xcc00_3010, RING + 96).unwrap();
        system.mem.write_u32(PI_WP, RING + 64).unwrap();
        for _ in 0..30 {
            system.mem.write_u8(FIFO, 0).unwrap();
        }
        system.cpu.gpr[2] = R2;
    }
    for (pc, args, offset, word) in calls {
        for system in [&mut ppc, &mut native] {
            system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
            system.cpu.gpr[3..=5].copy_from_slice(&args);
            system.cpu.pc = pc;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0000));
            assert_eq!(system.mem.read_u32(BLOCK + offset), Ok(word));
            assert_ne!(system.mem.read_u32(BLOCK + 0x7c).unwrap() & (1 << 22), 0);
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
        assert_eq!(system.mem.ram(RAM + 64, 32), Some(&fifo[..32]));
        assert_eq!(system.mem.ram(RAM, 32), Some(&fifo[32..]));
        assert_eq!(system.mem.ram(RAM + 32, 32), Some([0xa5; 32].as_slice()));
        assert_eq!(system.mem.read_u32(BLOCK + 0x80), Ok(0xc0de_cafe));
        assert_eq!(system.mem.read_u32(BLOCK + 0x10c), Ok(0x1122_3344));
        assert_eq!(system.mem.read_u32(BLOCK + 0x128), Ok(0x1234_abcd));
    }
    assert_eq!(native.native_report(), (5, 0));
}

#[test]
fn accounted_gx_general_mode_updates_cache_and_defers_the_fifo_write() {
    use gx_registers::{GeneralMode, RegisterState};

    const TEXGENS: u32 = 0x801c_4a20;
    const CULL: u32 = 0x801c_5860;
    const CHANNELS: u32 = 0x801c_6ac0;
    const INDIRECT: u32 = 0x801c_8110;
    const TEV: u32 = 0x801c_88f0;
    const PUBLISH: u32 = 0x801c_a000;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let insert = |src, shift: i32, first: i32, last: i32| {
        d(
            20,
            src,
            9,
            shift << 11 | (31 - last) << 6 | (31 - first) << 1,
        )
    };
    let state = d(32, 8, 2, -0x4ef8);
    let load_mode = d(32, 9, 8, 0x254);
    let store_mode = d(36, 9, 8, 0x254);
    let load_dirty = d(32, 10, 8, 0x5fc);
    let store_dirty = d(36, 10, 8, 0x5fc);
    let set_general_dirty = d(24, 10, 10, 4);
    let set_count = |shift, bits, dirty_high| {
        [
            state,
            load_mode,
            insert(3, shift, shift, shift + bits - 1),
            store_mode,
            load_dirty,
            set_general_dirty,
            d(25, 10, 10, dirty_high),
            store_dirty,
            BLR,
        ]
    };
    let texgens = set_count(0, 4, 0x0200);
    let channels = set_count(4, 3, 0x0100);
    let cull = [
        state,
        load_mode,
        insert(3, 13, 14, 14),
        insert(3, 15, 15, 15),
        store_mode,
        load_dirty,
        set_general_dirty,
        store_dirty,
        0x6000_0000,
        BLR,
    ];
    let indirect = [
        state,
        load_mode,
        insert(3, 16, 16, 18),
        store_mode,
        load_dirty,
        d(24, 10, 10, 6),
        store_dirty,
        BLR,
    ];
    let tev = [
        state,
        load_mode,
        d(14, 7, 3, -1),
        insert(7, 10, 10, 13),
        store_mode,
        load_dirty,
        set_general_dirty,
        store_dirty,
        BLR,
    ];
    // A separate PowerPC consumer publishes the cached BP word.
    let publish = [
        state,
        load_mode,
        d(15, 6, 0, 0xcc01),
        d(14, 7, 0, 0x61),
        d(38, 7, 6, -0x8000),
        d(36, 9, 6, -0x8000),
        BLR,
    ];
    let calls = [
        (TEXGENS, 0xffff_fff6, 0x00a8_8286, 0x6200_0045),
        (CULL, 0x0000_0002, 0x00a8_4286, 0x6200_0045),
        (CHANNELS, 0x8000_0005, 0x00a8_42d6, 0x6300_0045),
        (INDIRECT, 0xdead_be87, 0x00af_42d6, 0x6300_0047),
        (TEV, 0x0000_0000, 0x00af_7ed6, 0x6300_0047),
        (TEV, 0x8000_000a, 0x00af_66d6, 0x6300_0047),
    ];
    let mut stream = [0; 64];
    stream[30..35].copy_from_slice(&[0x61, 0x00, 0xaf, 0x66, 0xd6]);

    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-general-mode-ppc");
        let mut native = fixture.boot("gx-general-mode-native");
        for (entry, setting) in [
            (TEXGENS, GeneralMode::NumTexGens),
            (CULL, GeneralMode::CullMode),
            (CHANNELS, GeneralMode::NumChans),
            (INDIRECT, GeneralMode::NumIndStages),
            (TEV, GeneralMode::NumTevStages),
        ] {
            native.register_gx_register_state(entry, RegisterState::GeneralMode(setting));
        }
        native.set_native_accounted(true, 16);
        let mut texgens = texgens;
        if reordered {
            texgens[3..8].rotate_left(1);
        }
        for system in [&mut ppc, &mut native] {
            for (entry, instructions) in [
                (TEXGENS, texgens.as_slice()),
                (CULL, cull.as_slice()),
                (CHANNELS, channels.as_slice()),
                (INDIRECT, indirect.as_slice()),
                (TEV, tev.as_slice()),
                (PUBLISH, publish.as_slice()),
            ] {
                for (i, &word) in instructions.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            for (offset, value) in [
                (0, 0xffed_1234),
                (0x250, 0x0bad_cafe),
                (0x254, 0x00a8_8280),
                (0x258, 0x1122_3344),
                (0x5f8, 0xaabb_ccdd),
                (0x5fc, 0x6000_0041),
            ] {
                system.mem.write_u32(BLOCK + offset, value).unwrap();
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
        for (entry, arg, mode, dirty) in calls {
            for system in [&mut ppc, &mut native] {
                system.cpu.gpr[3] = arg;
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_1234));
                assert_eq!(system.mem.read_u32(BLOCK + 0x254), Ok(mode));
                assert_eq!(system.mem.read_u32(BLOCK + 0x5fc), Ok(dirty));
            }
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        for system in [&mut ppc, &mut native] {
            assert_eq!(system.mem.ram(RAM, 96), Some([0xa5; 96].as_slice()));
            system.cpu.pc = PUBLISH;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            for _ in 0..29 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
            assert_eq!(system.mem.ram(RAM + 32, 32), Some(&stream[..32]));
            assert_eq!(system.mem.ram(RAM, 32), Some(&stream[32..]));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(system.mem.read_u32(BLOCK + 0x250), Ok(0x0bad_cafe));
            assert_eq!(system.mem.read_u32(BLOCK + 0x258), Ok(0x1122_3344));
            assert_eq!(system.mem.read_u32(BLOCK + 0x5f8), Ok(0xaabb_ccdd));
        }
        assert_eq!(native.native_report(), (if reordered { 5 } else { 6 }, 0));
    }
}

#[test]
fn accounted_gx_tev_color_upload_preserves_each_required_bp_packet() {
    use gx_registers::{RegisterState, TevColor};

    const RGBA8: u32 = 0x801c_8430;
    const SIGNED10: u32 = 0x801c_8490;
    const KONST: u32 = 0x801c_8500;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const SOURCE: u32 = STATE + 0x5700;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let field = |op, dst, src, shift: i32, first: i32, last: i32| {
        d(
            op,
            src,
            dst,
            shift << 11 | (31 - last) << 6 | (31 - first) << 1,
        )
    };
    let with_bp_address = |reg| d(31, reg, reg, (5 << 11) | (444 << 1));
    let write_marker = [d(14, 0, 0, 0), d(44, 0, 8, 2), 0x4e80_0020];
    let body = |signed, konst| {
        let mut words = vec![d(32, 8, 2, -0x4ef8), d(32, 12, 4, 0)];
        if signed {
            words.push(d(32, 9, 4, 4));
        }
        words.extend([d(14, 5, 3, 0x70), field(21, 5, 5, 25, 24, 31)]);
        if konst {
            words.push(d(25, 5, 5, 0x0080));
        }
        let (red_shift, blue_shift, green_shift, low_last, high_last, second_src) = if signed {
            (16, 16, 12, 10, 22, 9)
        } else {
            (8, 24, 28, 7, 19, 12)
        };
        words.extend([
            field(21, 10, 12, red_shift, 0, low_last),
            field(20, 10, second_src, 12, 12, high_last),
            with_bp_address(10),
            d(25, 5, 5, 0x0100),
            field(21, 7, second_src, blue_shift, 0, low_last),
            field(20, 7, 12, green_shift, 12, high_last),
            with_bp_address(7),
            d(15, 11, 0, 0xcc01),
            d(14, 6, 0, 0x61),
            d(38, 6, 11, -0x8000),
            d(36, 10, 11, -0x8000),
        ]);
        for _ in 0..if konst { 1 } else { 3 } {
            words.extend([d(38, 6, 11, -0x8000), d(36, 7, 11, -0x8000)]);
        }
        if konst {
            words.extend([0x6000_0000; 2]);
        }
        words.extend(write_marker);
        words
    };
    let rgba = body(false, false);
    let signed = body(true, false);
    let mut konst = body(false, true);
    // Move B/G packing after the first packet and reload the packed color.
    konst[9..16].rotate_left(3);
    konst.remove(18);
    konst.insert(13, d(32, 12, 4, 0));
    assert_eq!([rgba.len(), signed.len(), konst.len()], [24, 25, 23]);
    let calls: [(u32, u32, [u32; 2], &[u32]); 3] = [
        (
            RGBA8,
            0,
            [0xa4b5_c6d7, 0x99ab_cdef],
            &[0xe00d_70a4, 0xe10b_50c6, 0xe10b_50c6, 0xe10b_50c6],
        ),
        (
            SIGNED10,
            2,
            [0xfc00_03ff, 0xffff_ffe9],
            &[0xe47e_9400, 0xe53f_f7ff, 0xe53f_f7ff, 0xe53f_f7ff],
        ),
        (
            KONST,
            3,
            [0x0f20_61a3, 0x1234_5678],
            &[0xe68a_300f, 0xe782_0061],
        ),
    ];
    let mut fifo = vec![0; 30];
    for (_, _, _, words) in calls {
        for word in words {
            fifo.push(0x61);
            fifo.extend(word.to_be_bytes());
        }
    }
    let padding = 96 - fifo.len();
    fifo.resize(96, 0);

    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-tev-colors-ppc");
        let mut native = fixture.boot("gx-tev-colors-native");
        for (entry, format) in [
            (RGBA8, TevColor::Rgba8),
            (SIGNED10, TevColor::Signed10),
            (KONST, TevColor::Konst),
        ] {
            native.register_gx_register_state(entry, RegisterState::TevColor(format));
        }
        native.set_native_accounted(true, 8);
        let mut rgba = rgba.clone();
        if reordered {
            rgba[13..23].rotate_right(2);
        }
        for system in [&mut ppc, &mut native] {
            for (entry, words) in [(RGBA8, &rgba), (SIGNED10, &signed), (KONST, &konst)] {
                for (i, &word) in words.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            system.mem.write_u32(BLOCK + 4, 0x0bad_cafe).unwrap();
            system.mem.ram_mut(RAM, 128).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 96).unwrap();
            system.mem.write_u32(PI_WP, RING + 64).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[2] = R2;
        }
        for (entry, register, [first, second], _) in calls {
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
                system.mem.write_u32(SOURCE, first).unwrap();
                system.mem.write_u32(SOURCE + 4, second).unwrap();
                system.cpu.gpr[3] = register;
                system.cpu.gpr[4] = SOURCE | 0x4000_0000;
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0000));
                assert_eq!(system.mem.read_u32(BLOCK + 4), Ok(0x0bad_cafe));
                assert_eq!(system.mem.read_u32(SOURCE), Ok(first));
                assert_eq!(system.mem.read_u32(SOURCE + 4), Ok(second));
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
            assert_eq!(system.mem.ram(RAM + 64, 32), Some(&fifo[..32]));
            assert_eq!(system.mem.ram(RAM, 64), Some(&fifo[32..]));
            assert_eq!(system.mem.ram(RAM + 96, 32), Some([0xa5; 32].as_slice()));
        }
        assert_eq!(native.native_report(), (if reordered { 2 } else { 3 }, 0));
    }
}
