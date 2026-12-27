use super::*;

fn file_table(offset: u32, size: usize) -> [u8; 32] {
    let mut fst = [0; 32];
    fst[0] = 1;
    fst[8..12].copy_from_slice(&2u32.to_be_bytes());
    fst[16..20].copy_from_slice(&(offset / 4).to_be_bytes());
    fst[20..24].copy_from_slice(&(size as u32).to_be_bytes());
    fst[24..30].copy_from_slice(b"asset\0");
    fst
}

#[test]
fn guest_di_short_world_map_stream_read_reports_error_without_dma() {
    // E1 FST entry 927. The stream can disappear or shrink after mount,
    // even though the requested block is entirely within its FST extent.
    const START: u32 = 0x3d48_7000; // disc words
    const BLOCK: u32 = 0x3d4a_70e8;
    const LEN: u32 = 0x4000;
    const DEVICE: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const DATA: u32 = 0x8000;
    let fixture = DiscFixture::new();
    let asset = fixture.0.join("files/asset");
    fs::create_dir(fixture.0.join("files")).unwrap();
    let bytes = vec![0x5a; 0x110d20];
    fs::write(&asset, &bytes).unwrap();
    fs::write(
        fixture.0.join("sys/fst.bin"),
        file_table(START * 4, bytes.len()),
    )
    .unwrap();
    let mut system = fixture.boot("guest-di-stream");
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    let transfer = |s: &mut System, op: u32, len, offset| {
        s.mem.write_u32(COMMAND, op << 24).unwrap();
        s.mem.write_u32(COMMAND + 4, len).unwrap();
        s.mem.write_u32(COMMAND + 8, offset).unwrap();
        guest_ipc_request(s, 6, fd, &[op, COMMAND, 0x20, DATA, len])
    };
    let dma = |s: &System, byte| {
        assert!(s
            .mem
            .ram(DATA, LEN as usize)
            .unwrap()
            .iter()
            .all(|&b| b == byte));
    };
    assert_eq!(transfer(&mut system, 0x71, LEN, BLOCK), 1);
    dma(&system, 0x5a);
    // Leave a partial block in the host file. Even its readable prefix
    // must not be published to the guest when read_exact fails.
    fs::write(&asset, &bytes[..((BLOCK - START) * 4 + LEN / 2) as usize]).unwrap();
    system.mem.ram_mut(DATA, LEN as usize).unwrap().fill(0xcc);
    assert_eq!(transfer(&mut system, 0x71, LEN, BLOCK), 2);
    dma(&system, 0xcc);
    assert_eq!(transfer(&mut system, 0xe0, 4, 0), 1);
    assert_eq!(system.mem.read_u32(DATA), Ok(0x0003_1100));
}

#[test]
fn guest_di_eject_waits_for_reinsertion_across_checkpoint() {
    const IPC: u32 = 0xcd00_0000;
    const CODE: u32 = ACTOR + 0x300;
    const DEVICE: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const OUTPUT: u32 = 0x5300;
    const WAIT: u32 = 0x5400;
    const VECTORS: u32 = 0x5500;
    const TMD: u32 = 0x5600;
    const ES: u32 = 0x5800;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-eject");
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);

    let transfer = |system: &mut System, opcode: u32, word1, word2, len| {
        system.mem.write_u32(COMMAND, opcode << 24).unwrap();
        system.mem.write_u32(COMMAND + 4, word1).unwrap();
        system.mem.write_u32(COMMAND + 8, word2).unwrap();
        let out = if len == 0 { 0 } else { OUTPUT };
        guest_ipc_request(system, 6, fd, &[opcode, COMMAND, 0x20, out, len])
    };
    let query = |system: &mut System, opcode| {
        assert_eq!(transfer(system, opcode, 0, 0, 4), 1);
        system.mem.read_u32(OUTPUT).unwrap()
    };
    let partition_request = |system: &mut System, opcode| {
        system.mem.write_u32(COMMAND, opcode << 24).unwrap();
        system.mem.write_u32(COMMAND + 4, 0).unwrap();
        let vectors = [(COMMAND, 0x20), (0, 0), (0, 0), (TMD, 0x18c), (ES, 4)];
        for (i, (address, size)) in vectors.into_iter().enumerate() {
            let at = VECTORS + 8 * i as u32;
            system.mem.write_u32(at, address).unwrap();
            system.mem.write_u32(at + 4, size).unwrap();
        }
        guest_ipc_request(system, 7, fd, &[opcode, 3, 2, VECTORS])
    };
    let signal = |system: &mut System, control| {
        system.cpu.pc = CODE;
        system.cpu.gpr[3..6].copy_from_slice(&[WAIT, IPC, control]);
        system.run_slice(2, |_, _, _| true).unwrap();
        (
            system.mem.read_u32(IPC + 4).unwrap(),
            system.mem.read_u32(IPC + 8).unwrap(),
        )
    };

    let legacy = system.save_state();
    assert_eq!(transfer(&mut system, 0xe3, 1, 0, 3), 128);
    assert_eq!(query(&mut system, 0x88), 2);
    assert_eq!(transfer(&mut system, 0x89, 0, 0, 0), 1);
    assert_eq!(transfer(&mut system, 0xe3, 1, 0, 4), 1);
    assert_eq!(query(&mut system, 0x88), 1);
    assert_eq!(query(&mut system, 0x7a), 7);
    assert_eq!(query(&mut system, 0xe0), 0x0100_0000);
    for (opcode, len) in [(0x70, 0x20), (0x8d, 0x20), (0xda, 0x40)] {
        assert!(system.mem.fill_ram(OUTPUT, 0xa5, len as usize));
        assert_eq!(transfer(&mut system, opcode, len, 0, len), 2);
        assert!(system
            .mem
            .ram(OUTPUT, len as usize)
            .unwrap()
            .iter()
            .all(|&b| b == 0xa5));
        assert_eq!(query(&mut system, 0xe0), 0x0102_3a00);
    }
    assert_eq!(transfer(&mut system, 0x71, 0x20, 0, 0x20), 32);
    assert!(system.mem.fill_ram(TMD, 0xa5, 0x18c));
    system.mem.write_u32(ES, 0xabab_abab).unwrap();
    assert_eq!(partition_request(&mut system, 0x8b), 32);
    assert_eq!(system.mem.ram(TMD, 0x18c), Some([0xa5; 0x18c].as_slice()));
    assert_eq!(system.mem.read_u32(ES), Ok(0xabab_abab));

    let malformed = [0x79, COMMAND, 0x1f, 0, 0];
    assert_eq!(guest_ipc_request(&mut system, 6, fd, &malformed), 32);
    system.mem.write_u32(COMMAND, 0x7900_0000).unwrap();
    for (i, word) in [6, 0, fd, 0x79, COMMAND, 0x20, 0, 0]
        .into_iter()
        .enumerate()
    {
        system.mem.write_u32(WAIT + 4 * i as u32, word).unwrap();
    }
    assert_eq!(signal(&mut system, 1), (2, WAIT));
    assert_eq!(signal(&mut system, 2), (0, WAIT));
    assert_eq!(system.mem.read_u32(WAIT), Ok(6));

    let mut restored = fixture.boot("guest-di-eject-restored");
    restored.load_state(system.save_state()).unwrap();
    for candidate in [&mut system, &mut restored] {
        assert_eq!(query(candidate, 0x7a), 7);
        assert_eq!(transfer(candidate, 0x85, 0, 0, 0), 1);
        assert_eq!(query(candidate, 0x7a), 5);
        assert_eq!(transfer(candidate, 0x86, 0, 0, 0), 1);
        assert_eq!(query(candidate, 0x7a), 1);
        assert_eq!(transfer(candidate, 0x8a, 1, 0, 0), 1);
        assert_eq!(query(candidate, 0x88), 1);
        assert_eq!(candidate.mem.read_u32(WAIT), Ok(6));

        candidate.hw.borrow_mut().ios.set_disc_inserted(true);
        assert_eq!(signal(candidate, 0), (4, WAIT));
        assert_eq!(candidate.mem.read_u32(WAIT), Ok(8));
        assert_eq!(candidate.mem.read_u32(WAIT + 4), Ok(4));
        assert_eq!(signal(candidate, 4), (0, WAIT));
        assert_eq!(query(candidate, 0x88), 2);
        assert_eq!(query(candidate, 0x7a), 4);
        assert_eq!(transfer(candidate, 0x70, 0, 0, 0x20), 2);
        assert_eq!(query(candidate, 0xe0), 0x0206_2800);
        assert_eq!(transfer(candidate, 0x8a, 1, 0, 0), 1);
        assert_eq!(transfer(candidate, 0x70, 0, 0, 0x20), 1);
        assert_eq!(partition_request(candidate, 0xff), 128);
        assert_eq!(
            candidate.mem.ram(TMD, 0x18c),
            Some([0xa5; 0x18c].as_slice())
        );
        assert_eq!(candidate.mem.read_u32(ES), Ok(0xabab_abab));
        assert_eq!(transfer(candidate, 0x71, 0x20, 0, 0x20), 32);
        assert_eq!(partition_request(candidate, 0x8b), 1);
        assert_eq!(partition_request(candidate, 0xff), 128);
        assert_eq!(candidate.mem.read_u32(ES), Ok(0));
        assert_eq!(transfer(candidate, 0x71, 0x20, 0, 0x20), 1);
        assert_eq!(candidate.mem.ram(OUTPUT, 6), Some(b"TEST00".as_slice()));
        assert_eq!(transfer(candidate, 0xe3, 1, 1, 4), 1);
        assert_eq!(query(candidate, 0x88), 2);
    }
    restored.load_state(legacy).unwrap();
    assert_eq!(query(&mut restored, 0x7a), 0);
    assert_eq!(transfer(&mut restored, 0x79, 0, 0, 0), 4);
}

#[test]
fn guest_di_cover_register_shares_the_ios_latch_and_pi_interrupt() {
    const STATUS: u32 = 0xcd00_6000;
    const MIRRORED_STATUS: u32 = 0xcd80_6000;
    const CVR: u32 = 0xcd00_6004;
    const LEGACY_CVR: u32 = 0xcc00_6004;
    const MIRRORED_CVR: u32 = 0xcd80_6004;
    const PI_CAUSE: u32 = 0xcc00_3000;
    const PI_MASK: u32 = 0xcc00_3004;
    const DI_IRQ: u32 = 4;
    const CODE: u32 = ACTOR + 0x380;
    const DEVICE: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const OUTPUT: u32 = 0x5300;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-cover-mmio");
    let access = |system: &mut System, instruction, address, value| {
        system.mem.write_u32(CODE, instruction).unwrap();
        system.cpu.pc = CODE;
        system.cpu.gpr[3..5].copy_from_slice(&[address, value]);
        system.cpu.step(&mut system.mem).unwrap();
        system.cpu.gpr[4]
    };
    let read = |system: &mut System, address| access(system, 0x8083_0000, address, 0); // lwz r4,0(r3)
    let write = |system: &mut System, address, value| access(system, 0x9083_0000, address, value); // stw r4,0(r3)
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    let ioctl = |system: &mut System, opcode, output, length| {
        system.mem.write_u32(COMMAND, opcode << 24).unwrap();
        assert_eq!(
            guest_ipc_request(system, 6, fd, &[opcode, COMMAND, 0x20, output, length]),
            1
        );
    };
    let query = |system: &mut System, opcode| {
        ioctl(system, opcode, OUTPUT, 4);
        system.mem.read_u32(OUTPUT).unwrap()
    };

    assert_eq!(query(&mut system, 0x95), 0x0a);
    assert_eq!(read(&mut system, STATUS), 0x0a);
    assert_eq!(read(&mut system, CVR), 0);
    system.hw.borrow_mut().ios.set_disc_inserted(false);
    assert_eq!(read(&mut system, CVR), 5);
    assert_eq!(query(&mut system, 0x7a), 5);
    assert_eq!(read(&mut system, PI_CAUSE) & DI_IRQ, 0);

    write(&mut system, LEGACY_CVR, 2);
    assert_eq!(read(&mut system, MIRRORED_CVR), 7);
    assert_eq!(query(&mut system, 0x7a), 7);
    assert_eq!(read(&mut system, PI_CAUSE) & DI_IRQ, DI_IRQ);
    assert!(!system.hw.borrow().interrupt_pending());
    write(&mut system, PI_MASK, DI_IRQ);
    assert!(system.hw.borrow().interrupt_pending());

    let legacy = system.save_state();
    write(&mut system, MIRRORED_STATUS, 0xffff_fffe);
    access(&mut system, 0x9883_0000, STATUS + 3, 0); // stb r4,0(r3)
    assert_eq!(read(&mut system, STATUS), 0x2a);
    assert_eq!(query(&mut system, 0x95), 0x2a);
    assert_eq!(read(&mut system, CVR), 7);

    let mut restored = fixture.boot("guest-di-cover-mmio-restored");
    restored.load_state(system.save_state()).unwrap();
    assert_eq!(read(&mut restored, CVR), 7);
    assert_eq!(read(&mut restored, STATUS), 0x2a);
    assert_eq!(query(&mut restored, 0x95), 0x2a);
    assert_eq!(read(&mut restored, PI_CAUSE) & DI_IRQ, DI_IRQ);
    assert!(restored.hw.borrow().interrupt_pending());
    access(&mut restored, 0x9883_0000, CVR, 0); // stb r4,0(r3)
    assert_eq!(read(&mut restored, CVR), 7);
    restored.mem.write_u32(CODE, 0x4800_0000).unwrap(); // b .
    restored.cpu.pc = CODE;
    restored.cpu.msr |= guest_cpu::MSR_EE;
    let interrupts = restored.interrupts();
    restored.run_slice(1, |_, _, _| true).unwrap();
    assert_eq!(restored.interrupts(), interrupts + 1);
    assert_eq!(restored.cpu.pc, 0x500);
    assert_eq!(restored.cpu.spr[guest_cpu::SPR_SRR0], CODE);

    write(&mut restored, CVR, 6);
    assert_eq!(read(&mut restored, CVR), 3);
    assert_eq!(read(&mut restored, PI_CAUSE) & DI_IRQ, 0);
    ioctl(&mut restored, 0x85, 0, 0);
    restored.hw.borrow_mut().ios.set_disc_inserted(true);
    assert_eq!(read(&mut restored, CVR), 4);
    assert_eq!(read(&mut restored, PI_CAUSE) & DI_IRQ, 0);
    ioctl(&mut restored, 0x89, 0, 0);
    assert_eq!(read(&mut restored, CVR), 6);
    assert_eq!(read(&mut restored, PI_CAUSE) & DI_IRQ, DI_IRQ);
    ioctl(&mut restored, 0x86, 0, 0);
    assert_eq!(read(&mut restored, CVR), 2);
    assert_eq!(query(&mut restored, 0x7a), 2);
    assert!(!restored.hw.borrow().interrupt_pending());

    for reset in [0x7e, 0x8a] {
        write(&mut restored, STATUS, 0x20);
        assert_eq!(query(&mut restored, 0x95), 0x20);
        ioctl(&mut restored, reset, 0, 0);
        assert_eq!(read(&mut restored, STATUS), 0x2a);
        assert_eq!(read(&mut restored, PI_CAUSE) & DI_IRQ, 0);
    }

    restored.load_state(legacy).unwrap();
    assert_eq!(read(&mut restored, CVR), 7);
    assert_eq!(read(&mut restored, STATUS), 0x0a);
    assert_eq!(query(&mut restored, 0x95), 0x0a);
}

#[test]
fn guest_di_rereads_the_mounted_fst_and_republishes_explicit_replacements() {
    const FST_OFFSET: u32 = 0x4400;
    const ORIGINAL_OFFSET: u32 = 0x5000;
    const REPLACEMENT_OFFSET: u32 = 0x8000;
    const DEVICE: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    let fixture = DiscFixture::new();
    let fst_path = fixture.0.join("sys/fst.bin");
    let original = b"original";
    let replacement = b"replaced!";
    fs::create_dir(fixture.0.join("files")).unwrap();
    fs::write(fixture.0.join("files/asset"), original).unwrap();

    for system_area in [false, true] {
        if system_area {
            let mut raw = vec![0; 0x50000];
            raw[..6].copy_from_slice(b"TEST00");
            raw[0x40000..0x40008].copy_from_slice(&[0, 0, 0, 1, 0, 1, 0, 8]);
            raw[0x40020..0x40028].copy_from_slice(&[0, 3, 0xe0, 0, 0, 0, 0, 0]);
            fs::write(fixture.0.join("disc-system.bin"), raw).unwrap();
        }
        let mounted = file_table(ORIGINAL_OFFSET, original.len());
        fs::write(&fst_path, mounted).unwrap();
        let mut system = fixture.boot("guest-di-mounted-fst");
        let boot_fst = system.mem.read_u32(0x8000_0038).unwrap();
        assert_eq!(
            system.mem.ram(boot_fst, mounted.len()),
            Some(mounted.as_slice())
        );
        system
            .mem
            .ram_mut(DEVICE, 8)
            .unwrap()
            .copy_from_slice(b"/dev/di\0");
        let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
        assert_eq!(fd, 0);
        let check_read = |system: &mut System, offset, expected: &[u8]| {
            assert!(system.mem.fill_ram(DATA, 0xA5, 0x24));
            system.mem.write_u32(COMMAND, 0x7100_0000).unwrap();
            system
                .mem
                .write_u32(COMMAND + 4, expected.len() as u32)
                .unwrap();
            system.mem.write_u32(COMMAND + 8, offset / 4).unwrap();
            assert_eq!(
                guest_ipc_request(system, 6, fd, &[0x71, COMMAND, 0x20, DATA, 0x24]),
                1
            );
            assert_eq!(system.mem.ram(DATA, expected.len()), Some(expected));
            assert_eq!(system.mem.read_u8(DATA + expected.len() as u32), Ok(0xA5));
        };

        let edited = file_table(0x6000, original.len());
        fs::write(&fst_path, edited).unwrap();
        check_read(&mut system, FST_OFFSET, &mounted);
        check_read(&mut system, ORIGINAL_OFFSET, original);

        assert!(system
            .hw
            .borrow_mut()
            .ios
            .disc
            .replace("/asset", replacement.to_vec()));
        check_read(
            &mut system,
            FST_OFFSET,
            &file_table(REPLACEMENT_OFFSET, replacement.len()),
        );
        check_read(&mut system, REPLACEMENT_OFFSET, replacement);
        check_read(&mut system, ORIGINAL_OFFSET, original);
        assert_eq!(fs::read(&fst_path).unwrap(), edited);
    }
}

#[test]
fn guest_di_rotation_mode_reports_field_error_without_dma() {
    const IMMEDIATE: u32 = 0xcd00_6020;
    const IMMEDIATE_MIRROR: u32 = 0xcd80_6020;
    const CODE: u32 = ACTOR + 0x380;
    const DEVICE: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const REGISTER: u32 = 0x5400;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-rotation-mode");
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    system.mem.write_u32(COMMAND, 0x7000_0000).unwrap();
    assert_eq!(
        guest_ipc_request(&mut system, 6, fd, &[0x70, COMMAND, 0x20, DATA, 0x20]),
        1
    );
    assert!(system.mem.fill_ram(DATA, 0xa5, 0x20));

    let rotation = |system: &mut System, mode, size, [out, len]: [u32; 2]| {
        system.mem.write_u32(COMMAND, 0xdd00_0000).unwrap();
        system.mem.write_u32(COMMAND + 4, mode).unwrap();
        guest_ipc_request(system, 6, fd, &[0xdd, COMMAND, size, out, len])
    };
    let query = |system: &mut System, opcode| {
        system.mem.write_u32(COMMAND, opcode << 24).unwrap();
        assert_eq!(
            guest_ipc_request(system, 6, fd, &[opcode, COMMAND, 0x20, REGISTER, 4]),
            1
        );
        system.mem.read_u32(REGISTER).unwrap()
    };
    let access = |system: &mut System, instruction, address, value| {
        system.mem.write_u32(CODE, instruction).unwrap();
        system.cpu.pc = CODE;
        system.cpu.gpr[3..5].copy_from_slice(&[address, value]);
        system.cpu.step(&mut system.mem).unwrap();
        system.cpu.gpr[4]
    };
    for mode in [0, 1, 2] {
        assert_eq!(rotation(&mut system, mode, 0x20, [0, 0]), 1);
        assert_eq!(query(&mut system, 0xe0), 0);
    }
    assert_eq!(query(&mut system, 0x83), 0x20);
    assert_eq!(rotation(&mut system, 3, 0x20, [DATA, 0x20]), 2);
    assert_eq!(system.mem.ram(DATA, 0x20).unwrap(), &[0xa5; 0x20]);
    for (opcode, size, result) in [
        (0xff, 0x20, 32),
        (0x7f, 0x20, 128),
        (0x87, 0x20, 1),
        (0x87, 0x1f, 32),
    ] {
        system.mem.write_u32(COMMAND, opcode << 24).unwrap();
        assert_eq!(
            guest_ipc_request(&mut system, 6, fd, &[opcode, COMMAND, size, DATA, 0x20]),
            result,
            "IOS disc command {opcode:#04x} with {size:#x} input bytes"
        );
        assert_eq!(system.mem.ram(DATA, 0x20).unwrap(), &[0xa5; 0x20]);
    }
    let pending = system.save_state();

    assert_eq!(query(&mut system, 0xe0), 0x0005_2400);
    assert_eq!(access(&mut system, 0x8083_0000, IMMEDIATE, 0), 0x0005_2400); // lwz r4,0(r3)
    let immediate = system.save_state();
    assert_eq!(rotation(&mut system, 2, 0x20, [0, 0]), 1);
    assert_eq!(query(&mut system, 0x84), 0x0005_2400);
    assert_eq!(query(&mut system, 0x83), 0x20);

    access(&mut system, 0x9083_0000, IMMEDIATE_MIRROR, 0x1234_5678); // stw r4,0(r3)
    access(&mut system, 0x9883_0000, IMMEDIATE + 3, 0xaa); // stb r4,0(r3)
    assert_eq!(query(&mut system, 0x84), 0x1234_5678);
    assert_eq!(query(&mut system, 0xe0), 0);
    assert_eq!(access(&mut system, 0x8083_0000, IMMEDIATE, 0), 0);

    system.load_state(immediate).unwrap();
    assert_eq!(query(&mut system, 0x84), 0x0005_2400);
    assert_eq!(
        access(&mut system, 0x8083_0000, IMMEDIATE_MIRROR, 0),
        0x0005_2400
    );

    system.load_state(pending).unwrap();
    assert_eq!(rotation(&mut system, 2, 0x1c, [0, 0]), 32);
    assert_eq!(
        guest_ipc_request(&mut system, 6, fd, &[0xdd, COMMAND + 2, 0x20, 0, 0]),
        32
    );
    assert_eq!(query(&mut system, 0xe0), 0x0005_2400);
    assert_eq!(rotation(&mut system, 3, 0x20, [0, 0]), 2);
    assert_eq!(rotation(&mut system, 2, 0x20, [0, 0]), 1);
    assert_eq!(query(&mut system, 0xe0), 0);
}

#[test]
fn guest_di_retail_metadata_requests_report_drive_errors() {
    const DEVICE: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const RESULT: u32 = 0x5300;
    const DATA: u32 = 0x5600;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-retail-metadata");
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    let issue = |system: &mut System, opcode, arg, out, len| {
        system.mem.write_u32(COMMAND, opcode << 24).unwrap();
        system.mem.write_u32(COMMAND + 4, arg).unwrap();
        guest_ipc_request(system, 6, fd, &[opcode, COMMAND, 0x20, out, len])
    };
    let query = |system: &mut System, opcode| {
        assert_eq!(issue(system, opcode, 0, RESULT, 4), 1);
        system.mem.read_u32(RESULT).unwrap()
    };
    assert!(system.mem.fill_ram(DATA, 0xa5, 0x800));
    for opcode in [0x80, 0x82] {
        assert_eq!(issue(&mut system, 0x12, 0, RESULT, 0x20), 1);
        assert_eq!(issue(&mut system, opcode, 0, DATA, 0x7ff), 16);
        assert_eq!(issue(&mut system, opcode, 0, DATA + 4, 0x800), 128);
        assert_eq!(query(&mut system, 0x83), 0x20);
        assert_eq!(issue(&mut system, opcode, 0, DATA, 0x800), 2);
        assert_eq!(query(&mut system, 0x83), 0x800);
        assert_eq!(system.mem.ram(DATA, 0x800).unwrap(), &[0xa5; 0x800]);
        assert_eq!(query(&mut system, 0xe0), 0x0005_2000);
    }

    assert_eq!(issue(&mut system, 0xdd, 3, 0, 0), 2);
    assert_eq!(query(&mut system, 0xe0), 0x0005_2400);
    assert_eq!(issue(&mut system, 0x81, 0, DATA, 3), 128);
    assert_eq!(system.mem.read_u32(DATA), Ok(0xa5a5_a5a5));
    assert_eq!(query(&mut system, 0x84), 0x0005_2400);
    assert_eq!(issue(&mut system, 0x81, 0, DATA, 8), 2);
    assert_eq!(system.mem.read_u32(DATA), Ok(0x0005_2400));
    assert_eq!(system.mem.read_u32(DATA + 4), Ok(0xa5a5_a5a5));
    assert_eq!(query(&mut system, 0x83), 0x800);
    assert_eq!(query(&mut system, 0xe0), 0x0005_2000);
}
