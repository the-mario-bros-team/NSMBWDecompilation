use super::*;

#[test]
fn guest_isfs_uses_recorded_title_identity_for_namespace_permissions() {
    const DEVICE: u32 = 0x5100;
    const INPUT: u32 = 0x5200;
    const PATH: u32 = 0x5300;
    const OUTPUT: u32 = 0x5400;
    const VECTORS: u32 = 0x5500;
    const UID: u32 = 0x102a;
    const GID: u16 = 0x4242;
    const DENIED: u32 = -102i32 as u32;

    let fixture = DiscFixture::new();
    let title = Version::E1.title_id();
    let mut tmd = [0; 0x1e4];
    tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
    tmd[0x18c..0x194].copy_from_slice(&title.to_be_bytes());
    tmd[0x198..0x19a].copy_from_slice(&GID.to_be_bytes());
    fs::write(fixture.0.join("tmd.bin"), tmd).unwrap();
    let nand = fixture.0.join("guest-isfs-identity");
    fs::create_dir_all(nand.join("sys")).unwrap();
    for directory in ["group", "other", "owner-deny"] {
        fs::create_dir(nand.join(directory)).unwrap();
    }
    fs::write(nand.join("group/entry"), []).unwrap();

    let open_fs = |system: &mut System| {
        system
            .mem
            .ram_mut(DEVICE, 8)
            .unwrap()
            .copy_from_slice(b"/dev/fs\0");
        let fd = guest_ipc_request(system, 1, 0, &[DEVICE, 0]);
        assert_eq!(fd, 0);
        fd
    };
    let set_path = |system: &mut System, address, path: &[u8]| {
        let record = system.mem.ram_mut(address, 64).unwrap();
        record.fill(0);
        record[..path.len()].copy_from_slice(path);
    };
    let attributes =
        |system: &mut System, fd, op, path: &[u8], owner: u32, group: u16, modes: [u8; 3]| {
            let mut record = [0; 0x4a];
            record[..4].copy_from_slice(&owner.to_be_bytes());
            record[4..6].copy_from_slice(&group.to_be_bytes());
            record[6..6 + path.len()].copy_from_slice(path);
            record[0x46..0x49].copy_from_slice(&modes);
            system
                .mem
                .ram_mut(INPUT, 0x4a)
                .unwrap()
                .copy_from_slice(&record);
            guest_ipc_request(system, 6, fd, &[op, INPUT, 0x4a, 0, 0])
        };

    let mut legacy = fixture.boot("guest-isfs-identity");
    let fd = open_fs(&mut legacy);
    for (path, owner, group, modes) in [
        (b"/group".as_slice(), UID + 1, GID, [0, 1, 0]),
        (b"/other", UID + 2, GID + 1, [0, 0, 2]),
        (b"/owner-deny", UID, GID, [0, 3, 3]),
    ] {
        assert_eq!(attributes(&mut legacy, fd, 5, path, owner, group, modes), 0);
    }
    drop(legacy);

    let mut uid_sys = Vec::new();
    uid_sys.extend_from_slice(&0x0000_0001_0000_0002u64.to_be_bytes());
    uid_sys.extend_from_slice(&0x1000u32.to_be_bytes());
    uid_sys.extend_from_slice(&(title ^ 1).to_be_bytes());
    uid_sys.extend_from_slice(&(UID - 1).to_be_bytes());
    let uid_path = nand.join("sys/uid.sys");
    fs::write(&uid_path, &uid_sys).unwrap();

    let mut system = fixture.boot("guest-isfs-identity");
    uid_sys.extend_from_slice(&title.to_be_bytes());
    uid_sys.extend_from_slice(&UID.to_be_bytes());
    assert_eq!(fs::read(uid_path).unwrap(), uid_sys);
    let fd = open_fs(&mut system);
    let getattr = |system: &mut System, path| {
        set_path(system, PATH, path);
        guest_ipc_request(system, 6, fd, &[6, PATH, 64, OUTPUT, 0x4a])
    };
    let count = |system: &mut System, path| {
        set_path(system, PATH, path);
        for (i, word) in [PATH, 64, OUTPUT, 4].into_iter().enumerate() {
            system.mem.write_u32(VECTORS + 4 * i as u32, word).unwrap();
        }
        guest_ipc_request(system, 7, fd, &[4, 1, 1, VECTORS])
    };

    assert_eq!(
        attributes(&mut system, fd, 3, b"/owned", UID + 1, GID + 1, [3, 1, 0]),
        0
    );
    assert_eq!(getattr(&mut system, b"/owned"), 0);
    assert_eq!(system.mem.read_u32(OUTPUT), Ok(UID));
    assert_eq!(system.mem.read_u16(OUTPUT + 4), Ok(GID));
    assert_eq!(count(&mut system, b"/group"), 0);
    assert_eq!(system.mem.read_u32(OUTPUT), Ok(1));
    assert_eq!(getattr(&mut system, b"/group/entry"), 0);
    assert_eq!(
        attributes(&mut system, fd, 9, b"/group/denied", 0, 0, [3, 0, 0]),
        DENIED
    );
    assert!(!nand.join("group/denied").exists());
    assert_eq!(
        attributes(&mut system, fd, 5, b"/group", UID + 1, GID, [3, 3, 3]),
        DENIED
    );

    assert!(system.mem.fill_ram(OUTPUT, 0x5a, 0x4a));
    assert_eq!(count(&mut system, b"/other"), DENIED);
    assert_eq!(count(&mut system, b"/owner-deny"), DENIED);
    assert_eq!(system.mem.read_u32(OUTPUT), Ok(0x5a5a_5a5a));
    assert_eq!(
        attributes(&mut system, fd, 5, b"/owner-deny", UID + 1, GID, [3, 0, 0]),
        DENIED
    );
    assert_eq!(
        attributes(&mut system, fd, 5, b"/owner-deny", UID, GID, [3, 0, 0]),
        0
    );
    assert_eq!(count(&mut system, b"/owner-deny"), 0);

    assert_eq!(
        attributes(&mut system, fd, 9, b"/other/move", 0, 0, [3, 0, 0]),
        0
    );
    assert!(system.mem.fill_ram(OUTPUT, 0x5a, 0x4a));
    assert_eq!(getattr(&mut system, b"/other/move"), DENIED);
    assert_eq!(system.mem.ram(OUTPUT, 0x4a), Some([0x5a; 0x4a].as_slice()));
    set_path(&mut system, INPUT, b"/other/move");
    set_path(&mut system, INPUT + 64, b"/group/move");
    assert_eq!(
        guest_ipc_request(&mut system, 6, fd, &[8, INPUT, 128, 0, 0]),
        DENIED
    );
    assert!(nand.join("other/move").is_file());
    set_path(&mut system, INPUT + 64, b"/owned/move");
    assert_eq!(
        guest_ipc_request(&mut system, 6, fd, &[8, INPUT, 128, 0, 0]),
        0
    );
    assert_eq!(getattr(&mut system, b"/owned/move"), 0);
    assert_eq!(system.mem.read_u32(OUTPUT), Ok(UID));
    assert_eq!(system.mem.read_u16(OUTPUT + 4), Ok(GID));
    set_path(&mut system, INPUT, b"/group/entry");
    assert_eq!(
        guest_ipc_request(&mut system, 6, fd, &[7, INPUT, 64, 0, 0]),
        DENIED
    );
    assert!(nand.join("group/entry").is_file());
    set_path(&mut system, INPUT, b"/owned/move");
    assert_eq!(
        guest_ipc_request(&mut system, 6, fd, &[7, INPUT, 64, 0, 0]),
        0
    );
    assert!(!nand.join("owned/move").exists());
}

#[test]
fn guest_isfs_vector_tables_require_a_complete_ram_span() {
    const DEVICE: u32 = 0x5100;
    const PATH: u32 = 0x5200;
    const VECTORS: u32 = 0x5300;
    const COUNT: u32 = 0x5400;
    const NAMES: u32 = 0x5500;
    const USAGE: u32 = 0x5600;
    const FS_EINVAL: u32 = -101i32 as u32;
    const MARKER: u32 = 0xA5A5_A5A5;

    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-isfs-vectors");
    let folder = fixture.0.join("guest-isfs-vectors/saves");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("entry"), [7]).unwrap();
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/fs\0");
    system
        .mem
        .ram_mut(PATH, 7)
        .unwrap()
        .copy_from_slice(b"/saves\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);

    let table = |system: &mut System, at, entries: &[(u32, u32)]| {
        for (i, &(address, length)) in entries.iter().enumerate() {
            let entry = at + 8 * i as u32;
            system.mem.write_u32(entry, address).unwrap();
            system.mem.write_u32(entry + 4, length).unwrap();
        }
    };
    let count_only = [(PATH, 64), (COUNT, 4)];
    let truncated = guest_mem::MEM1_SIZE as u32 - 8;
    table(&mut system, truncated, &count_only[..1]);
    let boot_words = system.mem.ram(0, 16).unwrap().to_vec();
    // The ABI reserves zero as a null pointer even if the guest RAM mapping
    // at that address contains fields that resemble a valid vector table.
    table(&mut system, 0, &count_only);
    system.mem.write_u32(COUNT, MARKER).unwrap();
    for invalid in [0, truncated] {
        assert_eq!(
            guest_ipc_request(&mut system, 7, fd, &[4, 1, 1, invalid]),
            FS_EINVAL
        );
        assert_eq!(system.mem.read_u32(COUNT), Ok(MARKER));
    }
    system
        .mem
        .ram_mut(0, 16)
        .unwrap()
        .copy_from_slice(&boot_words);

    table(&mut system, VECTORS, &count_only);
    assert_eq!(
        guest_ipc_request(&mut system, 7, fd, &[4, 1, 1, VECTORS]),
        0
    );
    assert_eq!(system.mem.read_u32(COUNT), Ok(1));

    assert!(system.mem.fill_ram(NAMES, 0xA5, 16));
    table(
        &mut system,
        VECTORS,
        &[(PATH, 64), (COUNT, 4), (NAMES, 13), (COUNT, 4)],
    );
    assert_eq!(
        guest_ipc_request(&mut system, 7, fd, &[4, 2, 2, VECTORS]),
        0
    );
    assert_eq!(system.mem.read_u32(COUNT), Ok(1));
    assert_eq!(
        system.mem.ram(NAMES, 16).unwrap(),
        b"entry\0\0\0\0\0\0\0\0\xa5\xa5\xa5"
    );

    table(
        &mut system,
        VECTORS,
        &[(PATH, 64), (USAGE, 4), (USAGE + 4, 4)],
    );
    assert_eq!(
        guest_ipc_request(&mut system, 7, fd, &[12, 1, 2, VECTORS]),
        0
    );
    assert_eq!(system.mem.read_u32(USAGE), Ok(1));
    assert_eq!(system.mem.read_u32(USAGE + 4), Ok(2));
}
