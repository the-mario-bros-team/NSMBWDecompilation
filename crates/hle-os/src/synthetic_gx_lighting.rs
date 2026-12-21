use super::*;

#[test]
fn accounted_gx_channel_colors_preserve_the_other_components() {
    use gx_registers::{ChannelColor, RegisterState};

    const AMBIENT: u32 = 0x801c_6900;
    const MATERIAL: u32 = 0x801c_69e0;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const SOURCE: u32 = STATE + 0x5700;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const OFFSETS: [u32; 4] = [0xa8, 0xac, 0xb0, 0xb4];
    const INITIAL: [u32; 4] = [0x1020_3040, 0x5060_7080, 0x90a0_b0c0, 0xd0e0_f000];
    const INITIAL_DIRTY: u32 = 0x4100_0018;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let branch = |opcode: u32, at: u32, target: u32| opcode | ((target - at) * 4);
    let color = |offset, dirty_flag| {
        let mut body = [0x6000_0000; 53];
        let active = [
            d(32, 8, 2, -0x4ef8),
            d(32, 9, 4, 0),
            d(11, 0, 3, 0),
            branch(0x4180_0000, 3, 52), // blt
            d(11, 0, 3, 6),
            branch(0x4080_0000, 5, 52), // bge
            d(21, 3, 10, (2 << 11) | (29 << 6) | (29 << 1)),
            d(14, 11, 8, offset),
            d(31, 11, 11, (10 << 11) | (266 << 1)),
            d(11, 0, 3, 4),
            branch(0x4080_0000, 10, 18), // full-color update
            d(32, 12, 11, 0),
            d(11, 0, 3, 2),
            branch(0x4080_0000, 13, 16), // alpha-only update
            d(20, 9, 12, 23 << 1),       // keep the old alpha
            branch(0x4800_0000, 15, 17),
            d(20, 9, 12, (24 << 6) | (31 << 1)), // keep the old RGB
            d(31, 12, 9, (12 << 11) | (444 << 1)),
            d(11, 0, 10, 0),
            branch(0x4182_0000, 19, 22), // first channel dirty bit
            d(14, 6, 0, dirty_flag * 2),
            branch(0x4800_0000, 21, 23),
            d(14, 6, 0, dirty_flag),
            d(32, 10, 8, 0x5fc),
            d(31, 10, 10, (6 << 11) | (444 << 1)),
            d(36, 10, 8, 0x5fc),
            d(36, 9, 11, 0),
            branch(0x4800_0000, 27, 52),
        ];
        body[..active.len()].copy_from_slice(&active);
        body[52] = 0x4e80_0020;
        body
    };
    let ambient = color(0xa8, 0x100);
    let material = color(0xb0, 0x400);
    let calls = [
        (AMBIENT, 0, 0x1122_3344, Some((0, 0x1122_3340, 0x100))),
        (AMBIENT, 1, 0x5566_7788, Some((1, 0x5566_7780, 0x200))),
        (AMBIENT, 2, 0x99aa_bbcc, Some((0, 0x1122_33cc, 0x100))),
        (AMBIENT, 3, 0xddee_ff09, Some((1, 0x5566_7709, 0x200))),
        (AMBIENT, 4, 0x10f0_23be, Some((0, 0x10f0_23be, 0x100))),
        (AMBIENT, 5, 0x8ffe_dc01, Some((1, 0x8ffe_dc01, 0x200))),
        (AMBIENT, 6, 0xccbb_aaff, None),
        (MATERIAL, 0, 0x8246_8aee, Some((2, 0x8246_8ac0, 0x400))),
        (MATERIAL, 1, 0xbbcc_dd11, Some((3, 0xbbcc_dd00, 0x800))),
        (MATERIAL, 2, 0x9876_5432, Some((2, 0x8246_8a32, 0x400))),
        (MATERIAL, 3, 0x1234_5678, Some((3, 0xbbcc_dd78, 0x800))),
        (MATERIAL, 4, 0x0102_0304, Some((2, 0x0102_0304, 0x400))),
        (MATERIAL, 5, 0x0403_0201, Some((3, 0x0403_0201, 0x800))),
        (MATERIAL, u32::MAX, 0xfedc_ba98, None),
    ];

    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-channel-colors-ppc");
        let mut native = fixture.boot("gx-channel-colors-native");
        native.register_gx_register_state(
            AMBIENT,
            RegisterState::ChannelColor(ChannelColor::Ambient),
        );
        native.register_gx_register_state(
            MATERIAL,
            RegisterState::ChannelColor(ChannelColor::Material),
        );
        native.set_native_accounted(true, 16);
        let mut material = material;
        if reordered {
            material.swap(25, 26);
        }
        for system in [&mut ppc, &mut native] {
            for (entry, instructions) in [(AMBIENT, ambient), (MATERIAL, material)] {
                for (i, word) in instructions.into_iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
            system.mem.write_u32(BLOCK + 0x5fc, INITIAL_DIRTY).unwrap();
            for (offset, word) in OFFSETS.into_iter().zip(INITIAL) {
                system.mem.write_u32(BLOCK + offset, word).unwrap();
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
        let mut colors = INITIAL;
        let mut dirty = INITIAL_DIRTY;
        for (entry, selector, incoming, result) in calls {
            if let Some((channel, color, flag)) = result {
                colors[channel] = color;
                dirty |= flag;
            }
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(SOURCE, incoming).unwrap();
                system.cpu.gpr[3..=4].copy_from_slice(&[selector, SOURCE | 0x4000_0000]);
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_1234));
                assert_eq!(system.mem.read_u32(BLOCK + 0x5fc), Ok(dirty));
                assert_eq!(system.mem.read_u32(SOURCE), Ok(incoming));
                for (offset, word) in OFFSETS.into_iter().zip(colors) {
                    assert_eq!(system.mem.read_u32(BLOCK + offset), Ok(word));
                }
            }
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        for system in [&mut ppc, &mut native] {
            // A source physically aliased to a destination follows the guest body.
            system.cpu.gpr[3..=4].copy_from_slice(&[5, (BLOCK + 0xb4) | 0x4000_0000]);
            system.cpu.pc = MATERIAL;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(BLOCK + 0xb4), Ok(colors[3]));
            assert_eq!(system.mem.ram(RAM, 96), Some([0xa5; 96].as_slice()));
            system.mem.write_u16(FIFO, 0).unwrap();
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING));
            assert_eq!(system.mem.ram(RAM + 32, 32), Some([0; 32].as_slice()));
        }
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.native_report(), (if reordered { 6 } else { 12 }, 0));
    }
}

#[test]
fn accounted_gx_channel_control_preserves_combined_channel_write_order() {
    use gx_registers::RegisterState;

    const ENTRY: u32 = 0x801c_6af0;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const INITIAL: [u32; 4] = [0x1122_3344, 0x5566_7788, 0x99aa_bbcc, 0xddee_ff00];
    const DIRTY: u32 = 0x4300_001c;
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
    let insert = |src, shift, first, last| field(20, 12, src, shift, first, last);
    let branch = |opcode: u32, at: u32, target: u32| opcode | ((target - at) * 4);
    let load_dirty = d(32, 8, 10, 0x5fc);
    let store_dirty = d(36, 8, 10, 0x5fc);
    let code = [
        d(32, 10, 2, -0x4ef8),
        d(14, 12, 0, 0),
        insert(6, 0, 0, 0),
        insert(4, 1, 1, 1),
        insert(5, 6, 6, 6),
        insert(7, 2, 2, 5),
        insert(7, 7, 11, 14),
        d(11, 0, 9, 0),
        branch(0x4182_0000, 8, 10), // no attenuation
        insert(8, 7, 7, 8),
        d(31, 0, 9, 104 << 1),               // neg r0,r9
        d(31, 0, 7, (9 << 11) | (444 << 1)), // or r7,r0,r9
        insert(7, 11, 10, 10),
        d(8, 0, 9, 2), // subfic r0,r9,2
        d(14, 7, 9, -2),
        d(31, 7, 7, 444 << 1), // or r7,r7,r0
        insert(7, 10, 9, 9),
        field(21, 0, 3, 2, 2, 3),
        d(14, 11, 10, 0xb8),
        d(31, 12, 11, 151 << 1), // stwx r12,r11,r0
        field(21, 8, 3, 0, 0, 1),
        d(14, 7, 0, 0x1000),
        d(31, 7, 7, (8 << 11) | (24 << 1)), // slw r7,r7,r8
        load_dirty,
        d(31, 8, 8, (7 << 11) | (444 << 1)),
        store_dirty,
        d(11, 0, 3, 4),
        branch(0x4182_0000, 27, 31),
        d(11, 0, 3, 5),
        branch(0x4182_0000, 29, 36),
        branch(0x4800_0000, 30, 40),
        d(36, 12, 10, 0xc0),
        load_dirty,
        d(24, 8, 8, 0x5000),
        store_dirty,
        branch(0x4800_0000, 35, 40),
        d(36, 12, 10, 0xc4),
        load_dirty,
        d(24, 8, 8, 0xa000),
        store_dirty,
        0x4e80_0020,
    ];
    let calls = [
        ([4, 1, 0, 1, 0x282, 1, 2], 0x5, 0x448b, 0x5000),
        ([5, 0, 1, 0, 0x1234_005a, 0, 0], 0xa, 0x2a68, 0xa000),
        (
            [
                0,
                0xffff_0001,
                0xffff_0001,
                0xffff_0000,
                0xff0f_00a5,
                0xabcd_0003,
                0,
            ],
            0x1,
            0x5256,
            0x1000,
        ),
        ([1, 2, 3, 3, 0x8000_003c, 2, 1], 0x2, 0x1f71, 0x2000),
        ([2, 3, 2, 3, 0x1f1, 1, 2], 0x4, 0x7c87, 0x4000),
        (
            [3, 4, 5, 7, 0x518, 0x8000_0007, u32::MAX],
            0x8,
            0x0fe1,
            0x8000,
        ),
        ([7, 7, 7, 0, 0xdead_beef, 2, 1], 0x8, 0x777e, 0x8000),
    ];

    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-channel-control-ppc");
        let mut native = fixture.boot("gx-channel-control-native");
        native.register_gx_register_state(ENTRY, RegisterState::ChannelControl);
        native.set_native_accounted(true, 16);
        let mut body = code;
        if reordered {
            body[19..=25].rotate_left(1);
        }
        for system in [&mut ppc, &mut native] {
            for (i, word) in body.into_iter().enumerate() {
                system.mem.write_u32(ENTRY + 4 * i as u32, word).unwrap();
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            for (i, word) in INITIAL.into_iter().enumerate() {
                system
                    .mem
                    .write_u32(BLOCK + 0xb8 + i as u32 * 4, word)
                    .unwrap();
            }
            for (addr, value) in [
                (BLOCK, 0xffed_1234),
                (BLOCK + 0xb4, 0x0bad_cafe),
                (BLOCK + 0xc8, 0x1111_2222),
            ] {
                system.mem.write_u32(addr, value).unwrap();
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

        let mut channels = INITIAL;
        for (args, affected, word, dirty_mask) in calls {
            for (i, channel) in channels.iter_mut().enumerate() {
                if affected & (1 << i) != 0 {
                    *channel = word;
                }
            }
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(BLOCK + 0x5fc, DIRTY).unwrap();
                system.cpu.gpr[3..=9].copy_from_slice(&args);
                system.cpu.pc = ENTRY;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
                assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_1234));
                assert_eq!(system.mem.read_u32(BLOCK + 0x5fc), Ok(DIRTY | dirty_mask));
                for (i, channel) in channels.into_iter().enumerate() {
                    assert_eq!(
                        system.mem.read_u32(BLOCK + 0xb8 + 4 * i as u32),
                        Ok(channel)
                    );
                }
            }
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        for system in [&mut ppc, &mut native] {
            assert_eq!(system.mem.ram(RAM, 96), Some([0xa5; 96].as_slice()));
            assert_eq!(system.mem.read_u32(BLOCK + 0xb4), Ok(0x0bad_cafe));
            assert_eq!(system.mem.read_u32(BLOCK + 0xc8), Ok(0x1111_2222));
            system.mem.write_u16(FIFO, 0).unwrap();
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING));
            assert_eq!(system.mem.ram(RAM + 32, 32), Some([0; 32].as_slice()));
        }
        assert_eq!(native.native_report(), (if reordered { 0 } else { 7 }, 0));
    }
}

#[test]
fn accounted_gx_light_upload_matches_xf_slots_and_the_post_packet_marker() {
    use gx_matrix::MatrixUpload;

    const ENTRY: u32 = 0x801c_6880;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const SOURCE: u32 = STATE + 0x5700;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const COLOR: u32 = 0x99bb_ccdd;
    const VALUES: [u32; 12] = [
        0x3f80_0000,
        0xbf80_0000,
        0,
        0x8000_0000,
        0x3f00_0000,
        0x3fc0_0000,
        0xc000_0000,
        0x4000_0000,
        0x4050_0000,
        0xc050_0000,
        0x4080_0000,
        0x40e0_0000,
    ];
    let body = light_upload_body();

    let fixture = DiscFixture::new();
    for (lights, header, quantized, aliased) in [
        (1, 0x000f_0600u32, false, false),
        (0x81, 0x000f_0670, false, false),
        (0, 0x000f_0670, false, false),
        (1, 0x000f_0600, true, false),
        (1, 0x000f_0600, false, true),
    ] {
        let mut expected = vec![0; 30];
        expected.push(0x10);
        expected.extend(header.to_be_bytes());
        expected.extend([0; 12]);
        expected.extend(COLOR.to_be_bytes());
        if quantized {
            expected.extend([1, 0, 0, 0, 0, 1, 0, 2, 3, 0, 4, 7]);
        } else {
            for value in VALUES {
                expected.extend(value.to_be_bytes());
            }
        }
        let rounded = expected.len().next_multiple_of(32);
        let padding = rounded - expected.len();
        expected.resize(rounded, 0);
        let block = if aliased { SOURCE + 0xc } else { BLOCK };
        let mut ppc = fixture.boot("gx-light-upload-ppc");
        let mut native = fixture.boot("gx-light-upload-native");
        native.register_gx_matrix_upload(ENTRY, MatrixUpload::Light);
        native.set_native_accounted(true, 4);
        for system in [&mut ppc, &mut native] {
            for (i, &word) in body.iter().enumerate() {
                system.mem.write_u32(ENTRY + 4 * i as u32, word).unwrap();
            }
            for (offset, word) in [0xdead_beef, 0x1a2b_3c4d, 0x5566_7788, COLOR]
                .into_iter()
                .chain(VALUES)
                .enumerate()
            {
                system
                    .mem
                    .write_u32(SOURCE + 4 * offset as u32, word)
                    .unwrap();
            }
            system.mem.write_u32(SLOT, block | 0x4000_0000).unwrap();
            if !aliased {
                system.mem.write_u32(block, 0xffed_1234).unwrap();
            }
            system.mem.ram_mut(RAM, 160).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 128).unwrap();
            system.mem.write_u32(PI_WP, RING + 96).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.msr |= guest_cpu::MSR_FP;
            system.cpu.spr[guest_cpu::SPR_GQR0] = if quantized { 4 } else { 0 };
            system.cpu.gpr[2] = R2;
            system.cpu.gpr[3] = SOURCE | 0x4000_0000;
            system.cpu.gpr[4] = lights;
            system.cpu.gpr[9] = FIFO;
            system.cpu.pc = ENTRY;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(
                system.mem.read_u32(block),
                Ok(if aliased { 0x99bb_0001 } else { 0xffed_0001 })
            );
            assert_eq!(system.mem.read_u32(SOURCE), Ok(0xdead_beef));
            assert_eq!(system.mem.read_u32(SOURCE + 8), Ok(0x5566_7788));
            assert_eq!(system.mem.read_u32(SOURCE + 0x3c), Ok(VALUES[11]));
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(
                system.mem.read_u32(PI_WP),
                Ok(RING + ((96 + rounded) % 128) as u32)
            );
            assert_eq!(system.mem.ram(RAM + 96, 32), Some(&expected[..32]));
            assert_eq!(system.mem.ram(RAM, rounded - 32), Some(&expected[32..]));
            assert_eq!(system.mem.ram(RAM + 128, 32), Some([0xa5; 32].as_slice()));
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(
            native.native_report(),
            (u64::from(!quantized && !aliased), 0)
        );
    }
}

fn light_upload_body() -> [u32; 32] {
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let send_word = |reg| d(36, reg, 6, -0x8000);
    let mut body = vec![
        d(31, 4, 5, 26 << 1),                           // cntlzw r5,r4
        d(8, 5, 5, 31),                                 // subfic r5,r5,31
        d(21, 5, 5, (4 << 11) | (25 << 6) | (27 << 1)), // rlwinm r5,r5,4,25,27
        d(24, 5, 5, 0x600),
        d(25, 5, 5, 0xf),
        d(15, 6, 0, 0xcc01),
        d(14, 7, 0, 0x10),
        d(38, 7, 6, -0x8000),
        send_word(5),
        d(14, 7, 0, 0),
        send_word(7),
        send_word(7),
        send_word(7),
        d(32, 7, 3, 0xc),
        send_word(7),
        d(32, 8, 2, -0x4ef8),
    ];
    for offset in (0x10..0x40).step_by(8) {
        body.push(d(56, 1, 3, offset)); // psq_l f1,offset(r3),0,0
        body.push(d(60, 1, 9, 0)); // psq_st f1,0(r9),0,0
    }
    body.extend([d(14, 7, 0, 1), d(44, 7, 8, 2), 0x6000_0000, 0x4e80_0020]);
    body.try_into().unwrap()
}

#[test]
fn accounted_gx_light_initializers_build_the_uploaded_object() {
    use gx_light_init::LightInit;
    use gx_matrix::MatrixUpload;

    const ALL: u32 = 0x801c_6430;
    const ANGLE: u32 = 0x801c_6450;
    const DISTANCE: u32 = 0x801c_6460;
    const POSITION: u32 = 0x801c_66e0;
    const DIRECTION: u32 = 0x801c_6710;
    const COLOR: u32 = 0x801c_6870;
    const UPLOAD: u32 = 0x801c_6880;
    const BLR: u32 = 0x4e80_0020;
    const SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = SLOT + 0x4ef8;
    const BLOCK: u32 = STATE + 0x5000;
    const OBJECT: u32 = STATE + 0x5700;
    const RGBA: u32 = OBJECT + 0x100;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const WORDS: [u32; 16] = [
        0xdead_beef,
        0xaabb_ccdd,
        0x0bad_cafe,
        0x8765_4321,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
        0x1122_3344,
    ];
    let stfs = |src: u32, offset: u32| (52 << 26) | (src << 21) | (3 << 16) | offset;
    let stores = |start: u32, count: u32| -> Vec<u32> {
        (0..count)
            .map(|i| stfs(i + 1, start + i * 4))
            .chain([BLR])
            .collect()
    };
    let negate = |reg: u32| (63 << 26) | (reg << 21) | (reg << 11) | (40 << 1);
    let direction = [
        negate(1),
        negate(2),
        negate(3),
        stfs(1, 0x34),
        stfs(2, 0x38),
        stfs(3, 0x3c),
        BLR,
    ];
    let copy = [0x80a4_0000, 0x90a3_000c, BLR]; // lwz r5,0(r4); stw r5,0xc(r3)
    let calls: [(u32, usize, &[f64], &[u32]); 5] = [
        (
            ALL,
            4,
            &[1.25, -2.5, 3.75, 4.0, 5.0, -6.0],
            &[
                0x3fa0_0000,
                0xc020_0000,
                0x4070_0000,
                0x4080_0000,
                0x40a0_0000,
                0xc0c0_0000,
            ],
        ),
        (
            ANGLE,
            4,
            &[-0.0, 1.1, 0.5],
            &[0x8000_0000, 0x3f8c_cccc, 0x3f00_0000],
        ),
        (
            DISTANCE,
            7,
            &[0.25, 4.5, -8.0],
            &[0x3e80_0000, 0x4090_0000, 0xc100_0000],
        ),
        (
            POSITION,
            10,
            &[9.0, -2.25, 3.0],
            &[0x4110_0000, 0xc010_0000, 0x4040_0000],
        ),
        (
            DIRECTION,
            13,
            &[0.0, -1.5, 2.0],
            &[0x8000_0000, 0x3fc0_0000, 0xc000_0000],
        ),
    ];
    let object_words = |system: &mut System| -> [u32; 16] {
        std::array::from_fn(|i| system.mem.read_u32(OBJECT + 4 * i as u32).unwrap())
    };

    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-light-initializers-ppc");
        let mut native = fixture.boot("gx-light-initializers-native");
        for (entry, operation) in [
            (ALL, LightInit::Attenuation),
            (ANGLE, LightInit::AngularAttenuation),
            (DISTANCE, LightInit::DistanceAttenuation),
            (POSITION, LightInit::Position),
            (DIRECTION, LightInit::Direction),
            (COLOR, LightInit::Color),
        ] {
            native.register_gx_light_init(entry, operation);
        }
        native.register_gx_matrix_upload(UPLOAD, MatrixUpload::Light);
        native.set_native_accounted(true, 16);
        let mut all = stores(0x10, 6);
        if reordered {
            all.swap(0, 1);
        }
        let angle = stores(0x10, 3);
        let distance = stores(0x1c, 3);
        let position = stores(0x28, 3);
        let upload = light_upload_body();
        for system in [&mut ppc, &mut native] {
            for (entry, body) in [
                (ALL, all.as_slice()),
                (ANGLE, angle.as_slice()),
                (DISTANCE, distance.as_slice()),
                (POSITION, position.as_slice()),
                (DIRECTION, direction.as_slice()),
                (COLOR, copy.as_slice()),
                (UPLOAD, upload.as_slice()),
            ] {
                for (i, &word) in body.iter().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(SLOT, BLOCK | 0x4000_0000).unwrap();
            system.mem.write_u32(BLOCK, 0xffed_1234).unwrap();
            system.mem.write_u32(RGBA, 0x1020_30ff).unwrap();
            for (i, word) in WORDS.into_iter().enumerate() {
                system.mem.write_u32(OBJECT + 4 * i as u32, word).unwrap();
            }
            system.cpu.msr |= guest_cpu::MSR_FP;
            system.cpu.gpr[2] = R2;
            system.cpu.gpr[3] = OBJECT | 0x4000_0000;
            system.cpu.gpr[9] = FIFO;
        }
        let mut expected = WORDS;
        for (entry, start, inputs, words) in calls {
            expected[start..start + words.len()].copy_from_slice(words);
            for system in [&mut ppc, &mut native] {
                for (i, &value) in inputs.iter().enumerate() {
                    system.cpu.fpr[i + 1] = [value, i as f64 + 257.0];
                }
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(object_words(system), expected);
            }
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        expected[3] = 0x1020_30ff;
        let mut stream = vec![0; 30];
        stream.extend([0x10, 0, 0x0f, 0x06, 0x30]);
        stream.extend([0; 12]);
        for &word in &expected[3..] {
            stream.extend(word.to_be_bytes());
        }
        let padding = 128 - stream.len();
        stream.resize(128, 0);
        for system in [&mut ppc, &mut native] {
            system.cpu.gpr[4] = RGBA | 0x4000_0000;
            system.cpu.pc = COLOR;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(object_words(system), expected);
            assert_eq!(system.mem.read_u32(RGBA), Ok(expected[3]));
            system.mem.ram_mut(RAM, 160).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 128).unwrap();
            system.mem.write_u32(PI_WP, RING + 96).unwrap();
            for _ in 0..30 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[4] = 8;
            system.cpu.pc = UPLOAD;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(BLOCK), Ok(0xffed_0001));
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 96));
            assert_eq!(system.mem.ram(RAM + 96, 32), Some(&stream[..32]));
            assert_eq!(system.mem.ram(RAM, 96), Some(&stream[32..]));
            assert_eq!(system.mem.ram(RAM + 128, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(object_words(system), expected);
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.native_report(), (if reordered { 6 } else { 7 }, 0));
    }
}

#[test]
fn accounted_gx_distance_attenuation_matches_the_guest_range_and_coefficients() {
    use gx_light_init::LightInit;

    const ENTRY: u32 = 0x801c_6610;
    const R2: u32 = LIBC_TEST_RAM + 0x4f00;
    const LOW: u32 = R2 - 0x4ec0;
    const HIGH: u32 = R2 - 0x4ea8;
    const SCALE: u32 = R2 - 0x4e94;
    const OBJECT: u32 = STATE + 0x5300;
    let d = |op: u32, reg: u32, base: u32, disp: i32| {
        op << 26 | reg << 21 | base << 16 | (disp as u32 & 0xffff)
    };
    let fpu = |op, dst, left, right, xo| d(op, dst, left, (right << 11) | (xo << 1));
    let sub = |dst, left, right| fpu(59, dst, left, right, 20);
    let div = |dst, left, right| fpu(59, dst, left, right, 18);
    let mul = |dst, left, right| d(59, dst, left, (right << 6) | (25 << 1));
    let cmp = |left, right| fpu(63, 0, left, right, 0);
    let mov = |dst, src| fpu(63, dst, 0, src, 72);
    let branch = |opcode: u32, at: u32, target: u32| opcode | ((target - at) * 4);
    let beq = |at, target| branch(0x4182_0000, at, target);
    let jump = |at, target| branch(0x4800_0000, at, target);
    let nop = 0x6000_0000;
    let code = [
        d(48, 0, 2, -0x4ec0),
        d(48, 5, 2, -0x4ea8),
        cmp(1, 0),
        branch(0x4180_0000, 3, 43), // distance below the lower bound
        cmp(2, 0),
        branch(0x4081_0000, 5, 43), // brightness at or below the lower bound
        cmp(2, 5),
        branch(0x4080_0000, 7, 43), // brightness at or above the upper bound
        d(11, 0, 4, 1),
        beq(9, 15),
        d(11, 0, 4, 2),
        beq(11, 23),
        d(11, 0, 4, 3),
        beq(13, 33),
        jump(14, 43),
        sub(6, 5, 2),
        mul(7, 2, 1),
        div(3, 6, 7),
        mov(4, 0),
        jump(19, 45),
        nop,
        nop,
        nop,
        d(48, 8, 2, -0x4e94),
        sub(6, 5, 2),
        mul(6, 8, 6),
        mul(7, 2, 1),
        mul(8, 1, 7),
        div(3, 6, 7),
        div(4, 6, 8),
        jump(30, 45),
        nop,
        nop,
        sub(6, 5, 2),
        mul(7, 2, 1),
        mul(8, 1, 7),
        mov(3, 0),
        div(4, 6, 8),
        jump(38, 45),
        nop,
        nop,
        nop,
        nop,
        mov(3, 0),
        mov(4, 0),
        d(52, 5, 3, 0x1c),
        d(52, 3, 3, 0x20),
        d(52, 4, 3, 0x24),
        0x4e80_0020,
    ];
    let calls = [
        (1, 2.0, 0.25, 0.5f32, [0x3f80_0000, 0x3fc0_0000, 0]),
        (2, 2.0, 0.25, 0.5, [0x3f80_0000, 0x3f40_0000, 0x3ec0_0000]),
        (3, 2.0, 0.25, 0.5, [0x3f80_0000, 0, 0x3f40_0000]),
        (4, 2.0, 0.25, 0.5, [0x3f80_0000, 0, 0]),
        (1, -1.0, 0.25, 0.5, [0x3f80_0000, 0, 0]),
        (2, 2.0, 1.0, 0.5, [0x3f80_0000, 0, 0]),
        (3, 2.0, 0.0, 0.5, [0x3f80_0000, 0, 0]),
        (2, 2.0, 0.25, 0.25, [0x3f80_0000, 0x3ec0_0000, 0x3e40_0000]),
    ];

    let fixture = DiscFixture::new();
    for reordered in [false, true] {
        let mut ppc = fixture.boot("gx-light-distance-ppc");
        let mut native = fixture.boot("gx-light-distance-native");
        native.register_gx_light_init(ENTRY, LightInit::DistanceFalloff);
        native.set_native_accounted(true, 12);
        let mut body = code;
        if reordered {
            body.swap(45, 46);
        }
        for system in [&mut ppc, &mut native] {
            for (i, word) in body.into_iter().enumerate() {
                system.mem.write_u32(ENTRY + 4 * i as u32, word).unwrap();
            }
            system.mem.write_u32(LOW, 0).unwrap();
            system.mem.write_u32(HIGH, 0x3f80_0000).unwrap();
            system.mem.write_u32(OBJECT + 0x18, 0x1122_3344).unwrap();
            system.mem.write_u32(OBJECT + 0x28, 0xaabb_ccdd).unwrap();
            system.cpu.gpr[2] = R2;
            system.cpu.gpr[3] = OBJECT | 0x4000_0000;
            system.cpu.msr |= guest_cpu::MSR_FP;
        }
        for (mode, distance, brightness, scale, words) in calls {
            for system in [&mut ppc, &mut native] {
                system.mem.write_u32(SCALE, scale.to_bits()).unwrap();
                system.cpu.gpr[4] = mode;
                system.cpu.fpr[1] = [distance, 17.0];
                system.cpu.fpr[2] = [brightness, 23.0];
                system.cpu.pc = ENTRY;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                for (i, word) in words.into_iter().enumerate() {
                    assert_eq!(system.mem.read_u32(OBJECT + 0x1c + 4 * i as u32), Ok(word));
                }
                assert_eq!(system.mem.read_u32(OBJECT + 0x18), Ok(0x1122_3344));
                assert_eq!(system.mem.read_u32(OBJECT + 0x28), Ok(0xaabb_ccdd));
            }
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        assert_eq!(native.native_report(), (if reordered { 0 } else { 8 }, 0));
    }
}
