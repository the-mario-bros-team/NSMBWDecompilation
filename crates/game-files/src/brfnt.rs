//! Fonts (`*.brfnt`, `RFNT`): metrics, glyph sheets, widths and the map from
//! UTF-16 codes to glyphs.
//!
//! Layouts and lookup rules follow ogws, `include/nw4r/ut/ut_{ResFontBase,
//! binaryFileFormat}.h` and `src/nw4r/ut/ut_ResFontBase.cpp`
//! (github.com/kiwi515/ogws, CC0-1.0); no code is copied. Sheets are GX
//! textures, for `gx::texture::decode`.

use std::collections::BTreeMap;

use crate::brsar::Bytes;
use crate::Error;

/// Longest chain of width or map blocks accepted.
const CHAIN_LIMIT: usize = 4096;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Widths {
    /// Space before the glyph's ink.
    pub left: i8,
    pub glyph: u8,
    /// How far the pen moves.
    pub advance: i8,
}

#[derive(Clone, Debug)]
pub struct Font<'a> {
    pub line_feed: i8,
    /// The glyph used for a character the font lacks.
    pub alternate_glyph: u16,
    pub default_widths: Widths,
    /// 0: UTF-8, 1: UTF-16, 2: Shift-JIS, 3: CP1252.
    pub encoding: u8,
    pub height: u8,
    pub width: u8,
    pub ascent: u8,
    pub cell_width: u8,
    pub cell_height: u8,
    pub baseline: i8,
    pub max_char_width: u8,
    /// GX texture format of the sheets.
    pub sheet_format: u16,
    pub sheet_width: u16,
    pub sheet_height: u16,
    pub cells_per_row: u16,
    pub rows_per_sheet: u16,
    pub sheets: Vec<&'a [u8]>,
    /// Width blocks: first glyph index and one record per glyph.
    widths: Vec<(u16, Vec<Widths>)>,
    /// Character code to glyph index.
    pub map: BTreeMap<u16, u16>,
}

fn widths(b: Bytes, at: usize) -> Result<Widths, Error> {
    Ok(Widths { left: b.u8(at)? as i8, glyph: b.u8(at + 1)?, advance: b.u8(at + 2)? as i8 })
}

/// Follows a chain of blocks from the offset of a block body; `next` is where
/// in each body the next one's offset is.
fn chain(b: Bytes, mut at: usize, next: usize) -> Result<Vec<usize>, Error> {
    let mut out = Vec::new();
    while at != 0 {
        if out.len() == CHAIN_LIMIT {
            return Err(Error("font block chain does not end".into()));
        }
        out.push(at);
        at = b.at(at + next)?;
    }
    Ok(out)
}

impl<'a> Font<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, Error> {
        let b = Bytes(data);
        if b.slice(0, 4)? != b"RFNT" || b.u16(4)? != 0xfeff {
            return Err(Error("not a font".into()));
        }
        let finf = usize::from(b.u16(0xc)?);
        if b.slice(finf, 4)? != b"FINF" {
            return Err(Error("no FINF block".into()));
        }
        let f = finf + 8;
        let t = b.at(f + 8)?;
        let count = usize::from(b.u16(t + 8)?);
        let size = b.at(t + 4)?;
        let image = b.at(t + 0x14)?;
        let sheets = (0..count)
            .map(|i| b.slice(image.saturating_add(i.saturating_mul(size)), size))
            .collect::<Result<Vec<_>, _>>()?;

        let widths_list = chain(b, b.at(f + 0xc)?, 4)?
            .into_iter()
            .map(|w| {
                let (first, last) = (b.u16(w)?, b.u16(w + 2)?);
                let n = (usize::from(last) + 1).saturating_sub(usize::from(first));
                Ok((first, (0..n).map(|i| widths(b, w + 8 + 3 * i)).collect::<Result<_, _>>()?))
            })
            .collect::<Result<Vec<_>, Error>>()?;

        // The game asks the first block whose range holds the code, so a
        // later block never overrides an earlier one, even for a gap.
        let mut map = BTreeMap::new();
        let mut covered = vec![false; 0x1_0000];
        for m in chain(b, b.at(f + 0x10)?, 8)? {
            let (begin, end, method) = (b.u16(m)?, b.u16(m + 2)?, b.u16(m + 4)?);
            let info = m + 0xc;
            let mut add = |code: u16, index: u16| {
                if !covered[usize::from(code)] && index != 0xffff {
                    map.entry(code).or_insert(index);
                }
            };
            match method {
                0 => {
                    let first = b.u16(info)?;
                    (begin..=end).for_each(|c| add(c, first.wrapping_add(c - begin)));
                }
                1 => {
                    for c in begin..=end {
                        add(c, b.u16(info + 2 * usize::from(c - begin))?);
                    }
                }
                2 => {
                    for i in 0..usize::from(b.u16(info)?) {
                        let (code, index) = (b.u16(info + 2 + 4 * i)?, b.u16(info + 4 + 4 * i)?);
                        if (begin..=end).contains(&code) {
                            add(code, index);
                        }
                    }
                }
                other => return Err(Error(format!("character map method {other}"))),
            }
            if begin <= end {
                covered[usize::from(begin)..=usize::from(end)].fill(true);
            }
        }

        Ok(Self {
            line_feed: b.u8(f + 1)? as i8,
            alternate_glyph: b.u16(f + 2)?,
            default_widths: widths(b, f + 4)?,
            encoding: b.u8(f + 7)?,
            height: b.u8(f + 0x14)?,
            width: b.u8(f + 0x15)?,
            ascent: b.u8(f + 0x16)?,
            cell_width: b.u8(t)?,
            cell_height: b.u8(t + 1)?,
            baseline: b.u8(t + 2)? as i8,
            max_char_width: b.u8(t + 3)?,
            sheet_format: b.u16(t + 0xa)?,
            cells_per_row: b.u16(t + 0xc)?,
            rows_per_sheet: b.u16(t + 0xe)?,
            sheet_width: b.u16(t + 0x10)?,
            sheet_height: b.u16(t + 0x12)?,
            sheets,
            widths: widths_list,
            map,
        })
    }

    /// The glyph drawn for a UTF-16 code.
    pub fn glyph(&self, code: u16) -> u16 {
        self.map.get(&code).copied().unwrap_or(self.alternate_glyph)
    }

    pub fn widths(&self, glyph: u16) -> Widths {
        let found = self.widths.iter().find_map(|(first, list)| list.get(usize::from(glyph.checked_sub(*first)?)));
        found.copied().unwrap_or(self.default_widths)
    }

    /// How many glyph cells the sheets have.
    pub fn cells(&self) -> usize {
        self.sheets.len() * usize::from(self.cells_per_row) * usize::from(self.rows_per_sheet)
    }

    /// Where a glyph's cell is: its sheet, and the left and top texel. Cells
    /// are a texel apart, and the first starts at (1, 1) (`GetGlyphFromIndex`,
    /// 0x8022C1F0).
    pub fn cell(&self, glyph: u16) -> Option<(usize, u32, u32)> {
        let index = usize::from(glyph);
        if index >= self.cells() {
            return None;
        }
        let row = usize::from(self.cells_per_row);
        let per_sheet = row * usize::from(self.rows_per_sheet);
        let cell = index % per_sheet;
        let x = (cell % row) as u32 * (u32::from(self.cell_width) + 1) + 1;
        let y = (cell / row) as u32 * (u32::from(self.cell_height) + 1) + 1;
        Some((index / per_sheet, x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font() -> Vec<u8> {
        let mut d = b"RFNT\xfe\xff\x01\x04".to_vec();
        d.resize(0x10, 0);
        d[0xc..0xe].copy_from_slice(&0x10u16.to_be_bytes());
        d.extend(b"FINF\0\0\0\x20");
        // FINF body at 0x18: line feed 20, alternate glyph 1.
        d.extend([1, 20, 0, 1, 0, 8, 8, 1]);
        for offset in [0x38u32, 0x58, 0x68] {
            d.extend(offset.to_be_bytes());
        }
        d.extend([10, 9, 8, 0]);
        d.extend(b"TGLP\0\0\0\x20");
        // TGLP body at 0x38: 4x6 cells, one 8-byte sheet of 2 x 2 at 0x50.
        d.extend([4, 6, 5, 4]);
        d.extend(8u32.to_be_bytes());
        for v in [1u16, 0, 2, 2, 16, 16] {
            d.extend(v.to_be_bytes());
        }
        d.extend(0x50u32.to_be_bytes());
        d.extend([0xaa; 8]);
        // CWDH body at 0x58: glyphs 0..=1.
        d.extend([0, 0, 0, 1, 0, 0, 0, 0, 1, 4, 5, 0xff, 3, 6, 0, 0]);
        // CMAP bodies: a table at 0x68 with a gap, then a scan at 0x7c.
        for v in [65u16, 67, 1, 0, 0, 0x7c, 0, 0xffff, 1, 0] {
            d.extend(v.to_be_bytes());
        }
        for v in [0u16, 0xffff, 2, 0, 0, 0, 2, 66, 3, 90, 2] {
            d.extend(v.to_be_bytes());
        }
        d
    }

    #[test]
    fn metrics_map_widths_and_cells() {
        let data = font();
        let f = Font::parse(&data).unwrap();
        assert_eq!((f.line_feed, f.height, f.width, f.ascent, f.baseline), (20, 10, 9, 8, 5));
        assert_eq!(f.sheets, [&[0xaa; 8][..]]);
        // 66 is a gap in the first block that covers it, so the later block
        // does not supply it; 90 is only in the later one.
        assert_eq!(f.map, BTreeMap::from([(65, 0), (67, 1), (90, 2)]));
        assert_eq!(f.glyph(66), 1);
        assert_eq!(f.widths(1), Widths { left: -1, glyph: 3, advance: 6 });
        assert_eq!(f.widths(3), f.default_widths);
        assert_eq!(f.cell(3), Some((0, 6, 8)));
        assert_eq!(f.cell(4), None);
    }

    #[test]
    fn damaged_fonts_are_refused() {
        let data = font();
        for end in 0..data.len() {
            assert!(Font::parse(&data[..end]).is_err(), "{end}");
        }
        let mut looped = data.clone();
        looped[0x68 + 8..0x68 + 12].copy_from_slice(&0x68u32.to_be_bytes());
        assert!(Font::parse(&looped).is_err());
    }
}
