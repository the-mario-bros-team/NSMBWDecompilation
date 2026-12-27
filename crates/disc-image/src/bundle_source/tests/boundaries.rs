use super::*;
use std::fs::File;
use std::io::Write;
use std::sync::atomic::{AtomicU32, Ordering};

fn rejected(ext: &str, data: &[u8]) {
    static N: AtomicU32 = AtomicU32::new(0);
    let path = std::env::temp_dir().join(format!(
        "disc-short-{}-{}.{ext}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let mut f = File::create_new(&path).unwrap();
    f.write_all(data).unwrap();
    drop(f);
    let by_name = Image::open(&path).is_err();
    let by_file = Image::from_file(File::open(&path).unwrap()).is_err();
    std::fs::remove_file(path).unwrap();
    assert!(by_name && by_file, "{ext} length {}", data.len());
}

#[test]
fn empty_iso() {
    rejected("iso", &[]);
}
#[test]
fn partial_wii_header() {
    let mut b = fixture();
    b[..6].copy_from_slice(b"RAW001");
    for n in [0x1c, 0x60, 0x43f] {
        rejected("iso", &b[..n]);
    }
}
#[test]
fn wbfs_sector_without_disc_table() {
    let mut b = [0; 512];
    b[..4].copy_from_slice(b"WBFS");
    put(&mut b, 4, 0x800000);
    b[8] = 9;
    b[9] = 21;
    for n in [10, 12, 511] {
        rejected("wbfs", &b[..n]);
    }
}
#[test]
fn short_rvz_directory() {
    let mut b = [0; 72];
    b[..4].copy_from_slice(b"RVZ\x01");
    put(&mut b, 4, 0x01000000);
    for n in [8, 32, 71] {
        rejected("rvz", &b[..n]);
    }
}
#[test]
fn short_wia_header() {
    let mut b = [0; 72];
    b[..4].copy_from_slice(b"WIA\x01");
    rejected("wia", &b[..71]);
}
#[test]
fn incomplete_partition_groups() {
    let mut b = fixture();
    b[..6].copy_from_slice(b"RAW001");
    b.resize(0x40030, 0);
    put(&mut b, 0x40000, 2);
    put(&mut b, 0x40004, 0x10008);
    put(&mut b, 0x40020, 0x14000);
    for n in [0x40003, 0x40007, 0x4001f, 0x40027, 0x4002f] {
        rejected("iso", &b[..n]);
    }
}
#[test]
fn partition_end_is_exclusive() {
    assert!(Extent::new(u64::MAX, 0, u64::MAX).is_ok());
    assert!(Extent::new(u64::MAX, 1, u64::MAX).is_err());
    assert!(Extent::new(3, u64::MAX, 4).is_err());
    assert!(Extent::new(5, 0, 4).is_err());
}
#[test]
fn allocation_limit_precedes_read() {
    let mut c = Cursor::new([0; 4]);
    let e = Extent::new(1, (256 << 20) + 1, u64::MAX).unwrap();
    assert!(e.read(&mut c).unwrap_err().contains("256 MiB"));
    assert_eq!(c.position(), 0);
}
#[test]
fn dol_section_cannot_overlap_file_table() {
    let mut b = fixture();
    put(&mut b, 0x590, 0x101);
    assert!(open(b).is_err());
}
#[test]
fn table_end_and_dol_end_can_touch() {
    let mut b = fixture();
    put(&mut b, 0x590, 0x100);
    let s = open(b).unwrap();
    assert_eq!(s.read("sys/main.dol").unwrap().len(), 512);
}
#[test]
fn late_short_read_does_not_poison_next_lookup() {
    let mut b = fixture();
    b.truncate(0x804);
    let s = BundleSource::new(Cursor::new(b), 0x900).unwrap();
    for _ in 0..2 {
        assert!(s.read("files/b").is_err());
        assert_eq!(s.read("files/Stage/a").unwrap(), b"one");
    }
}
