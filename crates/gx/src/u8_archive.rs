//! Checked access to Wii U8 archives.

use crate::nintendo_lz;

const MAGIC: [u8; 4] = [0x55, 0xaa, 0x38, 0x2d];

const NODE_BYTES: usize = 12;
const FILE: u8 = 0;
const DIRECTORY: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidHeader,
    InvalidNode(usize),
    AmbiguousMember,
    Compression(nintendo_lz::Error),
}

/// Reads the storage encoding of a U8 archive. Uncompressed input is returned
/// without copying. The limit bounds expansion of LZ-compressed input.
/// Parse the returned bytes before resolving file paths or offsets.
pub fn unpack(data: Vec<u8>, expansion_limit: usize) -> Result<Vec<u8>, Error> {
    if data.starts_with(&MAGIC) {
        return Ok(data);
    }
    if !matches!(data.first(), Some(0x10 | 0x11)) {
        return Err(Error::InvalidHeader);
    }
    let decoded = nintendo_lz::decode(&data, expansion_limit).map_err(Error::Compression)?;
    if !decoded.starts_with(&MAGIC) {
        return Err(Error::InvalidHeader);
    }
    Ok(decoded)
}

/// A validated archive directory borrowing the original bytes. Member names
/// and slash-separated paths are compared byte for byte.
pub struct Archive<'a> {
    data: &'a [u8],
    nodes: &'a [[u8; NODE_BYTES]],
    strings: &'a [u8],
}

impl<'a> Archive<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, Error> {
        let header = data.get(..32).ok_or(Error::InvalidHeader)?;
        if !header.starts_with(&MAGIC) {
            return Err(Error::InvalidHeader);
        }
        let toc_at = word(header, 4);
        let toc_end = toc_at
            .checked_add(word(header, 8))
            .ok_or(Error::InvalidHeader)?;
        let toc = data.get(toc_at..toc_end).ok_or(Error::InvalidHeader)?;
        let root = toc.get(..NODE_BYTES).ok_or(Error::InvalidHeader)?;
        let count = word(root, 8);
        if toc_at < header.len() || root[0] != DIRECTORY || count == 0 {
            return Err(Error::InvalidHeader);
        }
        let table_len = count.checked_mul(NODE_BYTES).ok_or(Error::InvalidHeader)?;
        let (nodes, strings) = toc
            .split_at_checked(table_len)
            .ok_or(Error::InvalidHeader)?;
        let nodes = nodes.as_chunks::<NODE_BYTES>().0;
        let last_nul = strings.iter().rposition(|&byte| byte == 0);
        let mut ends = vec![count];
        for (index, node) in nodes.iter().enumerate().skip(1) {
            let invalid = Error::InvalidNode(index);
            while ends.last() == Some(&index) {
                ends.pop();
            }
            let name = name_offset(node);
            if last_nul.is_none_or(|last| name > last) || strings[name] == 0 {
                return Err(invalid);
            }
            let (start, end_or_size) = (word(node, 4), word(node, 8));
            match node[0] {
                DIRECTORY if end_or_size > index && end_or_size <= *ends.last().unwrap() => {
                    ends.push(end_or_size);
                }
                FILE if (end_or_size == 0 || start >= toc_end)
                    && start
                        .checked_add(end_or_size)
                        .is_some_and(|end| end <= data.len() && end <= u32::MAX as usize) => {}
                _ => return Err(invalid),
            }
        }
        Ok(Self {
            data,
            nodes,
            strings,
        })
    }

    pub fn file(&self, path: &[u8]) -> Result<Option<&'a [u8]>, Error> {
        self.file_in(b"", path)
    }

    /// Looks up a file path relative to a directory path. An empty directory
    /// path addresses the archive root.
    pub fn file_in(&self, directory: &[u8], path: &[u8]) -> Result<Option<&'a [u8]>, Error> {
        let Some(parent) = self.find_path(0, directory)? else {
            return Ok(None);
        };
        if self.nodes[parent][0] != DIRECTORY {
            return Ok(None);
        }
        Ok(self.find_path(parent, path)?.and_then(|index| {
            let node = &self.nodes[index];
            (node[0] == FILE).then(|| {
                let start = word(node, 4);
                &self.data[start..start + word(node, 8)]
            })
        }))
    }

    /// Lists file paths and their original byte ranges in archive order.
    pub fn files(&self) -> impl Iterator<Item = (Vec<u8>, u32, u32)> + '_ {
        let mut path = Vec::new();
        let mut directories: Vec<(usize, usize)> = Vec::new();
        self.nodes
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(move |(index, node)| {
                while directories.last().is_some_and(|&(end, _)| end == index) {
                    path.truncate(directories.pop().unwrap().1);
                }
                let parent_len = path.len();
                if parent_len != 0 {
                    path.push(b'/');
                }
                let tail = &self.strings[name_offset(node)..];
                let end = tail.iter().position(|&byte| byte == 0).unwrap();
                path.extend_from_slice(&tail[..end]);
                if node[0] == DIRECTORY {
                    directories.push((word(node, 8), parent_len));
                    None
                } else {
                    let file = (path.clone(), word(node, 4) as u32, word(node, 8) as u32);
                    path.truncate(parent_len);
                    Some(file)
                }
            })
    }

    fn find_path(&self, mut parent: usize, path: &[u8]) -> Result<Option<usize>, Error> {
        if path.is_empty() {
            return Ok(Some(parent));
        }
        for name in path.split(|&byte| byte == b'/') {
            let directory = &self.nodes[parent];
            if name.is_empty() || directory[0] != DIRECTORY {
                return Ok(None);
            }
            let mut found = None;
            let mut index = parent + 1;
            let end = word(directory, 8);
            while index < end {
                let node = &self.nodes[index];
                let tail = &self.strings[name_offset(node)..];
                if tail.starts_with(name) && tail.get(name.len()) == Some(&0) {
                    if found.is_some() {
                        return Err(Error::AmbiguousMember);
                    }
                    found = Some(index);
                }
                index = if node[0] == DIRECTORY {
                    word(node, 8)
                } else {
                    index + 1
                };
            }
            let Some(child) = found else {
                return Ok(None);
            };
            parent = child;
        }
        Ok(Some(parent))
    }
}

fn word(bytes: &[u8], offset: usize) -> usize {
    u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize
}

fn name_offset(node: &[u8; NODE_BYTES]) -> usize {
    word(node, 0) & 0xff_ffff
}

#[cfg(test)]
mod tests {
    use super::*;

    fn archive_bytes() -> Vec<u8> {
        let mut bytes = vec![0; 99];
        bytes[..16].copy_from_slice(b"\x55\xaa\x38\x2d\0\0\0\x20\0\0\0\x40\0\0\0\x60");
        let nodes = [
            [0x0100_0000u32, 0, 4],
            [0x0100_0001, 0, 4],
            [6, 96, 1],
            [8, 97, 2],
        ];
        for (index, value) in nodes.into_iter().flatten().enumerate() {
            let start = 32 + 4 * index;
            bytes[start..start + 4].copy_from_slice(&value.to_be_bytes());
        }
        bytes[80..90].copy_from_slice(b"\0timg\0\xff\0z\0");
        bytes[96..].copy_from_slice(b"ABC");
        bytes
    }

    #[test]
    fn raw_paths_and_member_bounds() {
        let bytes = archive_bytes();
        let archive = Archive::parse(&bytes).unwrap();
        assert_eq!(archive.file(b"timg/\xff"), Ok(Some(b"A".as_slice())));
        assert_eq!(archive.file_in(b"timg", b"z"), Ok(Some(b"BC".as_slice())));
        assert_eq!(archive.file(b"timg/\xef\xbf\xbd"), Ok(None));
        assert_eq!(archive.file(b"z"), Ok(None));
        assert_eq!(archive.file(b"timg/z/a"), Ok(None));
        assert_eq!(
            archive.files().collect::<Vec<_>>(),
            [(b"timg/\xff".to_vec(), 96, 1), (b"timg/z".to_vec(), 97, 2)]
        );
        for end in 0..bytes.len() {
            assert!(Archive::parse(&bytes[..end]).is_err());
        }
    }

    #[test]
    fn unpacked_members_use_decoded_paths_and_offsets() {
        let bytes = archive_bytes();
        let ptr = bytes.as_ptr();
        let raw = unpack(bytes, 0).unwrap();
        assert_eq!(raw.as_ptr(), ptr);
        for kind in [0x10, 0x11] {
            let mut packed = vec![kind, raw.len() as u8, 0, 0];
            for group in raw.chunks(8) {
                packed.push(0);
                packed.extend(group);
            }
            assert_eq!(
                unpack(packed.clone(), raw.len() - 1),
                Err(Error::Compression(nintendo_lz::Error::OutputLimit {
                    size: raw.len(),
                    limit: raw.len() - 1,
                }))
            );
            let decoded = unpack(packed, raw.len()).unwrap();
            let archive = Archive::parse(&decoded).unwrap();
            assert_eq!(archive.file_in(b"timg", b"z"), Ok(Some(b"BC".as_slice())));
            assert_eq!(archive.file(b"timg/\xff"), Ok(Some(b"A".as_slice())));
        }
        assert_eq!(
            unpack(vec![0x11, 1, 0, 0, 0, b'x'], 1),
            Err(Error::InvalidHeader)
        );
    }

    #[test]
    fn rejects_bad_ranges_and_ambiguous_members() {
        let mut bytes = archive_bytes();
        bytes[71] = 6; // both members now have the same raw name
        let archive = Archive::parse(&bytes).unwrap();
        assert_eq!(archive.file(b"timg/\xff"), Err(Error::AmbiguousMember));
        for (at, value) in [(55, 5), (59, 0xff), (63, 95), (79, 3)] {
            let mut bytes = archive_bytes();
            bytes[at] = value;
            assert!(Archive::parse(&bytes).is_err(), "changed byte {at}");
        }
    }
}
