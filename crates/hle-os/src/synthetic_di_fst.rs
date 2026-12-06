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
    for mode in [0, 1, 2] {
        assert_eq!(rotation(&mut system, mode, 0x20, [0, 0]), 1);
        assert_eq!(query(&mut system, 0xe0), 0);
    }
    assert_eq!(query(&mut system, 0x83), 0x20);
    assert_eq!(rotation(&mut system, 3, 0x20, [DATA, 0x20]), 2);
    assert_eq!(system.mem.ram(DATA, 0x20).unwrap(), &[0xa5; 0x20]);
    let pending = system.save_state();

    assert_eq!(query(&mut system, 0xe0), 0x0005_2400);
    assert_eq!(rotation(&mut system, 2, 0x20, [0, 0]), 1);
    assert_eq!(query(&mut system, 0x84), 0x0005_2400);
    assert_eq!(query(&mut system, 0x83), 0x20);
    assert_eq!(query(&mut system, 0xe0), 0);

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
