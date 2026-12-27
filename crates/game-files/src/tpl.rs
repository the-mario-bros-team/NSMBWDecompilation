//! `.tpl` texture palette files: a list of GX images, each with its sampler
//! settings and, for the indexed formats, a palette. All offsets are from the
//! start of the file.
//!
//! The magic, the two-offset table entry and the guard bytes follow `tpl_bind`
//! (`0x802281D0`, `src/runtime/bt.rs`). The image header's field names follow
//! the GX calls `detail_init_gx_tex_obj_from_tpl` (`src/ui/lyt.rs`) makes with
//! them.

use crate::{be16, be32, Error};

const MAGIC: u32 = 0x0020_af30;
const IMAGE_HEADER_SIZE: usize = 0x24;
const PALETTE_HEADER_SIZE: usize = 0x0c;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    /// 0 IA8, 1 RGB565, 2 RGB5A3.
    pub format: u32,
    /// The entries, two bytes each.
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub width: u16,
    pub height: u16,
    /// A GX texture format, as `gx::texture` numbers them.
    pub format: u32,
    pub wrap_s: u32,
    pub wrap_t: u32,
    pub min_filter: u32,
    pub mag_filter: u32,
    pub lod_bias: f32,
    pub edge_lod: u8,
    pub min_lod: u8,
    pub max_lod: u8,
    /// The mip levels, largest first, `max_lod + 1` of them.
    pub levels: Vec<Vec<u8>>,
    pub palette: Option<Palette>,
}

impl Image {
    pub fn level_dimensions(&self, level: usize) -> (usize, usize) {
        (
            (usize::from(self.width) >> level).max(1),
            (usize::from(self.height) >> level).max(1),
        )
    }

    /// One mip level as RGBA8, rows top down; `None` past the last level.
    pub fn rgba(&self, level: usize) -> Option<Vec<u8>> {
        let data = self.levels.get(level)?;
        let (width, height) = self.level_dimensions(level);
        let (palette, palette_format) = self
            .palette
            .as_ref()
            .map_or((&[][..], 0), |p| (&p.data[..], p.format));
        Some(gx::texture::decode(
            self.format,
            width,
            height,
            data,
            palette,
            palette_format,
        ))
    }
}

fn bad(what: impl std::fmt::Display) -> Error {
    Error(format!("tpl: {what}"))
}

fn slice(file: &[u8], at: usize, len: usize) -> Result<&[u8], Error> {
    at.checked_add(len)
        .and_then(|end| file.get(at..end))
        .ok_or_else(|| bad(format_args!("{len} bytes at {at:#x} run past the end")))
}

/// Every image of a `.tpl` file, in table order.
pub fn parse(file: &[u8]) -> Result<Vec<Image>, Error> {
    let head = slice(file, 0, 12)?;
    if be32(head, 0) != MAGIC {
        return Err(bad("wrong magic"));
    }
    let count = be32(head, 4) as usize;
    let size = count.checked_mul(8).ok_or_else(|| bad("too many images"))?;
    let table = slice(file, be32(head, 8) as usize, size)?;
    table
        .as_chunks::<8>()
        .0
        .iter()
        .map(|entry| image(file, be32(entry, 0) as usize, be32(entry, 4) as usize))
        .collect()
}

fn image(file: &[u8], at: usize, palette_at: usize) -> Result<Image, Error> {
    let header = slice(file, at, IMAGE_HEADER_SIZE)?;
    let (height, width) = (be16(header, 0), be16(header, 2));
    let format = be32(header, 4);
    use gx::texture::*;
    if ![I4, I8, IA4, IA8, RGB565, RGB5A3, RGBA8, C4, C8, C14X2, CMPR].contains(&format) {
        return Err(bad(format_args!("unknown texture format {format}")));
    }
    if !(1..=1024).contains(&width) || !(1..=1024).contains(&height) {
        return Err(bad(format_args!("image of {width}x{height}")));
    }
    let max_lod = header[0x22];
    if u32::from(max_lod) > width.max(height).ilog2() {
        return Err(bad(format_args!(
            "{max_lod} mip levels for {width}x{height}"
        )));
    }
    let mut data_at = be32(header, 8) as usize;
    let mut levels = Vec::new();
    for level in 0..=max_lod {
        let w = usize::from(width >> level).max(1);
        let h = usize::from(height >> level).max(1);
        let size = level_size(format, w, h);
        levels.push(slice(file, data_at, size)?.to_vec());
        data_at += size;
    }
    let palette = if is_paletted(format) {
        if palette_at == 0 {
            return Err(bad("indexed image without a palette"));
        }
        let header = slice(file, palette_at, PALETTE_HEADER_SIZE)?;
        let format = be32(header, 4);
        if format > 2 {
            return Err(bad(format_args!("unknown palette format {format}")));
        }
        let data = slice(
            file,
            be32(header, 8) as usize,
            usize::from(be16(header, 0)) * 2,
        )?;
        Some(Palette {
            format,
            data: data.to_vec(),
        })
    } else {
        None
    };
    Ok(Image {
        width,
        height,
        format,
        wrap_s: be32(header, 0x0c),
        wrap_t: be32(header, 0x10),
        min_filter: be32(header, 0x14),
        mag_filter: be32(header, 0x18),
        lod_bias: f32::from_bits(be32(header, 0x1c)),
        edge_lod: header[0x20],
        min_lod: header[0x21],
        max_lod,
        levels,
        palette,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One 8x8 C4 image with a second mip level and a two-colour palette.
    fn file() -> Vec<u8> {
        let mut file = Vec::new();
        for word in [MAGIC, 1, 12, 20, 56] {
            file.extend(word.to_be_bytes());
        }
        file.extend([0, 8, 0, 8]); // height, width
        for word in [gx::texture::C4, 72, 1, 2, 5, 1, 0] {
            file.extend(word.to_be_bytes());
        }
        file.extend([0, 0, 1, 0]); // LODs, unpacked
        file.extend([0, 2, 0, 0]); // palette: two entries
        for word in [2u32, 136] {
            file.extend(word.to_be_bytes());
        }
        file.extend([0; 4]);
        file.resize(72, 0);
        file.extend([0x11; 32]); // level 0: entry 1
        file.extend([0x00; 32]); // level 1: entry 0
        file.extend([0x80, 0x00, 0xff, 0xff]); // black, white
        file
    }

    #[test]
    fn mips_and_palette() {
        let file = file();
        let [image] = &parse(&file).unwrap()[..] else {
            panic!()
        };
        assert_eq!(
            (
                image.wrap_s,
                image.wrap_t,
                image.min_filter,
                image.mag_filter
            ),
            (1, 2, 5, 1)
        );
        assert_eq!((image.max_lod, image.levels.len()), (1, 2));
        assert_eq!(image.rgba(0).unwrap(), [255; 8 * 8 * 4]);
        assert_eq!(image.rgba(1).unwrap(), [0, 0, 0, 255].repeat(16));
        assert_eq!(image.rgba(2), None);
        for end in 0..file.len() {
            assert!(parse(&file[..end]).is_err(), "cut at {end}");
        }
    }

    #[test]
    #[ignore = "needs an extracted game in NSMBW_EXTRACT"]
    fn every_tpl_of_the_game_reads() {
        fn visit(name: String, data: Vec<u8>, seen: &mut [usize; 3]) {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".tpl") {
                let images = parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
                assert!(!images.is_empty(), "{name}");
                seen[0] += 1;
                for image in images {
                    seen[1] += 1;
                    seen[2] += image.levels.len() - 1;
                    for level in 0..image.levels.len() {
                        let (w, h) = image.level_dimensions(level);
                        assert_eq!(image.rgba(level).unwrap().len(), w * h * 4, "{name}");
                    }
                    assert!(image.wrap_s <= 2 && image.wrap_t <= 2, "{name}: wrap");
                    assert!(
                        image.min_filter <= 5 && image.mag_filter <= 1,
                        "{name}: filter"
                    );
                }
            } else if lower.ends_with(".arc") {
                for (member, data) in
                    crate::archive_files(data).unwrap_or_else(|e| panic!("{name}: {e}"))
                {
                    visit(format!("{name}:{member}"), data, seen);
                }
            }
        }
        fn walk(folder: &std::path::Path, seen: &mut [usize; 3]) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, seen);
                    continue;
                }
                let name = path.to_string_lossy().into_owned();
                let lower = name.to_ascii_lowercase();
                if lower.ends_with(".tpl") || lower.ends_with(".arc") {
                    visit(name, std::fs::read(&path).unwrap(), seen);
                }
            }
        }
        let root = std::env::var_os("NSMBW_EXTRACT").expect("NSMBW_EXTRACT");
        let mut seen = [0; 3];
        walk(&std::path::Path::new(&root).join("DATA/files"), &mut seen);
        println!(
            "{} tpl files, {} images, {} extra mip levels",
            seen[0], seen[1], seen[2]
        );
        assert!(seen[0] >= 700, "only {} tpl files found", seen[0]);
    }
}
