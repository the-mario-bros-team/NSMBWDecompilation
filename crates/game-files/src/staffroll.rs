//! The staff roll, `<region>/<language>/staffroll/staffroll.bin` (the paths
//! are strings of `d_basesNP`): a line count, then the lines. A blank line is
//! the single word of all ones; any other is a word, a glyph count and that
//! many glyph words.
//!
//! The layout is read off the files: no code in `src/` was found that loads
//! them.

use crate::{be32, Error};

const BLANK: u32 = 0xffff_ffff;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub unk_0: u32,
    pub glyphs: Vec<u32>,
}

impl Line {
    /// The text: bits 4 to 15 of a glyph are the character code less 0x20.
    /// The other bits are unexplained and left out.
    pub fn text(&self) -> String {
        self.glyphs
            .iter()
            .map(|g| char::from_u32((g >> 4 & 0xfff) + 0x20).unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect()
    }
}

/// The lines in order; `None` is a blank one.
pub fn parse(data: &[u8]) -> Result<Vec<Option<Line>>, Error> {
    if !data.len().is_multiple_of(4) || data.is_empty() {
        return Err(Error(format!("staff roll of {} bytes", data.len())));
    }
    let mut words = data.as_chunks::<4>().0.iter().map(|w| be32(w, 0));
    let count = words.next().unwrap_or(0);
    let cut = || Error("staff roll is cut short".into());
    let mut lines = Vec::new();
    for _ in 0..count {
        let first = words.next().ok_or_else(cut)?;
        if first == BLANK {
            lines.push(None);
            continue;
        }
        let glyphs = words.next().ok_or_else(cut)? as usize;
        if glyphs > words.len() {
            return Err(cut());
        }
        lines.push(Some(Line {
            unk_0: first,
            glyphs: words.by_ref().take(glyphs).collect(),
        }));
    }
    if words.next().is_some() {
        return Err(Error("staff roll has words after its last line".into()));
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_and_blanks() {
        let words = [2u32, BLANK, 9, 2, 0x1000_0210, 0x431];
        let data: Vec<u8> = words.iter().flat_map(|w| w.to_be_bytes()).collect();
        let lines = parse(&data).unwrap();
        assert_eq!(lines[0], None);
        let line = lines[1].as_ref().unwrap();
        assert_eq!((line.unk_0, line.text().as_str()), (9, "Ac"));
        for end in 0..data.len() {
            assert!(parse(&data[..end]).is_err(), "cut at {end}");
        }
        assert!(parse(&[&data[..], &[0; 4]].concat()).is_err());
    }
}
