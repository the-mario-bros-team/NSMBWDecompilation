//! Optional BRSAR SYMB search trees. Their order differs from INFO.
//! Branches test one bit of the input name, most significant bit first.
//! A search must also compare the final leaf's name for an exact match.

use crate::brsar::{Bytes, SoundArchive};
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

impl<'a> Index<'a> {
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
