use super::*;

#[test]
fn accounted_gx_scissor_preserves_bp_commands_and_guest_state() {
    use gx_registers::RegisterState;

    const SET: u32 = 0x801c_9c60;
    const GET: u32 = 0x801c_9cd0;
    const OFFSET: u32 = 0x801c_9d20;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const GX_STATE: u32 = STATE + 0x5000;
    const OUT: u32 = STATE + 0x5800;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    const NOP: u32 = 0x6000_0000;
    const LEFT: u32 = 0x2094_2962;
    const RIGHT: u32 = 0x2199_1993;
    const OFFSET_WORD: u32 = 0x5903_4ffd;
    let d = |op: u32, r: u32, a: u32, n: i32| op << 26 | r << 21 | a << 16 | n as u32 & 0xffff;
    let x = |dst, a, b, xo| d(31, dst, a, (b << 11) | (xo << 1));
    let mask =
        |op, dst, src, sh, first, last| d(op, src, dst, (sh << 11) | (first << 6) | (last << 1));
    let load_state = d(32, 8, 2, -0x4ef8);
    let mut set = vec![
        load_state,
        d(32, 9, 8, 0x148),
        d(32, 10, 8, 0x14c),
        d(14, 3, 3, 342),
        d(14, 4, 4, 342),
        mask(20, 9, 3, 12, 9, 19),
        mask(20, 9, 4, 0, 21, 31),
        d(36, 9, 8, 0x148),
        x(3, 3, 5, 266),
        x(4, 4, 6, 266),
        d(14, 3, 3, -1),
        d(14, 4, 4, -1),
        mask(20, 10, 3, 12, 9, 19),
        mask(20, 10, 4, 0, 21, 31),
        d(36, 10, 8, 0x14c),
        d(32, 9, 8, 0x148),
        d(32, 10, 8, 0x14c),
        d(15, 5, 0, 0xcc01),
        d(14, 7, 0, 0x61),
        d(38, 7, 5, -0x8000),
        d(36, 9, 5, -0x8000),
        d(38, 7, 5, -0x8000),
        d(36, 10, 5, -0x8000),
        d(14, 7, 0, 0),
        d(44, 7, 8, 2),
    ];
    set.push(BLR);
    assert_eq!(set.len(), 26);
    let get = [
        load_state,
        d(32, 9, 8, 0x148),
        d(32, 10, 8, 0x14c),
        mask(21, 11, 9, 20, 21, 31),
        mask(21, 9, 9, 0, 21, 31),
        mask(21, 12, 10, 20, 21, 31),
        mask(21, 10, 10, 0, 21, 31),
        d(14, 7, 11, -342),
        d(36, 7, 3, 0),
        d(14, 7, 9, -342),
        d(36, 7, 4, 0),
        x(12, 11, 12, 40),
        d(14, 12, 12, 1),
        d(36, 12, 5, 0),
        x(10, 9, 10, 40),
        d(14, 10, 10, 1),
        d(36, 10, 6, 0),
        BLR,
    ];
    let offset = [
        load_state,
        d(14, 3, 3, 342),
        d(14, 4, 4, 342),
        mask(21, 3, 3, 31, 22, 31),
        mask(21, 4, 4, 9, 12, 21),
        d(25, 3, 3, 0x5900),
        x(3, 3, 4, 444),
        d(15, 5, 0, 0xcc01),
        d(14, 7, 0, 0x61),
        d(38, 7, 5, -0x8000),
        d(36, 3, 5, -0x8000),
        d(14, 7, 0, 0),
        d(44, 7, 8, 2),
        NOP,
        BLR,
    ];

    let fixture = DiscFixture::new();
    for (alias, observed) in [(false, false), (true, false), (false, true)] {
        let mut ppc = fixture.boot("gx-scissor-ppc");
        let mut native = fixture.boot("gx-scissor-native");
        native.register_gx_register_state(SET, RegisterState::SetScissor);
        native.register_gx_register_state(GET, RegisterState::GetScissor);
        native.register_gx_register_state(OFFSET, RegisterState::SetScissorBoxOffset);
        native.set_native_accounted(true, 8);
        if observed {
            native.blocks.add_stops(&[OFFSET + 4]);
            native.gx_trace_sites = vec![OFFSET + 4];
        }
        let mut fifo = vec![0; 30];
        for word in [LEFT, RIGHT, OFFSET_WORD] {
            fifo.push(0x61);
            fifo.extend(word.to_be_bytes());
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
            for (entry, instructions) in [(SET, set.as_slice()), (GET, &get), (OFFSET, &offset)] {
                for (i, &word) in instructions.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            for (address, word) in [
                (SLOT, GX_STATE | 0x4000_0000),
                (GX_STATE, 0xadde_0001),
                (GX_STATE + 4, 0x1122_3344),
                (GX_STATE + 0x144, 0x5566_7788),
                (GX_STATE + 0x148, 0x2080_0800),
                (GX_STATE + 0x14c, 0x2180_0800),
                (GX_STATE + 0x150, 0x99aa_bbcc),
            ] {
                system.mem.write_u32(address, word).unwrap();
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
            let call = |system: &mut System, pc, args: [u32; 4]| {
                system.cpu.gpr[3..7].copy_from_slice(&args);
                system.cpu.pc = pc;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
            };
            call(system, SET, [(-20i32) as u32, 12, 80, 50]);
            assert_eq!(system.mem.read_u32(GX_STATE), Ok(0xadde_0000));
            assert_eq!(system.mem.read_u32(GX_STATE + 0x148), Ok(LEFT));
            assert_eq!(system.mem.read_u32(GX_STATE + 0x14c), Ok(RIGHT));
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
            assert_eq!(system.mem.ram(RAM, 32), Some(&fifo[..32]));
            assert_eq!(system.mem.ram(RAM + 32, 32), Some([0xa5; 32].as_slice()));

            let x_out = if alias {
                (GX_STATE + 0x14c) | 0x4000_0000
            } else {
                OUT
            };
            call(system, GET, [x_out, OUT + 4, OUT + 8, OUT + 12]);
            for (address, value) in [
                (x_out, (-20i32) as u32),
                (OUT + 4, 12),
                (OUT + 8, 80),
                (OUT + 12, 50),
            ] {
                assert_eq!(system.mem.read_u32(address), Ok(value));
            }
            system.mem.write_u16(GX_STATE + 2, 1).unwrap();
            call(system, OFFSET, [(-347i32) as u32, 81, 0, 0]);
            assert_eq!(system.mem.read_u32(GX_STATE), Ok(0xadde_0000));
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.ram(RAM, 64), Some(fifo.as_slice()));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), expected_gpu);
            assert_eq!(system.mem.read_u32(GX_STATE + 4), Ok(0x1122_3344));
            assert_eq!(system.mem.read_u32(GX_STATE + 0x144), Ok(0x5566_7788));
            assert_eq!(system.mem.read_u32(GX_STATE + 0x150), Ok(0x99aa_bbcc));
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(
            native.native_report(),
            (3 - u64::from(alias || observed), 0)
        );
    }
}
