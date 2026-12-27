//! WIIMJ2DNP.str is a concatenation of NUL-terminated module paths.
//! The offset and size in each REL include the terminating byte.

use crate::{rel::Rel, Error};

#[derive(Debug, PartialEq, Eq)]
pub struct Name<'a> {
    pub offset: usize,
    pub path: &'a [u8],
}

impl Name<'_> {
    pub fn matches(&self, module: &Rel) -> bool {
        self.offset == module.name_offset as usize
            && self.path.len() + 1 == module.name_size as usize
    }
}

pub fn parse(mut data: &[u8]) -> Result<Vec<Name<'_>>, Error> {
    let mut offset = 0;
    let mut names = Vec::new();
    while !data.is_empty() {
        let len = data
            .iter()
            .position(|&c| c == 0)
            .ok_or_else(|| Error(format!("unterminated REL name at {offset}")))?;
        if len == 0 {
            return Err(Error(format!("empty REL name at {offset}")));
        }
        names.push(Name {
            offset,
            path: &data[..len],
        });
        data = &data[len + 1..];
        offset += len + 1;
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_raw_name_bytes_and_terminators() {
        let b = b"first\0\x82\xa0.plf\0";
        let names = parse(b).unwrap();
        assert_eq!(names.len(), 2);
        assert_eq!(
            names[1],
            Name {
                offset: 6,
                path: &b[6..12]
            }
        );
        assert!(parse(&b[..12]).is_err());
        assert!(parse(b"one\0\0").is_err());
    }

    #[test]
    fn retail_names_cover_the_modules_once() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let bytes = std::fs::read(root.join("WIIMJ2DNP.str")).unwrap();
        let mut names = parse(&bytes).unwrap();
        assert_eq!(names.len(), 4);
        for entry in std::fs::read_dir(root.join("rels")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "LZ") {
                let data =
                    gx::nintendo_lz::decode(&std::fs::read(path).unwrap(), 64 << 20).unwrap();
                let module = Rel::parse(&data).unwrap();
                let index = names.iter().position(|name| name.matches(&module)).unwrap();
                names.remove(index);
            }
        }
        assert!(names.is_empty());
    }
}
