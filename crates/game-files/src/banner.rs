//! Disc opening.bnr: IMET, the outer U8, and three IMD5 envelopes.
//! Lengths are checked. The stored MD5 digests are not authenticated here.

use crate::{archive_files, array, be16, be32, brsar::Bytes, Error};

#[derive(Debug)]
pub struct Banner {
    /// In Wii language order. An unused slot is an empty string.
    pub titles: [String; 10],
    pub icon: Vec<(String, Vec<u8>)>,
    pub banner: Vec<(String, Vec<u8>)>,
    pub sound: Sound,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Sound {
    pub sample_rate: u16,
    pub samples: u32,
    pub loop_start: Option<u32>,
    /// Byte offsets from the start of the BNS DATA payload.
    pub channels: Vec<Channel>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Channel {
    pub offset: u32,
    pub coefficients: [i16; 16],
}

fn section<'a>(file: Bytes<'a>, at: usize, magic: &[u8; 4]) -> Result<Bytes<'a>, Error> {
    let b = file.slice(file.at(at)?, file.at(at + 4)?)?;
    if b.len() < 8 || &b[..4] != magic || be32(b, 4) as usize != b.len() {
        return Err(Error("invalid BNS block".into()));
    }
    Ok(Bytes(&b[8..]))
}

/// Read the two-section DSP ADPCM BNS used in the opening banner.
pub fn sound(data: &[u8]) -> Result<Sound, Error> {
    let file = Bytes(data);
    if file.slice(0, 8)? != b"BNS \xfe\xff\x01\x00"
        || file.at(8)? != data.len()
        || file.u16(12)? != 32
        || file.u16(14)? != 2
    {
        return Err(Error("invalid BNS header".into()));
    }
    let info = section(file, 16, b"INFO")?;
    let audio = section(file, 24, b"DATA")?;
    let count = info.u8(2)?;
    let sample_rate = info.u16(4)?;
    let samples = info.u32(12)?;
    let loop_start = (info.u8(1)? != 0).then_some(info.u32(8)?);
    if info.u8(0)? != 0
        || !(1..=2).contains(&count)
        || sample_rate == 0
        || samples == 0
        || loop_start.is_some_and(|start| start >= samples)
    {
        return Err(Error("invalid BNS stream parameters".into()));
    }
    let pointers = info.slice(info.at(16)?, 4 * usize::from(count))?;
    let mut channels = Vec::new();
    for ptr in pointers.as_chunks::<4>().0 {
        let entry = Bytes(info.slice(be32(ptr, 0) as usize, 12)?);
        let offset = entry.u32(0)?;
        audio.slice(offset as usize, (samples.div_ceil(14) * 8) as usize)?;
        let coefs = info.slice(entry.at(4)?, 48)?;
        channels.push(Channel {
            offset,
            coefficients: std::array::from_fn(|i| be16(coefs, i * 2) as i16),
        });
    }
    Ok(Sound {
        sample_rate,
        samples,
        loop_start,
        channels,
    })
}

fn envelope(data: &[u8]) -> Result<&[u8], Error> {
    if data.len() < 32 || &data[..4] != b"IMD5" || be32(data, 4) as usize != data.len() - 32 {
        return Err(Error("invalid IMD5 envelope".into()));
    }
    Ok(&data[32..])
}

fn titles(header: &[u8]) -> Result<[String; 10], Error> {
    let mut titles = std::array::from_fn(|_| String::new());
    for (i, title) in titles.iter_mut().enumerate() {
        let raw = Bytes(header).slice(0x5c + i * 84, 84)?;
        let units = raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|s| be16(s, 0))
            .take_while(|&c| c != 0);
        *title = char::decode_utf16(units)
            .collect::<Result<_, _>>()
            .map_err(|_| Error(format!("invalid UTF-16 in IMET language {i}")))?;
    }
    Ok(titles)
}

pub fn parse(data: &[u8]) -> Result<Banner, Error> {
    if data.len() < 0x600 || &data[0x40..0x44] != b"IMET" || be32(data, 0x44) != 0x600 {
        return Err(Error("invalid disc IMET header".into()));
    }
    let files = archive_files(data[0x600..].to_vec())?;
    let member = |name: &str| {
        let mut matches = files
            .iter()
            .filter(|(p, _)| p.trim_start_matches("./") == name);
        let (_, bytes) = matches
            .next()
            .ok_or_else(|| Error(format!("missing {name}")))?;
        if matches.next().is_some() {
            return Err(Error(format!("duplicate {name}")));
        }
        envelope(bytes)
    };
    let artwork = |name: &str, at| {
        let compressed = member(name)?
            .strip_prefix(b"LZ77")
            .ok_or_else(|| Error(format!("{name}: missing LZ77 tag")))?;
        if compressed.len() < 4
            || compressed[0] != 0x10
            || u32::from_le_bytes(array(compressed, 0)) >> 8 != be32(data, at)
        {
            return Err(Error(format!("{name}: inconsistent expanded length")));
        }
        archive_files(compressed.to_vec())
    };
    let bns = member("meta/sound.bin")?;
    if bns.len() != be32(data, 0x54) as usize {
        return Err(Error("IMET sound length mismatch".into()));
    }
    Ok(Banner {
        titles: titles(data)?,
        icon: artwork("meta/icon.bin", 0x4c)?,
        banner: artwork("meta/banner.bin", 0x50)?,
        sound: sound(bns)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_envelopes_are_bounded() {
        let mut b = vec![0; 0x600];
        b[0x5c..0x60].copy_from_slice(&[0, 65, 0, 66]);
        assert_eq!(titles(&b).unwrap()[0], "AB");
        b[0x5c] = 0xd8;
        assert!(titles(&b).is_err());
        assert!(parse(&b).is_err());
        let mut file = vec![0; 35];
        file[..4].copy_from_slice(b"IMD5");
        file[7] = 3;
        assert_eq!(envelope(&file).unwrap(), &[0; 3]);
        assert!(envelope(&file[..34]).is_err());
    }

    #[test]
    fn channel_references_are_relative_to_info_payload() {
        let mut b = vec![0; 144];
        b[..8].copy_from_slice(b"BNS \xfe\xff\x01\x00");
        b[12..16].copy_from_slice(&[0, 32, 0, 2]);
        for (at, n) in [
            (8, 144u32),
            (16, 32),
            (20, 96),
            (24, 128),
            (28, 16),
            (36, 96),
            (52, 14),
            (56, 24),
            (64, 28),
            (72, 40),
            (132, 16),
        ] {
            b[at..at + 4].copy_from_slice(&n.to_be_bytes());
        }
        b[32..36].copy_from_slice(b"INFO");
        b[42] = 1;
        b[44..46].copy_from_slice(&32000u16.to_be_bytes());
        b[80..82].copy_from_slice(&(-20i16).to_be_bytes());
        b[128..132].copy_from_slice(b"DATA");
        let s = sound(&b).unwrap();
        assert_eq!(s.channels[0].coefficients[0], -20);
        assert_eq!(s.samples, 14);
        for cut in 0..b.len() {
            assert!(sound(&b[..cut]).is_err());
        }
        b[71] = 1;
        assert!(sound(&b).is_err());
        b[71] = 0;
        b[72] = 255;
        assert!(sound(&b).is_err());
    }

    #[test]
    fn retail_banner() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let b = parse(&std::fs::read(root.join("opening.bnr")).unwrap()).unwrap();
        assert_eq!((b.icon.len(), b.banner.len()), (6, 45));
        assert_eq!((b.sound.sample_rate, b.sound.channels.len()), (32000, 2));
        for (name, data) in b.icon.iter().chain(&b.banner) {
            match name.rsplit('.').next().unwrap() {
                "brlan" => {
                    crate::brlan::parse(data).unwrap();
                }
                "brlyt" => {
                    crate::brlyt::parse(data).unwrap();
                }
                "tpl" => {
                    crate::tpl::parse(data).unwrap();
                }
                _ => panic!("unexpected banner member {name}"),
            }
        }
    }
}
