use super::*;

#[test]
fn accounted_gx_viewport_stages_jitter_and_flushes_scalar_xf_words() {
    use gx_matrix::MatrixUpload;
    use gx_viewport::ViewportState;

    const FLUSH: u32 = 0x801c_9b40;
    const JITTER: u32 = 0x801c_9bd0;
    const SET: u32 = 0x801c_9c10;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const GX_STATE: u32 = STATE + 0x5000;
    const VIEWPORT: u32 = GX_STATE + 0x544;
    const DIRTY: u32 = GX_STATE + 0x5fc;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const GUARD: u32 = 0xaabb_ccdd;
    const FLAGS: u32 = 0x0840_0201;
    const BLR: u32 = 0x4e80_0020;
    let d = |op: u32, reg: u32, base: u32, offset: u32| op << 26 | reg << 21 | base << 16 | offset;
    let arithmetic = |out, a, b: u32, c: u32, xo: u32| d(59, out, a, b << 11 | c << 6 | xo << 1);
    let mut set = vec![d(32, 8, 2, 0xb108)];
    let mut jitter = vec![
        set[0],
        d(11, 0, 3, 0),
        0x4082_000c, // bne skips the jitter subtraction
        d(48, 0, 2, 0xb230),
        arithmetic(2, 2, 0, 0, 20),
    ];
    let mut stage = Vec::new();
    for i in 0..6 {
        stage.push(d(52, i + 1, 8, 0x544 + i * 4));
    }
    stage.extend([
        d(32, 7, 8, 0x5fc),
        d(25, 7, 7, 0x1000),
        d(36, 7, 8, 0x5fc),
        BLR,
    ]);
    set.extend_from_slice(&stage);
    jitter.extend_from_slice(&stage);

    let mut flush = vec![d(32, 8, 2, 0xb108)];
    for i in 0..8 {
        flush.push(d(48, i + 1, 8, 0x544 + i * 4));
    }
    flush.extend([
        d(48, 9, 2, 0xb230),
        d(48, 10, 2, 0xb234),
        arithmetic(11, 3, 0, 9, 25),      // width * half
        arithmetic(12, 4, 0, 9, 25),      // height * half
        d(63, 13, 0, 12 << 11 | 40 << 1), // fneg f13,f12
        arithmetic(14, 6, 0, 8, 25),
        arithmetic(15, 5, 0, 8, 25),
        arithmetic(15, 14, 15, 0, 20),
        arithmetic(1, 1, 11, 0, 21),
        arithmetic(2, 2, 12, 0, 21),
        arithmetic(1, 10, 1, 0, 21),
        arithmetic(2, 10, 2, 0, 21),
        arithmetic(14, 14, 7, 0, 21),
        d(15, 5, 0, 0xcc01),
        d(14, 6, 5, 0x8000),
        d(14, 7, 0, 0x10),
        d(38, 7, 6, 0),
        d(15, 7, 0, 5),
        d(24, 7, 7, 0x101a),
        d(36, 7, 6, 0),
    ]);
    for register in [11, 13, 15, 1, 2, 14] {
        flush.push(d(52, register, 6, 0));
    }
    flush.resize(35, d(24, 0, 0, 0));
    flush.push(BLR);
    assert_eq!([set.len(), jitter.len(), flush.len()], [11, 15, 36]);

    let fixture = DiscFixture::new();
    let mut altered_flush = flush.clone();
    let add_bias = arithmetic(1, 10, 1, 0, 21);
    let bias_index = flush.iter().position(|&word| word == add_bias).unwrap();
    altered_flush[bias_index] = arithmetic(1, 1, 11, 0, 21); // add scale_x twice
    for (entry, field, watched, altered) in [
        (SET, 0, false, false),
        (JITTER, 0, false, false),
        (JITTER, 2, false, false),
        (JITTER, 2, true, false),
        (SET, 0, false, true),
    ] {
        let mut ppc = fixture.boot("gx-viewport-ppc");
        let mut native = fixture.boot("gx-viewport-native");
        native.register_gx_viewport_state(SET, ViewportState::Set);
        native.register_gx_viewport_state(JITTER, ViewportState::SetJitter);
        native.register_gx_matrix_upload(FLUSH, MatrixUpload::Viewport);
        native.set_native_accounted(true, 8);
        if watched {
            native.blocks.add_stops(&[FLUSH + 4]);
            native.gx_trace_sites = vec![FLUSH + 4];
        }
        let y = if entry == JITTER && field == 0 {
            8.5
        } else {
            9.25
        };
        let height = if field == 2 { 0.0 } else { -12.0 };
        let staged = [1.0f32, y, 36.0, height, 0.25, 0.75, -7.0, 1600.0].map(f32::to_bits);
        let xf = [
            27.0f32,
            -(height * 0.75),
            800.0,
            if altered { 55.0 } else { 368.25 },
            340.25 + (y + height * 0.75),
            1193.0,
        ];
        let mut expected = vec![0; 7];
        expected.push(0x10);
        expected.extend(0x0005_101au32.to_be_bytes());
        for word in xf {
            expected.extend(word.to_be_bytes());
        }
        let padding = 64 - expected.len();
        expected.resize(64, 0);
        let gpu_state = |port: &mut gx::thread::GpuPort| {
            let mut snapshot = Snap::saver();
            port.snap(&mut snapshot);
            snapshot.into_bytes()
        };
        let before = gpu_state(&mut ppc.hw.borrow_mut().gpu);
        let mut oracle = gx::thread::GpuPort::default();
        let mut restore = Snap::loader(before.clone());
        oracle.snap(&mut restore);
        restore.finish().unwrap();
        oracle.feed(&expected, &ppc.mem, &mut Vec::new());
        let flushed = gpu_state(&mut oracle);

        let flush_body = if altered { &altered_flush } else { &flush };
        for system in [&mut ppc, &mut native] {
            for (address, code) in [(SET, &set), (JITTER, &jitter), (FLUSH, flush_body)] {
                for (i, &word) in code.iter().enumerate() {
                    system.mem.write_u32(address + 4 * i as u32, word).unwrap();
                }
            }
            for (addr, value) in [
                (SLOT, GX_STATE | 0x4000_0000),
                (R2 - 0x4dd0, 0.75f32.to_bits()),
                (R2 - 0x4dcc, 340.25f32.to_bits()),
                (VIEWPORT - 4, GUARD),
                (VIEWPORT + 24, (-7.0f32).to_bits()),
                (VIEWPORT + 28, 1600.0f32.to_bits()),
                (VIEWPORT + 32, GUARD),
                (DIRTY - 4, GUARD),
                (DIRTY, FLAGS),
                (DIRTY + 4, GUARD),
            ] {
                system.mem.write_u32(addr, value).unwrap();
            }
            system.mem.ram_mut(RAM, 96).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 96).unwrap();
            system.mem.write_u32(PI_WP, RING).unwrap();
            for _ in 0..7 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[2] = R2;
            system.cpu.gpr[3] = field;
            system.cpu.msr |= guest_cpu::MSR_FP;
            let x = f64::from_bits(1.0f64.to_bits() + 0x1400_0000);
            assert_eq!(x as f32, f32::from_bits(1.0f32.to_bits() + 1));
            for (i, value) in [x, 9.25, 36.0, f64::from(height), 0.25, 0.75]
                .into_iter()
                .enumerate()
            {
                system.cpu.fpr[i + 1][0] = value;
            }
            let call = |system: &mut System, pc| {
                system.cpu.pc = pc;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
            };
            call(system, entry);
            let words =
                std::array::from_fn(|i| system.mem.read_u32(VIEWPORT + 4 * i as u32).unwrap());
            assert_eq!(words, staged);
            assert_eq!(system.mem.read_u32(DIRTY), Ok(FLAGS | 0x1000_0000));
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), before);
            call(system, FLUSH);
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
            assert_eq!(system.mem.ram(RAM, 32), Some(&expected[..32]));
            assert_eq!(system.mem.ram(RAM + 32, 32), Some([0xa5; 32].as_slice()));
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.ram(RAM, 64), Some(expected.as_slice()));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), flushed);
            for address in [VIEWPORT - 4, VIEWPORT + 32, DIRTY - 4, DIRTY + 4] {
                assert_eq!(system.mem.read_u32(address), Ok(GUARD));
            }
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(
            native.native_report(),
            (2 - u64::from(watched || altered), 0)
        );
    }
}
