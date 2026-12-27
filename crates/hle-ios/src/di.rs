//! The game partition as `/dev/di` sees it, served from the extracted folder.
//!
//! Wii disc offsets are partition-relative and given in 4-byte units. The
//! layout is rebuilt from `sys/boot.bin` (DOL and FST offsets) and `fst.bin`
//! (file offsets). Reads of the FST use the validated table from the mount.
//!
//! A file can be served changed ([`Disc::replace`]): its new bytes are kept
//! in memory past the disc's last file, and the FST's entry points there
//! (the FST in RAM comes from [`Disc::fst`]). The original stays where it
//! was, for a game whose FST came from a save state.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub(super) const WII_SYSTEM_AREA_SIZE: usize = 0x50000;
const PARTITION_GROUPS: std::ops::Range<usize> = 0x40000..0x40020;
pub(super) const BCA_SIZE: usize = 0x40;
const WII_DECRYPTED_SECTOR_BYTES: u64 = 0x7c00;

struct SystemArea {
    bytes: Vec<u8>,
    game_partition_words: u32,
}

struct Range {
    start: u64,
    len: u64,
    /// Furthest end of this range and all preceding ranges in start order.
    covered_end: u64,
    path: PathBuf,
    source: RangeSource,
}

enum RangeSource {
    Host,
    FileTable,
    Replacement(Vec<u8>),
}

pub struct Disc {
    ranges: Vec<Range>,
    /// End used to place replacements, including offsets of empty files.
    allocation_end: u64,
    /// Decrypted extent from extraction, extended for in-memory replacements.
    partition_size: Option<u64>,
    pub header: Vec<u8>,
    system_area: Option<SystemArea>,
    bca: Option<[u8; BCA_SIZE]>,
    /// The mounted file table, including any in-memory replacements.
    fst: Vec<u8>,
    /// Each file's disc path ("/Layout/pauseMenu/pauseMenu.arc") and FST entry.
    files: Vec<(String, usize)>,
}

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(b[at..at + 4].try_into().unwrap())
}

fn is_fst_component(name: &str) -> bool {
    !name.is_empty()
        && !matches!(name, "." | "..")
        && !name.contains(['/', '\\', ':'])
        && !(cfg!(windows) && name.ends_with([' ', '.']))
}

fn read_optional_metadata<const N: usize>(
    game: &Path,
    name: &str,
) -> Result<Option<[u8; N]>, String> {
    let path = game.join(name);
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("{}: {err}", path.display())),
    };
    let mut bytes = Vec::with_capacity(N + 1);
    file.take((N + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|err| format!("{}: {err}", path.display()))?;
    bytes
        .try_into()
        .map(Some)
        .map_err(|_| format!("{}: expected {N} bytes", path.display()))
}

impl SystemArea {
    fn open(game: &Path) -> Result<Option<Self>, String> {
        let path = game.join("disc-system.bin");
        let file = match File::open(&path) {
            Ok(file) => file,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(format!("{}: {err}", path.display())),
        };
        let mut bytes = Vec::with_capacity(WII_SYSTEM_AREA_SIZE + 1);
        file.take((WII_SYSTEM_AREA_SIZE + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if bytes.len() != WII_SYSTEM_AREA_SIZE {
            return Err(format!("{}: invalid system area size", path.display()));
        }
        let game_partition_words = Self::game_partition(&bytes).ok_or_else(|| {
            format!(
                "{}: invalid or missing game partition entry",
                path.display()
            )
        })?;
        Ok(Some(Self {
            bytes,
            game_partition_words,
        }))
    }

    fn game_partition(bytes: &[u8]) -> Option<u32> {
        for group in bytes.get(PARTITION_GROUPS)?.as_chunks::<8>().0 {
            let count = be32(group, 0) as usize;
            if count == 0 {
                continue;
            }
            let start = (be32(group, 4) as usize).checked_mul(4)?;
            let end = start.checked_add(count.checked_mul(8)?)?;
            for entry in bytes.get(start..end)?.as_chunks::<8>().0 {
                if be32(entry, 4) == 0 {
                    let position = be32(entry, 0);
                    return (position != 0).then_some(position);
                }
            }
        }
        None
    }
}

impl Disc {
    pub fn open(game: &Path) -> Result<Self, String> {
        let sys = game.join("sys");
        let read = |p: &Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
        let header = read(&sys.join("boot.bin"))?;
        if header.len() < 0x428 {
            return Err("boot.bin is missing the partition offsets".into());
        }
        let fst_path = sys.join("fst.bin");
        let fst = read(&fst_path)?;
        // FST: 12-byte entries; the root's size field is the entry count.
        if fst.len() < 12 || fst[0] != 1 || be32(&fst, 4) != 0 {
            return Err("FST root directory entry is missing or invalid".into());
        }
        let count = be32(&fst, 8) as usize;
        if count == 0 || count > fst.len() / 12 {
            return Err("FST entry count exceeds the available table".into());
        }
        let names = &fst[count * 12..];
        let mut ranges = Vec::new();
        let mut add = |start: u64, path: PathBuf| -> Result<(), String> {
            let len = std::fs::metadata(&path)
                .map_err(|e| format!("{}: {e}", path.display()))?
                .len();
            ranges.push(Range {
                start,
                len,
                covered_end: 0,
                path,
                source: RangeSource::Host,
            });
            Ok(())
        };
        add(0, sys.join("boot.bin"))?;
        add(0x440, sys.join("bi2.bin"))?;
        add(0x2440, sys.join("apploader.img"))?;
        add(u64::from(be32(&header, 0x420)) << 2, sys.join("main.dol"))?;
        ranges.push(Range {
            start: u64::from(be32(&header, 0x424)) << 2,
            len: fst.len() as u64,
            covered_end: 0,
            path: fst_path,
            source: RangeSource::FileTable,
        });

        // Directory stack of (end index, entry index, host path, disc path).
        let mut dirs = vec![(count, 0, game.join("files"), String::new())];
        let mut files = Vec::new();
        for i in 1..count {
            while dirs.last().is_some_and(|d| i >= d.0) {
                dirs.pop();
            }
            let (parent_end, parent_index, parent, disc_parent) =
                dirs.last().cloned().ok_or("FST: entry outside root")?;
            let e = &fst[i * 12..i * 12 + 12];
            if e[0] > 1 {
                return Err(format!("FST entry {i} has an invalid type"));
            }
            let name_offset = (be32(e, 0) & 0x00FF_FFFF) as usize;
            let raw_name = names.get(name_offset..).ok_or_else(|| {
                format!("FST name offset for entry {i} lies outside the string table")
            })?;
            let name_end = raw_name
                .iter()
                .position(|&byte| byte == 0)
                .ok_or_else(|| format!("FST name for entry {i} has no terminator"))?;
            let raw_name = &raw_name[..name_end];
            // Use the same decoding as the disc-image extractor.
            let (mut name, _, _) = encoding_rs::SHIFT_JIS.decode(raw_name);
            if !raw_name.is_ascii()
                && (!is_fst_component(&name) || !parent.join(name.as_ref()).exists())
            {
                let legacy = String::from_utf8_lossy(raw_name);
                if is_fst_component(&legacy) && parent.join(legacy.as_ref()).exists() {
                    name = legacy;
                }
            }
            if !is_fst_component(&name) {
                return Err(format!(
                    "FST name for entry {i} is not a single host path component"
                ));
            }
            let disc_path = format!("{disc_parent}/{name}");
            let path = parent.join(name.as_ref());
            if e[0] == 1 {
                let end = be32(e, 8) as usize;
                if be32(e, 4) as usize != parent_index || end <= i || end > parent_end {
                    return Err(format!("FST directory {i} has an invalid parent or extent"));
                }
                dirs.push((end, i, path, disc_path));
            } else {
                ranges.push(Range {
                    start: u64::from(be32(e, 4)) << 2,
                    len: u64::from(be32(e, 8)),
                    covered_end: 0,
                    path,
                    source: RangeSource::Host,
                });
                files.push((disc_path, i));
            }
        }
        let partition_size =
            read_optional_metadata(game, "partition-size.bin")?.map(u64::from_be_bytes);
        if partition_size
            .is_some_and(|size| size == 0 || !size.is_multiple_of(WII_DECRYPTED_SECTOR_BYTES))
        {
            return Err("partition-size.bin: invalid decrypted partition extent".into());
        }
        let mut allocation_end = 0;
        for range in &ranges {
            let end = range
                .start
                .checked_add(range.len)
                .ok_or("Extracted file range overflows the partition address")?;
            if range.len != 0 && partition_size.is_some_and(|size| end > size) {
                return Err(format!(
                    "{} extends beyond the decrypted partition",
                    range.path.display()
                ));
            }
            allocation_end = allocation_end.max(end);
        }
        // Empty entries keep their FST paths without mapping any bytes.
        ranges.retain(|r| r.len != 0);
        ranges.sort_by_key(|r| r.start);
        // A range nested inside another may end earlier than its predecessor.
        // The prefix maximum lets reads skip old ranges without skipping their tails.
        let mut covered_end = 0;
        for range in &mut ranges {
            covered_end = covered_end.max(range.start + range.len);
            range.covered_end = covered_end;
        }
        Ok(Self {
            ranges,
            allocation_end,
            partition_size,
            header,
            system_area: SystemArea::open(game)?,
            bca: read_optional_metadata(game, "bca.bin")?,
            fst,
            files,
        })
    }

    pub(super) fn disc_id(&self) -> &[u8] {
        &self.system_area().unwrap_or(&self.header)[..0x20]
    }

    pub(super) fn bca(&self) -> Option<&[u8; BCA_SIZE]> {
        self.bca.as_ref()
    }

    pub(super) fn system_area(&self) -> Option<&[u8]> {
        self.system_area.as_ref().map(|area| area.bytes.as_slice())
    }

    pub(super) fn matches_partition(&self, offset_words: u32) -> bool {
        self.system_area
            .as_ref()
            .is_none_or(|area| area.game_partition_words == offset_words)
    }

    /// The FST as the game should have it in RAM.
    pub fn fst(&self) -> &[u8] {
        &self.fst
    }

    /// FST entry of the file at disc path `path` (any case).
    fn entry(&self, path: &str) -> Option<usize> {
        self.files
            .iter()
            .find(|(p, _)| p.eq_ignore_ascii_case(path))
            .map(|f| f.1)
    }

    /// The bytes of the file at disc path `path`, as the game would read them.
    pub fn file(&self, path: &str) -> Option<Vec<u8>> {
        let e = self.entry(path)? * 12;
        let mut out = vec![0; be32(&self.fst, e + 8) as usize];
        self.read(u64::from(be32(&self.fst, e + 4)) << 2, &mut out)
            .then_some(out)
    }

    /// Serves `data` as the file at disc path `path` from now on. False if
    /// the disc has no such file.
    pub fn replace(&mut self, path: &str, data: Vec<u8>) -> bool {
        let Some(e) = self.entry(path).map(|e| e * 12) else {
            return false;
        };
        let start = (self.allocation_end + 0x7FFF) & !0x7FFF;
        let Ok(units) = u32::try_from(start >> 2) else {
            return false;
        };
        let len = data.len() as u64;
        self.fst[e + 4..e + 8].copy_from_slice(&units.to_be_bytes());
        self.fst[e + 8..e + 12].copy_from_slice(&(len as u32).to_be_bytes());
        self.allocation_end = start + len;
        if len != 0 {
            if let Some(size) = &mut self.partition_size {
                *size = (*size).max(self.allocation_end);
            }
            self.ranges.push(Range {
                start,
                len,
                covered_end: self.allocation_end,
                path: PathBuf::from(path.trim_start_matches('/')),
                source: RangeSource::Replacement(data),
            });
        }
        true
    }

    /// The first host file mapped at partition byte `offset`.
    pub fn file_at(&self, offset: u64) -> Option<&Path> {
        let i = self.ranges.partition_point(|r| r.covered_end <= offset);
        self.ranges
            .get(i)
            .filter(|r| r.start <= offset)
            .map(|r| r.path.as_path())
    }

    pub(super) fn contains_read(&self, offset: u64, len: usize) -> bool {
        offset
            .checked_add(len as u64)
            .is_some_and(|end| self.partition_size.is_none_or(|size| end <= size))
    }

    /// Fills `out` from partition byte offset `offset`. Gaps inside the
    /// partition read as zero. An invalid range or host read returns false.
    pub fn read(&self, offset: u64, out: &mut [u8]) -> bool {
        if !self.contains_read(offset, out.len()) {
            return false;
        }
        out.fill(0);
        let end = offset + out.len() as u64;
        let first = self.ranges.partition_point(|r| r.covered_end <= offset);
        for r in &self.ranges[first..] {
            if r.start >= end {
                break;
            }
            let from = offset.max(r.start);
            let to = end.min(r.start + r.len);
            if from >= to {
                continue;
            }
            let dst = &mut out[(from - offset) as usize..(to - offset) as usize];
            let data = match &r.source {
                RangeSource::Host => None,
                RangeSource::FileTable => Some(&self.fst),
                RangeSource::Replacement(data) => Some(data),
            };
            if let Some(data) = data {
                dst.copy_from_slice(&data[(from - r.start) as usize..(to - r.start) as usize]);
                continue;
            }
            let ok = File::open(&r.path)
                .and_then(|mut f| {
                    f.seek(SeekFrom::Start(from - r.start))?;
                    f.read_exact(dst)
                })
                .is_ok();
            if !ok {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new(case: &str) -> Self {
            Self::with_entries(
                case,
                &[
                    ("data.bin", 0x4000, b"abcdefghijklmnop"),
                    ("empty-start.bin", 0x4000, b""),
                    ("empty-middle.bin", 0x4008, b""),
                    ("next.bin", 0x4018, b"tail"),
                    ("empty-gap-a.bin", 0x4040, b""),
                    ("empty-gap-b.bin", 0x4044, b""),
                    ("empty-end.bin", 0x10004, b""),
                ],
            )
        }

        fn with_entries(case: &str, entries: &[(&str, u32, &[u8])]) -> Self {
            let id = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let pid = std::process::id();
            let root = std::env::temp_dir().join(format!("hle-ios-disc-{case}-{pid}-{id}"));
            fs::create_dir(&root).unwrap();
            let fixture = Self(root);
            let sys = fixture.0.join("sys");
            let files = fixture.0.join("files");
            fs::create_dir(&sys).unwrap();
            fs::create_dir(&files).unwrap();
            let mut header = [0; 0x440];
            header[0x420..0x424].copy_from_slice(&(0x3000u32 / 4).to_be_bytes());
            header[0x424..0x428].copy_from_slice(&(0x3400u32 / 4).to_be_bytes());
            fs::write(sys.join("boot.bin"), header).unwrap();
            for name in ["bi2.bin", "apploader.img", "main.dol"] {
                fs::write(sys.join(name), b"sys").unwrap();
            }

            let mut names = Vec::new();
            let mut fst = vec![0; 12];
            fst[0] = 1;
            fst[8..12].copy_from_slice(&(entries.len() as u32 + 1).to_be_bytes());
            for &(name, start, data) in entries {
                fst.extend_from_slice(&(names.len() as u32).to_be_bytes());
                fst.extend_from_slice(&(start / 4).to_be_bytes());
                fst.extend_from_slice(&(data.len() as u32).to_be_bytes());
                names.extend_from_slice(name.as_bytes());
                names.push(0);
                fs::write(files.join(name), data).unwrap();
            }
            fst.extend_from_slice(&names);
            fs::write(sys.join("fst.bin"), fst).unwrap();
            fixture
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn empty_files_do_not_hide_mapped_bytes() {
        let fixture = Fixture::new("lookup");
        let disc = Disc::open(&fixture.0).unwrap();
        assert_eq!(disc.file("/data.bin").unwrap(), b"abcdefghijklmnop");
        assert_eq!(disc.file("/empty-start.bin"), Some(Vec::new()));
        assert_eq!(disc.file("/empty-middle.bin"), Some(Vec::new()));
        let data_path = fixture.0.join("files/data.bin");
        let next_path = fixture.0.join("files/next.bin");
        for offset in [0x4000, 0x4008, 0x400f] {
            assert_eq!(disc.file_at(offset), Some(data_path.as_path()));
        }
        assert_eq!(disc.file_at(0x4010), None);
        assert_eq!(disc.file_at(0x4018), Some(next_path.as_path()));
        let mut out = [0xff; 20];
        assert!(disc.read(0x4008, &mut out));
        assert_eq!(&out, b"ijklmnop\0\0\0\0\0\0\0\0tail");
    }

    #[test]
    fn empty_files_keep_their_replacement_paths_and_allocation_end() {
        let fixture = Fixture::new("replacement");
        let mut disc = Disc::open(&fixture.0).unwrap();
        assert!(disc.replace("/next.bin", Vec::new()));
        assert_eq!(disc.file("/next.bin"), Some(Vec::new()));
        assert_eq!(disc.file_at(0x18000), None);
        assert!(disc.replace("/EMPTY-MIDDLE.BIN", b"replacement".to_vec()));
        assert_eq!(disc.file("/empty-middle.bin").unwrap(), b"replacement");
        let mut out = [0; 11];
        assert!(disc.read(0x18000, &mut out));
        assert_eq!(&out, b"replacement");
        let mut old_bytes = [0; 4];
        assert!(disc.read(0x4018, &mut old_bytes));
        assert_eq!(&old_bytes, b"tail");
        let mut fst = vec![0; disc.fst().len()];
        assert!(disc.read(0x3400, &mut fst));
        assert_eq!(fst, disc.fst());
    }

    #[test]
    fn known_partition_extent_admits_only_mapped_source_and_replacement_spans() {
        let fixture = Fixture::new("bounded-replacement");
        let extent = fixture.0.join("partition-size.bin");
        fs::write(&extent, [0; 7]).unwrap();
        assert!(Disc::open(&fixture.0)
            .err()
            .unwrap()
            .contains("partition-size.bin"));
        fs::write(&extent, 0x7c00u64.to_be_bytes()).unwrap();
        let mut disc = Disc::open(&fixture.0).unwrap();
        let mut bytes = [0x5a; 4];
        assert!(disc.read(0x7bfc, &mut bytes));
        assert_eq!(bytes, [0; 4]);
        bytes.fill(0x5a);
        assert!(!disc.read(0x7bff, &mut bytes));
        assert_eq!(bytes, [0x5a; 4]);
        assert!(disc.replace("/next.bin", Vec::new()));
        assert!(!disc.read(0x18000, &mut bytes));
        assert!(disc.replace("/empty-middle.bin", b"push".to_vec()));
        assert!(disc.read(0x18000, &mut bytes));
        assert_eq!(&bytes, b"push");
        assert!(!disc.read(0x18001, &mut bytes));
        assert_eq!(&bytes, b"push");
        assert!(disc.read(0x4018, &mut bytes));
        assert_eq!(&bytes, b"tail");

        let fixture = Fixture::with_entries("outside-extent", &[("outside.bin", 0x7c00, b"file")]);
        fs::write(
            fixture.0.join("partition-size.bin"),
            0x7c00u64.to_be_bytes(),
        )
        .unwrap();
        assert!(Disc::open(&fixture.0)
            .err()
            .unwrap()
            .contains("outside.bin"));
    }

    #[test]
    fn shorter_alias_does_not_hide_the_tail_of_its_backing_file() {
        let fixture = Fixture::with_entries(
            "alias",
            &[
                ("data.bin", 0x4000, b"abcdefghijklmnop"),
                ("alias.bin", 0x4004, b"efgh"),
                ("next.bin", 0x4018, b"tail"),
            ],
        );
        let mut disc = Disc::open(&fixture.0).unwrap();
        assert_eq!(disc.file("/alias.bin").unwrap(), b"efgh");
        let data_path = fixture.0.join("files/data.bin");
        assert_eq!(disc.file_at(0x4008), Some(data_path.as_path()));
        let mut out = [0xff; 20];
        assert!(disc.read(0x4008, &mut out));
        assert_eq!(&out, b"ijklmnop\0\0\0\0\0\0\0\0tail");

        assert!(disc.replace("/alias.bin", b"new!".to_vec()));
        assert_eq!(disc.file("/alias.bin").unwrap(), b"new!");
        assert!(disc.read(0x4008, &mut out[..8]));
        assert_eq!(&out[..8], b"ijklmnop");
    }

    #[test]
    fn disc_open_reports_truncated_partition_metadata() {
        let fixture = Fixture::new("partial");
        let sys = fixture.0.join("sys");
        let boot = sys.join("boot.bin");
        let header = fs::read(&boot).unwrap();

        fs::write(&boot, &header[..0x424]).unwrap();
        assert!(Disc::open(&fixture.0).err().unwrap().contains("boot.bin"));
        fs::write(&boot, header).unwrap();

        let fst = sys.join("fst.bin");
        let file_table = fs::read(&fst).unwrap();
        fs::write(&fst, &file_table[..11]).unwrap();
        assert!(Disc::open(&fixture.0).err().unwrap().contains("FST root"));
        fs::write(&fst, &file_table[..12]).unwrap();
        assert!(Disc::open(&fixture.0)
            .err()
            .unwrap()
            .contains("FST entry count"));
    }

    #[test]
    fn disc_open_reports_file_table_names_outside_the_string_table() {
        let fixture = Fixture::new("name-offset");
        let fst = fixture.0.join("sys/fst.bin");
        let mut file_table = fs::read(&fst).unwrap();
        let entry_count = be32(&file_table, 8) as usize;
        let names_size = file_table.len() - entry_count * 12;
        file_table[12..16].copy_from_slice(&(names_size as u32).to_be_bytes());
        fs::write(&fst, file_table).unwrap();

        assert!(Disc::open(&fixture.0).err().unwrap().contains("FST name"));
    }

    #[test]
    fn disc_open_checks_nested_directory_parent_and_extent() {
        let fixture = Fixture::new("nested");
        let files = fixture.0.join("files");
        fs::create_dir_all(files.join("outer/inner")).unwrap();
        fs::write(files.join("outer/inner/item"), b"nest").unwrap();
        fs::write(files.join("last"), b"root").unwrap();
        let fst_path = fixture.0.join("sys/fst.bin");
        let entries: [[u32; 3]; 5] = [
            [0x0100_0000, 0, 5], // root [0, 5)
            [0x0100_0000, 0, 4], // outer [1, 4)
            [0x0100_0006, 1, 4], // inner [2, 4)
            [12, 0x4000 / 4, 4],
            [17, 0x5000 / 4, 4],
        ];
        let mut fst = entries
            .into_iter()
            .flatten()
            .flat_map(u32::to_be_bytes)
            .collect::<Vec<_>>();
        fst.extend_from_slice(b"outer\0inner\0item\0last\0");
        fs::write(&fst_path, &fst).unwrap();
        let disc = Disc::open(&fixture.0).unwrap();
        assert_eq!(
            disc.file("/outer/inner/item").as_deref(),
            Some(&b"nest"[..])
        );
        assert_eq!(disc.file("/last").as_deref(), Some(&b"root"[..]));

        for (at, value) in [(7usize, 0u32), (8, 5), (8, 2)] {
            let mut bad = fst.clone();
            bad[at * 4..at * 4 + 4].copy_from_slice(&value.to_be_bytes());
            fs::write(&fst_path, bad).unwrap();
            let error = Disc::open(&fixture.0).err().unwrap();
            assert!(error.contains("FST directory 2"), "{error}");
        }
    }

    #[test]
    fn disc_open_requires_individual_fst_path_components() {
        let fixture = Fixture::with_entries("component", &[("item", 0x4000, b"data")]);
        let fst_path = fixture.0.join("sys/fst.bin");
        let mut fst = fs::read(&fst_path).unwrap();
        fst[24..28].copy_from_slice(b"../x");
        fs::write(&fst_path, fst).unwrap();
        let error = Disc::open(&fixture.0).err().unwrap();
        assert!(error.contains("FST name"), "{error}");
    }

    #[test]
    fn disc_open_finds_shift_jis_extracted_names_and_legacy_utf8_paths() {
        let fixture = Fixture::with_entries("japanese", &[("表.bin", 0x4000, b"image")]);
        let fst_path = fixture.0.join("sys/fst.bin");
        let utf8 = fs::read(&fst_path).unwrap();
        let mut shift_jis = utf8[..24].to_vec();
        // The second byte of 表 is 0x5c, part of the character.
        shift_jis.extend_from_slice(b"\x95\x5c.bin\0");
        for fst in [shift_jis, utf8] {
            fs::write(&fst_path, fst).unwrap();
            let disc = Disc::open(&fixture.0).unwrap();
            assert_eq!(disc.file("/表.bin").as_deref(), Some(&b"image"[..]));
        }
    }
}
