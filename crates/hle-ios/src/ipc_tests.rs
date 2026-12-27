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
fn simultaneous_nand_fixtures_have_distinct_roots() {
    let threads: Vec<_> = (0..16).map(|_| std::thread::spawn(Fixture::new)).collect();
    let fixtures: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    let roots: std::collections::BTreeSet<_> = fixtures.iter().map(|f| &f.0).collect();
    assert_eq!(roots.len(), fixtures.len());
    assert!(roots.iter().all(|path| path.is_dir()));
}

#[test]
fn fs_stats_require_all_seven_words_and_preserve_padding() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/fs", 0);
    assert!(m.fill_ram(0x3000, 0xab, 32));
    let stats = |len| [2, 0, 0, 0x3000, len];
    assert_eq!(call(&mut ios, &mut m, CMD_IOCTL, fd, &stats(27)), FS_EINVAL);
    assert_eq!(m.ram(0x3000, 32).unwrap(), &[0xab; 32]);
    assert_eq!(call(&mut ios, &mut m, CMD_IOCTL, fd, &stats(32)), 0);
    assert_eq!(m.read_u32(0x3000), Ok(nand::CLUSTER_SIZE));
    assert_eq!(m.read_u32(0x301c), Ok(0xabab_abab));
}

#[test]
fn fs_short_attribute_records_cannot_create_files_or_directories() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/fs", 0);
    m.ram_mut(0x3006, 10)
        .unwrap()
        .copy_from_slice(b"/tmp/test\0");
    for op in [3, 9] {
        assert_eq!(
            call(
                &mut ios,
                &mut m,
                CMD_IOCTL,
                fd,
                &[op, 0x3000, FS_ATTR_SIZE as u32 - 1, 0, 0]
            ),
            FS_EINVAL
        );
        assert!(!ios.nand.join("tmp/test").exists());
    }
}

#[test]
fn fs_rejects_short_mutation_records_before_changing_nand() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/fs", 0);
    let file = ios.nand.join("tmp/save");
    std::fs::write(&file, b"keep").unwrap();
    m.ram_mut(0x3000, 10)
        .unwrap()
        .copy_from_slice(b"/tmp/save\0");
    for (op, len) in [(7, 63), (8, 127)] {
        assert_eq!(
            call(&mut ios, &mut m, CMD_IOCTL, fd, &[op, 0x3000, len, 0, 0]),
            FS_EINVAL
        );
        assert_eq!(std::fs::read(&file).unwrap(), b"keep");
    }
}

#[test]
fn fs_open_file_blocks_delete_until_close() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/fs", 0);
    let file = ios.nand.join("tmp/save");
    std::fs::write(&file, b"keep").unwrap();
    let reader = ios.open("/tmp/save", 1);
    m.ram_mut(0x3000, 10)
        .unwrap()
        .copy_from_slice(b"/tmp/save\0");
    let delete = [7, 0x3000, 64, 0, 0];
    assert_eq!(call(&mut ios, &mut m, CMD_IOCTL, fd, &delete), FS_EFDOPEN);
    assert_eq!(call(&mut ios, &mut m, CMD_CLOSE, reader, &[]), 0);
    assert_eq!(call(&mut ios, &mut m, CMD_IOCTL, fd, &delete), 0);
    assert!(!file.exists());
}

#[test]
fn fs_directory_and_usage_reject_wrong_vector_counts() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/fs", 0);
    for args in [
        [4, 1, 2, 0x3000],
        [4, 2, 1, 0x3000],
        [12, 1, 1, 0x3000],
        [12, u32::MAX, 2, 0x3000],
    ] {
        assert_eq!(call(&mut ios, &mut m, CMD_IOCTLV, fd, &args), FS_EINVAL);
    }
}

#[test]
fn es_title_id_requires_eight_output_bytes() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/es", 0);
    m.write_u32(0x2000, 0x3000).unwrap();
    assert!(m.fill_ram(0x3000, 0xaa, 9));
    for (size, status) in [(7, ES_EINVAL), (8, 0)] {
        m.write_u32(0x2004, size).unwrap();
        assert_eq!(
            call(&mut ios, &mut m, CMD_IOCTLV, fd, &[0x20, 0, 1, 0x2000]),
            status
        );
        assert_eq!(
            m.read_u64(0x3000),
            Ok(if size == 8 {
                ios.title_id
            } else {
                0xaaaa_aaaa_aaaa_aaaa
            })
        );
        assert_eq!(m.read_u8(0x3008), Ok(0xaa));
    }
}

#[test]
fn es_title_directory_includes_terminator_and_both_hex_words() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/es", 0);
    let expected = b"/title/00010000/00abcdef/data\0";
    m.write_u64(0x3000, 0x0001_0000_00ab_cdef).unwrap();
    m.write_u64(0x2000, 0x0000_3000_0000_0008).unwrap();
    m.write_u32(0x2008, 0x4000).unwrap();
    let args = [0x1d, 1, 1, 0x2000];
    m.write_u32(0x200c, expected.len() as u32 - 1).unwrap();
    assert_eq!(call(&mut ios, &mut m, CMD_IOCTLV, fd, &args), ES_EINVAL);
    m.write_u32(0x200c, expected.len() as u32).unwrap();
    assert_eq!(call(&mut ios, &mut m, CMD_IOCTLV, fd, &args), 0);
    assert_eq!(m.ram(0x4000, expected.len()).unwrap(), expected);
}

#[test]
fn di_inquiry_rejects_wrong_command_size_before_writing() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/di", 0);
    assert!(m.fill_ram(0x3000, 0xaa, 32));
    for n in [0, 31, 33, u32::MAX] {
        assert_eq!(
            call(
                &mut ios,
                &mut m,
                CMD_IOCTL,
                fd,
                &[0x12, 0x2000, n, 0x3000, 32]
            ),
            DI_SECURITY_ERROR
        );
    }
    assert_eq!(m.ram(0x3000, 32).unwrap(), &[0xaa; 32]);
}

#[test]
fn di_inquiry_distinguishes_capacity_and_reply_overlap() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/di", 0);
    for (ptr, len, expected) in [
        (0x3000, 31, DI_READ_TIMED_OUT),
        (0x8000_1000, 32, DI_BAD_ARGUMENT),
        (0x3000, 32, DI_OK),
    ] {
        assert_eq!(
            call(
                &mut ios,
                &mut m,
                CMD_IOCTL,
                fd,
                &[0x12, 0x2000, 32, ptr, len]
            ),
            expected
        );
    }
    assert_eq!(m.read_u32(0x3000), Ok(2));
}

#[test]
fn usb_inbound_transfer_cannot_overwrite_its_own_reply() {
    let (_f, mut ios, mut m) = machine();
    let fd = ios.open("/dev/usb/oh1/57e/305", 0);
    m.write_u64(0x2000, 0x0000_3000_0000_0001).unwrap();
    m.write_u64(0x2008, 0x0000_3002_0000_0002).unwrap();
    m.write_u64(0x2010, 0x8000_1004_0000_0004).unwrap();
    m.write_u8(0x3000, 0x81).unwrap();
    m.write_u16(0x3002, 4).unwrap();
    for kind in [1, 2] {
        assert_eq!(
            call(&mut ios, &mut m, CMD_IOCTLV, fd, &[kind, 2, 1, 0x2000]),
            IPC_EINVAL
        );
    }
    assert!(ios.held.is_empty());
}

#[test]
fn kd_open_via_guest_request_leaves_first_device_slot_available() {
    let (_f, mut ios, mut m) = machine();
    for path in ["/dev/net/kd", "/dev/net/kd/time", "/dev/net/kd/request"] {
        let buf = m.ram_mut(0x2000, path.len() + 1).unwrap();
        buf[..path.len()].copy_from_slice(path.as_bytes());
        buf[path.len()] = 0;
        assert_eq!(
            call(&mut ios, &mut m, CMD_OPEN, 0, &[0x2000, 3]),
            IPC_ENOENT
        );
    }
    assert_eq!(ios.open("/dev/di", 0), 0);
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
