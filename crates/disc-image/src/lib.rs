//! A Wii disc image extracted to a folder the way Dolphin's Extract Entire
//! Disc lays out the game partition, which is what the port plays from:
//! `sys/` (boot.bin, bi2.bin, apploader.img, main.dol, fst.bin), `files/`,
//! and the partition's ticket.bin, tmd.bin, cert.bin and h3.bin. The raw
//! disc header and partition tables are preserved in disc-system.bin.
//! partition-size.bin records the decrypted game partition length.
//!
//! The images are read by Encounter's `nod` crate (MIT OR Apache-2.0): ISO,
//! WBFS, RVZ and WIA, CISO, GCZ, NFS and TGC. It decrypts the game partition
//! of an ISO or WBFS; RVZ and WIA keep it decrypted already.

use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use nod::{Disc, PartitionKind};

/// The file name endings of the images [`Image::open`] reads.
pub const EXTENSIONS: &[&str] = &["iso", "gcm", "wbfs", "rvz", "wia", "ciso", "gcz", "nfs", "tgc"];
const WII_SYSTEM_AREA_SIZE: usize = 0x50000;
const WII_DECRYPTED_SECTOR_BYTES: u64 = 0x7c00;

/// Whether `path` is named like a disc image.
pub fn is_image(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

fn partition_size(data_start: u32, data_end: u32) -> Option<u64> {
    let sectors = data_end.checked_sub(data_start)?;
    (sectors != 0).then_some(u64::from(sectors) * WII_DECRYPTED_SECTOR_BYTES)
}

fn safe_fst_name(name: &str) -> bool {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.ends_with([' ', '.'])
        || name.chars().any(|c| c.is_control() || "<>:\"|?*/\\".contains(c))
    {
        return false;
    }
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9" | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9")
}

fn validate_fst(fst: &nod::Fst<'_>) -> Result<(), &'static str> {
    if fst.nodes.is_empty() || !fst.nodes[0].is_dir() || fst.nodes[0].length() as usize != fst.nodes.len() {
        return Err("the FST root node is invalid");
    }
    for (index, node) in fst.nodes.iter().enumerate().skip(1) {
        if !node.is_dir() && !node.is_file() {
            return Err("the FST contains an invalid node kind");
        }
        if node.is_dir() {
            let parent = node.offset(false) as usize;
            if parent >= index || !fst.nodes[parent].is_dir() {
                return Err("the FST directory parent is invalid");
            }
            if node.length() as usize <= index || node.length() as usize > fst.nodes.len() {
                return Err("the FST directory extent is invalid");
            }
        }
    }
    Ok(())
}

/// An opened disc image.
pub struct Image {
    disc: Disc,
    format: String,
    system_area: Box<[u8]>,
}

/// An open file read at positions, so the clones `nod` makes to read in
/// parallel each keep their own place.
#[derive(Clone)]
struct SharedFile {
    file: Arc<File>,
    pos: u64,
    len: u64,
}

impl Read for SharedFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        #[cfg(unix)]
        let n = std::os::unix::fs::FileExt::read_at(&*self.file, buf, self.pos)?;
        #[cfg(windows)]
        let n = std::os::windows::fs::FileExt::seek_read(&*self.file, buf, self.pos)?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for SharedFile {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        let pos = match to {
            SeekFrom::Start(p) => Some(p),
            SeekFrom::End(d) => self.len.checked_add_signed(d),
            SeekFrom::Current(d) => self.pos.checked_add_signed(d),
        };
        self.pos = pos.ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "seek before the start"))?;
        Ok(self.pos)
    }
}

impl Image {
    /// Opens the image at `path`. The error is a sentence for the player.
    pub fn open(path: &Path) -> Result<Self, String> {
        Self::checked(Disc::new(path))
    }

    /// Opens an image from an open file (on Android, one the player picked).
    pub fn from_file(file: File) -> Result<Self, String> {
        let len = file.metadata().map_err(|e| e.to_string())?.len();
        Self::checked(Disc::new_stream(Box::new(SharedFile { file: Arc::new(file), pos: 0, len })))
    }

    fn checked(disc: nod::Result<Disc>) -> Result<Self, String> {
        let mut disc = disc.map_err(|e| format!("This is not a disc image the port can read ({e})."))?;
        if !disc.header().is_wii() {
            return Err(if disc.header().is_gamecube() { "This is a GameCube disc, not a Wii one.".into() } else { "This is not a Wii disc image.".into() });
        }
        let format = disc.meta().format.to_string();
        let mut system_area = vec![0; WII_SYSTEM_AREA_SIZE].into_boxed_slice();
        disc.seek(SeekFrom::Start(0))
            .and_then(|_| disc.read_exact(&mut system_area))
            .map_err(|e| format!("The Wii disc system area cannot be read ({e})."))?;
        Ok(Self {
            disc,
            format,
            system_area,
        })
    }

    /// The disc's game ID: "SMNE01".
    pub fn id(&self) -> String {
        self.disc.header().game_id_str().to_string()
    }

    /// The disc's revision (its version byte).
    pub fn revision(&self) -> u8 {
        self.disc.header().disc_version
    }

    /// The game's title, as the disc header names it.
    pub fn title(&self) -> String {
        self.disc.header().game_title_str().to_string()
    }

    /// "RVZ", "WBFS", "ISO", ...
    pub fn format(&self) -> &str {
        &self.format
    }

    fn partition_size(&self) -> Option<u64> {
        let partition = self
            .disc
            .partitions()
            .iter()
            .find(|part| part.kind == PartitionKind::Data)?;
        partition_size(partition.data_start_sector, partition.data_end_sector)
    }

    /// Writes the game partition into `root` (which should be empty): the
    /// layout in the crate's description. `progress` hears the bytes written
    /// and the total; setting `cancel` stops it. Returns how many files
    /// were written under `files/`. Whatever was written stays: extract into
    /// a folder of its own and remove it on an error.
    pub fn extract(&self, root: &Path, progress: &mut dyn FnMut(u64, u64), cancel: &AtomicBool) -> Result<usize, String> {
        let partition_size = self
            .partition_size()
            .ok_or("The disc has no readable game partition extent.")?
            .to_be_bytes();
        let mut partition = self.disc.open_partition_kind(PartitionKind::Data).map_err(|e| format!("The disc has no game partition ({e})."))?;
        let meta = partition.meta().map_err(|e| format!("The game partition cannot be read ({e})."))?;
        let ticket = meta.ticket().ok_or("The game partition ticket is damaged.")?;
        let tmd = meta.tmd_header().ok_or("The game partition TMD is damaged.")?;
        if ticket.title_id != tmd.title_id {
            return Err("The game partition ticket and TMD do not match.".into());
        }
        let fst = meta.fst().map_err(|e| format!("The disc's file table is damaged ({e})."))?;
        validate_fst(&fst).map_err(|e| format!("The disc's file table is damaged ({e})."))?;
        let files: Vec<_> = fst.nodes.iter().skip(1).filter(|n| n.is_file()).collect();
        let sys: [(&str, &[u8]); 5] = [("boot.bin", &meta.raw_boot[..]), ("bi2.bin", &meta.raw_bi2[..]), ("apploader.img", &meta.raw_apploader), ("main.dol", &meta.raw_dol), ("fst.bin", &meta.raw_fst)];
        let extra = [("ticket.bin", &meta.raw_ticket), ("tmd.bin", &meta.raw_tmd), ("cert.bin", &meta.raw_cert_chain), ("h3.bin", &meta.raw_h3_table)];
        let total = files.iter().map(|n| n.length()).sum::<u64>()
            + sys.iter().map(|(_, b)| b.len() as u64).sum::<u64>()
            + self.system_area.len() as u64
            + partition_size.len() as u64;
        let mut done = 0u64;
        progress(done, total);
        let made = |dir: &Path| std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()));
        let write = |path: &Path, bytes: &[u8]| std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()));
        made(&root.join("sys"))?;
        for (name, bytes) in sys {
            write(&root.join("sys").join(name), bytes)?;
            done += bytes.len() as u64;
        }
        for (name, bytes) in extra {
            if let Some(bytes) = bytes {
                write(&root.join(name), bytes)?;
            }
        }
        write(&root.join("disc-system.bin"), &self.system_area)?;
        write(&root.join("partition-size.bin"), &partition_size)?;
        done += (self.system_area.len() + partition_size.len()) as u64;
        progress(done, total);
        // Directory nodes hold the index just past their last child: a stack
        // of (folder, end) gives each node its folder.
        let mut stack: Vec<(PathBuf, usize)> = vec![(root.join("files"), fst.nodes.len())];
        made(&root.join("files"))?;
        let mut count = 0;
        let mut buf = vec![0u8; 1 << 20];
        for (i, node) in fst.nodes.iter().enumerate().skip(1) {
            while stack.len() > 1 && stack.last().is_some_and(|(_, end)| i >= *end) {
                stack.pop();
            }
            let name = fst.get_name(*node).map_err(|e| format!("The disc's file table is damaged ({e})."))?;
            if !safe_fst_name(&name) {
                return Err(format!("The disc's file table names a file \"{name}\", which cannot be written."));
            }
            let path = stack.last().map(|(dir, _)| dir.join(name.as_ref())).unwrap_or_default();
            if node.is_dir() {
                made(&path)?;
                stack.push((path, node.length() as usize));
                continue;
            }
            let mut from = partition.open_file(*node).map_err(|e| format!("{}: {e}", path.display()))?;
            let mut to = BufWriter::new(File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?);
            let mut left = node.length();
            while left > 0 {
                if cancel.load(Ordering::Relaxed) {
                    return Err("cancelled".into());
                }
                let n = (left.min(buf.len() as u64)) as usize;
                from.read_exact(&mut buf[..n]).map_err(|e| format!("{}: {e}", path.display()))?;
                to.write_all(&buf[..n]).map_err(|e| format!("{}: {e}", path.display()))?;
                left -= n as u64;
                done += n as u64;
                progress(done, total);
            }
            to.flush().map_err(|e| format!("{}: {e}", path.display()))?;
            count += 1;
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_are_known_by_their_names() {
        for name in ["game.iso", "Game.WBFS", "a b.rvz", "x.wia", "y.gcz", "z.ciso"] {
            assert!(is_image(Path::new(name)), "{name}");
        }
        for name in ["game.zip", "files", "boot.bin", "iso"] {
            assert!(!is_image(Path::new(name)), "{name}");
        }
    }

    #[test]
    fn partition_extents_and_fst_names_are_checked() {
        assert_eq!(partition_size(0x200, 0x400), Some(0xF80000));
        assert_eq!(partition_size(0x400, 0x400), None);
        assert_eq!(partition_size(0x401, 0x400), None);
        for name in ["", ".", "..", "../boot.bin", "a/b", "a\\b", "a:b", "CON", "nul.txt", "x?y", "trailing.", "trailing "] {
            assert!(!safe_fst_name(name), "{name:?}");
        }
        for name in ["boot.bin", "banner.bin", "arc"] {
            assert!(safe_fst_name(name), "{name:?}");
        }
    }

    fn fst_fixture(root_end: u32, names: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0; root_end as usize * 12];
        if !bytes.is_empty() { bytes[0] = 1; }
        bytes[8..12].copy_from_slice(&root_end.to_be_bytes());
        bytes.extend_from_slice(names);
        bytes
    }

    #[test]
    fn fst_accepts_a_root_and_name_table() {
        let bytes = fst_fixture(1, b"\0");
        let fst = nod::Fst::new(&bytes).unwrap();
        assert_eq!(fst.nodes.len(), 1);
        assert_eq!(fst.get_name(fst.nodes[0]).unwrap(), "");
        assert_eq!(validate_fst(&fst), Ok(()));
    }

    #[test]
    fn fst_rejects_missing_root_and_string_table() {
        assert!(nod::Fst::new(&[]).is_err());
        assert!(nod::Fst::new(&fst_fixture(1, &[])).is_err());
    }

    #[test]
    fn fst_rejects_root_node_count_past_the_buffer() {
        let mut bytes = fst_fixture(1, b"\0");
        bytes[8..12].copy_from_slice(&2u32.to_be_bytes());
        assert!(nod::Fst::new(&bytes).is_err());
    }

    #[test]
    fn fst_rejects_invalid_root_and_directory_extents() {
        let mut bad_root = fst_fixture(1, b"\0");
        bad_root[0] = 0;
        assert!(validate_fst(&nod::Fst::new(&bad_root).unwrap()).is_err());
        let mut bad_dir = fst_fixture(2, b"\0\0");
        bad_dir[12] = 1;
        bad_dir[20..24].copy_from_slice(&1u32.to_be_bytes());
        let fst = nod::Fst::new(&bad_dir).unwrap();
        assert!(validate_fst(&fst).is_err());
    }

    #[test]
    fn fst_rejects_a_directory_with_a_bad_parent() {
        let mut bytes = fst_fixture(2, b"\0\0");
        bytes[12] = 1;
        bytes[16..20].copy_from_slice(&1u32.to_be_bytes());
        bytes[20..24].copy_from_slice(&2u32.to_be_bytes());
        let fst = nod::Fst::new(&bytes).unwrap();
        assert!(validate_fst(&fst).is_err());
    }

    #[test]
    fn fst_rejects_a_name_offset_past_the_string_table() {
        let mut bytes = fst_fixture(1, b"x\0");
        // Name offset 3 is outside this two-byte string table.
        bytes[1..4].copy_from_slice(&3u32.to_be_bytes()[1..]);
        let fst = nod::Fst::new(&bytes).unwrap();
        assert!(fst.get_name(fst.nodes[0]).is_err());
    }

    #[test]
    fn fst_rejects_unterminated_names() {
        let bytes = fst_fixture(1, b"not-terminated");
        let fst = nod::Fst::new(&bytes).unwrap();
        assert!(fst.get_name(fst.nodes[0]).is_err());
    }

    #[test]
    fn system_area_reader_rejects_a_short_disc() {
        let path = std::env::temp_dir().join(format!("disc-short-{}.iso", std::process::id()));
        std::fs::write(&path, [0u8; 0x8000]).unwrap();
        let result = Image::open(&path);
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_err());
    }

    fn malformed_container_is_refused(extension: &str) {
        let path = std::env::temp_dir().join(format!("disc-bad-{}-{extension}", std::process::id()));
        std::fs::write(&path, vec![0xA5; 0x10000]).unwrap();
        let result = Image::open(&path);
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_err(), "{extension} container should be rejected");
    }

    #[test]
    fn malformed_iso_header_is_refused() {
        malformed_container_is_refused("iso");
    }

    #[test]
    fn malformed_wbfs_header_is_refused() {
        malformed_container_is_refused("wbfs");
    }

    #[test]
    fn malformed_rvz_header_is_refused() {
        malformed_container_is_refused("rvz");
    }

    #[test]
    fn partition_extent_conversion_handles_full_sector_range() {
        assert_eq!(partition_size(0, u32::MAX), Some(u64::from(u32::MAX) * 0x7c00));
    }

    #[test]
    fn a_file_that_is_no_disc_is_refused_in_words() {
        let path = std::env::temp_dir().join("disc-image-test-not-a-disc.iso");
        std::fs::write(&path, vec![0u8; 0x10000]).unwrap();
        let e = Image::open(&path).err().unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(e.starts_with("This is not") || e.contains("disc"), "{e}");
    }

    #[test]
    fn a_gamecube_header_is_not_accepted_as_wii() {
        let path = std::env::temp_dir().join(format!("disc-gamecube-{}.iso", std::process::id()));
        let mut raw = vec![0; WII_SYSTEM_AREA_SIZE];
        raw[..6].copy_from_slice(b"GAME01");
        raw[0x1C..0x20].copy_from_slice(&nod::GCN_MAGIC);
        std::fs::write(&path, raw).unwrap();
        let result = Image::open(&path);
        std::fs::remove_file(&path).unwrap();
        assert!(result.err().unwrap().contains("GameCube"));
    }

    #[test]
    fn reads_the_raw_wii_system_area_from_an_image() {
        const PARTITION: usize = 0x50000;
        const DATA: usize = PARTITION + 0x20000;
        let mut raw = vec![0; DATA + 0x8000];
        raw[..6].copy_from_slice(b"RAW001");
        raw[0x18..0x1c].copy_from_slice(&0x5d1c_9ea3u32.to_be_bytes());
        let write_word = |raw: &mut [u8], offset: usize, value: u32| {
            raw[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
        };
        for (offset, value) in [
            (0x40000, 1),
            (0x40004, 0x10008),
            (0x40020, PARTITION as u32 >> 2),
            (PARTITION + 0x2b4, 0x400),
            (PARTITION + 0x2b8, 0x8000),
            (PARTITION + 0x2bc, 0x2000),
        ] {
            write_word(&mut raw, offset, value);
        }
        let issuer = b"Root-CA00000001-XS00000003";
        raw[PARTITION + 0x140..PARTITION + 0x140 + issuer.len()].copy_from_slice(issuer);
        raw[0x4fff0..PARTITION].fill(0x6a);

        let source =
            std::env::temp_dir().join(format!("disc-system-test-{}.iso", std::process::id()));
        std::fs::write(&source, &raw).unwrap();
        let image = Image::open(&source);
        // Drop the file handles before removing the fixture on Windows.
        let result =
            image.map(|image| (image.id().to_owned(), image.partition_size(), image.system_area));
        std::fs::remove_file(&source).unwrap();
        let (id, partition_size, system_area) = result.unwrap();
        assert_eq!(id, "RAW001");
        assert_eq!(partition_size, Some(0x7c00));
        assert_eq!(&*system_area, &raw[..PARTITION]);
    }
}
