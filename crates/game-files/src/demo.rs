//! `moviedata/demodata*.bin` and `moviesound/demosound*.bin` in
//! `MovieDemo/*.arc`: 500 records of nine words.
//!
//! The record size is read off the files (the sound files repeat every nine
//! words); no code in `src/` was found that loads them, so every word is
//! unexplained.

use crate::{be32, Error};

pub const RECORDS: usize = 500;
const WORDS: usize = 9;

/// Word `i` is the one at offset `4 * i`.
pub type Record = [u32; WORDS];

pub fn parse(data: &[u8]) -> Result<Vec<Record>, Error> {
    if data.len() != RECORDS * WORDS * 4 {
        return Err(Error(format!("demo table of {} bytes", data.len())));
    }
    Ok(data
        .as_chunks::<{ WORDS * 4 }>()
        .0
        .iter()
        .map(|r| std::array::from_fn(|i| be32(r, i * 4)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_of_nine_words() {
        let mut data = vec![0; RECORDS * WORDS * 4];
        data[36 + 8 + 3] = 7;
        assert_eq!(parse(&data).unwrap()[1][2], 7);
        assert!(parse(&data[1..]).is_err());
    }
}
