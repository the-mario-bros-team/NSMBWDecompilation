use std::fs::{self, File};
use std::io::{self, BufReader, Read, Seek};
use std::path::Path;

use toml::{Table, Value};

use super::{compare_pcm, open_wav, pcm_size, read_capture, Capture, Digest, STREAMS};

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

fn digest_bytes(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |state, &byte| {
        (state ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn checkpoints_digest(capture: &Capture, stream: usize) -> String {
    let mut hash = FNV_OFFSET;
    // Field index LE64, then a presence byte and, if present, a digest LE64.
    for (field, values) in &capture.hashes {
        hash = digest_bytes(hash, &field.to_le_bytes());
        match values[stream].expect("parsed checkpoint must have all streams") {
            Digest::Hash(value) => {
                hash = digest_bytes(hash, &[1]);
                hash = digest_bytes(hash, &value.to_le_bytes());
            }
            Digest::NoXfb => hash = digest_bytes(hash, &[0]),
        }
    }
    format!("{hash:016x}")
}

struct DigestReader<R> {
    reader: R,
    digest: u64,
}

impl<R: Read> Read for DigestReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let n = self.reader.read(buffer)?;
        self.digest = digest_bytes(self.digest, &buffer[..n]);
        Ok(n)
    }
}

fn wav_summary(reader: &mut BufReader<File>) -> io::Result<(u32, String)> {
    let mut stream = DigestReader {
        reader: &mut *reader,
        digest: FNV_OFFSET,
    };
    let bytes = pcm_size(&mut stream)?;
    if io::copy(&mut stream.by_ref().take(bytes.into()), &mut io::sink())? != u64::from(bytes) {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "truncated PCM payload",
        ));
    }
    if stream.read(&mut [0])? != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected bytes after PCM payload",
        ));
    }
    let digest = format!("{:016x}", stream.digest);
    reader.rewind()?;
    Ok((bytes / 4, digest))
}

struct Side {
    capture: Option<Capture>,
    wav: Option<BufReader<File>>,
    summary: Table,
}

fn inspect(dir: &Path, side: &str, errors: &mut Vec<Value>) -> Side {
    let mut summary = Table::new();
    let capture = read_capture(&dir.join(format!("{side}.log"))).and_then(|capture| {
        let fields = i64::try_from(capture.fields)
            .map_err(|_| format!("{side}: field count exceeds the report's integer range"))?;
        summary.insert("fields".into(), fields.into());
        summary.insert(
            "checkpoints".into(),
            Value::Integer(capture.hashes.len() as i64),
        );
        summary.insert("native_ax".into(), capture.used_native_ax.into());
        for (i, (name, _)) in STREAMS.iter().enumerate() {
            summary.insert(
                name.to_ascii_lowercase(),
                checkpoints_digest(&capture, i).into(),
            );
        }
        Ok(capture)
    });
    let wav_path = dir.join(format!("{side}.wav"));
    let wav = open_wav(&wav_path).and_then(|mut wav| {
        let (frames, digest) =
            wav_summary(&mut wav).map_err(|e| format!("{}: {e}", wav_path.display()))?;
        summary.insert("pcm_frames".into(), i64::from(frames).into());
        summary.insert("wav".into(), digest.into());
        Ok(wav)
    });
    let mut record_error = |error: String| errors.push(error.into());
    Side {
        capture: capture.map_err(&mut record_error).ok(),
        wav: wav.map_err(record_error).ok(),
        summary,
    }
}

fn scene_report(path: &Path) -> (Table, bool) {
    let mut errors = Vec::new();
    let reference = inspect(path, "reference", &mut errors);
    let candidate = inspect(path, "candidate", &mut errors);
    if let (Some(a), Some(b)) = (reference.capture, candidate.capture) {
        if let Err(error) = a.compare_checkpoints(&b) {
            errors.push(error.into());
        }
    }
    if let (Some(a), Some(b)) = (reference.wav, candidate.wav) {
        if let Err(error) = compare_pcm(a, b) {
            errors.push(format!("WAV comparison: {error}").into());
        }
    }
    let passed = errors.is_empty();
    let report = Table::from_iter([
        (
            "name".into(),
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
                .into(),
        ),
        ("passed".into(), passed.into()),
        ("errors".into(), Value::Array(errors)),
        ("reference".into(), Value::Table(reference.summary)),
        ("candidate".into(), Value::Table(candidate.summary)),
    ]);
    (report, passed)
}

pub fn check_suite(dir: &Path, json: bool) -> Result<(String, bool), String> {
    let scan = || -> io::Result<Vec<_>> {
        let mut paths = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                paths.push(entry.path());
            }
        }
        Ok(paths)
    };
    let mut paths = scan().map_err(|e| format!("{}: {e}", dir.display()))?;
    if paths.is_empty() {
        return Err(format!("{}: no scene subfolders", dir.display()));
    }
    paths.sort_unstable();
    let mut passed = 0;
    let scenes = paths
        .iter()
        .map(|path| {
            let (table, ok) = scene_report(path);
            passed += i64::from(ok);
            Value::Table(table)
        })
        .collect();
    let failed = paths.len() as i64 - passed;
    let report = Table::from_iter([
        ("digest".into(), "fnv1a64-v1".into()),
        ("passed".into(), passed.into()),
        ("failed".into(), failed.into()),
        ("scenes".into(), Value::Array(scenes)),
    ]);
    let text = if json {
        format!(
            "{}\n",
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        )
    } else {
        toml::to_string_pretty(&report).map_err(|e| e.to_string())?
    };
    Ok((text, failed == 0))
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
    const WAV: &[u8] = b"RIFF\x2c\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\x00\x7d\0\0\x00\xf4\x01\0\x04\0\x10\0data\x08\0\0\0\x01\0\x02\0\x03\0\x04\0";

    #[test]
    fn suite_json_preserves_failure_details_and_toml_values() {
        let root = std::env::temp_dir().join(format!("parity-json-{}", std::process::id()));
        let scene = root.join("missing-captures");
        fs::create_dir_all(&scene).unwrap();
        let (json, passed) = check_suite(&root, true).unwrap();
        let (toml, toml_passed) = check_suite(&root, false).unwrap();
        fs::remove_dir(scene).unwrap();
        fs::remove_dir(root).unwrap();
        let report: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(!passed);
        assert_eq!(passed, toml_passed);
        assert_eq!(
            report,
            serde_json::to_value(toml.parse::<Table>().unwrap()).unwrap()
        );
        assert_eq!(report["failed"], 1);
        assert_eq!(report["scenes"][0]["errors"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn json_suite_with_no_scenes_fails_instead_of_reporting_success() {
        let dir = std::env::temp_dir().join(format!("parity-json-empty-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let result = check_suite(&dir, true);
        fs::remove_dir(dir).unwrap();
        assert!(result.unwrap_err().contains("no scene subfolders"));
    }

    #[test]
    fn suite_reports_each_scene_even_when_video_audio_or_inputs_fail() {
        let root = std::env::temp_dir().join(format!("nsmbw-parity-suite-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        assert!(check_suite(&root, false)
            .unwrap_err()
            .contains("no scene subfolders"));
        for name in ["title save", "boss", "1-1"] {
            let dir = root.join(name);
            fs::create_dir(&dir).unwrap();
            fs::write(dir.join("reference.log"), LOG).unwrap();
            fs::write(dir.join("reference.wav"), WAV).unwrap();
            if name != "title save" {
                let mut wav = WAV.to_vec();
                let mut log = LOG.to_owned();
                if name == "boss" {
                    log = log.replace("0000000000000002", "0000000000000009");
                    wav[48] = 5;
                }
                fs::write(dir.join("candidate.log"), log).unwrap();
                fs::write(dir.join("candidate.wav"), wav).unwrap();
            }
        }
        let (report, passed) = check_suite(&root, false).unwrap();
        for name in ["title save", "boss", "1-1"] {
            let dir = root.join(name);
            for entry in fs::read_dir(&dir).unwrap() {
                fs::remove_file(entry.unwrap().path()).unwrap();
            }
            fs::remove_dir(dir).unwrap();
        }
        fs::remove_dir(root).unwrap();
        let report: Table = report.parse().unwrap();
        let scenes = report["scenes"].as_array().unwrap();
        assert!(!passed);
        assert_eq!(report["passed"].as_integer(), Some(1));
        assert_eq!(report["failed"].as_integer(), Some(2));
        assert_eq!(report["digest"].as_str(), Some("fnv1a64-v1"));
        assert_eq!(
            scenes
                .iter()
                .map(|s| s["name"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["1-1", "boss", "title save"]
        );
        let good = &scenes[0];
        assert_eq!(good["passed"].as_bool(), Some(true));
        assert_eq!(good["reference"], good["candidate"]);
        assert_eq!(good["candidate"]["native_ax"].as_bool(), Some(false));
        assert_eq!(good["candidate"]["pcm_frames"].as_integer(), Some(2));
        for stream in ["ram", "efb", "xfb", "wav"] {
            assert_eq!(good["reference"][stream].as_str().unwrap().len(), 16);
        }
        let boss = &scenes[1];
        assert_eq!(boss["passed"].as_bool(), Some(false));
        assert_eq!(boss["reference"]["ram"], boss["candidate"]["ram"]);
        assert_ne!(boss["reference"]["efb"], boss["candidate"]["efb"]);
        assert_ne!(boss["reference"]["wav"], boss["candidate"]["wav"]);
        let errors = boss["errors"].as_array().unwrap();
        assert!(errors[0]
            .as_str()
            .unwrap()
            .contains("EFB mismatch at field 60"));
        assert!(errors[1]
            .as_str()
            .unwrap()
            .contains("PCM mismatch at frame 1"));
        assert_eq!(scenes[2]["errors"].as_array().unwrap().len(), 2);
    }
}
