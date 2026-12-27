//! Optional BRSAR SYMB search trees. Their order differs from INFO.
//! Branches test one bit of the input name, most significant bit first.
//! A search must also compare the final leaf's name for an exact match.

use crate::brsar::{Bytes, FileData, FileEntry, Group, GroupItem, SoundArchive};
use crate::Error;

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Sound,
    Player,
    Group,
    Bank,
}

pub struct Index<'a> {
    pub archive: SoundArchive<'a>,
    trees: [Tree<'a>; 4],
}

struct Tree<'a> {
    root: usize,
    nodes: &'a [u8],
}

impl<'a> Tree<'a> {
    fn parse(symbols: Bytes<'a>, at: usize) -> Result<Self, Error> {
        let header = Bytes(symbols.slice(at, 8)?);
        let root = header.at(0)?;
        let count = header.at(4)?;
        let nodes = symbols.slice(at + 8, count.saturating_mul(20))?;
        if root >= count {
            return Err(Error("bad SYMB root".into()));
        }
        Ok(Self { root, nodes })
    }

    fn lookup(&self, name: &[u8]) -> Result<(usize, u32), Error> {
        let mut index = self.root;
        for _ in 0..self.nodes.len() / 20 {
            let node = Bytes(Bytes(self.nodes).slice(index.saturating_mul(20), 20)?);
            match node.u16(0)? {
                1 => return Ok((node.at(12)?, node.u32(16)?)),
                0 => {
                    let bit = usize::from(node.u16(2)?);
                    let byte = name.get(bit / 8).copied().unwrap_or(0);
                    index = node.at(if byte & (0x80 >> (bit % 8)) == 0 {
                        4
                    } else {
                        8
                    })?;
                }
                _ => return Err(Error("bad SYMB node type".into())),
            }
        }
        Err(Error("cycle in SYMB tree".into()))
    }
}

fn placeholder(entry: &FileEntry, item: &GroupItem) -> Result<bool, Error> {
    if item.size != 0 {
        if item.size != entry.size || entry.external_path.is_some() {
            return Err(Error(format!("inconsistent BRSAR file {}", item.file_id)));
        }
        return Ok(false);
    }
    if item.offset != 0
        || item.wave_offset != 0
        || item.wave_size != 0
        || entry.size != 0
        || entry.wave_size != 0
        || entry.external_path.is_some()
        || !entry.positions.is_empty()
    {
        return Err(Error(format!("invalid empty BRSAR file {}", item.file_id)));
    }
    Ok(true)
}

impl<'a> Index<'a> {
    /// Resolve a group placement, including copies with different wave banks.
    /// Only an empty descriptor backed by an unused INFO entry returns None.
    pub fn group_file(
        &self,
        group: &Group,
        item: &GroupItem,
    ) -> Result<Option<FileData<'a>>, Error> {
        let a = &self.archive;
        let entry = a
            .files
            .get(item.file_id as usize)
            .ok_or_else(|| Error(format!("unknown BRSAR file {}", item.file_id)))?;
        if placeholder(entry, item)? {
            if a.sounds.iter().any(|s| s.file_id == item.file_id)
                || a.banks.iter().any(|b| b.file_id == item.file_id)
            {
                return Err(Error(format!(
                    "referenced empty BRSAR file {}",
                    item.file_id
                )));
            }
            return Ok(None);
        }
        if item
            .offset
            .checked_add(item.size)
            .is_none_or(|n| n > group.size)
            || item
                .wave_offset
                .checked_add(item.wave_size)
                .is_none_or(|n| n > group.wave_size)
        {
            return Err(Error(format!("BRSAR file {} outside group", item.file_id)));
        }
        a.item_data(group, item).map(Some)
    }

    pub fn parse(data: &'a [u8]) -> Result<Self, Error> {
        let archive = SoundArchive::parse(data)?;
        let file = Bytes(data);
        let block = Bytes(file.slice(file.at(16)?, file.at(20)?)?);
        let symbols = Bytes(block.0.get(8..).ok_or_else(|| Error("short SYMB".into()))?);
        let tree = |at| Tree::parse(symbols, symbols.at(at)?);
        let trees = [tree(4)?, tree(8)?, tree(12)?, tree(16)?];
        Ok(Self { archive, trees })
    }

    /// Resolve a label to an index in the corresponding INFO table.
    pub fn lookup(&self, kind: Kind, name: &str) -> Result<Option<u32>, Error> {
        let (label, id) = self.trees[kind as usize].lookup(name.as_bytes())?;
        let a = &self.archive;
        let i = id as usize;
        let expected = match kind {
            Kind::Sound => a.sounds.get(i).and_then(|s| s.name),
            Kind::Player => a.players.get(i).and_then(|s| s.name),
            Kind::Group => a.groups.get(i).and_then(|s| s.name),
            Kind::Bank => a.banks.get(i).and_then(|s| s.name),
        };
        if expected != Some(label as u32) {
            return Err(Error("SYMB leaf disagrees with INFO".into()));
        }
        let entry = a
            .names
            .get(label)
            .ok_or_else(|| Error("invalid SYMB label".into()))?;
        Ok((entry == name).then_some(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_item_requires_matching_unused_directory_entry() {
        let entry = FileEntry {
            size: 0,
            wave_size: 0,
            external_path: None,
            positions: vec![],
        };
        let item = GroupItem {
            file_id: 5,
            offset: 0,
            size: 0,
            wave_offset: 0,
            wave_size: 0,
        };
        assert!(placeholder(&entry, &item).unwrap());
        for bad in [
            GroupItem { offset: 4, ..item },
            GroupItem { size: 4, ..item },
            GroupItem {
                wave_size: 1,
                ..item
            },
            GroupItem {
                wave_offset: 1,
                ..item
            },
        ] {
            assert!(placeholder(&entry, &bad).is_err());
        }
        for bad in [
            FileEntry {
                size: 1,
                ..entry.clone()
            },
            FileEntry {
                wave_size: 1,
                ..entry.clone()
            },
            FileEntry {
                external_path: Some("stream".into()),
                ..entry.clone()
            },
            FileEntry {
                positions: vec![crate::brsar::FilePosition { group: 0, item: 0 }],
                ..entry
            },
        ] {
            assert!(placeholder(&bad, &item).is_err());
        }
    }

    #[test]
    fn nonzero_root_msb_order_and_zero_padding() {
        let mut data = [0; 68];
        data[3] = 1;
        data[7] = 3;
        for (at, label, id) in [(8, 5, 1), (48, 7, 2)] {
            data[at + 1] = 1;
            data[at + 15] = label;
            data[at + 19] = id;
        }
        data[31] = 1;
        data[39] = 2;
        let tree = Tree::parse(Bytes(&data), 0).unwrap();
        assert_eq!(tree.lookup(b"A").unwrap(), (7, 2));
        assert_eq!(tree.lookup(b"").unwrap(), (5, 1));
        data[39] = 1;
        assert!(Tree::parse(Bytes(&data), 0).unwrap().lookup(b"A").is_err());
        data[39] = 3;
        assert!(Tree::parse(Bytes(&data), 0).unwrap().lookup(b"A").is_err());
        for cut in 0..data.len() {
            assert!(Tree::parse(Bytes(&data[..cut]), 0).is_err());
        }
    }

    #[test]
    fn retail_symbol_trees() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let raw = std::fs::read(root.join("Sound/wii_mj2d_sound.brsar")).unwrap();
        let index = Index::parse(&raw).unwrap();
        let a = &index.archive;
        let mut found = 0;
        let mut check = |kind, i: usize, label| {
            if let Some(name) = a.name(label) {
                assert_eq!(index.lookup(kind, name).unwrap(), Some(i as u32));
                found += 1;
            }
        };
        for (i, s) in a.sounds.iter().enumerate() {
            check(Kind::Sound, i, s.name);
        }
        for (i, s) in a.players.iter().enumerate() {
            check(Kind::Player, i, s.name);
        }
        for (i, s) in a.groups.iter().enumerate() {
            check(Kind::Group, i, s.name);
        }
        for (i, s) in a.banks.iter().enumerate() {
            check(Kind::Bank, i, s.name);
        }
        assert_eq!(found, 2073);
        assert_eq!(
            index.lookup(Kind::Sound, "missing-test-label").unwrap(),
            None
        );
    }
}
