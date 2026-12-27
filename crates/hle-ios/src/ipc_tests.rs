//! Synthetic NAND and IPC requests. No installed saves are used.
use super::tests::Fixture;
use super::*;
use guest_mem::NullMmio;

fn machine() -> (Fixture, Ios, Mem) {
    let f = Fixture::new();
    let ios = Ios::new(&f.disc(), f.0.join("nand"), 0).unwrap();
    (f, ios, Mem::new(Box::new(NullMmio)))
}

fn call(ios: &mut Ios, m: &mut Mem, cmd: u32, fd: i32, args: &[u32]) -> i32 {
    let req = 0x1000;
    assert!(m.fill_ram(req, 0, 64));
    m.write_u32(req, cmd).unwrap();
    m.write_u32(req + 8, fd as u32).unwrap();
    for (index, arg) in args.iter().enumerate() {
        m.write_u32(req + 12 + index as u32 * 4, *arg).unwrap();
    }
    assert!(ios.execute(m, req));
    assert_eq!(m.read_u32(req), Ok(CMD_REPLY));
    assert_eq!(m.read_u32(req + 8), Ok(cmd));
    m.read_u32(req + 4).unwrap() as i32
}

#[test]
fn address_ceiling_does_not_wrap_ipc_arguments() {
    let (_f, mut ios, mut m) = machine();
    assert!(m.fill_ram(0, 0xa5, 32));
    for addr in [u32::MAX, 0xffff_fff8, 0xffff_fff0] {
        assert!(!ios.execute(&mut m, addr));
    }
    assert_eq!(m.ram(0, 32).unwrap(), &[0xa5; 32]);
}

#[test]
fn short_request_cannot_close_a_live_descriptor() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/di", 0);
    let req = 0x017f_fff0;
    m.write_u32(req, CMD_CLOSE).unwrap();
    m.write_u32(req + 8, fd as u32).unwrap();
    assert!(!ios.execute(&mut m, req));
    assert_eq!(m.read_u32(req), Ok(CMD_CLOSE));
    assert_eq!(call(&mut ios, &mut m, CMD_CLOSE, fd, &[]), 0);
}

#[test]
fn ppc_descriptor_limit_and_lowest_free_slot() {
    let (_f, mut ios, mut m) = machine();
    for n in 0..IPC_MAX_FDS {
        assert_eq!(ios.open("/dev/di", 0), n as i32);
    }
    assert_eq!(ios.open("/dev/di", 0), IPC_EMAX);
    for fd in [13, 4] {
        assert_eq!(call(&mut ios, &mut m, CMD_CLOSE, fd, &[]), 0);
    }
    assert_eq!(ios.open("/dev/di", 0), 4);
    assert_eq!(ios.open("/dev/di", 0), 13);
}

#[test]
fn fs_limit_does_not_exhaust_an_unrelated_device() {
    let (_f, mut ios, _m) = machine();
    for n in 0..FS_MAX_FDS {
        assert_eq!(ios.open("/dev/fs", 0), n as i32);
    }
    assert_eq!(ios.open("/dev/fs", 0), FS_ENFILE);
    assert_eq!(ios.open("/dev/di", 0), FS_MAX_FDS as i32);
}

#[test]
fn es_contexts_recover_after_close() {
    let (_f, mut ios, mut m) = machine();
    for n in 0..ES_MAX_CONTEXTS {
        assert_eq!(ios.open("/dev/es", 0), n as i32);
    }
    assert_eq!(ios.open("/dev/es", 0), ES_FD_EXHAUSTED);
    assert_eq!(call(&mut ios, &mut m, CMD_CLOSE, 1, &[]), 0);
    assert_eq!(ios.open("/dev/es", 0), 1);
}

#[test]
fn bad_fd_replies_are_repeatable() {
    let (_f, mut ios, mut m) = machine();
    for fd in [-1, 24, i32::MAX, i32::MIN] {
        for cmd in [CMD_READ, CMD_CLOSE, CMD_IOCTL, CMD_IOCTLV] {
            assert_eq!(call(&mut ios, &mut m, cmd, fd, &[]), IPC_EINVAL);
        }
    }
}

#[test]
fn absent_wc24_endpoints_do_not_allocate_descriptors() {
    let (_f, mut ios, _m) = machine();
    for _ in 0..2 {
        for name in [
            "/dev/net/kd/request",
            "/dev/net/kd/time",
            "/dev/net/ncd/manage",
        ] {
            assert_eq!(ios.open(name, 0), IPC_ENOENT);
        }
    }
    assert_eq!(ios.open("/dev/fs", 0), 0);
}

#[test]
fn es_device_id_replies_preserve_the_adjacent_word() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/es", 0);
    for _ in 0..2 {
        m.write_u32(0x2000, 0x3000).unwrap();
        m.write_u32(0x2004, 4).unwrap();
        assert!(m.fill_ram(0x3000, 0xaa, 8));
        assert_eq!(
            call(&mut ios, &mut m, CMD_IOCTLV, fd, &[7, 0, 1, 0x2000]),
            0
        );
        assert_eq!(m.read_u64(0x3000), Ok(0x0403_ac68_aaaa_aaaa));
    }
}

#[test]
fn bt_rejects_short_tables_without_holding_requests() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/usb/oh1/57e/305", 0);
    for kind in [1, 2, 10] {
        for table in [0, 0x017f_fff8, 0xffff_fff0] {
            assert_eq!(
                call(&mut ios, &mut m, CMD_IOCTLV, fd, &[kind, 2, 1, table]),
                IPC_EINVAL
            );
        }
    }
    assert!(ios.held.is_empty());
}

#[test]
fn traversal_aliases_and_device_names_are_refused() {
    let root = Path::new("test");
    for path in [
        "../save",
        "/tmp/../save",
        "/tmp\\save",
        "/tmp/save:fork",
        "/tmp/.. /save",
        "/tmp/con.txt",
        "/tmp/Lpt1",
        "/aux",
        "/tmp/name.",
        "/tmp/x\0y",
    ] {
        assert!(nand::host_path(root, path).is_none(), "{path:?}");
    }
    assert_eq!(nand::host_path(root, "/"), Some(root.to_owned()));
    assert!(nand::host_path(root, "/tmp/console").is_some());
}

#[test]
fn save_crosses_two_nand_blocks_and_reopens_without_padding() {
    let (_f, mut ios, mut m) = machine();
    let path = ios.nand.join("tmp/save");
    std::fs::write(&path, []).unwrap();
    let fd = ios.open("/tmp/save", 3);
    let data: Vec<_> = (0..0x8011u32).map(|i| (i ^ (i >> 13)) as u8).collect();
    m.ram_mut(0x3000, data.len())
        .unwrap()
        .copy_from_slice(&data);
    for (address, len) in [(0x3000, 0x3fff), (0x6fff, 0x4012)] {
        assert_eq!(
            call(&mut ios, &mut m, CMD_WRITE, fd, &[address, len]),
            len as i32
        );
    }
    assert_eq!(call(&mut ios, &mut m, CMD_CLOSE, fd, &[]), 0);
    assert_eq!(std::fs::read(path).unwrap(), data);
    let reader = ios.open("/tmp/save", 1);
    assert!(m.fill_ram(0x3000, 0xcc, data.len() + 1));
    assert_eq!(
        call(&mut ios, &mut m, CMD_READ, reader, &[0x3000, 0x8012]),
        0x8011
    );
    assert_eq!(m.ram(0x3000, data.len()).unwrap(), data);
    assert_eq!(m.read_u8(0xb011), Ok(0xcc));
    assert_eq!(call(&mut ios, &mut m, CMD_READ, reader, &[0x3000, 1]), 0);
}

#[test]
fn shared_nand_bytes_do_not_share_file_positions() {
    let (_f, mut ios, mut m) = machine();
    std::fs::write(ios.nand.join("tmp/save"), b"abcdef").unwrap();
    let reader = ios.open("/tmp/save", 1);
    let writer = ios.open("/tmp/save", 2);
    assert_eq!(
        call(&mut ios, &mut m, CMD_SEEK, writer, &[(-2i32) as u32, 2]),
        4
    );
    m.write_u16(0x3000, 0x7879).unwrap();
    assert_eq!(call(&mut ios, &mut m, CMD_WRITE, writer, &[0x3000, 2]), 2);
    assert_eq!(call(&mut ios, &mut m, CMD_READ, reader, &[0x4000, 6]), 6);
    assert_eq!(m.ram(0x4000, 6).unwrap(), b"abcdxy");
}

#[test]
fn failed_seeks_preserve_position_and_allow_eof() {
    let (_f, mut ios, mut m) = machine();
    std::fs::write(ios.nand.join("tmp/save"), b"abcdef").unwrap();
    let fd = ios.open("/tmp/save", 3);
    assert_eq!(call(&mut ios, &mut m, CMD_SEEK, fd, &[2, 0]), 2);
    for args in [[7, 0], [u32::MAX, 0], [i32::MIN as u32, 1], [1, 2], [0, 3]] {
        assert_eq!(call(&mut ios, &mut m, CMD_SEEK, fd, &args), FS_EINVAL);
        assert_eq!(call(&mut ios, &mut m, CMD_SEEK, fd, &[0, 1]), 2);
    }
    assert_eq!(call(&mut ios, &mut m, CMD_SEEK, fd, &[0, 2]), 6);
}

#[test]
fn zero_length_nand_io_does_not_dereference_the_buffer() {
    let (_f, mut ios, mut m) = machine();
    std::fs::write(ios.nand.join("tmp/save"), b"keep").unwrap();
    let fd = ios.open("/tmp/save", 3);
    for cmd in [CMD_READ, CMD_WRITE] {
        assert_eq!(call(&mut ios, &mut m, cmd, fd, &[u32::MAX, 0]), 0);
    }
    assert_eq!(call(&mut ios, &mut m, CMD_SEEK, fd, &[0, 1]), 0);
}

#[test]
fn file_stats_report_size_and_cursor_without_touching_tail() {
    let (_f, mut ios, mut m) = machine();
    std::fs::write(ios.nand.join("tmp/save"), b"abcdef").unwrap();
    let fd = ios.open("/tmp/save", 1);
    assert_eq!(call(&mut ios, &mut m, CMD_SEEK, fd, &[3, 0]), 3);
    assert!(m.fill_ram(0x3000, 0xaa, 12));
    let stats = |size| [11, 0, 0, 0x3000, size];
    assert_eq!(call(&mut ios, &mut m, CMD_IOCTL, fd, &stats(7)), FS_EINVAL);
    assert_eq!(m.ram(0x3000, 12).unwrap(), &[0xaa; 12]);
    assert_eq!(call(&mut ios, &mut m, CMD_IOCTL, fd, &stats(12)), 0);
    assert_eq!(m.read_u64(0x3000), Ok((6 << 32) | 3));
    assert_eq!(m.read_u32(0x3008), Ok(0xaaaa_aaaa));
}

#[test]
fn file_commands_on_device_handles_leave_them_open() {
    let (_f, mut ios, mut m) = machine();
    for device in ["/dev/fs", "/dev/es", "/dev/di"] {
        let fd = ios.open(device, 0);
        for cmd in [CMD_READ, CMD_WRITE, CMD_SEEK] {
            assert_eq!(call(&mut ios, &mut m, cmd, fd, &[0, 0]), IPC_EINVAL);
        }
        assert_eq!(call(&mut ios, &mut m, CMD_CLOSE, fd, &[]), 0);
        assert_eq!(call(&mut ios, &mut m, CMD_CLOSE, fd, &[]), IPC_EINVAL);
    }
}

#[test]
fn es_device_id_rejects_short_or_aliased_outputs() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/es", 0);
    m.write_u32(0x3000, 0xdead_beef).unwrap();
    for (ptr, size) in [(0x3000, 3), (0x8000_1004, 4), (0x017f_fffe, 4)] {
        m.write_u32(0x2000, ptr).unwrap();
        m.write_u32(0x2004, size).unwrap();
        assert_eq!(
            call(&mut ios, &mut m, CMD_IOCTLV, fd, &[7, 0, 1, 0x2000]),
            ES_EINVAL
        );
        assert_eq!(m.read_u32(0x3000), Ok(0xdead_beef));
    }
}

#[test]
fn read_only_save_rejects_writes_and_preserves_disk_data() {
    let (_f, mut ios, mut m) = machine();
    let file = ios.nand.join("tmp/save");
    std::fs::write(&file, b"original").unwrap();
    let fd = ios.open("/tmp/save", 1);
    assert!(fd >= 0);
    assert!(m.fill_ram(0x2000, 0xff, 8));
    assert!(call(&mut ios, &mut m, CMD_WRITE, fd, &[0x2000, 8]) < 0);
    assert_eq!(call(&mut ios, &mut m, CMD_CLOSE, fd, &[]), 0);
    assert_eq!(std::fs::read(file).unwrap(), b"original");
}

#[test]
fn invalid_utf8_cannot_alias_a_real_save() {
    let (_f, mut ios, mut m) = machine();
    let path = ios.nand.join("tmp/\u{fffd}");
    std::fs::write(&path, b"keep").unwrap();
    m.ram_mut(0x2000, 7)
        .unwrap()
        .copy_from_slice(b"/tmp/\xff\0");
    assert_eq!(call(&mut ios, &mut m, CMD_OPEN, 0, &[0x2000, 3]), FS_EINVAL);
    assert_eq!(std::fs::read(path).unwrap(), b"keep");
}

#[test]
fn isfs_rejects_malformed_attribute_and_mutation_paths() {
    let (_f, mut ios, mut m) = machine();
    assert!(m.fill_ram(0x2000, b'x', FS_PATH_MAX));
    m.write_u8(0x2000, b'/').unwrap();
    assert_eq!(ios.nand_path(&mut m, 0x2000), None);
    m.write_u8(0x2001, 0xff).unwrap();
    m.write_u8(0x2002, 0).unwrap();
    assert_eq!(ios.nand_mutation_path(&mut m, 0x2000), None);
    assert_eq!(
        ios.fs_attributes(&mut m, 0x1000, false, Buf(0x2000, 64), Buf(0x3000, 128)),
        FS_EINVAL
    );
}

#[cfg(unix)]
#[test]
fn symlinked_directory_is_not_a_guest_nand_subtree() {
    let (f, mut ios, _m) = machine();
    let outside = f.0.join("outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("save"), b"private").unwrap();
    std::os::unix::fs::symlink(&outside, ios.nand.join("tmp/link")).unwrap();
    assert!(ios.open("/tmp/link/save", 3) < 0);
}
