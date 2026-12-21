use super::*;

#[test]
fn accounted_gx_pixel_format_tracks_live_table_and_conditional_bp_writes() {
    use gx_registers::RegisterState;

    const ENTRY: u32 = 0x801c_8ee0;
    const TABLE: u32 = 0x8034_1478;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const BLR: u32 = 0x4e80_0020;
    const PE: u32 = 0x43aa_abc0;
    const MODE: u32 = 0x0015_a855;
    const COLOR: u32 = 0x42f4_17ac;
    const DIRTY: u32 = 0x0800_0001;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let x = |reg, base, index, op| d(31, reg, base, (index << 11) | (op << 1));
    let rotate = |op, dst, src, shift: i32, lo: i32, hi: i32| {
        d(op, src, dst, shift << 11 | (31 - hi) << 6 | (31 - lo) << 1)
    };
    let insert = |dst, src, shift, lo, hi| rotate(20, dst, src, shift, lo, hi);
    let mut code = vec![
        d(32, 8, 2, -0x4ef8),
        d(15, 6, 0, 0x8034),
        d(24, 6, 6, 0x1478),
        rotate(21, 7, 3, 2, 2, 31), // slwi index by two
        x(6, 6, 7, 23),             // lwzx table entry
        d(32, 9, 8, 0x22c),
        x(9, 10, 9, 444), // mr r10,r9
        insert(10, 6, 0, 0, 2),
        insert(10, 4, 3, 3, 5),
        d(36, 10, 8, 0x22c),
        x(0, 9, 10, 0), // cmpw r9,r10
    ];
    let pe_unchanged = code.len();
    code.extend([
        0, // beq to the Y-family test
        d(15, 11, 0, 0xcc01),
        d(14, 12, 0, 0x61),
        d(38, 12, 11, -0x8000),
        d(32, 10, 8, 0x22c),
        d(36, 10, 11, -0x8000),
        d(14, 7, 3, -2),
        x(7, 7, 0, 26), // cntlzw
        d(32, 9, 8, 0x254),
        insert(9, 7, 4, 9, 9),
        d(36, 9, 8, 0x254),
        d(32, 9, 8, 0x5fc),
        d(24, 9, 9, 4),
        d(36, 9, 8, 0x5fc),
    ]);
    let check_luma = code.len();
    code.push(d(11, 0, 6, 4));
    let not_luma = code.len();
    code.extend([
        0, // bne to the final marker clear
        d(14, 7, 3, -4),
        d(32, 9, 8, 0x224),
        insert(9, 7, 9, 9, 10),
        d(15, 7, 0, 0x4200),
        insert(9, 7, 0, 24, 31),
        d(36, 9, 8, 0x224),
        d(15, 11, 0, 0xcc01),
        d(14, 12, 0, 0x61),
        d(38, 12, 11, -0x8000),
        d(32, 9, 8, 0x224),
        d(36, 9, 11, -0x8000),
    ]);
    let ack = code.len();
    code.extend([d(14, 7, 0, 0), d(44, 7, 8, 2)]);
    code.resize(41, 0x6000_0000);
    code.push(BLR);
    code[pe_unchanged] = 0x4182_0000 | (4 * (check_luma - pe_unchanged) as u32);
    code[not_luma] = 0x4082_0000 | (4 * (ack - not_luma) as u32);

    struct Call {
        format: u32,
        z: u32,
        initial: [u32; 4],
        result: [u32; 4],
        packets: &'static [u32],
    }
    let calls = [
        Call {
            format: 0,
            z: 0,
            initial: [PE, MODE, COLOR, DIRTY],
            result: [PE, MODE, COLOR, DIRTY],
            packets: &[],
        },
        Call {
            format: 2,
            z: 0xf000_000b,
            initial: [PE, MODE, COLOR, DIRTY],
            result: [0x43aa_abda, 0x0015_aa55, COLOR, 0x0800_0005],
            packets: &[0x43aa_abda],
        },
        Call {
            format: 5,
            z: 3,
            initial: [0x43aa_abdc, 0x0015_aa55, COLOR, DIRTY],
            result: [0x43aa_abdc, 0x0015_aa55, 0x42f4_13ac, DIRTY],
            packets: &[0x42f4_13ac],
        },
        Call {
            format: 6,
            z: 2,
            initial: [PE, 0x0015_aa55, COLOR, DIRTY],
            result: [0x43aa_abd4, MODE, 0x42f4_15ac, 0x0800_0005],
            packets: &[0x43aa_abd4, 0x42f4_15ac],
        },
        Call {
            format: 3, // The actual table word is 12, whose low bits are 4.
            z: 0,
            initial: [PE, MODE, COLOR, DIRTY],
            result: [0x43aa_abc4, MODE, COLOR, 0x0800_0005],
            packets: &[0x43aa_abc4],
        },
        Call {
            format: 8, // The PPC body can read it, outside the eight SDK values.
            z: 0,
            initial: [PE, MODE, COLOR, DIRTY],
            result: [0x43aa_abc5, MODE, COLOR, 0x0800_0005],
            packets: &[0x43aa_abc5],
        },
    ];
    let mut fifo = vec![0; 30];
    for call in &calls {
        for word in call.packets {
            fifo.push(0x61);
            fifo.extend(word.to_be_bytes());
        }
    }
    let padding = 64 - fifo.len();
    fifo.resize(64, 0);
    let gpu_state = |port: &mut gx::thread::GpuPort| {
        let mut snapshot = Snap::saver();
        port.snap(&mut snapshot);
        snapshot.into_bytes()
    };
    let fixture = DiscFixture::new();
    for watched in [false, true] {
        let mut ppc = fixture.boot("gx-format-ppc");
        let mut native = fixture.boot("gx-format-native");
        native.register_gx_register_state(ENTRY, RegisterState::SetPixelFormat);
        native.set_native_accounted(true, 12);
        if watched {
            native.blocks.add_stops(&[ENTRY + 16]);
            native.gx_trace_sites = vec![ENTRY + 16];
        }
        let mut oracle = gx::thread::GpuPort::default();
        let mut restore = Snap::loader(gpu_state(&mut ppc.hw.borrow_mut().gpu));
        oracle.snap(&mut restore);
        restore.finish().unwrap();
        oracle.feed(&fifo, &ppc.mem, &mut Vec::new());
        let expected_gpu = gpu_state(&mut oracle);
        let offsets = [0x22c, 0x254, 0x224, 0x5fc];
        for system in [&mut ppc, &mut native] {
            for (i, &word) in code.iter().enumerate() {
                system.mem.write_u32(ENTRY + 4 * i as u32, word).unwrap();
            }
            for (i, word) in [0, 1, 2, 12, 4, 4, 4, 5, 5].into_iter().enumerate() {
                system.mem.write_u32(TABLE + 4 * i as u32, word).unwrap();
            }
            for (address, word) in [
                (SLOT, BLOCK | 0x4000_0000),
                (BLOCK + 4, 0x1122_3344),
                (BLOCK + 0x228, 0x40ab_cdef),
                (BLOCK + 0x230, 0x645a_c001),
                (BLOCK + 0x600, 0x7856_1234),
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
            let mut produced = 30;
            for call in &calls {
                for (off, initial) in offsets.into_iter().zip(call.initial) {
                    system.mem.write_u32(BLOCK + off, initial).unwrap();
                }
                system.mem.write_u32(BLOCK, 0xadde_4321).unwrap();
                system.cpu.gpr[3] = call.format;
                system.cpu.gpr[4] = call.z;
                system.cpu.pc = ENTRY;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xadde_0000));
                for (off, result) in offsets.into_iter().zip(call.result) {
                    assert_eq!(system.mem.read_u32(BLOCK + off), Ok(result));
                }
                produced += 5 * call.packets.len();
                let written = produced / 32 * 32;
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
            assert_eq!(system.mem.ram(RAM, 64), Some(fifo.as_slice()));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), expected_gpu);
            assert_eq!(system.mem.read_u32(BLOCK + 4), Ok(0x1122_3344));
            assert_eq!(system.mem.read_u32(BLOCK + 0x228), Ok(0x40ab_cdef));
            assert_eq!(system.mem.read_u32(BLOCK + 0x230), Ok(0x645a_c001));
            assert_eq!(system.mem.read_u32(BLOCK + 0x600), Ok(0x7856_1234));
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.native_report(), (if watched { 0 } else { 5 }, 0));
    }
}
