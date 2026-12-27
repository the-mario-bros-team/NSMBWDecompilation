//! The NSMBW port's launcher (Windows): pick a version of the game, point it
//! at your own extracted copy, and play. Each version keeps its own game
//! folder, settings and saves. See `store.rs` for what is kept where and
//! `versions.toml` for the versions.
//!
//! With Skip Launcher on, starting the launcher starts the game straight
//! away; holding Shift (or Back on an Xbox controller) while it starts
//! shows the launcher again.

// No console window of its own (a build with debug assertions keeps one).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod banner;
mod cpu;
mod diagnostics;
mod dialogs;
mod disc;
mod draw;
mod gameart;
mod gamebg;
mod launch;
mod nav;
mod native_target;
mod scene;
mod screen_main;
mod screen_settings;
mod screen_setup;
mod screen_switch;
mod store;
mod versions;

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

const USAGE: &str = "usage: nsmbw-launcher [--launcher] [--root <folder>] [<game folder or disc image>]
                      [--script <frame>:<move>,...] [--shot <frame>:<file.png>]... [--frames <n>] [--size <w>x<h>]
  --launcher         show the launcher even when Skip Launcher is on (as holding Shift does)
  --disc-health [--json|--toml] <path>  report retail disc identity, file table, and asset health
  --diagnostics-json <path> [--root <folder>]  export selected-version readiness
  --readiness-json <path> [--root <folder>]  export a PASS/WARN/FAIL release checklist
  --native-probe [--root <folder>] [native options]  check the standalone engine and launch arguments
  --native-run --ticks <n> [--root <folder>] [native options]  run the standalone engine
                     modes: --headless-demo, --boss-demo, --campaign-soak, --course-arc <path>
                     options: --save-slot <1..3>, --multiplayer <1..4>, --verify-determinism, --summary-json <path>
  --root <folder>    where the launcher keeps everything and looks for nsmbw-port.exe
                     (default: the folder nsmbw-launcher.exe is in)
  --ir-pointer       enable Wii Remote aiming for this launch
  --controller-profile <player>:<configured|swap-jump-run>
                     override a gamepad profile for player 1..4 (repeatable)
  <path>             a game folder or a disc image (ISO, WBFS, RVZ, WIA, ...) to use, as if dropped
                     on the window (Windows' Open with passes the file this way)
  for tests, as nsmbw-port's --press and --shot:
  --script <moves>   controller moves at given frames: up down left right a b x y start lb rb,
                     and the mouse: point@<x>x<y>, click@<x>x<y> (the window is 720 units tall)
  --shot <f>:<png>   save the window's picture at frame f (repeatable)
  --frames <n>       close after n frames
  --size <w>x<h>     the window's size";

struct Args {
    launcher: bool,
    root: PathBuf,
    script: Vec<(u64, nav::Scripted)>,
    shots: Vec<(u64, PathBuf)>,
    frames: Option<u64>,
    size: [f32; 2],
    open: Option<PathBuf>,
    input_args: Vec<String>,
}

fn parse_args(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut args = Args {
        launcher: false,
        root: port_update::install_dir(),
        script: Vec::new(),
        shots: Vec::new(),
        frames: None,
        size: [1280.0, 720.0],
        open: None,
        input_args: Vec::new(),
    };
    while let Some(a) = it.next() {
        match a.as_str() {
            "--launcher" => args.launcher = true,
            "--ir-pointer" => args.input_args.push(a),
            "--controller-profile" => {
                let value = it
                    .next()
                    .ok_or("--controller-profile needs <player>:<profile>")?;
                let (player, profile) = value
                    .split_once(':')
                    .ok_or("--controller-profile needs <player>:<profile>")?;
                if !player.parse::<usize>().is_ok_and(|p| (1..=4).contains(&p))
                    || !matches!(profile, "configured" | "swap-jump-run")
                {
                    return Err(
                        "--controller-profile needs player 1..4 and configured or swap-jump-run"
                            .into(),
                    );
                }
                args.input_args.extend([a, value]);
            }
            "--root" => args.root = it.next().ok_or("--root needs a folder")?.into(),
            "--script" => args.script.extend(nav::parse_script(&it.next().ok_or("--script needs moves")?)?),
            "--shot" => {
                let v = it.next().ok_or("--shot needs <frame>:<file.png>")?;
                let (f, p) = v.split_once(':').ok_or(format!("--shot {v}: expected <frame>:<file.png>"))?;
                args.shots.push((f.parse().map_err(|_| format!("--shot {v}: bad frame"))?, PathBuf::from(p)));
            }
            "--frames" => args.frames = Some(it.next().and_then(|n| n.parse().ok()).ok_or("--frames needs a number")?),
            "--size" => {
                let v = it.next().ok_or("--size needs <w>x<h>")?;
                let size = v.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?]));
                args.size = size.ok_or(format!("--size {v}: expected <w>x<h>"))?;
            }
            other if !other.starts_with("--") && args.open.is_none() => args.open = Some(PathBuf::from(other)),
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(args)
}

/// Skip Launcher: starts the selected version's game without showing the
/// launcher. `Ok` when the game is running; `Err` says why the launcher has
/// to show itself after all.
fn skip_to_game(root: &std::path::Path, input_args: &[String]) -> Result<(), (String, String)> {
    let mut store = store::Store::load(root.to_path_buf());
    let (versions, _) = versions::load(root);
    let version = versions.iter().find(|v| v.id == store.state.selected).unwrap_or(&versions[0]);
    let title = format!("{} could not start", version.title);
    let mut child =
        launch::start(&store, version, &versions, input_args).map_err(|e| (title.clone(), e))?;
    let started = Instant::now();

    // The launcher's screen is not shown, so the update check is made here:
    // a release found now makes the launcher show itself once, next time.
    let config = port_update::Config::load(root);
    if config.enabled {
        if let Ok(port_update::Status::Available(release)) = port_update::check(&config) {
            if release.version != store.state.update_told {
                store.state.update_pending = release.version;
                store.save();
            }
        }
    }

    // A game that stops at once (a moved folder, a missing file) is not
    // left unexplained.
    loop {
        match child.try_wait() {
            Ok(Some(status)) if !status.success() => {
                let tail = launch::log_tail(&store.version_dir(version));
                let said = if tail.is_empty() { String::new() } else { format!(" It said:\n{tail}") };
                return Err((title, format!("The game closed as soon as it started.{said}")));
            }
            Ok(Some(_)) => return Ok(()),
            _ if started.elapsed() > Duration::from_millis(1500) => return Ok(()),
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// Says what went wrong where a player sees it: the launcher has no console.
fn fail(text: &str) -> ExitCode {
    eprintln!("{text}");
    rfd::MessageDialog::new().set_title("NSMBW Port Launcher").set_description(text).set_level(rfd::MessageLevel::Error).show();
    ExitCode::FAILURE
}

fn disc_health_args(args: impl Iterator<Item = OsString>) -> Option<(PathBuf, Option<disc::Export>)> {
    let mut path = None;
    let mut format = None;
    for arg in args {
        let selected = match arg.to_str() {
            Some("--json") => Some(disc::Export::Json),
            Some("--toml") => Some(disc::Export::Toml),
            Some(arg) if arg.starts_with("--") => return None,
            _ => {
                if path.replace(PathBuf::from(arg)).is_some() {
                    return None;
                }
                None
            }
        };
        if let Some(selected) = selected {
            if format.replace(selected).is_some() {
                return None;
            }
        }
    }
    Some((path?, format))
}

fn disc_health(args: impl Iterator<Item = OsString>) -> ExitCode {
    let Some((path, format)) = disc_health_args(args) else {
        eprintln!("usage: nsmbw-launcher --disc-health [--json|--toml] <extracted-folder|disc-image>");
        return ExitCode::from(2);
    };
    let report = disc::check_health(&path);
    if let Some(format) = format {
        match report.export(format) {
            Ok(output) => println!("{output}"),
            Err(error) => {
                eprintln!("disc health: {error}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        for (level, line) in report.lines {
            let label = match level {
                disc::Level::Ok => "OK",
                disc::Level::Fail => "FAIL",
            };
            println!("{label:4} {line}");
        }
        if let Some(error) = report.error {
            eprintln!("disc health: {error}");
        }
    }
    if report.passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn main() -> ExitCode {
    let mut command = std::env::args_os().skip(1);
    match command.next().as_deref().and_then(|arg| arg.to_str()) {
        Some("--disc-health") => return disc_health(command),
        Some("--diagnostics-json") => return diagnostics::run(command, false),
        Some("--readiness-json") => return diagnostics::run(command, true),
        Some("--native-probe") => return native_target::run(command, true),
        Some("--native-run") => return native_target::run(command, false),
        _ => (),
    }
    if std::env::args().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = std::fs::create_dir_all(&args.root) {
        return fail(&format!("The launcher's folder cannot be used.
{}: {e}", args.root.display()));
    }

    let mut notice = None;
    let state = store::Store::load(args.root.clone()).state;
    // A release found during the last skipped start is shown first.
    if state.skip_launcher && state.update_pending.is_empty() && !args.launcher && args.open.is_none() && !launch::shift_held() && !launch::pad_back_held() {
        match skip_to_game(&args.root, &args.input_args) {
            Ok(()) => return ExitCode::SUCCESS,
            Err(why) => notice = Some(why),
        }
    }

    let (versions, _) = versions::load(&args.root);
    let icon = scene::render(&versions[0].theme.scene, 64, 64);
    let viewport = egui::ViewportBuilder::default()
        .with_title("NSMBW Port Launcher")
        .with_inner_size(args.size)
        .with_min_inner_size([960.0, 540.0])
        .with_icon(egui::IconData { rgba: icon.pixels.iter().flat_map(|c| c.to_array()).collect(), width: 64, height: 64 });
    let native = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    let options = app::Options { root: args.root, script: args.script, shots: args.shots, frames: args.frames, notice, open: args.open, input_args: args.input_args };
    match eframe::run_native("nsmbw-launcher", native, Box::new(move |cc| Ok(Box::new(app::App::new(cc, options))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(&format!("The launcher's window could not be opened: {e}

The game can still be started without it: nsmbw-port.exe --game <your game folder>.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_flags_reach_the_frontend_command() {
        let args = parse_args(
            ["--ir-pointer", "--controller-profile", "4:swap-jump-run"]
                .into_iter()
                .map(str::to_string),
        )
        .unwrap();
        let options = ["--controller-profile".into(), "4:configured".into()];
        let command = launch::frontend_command(
            std::path::Path::new("nsmbw-port.exe"),
            std::path::Path::new("game folder"),
            std::path::Path::new("version"),
            &options,
            &args.input_args,
        );
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [
                "--game",
                "game folder",
                "--controller-profile",
                "4:configured",
                "--ir-pointer",
                "--controller-profile",
                "4:swap-jump-run",
            ]
        );
        for invalid in ["0:configured", "5:configured", "2:unknown", "2"] {
            assert!(parse_args(
                ["--controller-profile", invalid]
                    .into_iter()
                    .map(str::to_string)
            )
            .is_err());
        }
    }

    #[test]
    fn disc_health_cli_accepts_text_json_and_toml() {
        let parse = |args: &[&str]| disc_health_args(args.iter().copied().map(OsString::from));
        let path = PathBuf::from("my disc.rvz");
        assert_eq!(parse(&["my disc.rvz"]), Some((path.clone(), None)));
        assert_eq!(parse(&["--json", "my disc.rvz"]), Some((path.clone(), Some(disc::Export::Json))));
        assert_eq!(parse(&["my disc.rvz", "--json"]), Some((path.clone(), Some(disc::Export::Json))));
        assert_eq!(parse(&["--toml", "my disc.rvz"]), Some((path, Some(disc::Export::Toml))));
    }

    #[test]
    fn disc_health_cli_rejects_ambiguous_and_missing_paths() {
        let parse = |args: &[&str]| disc_health_args(args.iter().copied().map(OsString::from));
        for args in [&[][..], &["--json"], &["--unknown", "game"], &["one", "two"], &["--json", "game", "--json"], &["--json", "game", "--toml"]] {
            assert!(parse(args).is_none(), "{args:?}");
        }
    }
}
