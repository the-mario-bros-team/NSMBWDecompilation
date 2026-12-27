//! Message files (`MESGbmg1`), as the game reads them
//! (`egg_msg_res_construct`, `egg_msg_res_get_msg_entry` in
//! `src/runtime/cpp.rs`): `INF1` has one entry per message, `DAT1` the text,
//! `MID1` the message ids in the same order. Use [`Catalog`] for indexed
//! lookups from a localized Message.arc, or [`Bmg`] for the original order.

use crate::{be16, be32, Error};

const MAGIC: &[u8; 8] = b"MESGbmg1";
const HEADER_SIZE: usize = 0x20;
/// Header byte 0x10: the text is UTF-16.
const UTF16: u8 = 2;
/// Bytes of an `INF1` or `MID1` section before its entries.
const TABLE: usize = 0x10;
/// Starts a control tag inside the text.
const ESCAPE: u16 = 0x1A;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Text(String),
    /// A control tag (colour, size, inserted value, ...). What each
    /// `group, id` does is the tag processor's business.
    Tag {
        group: u8,
        id: u16,
        data: Vec<u8>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub id: u32,
    /// The two numbers the game looks a message up by.
    pub group: u32,
    pub index: u32,
    pub scale: u16,
    pub font: u8,
    /// Entry bytes from offset 7 on.
    pub unk_7: Vec<u8>,
    pub text: Vec<Piece>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bmg {
    pub messages: Vec<Message>,
    /// Tags of sections other than the three read.
    pub other: Vec<[u8; 4]>,
}

impl Bmg {
    /// Read the message member by name, independently of archive order.
    pub fn from_archive(bytes: Vec<u8>) -> Result<Self, Error> {
        let files = crate::assets::Members::parse(bytes)?;
        let data = files
            .get("wii_mj2d.bmg")
            .ok_or_else(|| Error("Message.arc is missing wii_mj2d.bmg".into()))?;
        Self::parse(data)
    }

    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let error = |what: &str| Error(what.to_string());
        if data.len() < HEADER_SIZE || !data.starts_with(MAGIC) {
            return Err(error("not a message file"));
        }
        if data[0x10] != UTF16 {
            return Err(Error(format!("text encoding {} is not UTF-16", data[0x10])));
        }
        let (mut info, mut text, mut ids) = (None, None, None);
        let mut other = Vec::new();
        let mut at = HEADER_SIZE;
        for _ in 0..be32(data, 0x0C) {
            let head = data
                .get(at..)
                .and_then(|s| s.get(..8))
                .ok_or_else(|| error("section header past the end"))?;
            let size = be32(head, 4) as usize;
            let section = at
                .checked_add(size)
                .and_then(|end| data.get(at..end))
                .filter(|_| size >= 8)
                .ok_or_else(|| error("section past the end"))?;
            let previous = match &head[..4] {
                b"INF1" => info.replace(section),
                b"DAT1" => text.replace(section),
                b"MID1" => ids.replace(section),
                _ => {
                    other.push([head[0], head[1], head[2], head[3]]);
                    None
                }
            };
            if previous.is_some() {
                return Err(error("duplicate message section"));
            }
            at += size;
        }
        let (Some(info), Some(text), Some(ids)) = (info, text, ids) else {
            return Err(error("INF1, DAT1 or MID1 is missing"));
        };
        if info.len() < TABLE || ids.len() < TABLE {
            return Err(error("short INF1 or MID1"));
        }
        let count = usize::from(be16(info, 8));
        let stride = usize::from(be16(info, 0x0A));
        if usize::from(be16(ids, 8)) != count {
            return Err(error("INF1 and MID1 counts differ"));
        }
        if stride < 8 || info.len() - TABLE < count * stride || ids.len() - TABLE < count * 4 {
            return Err(error("entries past their section"));
        }
        // MID1 byte 0x0B says how many low bytes of an id are the index
        // (the shift table at 0x802FD2E8).
        let shift: u32 = match ids[0x0B] {
            n @ 0..=4 => u32::from(n) * 8,
            _ => return Err(error("unknown message id format")),
        };
        let messages = (0..count)
            .map(|i| {
                let entry = &info[TABLE + i * stride..][..stride];
                let id = be32(ids, TABLE + i * 4);
                let start = 8usize
                    .checked_add(be32(entry, 0) as usize)
                    .filter(|at| at % 2 == 0)
                    .ok_or_else(|| Error(format!("message {i}: invalid UTF-16 offset")))?;
                Ok(Message {
                    id,
                    group: id.checked_shr(shift).unwrap_or(0),
                    index: id & 1u32.checked_shl(shift).map_or(u32::MAX, |v| v - 1),
                    scale: be16(entry, 4),
                    font: entry[6],
                    unk_7: entry[7..].to_vec(),
                    text: pieces(text.get(start..).ok_or_else(|| error("text past DAT1"))?)
                        .map_err(|e| Error(format!("message {i}: {e}")))?,
                })
            })
            .collect::<Result<_, Error>>()?;
        Ok(Self { messages, other })
    }

    pub fn get(&self, group: u32, index: u32) -> Option<&Message> {
        self.messages
            .iter()
            .find(|m| m.group == group && m.index == index)
    }
}

/// One language's immutable lookup table. All ids in a MID1 section use
/// the same split, so sorting by id also sorts by (group, index).
#[derive(Clone, Debug)]
pub struct Catalog {
    messages: Vec<Message>,
}

impl Catalog {
    /// Load a localized Message.arc, for example US/EngUS/Message/Message.arc.
    pub fn from_archive(bytes: Vec<u8>) -> Result<Self, Error> {
        Self::index(Bmg::from_archive(bytes)?)
    }

    /// Load a standalone wii_mj2d.bmg.
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        Self::index(Bmg::parse(data)?)
    }

    fn index(mut file: Bmg) -> Result<Self, Error> {
        file.messages.sort_unstable_by_key(|m| m.id);
        if let Some(pair) = file.messages.windows(2).find(|p| p[0].id == p[1].id) {
            return Err(Error(format!("duplicate message id {:#x}", pair[0].id)));
        }
        Ok(Self {
            messages: file.messages,
        })
    }

    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    pub fn by_id(&self, id: u32) -> Option<&Message> {
        let pos = self.messages.binary_search_by_key(&id, |m| m.id).ok()?;
        self.messages.get(pos)
    }

    pub fn get(&self, group: u32, index: u32) -> Option<&Message> {
        let key = (group, index);
        let pos = self
            .messages
            .binary_search_by_key(&key, |m| (m.group, m.index))
            .ok()?;
        self.messages.get(pos)
    }
}

impl Message {
    /// Append text in order, handing every tag to the caller at its exact
    /// position. The callback can insert a value, record a style change at
    /// the current byte offset, or return an error for an unsupported tag.
    pub fn format_with(
        &self,
        mut tag: impl FnMut(u8, u16, &[u8], &mut String) -> Result<(), Error>,
    ) -> Result<String, Error> {
        let mut out = String::new();
        for piece in &self.text {
            match piece {
                Piece::Text(text) => out.push_str(text),
                Piece::Tag { group, id, data } => tag(*group, *id, data, &mut out)?,
            }
        }
        Ok(out)
    }
}

/// Splits one NUL-terminated string. A tag is `001A`, its whole length in
/// bytes, a group, an id and that many more bytes (which may hold zeros).
fn pieces(data: &[u8]) -> Result<Vec<Piece>, Error> {
    let error = |what: &str| Error(what.to_string());
    let mut out = Vec::new();
    let mut run = Vec::new();
    let mut at = 0;
    let flush = |run: &mut Vec<u16>, out: &mut Vec<Piece>| {
        if run.is_empty() {
            return Ok(());
        }
        out.push(Piece::Text(
            String::from_utf16(run).map_err(|_| error("bad UTF-16"))?,
        ));
        run.clear();
        Ok::<_, Error>(())
    };
    loop {
        let unit = data
            .get(at..at + 2)
            .ok_or_else(|| error("text has no end"))?;
        match be16(unit, 0) {
            0 => break,
            ESCAPE => {
                let length = usize::from(*data.get(at + 2).ok_or_else(|| error("cut tag"))?);
                if length < 6 || length % 2 != 0 {
                    return Err(error("bad tag length"));
                }
                let tag = data.get(at..at + length).ok_or_else(|| error("cut tag"))?;
                flush(&mut run, &mut out)?;
                out.push(Piece::Tag {
                    group: tag[3],
                    id: be16(tag, 4),
                    data: tag[6..].to_vec(),
                });
                at += length;
            }
            c => {
                run.push(c);
                at += 2;
            }
        }
    }
    flush(&mut run, &mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(tag: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = tag.to_vec();
        out.extend((body.len() as u32 + 8).to_be_bytes());
        out.extend(body);
        out
    }

    /// One message, id 0x0207: "Hi", a tag holding a zero word, "!".
    fn file() -> Vec<u8> {
        let mut info = vec![0, 1, 0, 8, 0, 0, 0, 0];
        info.extend([0, 0, 0, 2, 0, 100, 3, 9]);
        let text = [
            0, 0, 0, b'H', 0, b'i', 0, 0x1A, 8, 1, 0, 5, 0, 0, 0, b'!', 0, 0,
        ];
        let ids = [0, 1, 0x10, 1, 0, 0, 0, 0, 0, 0, 2, 7];
        let mut data = MAGIC.to_vec();
        data.extend([0, 0, 0, 0, 0, 0, 0, 3, UTF16]);
        data.resize(HEADER_SIZE, 0);
        data.extend(section(b"INF1", &info));
        data.extend(section(b"DAT1", &text));
        data.extend(section(b"MID1", &ids));
        data
    }

    #[test]
    fn reads_ids_attributes_and_tags() {
        let bmg = Bmg::parse(&file()).unwrap();
        let message = bmg.get(2, 7).unwrap();
        assert_eq!((message.id, message.scale, message.font), (0x207, 100, 3));
        assert_eq!(message.unk_7, [9]);
        assert_eq!(
            message.text,
            [
                Piece::Text("Hi".into()),
                Piece::Tag {
                    group: 1,
                    id: 5,
                    data: vec![0, 0]
                },
                Piece::Text("!".into()),
            ]
        );
    }

    #[test]
    fn every_cut_is_an_error() {
        let data = file();
        for end in 0..data.len() {
            assert!(Bmg::parse(&data[..end]).is_err(), "cut at {end}");
        }
    }

    fn archive(member: &[u8]) -> Vec<u8> {
        // One root node, one file node, then the U8 string table.
        let names = b"\0wii_mj2d.bmg\0";
        let mut out = Vec::new();
        for word in [
            0x55aa382du32,
            32,
            24 + names.len() as u32,
            96,
            0,
            0,
            0,
            0,
            0x01000000,
            0,
            2,
            1,
            96,
            member.len() as u32,
        ] {
            out.extend(word.to_be_bytes());
        }
        out.extend(names);
        out.resize(96, 0);
        out.extend(member);
        out
    }

    #[test]
    fn localized_lookup_keeps_surrogates_and_control_payloads() {
        let mut bytes = file();
        let start = HEADER_SIZE + 24 + 8 + 2;
        bytes[start..start + 4].copy_from_slice(&[0xd8, 0x3c, 0xdf, 0x1f]);
        let catalog = Catalog::from_archive(archive(&bytes)).unwrap();
        let msg = catalog.get(2, 7).unwrap();
        assert_eq!(catalog.by_id(0x207), Some(msg));
        assert!(catalog.get(1, 0x107).is_none());
        assert!(catalog.by_id(0x208).is_none());
        let output = msg
            .format_with(|group, id, data, out| {
                assert_eq!((group, id), (1, 5));
                assert_eq!(data, &[0, 0]);
                assert_eq!(out.as_str(), "\u{1f31f}");
                out.push_str("42");
                Ok(())
            })
            .unwrap();
        assert_eq!(output, "\u{1f31f}42!");
        assert!(msg
            .format_with(|_, _, _, _| Err(Error("tag".into())))
            .is_err());
    }

    #[test]
    fn rejects_ambiguous_tables_and_malformed_text() {
        let mut bmg = Bmg::parse(&file()).unwrap();
        bmg.messages.push(bmg.messages[0].clone());
        assert!(Catalog::index(bmg).is_err());
        let mut duplicate = file();
        duplicate[15] = 4;
        duplicate.extend(section(b"DAT1", &[0, 0]));
        assert!(Catalog::parse(&duplicate).is_err());
        let start = HEADER_SIZE + 24 + 8 + 2;
        for (pos, value) in [
            (HEADER_SIZE + TABLE + 3, 3),
            (start, 0xd8),
            (start + 6, 5),
            (start + 6, 7),
            (start + 6, 250),
        ] {
            let mut bad = file();
            bad[pos] = value;
            assert!(Catalog::parse(&bad).is_err(), "at {pos}, value {value}");
        }
        let mut missing = archive(&file());
        missing[57] = b'x';
        assert!(Catalog::from_archive(missing).is_err());
    }

    #[test]
    fn retail_locales_share_keys_but_have_distinct_text_and_controls() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let mut keys = None;
        for (language, tags, chars) in [
            ("EngUS", 223, 6878),
            ("FraUS", 237, 7625),
            ("SpaUS", 223, 7761),
        ] {
            let path = root.join(format!("US/{language}/Message/Message.arc"));
            let table = Catalog::from_archive(std::fs::read(path).unwrap()).unwrap();
            assert_eq!(table.messages().len(), 495);
            let mut counts = (0, 0);
            let mut ids = Vec::new();
            for m in table.messages() {
                assert_eq!(table.get(m.group, m.index), Some(m));
                assert_eq!(table.by_id(m.id), Some(m));
                ids.push(m.id);
                let text = m
                    .format_with(|_, _, _, _| {
                        counts.0 += 1;
                        Ok(())
                    })
                    .unwrap();
                counts.1 += text.chars().count();
            }
            assert_eq!(counts, (tags, chars));
            assert_eq!(
                keys.get_or_insert_with(|| ids.clone()).as_slice(),
                ids.as_slice()
            );
        }
    }
}
