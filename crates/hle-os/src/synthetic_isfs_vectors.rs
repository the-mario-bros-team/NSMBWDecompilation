use super::*;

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
