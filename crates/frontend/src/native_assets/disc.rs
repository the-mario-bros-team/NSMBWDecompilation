use std::ffi::OsString;
use std::fmt::{self, Display};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

use game_files::{brsar::SoundArchive, course::Stage, replay::Replay, tileset::Tileset};
use game_version::Version;
use gx::u8_archive::{self, Archive};
use hw::brstm::BrstmAudio;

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
    Save,
}

impl Kind {
    const DISC_ASSETS: [Self; 9] = [
        Self::Stage,
        Self::Tileset,
        Self::WorldMap,
        Self::Recording,
        Self::Stream,
        Self::SoundArchive,
        Self::LayoutArchive,
        Self::Layout,
        Self::Animation,
    ];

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
}

impl Summary {
    fn record(&mut self, kind: Kind, path: impl Display, result: Result<(), String>) {
        let tally = &mut self.counts[kind as usize];
        match result {
            Ok(()) => tally.valid += 1,
            Err(e) => {
                tally.failed += 1;
                self.errors.push(format!("{}: {path}: {e}", kind.label()));
            }
        }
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
        for kind in [Kind::Disc]
            .into_iter()
            .chain(Kind::DISC_ASSETS)
            .chain([Kind::Save])
        {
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
        Kind::WorldMap | Kind::LayoutArchive => {
            let bytes = u8_archive::unpack(bytes, MAX_ARCHIVE_BYTES)
                .map_err(|e| format!("archive encoding: {e:?}"))?;
            let archive =
                Archive::parse(&bytes).map_err(|e| format!("archive directory: {e:?}"))?;
            if matches!(kind, Kind::LayoutArchive) {
                for (member, offset, size) in archive.files() {
                    let ext = super::member_type(&member);
                    if let Some(member_kind) = layout_kind(ext) {
                        let start = offset as usize;
                        let result = super::check_member(
                            ext,
                            &bytes[start..start + size as usize],
                            &mut Counts::default(),
                        );
                        summary.record(
                            member_kind,
                            format_args!("{}:{}", path.display(), String::from_utf8_lossy(&member)),
                            result,
                        );
                    }
                }
            }
        }
        Kind::Layout | Kind::Animation => {
            let ext = path.extension().unwrap_or_default().as_encoded_bytes();
            super::check_member(ext, &bytes, &mut Counts::default())?;
        }
        Kind::Disc | Kind::Save => unreachable!("not a disc asset"),
    }
    Ok(())
}

fn scan(files: &Path, summary: &mut Summary) {
    walk(files, &mut |path, entry| {
        let relative = path.strip_prefix(files).unwrap_or(path);
        if let Err(e) = entry {
            summary.record(Kind::Disc, path.display(), Err(e.to_string()));
        } else if let Some(kind) = asset_kind(relative) {
            let result = read_asset(path).and_then(|bytes| inspect(kind, relative, bytes, summary));
            summary.record(kind, relative.display(), result);
        }
    });
    for kind in Kind::DISC_ASSETS {
        summary.require(kind, files);
    }
}

fn check_save(path: &Path) -> Result<(), String> {
    let mut title = [0; 4];
    File::open(path)
        .and_then(|mut file| file.read_exact(&mut title))
        .map_err(|e| e.to_string())?;
    if Version::ALL
        .iter()
        .any(|version| version.game_id().as_bytes().starts_with(&title))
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
                summary.record(Kind::Save, file.display(), check_save(file));
            }
        });
        summary.require(Kind::Save, path);
    } else {
        summary.record(Kind::Save, path.display(), check_save(path));
    }
}

pub fn run(mut args: impl Iterator<Item = OsString>) -> ExitCode {
    const USAGE: &str = "usage: nsmbw-port --phase4-native-check <disc-dir|layout.arc|file.brlyt|file.brlan> [...] [--save <path>]";
    let mut paths = Vec::new();
    let mut save = None;
    while let Some(arg) = args.next() {
        if arg == "--save" {
            if save.is_some() {
                eprintln!("--save may be supplied once");
                return ExitCode::from(2);
            }
            save = args.next();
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
    for path in &paths {
        let path = Path::new(path);
        if path.is_dir() {
            let mut summary = Summary::default();
            let core = crate::gamefiles::check(path, None);
            summary.record(
                Kind::Disc,
                path.display(),
                core.then_some(())
                    .ok_or_else(|| "see extraction diagnostics above".into()),
            );
            scan(&path.join("files"), &mut summary);
            if let Some(save) = &save {
                scan_save(Path::new(save), &mut summary);
            }
            summary.errors.sort_unstable();
            print!("native readiness for {}\n{summary}", path.display());
            success &= summary.errors.is_empty();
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
    if let Some(save) = save.filter(|_| !paths.iter().any(|path| Path::new(path).is_dir())) {
        let mut summary = Summary::default();
        scan_save(Path::new(&save), &mut summary);
        summary.errors.sort_unstable();
        print!("native readiness\n{summary}");
        success &= summary.errors.is_empty();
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
            ("assets/scene.BRLYT", Kind::Layout),
            ("assets/scene.brlan", Kind::Animation),
        ] {
            assert_eq!(asset_kind(Path::new(path)), Some(kind));
        }
        assert_eq!(asset_kind(Path::new("Object/actor.arc")), None);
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
        let mut summary = Summary::default();
        scan_save(&path, &mut summary);
        let current = fs::read(&valid).unwrap();
        fs::remove_file(valid).unwrap();
        fs::remove_file(invalid).unwrap();
        fs::remove_dir(path).unwrap();
        assert_eq!(current, b"SMNPsave fixture");
        let output = summary.to_string();
        assert!(output.contains("saves (title headers): 1 valid, 1 failed"));
        assert!(output.contains("unknown.SAV: unrecognized save title header"));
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
