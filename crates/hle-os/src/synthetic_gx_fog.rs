use super::*;

#[test]
fn accounted_gx_fog_range_matches_the_optional_halfword_table() {
    use gx_registers::RegisterState;

    const ENTRY: u32 = 0x801c_8cb0;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const COEFFICIENTS: u32 = STATE + 0x5702;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const NOP: u32 = 0x6000_0000;
    const COEFFS: [u16; 10] = [
        0x1234, 0xfabc, 0, 0x0fff, 0x00f8, 0x5432, 0xde81, 0xc004, 0x0100, 0x01ff,
    ];
    const BP_COEFFS: [u32; 5] = [
        0xe9ab_c234,
        0xeaff_f000,
        0xeb43_20f8,
        0xec00_4e81,
        0xed1f_f100,
    ];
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
    let branch = |opcode: u32, at: u32, target: u32| opcode | ((target - at) * 4);
    let send_cmd = d(38, 7, 6, -0x8000);
    let send_word = d(36, 9, 6, -0x8000);
    let mut body = [NOP; 68];
    body[..5].copy_from_slice(&[
        d(32, 8, 2, -0x4ef8),
        d(15, 6, 0, 0xcc01),
        d(14, 7, 0, 0x61),
        d(11, 0, 3, 0),
        branch(0x4182_0000, 4, 45),
    ]);
    for i in 0..5 {
        let at = 5 + 8 * i;
        body[at..at + 8].copy_from_slice(&[
            d(40, 9, 5, 4 * i as i32),
            d(40, 10, 5, 4 * i as i32 + 2),
            field(21, 9, 9, 0, 0, 11),
            field(20, 9, 10, 12, 12, 23),
            d(25, 9, 9, 0xe900 + (i as i32) * 0x100),
            send_cmd,
            send_word,
            NOP,
        ]);
    }
    body[45..54].copy_from_slice(&[
        d(14, 9, 4, 0x156),
        field(21, 9, 9, 0, 0, 9),
        field(20, 9, 3, 10, 10, 10),
        d(25, 9, 9, 0xe800),
        send_cmd,
        send_word,
        d(14, 0, 0, 0),
        d(44, 0, 8, 2),
        branch(0x4800_0000, 53, 67),
    ]);
    body[67] = 0x4e80_0020;
    let calls = [
        (0, 0xffff_fff0, FIFO, 0xe800_0146u32),
        (1, 0x500, COEFFICIENTS | 0x4000_0000, 0xe800_0656),
        (2, 0x2aa, COEFFICIENTS | 0x4000_0000, 0xe800_0000),
    ];

    let mut fifo = vec![0; 30];
    for (flag, _, _, word) in calls {
        if flag != 0 {
            for coefficient in BP_COEFFS {
                fifo.push(0x61);
                fifo.extend(coefficient.to_be_bytes());
            }
        }
        fifo.push(0x61);
        fifo.extend(word.to_be_bytes());
    }
    let padding = 96 - fifo.len();
    fifo.resize(96, 0);
    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-fog-range-ppc");
        let mut native = fixture.boot("gx-fog-range-native");
        native.register_gx_register_state(ENTRY, RegisterState::SetFogRange);
        native.set_native_accounted(true, 8);
        let mut body = body;
        if reordered {
            body[49..53].rotate_right(2);
        }
        for system in [&mut ppc, &mut native] {
            for (i, word) in body.into_iter().enumerate() {
                system.mem.write_u32(ENTRY + 4 * i as u32, word).unwrap();
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            for (i, coeff) in COEFFS.into_iter().enumerate() {
                system
                    .mem
                    .write_u16(COEFFICIENTS + 2 * i as u32, coeff)
                    .unwrap();
            }
            system.mem.write_u16(COEFFICIENTS - 2, 0xfedc).unwrap();
            system.mem.write_u16(COEFFICIENTS + 20, 0xab89).unwrap();
            system.mem.write_u32(BLOCK + 4, 0x0bad_cafe).unwrap();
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
        for (flag, center, coefficients, _) in calls {
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
                system.cpu.gpr[3..=5].copy_from_slice(&[flag, center, coefficients]);
                system.cpu.pc = ENTRY;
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
            assert_eq!(system.mem.read_u32(BLOCK + 4), Ok(0x0bad_cafe));
            assert_eq!(system.mem.read_u16(COEFFICIENTS - 2), Ok(0xfedc));
            assert_eq!(system.mem.read_u16(COEFFICIENTS + 20), Ok(0xab89));
            for (i, coeff) in COEFFS.into_iter().enumerate() {
                assert_eq!(system.mem.read_u16(COEFFICIENTS + 2 * i as u32), Ok(coeff));
            }
        }
        assert_eq!(native.native_report(), (if reordered { 0 } else { 3 }, 0));
    }
}
