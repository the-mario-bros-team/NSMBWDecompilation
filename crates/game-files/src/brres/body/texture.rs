use super::{bad, be16, be32, slice, word, Error};

#[derive(Debug)]
pub struct Palette<'a> {
    pub format: u32,
    /// Big-endian IA8, RGB565 or RGB5A3 entries.
    pub data: &'a [u8],
}

impl<'a> Palette<'a> {
    pub(super) fn parse(b: &'a [u8]) -> Result<Self, Error> {
        slice(b, 0, 0x20)?;
        let start = word(b, 16)?;
        let format = be32(b, 24);
        let count = be16(b, 28);
        if start < 0x20 || format > 2 || !(1..=16384).contains(&count) {
            return Err(bad());
        }
        Ok(Self {
            format,
            data: slice(b, start, usize::from(count) * 2)?,
        })
    }
}

#[derive(Debug)]
pub struct Level<'a> {
    pub width: usize,
    pub height: usize,
    pub data: &'a [u8],
}

#[derive(Debug)]
pub struct Texture<'a> {
    pub format: u32,
    pub min_lod: f32,
    pub max_lod: f32,
    pub levels: Vec<Level<'a>>,
}

impl<'a> Texture<'a> {
    pub(super) fn parse(b: &'a [u8]) -> Result<Self, Error> {
        use gx::texture::*;
        slice(b, 0, 0x34)?;
        let mut start = word(b, 16)?;
        let width = usize::from(be16(b, 28));
        let height = usize::from(be16(b, 30));
        let format = be32(b, 32);
        let count = be32(b, 36);
        let min_lod = f32::from_bits(be32(b, 40));
        let max_lod = f32::from_bits(be32(b, 44));
        if start < 0x34
            || !(1..=1024).contains(&width)
            || !(1..=1024).contains(&height)
            || ![I4, I8, IA4, IA8, RGB565, RGB5A3, RGBA8, C4, C8, C14X2, CMPR].contains(&format)
            || be32(b, 24) != u32::from(is_paletted(format))
            || count == 0
            || count > width.max(height).ilog2() + 1
            || !(0.0..=max_lod).contains(&min_lod)
            || max_lod > (count - 1) as f32
        {
            return Err(bad());
        }
        let mut levels = Vec::new();
        for level in 0..count {
            let width = (width >> level).max(1);
            let height = (height >> level).max(1);
            let len = level_size(format, width, height);
            levels.push(Level {
                width,
                height,
                data: slice(b, start, len)?,
            });
            start += len;
        }
        Ok(Self {
            format,
            min_lod,
            max_lod,
            levels,
        })
    }

    /// Palette selection belongs to the material. A palette can have a different
    /// resource name from its corresponding indexed texture.
    pub fn rgba(&self, index: usize, palette: Option<&Palette<'_>>) -> Option<Vec<u8>> {
        let level = self.levels.get(index)?;
        let (colors, format) = if gx::texture::is_paletted(self.format) {
            let p = palette?;
            (p.data, p.format)
        } else {
            (&[][..], 0)
        };
        Some(gx::texture::decode(
            self.format,
            level.width,
            level.height,
            level.data,
            colors,
            format,
        ))
    }
}
