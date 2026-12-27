//! Borrowed resource directory for BRRES and the HOME menu's BRTEX.
//! Each dictionary's offsets are relative to its own start. Strings live
//! outside the root block and are length-prefixed as well as NUL-terminated.
//! Use [`parse`] for directory-only access or [`read`] for typed retail bodies.

use crate::{array, be16, be32, Error};

mod body;
pub use body::*;

#[derive(Debug)]
pub struct Resource<'a> {
    pub name: &'a [u8],
    pub magic: [u8; 4],
    pub version: u32,
    /// Absolute position in the original BRRES, for relative references.
    pub offset: usize,
    pub data: &'a [u8],
}

#[derive(Debug)]
pub struct Group<'a> {
    pub name: &'a [u8],
    pub resources: Vec<Resource<'a>>,
}

fn bad() -> Error {
    Error("invalid BRRES dictionary or resource range".into())
}

fn dictionary<'a>(
    data: &'a [u8],
    root_end: usize,
    at: usize,
) -> Result<impl Iterator<Item = Result<(&'a [u8], usize), Error>> + 'a, Error> {
    let table = data.get(at..root_end).ok_or_else(bad)?;
    if table.len() < 24 {
        return Err(bad());
    }
    let size = be32(table, 0) as usize;
    if size > table.len() || size < 24 || size - 24 != (be32(table, 4) as usize).saturating_mul(16)
    {
        return Err(bad());
    }
    // Skip the sentinel before the first named entry.
    Ok(table[24..size]
        .as_chunks::<16>()
        .0
        .iter()
        .map(move |entry| {
            let start = at.checked_add(be32(entry, 8) as usize).ok_or_else(bad)?;
            let dest = at.checked_add(be32(entry, 12) as usize).ok_or_else(bad)?;
            if start < root_end || start >= data.len() || dest < at + size {
                return Err(bad());
            }
            let len = be32(data, start - 4) as usize;
            let rest = &data[start..];
            if rest.get(len) != Some(&0) {
                return Err(bad());
            }
            Ok((&rest[..len], dest))
        }))
}

pub fn parse(data: &[u8]) -> Result<Vec<Group<'_>>, Error> {
    if data.len() < 24
        || &data[..8] != b"bres\xfe\xff\0\0"
        || be32(data, 8) as usize != data.len()
        || be16(data, 12) != 16
        || &data[16..20] != b"root"
    {
        return Err(Error("invalid BRRES header".into()));
    }
    let end = 16usize
        .checked_add(be32(data, 20) as usize)
        .ok_or_else(bad)?;
    let mut count = 1usize;
    let expected = usize::from(be16(data, 14));
    let mut groups = Vec::new();
    for group in dictionary(data, end, 24)? {
        let (name, at) = group?;
        let mut resources = Vec::new();
        for item in dictionary(data, end, at)? {
            let (name, offset) = item?;
            count += 1;
            let bytes = data.get(offset..).ok_or_else(bad)?;
            if count > expected
                || offset < end
                || bytes.len() < 16
                || be32(bytes, 12).wrapping_add(offset as u32) != 0
            {
                return Err(bad());
            }
            let len = be32(bytes, 4) as usize;
            if len < 16 || len > bytes.len() {
                return Err(bad());
            }
            resources.push(Resource {
                name,
                offset,
                magic: array(bytes, 0),
                version: be32(bytes, 8),
                data: &bytes[..len],
            });
        }
        groups.push(Group { name, resources });
    }
    if count != expected {
        return Err(Error("BRRES section count mismatch".into()));
    }
    Ok(groups)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_names_and_section_bounds() {
        let mut b = vec![0; 160];
        b[..8].copy_from_slice(b"bres\xfe\xff\0\0");
        b[12..20].copy_from_slice(b"\0\x10\0\x02root");
        for (at, value) in [
            (8, 160u32),
            (20, 88),
            (24, 40),
            (28, 1),
            (56, 124),
            (60, 40),
            (64, 40),
            (68, 1),
            (96, 92),
            (100, 64),
            (132, 16),
            (136, 3),
            (140, 0u32.wrapping_sub(128)),
            (144, 3),
            (152, 3),
        ] {
            b[at..at + 4].copy_from_slice(&value.to_be_bytes());
        }
        b[128..132].copy_from_slice(b"TEX0");
        b[148..151].copy_from_slice(b"tex");
        b[156..159].copy_from_slice(b"sky");
        let groups = parse(&b).unwrap();
        assert_eq!(groups[0].name, b"tex");
        let r = &groups[0].resources[0];
        assert_eq!(r.name, b"sky");
        assert_eq!(r.data, &b[128..144]);
        assert_eq!((r.magic, r.version), (*b"TEX0", 3));
        for end in 0..b.len() {
            assert!(parse(&b[..end]).is_err());
        }
        for at in [14, 20, 28, 56, 60, 96, 100, 132, 140, 152, 159] {
            let mut bad = b.clone();
            bad[at] ^= 0x80;
            assert!(parse(&bad).is_err(), "bad byte {at}");
        }
    }

    #[test]
    fn retail_resources() {
        fn visit(dir: &std::path::Path, totals: &mut [usize; 2]) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    visit(&path, totals);
                } else if path.extension().is_some_and(|ext| ext == "arc") {
                    let files = crate::archive_files(std::fs::read(path).unwrap()).unwrap();
                    for (name, data) in files {
                        if name.ends_with(".brres") {
                            let groups = parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
                            totals[0] += 1;
                            totals[1] += groups.iter().map(|g| g.resources.len()).sum::<usize>();
                        }
                    }
                }
            }
        }
        let Some(root) = crate::retail_files() else {
            return;
        };
        let mut totals = [0; 2];
        visit(&root, &mut totals);
        assert_eq!(totals, [518, 6295]);
        let home = std::fs::read(root.join("HomeButton2/HomeBtnIcon.brtex")).unwrap();
        assert_eq!(parse(&home).unwrap()[0].resources[0].magic, *b"TEX0");
    }
}
