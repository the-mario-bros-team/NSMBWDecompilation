use native_engine::rasterizer::Resolution;
use std::{ffi::OsString, path::PathBuf};

pub(super) const HELP: &str = "\
native-nsmbw --headless-demo --ticks N [--out-png PATH] [--out-wav PATH]
            [--width W --height H] [--inputs SCRIPT]
native-nsmbw --benchmark-ticks N [--width W --height H]

Resolutions: 640x360 (default), 854x480, 1280x720.
Script: one action per tick: . idle, l left, r right, j jump,
L left+jump, R right+jump. Ticks after the script are idle.
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Demo,
    Benchmark,
}

pub(super) struct Options {
    pub mode: Mode,
    pub ticks: usize,
    pub resolution: Resolution,
    pub png: Option<PathBuf>,
    pub wav: Option<PathBuf>,
    pub inputs: Option<Vec<u8>>,
}

pub(super) fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Option<Options>, String> {
    let (mut mode, mut demo_ticks, mut benchmark_ticks) = (None, None, None);
    let (mut width, mut height, mut png, mut wav, mut inputs) = (None, None, None, None, None);
    while let Some(arg) = args.next() {
        let flag = arg.to_str().ok_or("option name must be valid UTF-8")?;
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag {
            "--help" | "-h" => return Ok(None),
            "--headless-demo" => once(&mut mode, Mode::Demo, flag)?,
            "--benchmark-ticks" => {
                once(&mut mode, Mode::Benchmark, flag)?;
                once(&mut benchmark_ticks, number(value()?, flag)?, flag)?;
            }
            "--ticks" => once(&mut demo_ticks, number(value()?, flag)?, flag)?,
            "--width" => once(&mut width, number(value()?, flag)?, flag)?,
            "--height" => once(&mut height, number(value()?, flag)?, flag)?,
            "--out-png" => once(&mut png, PathBuf::from(value()?), flag)?,
            "--out-wav" => once(&mut wav, PathBuf::from(value()?), flag)?,
            "--inputs" => {
                let script = value()?
                    .into_string()
                    .map_err(|_| "input script must be ASCII")?
                    .into_bytes();
                if !script.iter().all(|b| b".lrjLR".contains(b)) {
                    return Err("inputs must use only . l r j L R".into());
                }
                once(&mut inputs, script, flag)?;
            }
            _ => return Err(format!("unknown option {flag}")),
        }
    }
    let mode = mode.ok_or("choose --headless-demo or --benchmark-ticks")?;
    let ticks = match mode {
        Mode::Demo => demo_ticks.ok_or("--headless-demo requires --ticks")?,
        Mode::Benchmark => {
            if demo_ticks.is_some() || png.is_some() || wav.is_some() || inputs.is_some() {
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
    Ok(Some(Options {
        mode,
        ticks,
        resolution,
        png,
        wav,
        inputs,
    }))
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
