//! Looking at a folder the player picked: is it an extracted Wii disc, which
//! game is it (the ID and revision in `sys\boot.bin`), and does the selected
//! version accept it. The full validation is the game's own
//! (`nsmbw-port --check`), run here and read back.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::versions::Version;

mod health;

pub use health::{check_health, is_retail};

/// What `sys\boot.bin` says.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// The folder that holds `sys` and `files`.
    pub root: PathBuf,
    /// The six-character game ID: "SMNE01".
    pub id: String,
    pub revision: u8,
}

impl Found {
    pub fn region(&self) -> &'static str {
        match self.id.as_bytes().get(3) {
            Some(b'E') => "USA",
            Some(b'P') => "Europe",
            Some(b'J') => "Japan",
            Some(b'K') => "Korea",
            Some(b'W') => "Taiwan",
            Some(b'C') => "China",
            _ => "unknown region",
        }
    }

    /// "SMNE01, USA, revision 1"
    pub fn describe(&self) -> String {
        format!("{}, {}, revision {}", self.id, self.region(), self.revision)
    }
}

fn is_extracted(p: &Path) -> bool {
    p.join("files").is_dir() && p.join("sys").join("boot.bin").is_file()
}

/// The extracted disc at `picked`: the folder itself, or the one inside it
/// (Dolphin's "Extract Entire Disc" puts the game in `DATA`). A folder
/// that holds several games is not one itself.
pub fn find_root(picked: &Path) -> Option<PathBuf> {
    if is_extracted(picked) {
        return Some(picked.to_path_buf());
    }
    let data = picked.join("DATA");
    if is_extracted(&data) {
        return Some(data);
    }
    let mut inside = std::fs::read_dir(picked).ok()?.flatten().map(|e| e.path()).filter(|p| is_extracted(p));
    let only = inside.next()?;
    inside.next().is_none().then_some(only)
}

/// Reads the game ID and revision of the extracted disc at `picked`.
pub fn identify(picked: &Path) -> Result<Found, String> {
    let root = find_root(picked).ok_or("There is no extracted game here: the folder needs the sys and files folders that Dolphin's \"Extract Entire Disc\" makes.")?;
    let boot = std::fs::read(root.join("sys").join("boot.bin")).map_err(|e| format!("The disc header (sys\\boot.bin) could not be read: {e}"))?;
    if boot.len() < 0x20 || boot[0x18..0x1C] != [0x5D, 0x1C, 0x9E, 0xA3] {
        return Err("sys\\boot.bin is not a Wii disc header.".into());
    }
    if !boot[..6].iter().all(u8::is_ascii_alphanumeric) {
        return Err("sys\\boot.bin has no game ID.".into());
    }
    Ok(Found { root, id: String::from_utf8_lossy(&boot[..6]).into_owned(), revision: boot[7] })
}

/// Whether `found` is one of `v`'s discs, with the files it needs.
fn fits(found: &Found, v: &Version) -> bool {
    v.discs.iter().any(|d| d.id == found.id && d.revision.is_none_or(|r| r == found.revision))
        && v.with.iter().all(|p| found.root.join(p).exists())
        && !v.without.iter().any(|p| found.root.join(p).exists())
}

/// `Ok` when `found` is a game `version` accepts; else why not, in words for
/// the player.
pub fn judge(found: &Found, version: &Version, all: &[Version]) -> Result<(), String> {
    if fits(found, version) {
        return Ok(());
    }
    if let Some(other) = all.iter().find(|o| o.id != version.id && fits(found, o)) {
        return Err(format!("That is {} ({}). Pick it under Switch Version, then set this folder there.", other.title, found.id));
    }
    let accepted: Vec<String> = version
        .discs
        .iter()
        .map(|d| match d.revision {
            Some(r) => format!("{} revision {r}", d.id),
            None => d.id.clone(),
        })
        .collect();
    let accepted = accepted.join(" or ");
    if version.discs.iter().any(|d| d.id == found.id) {
        if let Some(missing) = version.with.iter().find(|p| !found.root.join(p).exists()) {
            return Err(format!("This is {}, but {} is missing from it, so it is not {}.", found.describe(), missing.replace('/', "\\"), version.title));
        }
        if let Some(extra) = version.without.iter().find(|p| found.root.join(p).exists()) {
            return Err(format!("This is {}, but it holds {}: it is a modified copy, not {}.", found.describe(), extra.replace('/', "\\"), version.title));
        }
        return Err(format!("This is {}. {} needs {accepted} (Dolphin shows the revision under Properties > Info).", found.describe(), version.title));
    }
    Err(format!("This is {}, not {}. It needs {accepted}.", found.describe(), version.title))
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Ok,
    Fail,
}

/// Results from retail disc health checks or the game executable.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// One line per check that passed or failed.
    pub lines: Vec<(Level, String)>,
    pub passed: bool,
    /// Why the check could not be run at all.
    pub error: Option<String>,
    identity: Option<Identity>,
    asset_counts: std::collections::BTreeMap<&'static str, usize>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
struct Identity {
    id: String,
    region: &'static str,
    revision: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Export {
    Json,
    Toml,
}

impl Report {
    pub fn export(&self, format: Export) -> Result<String, String> {
        #[derive(serde::Serialize)]
        struct Check<'a> {
            status: Level,
            detail: &'a str,
        }

        #[derive(serde::Serialize)]
        struct Health<'a> {
            schema_version: u32,
            passed: bool,
            error: Option<&'a str>,
            disc: Option<&'a Identity>,
            asset_counts: &'a std::collections::BTreeMap<&'static str, usize>,
            checks: Vec<Check<'a>>,
        }

        let report = Health {
            schema_version: 1,
            passed: self.passed,
            error: self.error.as_deref(),
            disc: self.identity.as_ref(),
            asset_counts: &self.asset_counts,
            checks: self.lines.iter().map(|(status, detail)| Check { status: *status, detail }).collect(),
        };
        match format {
            Export::Json => serde_json::to_string_pretty(&report).map_err(|e| e.to_string()),
            Export::Toml => toml::to_string_pretty(&report).map_err(|e| e.to_string()),
        }
    }

    pub fn health_verdict(&self) -> Result<(), String> {
        if self.passed {
            Ok(())
        } else {
            Err("Disc health found problems with the retail game files.".into())
        }
    }
}

pub struct SelectionCheck {
    pub verdict: Result<(), String>,
    pub report: Option<Report>,
}

pub fn check_selection(found: &Found, game_check: impl FnOnce() -> Option<Report>) -> SelectionCheck {
    let health = is_retail(found).then(|| check_health(&found.root));
    finish_selection(health, game_check)
}

fn finish_selection(
    mut health: Option<Report>,
    game_check: impl FnOnce() -> Option<Report>,
) -> SelectionCheck {
    if let Some(report) = &health {
        if let Err(error) = report.health_verdict() {
            return SelectionCheck { verdict: Err(error), report: health };
        }
    }
    let Some(mut game) = game_check() else {
        if let Some(report) = &mut health {
            report.lines = vec![health_summary()];
        }
        return SelectionCheck { verdict: Ok(()), report: health };
    };
    // Preserve the launcher behavior when the game executable is unavailable.
    let accepted = game.passed || (game.error.is_some() && game.lines.is_empty());
    if health.is_some() {
        game.lines.insert(0, health_summary());
    }
    let verdict = if accepted {
        Ok(())
    } else {
        Err("The game's own check found problems with this folder, so it was not set.".into())
    };
    SelectionCheck { verdict, report: Some(game) }
}

fn health_summary() -> (Level, String) {
    (Level::Ok, "Disc health passed: stage, sound, layout and message assets.".into())
}

fn parse_report(output: &str, success: bool) -> Report {
    let mut lines = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        let (level, rest) = match (line.strip_prefix("OK"), line.strip_prefix("FAIL")) {
            (Some(rest), _) => (Level::Ok, rest),
            (_, Some(rest)) => (Level::Fail, rest),
            _ => continue,
        };
        if rest.starts_with(' ') {
            lines.push((level, rest.trim().to_string()));
        }
    }
    let failed = lines.iter().any(|l| l.0 == Level::Fail);
    Report { passed: success && !failed, error: (!success && !failed).then(|| "The game's check stopped without saying why.".to_string()), lines, ..Report::default() }
}

/// Runs the game's own validation of `game` (`exe --check --game <game>`) in
/// `dir` and reads its report. Takes a second or two.
pub fn full_check(exe: &Path, dir: &Path, game: &Path) -> Report {
    if !exe.is_file() {
        return Report { error: Some(format!("{} is missing, so the folder could not be checked in full.", exe.display())), ..Report::default() };
    }
    if let Err(e) = std::fs::create_dir_all(dir) {
        return Report { error: Some(format!("{}: {e}", dir.display())), ..Report::default() };
    }
    let mut command = Command::new(exe);
    command.arg("--check").arg("--game").arg(game).current_dir(dir);
    crate::launch::no_console(&mut command);
    match command.output() {
        Ok(out) => parse_report(&String::from_utf8_lossy(&out.stdout), out.status.success()),
        Err(e) => Report { error: Some(format!("{} could not be started: {e}", exe.display())), ..Report::default() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_disc(root: &Path, id: &[u8; 6], revision: u8) {
        std::fs::create_dir_all(root.join("sys")).unwrap();
        std::fs::create_dir_all(root.join("files")).unwrap();
        let mut boot = vec![0u8; 0x440];
        boot[..6].copy_from_slice(id);
        boot[7] = revision;
        boot[0x18..0x1C].copy_from_slice(&[0x5D, 0x1C, 0x9E, 0xA3]);
        std::fs::write(root.join("sys").join("boot.bin"), boot).unwrap();
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nsmbw-launcher-disc-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn discs_are_identified_and_judged() {
        let dir = temp("judge");
        let all = crate::versions::load(Path::new("no such folder")).0;
        let (original, newer) = (&all[0], &all[1]);

        assert!(identify(&dir).unwrap_err().contains("no extracted game"));

        // The supported disc, found inside the folder Dolphin makes.
        fake_disc(&dir.join("usa").join("DATA"), b"SMNE01", 1);
        let usa = identify(&dir.join("usa")).unwrap();
        assert_eq!((usa.id.as_str(), usa.revision, usa.region()), ("SMNE01", 1, "USA"));
        assert_eq!(usa.root, dir.join("usa").join("DATA"));
        assert_eq!(judge(&usa, original, &all), Ok(()));
        assert!(judge(&usa, newer, &all).unwrap_err().contains("That is New Super Mario Bros. Wii"));

        // The European disc too; another revision, region or game not.
        fake_disc(&dir.join("pal"), b"SMNP01", 1);
        assert_eq!(judge(&identify(&dir.join("pal")).unwrap(), original, &all), Ok(()));
        fake_disc(&dir.join("rev2"), b"SMNE01", 2);
        let e = judge(&identify(&dir.join("rev2")).unwrap(), original, &all).unwrap_err();
        assert!(e.contains("revision 2") && e.contains("needs SMNE01 revision 1 or SMNP01 revision 1"), "{e}");
        fake_disc(&dir.join("china"), b"SMNC01", 1);
        let e = judge(&identify(&dir.join("china")).unwrap(), original, &all).unwrap_err();
        assert!(e.contains("SMNC01, China, revision 1, not New Super Mario Bros. Wii"), "{e}");
        fake_disc(&dir.join("kart"), b"RMCE01", 0);
        assert!(judge(&identify(&dir.join("kart")).unwrap(), original, &all).is_err());

        // Newer: its own ID and its NewerRes folder.
        fake_disc(&dir.join("newer"), b"SMNE03", 0);
        let found = identify(&dir.join("newer")).unwrap();
        assert!(judge(&found, newer, &all).unwrap_err().contains("NewerRes is missing"));
        std::fs::create_dir_all(dir.join("newer").join("files").join("NewerRes")).unwrap();
        assert_eq!(judge(&found, newer, &all), Ok(()));
        assert!(judge(&found, original, &all).unwrap_err().contains("That is Newer Super Mario Bros. Wii"));

        // The original's ID with Newer's files in it.
        std::fs::create_dir_all(dir.join("usa").join("DATA").join("files").join("NewerRes")).unwrap();
        assert!(judge(&usa, original, &all).unwrap_err().contains("modified copy"));

        // A folder holding several games is not a game itself.
        assert!(identify(&dir).unwrap_err().contains("no extracted game"));

        // Not a disc header.
        std::fs::write(dir.join("kart").join("sys").join("boot.bin"), [0u8; 0x440]).unwrap();
        assert!(identify(&dir.join("kart")).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_games_report_is_read() {
        let good = "game folder: E:\\game\n  OK    game id: SMNE01 rev 1\n  OK    sys/main.dol: 18 sections\n  SKIP  code vs analysed image: not found\n  OK    files/ vs fst.bin: 2933 files\nresult: OK\n";
        let r = parse_report(good, true);
        assert!(r.passed && r.error.is_none());
        assert_eq!(r.lines.len(), 3);
        assert_eq!(r.lines[0], (Level::Ok, "game id: SMNE01 rev 1".to_string()));
        let bad = "  FAIL  game id: SMNP01 rev 1; the analysed build is SMNE01 rev 1\n        x is missing\n  FAIL  files/ vs fst.bin: 3 of 2933 files missing or the wrong size\nresult: 2 check(s) failed\n";
        let r = parse_report(bad, false);
        assert!(!r.passed && r.error.is_none());
        assert_eq!(r.lines.iter().filter(|l| l.0 == Level::Fail).count(), 2);
        assert!(parse_report("", false).error.is_some());
        let missing = full_check(Path::new("no such program.exe"), Path::new("."), Path::new("."));
        assert!(!missing.passed && missing.error.unwrap().contains("is missing"));
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn fatal_health_error_cannot_save_a_folder() {
        let health = Report { error: Some("cannot read file table".into()), ..Report::default() };
        let result = finish_selection(Some(health.clone()), || panic!("health failure must stop selection"));
        assert!(result.verdict.is_err());
        assert_eq!(result.report, Some(health));
    }

    #[test]
    fn healthy_retail_folder_is_accepted_if_the_port_is_unavailable() {
        let health = Report { passed: true, ..Report::default() };
        let game = Report { error: Some("executable missing".into()), ..Report::default() };
        let result = finish_selection(Some(health), || Some(game));
        let report = result.report.unwrap();
        assert!(result.verdict.is_ok());
        assert_eq!(report.lines, vec![health_summary()]);
        assert_eq!(report.error.as_deref(), Some("executable missing"));
    }

    #[test]
    fn game_validation_failure_still_refuses_a_healthy_retail_folder() {
        let health = Report { passed: true, ..Report::default() };
        let result = finish_selection(Some(health), || Some(parse_report("FAIL main.dol differs", false)));
        assert!(result.verdict.is_err());
        assert_eq!(result.report.unwrap().lines[1], (Level::Fail, "main.dol differs".into()));
    }

    #[test]
    fn custom_catalog_disc_uses_its_existing_game_check() {
        let found = Found { root: PathBuf::from("custom"), id: "ABCE01".into(), revision: 3 };
        let result = check_selection(&found, || Some(parse_report("OK custom game", true)));
        assert!(result.verdict.is_ok());
        assert_eq!(result.report.unwrap().lines, vec![(Level::Ok, "custom game".into())]);
    }

    #[test]
    fn health_exports_identity_counts_and_failure_details() {
        let report = Report {
            lines: vec![(Level::Ok, "stage archives: 147".into()), (Level::Fail, "missing file".into())],
            error: Some("file table unreadable".into()),
            identity: Some(Identity { id: "SMNP01".into(), revision: 2, region: "Europe" }),
            asset_counts: [("stage archives", 147)].into(),
            ..Report::default()
        };
        let json: serde_json::Value = serde_json::from_str(&report.export(Export::Json).unwrap()).unwrap();
        assert_eq!(json["schema_version"], 1);
        assert_eq!(json["passed"], false);
        assert_eq!(json["disc"]["id"], "SMNP01");
        assert_eq!(json["disc"]["revision"], 2);
        assert_eq!(json["disc"]["region"], "Europe");
        assert_eq!(json["asset_counts"]["stage archives"], 147);
        assert_eq!(json["checks"][0]["status"], "ok");
        assert_eq!(json["checks"][1]["status"], "fail");
        assert_eq!(json["checks"][1]["detail"], "missing file");
        assert_eq!(json["error"], "file table unreadable");
        let toml: toml::Value = toml::from_str(&report.export(Export::Toml).unwrap()).unwrap();
        assert_eq!(toml["disc"]["revision"].as_integer(), Some(2));
        assert_eq!(toml["asset_counts"]["stage archives"].as_integer(), Some(147));
        assert_eq!(toml["checks"][1]["status"].as_str(), Some("fail"));
    }

    #[test]
    fn health_export_represents_unidentified_inputs() {
        let report = Report { error: Some("header missing".into()), ..Report::default() };
        let json: serde_json::Value = serde_json::from_str(&report.export(Export::Json).unwrap()).unwrap();
        assert!(json["disc"].is_null());
        assert_eq!(json["checks"], serde_json::json!([]));
        assert_eq!(json["error"], "header missing");
        let toml: toml::Value = toml::from_str(&report.export(Export::Toml).unwrap()).unwrap();
        assert!(toml.get("disc").is_none());
        assert_eq!(toml["error"].as_str(), Some("header missing"));
    }
}
