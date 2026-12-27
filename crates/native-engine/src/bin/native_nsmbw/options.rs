use native_engine::{rasterizer::Resolution, replay::InputScript};
use native_runtime::{Aabb, Vec3};
use std::{ffi::OsString, path::PathBuf};

pub(super) const HELP: &str = "\
native-nsmbw --headless-demo --ticks N [--out-png PATH] [--out-wav PATH]
native-nsmbw --course-archive PATH --goal X,Y,W,H --ticks N
            [--tileset SLOT PATH] [--course-file N] [--entrance N] [--save-in PATH]
native-nsmbw --campaign-soak --ticks N
native-nsmbw --boss-demo --ticks N
native-nsmbw --benchmark-ticks N [--width W --height H]

Headless modes also accept --script PATH, --inputs SCRIPT, --width W --height H,
--out-png PATH, --out-wav PATH, --out-save PATH, --save-slot 1..3,
and --multiplayer 1..4.

Resolutions: 640x360 (default), 854x480, 1280x720.
Script: one action per tick: . idle, l left, r right, j jump,
L left+jump, R right+jump, b bubble, i interact. Ticks after the script are idle.
Script files also accept whitespace, # comments and repeats such as r*60.
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Demo,
    Boss,
    Archive,
    Campaign,
    Benchmark,
}

pub(super) struct Options {
    pub mode: Mode,
    pub ticks: usize,
    pub resolution: Resolution,
    pub png: Option<PathBuf>,
    pub wav: Option<PathBuf>,
    pub save_out: Option<PathBuf>,
    pub inputs: Option<InputScript>,
    pub script_path: Option<PathBuf>,
    pub archive: Option<ArchiveOptions>,
    pub save_slot: Option<u8>,
    pub players: u8,
}

pub(super) struct ArchiveOptions {
    pub path: PathBuf,
    pub goal: Aabb,
    pub tilesets: [Option<PathBuf>; 4],
    pub file: u8,
    pub entrance: Option<u8>,
    pub save_in: Option<PathBuf>,
}

pub(super) fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Option<Options>, String> {
    let (mut mode, mut demo_ticks, mut benchmark_ticks) = (None, None, None);
    let (mut width, mut height, mut png, mut wav, mut inputs) = (None, None, None, None, None);
    let (mut archive, mut goal, mut file, mut entrance, mut save_in) =
        (None, None, None, None, None);
    let (mut script_path, mut save_out) = (None, None);
    let (mut save_slot, mut players) = (None, None);
    let mut tilesets = [None, None, None, None];
    while let Some(arg) = args.next() {
        let flag = arg.to_str().ok_or("option name must be valid UTF-8")?;
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag {
            "--help" | "-h" => return Ok(None),
            "--headless-demo" => once(&mut mode, Mode::Demo, flag)?,
            "--boss-demo" => once(&mut mode, Mode::Boss, flag)?,
            "--save-slot" => {
                let n = number(value()?, flag)?;
                if n > 3 {
                    return Err("save slot must be 1 through 3".into());
                }
                once(&mut save_slot, (n - 1) as u8, flag)?;
            }
            "--multiplayer" => {
                let n = number(value()?, flag)?;
                if n > 4 {
                    return Err("multiplayer must be 1 through 4".into());
                }
                once(&mut players, n as u8, flag)?;
            }
            "--campaign-soak" => once(&mut mode, Mode::Campaign, flag)?,
            "--course-archive" => {
                once(&mut mode, Mode::Archive, flag)?;
                archive = Some(PathBuf::from(value()?));
            }
            "--goal" => once(&mut goal, goal_region(value()?)?, flag)?,
            "--course-file" => {
                let n = number(value()?, flag)?;
                if n > 4 {
                    return Err("course file must be 1 through 4".into());
                }
                once(&mut file, n as u8, flag)?;
            }
            "--entrance" => {
                let n = value()?
                    .into_string()
                    .ok()
                    .and_then(|v| v.parse::<u8>().ok())
                    .ok_or("entrance must be 0 through 255")?;
                once(&mut entrance, n, flag)?;
            }
            "--tileset" => {
                let slot = value()?
                    .into_string()
                    .ok()
                    .and_then(|v| v.parse::<usize>().ok())
                    .and_then(|i| tilesets.get_mut(i))
                    .ok_or("tileset slot must be 0 through 3")?;
                once(slot, PathBuf::from(value()?), "tileset slot")?;
            }
            "--save-in" => once(&mut save_in, PathBuf::from(value()?), flag)?,
            "--benchmark-ticks" => {
                once(&mut mode, Mode::Benchmark, flag)?;
                once(&mut benchmark_ticks, number(value()?, flag)?, flag)?;
            }
            "--ticks" => once(&mut demo_ticks, number(value()?, flag)?, flag)?,
            "--width" => once(&mut width, number(value()?, flag)?, flag)?,
            "--height" => once(&mut height, number(value()?, flag)?, flag)?,
            "--out-png" => once(&mut png, PathBuf::from(value()?), flag)?,
            "--out-wav" => once(&mut wav, PathBuf::from(value()?), flag)?,
            "--out-save" => once(&mut save_out, PathBuf::from(value()?), flag)?,
            "--script" => once(&mut script_path, PathBuf::from(value()?), flag)?,
            "--inputs" => {
                let script = value()?
                    .into_string()
                    .map_err(|_| "input script must be ASCII")?
                    .into_bytes();
                if !script.iter().all(|b| b".lrjLRbi".contains(b)) {
                    return Err("inputs must use only . l r j L R b i".into());
                }
                let script = std::str::from_utf8(&script)
                    .map_err(|_| "input script must be ASCII")?
                    .parse()
                    .map_err(|err: native_engine::replay::ScriptError| err.to_string())?;
                once(&mut inputs, script, flag)?;
            }
            _ => return Err(format!("unknown option {flag}")),
        }
    }
    let mode = mode
        .ok_or("choose --headless-demo, --course-archive, --campaign-soak or --benchmark-ticks")?;
    if inputs.is_some() && script_path.is_some() {
        return Err("choose --inputs or --script".into());
    }
    let archive = if let Some(path) = archive {
        Some(ArchiveOptions {
            path,
            goal: goal.ok_or("--course-archive requires --goal X,Y,W,H")?,
            tilesets,
            file: file.unwrap_or(1),
            entrance,
            save_in,
        })
    } else {
        if goal.is_some()
            || file.is_some()
            || entrance.is_some()
            || save_in.is_some()
            || tilesets.iter().any(Option::is_some)
        {
            return Err("archive options require --course-archive".into());
        }
        None
    };
    let ticks = match mode {
        Mode::Demo => demo_ticks.ok_or("--headless-demo requires --ticks")?,
        Mode::Boss | Mode::Archive | Mode::Campaign => {
            demo_ticks.ok_or("headless mode requires --ticks")?
        }
        Mode::Benchmark => {
            if demo_ticks.is_some()
                || png.is_some()
                || wav.is_some()
                || inputs.is_some()
                || script_path.is_some()
                || save_out.is_some()
                || save_slot.is_some()
                || players.is_some()
            {
                return Err("benchmark accepts only a tick count and optional resolution".into());
            }
            benchmark_ticks.ok_or("--benchmark-ticks requires a count")?
        }
    };
    let resolution = match (width, height) {
        (None, None) | (Some(640), Some(360)) => Resolution::R640x360,
        (Some(854), Some(480)) => Resolution::R854x480,
        (Some(1280), Some(720)) => Resolution::R1280x720,
        (None, _) | (_, None) => return Err("provide --width and --height together".into()),
        _ => return Err("unsupported resolution, see --help".into()),
    };
    if png.is_some() && png == wav {
        return Err("PNG and WAV must use different paths".into());
    }
    if save_out.is_some() && (save_out == png || save_out == wav) {
        return Err("save and media must use different paths".into());
    }
    Ok(Some(Options {
        mode,
        ticks,
        resolution,
        png,
        wav,
        inputs,
        save_out,
        script_path,
        archive,
        save_slot,
        players: players.unwrap_or(1),
    }))
}

fn goal_region(value: OsString) -> Result<Aabb, String> {
    let parse = || {
        let values: Vec<f32> = value
            .to_str()?
            .split(',')
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        let [x, y, width, height] = values[..] else {
            return None;
        };
        let [right, top] = [x + width, y + height];
        if width <= 0.0
            || height <= 0.0
            || ![x, y, right, top].into_iter().all(f32::is_finite)
            || right <= x
            || top <= y
        {
            return None;
        }
        Some(Aabb {
            min: Vec3 { x, y, z: -1.0 },
            max: Vec3 {
                x: right,
                y: top,
                z: 1.0,
            },
        })
    };
    parse().ok_or_else(|| "goal needs finite X,Y and positive W,H".into())
}

fn once<T>(slot: &mut Option<T>, value: T, flag: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("{flag} or its mode was specified twice"));
    }
    *slot = Some(value);
    Ok(())
}

fn number(value: OsString, flag: &str) -> Result<usize, String> {
    value
        .to_str()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .ok_or_else(|| format!("{flag} requires a positive integer"))
}
