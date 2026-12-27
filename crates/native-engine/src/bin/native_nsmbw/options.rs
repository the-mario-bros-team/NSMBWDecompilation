use native_engine::{rasterizer::Resolution, replay::InputScript};
use native_runtime::{Aabb, Vec3};
use native_ui::accessibility::HudPalette;
use std::{ffi::OsString, path::PathBuf};

pub(super) const HELP: &str = "\
native-nsmbw --headless-demo --ticks N [--out-png PATH] [--out-wav PATH]
native-nsmbw --course-arc PATH --ticks N [--goal X,Y,W,H] [--actor-profiles PATH] [--actor-rules PATH]
            [--tileset SLOT PATH] [--course-file N] [--entrance N] [--save-in PATH] [--area-links PATH]
native-nsmbw --audit-course-actors PATH [--actor-profiles PATH] [--actor-rules PATH] [--summary-json PATH]
native-nsmbw --author-course OUTPUT [--blueprint-source PATH] [--ticks N] [--inputs SCRIPT]
native-nsmbw --validate-authored-course PATH [--ticks N] [--inputs SCRIPT]
native-nsmbw --audit-retail GAME-DIR [--ticks N]
native-nsmbw --play-retail-course GAME-DIR STAGE [--ticks N]
native-nsmbw --validate-pack PATH [--tileset SLOT PATH] [--actor-profiles PATH] [--actor-rules PATH]
native-nsmbw --campaign-soak --ticks N
native-nsmbw --full-suite-smoke [--ticks N] [--out-png PATH] [--out-wav PATH]
native-nsmbw --boss-demo --ticks N
native-nsmbw --boss-rush [--ticks N] [--low-gravity] [--time-attack] [--ironman]
native-nsmbw --benchmark-ticks N [--width W --height H]
native-nsmbw --benchmark-campaign [--ticks N] [--width W --height H]

Headless modes also accept --script PATH, --press-file PATH, --inputs SCRIPT, --width W --height H,
--out-png PATH, --out-ppm PATH, --out-wav PATH, --out-music-wav PATH, --out-sfx-wav PATH,
--bgm PATH, --victory-fanfare PATH, --castle-fanfare PATH, --debug-osd, --menu-motion,
--out-save PATH, --save-slot 1..3,
--screenshot-tick N (1-based), --speedrun, --ghost-replay PATH,
--hud-palette standard|high-contrast|colorblind, --sound-captions, and --multiplayer 1..4.\nRecord or play a party input file with --record-replay PATH, --play-replay PATH or --verify-replay PATH.\nSet an optional unsigned --seed N for rendering and the replay trace.\nUse --verify-determinism to compare a second run and --summary-json PATH to save the report.

Resolutions: 640x360 (default), 854x480, 1280x720, 1920x1080.
Script: one action per tick: . idle, l left, r right, j jump,
L left+jump, R right+jump, b bubble, i interact, s ability, c crouch, p ground pound.\nTicks after the script are idle.
Script files also accept whitespace, # comments and repeats such as r*60.
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Demo,
    Boss,
    BossRush,
    Archive,
    ActorAudit,
    ValidatePack,
    AuditRetail,
    RetailCourse,
    AuthorCourse,
    ValidateCourse,
    Campaign,
    FullSuite,
    Benchmark,
    CampaignBenchmark,
}

pub(super) struct Options {
    pub mode: Mode,
    pub ticks: Option<usize>,
    pub resolution: Resolution,
    pub png: Option<PathBuf>,
    pub ppm: Option<PathBuf>,
    pub screenshot_tick: Option<usize>,
    pub speedrun: bool,
    pub ghost_replay: Option<PathBuf>,
    pub challenges: native_engine::ChallengeRules,
    pub hud_palette: HudPalette,
    pub sound_captions: bool,
    pub wav: Option<PathBuf>,
    pub music_wav: Option<PathBuf>,
    pub sfx_wav: Option<PathBuf>,
    pub bgm: Option<PathBuf>,
    pub victory_fanfare: Option<PathBuf>,
    pub castle_fanfare: Option<PathBuf>,
    pub debug_osd: bool,
    pub menu_motion: bool,
    pub force_press: bool,
    pub save_out: Option<PathBuf>,
    pub inputs: Option<InputScript>,
    pub script_path: Option<PathBuf>,
    pub archive: Option<ArchiveOptions>,
    pub actor_audit: Option<PathBuf>,
    pub blueprint: Option<PathBuf>,
    pub blueprint_source: Option<PathBuf>,
    pub extraction: Option<native_runtime::disc::DiscLayout>,
    pub actor_rules: Option<PathBuf>,
    pub actor_profiles: Option<PathBuf>,
    pub save_slot: Option<u8>,
    pub players: Option<u8>,
    pub record_replay: Option<PathBuf>,
    pub play_replay: Option<PathBuf>,
    pub verify_determinism: bool,
    pub strict_replay: bool,
    pub seed: Option<u64>,
    pub summary_json: Option<PathBuf>,
}

#[derive(Clone)]
pub(super) struct ArchiveOptions {
    pub path: PathBuf,
    pub goal: Option<Aabb>,
    pub tilesets: [Option<PathBuf>; 4],
    pub file: Option<u8>,
    pub entrance: Option<u8>,
    pub save_in: Option<PathBuf>,
    pub area_links: Option<PathBuf>,
    pub extraction: Option<native_runtime::disc::DiscLayout>,
}

pub(super) fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Option<Options>, String> {
    let (mut mode, mut demo_ticks, mut benchmark_ticks) = (None, None, None);
    let (mut width, mut height, mut png, mut wav, mut inputs) = (None, None, None, None, None);
    let (mut archive, mut goal, mut file, mut entrance, mut save_in) =
        (None, None, None, None, None);
    let (mut script_path, mut save_out) = (None, None);
    let (mut music_wav, mut sfx_wav, mut bgm, mut victory_fanfare, mut castle_fanfare) =
        (None, None, None, None, None);
    let (mut debug_osd, mut menu_motion, mut force_press) = (false, false, false);
    let (mut save_slot, mut players) = (None, None);
    let (mut actor_audit, mut actor_rules, mut actor_profiles) = (None, None, None);
    let (mut ppm, mut screenshot_tick, mut ghost_replay, mut palette) = (None, None, None, None);
    let (mut speedrun, mut sound_captions) = (false, false);
    let mut challenges = native_engine::ChallengeRules::default();
    let (mut record_replay, mut play_replay, mut summary_json) = (None, None, None);
    let (mut verify_determinism, mut archive_requires_goal, mut strict_replay) =
        (false, false, false);
    let (mut area_links, mut seed) = (None, None);
    let mut tilesets = [None, None, None, None];
    let mut extraction = None;
    let (mut blueprint, mut blueprint_source) = (None, None);
    while let Some(arg) = args.next() {
        let flag = arg.to_str().ok_or("option name must be valid UTF-8")?;
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag {
            "--help" | "-h" => return Ok(None),
            "--headless-demo" => once(&mut mode, Mode::Demo, flag)?,
            "--boss-demo" => once(&mut mode, Mode::Boss, flag)?,
            "--boss-rush" => once(&mut mode, Mode::BossRush, flag)?,
            "--low-gravity" => challenges.low_gravity = true,
            "--time-attack" => challenges.countdown = true,
            "--ironman" => challenges.ironman = true,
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
            "--audit-course-actors" => {
                once(&mut mode, Mode::ActorAudit, flag)?;
                actor_audit = Some(PathBuf::from(value()?));
            }
            "--actor-rules" => once(&mut actor_rules, PathBuf::from(value()?), flag)?,
            "--actor-profiles" => once(&mut actor_profiles, PathBuf::from(value()?), flag)?,
            "--benchmark-campaign" => once(&mut mode, Mode::CampaignBenchmark, flag)?,
            "--validate-pack" => {
                once(&mut mode, Mode::ValidatePack, flag)?;
                archive = Some(PathBuf::from(value()?));
            }
            "--author-course" | "--validate-authored-course" => {
                once(
                    &mut mode,
                    if flag == "--author-course" {
                        Mode::AuthorCourse
                    } else {
                        Mode::ValidateCourse
                    },
                    flag,
                )?;
                blueprint = Some(PathBuf::from(value()?));
            }
            "--blueprint-source" => once(&mut blueprint_source, PathBuf::from(value()?), flag)?,
            "--audit-retail" | "--play-retail-course" => {
                let play = flag == "--play-retail-course";
                once(
                    &mut mode,
                    if play {
                        Mode::RetailCourse
                    } else {
                        Mode::AuditRetail
                    },
                    flag,
                )?;
                let root = PathBuf::from(value()?);
                let disc = native_runtime::disc::DiscLayout::open(&root)
                    .map_err(|error| error.to_string())?;
                if play {
                    let stage = value()?
                        .into_string()
                        .map_err(|_| "stage name must be UTF-8")?;
                    archive = Some(disc.stage_path(&stage).map_err(|error| error.to_string())?);
                }
                extraction = Some(disc);
            }
            "--campaign-soak" => once(&mut mode, Mode::Campaign, flag)?,
            "--full-suite-smoke" => once(&mut mode, Mode::FullSuite, flag)?,
            "--course-archive" | "--course-arc" => {
                once(&mut mode, Mode::Archive, flag)?;
                archive = Some(PathBuf::from(value()?));
                archive_requires_goal = flag == "--course-archive";
            }
            "--record-replay" => once(&mut record_replay, PathBuf::from(value()?), flag)?,
            "--play-replay" | "--verify-replay" => {
                once(&mut play_replay, PathBuf::from(value()?), flag)?;
                if flag == "--verify-replay" {
                    verify_determinism = true;
                    strict_replay = true;
                }
            }
            "--area-links" => once(&mut area_links, PathBuf::from(value()?), flag)?,
            "--seed" => {
                let n = value()?
                    .to_str()
                    .and_then(|text| text.parse::<u64>().ok())
                    .ok_or("--seed requires an unsigned 64-bit integer")?;
                once(&mut seed, n, flag)?;
            }
            "--summary-json" => once(&mut summary_json, PathBuf::from(value()?), flag)?,
            "--verify-determinism" => verify_determinism = true,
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
            "--out-ppm" => once(&mut ppm, PathBuf::from(value()?), flag)?,
            "--screenshot-tick" => once(&mut screenshot_tick, number(value()?, flag)?, flag)?,
            "--speedrun" => speedrun = true,
            "--ghost-replay" => once(&mut ghost_replay, PathBuf::from(value()?), flag)?,
            "--sound-captions" => sound_captions = true,
            "--hud-palette" => {
                let style = match value()?.to_str() {
                    Some("standard") => HudPalette::Standard,
                    Some("high-contrast") => HudPalette::HighContrast,
                    Some("colorblind") => HudPalette::Colorblind,
                    _ => return Err("unknown HUD palette".into()),
                };
                once(&mut palette, style, flag)?;
            }
            "--out-wav" => once(&mut wav, PathBuf::from(value()?), flag)?,
            "--out-save" => once(&mut save_out, PathBuf::from(value()?), flag)?,
            "--script" | "--press-file" => {
                once(&mut script_path, PathBuf::from(value()?), flag)?;
                force_press = flag == "--press-file";
            }
            "--out-music-wav" => once(&mut music_wav, PathBuf::from(value()?), flag)?,
            "--out-sfx-wav" => once(&mut sfx_wav, PathBuf::from(value()?), flag)?,
            "--bgm" => once(&mut bgm, PathBuf::from(value()?), flag)?,
            "--victory-fanfare" => once(&mut victory_fanfare, PathBuf::from(value()?), flag)?,
            "--castle-fanfare" => once(&mut castle_fanfare, PathBuf::from(value()?), flag)?,
            "--debug-osd" => debug_osd = true,
            "--menu-motion" => menu_motion = true,
            "--inputs" => {
                let script = value()?
                    .into_string()
                    .map_err(|_| "input script must be ASCII")?
                    .into_bytes();
                if !script.iter().all(|b| b".lrjLRbiscp".contains(b)) {
                    return Err("inputs must use only . l r j L R b i s c p".into());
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
        .or_else(|| play_replay.as_ref().map(|_| Mode::Demo))
        .ok_or("choose --headless-demo, --course-archive, --campaign-soak, --full-suite-smoke or --benchmark-ticks or --benchmark-campaign")?;
    if actor_rules.is_some()
        && !matches!(
            mode,
            Mode::Archive
                | Mode::ActorAudit
                | Mode::ValidatePack
                | Mode::AuditRetail
                | Mode::RetailCourse
        )
    {
        return Err("actor rules require an authored archive or actor audit".into());
    }
    if actor_profiles.is_some()
        && !matches!(
            mode,
            Mode::Archive
                | Mode::ActorAudit
                | Mode::ValidatePack
                | Mode::AuditRetail
                | Mode::RetailCourse
        )
    {
        return Err("actor profiles require an authored archive or actor audit".into());
    }
    if challenges != native_engine::ChallengeRules::default()
        && !matches!(
            mode,
            Mode::Demo
                | Mode::Boss
                | Mode::BossRush
                | Mode::Archive
                | Mode::Campaign
                | Mode::RetailCourse
        )
    {
        return Err(
            "challenge modifiers require a playable course, campaign soak, or boss rush".into(),
        );
    }
    if blueprint_source.is_some() && mode != Mode::AuthorCourse {
        return Err("--blueprint-source requires --author-course".into());
    }
    if mode == Mode::FullSuite {
        if inputs.is_some() || script_path.is_some() {
            return Err("full suite uses its built-in controls or a recorded replay".into());
        }
        verify_determinism = true;
    }
    if play_replay.is_some()
        && (inputs.is_some() || script_path.is_some() || record_replay.is_some())
    {
        return Err("replay playback cannot be combined with script input or recording".into());
    }
    if inputs.is_some() && script_path.is_some() {
        return Err("choose --inputs or --script".into());
    }
    if ghost_replay.is_some()
        && !matches!(
            mode,
            Mode::Demo | Mode::Boss | Mode::Archive | Mode::RetailCourse
        )
    {
        return Err("ghost replay requires a single playable course".into());
    }
    if screenshot_tick.is_some() && png.is_none() && ppm.is_none() {
        return Err("screenshot tick requires PNG or PPM output".into());
    }
    if matches!(
        mode,
        Mode::ActorAudit
            | Mode::ValidatePack
            | Mode::AuditRetail
            | Mode::Benchmark
            | Mode::CampaignBenchmark
    ) && (ppm.is_some()
        || speedrun
        || ghost_replay.is_some()
        || palette.is_some()
        || sound_captions)
    {
        return Err("presentation options require a playable run".into());
    }
    if mode == Mode::ValidatePack
        && (file.is_some()
            || entrance.is_some()
            || goal.is_some()
            || save_in.is_some()
            || area_links.is_some())
    {
        return Err(
            "pack validation uses every file's authored entry and does not accept course overrides"
                .into(),
        );
    }
    let links_input = area_links.clone();
    let archive = if let Some(path) = archive {
        if archive_requires_goal && goal.is_none() {
            return Err("--course-archive requires --goal X,Y,W,H".into());
        }
        Some(ArchiveOptions {
            path,
            goal,
            tilesets,
            file: file.or(archive_requires_goal.then_some(1)),
            entrance,
            save_in,
            area_links,
            extraction: extraction.clone(),
        })
    } else {
        if goal.is_some()
            || file.is_some()
            || entrance.is_some()
            || save_in.is_some()
            || area_links.is_some()
            || tilesets.iter().any(Option::is_some)
        {
            return Err("archive options require --course-archive".into());
        }
        None
    };
    if (music_wav.is_some()
        || sfx_wav.is_some()
        || bgm.is_some()
        || victory_fanfare.is_some()
        || castle_fanfare.is_some()
        || debug_osd
        || menu_motion)
        && matches!(
            mode,
            Mode::AuditRetail
                | Mode::ActorAudit
                | Mode::ValidatePack
                | Mode::AuthorCourse
                | Mode::ValidateCourse
                | Mode::Benchmark
                | Mode::CampaignBenchmark
        )
    {
        return Err("audio stems, stream inputs and overlays require a playable run".into());
    }
    let ticks = match mode {
        Mode::Demo if play_replay.is_none() => {
            Some(demo_ticks.ok_or("--headless-demo requires --ticks")?)
        }
        Mode::Boss | Mode::Archive | Mode::Campaign if play_replay.is_none() => {
            Some(demo_ticks.ok_or("headless mode requires --ticks")?)
        }
        Mode::RetailCourse if play_replay.is_none() => demo_ticks.or(Some(180)),
        Mode::AuthorCourse | Mode::ValidateCourse => {
            if players.is_some()
                || save_slot.is_some()
                || script_path.is_some()
                || record_replay.is_some()
                || play_replay.is_some()
                || verify_determinism
                || seed.is_some()
                || png.is_some()
                || ppm.is_some()
                || wav.is_some()
                || save_out.is_some()
                || width.is_some()
                || height.is_some()
                || speedrun
                || palette.is_some()
                || sound_captions
            {
                return Err("course blueprints accept a source, tick budget, compact inputs, and JSON output".into());
            }
            demo_ticks.or(Some(120))
        }
        Mode::AuditRetail => {
            if players.is_some()
                || save_slot.is_some()
                || inputs.is_some()
                || script_path.is_some()
                || record_replay.is_some()
                || play_replay.is_some()
                || verify_determinism
                || seed.is_some()
                || png.is_some()
                || wav.is_some()
                || save_out.is_some()
                || width.is_some()
                || height.is_some()
            {
                return Err(
                    "retail audit accepts only a tick budget, actor manifests, and summary output"
                        .into(),
                );
            }
            demo_ticks
        }
        Mode::BossRush if play_replay.is_none() => demo_ticks.or(Some(super::boss_rush::TICKS)),
        Mode::FullSuite if play_replay.is_none() => {
            demo_ticks.or(Some(super::full_suite::DEFAULT_TICKS))
        }
        Mode::Demo
        | Mode::Boss
        | Mode::BossRush
        | Mode::Archive
        | Mode::Campaign
        | Mode::FullSuite
        | Mode::RetailCourse => demo_ticks,
        Mode::ActorAudit | Mode::ValidatePack => {
            if demo_ticks.is_some()
                || players.is_some()
                || save_slot.is_some()
                || inputs.is_some()
                || script_path.is_some()
                || record_replay.is_some()
                || play_replay.is_some()
                || verify_determinism
                || seed.is_some()
                || png.is_some()
                || wav.is_some()
                || save_out.is_some()
                || width.is_some()
                || height.is_some()
            {
                return Err(if mode == Mode::ActorAudit {
                    "actor audit only accepts an optional rules file, profile aliases, and JSON output"
                } else {
                    "pack validation only accepts authored assets, optional rules, profile aliases, and JSON output"
                }.into());
            }
            None
        }
        Mode::Benchmark | Mode::CampaignBenchmark => {
            if (mode == Mode::Benchmark && demo_ticks.is_some())
                || png.is_some()
                || wav.is_some()
                || inputs.is_some()
                || script_path.is_some()
                || save_out.is_some()
                || save_slot.is_some()
                || players.is_some()
                || record_replay.is_some()
                || play_replay.is_some()
                || verify_determinism
                || seed.is_some()
            {
                return Err("benchmark accepts only a tick count and optional resolution".into());
            }
            if mode == Mode::CampaignBenchmark {
                demo_ticks.or(Some(super::full_suite::DEFAULT_TICKS))
            } else {
                Some(benchmark_ticks.ok_or("--benchmark-ticks requires a count")?)
            }
        }
    };
    let resolution = match (width, height) {
        (None, None) | (Some(640), Some(360)) => Resolution::R640x360,
        (Some(854), Some(480)) => Resolution::R854x480,
        (Some(1280), Some(720)) => Resolution::R1280x720,
        (Some(1920), Some(1080)) => Resolution::R1920x1080,
        (None, _) | (_, None) => return Err("provide --width and --height together".into()),
        _ => return Err("unsupported resolution, see --help".into()),
    };
    if png.is_some() && png == wav {
        return Err("PNG and WAV must use different paths".into());
    }
    if save_out.is_some() && (save_out == png || save_out == wav) {
        return Err("save and media must use different paths".into());
    }
    let outputs: Vec<_> = [
        &png,
        &ppm,
        &wav,
        &music_wav,
        &sfx_wav,
        &save_out,
        &record_replay,
        &summary_json,
    ]
    .into_iter()
    .flatten()
    .collect();
    for (i, path) in outputs.iter().enumerate() {
        if outputs[..i].contains(path)
            || [&bgm, &victory_fanfare, &castle_fanfare]
                .into_iter()
                .any(|input| input.as_ref() == Some(*path))
            || play_replay.as_ref() == Some(*path)
            || script_path.as_ref() == Some(*path)
            || actor_rules.as_ref() == Some(*path)
            || actor_profiles.as_ref() == Some(*path)
            || actor_audit.as_ref() == Some(*path)
            || ghost_replay.as_ref() == Some(*path)
            || blueprint.as_ref() == Some(*path)
            || blueprint_source.as_ref() == Some(*path)
            || archive
                .as_ref()
                .is_some_and(|archive| &archive.path == *path)
            || links_input.as_ref() == Some(*path)
        {
            return Err("input and output files need distinct paths".into());
        }
    }
    Ok(Some(Options {
        mode,
        ticks,
        resolution,
        png,
        ppm,
        screenshot_tick,
        speedrun,
        ghost_replay,
        challenges,
        hud_palette: palette.unwrap_or_default(),
        sound_captions,
        wav,
        music_wav,
        sfx_wav,
        bgm,
        victory_fanfare,
        castle_fanfare,
        debug_osd,
        menu_motion,
        force_press,
        inputs,
        save_out,
        script_path,
        archive,
        actor_audit,
        blueprint,
        blueprint_source,
        extraction,
        actor_rules,
        actor_profiles,
        save_slot,
        players,
        record_replay,
        play_replay,
        verify_determinism,
        strict_replay,
        seed,
        summary_json,
    }))
}

pub(super) fn goal_region(value: OsString) -> Result<Aabb, String> {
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
