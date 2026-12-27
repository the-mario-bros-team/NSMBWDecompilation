//! Exact comparison of recorded headless framebuffer and AX audio captures.

use std::collections::BTreeMap;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::Path;

mod suite;

pub use suite::check_suite;

const STREAMS: [(&str, &str); 3] = [
    ("RAM", "hash at field "),
    ("EFB", "efb hash after field "),
    ("XFB", "xfb hash after field "),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Digest {
    Hash(u64),
    NoXfb,
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hash(hash) => write!(f, "{hash:016x}"),
            Self::NoXfb => f.write_str("none"),
        }
    }
}

struct Capture {
    fields: u64,
    hashes: BTreeMap<u64, [Option<Digest>; 3]>,
    used_native_ax: bool,
}

impl Capture {
    fn parse(text: &str) -> Result<Self, String> {
        let mut hashes = BTreeMap::new();
        let mut fields = None;
        let mut ax = BTreeMap::new();
        for line in text.trim_start_matches('\u{feff}').lines() {
            for (i, (name, prefix)) in STREAMS.iter().enumerate() {
                let Some(rest) = line.strip_prefix(prefix) else {
                    continue;
                };
                let (field, hash) = rest
                    .split_once(": ")
                    .ok_or_else(|| format!("malformed {name} checkpoint"))?;
                let field = field
                    .parse::<u64>()
                    .map_err(|_| format!("invalid {name} field"))?;
                let digest = if i == 2 && hash == "none" {
                    Digest::NoXfb
                } else {
                    let value = u64::from_str_radix(hash, 16)
                        .ok()
                        .filter(|_| hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
                        .ok_or_else(|| format!("invalid {name} digest at field {field}"))?;
                    Digest::Hash(value)
                };
                if hashes.entry(field).or_insert([None; 3])[i]
                    .replace(digest)
                    .is_some()
                {
                    return Err(format!("duplicate {name} checkpoint at field {field}"));
                }
            }
            if let Some(frames) = line.strip_suffix(" game frames, headless") {
                let count = frames
                    .parse::<u64>()
                    .map_err(|_| "invalid headless frame count")?;
                if fields.replace(count).is_some() {
                    return Err("multiple headless completion reports".into());
                }
            }
            if let Some(report) = line.strip_prefix("native AX ") {
                let (route, blocks) = report
                    .split_once(": blocks=")
                    .ok_or("invalid AX block report")?;
                let count = blocks
                    .parse::<u64>()
                    .map_err(|_| "invalid AX block count")?;
                if !matches!(
                    route,
                    "PCM16"
                        | "ADPCM"
                        | "PCM8"
                        | "cubic SRC"
                        | "direct SRC2"
                        | "fixed SRC1"
                        | "polyphase SRC"
                        | "remote SRC"
                ) || ax.insert(route, count).is_some()
                {
                    return Err("invalid or duplicate AX route report".into());
                }
            }
        }
        let fields = fields
            .filter(|n| *n != 0)
            .ok_or("missing completed headless run")?;
        if hashes.len() as u64 > fields || hashes.values().any(|hash| hash.contains(&None)) {
            return Err("RAM, EFB, and XFB must have matching checkpoint fields".into());
        }
        if !hashes
            .values()
            .any(|hash| matches!(hash[2], Some(Digest::Hash(_))))
        {
            return Err("no presented XFB checkpoint".into());
        }
        Ok(Self {
            fields,
            hashes,
            used_native_ax: ax.values().any(|count| *count != 0),
        })
    }

    fn compare(&self, candidate: &Self) -> Result<usize, String> {
        if self.used_native_ax || !candidate.used_native_ax {
            return Err("AX parity needs a reference with zero native blocks and a candidate that exercised native AX".into());
        }
        self.compare_checkpoints(candidate)
    }

    fn compare_checkpoints(&self, candidate: &Self) -> Result<usize, String> {
        if self.fields != candidate.fields {
            return Err(format!(
                "headless frame count mismatch: reference {}, candidate {}",
                self.fields, candidate.fields
            ));
        }
        for (field, reference) in &self.hashes {
            let actual = candidate
                .hashes
                .get(field)
                .ok_or_else(|| format!("candidate is missing checkpoint at field {field}"))?;
            for (i, &(name, _)) in STREAMS.iter().enumerate() {
                if reference[i] != actual[i] {
                    return Err(format!(
                        "{name} mismatch at field {field}: reference {}, candidate {}",
                        reference[i].unwrap(),
                        actual[i].unwrap()
                    ));
                }
            }
        }
        if let Some(field) = candidate
            .hashes
            .keys()
            .find(|field| !self.hashes.contains_key(field))
        {
            return Err(format!(
                "candidate has an unexpected checkpoint at field {field}"
            ));
        }
        Ok(self.hashes.len())
    }
}

fn pcm_size(reader: &mut impl Read) -> io::Result<u32> {
    let mut header = [0; 44];
    reader.read_exact(&mut header)?;
    let word = |offset: usize| u32::from_le_bytes(header[offset..offset + 4].try_into().unwrap());
    let bytes = word(40);
    if &header[..4] != b"RIFF"
        || &header[8..16] != b"WAVEfmt "
        || word(16) != 16
        || header[20..24] != [1, 0, 2, 0]
        || word(24) != 32_000
        || word(28) != 128_000
        || header[32..36] != [4, 0, 16, 0]
        || &header[36..40] != b"data"
        || bytes.checked_add(36) != Some(word(4))
        || bytes == 0
        || !bytes.is_multiple_of(4)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected a nonempty frontend stereo WAV",
        ));
    }
    Ok(bytes)
}

fn compare_pcm(mut reference: impl Read, mut candidate: impl Read) -> io::Result<u32> {
    let bytes = pcm_size(&mut reference)?;
    let other_bytes = pcm_size(&mut candidate)?;
    if bytes != other_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "PCM frame count mismatch: reference {}, candidate {}",
                bytes / 4,
                other_bytes / 4
            ),
        ));
    }
    let mut a = [0; 8192];
    let mut b = [0; 8192];
    let mut offset = 0;
    while offset < bytes {
        let n = ((bytes - offset) as usize).min(a.len());
        reference.read_exact(&mut a[..n])?;
        candidate.read_exact(&mut b[..n])?;
        if let Some(index) = a[..n].iter().zip(&b[..n]).position(|(a, b)| a != b) {
            let frame = (offset + index as u32) / 4;
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("PCM mismatch at frame {frame}"),
            ));
        }
        offset += n as u32;
    }
    if reference.read(&mut a[..1])? != 0 || candidate.read(&mut b[..1])? != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected bytes after PCM payload",
        ));
    }
    Ok(bytes / 4)
}

pub fn check(
    reference_log: &Path,
    reference_wav: &Path,
    candidate_log: &Path,
    candidate_wav: &Path,
) -> Result<(usize, u32), String> {
    let checkpoints = read_capture(reference_log)?.compare(&read_capture(candidate_log)?)?;
    let pcm = compare_pcm(open_wav(reference_wav)?, open_wav(candidate_wav)?)
        .map_err(|e| format!("WAV comparison: {e}"))?;
    Ok((checkpoints, pcm))
}

fn read_capture(path: &Path) -> Result<Capture, String> {
    fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|text| Capture::parse(&text))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn open_wav(path: &Path) -> Result<BufReader<File>, String> {
    File::open(path)
        .map(BufReader::new)
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = concat!(
        "hash at field 60: 0000000000000001\n",
        "efb hash after field 60: 0000000000000002\n",
        "xfb hash after field 60: 0000000000000003\n",
        "61 game frames, headless\n",
    );
    const AX: &str = "native AX PCM16: blocks=4\n";

    #[test]
    fn parity_requires_matching_live_checkpoints_and_a_native_ax_hit() {
        let reference = Capture::parse(LOG).unwrap();
        let candidate = Capture::parse(&format!("{LOG}{AX}")).unwrap();
        assert_eq!(reference.compare(&candidate), Ok(1));
        assert!(reference.compare(&reference).is_err());
        assert!(candidate.compare(&candidate).is_err());
        let unused = Capture::parse(&format!("{LOG}native AX PCM16: blocks=0\n")).unwrap();
        assert!(reference.compare(&unused).is_err());

        let changed_xfb = format!(
            "{}{AX}",
            LOG.replace("0000000000000003", "0000000000000008")
        );
        assert_eq!(
            reference.compare(&Capture::parse(&changed_xfb).unwrap()),
            Err(
                "XFB mismatch at field 60: reference 0000000000000003, candidate 0000000000000008"
                    .into()
            )
        );
    }

    #[test]
    fn parity_rejects_incomplete_or_duplicate_frame_records() {
        assert!(Capture::parse(&LOG.replace("0000000000000003", "none")).is_err());
        assert!(
            Capture::parse(&LOG.replace("efb hash after field 60", "efb hash after field 59"))
                .is_err()
        );
        assert!(Capture::parse(&format!("{LOG}hash at field 60: 0000000000000001\n")).is_err());
        assert!(Capture::parse(&LOG.replace("61 game frames, headless\n", "")).is_err());
        assert!(Capture::parse(&format!("{LOG}native AX unknown: blocks=3\n")).is_err());
    }

    #[test]
    fn parity_checks_pcm_content_and_rejects_truncation() {
        let wav = b"RIFF\x2c\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\x00\x7d\0\0\x00\xf4\x01\0\x04\0\x10\0data\x08\0\0\0\x01\0\x02\0\x03\0\x04\0";
        assert_eq!(compare_pcm(wav.as_slice(), wav.as_slice()).unwrap(), 2);
        let mut changed = *wav;
        changed[48] = 5;
        assert!(compare_pcm(wav.as_slice(), changed.as_slice())
            .unwrap_err()
            .to_string()
            .contains("frame 1"));
        assert_eq!(
            compare_pcm(wav.as_slice(), &wav[..51]).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
    }

    #[test]
    fn parity_reports_ram_mismatch_values() {
        let candidate = format!(
            "{}{AX}",
            LOG.replace("0000000000000001", "0000000000000009")
        );
        let err = Capture::parse(LOG)
            .unwrap()
            .compare(&Capture::parse(&candidate).unwrap())
            .unwrap_err();
        assert_eq!(
            err,
            "RAM mismatch at field 60: reference 0000000000000001, candidate 0000000000000009"
        );
    }

    #[test]
    fn parity_reports_efb_mismatch_values() {
        let candidate = format!(
            "{}{AX}",
            LOG.replace("0000000000000002", "0000000000000009")
        );
        let err = Capture::parse(LOG)
            .unwrap()
            .compare(&Capture::parse(&candidate).unwrap())
            .unwrap_err();
        assert_eq!(
            err,
            "EFB mismatch at field 60: reference 0000000000000002, candidate 0000000000000009"
        );
    }

    #[test]
    fn parity_reports_missing_candidate_checkpoint() {
        let candidate = format!("{}{AX}", LOG.replace("field 60:", "field 30:"));
        let err = Capture::parse(LOG)
            .unwrap()
            .compare(&Capture::parse(&candidate).unwrap())
            .unwrap_err();
        assert_eq!(err, "candidate is missing checkpoint at field 60");
    }

    #[test]
    fn parity_reports_extra_candidate_checkpoint() {
        let extra: String = LOG
            .lines()
            .take(3)
            .map(|line| format!("{}\n", line.replace("field 60:", "field 0:")))
            .collect();
        let candidate = format!("{extra}{LOG}{AX}");
        let err = Capture::parse(LOG)
            .unwrap()
            .compare(&Capture::parse(&candidate).unwrap())
            .unwrap_err();
        assert_eq!(err, "candidate has an unexpected checkpoint at field 0");
    }

    #[test]
    fn parity_reports_different_completed_frame_counts() {
        let candidate = format!("{}{AX}", LOG.replace("61 game frames", "62 game frames"));
        let err = Capture::parse(LOG)
            .unwrap()
            .compare(&Capture::parse(&candidate).unwrap())
            .unwrap_err();
        assert_eq!(
            err,
            "headless frame count mismatch: reference 61, candidate 62"
        );
    }

    #[test]
    fn parity_rejects_non_pcm_wav_headers() {
        let mut header = [0; 44];
        header[..4].copy_from_slice(b"RIFF");
        header[8..12].copy_from_slice(b"WAVE");
        assert_eq!(
            pcm_size(&mut header.as_slice()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
