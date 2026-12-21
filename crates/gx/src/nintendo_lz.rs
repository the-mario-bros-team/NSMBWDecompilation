//! Nintendo type 0x10 and 0x11 LZ decoding for host asset readers.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidHeader,
    OutputLimit { size: usize, limit: usize },
    AllocationFailed,
    TruncatedToken,
    InvalidBackReference,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHeader => f.write_str("invalid Nintendo LZ header"),
            Self::OutputLimit { size, limit } => {
                write!(f, "decompressed size {size} exceeds the {limit}-byte limit")
            }
            Self::AllocationFailed => f.write_str("could not allocate the decompressed buffer"),
            Self::TruncatedToken => f.write_str("truncated Nintendo LZ token"),
            Self::InvalidBackReference => {
                f.write_str("back-reference before the start of the output")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Expands one stream up to its declared output size. Trailing container
/// padding and any unused bytes in the last back-reference are ignored.
pub fn decode(data: &[u8], limit: usize) -> Result<Vec<u8>, Error> {
    let [kind @ (0x10 | 0x11), lo, mid, hi, packed @ ..] = data else {
        return Err(Error::InvalidHeader);
    };
    let size = u32::from_le_bytes([*lo, *mid, *hi, 0]) as usize;
    let (size, packed) = if size == 0 && *kind == 0x11 {
        let (extended, rest) = packed
            .split_first_chunk::<4>()
            .ok_or(Error::InvalidHeader)?;
        let size = u32::from_le_bytes(*extended) as usize;
        if size == 0 {
            return Err(Error::InvalidHeader);
        }
        (size, rest)
    } else {
        (size, packed)
    };
    if size > limit {
        return Err(Error::OutputLimit { size, limit });
    }

    let mut out = Vec::new();
    out.try_reserve_exact(size)
        .map_err(|_| Error::AllocationFailed)?;
    let mut input = packed.iter().copied();
    let mut next = || input.next().ok_or(Error::TruncatedToken);
    while out.len() < size {
        let flags = next()?;
        for bit in (0..8).rev() {
            if out.len() == size {
                break;
            }
            if flags & (1 << bit) == 0 {
                out.push(next()?);
                continue;
            }

            let first = usize::from(next()?);
            let high = first >> 4;
            let low = first & 0xf;
            let (len, distance_high) = match (*kind, high) {
                (0x10, _) => (high + 3, low),
                (0x11, 0) => {
                    let second = usize::from(next()?);
                    ((low << 4 | second >> 4) + 0x11, second & 0xf)
                }
                (0x11, 1) => {
                    let second = usize::from(next()?);
                    let third = usize::from(next()?);
                    ((low << 12 | second << 4 | third >> 4) + 0x111, third & 0xf)
                }
                _ => (high + 1, low),
            };
            let distance = (distance_high << 8 | usize::from(next()?)) + 1;
            if distance > out.len() {
                return Err(Error::InvalidBackReference);
            }
            for _ in 0..len.min(size - out.len()) {
                out.push(out[out.len() - distance]);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinct_token_sizes_and_overlapping_copies() {
        let lz10 = [0x10, 9, 0, 0, 0x10, b'a', b'b', b'c', 0x30, 2];
        assert_eq!(decode(&lz10, 9).unwrap(), b"abcabcabc");

        let compact = [0x11, 5, 0, 0, 0x40, b'a', 0x30, 0];
        let medium = [0x11, 18, 0, 0, 0x40, b'a', 0, 0, 0];
        let extended = [0x11, 0, 0, 0, 0x12, 1, 0, 0, 0x40, b'a', 0x10, 0, 0, 0];
        assert_eq!(decode(&compact, 5).unwrap(), vec![b'a'; 5]);
        assert_eq!(decode(&medium, 18).unwrap(), vec![b'a'; 18]);
        assert_eq!(decode(&extended, 274).unwrap(), vec![b'a'; 274]);
        for cut in 0..extended.len() {
            assert!(decode(&extended[..cut], 274).is_err());
        }
    }

    #[test]
    fn bounds_growth_and_rejects_invalid_distances() {
        let oversized = [0x11, 0, 0, 0, 0xff, 0xff, 0xff, 0xff];
        assert_eq!(
            decode(&oversized, 100),
            Err(Error::OutputLimit {
                size: u32::MAX as usize,
                limit: 100,
            })
        );
        let bad_distance = [0x10, 3, 0, 0, 0x80, 0, 0];
        assert_eq!(decode(&bad_distance, 3), Err(Error::InvalidBackReference));
        let clipped = [0x11, 2, 0, 0, 0x40, b'a', 0xf0, 0, 0xff];
        assert_eq!(decode(&clipped, 2).unwrap(), b"aa");
    }
}
