//! Zero-byte disc records carrying the revision or copy timestamp in the name.
use crate::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker<'a> {
    Revision(u32),
    /// Non-numbered revisions used by custom disc sources.
    Label(&'a str),
    Copy {
        kind: Kind,
        timestamp: Option<Timestamp>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Code,
    Data,
    Last,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timestamp {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

fn timestamp(s: &str) -> Option<Timestamp> {
    if !s.is_ascii() || s.len() != 17 || &s[4..5] != "-" || &s[7..8] != "-" || &s[10..11] != "_" {
        return None;
    }
    let digits = |a: usize| s[a..a + 2].parse::<u8>().ok();
    if !s
        .bytes()
        .enumerate()
        .all(|(i, c)| matches!(i, 4 | 7 | 10) || c.is_ascii_digit())
    {
        return None;
    }
    let year = s[..4].parse::<u16>().ok()?;
    let month = digits(5)?;
    let day = digits(8)?;
    let hour = digits(11)?;
    let minute = digits(13)?;
    let second = digits(15)?;
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        2 => 28 + u8::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    (year > 0 && (1..=days).contains(&day) && hour < 24 && minute < 60 && second < 60).then_some(
        Timestamp {
            year,
            month,
            day,
            hour,
            minute,
            second,
        },
    )
}

pub fn parse<'a>(name: &'a str, data: &[u8]) -> Result<Marker<'a>, Error> {
    let bad = || Error(format!("invalid build marker {name}"));
    if !data.is_empty() {
        return Err(bad());
    }
    if let Some(rev) = name.strip_prefix("REV_INFO_r") {
        if !rev.bytes().all(|c| c.is_ascii_digit()) {
            return Err(bad());
        }
        return Ok(Marker::Revision(rev.parse().map_err(|_| bad())?));
    }
    if let Some(label) = name.strip_prefix("REV_INFO_") {
        if label.is_empty()
            || !label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(bad());
        }
        return Ok(Marker::Label(label));
    }
    let rest = name.strip_prefix("COPYDATE_").ok_or_else(bad)?;
    let (part, stamp) = match rest.split_once('_') {
        Some((part, value)) => (part, Some(timestamp(value).ok_or_else(bad)?)),
        None => (rest, None),
    };
    let kind = match part {
        "CODE" => Kind::Code,
        "DATA" => Kind::Data,
        "LAST" => Kind::Last,
        _ => return Err(bad()),
    };
    Ok(Marker::Copy {
        kind,
        timestamp: stamp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revision_and_copy() {
        assert_eq!(
            parse("REV_INFO_r37675", &[]).unwrap(),
            Marker::Revision(37675)
        );
        assert_eq!(
            parse("COPYDATE_LAST", &[]).unwrap(),
            Marker::Copy {
                kind: Kind::Last,
                timestamp: None
            }
        );
        assert_eq!(
            parse("COPYDATE_DATA_2000-02-29_235959", &[]).unwrap(),
            Marker::Copy {
                kind: Kind::Data,
                timestamp: Some(Timestamp {
                    year: 2000,
                    month: 2,
                    day: 29,
                    hour: 23,
                    minute: 59,
                    second: 59
                })
            }
        );
    }
    #[test]
    fn malformed() {
        for name in [
            "REV_INFO_r",
            "REV_INFO_r+1",
            "REV_INFO_r4294967296",
            "COPYDATE_OTHER",
            "COPYDATE_CODE_1900-02-29_000000",
            "COPYDATE_LAST_2020-04-31_000000",
            "COPYDATE_DATA_2009-10-03_240000",
            "COPYDATE_DATA_2009-10-03_000060",
            "COPYDATE_CODE_2020-01-01_00000",
        ] {
            assert!(parse(name, &[]).is_err());
        }
        assert!(parse("COPYDATE_CODE", &[0]).is_err());
    }
}
