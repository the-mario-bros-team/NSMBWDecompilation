use super::*;

#[test]
fn accounted_gx_nested_texture_flushes_preserve_packets_and_the_caller_frame() {
    use gx_registers::RegisterState;

    const FLUSH: u32 = 0x801c_8220;
    const FIELD: u32 = 0x801c_9030;
    const INVALIDATE: u32 = 0x801c_76c0;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const STACK: u32 = STATE + 0x100;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    const LP: u32 = 0x2212_3456;
    const TEXTURE_STATE: u32 = 0x0f00_1234;
    const R30: u32 = 0x3132_3334;
    const R31: u32 = 0xabcd_ef01;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let bl = |entry: u32, index: u32| {
        0x4800_0001 | (FLUSH.wrapping_sub(entry + 4 * index) & 0x03ff_fffc)
    };
    let load_state = |dst| d(32, dst, 2, -0x4ef8);
    let fifo_base = d(15, 6, 0, 0xcc01);
    let cmd = d(14, 7, 0, 0x61);
    let send_cmd = d(38, 7, 6, -0x8000);
    let send_word = |src| d(36, src, 6, -0x8000);
    let flush = [
        load_state(8),
        d(32, 9, 8, 0x174),
        fifo_base,
        cmd,
        send_cmd,
        send_word(9),
        d(14, 7, 0, 0),
        d(44, 7, 8, 2),
        BLR,
    ];
    let field = [
        d(37, 1, 1, -0x20),
        0x7c08_02a6, // mflr r0
        d(36, 0, 1, 0x24),
        d(36, 30, 1, 0x18),
        d(36, 31, 1, 0x1c),
        d(31, 3, 30, (3 << 11) | (444 << 1)), // mr r30,r3
        load_state(31),
        d(32, 9, 31, 0x7c),
        d(20, 4, 9, (22 << 11) | (9 << 6) | (9 << 1)),
        d(36, 9, 31, 0x7c),
        fifo_base,
        cmd,
        send_cmd,
        d(32, 9, 31, 0x7c),
        send_word(9),
        bl(FIELD, 15),
        d(25, 30, 30, 0x6800),
        cmd,
        send_cmd,
        send_word(30),
        bl(FIELD, 20),
        d(32, 0, 1, 0x24),
        d(32, 30, 1, 0x18),
        d(32, 31, 1, 0x1c),
        0x7c08_03a6, // mtlr r0
        d(14, 1, 1, 0x20),
        0x6000_0000,
        BLR,
    ];
    let invalidate = [
        d(37, 1, 1, -0x10),
        0x7c08_02a6,
        d(36, 0, 1, 0x14),
        bl(INVALIDATE, 3),
        fifo_base,
        cmd,
        d(15, 9, 0, 0x6600),
        d(24, 9, 9, 0x1000),
        send_cmd,
        send_word(9),
        d(24, 9, 9, 0x0100),
        send_cmd,
        send_word(9),
        bl(INVALIDATE, 13),
        d(32, 0, 1, 0x14),
        0x7c08_03a6,
        d(14, 1, 1, 0x10),
        BLR,
    ];
    let mut fifo = vec![0; 30];
    for word in [
        TEXTURE_STATE,
        LP | 0x0040_0000,
        TEXTURE_STATE,
        0x6800_0001,
        TEXTURE_STATE,
        LP,
        TEXTURE_STATE,
        0x6800_0103,
        TEXTURE_STATE,
        TEXTURE_STATE,
        0x6600_1000,
        0x6600_1100,
        TEXTURE_STATE,
    ] {
        fifo.push(0x61);
        fifo.extend(word.to_be_bytes());
    }
    assert_eq!(fifo.len(), 95);
    fifo.push(0);
    let gpu_state = |port: &mut gx::thread::GpuPort| {
        let mut snapshot = Snap::saver();
        port.snap(&mut snapshot);
        snapshot.into_bytes()
    };
    let fixture = DiscFixture::new();
    for watched in [false, true] {
        let mut ppc = fixture.boot("gx-texture-flush-ppc");
        let mut native = fixture.boot("gx-texture-flush-native");
        native.register_gx_register_state(FLUSH, RegisterState::FlushTextureState);
        native.register_gx_register_state(FIELD, RegisterState::SetFieldMode);
        native.register_gx_register_state(INVALIDATE, RegisterState::InvalidateTexAll);
        native.set_native_accounted(true, 12);
        if watched {
            native.blocks.add_stops(&[FLUSH + 4]);
            native.gx_trace_sites = vec![FLUSH + 4];
        }
        let mut oracle = gx::thread::GpuPort::default();
        let mut restore = Snap::loader(gpu_state(&mut ppc.hw.borrow_mut().gpu));
        oracle.snap(&mut restore);
        restore.finish().unwrap();
        oracle.feed(&fifo, &ppc.mem, &mut Vec::new());
        let expected_gpu = gpu_state(&mut oracle);
        for system in [&mut ppc, &mut native] {
            for (entry, code) in [
                (FLUSH, flush.as_slice()),
                (FIELD, field.as_slice()),
                (INVALIDATE, invalidate.as_slice()),
            ] {
                for (i, &word) in code.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            for (addr, word) in [
                (SLOT, BLOCK | 0x4000_0000),
                (BLOCK + 0x78, 0x0bad_cafe),
                (BLOCK + 0x7c, LP),
                (BLOCK + 0x80, 0x1122_3344),
                (BLOCK + 0x174, TEXTURE_STATE),
                (STACK - 0x24, 0xaabb_ccdd),
                (STACK + 8, 0xdead_beef),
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
            system.cpu.gpr[1] = STACK;
            system.cpu.gpr[2] = R2;
            system.cpu.gpr[30] = R30;
            system.cpu.gpr[31] = R31;
            let mut emitted = 30;
            for (entry, value, flag, expected_lp, bytes, frame) in [
                (FLUSH, 0, 0, LP, 5, 0),
                (FIELD, 1, 0x8000_0001, LP | 0x0040_0000, 20, 0x20),
                (FIELD, 0x103, 2, LP, 20, 0x20),
                (INVALIDATE, 0, 0, LP, 20, 0x10),
            ] {
                system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
                system.cpu.gpr[3..5].copy_from_slice(&[value, flag]);
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.cpu.gpr[1], STACK);
                assert_eq!(system.cpu.gpr[30..=31], [R30, R31]);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0000));
                assert_eq!(system.mem.read_u32(BLOCK + 0x7c), Ok(expected_lp));
                if frame != 0 {
                    assert_eq!(system.mem.read_u32(STACK - frame), Ok(STACK));
                    assert_eq!(system.mem.read_u32(STACK + 4), Ok(PARK));
                }
                emitted += bytes;
                let written = emitted / 32 * 32;
                assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + written as u32));
                assert_eq!(system.mem.ram(RAM, written), Some(&fifo[..written]));
                assert_eq!(
                    system.mem.ram(RAM + written as u32, 32),
                    Some([0xa5; 32].as_slice())
                );
            }
            system.mem.write_u8(FIFO, 0).unwrap();
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.ram(RAM, 96), Some(fifo.as_slice()));
            assert_eq!(system.mem.ram(RAM + 96, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), expected_gpu);
            assert_eq!(system.mem.read_u32(BLOCK + 0x78), Ok(0x0bad_cafe));
            assert_eq!(system.mem.read_u32(BLOCK + 0x80), Ok(0x1122_3344));
            assert_eq!(system.mem.read_u32(BLOCK + 0x174), Ok(TEXTURE_STATE));
            assert_eq!(system.mem.read_u32(STACK - 0x24), Ok(0xaabb_ccdd));
            assert_eq!(system.mem.read_u32(STACK + 8), Ok(0xdead_beef));
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(
            native.mem.ram(STACK - 0x24, 48),
            ppc.mem.ram(STACK - 0x24, 48)
        );
        assert_eq!(native.native_report(), (if watched { 0 } else { 4 }, 0));
    }
}
