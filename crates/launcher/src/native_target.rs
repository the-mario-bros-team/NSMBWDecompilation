//! Bridge to the standalone engine's existing headless CLI.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use serde_json::{json, Value};

use crate::{launch, store::Store};

const OPTIONS: &str = "\
native options: [--course-archive PATH --goal X,Y,W,H [--course-file 1..4]
                 [--entrance 0..255] [--tileset 0..3 PATH]... [--save-in PATH]]
                [--save-slot 1..3] [--out-save PATH]";

#[derive(Default)]
struct Request {
    root: Option<PathBuf>,
    ticks: Option<usize>,
    course: Option<PathBuf>,
    goal: Option<OsString>,
    course_file: Option<usize>,
    entrance: Option<usize>,
    tilesets: [Option<PathBuf>; 4],
    save: Option<PathBuf>,
    save_slot: Option<usize>,
    out_save: Option<PathBuf>,
}

fn once<T>(slot: &mut Option<T>, value: T, flag: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("{flag} may be supplied once"));
    }
    *slot = Some(value);
    Ok(())
}

fn path(arg: OsString, flag: &str) -> Result<PathBuf, String> {
    if arg.is_empty() || arg.as_encoded_bytes().starts_with(b"--") {
        return Err(format!("{flag} needs a path"));
    }
    Ok(arg.into())
}

fn number(
    arg: &OsString,
    range: std::ops::RangeInclusive<usize>,
    flag: &str,
) -> Result<usize, String> {
    arg.to_str()
        .and_then(|s| s.parse().ok())
        .filter(|value| range.contains(value))
        .ok_or_else(|| format!("{flag} needs an integer in {range:?}"))
}

fn goal(arg: OsString) -> Result<OsString, String> {
    let coords: Vec<f32> = arg
        .to_str()
        .and_then(|s| {
            s.split(',')
                .map(str::parse)
                .collect::<Result<Vec<f32>, _>>()
                .ok()
        })
        .unwrap_or_default();
    if let [x, y, w, h] = coords[..] {
        let (right, top) = (x + w, y + h);
        if [x, y, right, top].into_iter().all(f32::is_finite) && right > x && top > y {
            return Ok(arg);
        }
    }
    Err("--goal needs finite X,Y and positive W,H".into())
}

impl Request {
    fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Self, String> {
        let mut out = Self::default();
        while let Some(arg) = args.next() {
            let flag = arg.to_str().ok_or("native option names must be UTF-8")?;
            let mut take = || args.next().ok_or_else(|| format!("{flag} needs a value"));
            match flag {
                "--root" => once(&mut out.root, path(take()?, flag)?, flag)?,
                "--ticks" => once(
                    &mut out.ticks,
                    number(&take()?, 1..=usize::MAX, flag)?,
                    flag,
                )?,
                "--course-archive" => once(&mut out.course, path(take()?, flag)?, flag)?,
                "--goal" => once(&mut out.goal, goal(take()?)?, flag)?,
                "--course-file" => {
                    once(&mut out.course_file, number(&take()?, 1..=4, flag)?, flag)?
                }
                "--entrance" => once(&mut out.entrance, number(&take()?, 0..=255, flag)?, flag)?,
                "--save-in" => once(&mut out.save, path(take()?, flag)?, flag)?,
                "--save-slot" => once(&mut out.save_slot, number(&take()?, 1..=3, flag)?, flag)?,
                "--out-save" => once(&mut out.out_save, path(take()?, flag)?, flag)?,
                "--tileset" => {
                    let slot = number(&take()?, 0..=3, flag)?;
                    once(
                        &mut out.tilesets[slot],
                        path(take()?, flag)?,
                        "tileset slot",
                    )?;
                }
                _ => return Err(format!("unknown native option {flag}")),
            }
        }
        let archive_options = out.goal.is_some()
            || out.course_file.is_some()
            || out.entrance.is_some()
            || out.save.is_some()
            || out.tilesets.iter().any(Option::is_some);
        match out.course {
            None if archive_options => {
                return Err("course options and --save-in require --course-archive".into())
            }
            Some(_) if out.goal.is_none() => {
                return Err("--course-archive requires --goal X,Y,W,H".into())
            }
            _ => (),
        }
        Ok(out)
    }

    fn validate_paths(&self) -> Result<(), String> {
        for (flag, file) in [
            ("--course-archive", self.course.as_ref()),
            ("--save-in", self.save.as_ref()),
        ]
        .into_iter()
        .chain(
            self.tilesets
                .iter()
                .map(|file| ("--tileset", file.as_ref())),
        ) {
            if let Some(file) = file.filter(|file| !file.is_file()) {
                return Err(format!("{flag} is not a file: {}", file.display()));
            }
        }
        if let Some(file) = &self.out_save {
            if file
                .try_exists()
                .map_err(|e| format!("{}: {e}", file.display()))?
            {
                return Err(format!("--out-save already exists: {}", file.display()));
            }
            if file
                .parent()
                .is_some_and(|dir| !dir.as_os_str().is_empty() && !dir.is_dir())
            {
                return Err(format!(
                    "--out-save parent folder is missing: {}",
                    file.display()
                ));
            }
        }
        Ok(())
    }

    fn arguments(&self, ticks: usize) -> Vec<OsString> {
        let mut args = vec!["--ticks".into(), ticks.to_string().into()];
        if self.course.is_none() {
            args.push("--headless-demo".into());
        }
        for (flag, value) in [
            (
                "--course-archive",
                self.course.clone().map(PathBuf::into_os_string),
            ),
            ("--goal", self.goal.clone()),
            (
                "--course-file",
                self.course_file.map(|n| n.to_string().into()),
            ),
            ("--entrance", self.entrance.map(|n| n.to_string().into())),
            ("--save-in", self.save.clone().map(PathBuf::into_os_string)),
            ("--save-slot", self.save_slot.map(|n| n.to_string().into())),
            (
                "--out-save",
                self.out_save.clone().map(PathBuf::into_os_string),
            ),
        ] {
            if let Some(value) = value {
                args.extend([flag.into(), value]);
            }
        }
        for (slot, file) in self.tilesets.iter().enumerate() {
            if let Some(file) = file {
                args.extend([
                    "--tileset".into(),
                    slot.to_string().into(),
                    file.as_os_str().to_owned(),
                ]);
            }
        }
        args
    }
}

fn command(exe: &Path) -> Command {
    let mut command = Command::new(exe);
    command.stdin(Stdio::null());
    launch::no_console(&mut command);
    command
}

fn probe_output(stdout: &[u8], success: bool) -> Result<(), String> {
    let value: Value = serde_json::from_slice(stdout)
        .map_err(|_| "the native engine did not emit its benchmark summary")?;
    if !success || value["mode"] != "benchmark" || value["ticks"] != 1 {
        return Err("the native engine did not complete a one-tick benchmark".into());
    }
    Ok(())
}

fn engine_help(exe: &Path) -> Result<String, String> {
    if !exe.is_file() {
        return Err(format!(
            "native engine executable is missing: {}",
            exe.display()
        ));
    }
    let output = command(exe)
        .arg("--help")
        .output()
        .map_err(|e| e.to_string())?;
    let help = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    if !output.status.success() || !has_flag(&help, "--headless-demo") {
        return Err("the executable did not advertise the standalone native CLI".into());
    }
    Ok(help)
}

fn has_flag(help: &str, flag: &str) -> bool {
    help.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .any(|word| word == flag)
}

fn check_options(help: &str, args: &[OsString]) -> Result<(), String> {
    for flag in args
        .iter()
        .filter_map(|arg| arg.to_str())
        .filter(|arg| arg.starts_with("--"))
    {
        if !has_flag(help, flag) {
            return Err(format!(
                "the installed native engine does not support {flag}"
            ));
        }
    }
    Ok(())
}

fn probe(exe: &Path) -> Result<(), String> {
    let output = command(exe)
        .args(["--benchmark-ticks", "1"])
        .output()
        .map_err(|e| e.to_string())?;
    probe_output(&output.stdout, output.status.success()).map_err(|error| {
        let stderr = String::from_utf8_lossy(&output.stderr);
        match stderr.lines().find(|line| !line.trim().is_empty()) {
            Some(detail) => format!("{error}: {detail}"),
            None => error,
        }
    })
}

pub(super) fn readiness(exe: &Path) -> Value {
    readiness_for(exe, &Request::default().arguments(1))
}

fn readiness_for(exe: &Path, args: &[OsString]) -> Value {
    let help = engine_help(exe);
    let options = help.as_ref().ok().map(|help| {
        json!({
            "course_archive": has_flag(help, "--course-archive"),
            "input_save": has_flag(help, "--save-in"),
            "output_save": has_flag(help, "--out-save"),
            "save_slot": has_flag(help, "--save-slot"),
        })
    });
    let error = help
        .and_then(|help| {
            check_options(&help, args)?;
            check_options(&help, &["--benchmark-ticks".into()])
        })
        .and_then(|()| probe(exe))
        .err();
    json!({
        "schema_version": 1,
        "mode": "zero_wii_ram_native_engine",
        "executable": exe.display().to_string(),
        "passed": error.is_none(),
        "error": error,
        "options": options,
    })
}

pub(super) fn run(args: impl Iterator<Item = OsString>, probe_only: bool) -> ExitCode {
    let request = match Request::parse(args).and_then(|request| {
        request.validate_paths()?;
        if !probe_only && request.ticks.is_none() {
            return Err("--native-run requires --ticks".into());
        }
        Ok(request)
    }) {
        Ok(request) => request,
        Err(error) => {
            eprintln!("native target: {error}\n{OPTIONS}");
            return ExitCode::from(2);
        }
    };
    let store = Store::load(
        request
            .root
            .clone()
            .unwrap_or_else(port_update::install_dir),
    );
    let exe = store.native_exe();
    let args = request.arguments(request.ticks.unwrap_or(1));
    if probe_only {
        let report = readiness_for(&exe, &args);
        println!("{report:#}");
        return if report["passed"] == true {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let help = match engine_help(&exe) {
        Ok(help) => help,
        Err(error) => {
            eprintln!("native target: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = check_options(&help, &args) {
        eprintln!("native target: {error}");
        return ExitCode::from(2);
    }
    match command(&exe).args(args).status() {
        Ok(status) => status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .map_or(ExitCode::FAILURE, ExitCode::from),
        Err(error) => {
            eprintln!("{}: {error}", exe.display());
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Request, String> {
        Request::parse(args.iter().copied().map(OsString::from))
    }

    #[test]
    fn default_run_uses_the_standalone_headless_mode() {
        let config = parse(&["--ticks", "2"]).unwrap();
        assert_eq!(config.arguments(2), ["--ticks", "2", "--headless-demo"]);
    }

    #[test]
    fn native_course_launch_forwards_the_original_paths_and_values() {
        let config = parse(&[
            "--root",
            "install dir",
            "--course-archive",
            "course folder/test.arc",
            "--goal",
            "1,2,3,4",
            "--course-file",
            "4",
            "--entrance",
            "0",
            "--tileset",
            "3",
            "tiles arc",
            "--save-slot",
            "3",
            "--save-in",
            "initial.sav",
            "--out-save",
            "new.sav",
        ])
        .unwrap();
        assert_eq!(config.root.as_deref(), Some(Path::new("install dir")));
        assert_eq!(
            config.arguments(3),
            [
                "--ticks",
                "3",
                "--course-archive",
                "course folder/test.arc",
                "--goal",
                "1,2,3,4",
                "--course-file",
                "4",
                "--entrance",
                "0",
                "--save-in",
                "initial.sav",
                "--save-slot",
                "3",
                "--out-save",
                "new.sav",
                "--tileset",
                "3",
                "tiles arc",
            ],
        );
    }

    #[test]
    fn course_and_input_save_options_require_an_archive() {
        for args in [
            &["--goal", "0,0,1,1"][..],
            &["--course-file", "1"],
            &["--tileset", "0", "tile.arc"],
            &["--save-in", "slot.sav"],
            &["--course-archive", "course.arc"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn invalid_save_slot_course_file_and_entrance_ranges_are_rejected() {
        for (flag, value) in [
            ("--save-slot", "0"),
            ("--save-slot", "4"),
            ("--ticks", "0"),
            ("--course-file", "5"),
            ("--entrance", "256"),
        ] {
            let error = parse(&[
                "--course-archive",
                "level.arc",
                "--goal",
                "0,0,1,1",
                flag,
                value,
            ])
            .err()
            .unwrap();
            assert!(error.starts_with(flag), "{error}");
        }
        assert!(parse(&["--tileset", "4", "file.arc"])
            .err()
            .unwrap()
            .starts_with("--tileset"));
    }

    #[test]
    fn invalid_rectangles_and_overflowing_goals_are_rejected() {
        for rect in ["1,2,3", "0,0,0,3", "NaN,0,1,1", "3e38,0,3e38,1"] {
            assert!(parse(&["--course-archive", "c.arc", "--goal", rect]).is_err());
        }
    }

    #[test]
    fn duplicate_save_roots_and_tilesets_are_errors() {
        assert!(parse(&["--save-slot", "1", "--save-slot", "2"]).is_err());
        assert!(parse(&["--root", "a", "--root", "b"]).is_err());
        assert!(parse(&[
            "--course-archive",
            "a",
            "--goal",
            "0,0,1,1",
            "--tileset",
            "0",
            "b",
            "--tileset",
            "0",
            "c"
        ])
        .is_err());
    }

    #[test]
    fn native_output_validates_missing_inputs_and_preserves_existing_files() {
        let root = std::env::temp_dir().join(format!("native-target-paths-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let file = root.join("keep");
        std::fs::write(&file, b"untouched").unwrap();
        let mut arguments = Request {
            course: Some(file.clone()),
            out_save: Some(file.clone()),
            ..Default::default()
        };
        assert!(arguments
            .validate_paths()
            .unwrap_err()
            .contains("already exists"));
        assert_eq!(std::fs::read(&file).unwrap(), b"untouched");
        arguments.out_save = Some(root.join("missing/output.sav"));
        assert!(arguments
            .validate_paths()
            .unwrap_err()
            .contains("parent folder"));
        arguments.out_save = None;
        arguments.save = Some(root.join("missing.sav"));
        assert!(arguments
            .validate_paths()
            .unwrap_err()
            .contains("--save-in"));
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn readiness_requires_a_successful_one_tick_benchmark() {
        assert!(probe_output(br#"{"mode":"benchmark","ticks":1}"#, true).is_ok());
        assert!(probe_output(br#"{"mode":"benchmark","ticks":0}"#, true).is_err());
        assert!(probe_output(br#"{"mode":"benchmark","ticks":1}"#, false).is_err());
        assert!(probe_output(b"unrelated executable", true).is_err());
    }

    #[test]
    fn older_engines_can_run_the_demo_but_cannot_select_a_save_slot() {
        let help = "native-nsmbw --headless-demo --ticks N [--save-slot-info]";
        let demo = Request::default().arguments(1);
        assert!(check_options(help, &demo).is_ok());
        let selected = parse(&["--save-slot", "2"]).unwrap().arguments(1);
        assert_eq!(
            check_options(help, &selected).unwrap_err(),
            "the installed native engine does not support --save-slot",
        );
        assert!(check_options(
            "native-nsmbw --headless-demo --ticks N [--save-slot 1..3]",
            &selected
        )
        .is_ok());
    }

    #[test]
    fn help_requires_each_requested_course_flag_independently() {
        let args = parse(&[
            "--course-archive",
            "c.arc",
            "--goal",
            "0,0,1,1",
            "--save-in",
            "save",
        ])
        .unwrap()
        .arguments(1);
        let help = "--course-archive PATH --goal X,Y,W,H --ticks N";
        assert!(check_options(help, &args)
            .unwrap_err()
            .ends_with("--save-in"));
    }

    #[test]
    fn missing_native_engine_has_a_structured_failure() {
        let path = std::env::temp_dir().join(format!("missing-engine-{}.exe", std::process::id()));
        let report = readiness(&path);
        assert_eq!(report["mode"], "zero_wii_ram_native_engine");
        assert_eq!(report["passed"], false);
        assert!(report["error"]
            .as_str()
            .unwrap()
            .contains("executable is missing"));
    }
}
