//! Particle texture projects (`Effect/*.breft`, magic `REFT`, version 11): a
//! table of named GX textures that the emitters of a `.breff` refer to.
//!
//! The containers and the header fields follow this repository's loading code
//! (`nw4r_ef_breft_relocate` in `src/render/gx_band.rs`, `Nw4rEfTextureData` in
//! `src/game/layouts.rs`). The name table's layout also matches the public
//! format notes in BrawlLib (`SSBB/Types/REFT.cs`,
//! <https://github.com/soopercool101/BrawlCrate>, LGPL-3.0; older version, no
//! code copied).

use crate::breff::{bytes, project, Entry};
use crate::{be16, be32, Error};

/// Bytes before the image. The words at 0x00, 0x1C and 0x20 are pointers the
/// game fills in.
const HEADER: usize = 0x40;

#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
    pub name: String,
    pub width: u16,
    pub height: u16,
    /// GX texture format.
    pub format: u8,
    /// Palette format and entry count, for the indexed formats.
    pub palette_format: u8,
    pub palette_entries: u16,
    /// Number of mipmap levels after the first.
    pub mipmaps: u8,
    pub min_filter: u8,
    pub mag_filter: u8,
    pub lod_bias: f32,
    pub image: Vec<u8>,
    pub palette: Vec<u8>,
}

impl Texture {
    fn parse(entry: &Entry) -> Result<Self, Error> {
        let head = bytes(entry.file, entry.at, HEADER)?;
        let image_size = be32(head, 8) as usize;
        let palette_size = be32(head, 0x10) as usize;
        // The table's size is the image and the palette, without the header.
        if image_size.checked_add(palette_size) != Some(entry.size) {
            return Err(Error(format!(
                "{image_size} + {palette_size} bytes in an entry of {}",
                entry.size
            )));
        }
        let data = bytes(entry.file, entry.at + HEADER, entry.size)?;
        let (image, palette) = data.split_at(image_size);
        Ok(Self {
            name: entry.name.clone(),
            width: be16(head, 4),
            height: be16(head, 6),
            format: head[0x0C],
            palette_format: head[0x0D],
            palette_entries: be16(head, 0x0E),
            mipmaps: head[0x14],
            min_filter: head[0x15],
            mag_filter: head[0x16],
            lod_bias: f32::from_bits(be32(head, 0x18)),
            image: image.to_vec(),
            palette: palette.to_vec(),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Breft {
    pub name: String,
    pub textures: Vec<Texture>,
}

impl Breft {
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let (name, entries) = project(data, b"REFT")?;
        let textures = entries
            .iter()
            .map(|e| Texture::parse(e).map_err(|err| Error(format!("texture {}: {err}", e.name))))
            .collect::<Result<_, _>>()?;
        Ok(Self { name, textures })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breff::tests::file;

    #[test]
    fn reads_a_texture() {
        let mut t = vec![0u8; HEADER];
        t[4..8].copy_from_slice(&[0, 8, 0, 4]);
        t[8..12].copy_from_slice(&32u32.to_be_bytes());
        t[0x0C] = 9;
        t[0x0E..0x10].copy_from_slice(&2u16.to_be_bytes());
        t[0x10..0x14].copy_from_slice(&4u32.to_be_bytes());
        t.extend([7u8; 32]);
        t.extend([1, 2, 3, 4]);
        let breft = Breft::parse(&file(b"REFT", &[("dot", 36, t.clone())])).unwrap();
        let got = &breft.textures[0];
        assert_eq!(
            (got.name.as_str(), got.width, got.height, got.format),
            ("dot", 8, 4, 9)
        );
        assert_eq!(
            (got.image.len(), got.palette.as_slice()),
            (32, &[1u8, 2, 3, 4][..])
        );
        assert!(Breft::parse(&file(b"REFT", &[("dot", 35, t)])).is_err());
    }
}
