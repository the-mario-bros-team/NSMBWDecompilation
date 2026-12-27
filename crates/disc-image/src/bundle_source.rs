//! Random access to the first DATA partition. Only the file table and
//! executable header are read up front. Partition offsets are in Wii words.

use super::Image;
use nod::{Fst, PartitionKind};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek, SeekFrom};
use std::sync::Mutex;

trait Reader: Read + Seek + Send {}
impl<T: Read + Seek + Send> Reader for T {}

#[derive(Clone, Copy)]
pub(crate) struct Extent {
    start: u64,
    len: u64,
}

impl Extent {
    fn new(start: u64, len: u64, limit: u64) -> Result<Self, String> {
        if start > limit || len > limit - start {
            return Err("file outside game partition".into());
        }
        Ok(Self { start, len })
    }

    fn read(self, reader: &mut dyn Reader) -> Result<Vec<u8>, String> {
        // Retail resources are under 16 MiB. Bound individual allocations
        // from untrusted file sizes, independently of the disc's extent.
        if self.len > 256 << 20 {
            return Err("disc resource exceeds 256 MiB".into());
        }
        let mut data = vec![0; self.len as usize];
        reader
            .seek(SeekFrom::Start(self.start))
            .and_then(|_| reader.read_exact(&mut data))
            .map_err(|e| format!("read at {:#x}: {e}", self.start))?;
        Ok(data)
    }
}

/// A checked case-sensitive file index with a shared partition cursor.
pub struct BundleSource {
    reader: Mutex<Box<dyn Reader>>,
    files: BTreeMap<String, Extent>,
    dol: Extent,
}

pub(crate) fn validate_fst(fst: &Fst<'_>, limit: u64) -> Result<BTreeMap<String, Extent>, String> {
    let count = fst.nodes.len();
    // Repeated offsets and nested prefixes can expand a small on-disc
    // string table into a very large in-memory index.
    if count > 262_144 {
        return Err("too many FST nodes".into());
    }
    let mut path_budget = 32 * 1024 * 1024usize;
    let root = fst.nodes.first().ok_or("empty FST")?;
    if !root.is_dir() || root.offset(true) != 0 || root.length() != count as u64 {
        return Err("invalid FST root".into());
    }
    let mut stack = vec![(0, count, String::new())];
    let mut seen = BTreeSet::new();
    let mut files = BTreeMap::new();
    for (i, &node) in fst.nodes.iter().enumerate().skip(1) {
        while stack.last().is_some_and(|(_, end, _)| i >= *end) {
            stack.pop();
        }
        let (parent, end, prefix) = stack.last().ok_or("FST node outside root")?;
        let raw = fst
            .string_table
            .get(node.name_offset() as usize..)
            .ok_or("FST name offset out of bounds")?;
        if !raw[..raw.len().min(4097)].contains(&0) {
            return Err("unterminated or oversized FST name".into());
        }
        let name = fst.get_name(node)?;
        path_budget = path_budget
            .checked_sub(prefix.len() + name.len())
            .ok_or("FST paths too large")?;
        if name.is_empty()
            || name.ends_with([' ', '.'])
            || name.contains(['/', '\\', ':'])
            || name.chars().any(char::is_control)
            || prefix.len() + name.len() > 4096
            || !seen.insert((*parent, name.to_lowercase()))
        {
            return Err(format!("invalid or duplicate FST name at node {i}"));
        }
        let path = format!("{prefix}{name}");
        if node.is_dir() {
            let next = node.length() as usize;
            if node.offset(true) != *parent as u64 || next <= i || next > *end {
                return Err(format!("invalid FST directory {path}"));
            }
            stack.push((i, next, format!("{path}/")));
        } else if node.is_file() {
            files.insert(path, Extent::new(node.offset(true), node.length(), limit)?);
        } else {
            return Err(format!("invalid FST node type at {i}"));
        }
    }
    Ok(files)
}

impl Image {
    /// Reads through nod for every supported image format, without
    /// extracting any files. The returned source owns its partition.
    pub fn bundle_source(&self) -> Result<BundleSource, String> {
        let size = self.partition_size().ok_or("no readable game partition")?;
        let partition = self
            .disc
            .open_partition_kind(PartitionKind::Data)
            .map_err(|e| format!("opening DATA partition: {e}"))?;
        BundleSource::new(partition, size)
    }
}

impl BundleSource {
    fn new(mut reader: impl Reader + 'static, size: u64) -> Result<Self, String> {
        let boot = Extent::new(0, 0x440, size)?.read(&mut reader)?;
        let word = |b: &[u8], i: usize| {
            u64::from(u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]))
        };
        if word(&boot, 0x18) != 0x5d1c9ea3 {
            return Err("invalid Wii partition header".into());
        }
        let dol_start = word(&boot, 0x420) * 4;
        let table = Extent::new(word(&boot, 0x424) * 4, word(&boot, 0x428) * 4, size)?;
        if dol_start < 0x440 || table.start < 0x440 || !(12..=16 << 20).contains(&table.len) {
            return Err("invalid DOL or FST header".into());
        }
        let bytes = table.read(&mut reader)?;
        let files = validate_fst(&Fst::new(&bytes)?, size)?;
        let header = Extent::new(dol_start, 0x100, size)?.read(&mut reader)?;
        let mut len = 0x100;
        for i in (0..72).step_by(4) {
            let offset = word(&header, i);
            let length = word(&header, i + 0x90);
            if length != 0 {
                if offset < 0x100 {
                    return Err("DOL section inside header".into());
                }
                len = len.max(offset + length);
            }
        }
        if len == 0x100 || len > 64 << 20 {
            return Err("invalid DOL size".into());
        }
        let dol = Extent::new(dol_start, len, size)?;
        if dol.start < table.start + table.len && table.start < dol.start + dol.len {
            return Err("overlapping DOL and FST".into());
        }
        Ok(Self {
            reader: Mutex::new(Box::new(reader)),
            files,
            dol,
        })
    }

    /// Names relative to files/, using forward slashes.
    pub fn paths(&self) -> impl ExactSizeIterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// Partition-relative paths distinguish sys/main.dol from a disc file
    /// with the same basename.
    pub fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let entry = if path == "sys/main.dol" {
            self.dol
        } else {
            *path
                .strip_prefix("files/")
                .and_then(|p| self.files.get(p))
                .ok_or_else(|| format!("unknown disc resource {path}"))?
        };
        let mut reader = self
            .reader
            .lock()
            .map_err(|_| "partition reader unavailable")?;
        entry
            .read(&mut **reader)
            .map_err(|e| format!("{path}: {e}"))
    }

    /// Pass directly to game_files::GameBundle::from_source.
    pub fn into_parts(
        self,
    ) -> (
        Vec<String>,
        impl Fn(&str) -> Result<Vec<u8>, String> + Send + Sync,
    ) {
        (self.files.keys().cloned().collect(), move |path| {
            self.read(path)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    mod boundaries;

    fn put(b: &mut [u8], i: usize, n: u32) {
        b[i..i + 4].copy_from_slice(&n.to_be_bytes());
    }

    fn fixture() -> Vec<u8> {
        let mut b = vec![0; 0x900];
        for (pos, n) in [
            (0x18, 0x5d1c9ea3),
            (0x420, 0x140),
            (0x424, 0x1c0),
            (0x428, 32),
            (0x500, 256),
            (0x590, 4),
        ] {
            put(&mut b, pos, n);
        }
        let nodes = [
            [0x01000000, 0, 4],
            [0x01000001, 0, 3],
            [7, 0x200, 3],
            [9, 0x201, 2],
        ];
        for (i, n) in nodes.into_iter().flatten().enumerate() {
            put(&mut b, 0x700 + 4 * i, n);
        }
        b[0x730..0x740].copy_from_slice(b"\0Stage\0a\0b\0..\0\0\0");
        b[0x800..0x806].copy_from_slice(b"one\0xy");
        b
    }

    fn open(b: Vec<u8>) -> Result<BundleSource, String> {
        let len = b.len() as u64;
        BundleSource::new(Cursor::new(b), len)
    }

    #[test]
    fn nested_lookup_reads_only_the_requested_extent() {
        let (paths, read) = open(fixture()).unwrap().into_parts();
        assert_eq!(paths, ["Stage/a", "b"]);
        assert_eq!(read("files/b").unwrap(), b"xy");
        assert_eq!(read("sys/main.dol").unwrap().len(), 260);
        assert_eq!(read("files/Stage/a").unwrap(), b"one");
        for bad in [
            "files/Stage",
            "files/../b",
            "files/stage/a",
            "b",
            "files//b",
        ] {
            assert!(read(bad).is_err());
        }
    }

    #[test]
    fn update_partition_before_data_does_not_supply_the_extent() {
        let mut raw = vec![0; 0xb0000];
        raw[..6].copy_from_slice(b"RAW001");
        put(&mut raw, 0x18, 0x5d1c9ea3);
        put(&mut raw, 0x40000, 2);
        put(&mut raw, 0x40004, 0x10008);
        for (index, base, kind, sectors) in [(0, 0x50000, 1, 1), (1, 0x80000, 0, 2)] {
            put(&mut raw, 0x40020 + index * 8, base as u32 >> 2);
            put(&mut raw, 0x40024 + index * 8, kind);
            let issuer = b"Root-CA00000001-XS00000003";
            raw[base + 0x140..base + 0x140 + issuer.len()].copy_from_slice(issuer);
            put(&mut raw, base + 0x2b4, 0x400);
            put(&mut raw, base + 0x2b8, 0x8000);
            put(&mut raw, base + 0x2bc, sectors * 0x2000);
        }
        let path = std::env::temp_dir().join(format!("partition-order-{}.iso", std::process::id()));
        let mut file = std::fs::File::create_new(&path).unwrap();
        std::io::Write::write_all(&mut file, &raw).unwrap();
        drop(file);
        let result =
            Image::open(&path).map(|image| (image.disc.partitions().len(), image.partition_size()));
        std::fs::remove_file(path).unwrap();
        assert_eq!(result.unwrap(), (2, Some(2 * 0x7c00)));
    }

    #[test]
    fn truncated_image_headers_return_errors() {
        for (extension, prefix) in [
            ("iso", b"RAW0"),
            ("wbfs", b"WBFS"),
            ("rvz", b"RVZ\x01"),
            ("wia", b"WIA\x01"),
        ] {
            let path = std::env::temp_dir()
                .join(format!("truncated-disc-{}.{extension}", std::process::id()));
            let mut file = std::fs::File::create_new(&path).unwrap();
            std::io::Write::write_all(&mut file, prefix).unwrap();
            drop(file);
            let error = Image::open(&path).err();
            std::fs::remove_file(path).unwrap();
            assert!(error.is_some(), "{extension}");
        }
    }

    #[test]
    fn optional_disc_image() {
        let Some(path) = std::env::var_os("NSMBW_DISC_IMAGE") else {
            return;
        };
        let image = Image::open(std::path::Path::new(&path)).unwrap();
        let source = image.bundle_source().unwrap();
        assert_eq!(source.paths().len(), 1184);
        assert!(source
            .read("files/Stage/01-01.arc")
            .unwrap()
            .starts_with(&0x55aa382du32.to_be_bytes()));
        assert!(source.read("sys/main.dol").unwrap().len() >= 256);
    }

    #[test]
    fn rejects_bad_header_tree_names_and_file_extents() {
        for (pos, value) in [
            (0x18, 0),
            (0x420, 0),
            (0x424, u32::MAX),
            (0x428, u32::MAX),
            (0x590, 0),
            (0x500, 4),
            (0x590, u32::MAX),
            (0x700, 0),
            (0x708, 0),
            (0x708, u32::MAX),
            (0x710, 2),
            (0x714, 5),
            (0x714, 1),
            (0x718, 0x02000007),
            (0x718, 11),
            (0x718, 255),
            (0x71c, u32::MAX),
            (0x720, u32::MAX),
            (0x724, 1),
        ] {
            let mut b = fixture();
            put(&mut b, pos, value);
            assert!(open(b).is_err(), "at {pos:#x}, {value}");
        }
        for n in [0, 0x43f, 0x5ff, 0x77f, 0x805] {
            assert!(open(fixture()[..n].to_vec()).is_err());
        }
        let mut b = fixture();
        b[0x739..0x780].fill(b'x');
        assert!(open(b).is_err());
        let source = BundleSource::new(Cursor::new(fixture()[..0x804].to_vec()), 0x900).unwrap();
        assert!(source.read("files/b").is_err());
    }
}
