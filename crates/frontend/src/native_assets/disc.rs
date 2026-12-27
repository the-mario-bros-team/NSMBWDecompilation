use std::ffi::OsString;
use std::fmt::{self, Display};
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use game_files::{
    bmg::Bmg, breff::Breff, breft::Breft, brsar::SoundArchive, course::Stage, replay::Replay,
    tileset::Tileset,
};
use game_version::Version;
use gx::u8_archive::{self, Archive};
use hw::brstm::BrstmAudio;
use serde_json::{json, Value};

use super::{read_asset, Counts, MAX_ARCHIVE_BYTES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Disc,
    Stage,
    Tileset,
    WorldMap,
    Recording,
    Stream,
    SoundArchive,
    LayoutArchive,
    Layout,
    Animation,
    MessageArchive,
    Message,
    Effect,
    EffectTextures,
    EffectBin,
    Save,
}

impl Kind {
    const DISC_ASSETS: [Self; 13] = [
        Self::Stage,
        Self::Tileset,
        Self::WorldMap,
        Self::Recording,
        Self::Stream,
        Self::SoundArchive,
        Self::LayoutArchive,
        Self::Layout,
        Self::Animation,
        Self::MessageArchive,
        Self::Message,
        Self::Effect,
        Self::EffectTextures,
    ];

    fn all() -> impl Iterator<Item = Self> {
        [Self::Disc]
            .into_iter()
            .chain(Self::DISC_ASSETS)
            .chain([Self::EffectBin, Self::Save])
    }

    fn key(self) -> &'static str {
        match self {
            Self::Disc => "disc",
            Self::Stage => "stages",
            Self::Tileset => "tilesets",
            Self::WorldMap => "worldmaps",
            Self::Recording => "recordings",
            Self::Stream => "brstm",
            Self::SoundArchive => "brsar",
            Self::LayoutArchive => "layout_archives",
            Self::Layout => "brlyt",
            Self::Animation => "brlan",
            Self::MessageArchive => "message_archives",
            Self::Message => "bmg",
            Self::Effect => "breff",
            Self::EffectTextures => "breft",
            Self::EffectBin => "effect_bins",
            Self::Save => "saves",
        }
    }

    fn validation(self) -> &'static str {
        match self {
            Self::Disc => "disc_structure",
            Self::WorldMap | Self::LayoutArchive => "u8_container",
            Self::MessageArchive => "u8_with_bmg_members",
            Self::Save => "save_title_header",
            _ => "native_parser",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Disc => "disc extraction",
            Self::Stage => "stages",
            Self::Tileset => "tilesets",
            Self::WorldMap => "worldmap archives (U8 containers)",
            Self::Recording => "recordings",
            Self::Stream => "BRSTM streams",
            Self::SoundArchive => "BRSAR sound archives",
            Self::LayoutArchive => "layout archives",
            Self::Layout => "BRLYT layouts",
            Self::Animation => "BRLAN animations",
            Self::MessageArchive => "message archives",
            Self::Message => "BMG messages",
            Self::Effect => "BREFF effects",
            Self::EffectTextures => "BREFT effect textures",
            Self::EffectBin => "effect .bin files",
            Self::Save => "saves (title headers)",
        }
    }
}

#[derive(Default)]
struct Tally {
    valid: usize,
    failed: usize,
}

#[derive(Default)]
struct Summary {
    counts: [Tally; Kind::Save as usize + 1],
    errors: Vec<String>,
    assets: Option<Vec<Value>>,
}

impl Summary {
    fn new(machine: bool) -> Self {
        Self {
            assets: machine.then(Vec::new),
            ..Self::default()
        }
    }

    fn digest(&self, contents: &[u8]) -> Option<String> {
        self.assets
            .as_ref()
            .map(|_| port_update::install::hex(&port_update::install::sha256(contents)))
    }

    fn record(&mut self, kind: Kind, path: impl Display, result: Result<(), String>) {
        self.record_digest(kind, path, result, None);
    }

    fn record_digest(
        &mut self,
        kind: Kind,
        path: impl Display,
        result: Result<(), String>,
        sha256: Option<String>,
    ) {
        if let Some(assets) = &mut self.assets {
            assets.push(json!({
                "category": kind.key(), "path": path.to_string(), "sha256": sha256,
                "integrity": if result.is_ok() { "valid" } else { "failed" },
                "error": result.as_ref().err(),
            }));
        }
        let tally = &mut self.counts[kind as usize];
        match result {
            Ok(()) => tally.valid += 1,
            Err(e) => {
                tally.failed += 1;
                self.errors.push(format!("{}: {path}: {e}", kind.label()));
            }
        }
    }

    fn into_json(mut self, path: &Path, source: &str, disc_checks: Vec<String>) -> Value {
        let categories = Kind::all()
            .map(|kind| {
                let Tally { valid, failed } = self.counts[kind as usize];
                let integrity = if failed != 0 {
                    "failed"
                } else if valid != 0 {
                    "valid"
                } else {
                    "skipped"
                };
                (
                    kind.key().to_owned(),
                    json!({
                        "valid": valid, "failed": failed, "integrity": integrity,
                        "validation": kind.validation(),
                    }),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let mut assets = self.assets.take().unwrap_or_default();
        assets.sort_by(|a, b| {
            a["path"]
                .as_str()
                .cmp(&b["path"].as_str())
                .then_with(|| a["category"].as_str().cmp(&b["category"].as_str()))
        });
        self.errors.sort_unstable();
        json!({
            "path": path.display().to_string(), "source": source,
            "passed": self.errors.is_empty(), "categories": categories,
            "assets": assets, "errors": self.errors, "disc_checks": disc_checks,
        })
    }

    fn require(&mut self, kind: Kind, path: &Path) {
        let tally = &self.counts[kind as usize];
        if tally.valid == 0 && tally.failed == 0 {
            self.record(kind, path.display(), Err("no assets found".into()));
        }
    }
}

impl Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for kind in Kind::all() {
            let Tally { valid, failed } = self.counts[kind as usize];
            if valid == 0 && failed == 0 {
                writeln!(f, "  {}: skipped", kind.label())?;
            } else {
                writeln!(f, "  {}: {valid} valid, {failed} failed", kind.label())?;
            }
        }
        for error in &self.errors {
            writeln!(f, "  FAIL  {error}")?;
        }
        Ok(())
    }
}

fn walk(path: &Path, visit: &mut impl FnMut(&Path, std::io::Result<()>)) {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(e) => return visit(path, Err(e)),
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                visit(path, Err(e));
                continue;
            }
        };
        let path = entry.path();
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => walk(&path, visit),
            Ok(kind) if kind.is_file() => visit(&path, Ok(())),
            Ok(_) => (),
            Err(e) => visit(&path, Err(e)),
        }
    }
}

fn layout_kind(ext: &[u8]) -> Option<Kind> {
    if ext.eq_ignore_ascii_case(b"brlyt") {
        Some(Kind::Layout)
    } else if ext.eq_ignore_ascii_case(b"brlan") {
        Some(Kind::Animation)
    } else {
        None
    }
}

fn asset_kind(path: &Path) -> Option<Kind> {
    let ext = path.extension()?.as_encoded_bytes();
    let mut components = path
        .components()
        .map(|part| part.as_os_str().as_encoded_bytes());
    let root = components.next()?;
    if ext.eq_ignore_ascii_case(b"arc") {
        if path
            .components()
            .any(|part| part.as_os_str().eq_ignore_ascii_case("Message"))
            || path
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("Message.arc"))
        {
            return Some(Kind::MessageArchive);
        }
        if root.eq_ignore_ascii_case(b"Stage") {
            return if components.next()?.eq_ignore_ascii_case(b"Texture") {
                Some(Kind::Tileset)
            } else {
                Some(Kind::Stage)
            };
        }
        if root.eq_ignore_ascii_case(b"WorldMap") {
            return Some(Kind::WorldMap);
        }
        if root.eq_ignore_ascii_case(b"HomeButton2")
            || path
                .components()
                .any(|part| part.as_os_str().eq_ignore_ascii_case("Layout"))
        {
            return Some(Kind::LayoutArchive);
        }
    }
    if root.eq_ignore_ascii_case(b"Replay") && ext.eq_ignore_ascii_case(b"bin") {
        return Some(Kind::Recording);
    }
    if ext.eq_ignore_ascii_case(b"brstm") {
        return Some(Kind::Stream);
    }
    if ext.eq_ignore_ascii_case(b"brsar") {
        return Some(Kind::SoundArchive);
    }
    if ext.eq_ignore_ascii_case(b"bmg") {
        return Some(Kind::Message);
    }
    if ext.eq_ignore_ascii_case(b"breff") {
        return Some(Kind::Effect);
    }
    if ext.eq_ignore_ascii_case(b"breft") {
        return Some(Kind::EffectTextures);
    }
    if root.eq_ignore_ascii_case(b"Effect") && ext.eq_ignore_ascii_case(b"bin") {
        return Some(Kind::EffectBin);
    }
    layout_kind(ext)
}

fn inspect(kind: Kind, path: &Path, bytes: Vec<u8>, summary: &mut Summary) -> Result<(), String> {
    match kind {
        Kind::Stage => {
            let stage = Stage::parse(bytes).map_err(|e| e.to_string())?;
            if stage.files.is_empty() {
                return Err("stage archive contains no course files".into());
            }
        }
        Kind::Tileset => {
            let name = path
                .file_stem()
                .and_then(|name| name.to_str())
                .ok_or("invalid tileset filename")?;
            Tileset::parse(name, bytes).map_err(|e| e.to_string())?;
        }
        Kind::Recording => {
            Replay::parse(&bytes).map_err(|e| e.to_string())?;
        }
        Kind::Stream => {
            BrstmAudio::parse(&bytes).map_err(|e| format!("{e:?}"))?;
        }
        Kind::SoundArchive => {
            SoundArchive::parse(&bytes).map_err(|e| e.to_string())?;
        }
        Kind::Message => {
            Bmg::parse(&bytes).map_err(|e| e.to_string())?;
        }
        Kind::Effect => {
            Breff::parse(&bytes).map_err(|e| e.to_string())?;
        }
        Kind::EffectTextures => {
            Breft::parse(&bytes).map_err(|e| e.to_string())?;
        }
        Kind::EffectBin => match bytes.get(..4) {
            Some(b"REFF") => {
                Breff::parse(&bytes).map_err(|e| e.to_string())?;
            }
            Some(b"REFT") => {
                Breft::parse(&bytes).map_err(|e| e.to_string())?;
            }
            _ => return Err("expected a BREFF or BREFT effect binary".into()),
        },
        Kind::WorldMap | Kind::LayoutArchive | Kind::MessageArchive => {
            let bytes = u8_archive::unpack(bytes, MAX_ARCHIVE_BYTES)
                .map_err(|e| format!("archive encoding: {e:?}"))?;
            let archive =
                Archive::parse(&bytes).map_err(|e| format!("archive directory: {e:?}"))?;
            let mut messages = 0;
            for (member, offset, size) in archive.files() {
                let ext = super::member_type(&member);
                let start = offset as usize;
                let data = &bytes[start..start + size as usize];
                let checked = match kind {
                    Kind::LayoutArchive => layout_kind(ext).map(|member_kind| {
                        (
                            member_kind,
                            super::check_member(ext, data, &mut Counts::default()),
                        )
                    }),
                    Kind::MessageArchive if ext.eq_ignore_ascii_case(b"bmg") => {
                        messages += 1;
                        Some((
                            Kind::Message,
                            Bmg::parse(data).map(|_| ()).map_err(|e| e.to_string()),
                        ))
                    }
                    _ => None,
                };
                if let Some((member_kind, result)) = checked {
                    summary.record_digest(
                        member_kind,
                        format_args!("{}:{}", path.display(), String::from_utf8_lossy(&member)),
                        result,
                        summary.digest(data),
                    );
                }
            }
            if kind == Kind::MessageArchive && messages == 0 {
                return Err("message archive contains no BMG files".into());
            }
        }
        Kind::Layout | Kind::Animation => {
            let ext = path.extension().unwrap_or_default().as_encoded_bytes();
            super::check_member(ext, &bytes, &mut Counts::default())?;
        }
        Kind::Save => check_save_title(&bytes)?,
        Kind::Disc => unreachable!("not an individual disc asset"),
    }
    Ok(())
}

fn inspect_file(kind: Kind, path: &Path, name: &Path, summary: &mut Summary) {
    let (result, digest) = match read_asset(path) {
        Ok(bytes) => {
            let digest = summary.digest(&bytes);
            (inspect(kind, name, bytes, summary), digest)
        }
        Err(error) => (Err(error), None),
    };
    summary.record_digest(kind, name.display(), result, digest);
}

fn scan(files: &Path, summary: &mut Summary) {
    walk(files, &mut |path, entry| {
        let relative = path.strip_prefix(files).unwrap_or(path);
        if let Err(e) = entry {
            summary.record(Kind::Disc, path.display(), Err(e.to_string()));
        } else if let Some(kind) = asset_kind(relative) {
            inspect_file(kind, path, relative, summary);
        }
    });
    for kind in Kind::DISC_ASSETS {
        summary.require(kind, files);
    }
}

fn check_save_title(bytes: &[u8]) -> Result<(), String> {
    let title = bytes.get(..4).ok_or("truncated save title header")?;
    if Version::ALL
        .iter()
        .any(|version| version.game_id().as_bytes().starts_with(title))
    {
        Ok(())
    } else {
        Err("unrecognized save title header".into())
    }
}

fn scan_save(path: &Path, summary: &mut Summary) {
    if path.is_dir() {
        walk(path, &mut |file, entry| {
            if let Err(e) = entry {
                summary.record(Kind::Save, file.display(), Err(e.to_string()));
            } else if file
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("sav"))
            {
                inspect_file(Kind::Save, file, file, summary);
            }
        });
        summary.require(Kind::Save, path);
    } else {
        inspect_file(Kind::Save, path, path, summary);
    }
}

// The NAND read path checks the stored CRCs in the header and both records
// for each of three slots (see src/game_data/nand_thread.rs).
const SAVE_HEADER_BYTES: usize = 0x6a0;
const SAVE_SLOT_BYTES: usize = 0x980;
const SAVE_SLOTS: usize = 3;
const SAVE_BYTES: usize = SAVE_HEADER_BYTES + 2 * SAVE_SLOTS * SAVE_SLOT_BYTES;

fn save_crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

fn valid_save_record(bytes: &[u8]) -> bool {
    let (data, stored) = bytes
        .split_last_chunk::<4>()
        .expect("save records have a CRC");
    save_crc32(data) == u32::from_be_bytes(*stored)
}

fn save_file_readiness(bytes: &[u8]) -> Result<Value, String> {
    check_save_title(bytes)?;
    if bytes.len() != SAVE_BYTES {
        return Err(format!(
            "expected {SAVE_BYTES} save bytes, found {}",
            bytes.len()
        ));
    }
    let header_ok = valid_save_record(&bytes[4..SAVE_HEADER_BYTES]);
    let mut passed = header_ok;
    let slots: Vec<_> = (0..SAVE_SLOTS)
        .map(|slot| {
            let start = SAVE_HEADER_BYTES + slot * SAVE_SLOT_BYTES;
            let quick = start + SAVE_SLOTS * SAVE_SLOT_BYTES;
            let regular_ok = valid_save_record(&bytes[start..start + SAVE_SLOT_BYTES]);
            let quick_ok = valid_save_record(&bytes[quick..quick + SAVE_SLOT_BYTES]);
            passed &= regular_ok && quick_ok;
            json!({
                "slot": slot + 1,
                "regular_crc_valid": regular_ok,
                "quick_save_crc_valid": quick_ok,
            })
        })
        .collect();
    Ok(json!({ "passed": passed, "header_crc_valid": header_ok, "slots": slots }))
}

pub(crate) fn save_readiness(dir: &Path) -> Value {
    let path = dir.join("saves/nand/title/00010000");
    let mut files = Vec::new();
    let mut errors = Vec::new();
    match path.try_exists() {
        Ok(true) => walk(&path, &mut |file, entry| {
            if let Err(error) = entry {
                errors.push(format!("{}: {error}", file.display()));
            } else if file
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("wiimj2d.sav"))
            {
                let check = read_asset(file).and_then(|bytes| save_file_readiness(&bytes));
                let mut report =
                    check.unwrap_or_else(|error| json!({ "passed": false, "error": error }));
                report["path"] = json!(file.to_string_lossy());
                files.push(report);
            }
        }),
        Ok(false) => (),
        Err(error) => errors.push(format!("{}: {error}", path.display())),
    }
    files.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    errors.sort_unstable();
    let passed = errors.is_empty() && files.iter().all(|file| file["passed"] == true);
    let status = if !passed {
        "failed"
    } else if files.is_empty() {
        "empty"
    } else {
        "valid"
    };
    json!({
        "status": status,
        "passed": passed,
        "validation": "title_header_and_save_slot_crc32",
        "files": files,
        "errors": errors,
    })
}

pub fn run(mut args: impl Iterator<Item = OsString>) -> ExitCode {
    const USAGE: &str = "usage: nsmbw-port --phase4-native-check [--json] <disc-dir|layout.arc|file.brlyt|file.brlan> [...] [--save <path>]";
    let mut paths = Vec::new();
    let mut save = None;
    let mut machine = false;
    while let Some(arg) = args.next() {
        if arg == "--json" {
            machine = true;
        } else if arg == "--save" {
            if save.is_some() {
                eprintln!("--save may be supplied once");
                return ExitCode::from(2);
            }
            save = args
                .next()
                .filter(|path| path != "--json" && path != "--save");
            if save.is_none() {
                eprintln!("--save needs a save file or directory");
                return ExitCode::from(2);
            }
        } else {
            paths.push(arg);
        }
    }
    if paths.is_empty() && save.is_none() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let mut success = true;
    let mut reports = Vec::new();
    let mut saw_disc = false;
    for path in &paths {
        let path = Path::new(path);
        if path.is_dir() {
            saw_disc = true;
            let mut summary = Summary::new(machine);
            let (core, disc_checks) = crate::gamefiles::inspect(path, None);
            summary.record(
                Kind::Disc,
                path.display(),
                core.then_some(())
                    .ok_or_else(|| "disc extraction checks failed".into()),
            );
            scan(&path.join("files"), &mut summary);
            if let Some(save) = &save {
                scan_save(Path::new(save), &mut summary);
            }
            success &= summary.errors.is_empty();
            if machine {
                reports.push(summary.into_json(path, "disc", disc_checks));
            } else {
                for line in disc_checks {
                    println!("{line}");
                }
                summary.errors.sort_unstable();
                print!("native readiness for {}\n{summary}", path.display());
            }
        } else if machine {
            let mut summary = Summary::new(true);
            let kind = asset_kind(path).unwrap_or(Kind::LayoutArchive);
            inspect_file(kind, path, path, &mut summary);
            if kind == Kind::LayoutArchive
                && summary.errors.is_empty()
                && summary.counts[Kind::Layout as usize].valid == 0
                && summary.counts[Kind::Animation as usize].valid == 0
            {
                summary
                    .errors
                    .push("archive contains no BRLYT layouts or BRLAN animations".into());
            }
            success &= summary.errors.is_empty();
            reports.push(summary.into_json(path, "asset", Vec::new()));
        } else {
            match super::check(path) {
                Ok(counts) => println!(
                    "{}: {} layouts, {} animations",
                    path.display(),
                    counts.layouts,
                    counts.animations
                ),
                Err(e) => {
                    eprintln!("{}: {e}", path.display());
                    success = false;
                }
            }
        }
    }
    if let Some(save) = save.filter(|_| !saw_disc) {
        let path = Path::new(&save);
        let mut summary = Summary::new(machine);
        scan_save(path, &mut summary);
        success &= summary.errors.is_empty();
        if machine {
            reports.push(summary.into_json(path, "save", Vec::new()));
        } else {
            summary.errors.sort_unstable();
            print!("native readiness\n{summary}");
        }
    }
    if machine {
        println!(
            "{:#}",
            json!({ "schema_version": 1, "passed": success, "reports": reports })
        );
    }
    if success {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_assets::tests::{animation, archive, layout};

    #[test]
    fn readiness_accepts_a_new_install_without_save_files() {
        let dir = std::env::temp_dir().join(format!("save-readiness-empty-{}", std::process::id()));
        let report = save_readiness(&dir);
        assert_eq!(report["status"], "empty");
        assert_eq!(report["passed"], true);
        assert_eq!(report["files"], json!([]));
        assert!(!dir.exists());
    }

    fn readiness_with_save(case: &str, bytes: &[u8]) -> Value {
        let root =
            std::env::temp_dir().join(format!("save-readiness-{case}-{}", std::process::id()));
        let relative = ["saves", "nand", "title", "00010000", "534d4e45", "data"];
        let dir = relative
            .iter()
            .fold(root.clone(), |dir, part| dir.join(part));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("wiimj2d.sav");
        fs::write(&file, bytes).unwrap();
        let report = save_readiness(&root);
        assert_eq!(fs::read(&file).unwrap(), bytes);
        fs::remove_file(file).unwrap();
        let mut dir = dir;
        for _ in relative {
            fs::remove_dir(&dir).unwrap();
            dir.pop();
        }
        fs::remove_dir(root).unwrap();
        report
    }

    fn save_fixture() -> Vec<u8> {
        fn stamp(record: &mut [u8]) {
            let (data, stored) = record.split_last_chunk_mut::<4>().unwrap();
            *stored = save_crc32(data).to_be_bytes();
        }

        let mut bytes = vec![0; SAVE_BYTES];
        bytes[..4].copy_from_slice(b"SMNE");
        stamp(&mut bytes[4..SAVE_HEADER_BYTES]);
        let (slots, tail) = bytes[SAVE_HEADER_BYTES..].as_chunks_mut::<SAVE_SLOT_BYTES>();
        assert!(tail.is_empty());
        for slot in slots {
            stamp(slot);
        }
        bytes
    }

    #[test]
    fn save_crc_matches_the_standard_implementation_vector() {
        assert_eq!(save_crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn readiness_reports_header_and_all_save_slot_checks() {
        let report = readiness_with_save("valid", &save_fixture());
        assert_eq!(report["status"], "valid");
        assert_eq!(report["validation"], "title_header_and_save_slot_crc32");
        let file = &report["files"][0];
        assert_eq!(file["header_crc_valid"], true);
        let slots = file["slots"].as_array().unwrap();
        assert_eq!(slots.len(), 3);
        for slot in slots {
            assert_eq!(slot["regular_crc_valid"], true);
            assert_eq!(slot["quick_save_crc_valid"], true);
        }
    }

    #[test]
    fn readiness_reports_corrupt_save_headers() {
        let report = readiness_with_save("invalid", b"bad");
        assert_eq!(report["status"], "failed");
        assert_eq!(report["passed"], false);
        assert_eq!(report["files"][0]["error"], "truncated save title header");
    }

    #[test]
    fn readiness_identifies_the_corrupt_regular_and_quick_save_slots() {
        let mut bytes = save_fixture();
        bytes[SAVE_HEADER_BYTES] ^= 1;
        bytes[SAVE_HEADER_BYTES + (SAVE_SLOTS + 1) * SAVE_SLOT_BYTES] ^= 1;
        let report = readiness_with_save("slot-corruption", &bytes);
        assert_eq!(report["passed"], false);
        let slots = &report["files"][0]["slots"];
        assert_eq!(slots[0]["regular_crc_valid"], false);
        assert_eq!(slots[0]["quick_save_crc_valid"], true);
        assert_eq!(slots[1]["regular_crc_valid"], true);
        assert_eq!(slots[1]["quick_save_crc_valid"], false);
        assert_eq!(slots[2]["regular_crc_valid"], true);
        assert_eq!(slots[2]["quick_save_crc_valid"], true);
    }

    fn message_file() -> Vec<u8> {
        let mut bytes = vec![0; 0x20];
        bytes[..8].copy_from_slice(b"MESGbmg1");
        bytes[15] = 3;
        bytes[16] = 2;
        for (tag, payload) in [
            (
                b"INF1",
                &[0, 1, 0, 8, 0, 0, 0, 0, 0, 0, 0, 2, 0, 100, 3, 0][..],
            ),
            (b"DAT1", &[0, 0, 0, b'Q', 0, 0]),
            (b"MID1", &[0, 1, 0x10, 1, 0, 0, 0, 0, 0, 0, 2, 7]),
        ] {
            bytes.extend(tag);
            bytes.extend(((payload.len() + 8) as u32).to_be_bytes());
            bytes.extend(payload);
        }
        bytes
    }

    #[test]
    fn json_reports_nested_messages_and_corrupt_effects_with_distinct_digests() {
        let mut summary = Summary::new(true);
        let message = message_file();
        let bytes = archive(&[(b"retail.bmg", message.clone()), (b"bad.bmg", vec![0])]);
        let arc = Path::new("EU/EngEU/Message/Message.arc");
        let digest = summary.digest(&bytes);
        let result = inspect(Kind::MessageArchive, arc, bytes, &mut summary);
        summary.record_digest(Kind::MessageArchive, arc.display(), result, digest);
        let effect = Path::new("Effect/broken.bin");
        let unreadable = b"REFT truncated".to_vec();
        let digest = summary.digest(&unreadable);
        let result = inspect(Kind::EffectBin, effect, unreadable, &mut summary);
        summary.record_digest(Kind::EffectBin, effect.display(), result, digest);
        summary.record(
            Kind::MessageArchive,
            "missing.arc",
            Err("missing file".into()),
        );
        let report = summary.into_json(Path::new("game"), "disc", vec!["result: OK".into()]);
        assert_eq!(report["passed"], false);
        assert_eq!(
            report["categories"]["bmg"],
            json!({"valid": 1, "failed": 1, "integrity": "failed", "validation": "native_parser"})
        );
        assert_eq!(report["categories"]["effect_bins"]["failed"], 1);
        assert_eq!(report["categories"]["saves"]["integrity"], "skipped");
        let assets = report["assets"].as_array().unwrap();
        let nested = assets
            .iter()
            .find(|entry| entry["path"].as_str().unwrap().ends_with(":retail.bmg"))
            .unwrap();
        assert_eq!(
            nested["sha256"],
            port_update::install::hex(&port_update::install::sha256(&message))
        );
        assert_eq!(nested["integrity"], "valid");
        assert!(assets
            .iter()
            .any(|entry| entry["path"] == "missing.arc" && entry["sha256"].is_null()));
        assert_eq!(report["disc_checks"][0], "result: OK");
    }

    #[test]
    fn extracted_disc_paths_route_to_their_native_readers() {
        for (path, kind) in [
            ("Stage/01-01.arc", Kind::Stage),
            ("Stage/Texture/Pa0_fixture.ARC", Kind::Tileset),
            ("WorldMap/map.arc", Kind::WorldMap),
            ("Replay/title/01-01_1.bin", Kind::Recording),
            ("Sound/stream/track.brstm", Kind::Stream),
            ("Sound/archive.brsar", Kind::SoundArchive),
            ("EU/EngEU/Layout/menu/menu.arc", Kind::LayoutArchive),
            ("HomeButton2/dialog.arc", Kind::LayoutArchive),
            ("EU/EngEU/Message/Message.arc", Kind::MessageArchive),
            ("Message/loose.BMG", Kind::Message),
            ("Effect/particle.breff", Kind::Effect),
            ("Effect/texture.breft", Kind::EffectTextures),
            ("Effect/particle.bin", Kind::EffectBin),
            ("assets/scene.BRLYT", Kind::Layout),
            ("assets/scene.brlan", Kind::Animation),
        ] {
            assert_eq!(asset_kind(Path::new(path)), Some(kind));
        }
        assert_eq!(asset_kind(Path::new("Object/actor.arc")), None);
        assert_eq!(asset_kind(Path::new("Object/actor.bin")), None);
        assert_eq!(
            asset_kind(Path::new("EU/EngEU/staffroll/staffroll.bin")),
            None
        );
    }

    #[test]
    fn clean_summary_counts_recordings_worldmaps_and_layout_members() {
        let mut summary = Summary::default();
        let mut recording = vec![0; game_files::replay::HEADER_SIZE];
        recording.extend(u32::MAX.to_be_bytes());
        for (kind, name, bytes) in [
            (Kind::Recording, "replay.bin", recording),
            (Kind::WorldMap, "map.arc", archive(&[(b"map.bin", vec![0])])),
            (
                Kind::LayoutArchive,
                "menu.arc",
                archive(&[(b"menu.brlyt", layout()), (b"enter.brlan", animation())]),
            ),
        ] {
            let result = inspect(kind, Path::new(name), bytes, &mut summary);
            summary.record(kind, name, result);
        }
        assert!(summary.errors.is_empty());
        let output = summary.to_string();
        for category in [
            "recordings",
            "worldmap archives (U8 containers)",
            "layout archives",
            "BRLYT layouts",
            "BRLAN animations",
        ] {
            assert!(
                output.contains(&format!("{category}: 1 valid, 0 failed")),
                "{output}"
            );
        }
        assert!(output.contains("saves (title headers): skipped"));
    }

    #[test]
    fn corrupt_layout_members_do_not_hide_valid_members_or_other_failures() {
        let mut summary = Summary::default();
        for (kind, name, bytes) in [
            (
                Kind::Stage,
                "empty.arc",
                archive(&[(b"readme.txt", vec![0])]),
            ),
            (Kind::Stream, "bad.brstm", Vec::new()),
            (Kind::SoundArchive, "bad.brsar", Vec::new()),
            (
                Kind::LayoutArchive,
                "mixed.arc",
                archive(&[
                    (b"bad.brlan", vec![0]),
                    (b"valid.brlyt", layout()),
                    (b"bad.brlyt", vec![0]),
                ]),
            ),
        ] {
            let result = inspect(kind, Path::new(name), bytes, &mut summary);
            summary.record(kind, name, result);
        }
        summary.require(Kind::Tileset, Path::new("files"));
        let output = summary.to_string();
        for diagnostic in [
            "stages: empty.arc: stage archive contains no course files",
            "tilesets: files: no assets found",
            "BRSTM streams: bad.brstm:",
            "BRSAR sound archives: bad.brsar:",
            "BRLYT layouts: 1 valid, 1 failed",
            "BRLAN animations: mixed.arc:bad.brlan: animation:",
            "BRLYT layouts: mixed.arc:bad.brlyt: layout:",
        ] {
            assert!(output.contains(diagnostic), "{output}");
        }
        assert_eq!(summary.errors.len(), 6);
    }

    #[test]
    fn save_scan_checks_title_headers_without_modifying_files() {
        let name = format!("nsmbw-native-save-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        let valid = path.join("wiimj2d.sav");
        let invalid = path.join("unknown.SAV");
        fs::write(&valid, b"SMNPsave fixture").unwrap();
        fs::write(&invalid, b"????save fixture").unwrap();
        let mut summary = Summary::new(true);
        scan_save(&path, &mut summary);
        let current = fs::read(&valid).unwrap();
        fs::remove_file(valid).unwrap();
        fs::remove_file(invalid).unwrap();
        fs::remove_dir(&path).unwrap();
        assert_eq!(current, b"SMNPsave fixture");
        let output = summary.to_string();
        assert!(output.contains("saves (title headers): 1 valid, 1 failed"));
        assert!(output.contains("unknown.SAV: unrecognized save title header"));
        let report = summary.into_json(&path, "save", Vec::new());
        let files = report["assets"].as_array().unwrap();
        assert!(files
            .iter()
            .all(|entry| entry["sha256"].as_str().unwrap().len() == 64));
        assert_eq!(report["categories"]["saves"]["valid"], 1);
    }

    #[test]
    fn native_audit_reports_usage_errors_before_reading_assets() {
        for args in [
            vec![],
            vec!["--save"],
            vec!["--save", "one", "--save", "two"],
        ] {
            assert_eq!(run(args.into_iter().map(OsString::from)), ExitCode::from(2));
        }
    }
}
