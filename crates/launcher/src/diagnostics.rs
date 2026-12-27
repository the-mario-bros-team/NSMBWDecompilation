//! Read-only readiness for the selected launcher version.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use serde_json::{json, Value};

use crate::store::Store;
use crate::versions::{self, Version};
use crate::{disc, launch};

fn parse_args(mut args: impl Iterator<Item = OsString>) -> Option<(PathBuf, Option<PathBuf>)> {
    fn path(arg: OsString) -> Option<PathBuf> {
        (!arg.is_empty() && !arg.as_encoded_bytes().starts_with(b"--")).then(|| arg.into())
    }

    let output = path(args.next()?)?;
    let root = match args.next() {
        Some(arg) if arg == "--root" => Some(path(args.next()?)?),
        Some(_) => return None,
        None => None,
    };
    args.next().is_none().then_some((output, root))
}

fn disc_report(store: &Store, version: &Version, all: &[Version]) -> Result<Value, String> {
    let path = store
        .try_game_dir(version)?
        .ok_or("No game folder is configured for the selected version.")?;
    let found = disc::identify(&path)?;
    let catalog_error = disc::judge(&found, version, all).err();
    let health = if disc::is_retail(&found) {
        serde_json::from_str(&disc::check_health(&found.root).export(disc::Export::Json)?)
            .map_err(|e| e.to_string())?
    } else {
        json!({ "status": "catalog_only", "passed": true })
    };
    Ok(json!({
        "passed": catalog_error.is_none() && health["passed"] == true,
        "id": found.id,
        "region": found.region(),
        "revision": found.revision,
        "catalog_error": catalog_error,
        "health": health,
    }))
}

fn parse_probe(output: &[u8], success: bool) -> Result<Value, String> {
    let text = String::from_utf8_lossy(output);
    let last = text
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .ok_or("The frontend emitted no runtime diagnostics.")?;
    let report: Value = serde_json::from_str(last)
        .map_err(|e| format!("The frontend emitted invalid runtime diagnostics: {e}"))?;
    let renderer = report["renderer"]["passed"].as_bool();
    let saves = report["saves"]["passed"].as_bool();
    if report["schema_version"] != 1
        || report["passed"].as_bool() != Some(success)
        || renderer
            .zip(saves)
            .map(|(renderer, saves)| renderer && saves)
            != Some(success)
        || !report["native_mode"].is_object()
    {
        return Err("The frontend returned an incompatible runtime report.".into());
    }
    Ok(report)
}

fn probe(store: &Store, version: &Version) -> Result<Value, String> {
    let exe = store.game_exe();
    if !exe.is_file() {
        return Err(format!("The game program is missing: {}", exe.display()));
    }
    if !crate::cpu::has_v2() {
        return Err("The processor does not support the frontend's minimum CPU features.".into());
    }
    let mut command = Command::new(exe);
    command
        .arg("--runtime-diagnostics")
        .arg(store.version_dir(version))
        .args(store.options(version))
        .stdin(Stdio::null());
    launch::no_console(&mut command);
    let output = command
        .output()
        .map_err(|e| format!("The frontend probe could not start: {e}"))?;
    parse_probe(&output.stdout, output.status.success()).map_err(|error| {
        let stderr = String::from_utf8_lossy(&output.stderr);
        match stderr.lines().find(|line| !line.trim().is_empty()) {
            Some(detail) => format!("{error} {detail}"),
            None => error,
        }
    })
}

fn report(store: &Store, probe: impl FnOnce(&Store, &Version) -> Result<Value, String>) -> Value {
    let (all, catalog_error) = versions::load(&store.root);
    let version = all
        .iter()
        .find(|v| v.id == store.state.selected)
        .unwrap_or(&all[0]);
    let launch_problem = launch::problem(store, version);
    let disc = disc_report(store, version, &all)
        .unwrap_or_else(|error| json!({ "passed": false, "error": error }));
    let runtime = probe(store, version).unwrap_or_else(|error| {
        json!({
            "passed": false,
            "renderer": { "passed": false, "status": "unavailable", "error": error },
            "saves": { "passed": false, "status": "unavailable" },
            "native_mode": null,
        })
    });
    let hybrid_passed =
        launch_problem.is_none() && disc["passed"] == true && runtime["passed"] == true;
    json!({
        "schema_version": 1,
        "passed": hybrid_passed,
        "targets": {
            "hybrid_port": { "passed": hybrid_passed, "executable": store.game_exe().display().to_string() },
            "native_engine": crate::native_target::readiness(&store.native_exe()),
        },
        "version": { "id": version.id, "title": version.title, "playable": version.playable },
        "catalog_error": catalog_error,
        "launch_problem": launch_problem,
        "disc": disc,
        "renderer": runtime["renderer"],
        "saves": runtime["saves"],
        "native_mode": runtime["native_mode"],
    })
}

fn write_report(path: &Path, report: &Value) -> std::io::Result<()> {
    std::fs::write(path, format!("{report:#}\n"))
}

pub(super) fn run(args: impl Iterator<Item = OsString>) -> ExitCode {
    let Some((output, root)) = parse_args(args) else {
        eprintln!("usage: nsmbw-launcher --diagnostics-json <path> [--root <folder>]");
        return ExitCode::from(2);
    };
    let store = Store::load(root.unwrap_or_else(port_update::install_dir));
    let report = report(&store, probe);
    if let Err(error) = write_report(&output, &report) {
        eprintln!("--diagnostics-json {}: {error}", output.display());
        return ExitCode::FAILURE;
    }
    if report["passed"] == true {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(args: &[&str]) -> Option<(PathBuf, Option<PathBuf>)> {
        parse_args(args.iter().copied().map(OsString::from))
    }

    fn runtime(renderer: bool, saves: bool) -> Value {
        json!({
            "schema_version": 1,
            "passed": renderer && saves,
            "renderer": { "passed": renderer, "api": "test" },
            "saves": { "passed": saves, "status": if saves { "empty" } else { "failed" } },
            "native_mode": { "presentation_fps": 60 },
        })
    }

    #[test]
    fn output_path_and_optional_root_are_parsed() {
        assert_eq!(args(&["out.json"]), Some((PathBuf::from("out.json"), None)));
        assert_eq!(
            args(&["my report.json", "--root", "my install"]),
            Some((
                PathBuf::from("my report.json"),
                Some(PathBuf::from("my install"))
            ))
        );
    }

    #[test]
    fn diagnostics_rejects_missing_and_duplicate_values() {
        for args_list in [
            &[][..],
            &["", "--root", "install"],
            &["--root", "install"],
            &["out.json", "--root"],
            &["out.json", "--root", "--launcher"],
            &["out.json", "--root", "one", "--root", "two"],
        ] {
            assert!(args(args_list).is_none(), "{args_list:?}");
        }
    }

    #[test]
    fn frontend_initialization_logs_can_precede_the_probe_report() {
        let expected = runtime(true, true);
        let output = format!("renderer: first adapter unavailable\n{expected}\n\n");
        assert_eq!(parse_probe(output.as_bytes(), true).unwrap(), expected);
    }

    #[test]
    fn failed_frontend_probes_preserve_structured_reasons() {
        let expected = runtime(true, false);
        let output = format!("{expected}\n");
        assert_eq!(parse_probe(output.as_bytes(), false).unwrap(), expected);
    }

    #[test]
    fn frontend_exit_status_must_match_its_report() {
        let report = runtime(true, true).to_string();
        assert!(parse_probe(report.as_bytes(), false).is_err());
    }

    #[test]
    fn probe_rejects_missing_or_invalid_reports() {
        for output in ["", "\n", "adapter initialization", "{}"] {
            assert!(parse_probe(output.as_bytes(), true).is_err());
        }
    }

    #[test]
    fn frontend_result_must_match_its_component_statuses() {
        let mut report = runtime(true, false);
        report["passed"] = true.into();
        assert!(parse_probe(report.to_string().as_bytes(), true).is_err());
    }

    #[test]
    fn readiness_uses_the_selected_version_and_keeps_the_runtime_details() {
        let root =
            std::env::temp_dir().join(format!("launcher-diagnostics-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let catalog = root.join(versions::FILE);
        let state = root.join(crate::store::FILE);
        std::fs::write(&catalog, "[[version]]\nid='first'\ntitle='First'\n[[version]]\nid='second'\ntitle='Second'\nplayable=true\n").unwrap();
        std::fs::write(&state, "selected='second'\n").unwrap();
        let store = Store::load(root.clone());
        let report = report(&store, |store, version| {
            assert_eq!(version.id, "second");
            assert_eq!(store.version_dir(version), root.join("versions/second"));
            Ok(runtime(true, true))
        });
        assert_eq!(report["version"]["id"], "second");
        assert_eq!(report["passed"], false);
        assert_eq!(report["disc"]["passed"], false);
        assert_eq!(report["renderer"]["passed"], true);
        assert_eq!(report["saves"]["status"], "empty");
        assert_eq!(report["native_mode"]["presentation_fps"], 60);
        assert_eq!(report["targets"]["hybrid_port"]["passed"], false);
        assert_eq!(
            report["targets"]["native_engine"]["mode"],
            "zero_wii_ram_native_engine"
        );
        assert_eq!(report["targets"]["native_engine"]["passed"], false);
        assert_eq!(
            std::fs::read_to_string(&state).unwrap(),
            "selected='second'\n"
        );
        std::fs::remove_file(catalog).unwrap();
        std::fs::remove_file(state).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn missing_frontend_still_writes_a_diagnostic_report() {
        let dir = std::env::temp_dir().join(format!(
            "launcher-diagnostics-missing-{}",
            std::process::id()
        ));
        let store = Store::load(dir.clone());
        let report = report(&store, probe);
        assert_eq!(report["passed"], false);
        assert_eq!(report["renderer"]["status"], "unavailable");
        assert_eq!(report["saves"]["status"], "unavailable");
        assert!(report["native_mode"].is_null());
        assert!(!dir.exists());
        let output = dir.with_extension("json");
        write_report(&output, &report).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&std::fs::read(&output).unwrap()).unwrap(),
            report
        );
        std::fs::remove_file(output).unwrap();
    }
}
