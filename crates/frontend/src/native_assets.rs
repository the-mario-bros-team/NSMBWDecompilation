//! CPU-only checks of native parsers on extracted assets.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use gx::host_rlyt::{PictureAnimation, PictureLayout};
use gx::u8_archive::{self, Archive};

mod disc;

pub use disc::run;
pub(crate) use disc::save_readiness;

pub(super) const MAX_ARCHIVE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub layouts: usize,
    pub animations: usize,
}

fn member_type(name: &[u8]) -> &[u8] {
    name.rsplit(|&ch| ch == b'.').next().unwrap_or_default()
}

fn check_member(kind: &[u8], bytes: &[u8], counts: &mut Counts) -> Result<(), String> {
    if kind.eq_ignore_ascii_case(b"brlyt") {
        PictureLayout::parse(bytes).map_err(|e| format!("layout: {e:?}"))?;
        counts.layouts += 1;
    } else if kind.eq_ignore_ascii_case(b"brlan") {
        PictureAnimation::parse(bytes).map_err(|e| format!("animation: {e:?}"))?;
        counts.animations += 1;
    }
    Ok(())
}

fn check_bytes(name: &[u8], bytes: Vec<u8>) -> Result<Counts, String> {
    let kind = member_type(name);
    let mut counts = Counts::default();
    if kind.eq_ignore_ascii_case(b"brlyt") || kind.eq_ignore_ascii_case(b"brlan") {
        check_member(kind, &bytes, &mut counts)?;
        return Ok(counts);
    }
    let bytes = u8_archive::unpack(bytes, MAX_ARCHIVE_BYTES)
        .map_err(|e| format!("archive encoding: {e:?}"))?;
    let archive = Archive::parse(&bytes).map_err(|e| format!("archive directory: {e:?}"))?;
    for (member, offset, size) in archive.files() {
        // Archive::parse has already checked the byte range for every member.
        let start = offset as usize;
        check_member(
            member_type(&member),
            &bytes[start..start + size as usize],
            &mut counts,
        )
        .map_err(|e| format!("{}: {e}", String::from_utf8_lossy(&member)))?;
    }
    if counts == Counts::default() {
        return Err("archive contains no BRLYT layouts or BRLAN animations".into());
    }
    Ok(counts)
}

fn read_asset(path: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| {
            f.take((MAX_ARCHIVE_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
        })
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_ARCHIVE_BYTES {
        return Err("asset exceeds the 64 MiB read limit".into());
    }
    Ok(bytes)
}

fn check(path: &Path) -> Result<Counts, String> {
    let name = path.file_name().unwrap_or_default().as_encoded_bytes();
    check_bytes(name, read_asset(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn layout() -> Vec<u8> {
        let mut bytes = b"RLYT\xfe\xff\0\x08\0\0\0\x70\0\x10\0\x02lyt1\0\0\0\x14\0\0\0\0".to_vec();
        bytes.extend(640f32.to_be_bytes());
        bytes.extend(480f32.to_be_bytes());
        bytes.extend(b"pan1\0\0\0\x4c");
        bytes.resize(112, 0);
        bytes
    }

    pub(super) fn animation() -> Vec<u8> {
        let mut bytes = b"RLAN\xfe\xff\0\x08\0\0\0\x68\0\x10\0\x01pai1\0\0\0\x58".to_vec();
        // One pane track with one key at frame zero.
        bytes.extend([0, 1, 0, 0, 0, 0, 0, 1]);
        bytes.extend([20u32.to_be_bytes(), 24u32.to_be_bytes()].concat());
        bytes.extend(b"fixture");
        bytes.resize(60, 0);
        bytes.extend([1, 0, 0, 0]);
        bytes.extend(28u32.to_be_bytes());
        bytes.extend(b"RLPA\x01\0\0\0");
        bytes.extend(12u32.to_be_bytes());
        bytes.extend([0, 0, 2, 0, 0, 1, 0, 0, 0, 0, 0, 12]);
        bytes.resize(104, 0);
        bytes
    }

    pub(super) fn archive(members: &[(&[u8], Vec<u8>)]) -> Vec<u8> {
        let count = (members.len() + 1) as u32;
        let mut names = vec![0];
        let mut nodes = vec![[0; 12]];
        nodes[0][0] = 1;
        nodes[0][8..].copy_from_slice(&count.to_be_bytes());
        let mut contents = Vec::new();
        for (name, bytes) in members {
            let mut node = [0; 12];
            node[..4].copy_from_slice(&(names.len() as u32).to_be_bytes());
            node[4..8].copy_from_slice(&(contents.len() as u32).to_be_bytes());
            node[8..].copy_from_slice(&(bytes.len() as u32).to_be_bytes());
            nodes.push(node);
            names.extend(*name);
            names.push(0);
            contents.extend_from_slice(bytes);
        }
        let toc_size = count * 12 + names.len() as u32;
        let payload = 32 + toc_size;
        let mut data = vec![0; 32];
        data[..4].copy_from_slice(b"\x55\xaa\x38\x2d");
        data[4..8].copy_from_slice(&32u32.to_be_bytes());
        data[8..12].copy_from_slice(&toc_size.to_be_bytes());
        data.extend(nodes[0]);
        for mut node in nodes.into_iter().skip(1) {
            let relative = u32::from_be_bytes(node[4..8].try_into().unwrap());
            node[4..8].copy_from_slice(&(payload + relative).to_be_bytes());
            data.extend(node);
        }
        data.extend(names);
        data.extend(contents);
        data
    }

    #[test]
    fn standalone_native_layout_is_counted() {
        assert_eq!(
            check_bytes(b"scene.BRLYT", layout()).unwrap(),
            Counts {
                layouts: 1,
                animations: 0
            }
        );
    }

    #[test]
    fn standalone_native_animation_is_counted() {
        assert_eq!(
            check_bytes(b"scene.brlan", animation()).unwrap(),
            Counts {
                layouts: 0,
                animations: 1
            }
        );
    }

    #[test]
    fn compressed_archive_checks_both_native_member_types() {
        let raw = archive(&[(b"scene.brlyt", layout()), (b"enter.brlan", animation())]);
        let mut lz = (raw.len() as u32).to_le_bytes();
        lz.rotate_right(1);
        lz[0] = 0x10;
        let mut packed = lz.to_vec();
        for chunk in raw.chunks(8) {
            packed.push(0);
            packed.extend(chunk);
        }
        assert_eq!(
            check_bytes(b"scene.arc", packed).unwrap(),
            Counts {
                layouts: 1,
                animations: 1
            }
        );
    }

    #[test]
    fn archive_reports_the_failing_native_member() {
        let bytes = archive(&[(b"good.brlyt", layout()), (b"bad.brlan", vec![0])]);
        let error = check_bytes(b"scene.arc", bytes).unwrap_err();
        assert!(error.contains("bad.brlan: animation"));
    }

    #[test]
    fn archive_with_no_native_members_fails() {
        let bytes = archive(&[(b"readme.txt", b"fixture".to_vec())]);
        assert!(check_bytes(b"scene.arc", bytes)
            .unwrap_err()
            .contains("no BRLYT"));
    }

    #[test]
    fn corrupt_archive_encoding_fails_before_member_checks() {
        assert!(check_bytes(b"broken.arc", vec![0x11])
            .unwrap_err()
            .contains("archive encoding"));
    }
}
