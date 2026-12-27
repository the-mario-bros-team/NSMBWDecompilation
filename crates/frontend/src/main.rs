//! NSMBW Rust port — frontend binary (docs/PORT_PLAN.md).
//!
//! - default: runs the game in a window (interpreter, hardware and IOS HLE,
//!   GX decoded and drawn through Vulkan, Direct3D 12 or Direct3D 11).
//! - `--check` validates the extracted game folder against the analysed image.
//! - `--boot` boots `main.dol` without a window and reports progress.

mod audio;
mod bench;
mod boot;
mod capture_parity;
mod click;
// The processor check before main (Windows x86-64 only).
#[cfg(all(windows, target_arch = "x86_64"))]
mod cpu_guard;
mod e1_stream_binding;
mod efb_hash;
mod emu;
mod gameplay;
mod gamefiles;
mod gfx;
mod mods;
mod native_assets;
mod overlay;
mod perf;
mod play;
mod probe;
mod practice;
mod replay;
mod save_backup;
mod say;
#[cfg(test)]
mod sdk_lockstep;
mod settings;
mod stretch;
mod ui;
mod win;

// Online multiplayer and finding rooms: shared with the Android app.
use netplay::{lan, net};

use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

const USAGE: &str = "usage: nsmbw-port [--check | --boot [--steps <n>]] [--game <folder>] [--frames <n>] [--screenshot <file.png>]
                   [--fps <30|60>] [--vsync | --no-vsync] [--fullscreen] [--scale <n|native>] [--unpaced]
                   [--renderer <auto|vulkan|d3d12|d3d11>]
                   [--press <frame>:<buttons>[:<frames>]]... [--shot <frame>:<file.png>]... [--trace-ios] [--profile-guest]
       nsmbw-port --replay <log.dff> [--frame <n>] [--scale <n>] [--renderer <r>] [--screenshot <png>] [--compare <png>] [--min-psnr <dB>]
nsmbw-port --check-parity <reference.log> <reference.wav> <candidate.log> <candidate.wav>
nsmbw-port --check-parity-dir <suite-dir> [--json]
nsmbw-port --bench-compare <baseline.json> <candidate.json> [--json]
nsmbw-port --phase4-native-check [--json] <disc-dir|layout.arc|file.brlyt|file.brlan> [...] [--save <path>]
  (no mode)          run the game in a window (display settings from settings.toml; F1 lists the hotkeys)
  --replay <log.dff> play a Dolphin FIFO log headless, capture a frame (default the last), compare by PSNR (default 30 dB)
  --check-parity     compare completed headless --hash-efb / --wav captures; the candidate must report native AX blocks
  --check-parity-dir compare each scene subfolder's reference.log, reference.wav, candidate.log and candidate.wav
                     and write a TOML report to stdout
  --bench-compare   write benchmark deltas as JSON, exit 1 for a regression or missing timing
  --phase4-native-check  audit native assets in an extracted disc or individual layout files
                       --json adds per-asset SHA-256 fingerprints and integrity results
  --check            validate the extracted game folder and exit
  --boot             boot main.dol without a window and report progress (default limit 500M guest cycles)
  --steps <n>        guest-cycle limit for --boot (instructions plus idle time skipped)
  --game <folder>    extracted disc (holds sys/ and files/); default: game_dir in port.toml, else ./game
  --frames <n>       exit after presenting n frames and print the debug layer's summary (validation errors)
  --screenshot <png> with --frames: save the last frame's XFB
  --fps <30|60>      60 shows native fields; 30 shows every other field
                     (the game always runs at 59.94)
  --vsync, --no-vsync  wait for the display's refresh, or not
  --fullscreen       borderless fullscreen (F11 toggles)
  --scale <n|native> EFB resolution: 0.5..8 times 480 lines, or the window's height
  --renderer <r>     auto (Vulkan, else Direct3D 12, else Direct3D 11), vulkan, d3d12 or d3d11 (Direct3D: Windows)
  --gpu-vertex-pull  use GPU GX vertices for native Direct3D windowed rendering if the startup probe passes
  --unpaced          run the game as fast as possible instead of 59.94 frames per second
  --press [p<k>:]<f>:<b>[:<n>]  hold Wii Remote k's (default 1) buttons b (a b 1 2 up down left right plus
                     minus home shake, joined with +; the remote's own D-pad) for n game frames (default 6)
                     from frame f; remotes 2-4 switch on at their first press (p2:<f>: with no buttons)
  --press-file <file>  presses from a file: <f>:<b>[:<n>] separated by spaces or lines, # comments
                       add ir=x,y to aim within the game picture (0..=1), or ir=off to hide it
  --ir-pointer       aim the Wii Remote with the mouse or right stick
  --controller-profile <player>:<configured|swap-jump-run>
                     select the gamepad bindings for player 1..4 (repeatable)
  --click <f>:<x>:<y>  click the game's picture after frame f, at (x, y) in layout units (456 high,
                     origin at the centre, y up), as a mouse click would (repeatable)
  --shot <f>:<png>   save game frame f's XFB (repeatable)
  --trace-ios        print every IOS request and the Bluetooth conversation
  --profile-guest    sample the guest PC and print the hottest functions at exit
  --log-fps          print frames shown and game speed once a second
  --bench-json <path>  write native field timing and game counters as JSON at exit
--bench-assert-fps <min_fps>  fail if measured output FPS is below the minimum
--bench-assert-zero-dropouts  fail if active playback reported dropouts or was not measured
  --perf <file.csv>  time every game frame (game thread, GX threads, render) into a CSV file, with
                     p50/p99/worst in the log every --perf-window frames (default 300) and at the end
  --perf-skip <list> leave out one draw category per window, in turn, to measure what it costs: none, all,
                     blend, depth, nodepth, tev2, tex2, indirect, copies (e.g. none,blend,tex2)
  --gx-inline        decode GX on the game thread instead of its own (slower; for comparisons)
  --watch-player     print the players' positions every 10 game frames (for scripting --press runs)
  --save-state <f>:<file>  save the whole machine at the start of game frame f (repeatable)
  --stop-on-save-state  with local --headless --frames and one --save-state: exit at the save
  --load-state <file>  start from a saved state (frame numbers carry on from it)
  --hash-every <n>   print a hash of guest RAM every n game frames
  --hash-gx          with --hash-every: also print a running digest of the GX output (what the renderer gets)
  --hash-efb         with --headless and nonzero --hash-every: render at 1x without guest feedback and hash
                     EFB color, EFB depth and the selected XFB after each sampled field
  --dump-ram <f>:<file>  write MEM1 then MEM2 to a file at the start of game frame f (repeatable)
  --view-player <n>  the main window shows player n (default 1; online: your own); other local players get their own windows
  --view-zoom <z>    with --view-player: show 1/z of the camera around the player (for testing)
  --game-camera      keep the game's own multiplayer camera instead of a box around every player (not online)
  --no-feedback      ignore EFB copies and snapshots from the renderer (deterministic when paced too)
  --host <port>      host an online game: you are player 1, others join at any time with --join
  --wait-join <f>    with --host: at game frame f, wait until someone joins (for scripted tests)
  --join <host>:<port>  join an online game in progress as the next free player
  --net-latency <ms> online: hold every message this machine sends for ms first (for testing long connections)
  --wav <file>       also write the sound the game plays (16-bit stereo, 32 kHz) to a WAV file
  --no-audio         no sound output (unpaced runs never play sound)
  --interpreter      do not run recompiled code (crates/game-recomp), only the interpreter
  --sdk-hooks <file> register Wii SDK replacements by address for an interpreted local run
  --native-ax-pcm16 use native AX for eligible PCM16 voices with linear or no SRC and report coverage
  --native-ax-adpcm use native AX for eligible ADPCM voices with linear or no SRC and report coverage
  --native-ax-pcm8  use native AX for eligible PCM8 voices with linear or no SRC and report coverage
  --native-ax-cubic-src  use native AX for eligible voices with cubic source conversion and report coverage
  --native-ax-direct-src2  read eligible AX voices directly when SRC is disabled and report coverage
  --native-ax-fixed-src1  use fixed-point linear SRC for eligible AX voices and report coverage
  --ax-main-dsp-coefficients <file>  use a 4096-byte DSP image for main AX polyphase SRC
  --ax-remote-dsp-coefficients <file>  use a 4096-byte DSP coefficient image for eligible Wii Remote voices
  --e1-stream-binding <file.toml>  queue a verified BRSTM ring copy in a local seeded interpreter run
  --inspect-e1-stream-binding <file.toml>  print the binding identity and expected copies, then exit
  --wide <w:h>       headless: draw the game's view that wide, as Ultrawide in a window of that shape does (lockstep checks)
  --headless         with --frames: no window or host input. Only --hash-efb initializes a renderer;
                     the guest receives no renderer feedback in either mode.
  --code-profile <file>  at exit, write every guest address a decoded block started at (input for ppc-recomp)
  --snap-to-sprites  local E1 headless test: move player 1 near live course actors and pulse inputs
  --snap-combat      with --snap-to-sprites: cycle power-ups and exercise combat inputs
  --snap-goal        with --snap-to-sprites: approach entrances and goal actors
  --snap-multiplayer --players <2..4>  exercise joined local players in a headless course
  --snap-worldmap    exercise the E1 map menu, inventory, Star Coins, save dialog, settings and world select
  --gx-trace <file> <first>:<count> <pc,pc,...>  record raw FIFO bursts and selected hex PCs in interpreter runs
  --gx-trace-ram <pc>:rN:<offset>:<bytes>  capture guest RAM at a watched GX PC (decimal offset and length, repeatable)
  --settings-buttons the game menus' Settings buttons in a scripted (--press) or headless run too
  --gameplay-options with --headless: settings.toml's Gameplay options, as a window has them (else all off);
                     with --press or --headless: player 1's character pick too (otherwise a player's game only)
  --course <w>-<l>[:<area>[:<entrance>]][:guide|:title|:hint=S|U|C|G]  when the game next starts a course, start this one instead
                                          (:guide: the Super Guide plays it from its recording;
                                          :title: a 4-player title attract demo, Replay/title/<w>-<l>_1..4.bin;
                                          :hint=<S|U|C|G>: a Hint Movie, Replay/otakara/<w>-<l>_<letter>_<players>.bin)
                     (numbered as Stage/WW-LL.arc; scripts/to-map.press enters World 1-1 from boot)
  flags override settings.toml for this run only";

struct Args {
    /// `--settings-buttons`.
    settings_buttons: bool,
    /// `--gameplay-options`.
    gameplay_options: bool,
    check: bool,
    boot: bool,
    steps: u64,
    frames: Option<u64>,
    screenshot: Option<PathBuf>,
    unpaced: bool,
    gpu_vertex_pull: bool,
    ir_pointer: bool,
    snap_to_sprites: bool,
    snap_combat: bool,
    snap_goal: bool,
    snap_worldmap: bool,
    snap_multiplayer: bool,
    players: Option<usize>,
    controller_profiles: [Option<bool>; input::PLAYERS],
    game: Option<PathBuf>,
    settings: settings::Settings,
    replay: Option<PathBuf>,
    frame: Option<usize>,
    compare: Option<PathBuf>,
    min_psnr: f64,
    script: Vec<emu::Press>,
    clicks: Vec<(u64, click::Click)>,
    shots: Vec<(u64, PathBuf)>,
    trace_ios: bool,
    profile: bool,
    log_fps: bool,
    perf: Option<perf::Options>,
    bench_json: Option<PathBuf>,
    bench_assertions: bench::Assertions,
    gx_inline: bool,
    watch_player: bool,
    save_states: Vec<(u64, PathBuf)>,
    stop_on_save_state: bool,
    load_state: Option<PathBuf>,
    hash_every: u64,
    hash_gx: bool,
    efb_hash_interval: Option<NonZeroU64>,
    no_feedback: bool,
    net: net::Mode,
    dump_ram: Vec<(u64, PathBuf)>,
    view_player: Option<usize>,
    view_zoom: f32,
    game_camera: bool,
    wav: Option<PathBuf>,
    no_audio: bool,
    code_profile: Option<PathBuf>,
    gx_trace: Option<emu::GxTraceOptions>,
    interpreter: bool,
    sdk_hooks: Option<PathBuf>,
    native_ax_pcm16: bool,
    native_ax_adpcm: bool,
    native_ax_pcm8: bool,
    native_ax_cubic_src: bool,
    native_ax_direct_src2: bool,
    native_ax_fixed_src1: bool,
    ax_main_dsp_coefficients: Option<PathBuf>,
    ax_remote_dsp_coefficients: Option<PathBuf>,
    e1_stream_binding: Option<PathBuf>,
    headless: bool,
    wide: Option<f32>,
    course: Option<emu::Course>,
}

/// `<world>-<level>[:<area>[:<entrance>]][:guide]`, numbered as the files in
/// `Stage/` (`3-24` is `Stage/03-24.arc`); entrance 255 is the default.
/// `guide` plays the course's Super Guide recording; `title` its title attract demo; `hint=<S|U|C|G>` its Hint Movie.
fn parse_course(v: &str) -> Result<emu::Course, String> {
    let bad = || format!("--course {v}: expected <world>-<level>[:<area>[:<entrance>]], e.g. 3-24");
    let (spec, guide) = match v.strip_suffix(":guide") {
        Some(rest) => (rest, true),
        None => (v, false),
    };
    let (spec, title) = match spec.strip_suffix(":title") {
        Some(rest) if !guide => (rest, true),
        Some(_) => return Err(bad()),
        None => (spec, false),
    };
    let (spec, hint) = match spec.rsplit_once(":hint=") {
        Some((rest, letter)) if !guide && !title => {
            let index = ["S", "U", "C", "G"].iter().position(|l| *l == letter).ok_or_else(bad)?;
            (rest, Some(index as u8))
        }
        Some(_) => return Err(bad()),
        None => (spec, None),
    };
    let mut parts = spec.split(':');
    let (w, l) = parts.next().and_then(|c| c.split_once('-')).ok_or_else(bad)?;
    let (world, level): (u8, u8) = (w.parse().map_err(|_| bad())?, l.parse().map_err(|_| bad())?);
    if !(1..=9).contains(&world) || !(1..=99).contains(&level) {
        return Err(bad());
    }
    let mut next = || parts.next().map(|n| n.parse::<u8>().map_err(|_| bad())).transpose();
    let (area, entrance) = (next()?, next()?);
    Ok(emu::Course { world: world - 1, level: level - 1, area, entrance, guide, hint, title })
}

/// `[p<n>:]<frame>:<buttons>[:<frames>]`
fn number<T: std::str::FromStr>(it: &mut impl Iterator<Item = String>, flag: &str) -> Result<T, String> {
    let v = it.next().ok_or(format!("{flag} needs a number"))?;
    v.parse().map_err(|_| format!("{flag}: not a number: {v}"))
}

fn parse_args() -> Result<Args, String> {
    let settings = settings::Settings::load(Path::new(settings::FILE));
    parse_args_from(std::env::args().skip(1), settings)
}

fn parse_gx_pc(pc: &str) -> Option<u32> {
    u32::from_str_radix(pc.strip_prefix("0x").unwrap_or(pc), 16)
        .ok()
        .filter(|pc| pc & 3 == 0)
}

fn parse_gx_trace(path: PathBuf, fields: &str, pcs: &str) -> Result<emu::GxTraceOptions, String> {
    let bad_fields = || "--gx-trace needs <first>:<count> with a positive field count".to_string();
    let (first, count) = fields.split_once(':').ok_or_else(bad_fields)?;
    let first: u64 = first.parse().map_err(|_| bad_fields())?;
    let count: u64 = count.parse().map_err(|_| bad_fields())?;
    let end = first
        .checked_add(count)
        .filter(|&end| end > first)
        .ok_or_else(bad_fields)?;
    let pcs = pcs
        .split(',')
        .map(|pc| {
            parse_gx_pc(pc).ok_or_else(|| format!("--gx-trace: invalid aligned hex PC '{pc}'"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(emu::GxTraceOptions {
        path,
        fields: first..end,
        pcs,
        ram_watches: Vec::new(),
    })
}

fn parse_gx_ram_watch(spec: &str) -> Result<hle_os::GxRamWatch, String> {
    let bad_watch =
        || format!("--gx-trace-ram '{spec}': expected hex-PC:r0-r31:signed-offset:1-65535-bytes");
    let parts: Vec<_> = spec.split(':').collect();
    let [pc, register, offset, size] = parts[..] else {
        return Err(bad_watch());
    };
    let pc = parse_gx_pc(pc).ok_or_else(bad_watch)?;
    let register = register
        .strip_prefix('r')
        .and_then(|n| n.parse().ok())
        .ok_or_else(bad_watch)?;
    let offset = offset.parse().map_err(|_| bad_watch())?;
    let size = size.parse().map_err(|_| bad_watch())?;
    hle_os::GxRamWatch::new(pc, register, offset, size).ok_or_else(bad_watch)
}

fn parse_args_from(
    mut it: impl Iterator<Item = String>,
    settings: settings::Settings,
) -> Result<Args, String> {
    let mut args = Args { settings_buttons: false, gameplay_options: false, check: false, boot: false, steps: 500_000_000, frames: None, screenshot: None, unpaced: false, gpu_vertex_pull: false, ir_pointer: false, snap_to_sprites: false, snap_combat: false, snap_goal: false, snap_worldmap: false, snap_multiplayer: false, players: None, controller_profiles: [None; input::PLAYERS], game: None, settings, replay: None, frame: None, compare: None, min_psnr: 30.0, script: Vec::new(), clicks: Vec::new(), shots: Vec::new(), trace_ios: false, profile: false, log_fps: false, perf: None, bench_json: None, bench_assertions: Default::default(), gx_inline: false, watch_player: false, save_states: Vec::new(), stop_on_save_state: false, load_state: None, hash_every: 0, hash_gx: false, efb_hash_interval: None, no_feedback: false, net: net::Mode::Off, dump_ram: Vec::new(), view_player: None, view_zoom: 1.0, game_camera: false, wav: None, no_audio: false, code_profile: None, gx_trace: None, interpreter: false, sdk_hooks: None, native_ax_pcm16: false, native_ax_adpcm: false, native_ax_pcm8: false, native_ax_cubic_src: false, native_ax_direct_src2: false, native_ax_fixed_src1: false, ax_main_dsp_coefficients: None, ax_remote_dsp_coefficients: None, e1_stream_binding: None, headless: false, wide: None, course: None };
    let mut hash_efb = false;
    let mut gx_ram_watches = Vec::new();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--check" => args.check = true,
            "--boot" => args.boot = true,
            "--steps" => args.steps = number(&mut it, "--steps")?,
            "--frames" => args.frames = Some(number(&mut it, "--frames")?),
            "--scale" => {
                let v = it.next().ok_or("--scale needs a number or native")?;
                args.settings.scale = if v == "native" { 0.0 } else { settings::clamp_scale(v.parse::<f32>().map_err(|_| format!("--scale: not a number: {v}"))?) };
            }
            "--fps" => {
                let v = it.next().ok_or("--fps needs a rate")?;
                args.settings.fps = settings::parse_fps(&v).ok_or(format!("--fps: 60 or 30, not {v}"))?;
            }
            "--vsync" => args.settings.vsync = true,
            "--no-vsync" => args.settings.vsync = false,
            "--fullscreen" => args.settings.fullscreen = true,
            "--renderer" => {
                let v = it.next().ok_or("--renderer needs auto, vulkan, d3d12 or d3d11")?;
                args.settings.renderer = settings::RendererChoice::parse(&v).ok_or(format!("--renderer: auto, vulkan, d3d12 or d3d11, not {v}"))?;
            }
            "--replay" => args.replay = Some(it.next().ok_or("--replay needs a .dff file")?.into()),
            "--frame" => args.frame = Some(number(&mut it, "--frame")?),
            "--compare" => args.compare = Some(it.next().ok_or("--compare needs a PNG")?.into()),
            "--min-psnr" => args.min_psnr = number(&mut it, "--min-psnr")?,
            "--screenshot" => args.screenshot = Some(it.next().ok_or("--screenshot needs a file")?.into()),
            "--unpaced" => args.unpaced = true,
            "--gpu-vertex-pull" => args.gpu_vertex_pull = true,
            "--trace-ios" => args.trace_ios = true,
            "--profile-guest" => args.profile = true,
            "--log-fps" => args.log_fps = true,
            "--bench-json" => {
                let path = it.next().filter(|path| !path.is_empty() && !path.starts_with("--")).ok_or("--bench-json needs a path")?;
                if args.bench_json.replace(path.into()).is_some() {
                    return Err("--bench-json can only be specified once".into());
                }
            }
            "--bench-assert-fps" => {
                let min: f64 = number(&mut it, "--bench-assert-fps")?;
                if !min.is_finite() || min <= 0.0 {
                    return Err("--bench-assert-fps needs a positive finite FPS".into());
                }
                if args.bench_assertions.min_fps.replace(min).is_some() {
                    return Err("--bench-assert-fps can only be specified once".into());
                }
            }
            "--bench-assert-zero-dropouts" => {
                if std::mem::replace(&mut args.bench_assertions.zero_dropouts, true) {
                    return Err("--bench-assert-zero-dropouts can only be specified once".into());
                }
            }
            "--perf" => args.perf.get_or_insert_with(Default::default).csv = Some(it.next().ok_or("--perf needs a CSV file")?.into()),
            "--perf-skip" => args.perf.get_or_insert_with(Default::default).skip = perf::Skip::parse_list(&it.next().ok_or("--perf-skip needs categories")?)?,
            "--perf-window" => args.perf.get_or_insert_with(Default::default).window = number(&mut it, "--perf-window")?,
            "--gx-inline" => args.gx_inline = true,
            "--watch-player" => args.watch_player = true,
            "--wav" => args.wav = Some(it.next().ok_or("--wav needs a file")?.into()),
            "--no-audio" => args.no_audio = true,
            "--ir-pointer" => args.ir_pointer = true,
            "--snap-to-sprites" => args.snap_to_sprites = true,
            "--snap-combat" => args.snap_combat = true,
            "--snap-goal" => args.snap_goal = true,
            "--snap-worldmap" => args.snap_worldmap = true,
            "--snap-multiplayer" => args.snap_multiplayer = true,
            "--players" => {
                let value = it.next().ok_or("--players needs 2, 3 or 4")?;
                args.players = Some(value.parse::<usize>().ok()
                    .filter(|n| (2..=input::PLAYERS).contains(n))
                    .ok_or("--players needs 2, 3 or 4")?);
            }
            "--controller-profile" => {
                let value = it
                    .next()
                    .ok_or("--controller-profile needs <player>:<profile>")?;
                let (player, profile) = value
                    .split_once(':')
                    .ok_or("--controller-profile needs <player>:<profile>")?;
                let slot = player
                    .parse::<usize>()
                    .ok()
                    .filter(|p| (1..=input::PLAYERS).contains(p))
                    .ok_or("--controller-profile player must be 1..4")?
                    - 1;
                args.controller_profiles[slot] = Some(match profile {
                    "configured" => false,
                    "swap-jump-run" => true,
                    _ => {
                        return Err(
                            "--controller-profile expects configured or swap-jump-run".into()
                        )
                    }
                });
            }
            "--interpreter" => args.interpreter = true,
            "--sdk-hooks" => args.sdk_hooks = Some(it.next().ok_or("--sdk-hooks needs a file")?.into()),
            "--native-ax-pcm16" => args.native_ax_pcm16 = true,
            "--native-ax-adpcm" => args.native_ax_adpcm = true,
            "--native-ax-pcm8" => args.native_ax_pcm8 = true,
            "--native-ax-cubic-src" => args.native_ax_cubic_src = true,
            "--native-ax-direct-src2" => args.native_ax_direct_src2 = true,
            "--native-ax-fixed-src1" => args.native_ax_fixed_src1 = true,
            "--ax-main-dsp-coefficients" => {
                args.ax_main_dsp_coefficients = Some(
                    it.next()
                        .ok_or("--ax-main-dsp-coefficients needs a file")?
                        .into(),
                );
            }
            "--ax-remote-dsp-coefficients" => {
                args.ax_remote_dsp_coefficients = Some(
                    it.next()
                        .ok_or("--ax-remote-dsp-coefficients needs a file")?
                        .into(),
                );
            }
            "--e1-stream-binding" => {
                let path = it.next().ok_or("--e1-stream-binding needs a file")?;
                if args.e1_stream_binding.replace(path.into()).is_some() {
                    return Err("--e1-stream-binding accepts one binding per run".into());
                }
            }
            "--wide" => {
                let v = it.next().ok_or("--wide needs <w:h>")?;
                let ratio = match v.split_once(':') {
                    Some((w, h)) => w.parse::<f32>().ok().zip(h.parse::<f32>().ok()).map(|(w, h)| w / h),
                    None => v.parse::<f32>().ok(),
                };
                args.wide = Some(ratio.filter(|r| r.is_finite() && (1.0..=5.0).contains(r)).ok_or(format!("--wide: expected <w:h> such as 21:9, not {v}"))?);
            }
            "--settings-buttons" => args.settings_buttons = true,
            "--gameplay-options" => args.gameplay_options = true,
            "--headless" => args.headless = true,
            "--code-profile" => args.code_profile = Some(it.next().ok_or("--code-profile needs a file")?.into()),
            "--gx-trace" => {
                let path = it.next().ok_or("--gx-trace needs an output file")?.into();
                let fields = it.next().ok_or("--gx-trace needs <first>:<count>")?;
                let pcs = it.next().ok_or("--gx-trace needs comma-separated hex PCs")?;
                args.gx_trace = Some(parse_gx_trace(path, &fields, &pcs)?);
            }
            "--gx-trace-ram" => {
                let spec = it.next().ok_or("--gx-trace-ram needs <pc>:rN:<offset>:<bytes>")?;
                gx_ram_watches.push(parse_gx_ram_watch(&spec)?);
            }
            "--click" => {
                let v = it.next().ok_or("--click needs <frame>:<x>:<y>")?;
                let n: Vec<&str> = v.split(':').collect();
                let bad = || format!("--click {v}: expected <frame>:<x>:<y>");
                let [f, x, y] = n[..] else { return Err(bad()) };
                let c = click::Click { x: x.parse().map_err(|_| bad())?, y: y.parse().map_err(|_| bad())?, half_width: 228.0 * 16.0 / 9.0 };
                args.clicks.push((f.parse().map_err(|_| bad())?, c));
            }
            "--press" => args.script.push(emu::parse_press(&it.next().ok_or("--press needs <frame>:<buttons>")?)?),
            "--press-file" => {
                let path = it.next().ok_or("--press-file needs a file")?;
                let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
                args.script.extend(emu::parse_script(&text)?);
            }
            "--save-state" => {
                let v = it.next().ok_or("--save-state needs <frame>:<file>")?;
                let (f, p) = v.split_once(':').ok_or(format!("--save-state {v}: expected <frame>:<file>"))?;
                args.save_states.push((f.parse().map_err(|_| format!("--save-state {v}: bad frame"))?, PathBuf::from(p)));
            }
            "--stop-on-save-state" => args.stop_on_save_state = true,
            "--dump-ram" => {
                let v = it.next().ok_or("--dump-ram needs <frame>:<file>")?;
                let (f, p) = v.split_once(':').ok_or(format!("--dump-ram {v}: expected <frame>:<file>"))?;
                args.dump_ram.push((f.parse().map_err(|_| format!("--dump-ram {v}: bad frame"))?, PathBuf::from(p)));
            }
            "--view-player" => {
                let n: usize = number(&mut it, "--view-player")?;
                if !(1..=4).contains(&n) {
                    return Err("--view-player: 1..4".into());
                }
                args.view_player = Some(n - 1);
            }
            "--view-zoom" => args.view_zoom = number(&mut it, "--view-zoom")?,
            "--game-camera" => args.game_camera = true,
            "--load-state" => args.load_state = Some(it.next().ok_or("--load-state needs a file")?.into()),
            "--hash-every" => args.hash_every = number(&mut it, "--hash-every")?,
            "--hash-gx" => args.hash_gx = true,
            "--hash-efb" => hash_efb = true,
            "--no-feedback" => args.no_feedback = true,
            "--host" => {
                let wait_join = match &args.net {
                    net::Mode::Host { wait_join, .. } => *wait_join,
                    _ => None,
                };
                args.net = net::Mode::Host { port: number(&mut it, "--host")?, wait_join };
            }
            "--wait-join" => {
                let f = number(&mut it, "--wait-join")?;
                args.net = match args.net {
                    net::Mode::Host { port, .. } => net::Mode::Host { port, wait_join: Some(f) },
                    _ => return Err("--wait-join comes after --host".into()),
                };
            }
            "--join" => args.net = net::Mode::Join { addr: it.next().ok_or("--join needs <host>:<port>")? },
            "--net-latency" => net::LATENCY_MS.store(number(&mut it, "--net-latency")?, std::sync::atomic::Ordering::Relaxed),
            "--shot" => {
                let v = it.next().ok_or("--shot needs <frame>:<file.png>")?;
                let (f, p) = v.split_once(':').ok_or(format!("--shot {v}: expected <frame>:<file.png>"))?;
                args.shots.push((f.parse().map_err(|_| format!("--shot {v}: bad frame"))?, PathBuf::from(p)));
            }
            "--game" => {
                let path = it.next().filter(|path| !path.trim().is_empty() && !path.starts_with("--")).ok_or("--game needs a folder")?;
                args.game = Some(path.into());
            }
            "--course" => args.course = Some(parse_course(&it.next().ok_or("--course needs <world>-<level>")?)?),
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    if args.bench_json.is_some() && (args.check || args.boot || args.replay.is_some()) {
        return Err("--bench-json requires a headless or windowed game run".into());
    }
    if args.bench_assertions.enabled() && (args.check || args.boot || args.replay.is_some()) {
        return Err("benchmark assertions require a headless or windowed game run".into());
    }
    if args.screenshot.is_some() && args.frames.is_none() && args.replay.is_none() {
        return Err("--screenshot needs --frames".into());
    }
    if args.headless && (args.frames.is_none() || args.screenshot.is_some() || !args.shots.is_empty()) {
        return Err("--headless needs --frames, and draws no screenshots".into());
    }
    if args.snap_combat && !args.snap_to_sprites {
        return Err("--snap-combat requires --snap-to-sprites".into());
    }
    if args.snap_goal && !args.snap_to_sprites {
        return Err("--snap-goal requires --snap-to-sprites".into());
    }
    if args.snap_multiplayer && (!args.snap_to_sprites || args.players.is_none()) {
        return Err("--snap-multiplayer requires --snap-to-sprites and --players 2..4".into());
    }
    if args.players.is_some() && !args.snap_multiplayer {
        return Err("--players requires --snap-multiplayer".into());
    }
    if args.snap_to_sprites
        && (!args.headless || args.check || args.boot || args.replay.is_some()
            || !matches!(args.net, net::Mode::Off) || args.course.is_some_and(|course| course.guide || course.title || course.hint.is_some()))
    {
        return Err("--snap-to-sprites requires a local --headless course run with --frames and no Super Guide".into());
    }
    if args.snap_worldmap
        && (!args.headless || args.check || args.boot || args.replay.is_some()
            || !matches!(args.net, net::Mode::Off))
    {
        return Err("--snap-worldmap requires a local --headless game run with --frames".into());
    }
    if args.stop_on_save_state
        && (!args.headless
            || args.check
            || args.boot
            || args.replay.is_some()
            || !matches!(args.net, net::Mode::Off)
            || args.save_states.len() != 1)
    {
        return Err(
            "--stop-on-save-state requires a local --headless run with --frames and one --save-state".into(),
        );
    }
    if hash_efb {
        if !args.headless || args.check || args.boot || args.replay.is_some() {
            return Err("--hash-efb requires headless game mode (--headless --frames)".into());
        }
        args.efb_hash_interval = Some(
            NonZeroU64::new(args.hash_every).ok_or("--hash-efb requires a nonzero --hash-every")?,
        );
    }
    if args.sdk_hooks.is_some()
        && (args.check || args.boot || args.replay.is_some() || !matches!(args.net, net::Mode::Off))
    {
        return Err("--sdk-hooks only applies to local game runs".into());
    }
    if args.native_ax_pcm16 && (args.check || args.boot || args.replay.is_some()) {
        return Err("--native-ax-pcm16 applies to game runs".into());
    }
    if args.native_ax_adpcm && (args.check || args.boot || args.replay.is_some()) {
        return Err("--native-ax-adpcm applies to game runs".into());
    }
    if args.native_ax_pcm8 && (args.check || args.boot || args.replay.is_some()) {
        return Err("--native-ax-pcm8 applies to game runs".into());
    }
    if args.native_ax_cubic_src && (args.check || args.boot || args.replay.is_some()) {
        return Err("--native-ax-cubic-src applies to game runs".into());
    }
    if args.native_ax_direct_src2 && (args.check || args.boot || args.replay.is_some()) {
        return Err("--native-ax-direct-src2 applies to game runs".into());
    }
    if args.native_ax_fixed_src1 && (args.check || args.boot || args.replay.is_some()) {
        return Err("--native-ax-fixed-src1 applies to game runs".into());
    }
    if args.check || args.boot || args.replay.is_some() || !matches!(args.net, net::Mode::Off) {
        if args.ax_main_dsp_coefficients.is_some() {
            return Err("--ax-main-dsp-coefficients only applies to local game runs".into());
        }
        if args.ax_remote_dsp_coefficients.is_some() {
            return Err("--ax-remote-dsp-coefficients only applies to local game runs".into());
        }
    }
    if args.e1_stream_binding.is_some() {
        if args.check || args.boot || args.replay.is_some() || !matches!(args.net, net::Mode::Off)
            || args.load_state.is_none()
        {
            return Err("--e1-stream-binding requires a local game run with --load-state".into());
        }
        args.interpreter = true;
    }
    if args.gx_trace.is_some() {
        if args.check || args.boot || args.replay.is_some() {
            return Err("--gx-trace applies to game runs".into());
        }
        if !args.interpreter && args.sdk_hooks.is_none() {
            return Err("--gx-trace needs --interpreter or --sdk-hooks".into());
        }
    }
    if !gx_ram_watches.is_empty() {
        let trace = args.gx_trace.as_mut().ok_or("--gx-trace-ram needs --gx-trace")?;
        if gx_ram_watches.iter().any(|watch| !trace.pcs.contains(&watch.pc())) {
            return Err("--gx-trace-ram PC must appear in the --gx-trace PC list".into());
        }
        trace.ram_watches = gx_ram_watches;
    }
    Ok(args)
}

fn sdk_hook_header(text: &str) -> Result<(Option<game_version::Version>, &str), String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        offset += line.len();
        let row = line.split_once('#').map_or(line, |(row, _)| row);
        let mut words = row.split_whitespace();
        match words.next() {
            None => continue,
            Some("disc-version") => {
                let version = words.next().and_then(game_version::Version::from_name);
                if let (Some(version), None) = (version, words.next()) {
                    return Ok((Some(version), &text[offset..]));
                }
                return Err("expected a disc version such as 'disc-version E1'".into());
            }
            Some(_) => break,
        }
    }
    Ok((None, text))
}

fn check_sdk_disc(wanted: game_version::Version, boot: &[u8]) -> Result<(), String> {
    match game_version::Version::from_boot_bin(boot) {
        Some(actual) if actual == wanted => Ok(()),
        Some(actual) => Err(format!(
            "requires disc version {}, found {}",
            wanted.name(),
            actual.name()
        )),
        None => Err(format!(
            "requires disc version {}, found an unrecognized disc header",
            wanted.name()
        )),
    }
}

fn read_sdk_hooks(path: &Path, game: &Path) -> Result<Arc<native_hooks::sdk::HookMap>, String> {
    let error = |message| format!("--sdk-hooks {}: {message}", path.display());
    let text = std::fs::read_to_string(path).map_err(|err| error(err.to_string()))?;
    let (version, entries) = sdk_hook_header(&text).map_err(error)?;
    if let Some(version) = version {
        let boot = std::fs::read(game.join("sys/boot.bin"))
            .map_err(|err| error(format!("sys/boot.bin: {err}")))?;
        check_sdk_disc(version, &boot).map_err(error)?;
    }
    let hooks = native_hooks::sdk::HookMap::parse(entries).map_err(error)?;
    let digest = port_update::install::sha256(text.as_bytes());
    println!("sdk profile sha256: {}", port_update::install::hex(&digest));
    Ok(Arc::new(hooks))
}

fn read_ax_dsp_coefficients(path: &Path, flag: &str) -> Result<Arc<[u8]>, String> {
    use std::io::Read;
    const IMAGE_SIZE: usize = 4096;
    let error = |message| format!("{flag} {}: {message}", path.display());
    let mut image = Vec::with_capacity(IMAGE_SIZE + 1);
    std::fs::File::open(path)
        .and_then(|file| file.take((IMAGE_SIZE + 1) as u64).read_to_end(&mut image))
        .map_err(|err| error(err.to_string()))?;
    if image.len() != IMAGE_SIZE {
        return Err(error(format!(
            "expected a {IMAGE_SIZE}-byte DSP coefficient image"
        )));
    }
    Ok(image.into())
}

/// `--game`, else `game_dir` from `port.toml` in the current folder, else `./game`.
fn game_dir(cli: Option<PathBuf>, config: &Path) -> Result<PathBuf, String> {
    if let Some(p) = cli {
        return Ok(p);
    }
    match std::fs::read_to_string(config) {
        Ok(text) => {
            let table: toml::Table = text.parse().map_err(|e| format!("{}: {e}", config.display()))?;
            table
                .get("game_dir")
                .and_then(|v| v.as_str())
                .filter(|folder| !folder.trim().is_empty())
                .map(PathBuf::from)
                .ok_or_else(|| format!("{}: game_dir must be a non-empty folder path", config.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(PathBuf::from("game")),
        Err(e) => Err(format!("{}: {e}", config.display())),
    }
}

#[cfg(test)]
#[expect(
    clippy::items_after_test_module,
    reason = "keeps parser tests adjacent to the command line parser"
)]
mod cli_tests {
    use super::*;

    fn with_port_config<T>(name: &str, content: &str, check: impl FnOnce(&Path) -> T) -> T {
        let path = std::env::temp_dir().join(format!("port-config-{name}-{}.toml", std::process::id()));
        std::fs::write(&path, content).unwrap();
        let result = check(&path);
        std::fs::remove_file(path).unwrap();
        result
    }

    #[test]
    fn game_argument_does_not_consume_another_flag_or_a_blank_value() {
        for args in [
            &["--game"][..],
            &["--game", "--headless"],
            &["--game", "   "],
        ] {
            assert_eq!(parse(args).err().unwrap(), "--game needs a folder");
        }
    }

    #[test]
    fn game_argument_with_spaces_preserves_later_options() {
        let args = parse(&["--game", "Disc Folder/Region", "--headless", "--frames", "3"]).unwrap();
        assert_eq!(args.game.as_deref(), Some(Path::new("Disc Folder/Region")));
        assert!(args.headless);
        assert_eq!(args.frames, Some(3));
    }

    #[test]
    fn an_explicit_game_folder_overrides_even_broken_port_toml() {
        with_port_config("override", "[broken", |config| {
            let explicit = PathBuf::from("chosen copy");
            assert_eq!(game_dir(Some(explicit.clone()), config).unwrap(), explicit);
        });
    }

    #[test]
    fn only_a_missing_port_config_selects_the_default_folder() {
        let missing = std::env::temp_dir().join(format!("port-config-missing-{}.toml", std::process::id()));
        assert_eq!(game_dir(None, &missing).unwrap(), PathBuf::from("game"));
        let directory = missing.with_extension("dir");
        std::fs::create_dir(&directory).unwrap();
        let result = game_dir(None, &directory);
        std::fs::remove_dir(&directory).unwrap();
        assert!(result.is_err());
    }

    #[test]
    fn blank_and_nonstring_port_game_dirs_are_actionable_errors() {
        for (name, text) in [
            ("empty", "game_dir = ''"),
            ("blank", "game_dir = '   '"),
            ("other-type", "game_dir = 99"),
        ] {
            with_port_config(name, text, |config| {
                assert!(game_dir(None, config).unwrap_err().contains("game_dir must be a non-empty"));
            });
        }
    }

    #[test]
    fn port_config_preserves_the_relative_folder_and_reports_malformed_toml() {
        with_port_config("relative", "game_dir = 'launch files/disc'", |config| {
            assert_eq!(game_dir(None, config).unwrap(), PathBuf::from("launch files/disc"));
        });
        with_port_config("bad-toml", "game_dir = 'unterminated", |config| {
            assert!(game_dir(None, config).unwrap_err().contains("bad-toml"));
        });
    }

    #[test]
    fn an_empty_benchmark_output_argument_is_rejected_early() {
        assert_eq!(parse(&["--bench-json", ""]).err().unwrap(), "--bench-json needs a path");
    }

    #[test]
    fn course_hint_movies_parse_and_old_forms_are_unchanged() {
        let c = parse_course("9-1:hint=S").unwrap();
        assert_eq!((c.world, c.level, c.hint, c.guide, c.area), (8, 0, Some(0), false, None));
        let c = parse_course("2-5:1:2:hint=G").unwrap();
        assert_eq!((c.world, c.level, c.area, c.entrance, c.hint), (1, 4, Some(1), Some(2), Some(3)));
        assert_eq!(parse_course("1-3:hint=U").unwrap().hint, Some(1));
        assert_eq!(parse_course("1-3:hint=C").unwrap().hint, Some(2));
        let c = parse_course("1-1:guide").unwrap();
        assert!(c.guide && c.hint.is_none());
        let c = parse_course("1-4:title").unwrap();
        assert_eq!((c.world, c.level, c.title, c.guide, c.hint), (0, 3, true, false, None));
        let c = parse_course("1-1:0:0").unwrap();
        assert!(!c.guide && !c.title && c.hint.is_none() && c.area == Some(0));
        for bad in ["1-1:hint=X", "1-1:hint=", "1-1:hint=S:guide", "1-1:hint=S:title", "1-1:title:guide", "1-1:hint=s", "1-1:hint=S:4"] {
            assert!(parse_course(bad).is_err(), "{bad}");
        }
    }

    fn parse(args: &[&str]) -> Result<Args, String> {
        parse_args_from(
            args.iter().map(|value| (*value).to_owned()),
            settings::Settings::default(),
        )
    }

    #[test]
    fn sprite_exerciser_is_opt_in_and_local_headless_only() {
        let base = ["--headless", "--frames", "180"];
        assert!(!parse(&base).unwrap().snap_to_sprites);
        assert!(!parse(&base).unwrap().snap_combat);
        let mut enabled = base.to_vec();
        enabled.push("--snap-to-sprites");
        assert!(parse(&enabled).unwrap().snap_to_sprites);
        assert!(!parse(&enabled).unwrap().snap_combat);
        let mut combat = enabled.clone();
        combat.push("--snap-combat");
        assert!(parse(&combat).unwrap().snap_combat);
        assert!(parse(&["--headless", "--frames", "180", "--snap-combat"]).is_err());
        assert!(parse(&["--snap-to-sprites", "--frames", "180"]).is_err());
        for mode in [
            &["--check"][..],
            &["--boot"],
            &["--host", "22021"],
            &["--join", "127.0.0.1:22021"],
            &["--course", "1-1:guide"],
        ] {
            let mut conflicting = enabled.clone();
            conflicting.extend(mode);
            assert!(parse(&conflicting).err().unwrap().contains("--snap-to-sprites"));
        }
    }

    #[test]
    fn sprite_exerciser_requires_an_explicit_local_multiplayer_count() {
        let base = ["--headless", "--frames", "180", "--snap-to-sprites"];
        let args = parse(&base).unwrap();
        assert!(!args.snap_goal && !args.snap_multiplayer && args.players.is_none());

        let mut full = base.to_vec();
        full.extend(["--snap-goal", "--snap-multiplayer", "--players", "4"]);
        let args = parse(&full).unwrap();
        assert!(args.snap_goal && args.snap_multiplayer);
        assert_eq!(args.players, Some(4));

        for extra in [
            &["--snap-multiplayer"][..],
            &["--players", "2"],
            &["--snap-multiplayer", "--players", "1"],
            &["--snap-multiplayer", "--players", "5"],
            &["--snap-multiplayer", "--players"],
        ] {
            assert!(parse(&[base.as_slice(), extra].concat()).is_err());
        }
        assert!(parse(&["--headless", "--frames", "180", "--snap-goal"]).is_err());
    }

    #[test]
    fn world_map_exerciser_requires_local_bounded_headless_play() {
        let base = ["--headless", "--frames", "240"];
        assert!(!parse(&base).unwrap().snap_worldmap);
        let opted_in = [base.as_slice(), &["--snap-worldmap"]].concat();
        assert!(parse(&opted_in).unwrap().snap_worldmap);
        for extra in [&["--check"][..], &["--boot"], &["--host", "21021"]] {
            assert!(parse(&[opted_in.as_slice(), extra].concat())
                .err()
                .unwrap()
                .contains("--snap-worldmap"));
        }
        assert!(parse(&["--frames", "240", "--snap-worldmap"]).is_err());
    }

    #[test]
    fn launcher_input_options_select_per_player_profiles() {
        let args = parse(&[
            "--ir-pointer",
            "--controller-profile",
            "2:swap-jump-run",
            "--controller-profile",
            "4:swap-jump-run",
            "--controller-profile",
            "2:configured",
        ])
        .unwrap();
        assert!(args.ir_pointer);
        assert_eq!(
            args.controller_profiles,
            [None, Some(false), None, Some(true)]
        );
        assert_eq!(args.settings.swap_jump_run, [false; input::PLAYERS]);
        for invalid in ["0:configured", "5:configured", "2:unknown", "2"] {
            assert!(parse(&["--controller-profile", invalid]).is_err());
        }
    }

    #[test]
    fn direct3d_vertex_pulling_is_opt_in() {
        assert!(!parse(&["--renderer", "d3d11"]).unwrap().gpu_vertex_pull);
        assert!(
            parse(&["--renderer", "d3d12", "--gpu-vertex-pull"])
                .unwrap()
                .gpu_vertex_pull
        );
    }

    #[test]
    fn native_ax_cubic_src_is_opt_in_and_independent_of_linear_routes() {
        assert!(!parse(&[]).unwrap().native_ax_cubic_src);
        let args = parse(&["--headless", "--frames", "1", "--native-ax-cubic-src"]).unwrap();
        assert!(args.native_ax_cubic_src);
        assert!(!args.native_ax_pcm16 && !args.native_ax_pcm8 && !args.native_ax_adpcm);
        assert!(parse(&["--native-ax-cubic-src", "--check"])
            .err()
            .unwrap()
            .contains("--native-ax-cubic-src"));
    }

    #[test]
    fn native_ax_direct_src2_is_opt_in_and_independent_of_other_routes() {
        const FLAG: &str = "--native-ax-direct-src2";
        assert!(!parse(&[]).unwrap().native_ax_direct_src2);
        let args = parse(&["--headless", "--frames", "1", FLAG]).unwrap();
        assert!(args.native_ax_direct_src2);
        assert!(!args.native_ax_pcm16 && !args.native_ax_pcm8 && !args.native_ax_adpcm);
        assert!(!args.native_ax_cubic_src);
        assert!(parse(&[FLAG, "--check"]).err().unwrap().contains(FLAG));
    }

    #[test]
    fn native_ax_fixed_src1_is_opt_in_and_independent_of_other_routes() {
        const FLAG: &str = "--native-ax-fixed-src1";
        assert!(!parse(&[]).unwrap().native_ax_fixed_src1);
        let args = parse(&["--headless", "--frames", "1", FLAG]).unwrap();
        assert!(args.native_ax_fixed_src1);
        assert!(!args.native_ax_pcm16 && !args.native_ax_pcm8 && !args.native_ax_adpcm);
        assert!(!args.native_ax_cubic_src && !args.native_ax_direct_src2);
        assert!(parse(&[FLAG, "--check"]).err().unwrap().contains(FLAG));
    }

    #[test]
    fn ax_main_dsp_coefficients_are_opt_in_and_local() {
        const FLAG: &str = "--ax-main-dsp-coefficients";
        assert!(parse(&[]).unwrap().ax_main_dsp_coefficients.is_none());
        let path = "main coefficients.bin";
        let args = parse(&[FLAG, path, "--headless", "--frames", "1"]).unwrap();
        assert_eq!(args.ax_main_dsp_coefficients.as_deref(), Some(Path::new(path)));
        assert!(args.ax_remote_dsp_coefficients.is_none());
        for flags in [
            &[FLAG][..],
            &[FLAG, "coeff.bin", "--check"],
            &[FLAG, "coeff.bin", "--host", "16000"],
        ] {
            assert!(parse(flags).err().unwrap().contains(FLAG));
        }
    }

    #[test]
    fn ax_remote_dsp_coefficients_are_explicit_and_local() {
        const FLAG: &str = "--ax-remote-dsp-coefficients";
        assert!(parse(&[]).unwrap().ax_remote_dsp_coefficients.is_none());
        let args = parse(&[
            FLAG,
            "remote coefficients.bin",
            "--headless",
            "--frames",
            "1",
        ])
        .unwrap();
        assert_eq!(
            args.ax_remote_dsp_coefficients.as_deref(),
            Some(Path::new("remote coefficients.bin"))
        );
        for flags in [
            &[FLAG][..],
            &[FLAG, "coeff.bin", "--check"],
            &[FLAG, "coeff.bin", "--host", "16000"],
        ] {
            assert!(parse(flags).err().unwrap().contains(FLAG));
        }
    }

    #[test]
    fn e1_stream_binding_requires_a_local_seed_and_selects_the_interpreter() {
        const FLAG: &str = "--e1-stream-binding";
        let args = parse(&[
            FLAG, "binding.toml", "--load-state", "seed.bin", "--headless", "--frames", "1",
        ])
        .unwrap();
        assert_eq!(
            args.e1_stream_binding.as_deref(),
            Some(Path::new("binding.toml"))
        );
        assert!(args.interpreter);
        for flags in [
            &[FLAG, "binding.toml"][..],
            &[FLAG, "binding.toml", "--load-state", "seed.bin", "--check"],
            &[FLAG, "binding.toml", "--load-state", "seed.bin", "--host", "16000"],
        ] {
            assert!(parse(flags).err().unwrap().contains(FLAG));
        }
    }

    #[test]
    fn gx_trace_requires_a_field_range_and_aligned_interpreter_sites() {
        let args = parse(&[
            "--interpreter",
            "--gx-trace",
            "render.trace",
            "6:2",
            "0x80010004,90001000",
        ])
        .unwrap();
        let trace = args.gx_trace.unwrap();
        assert_eq!(trace.path, PathBuf::from("render.trace"));
        assert_eq!(trace.fields, 6..8);
        assert_eq!(trace.pcs, [0x80010004, 0x90001000]);

        for (fields, pcs) in [("6:0", "80010004"), ("6:1", "80010002"), ("6:1", "")] {
            let result = parse(&["--interpreter", "--gx-trace", "out", fields, pcs]);
            assert!(result.err().unwrap().contains("--gx-trace"));
        }
        let result = parse(&["--gx-trace", "out", "0:1", "80010004"]);
        assert!(result.err().unwrap().contains("--interpreter"));
    }

    #[test]
    fn gx_trace_ram_watches_are_explicitly_bound_to_traced_pcs() {
        let trace = parse(&[
            "--gx-trace-ram",
            "0x80010004:r31:-16:48",
            "--gx-trace",
            "trace.out",
            "1:2",
            "80010004",
            "--gx-trace-ram",
            "80010004:r3:4:65535",
            "--interpreter",
        ])
        .unwrap()
        .gx_trace
        .unwrap();
        assert_eq!(
            trace.ram_watches,
            [
                hle_os::GxRamWatch::new(0x80010004, 31, -16, 48).unwrap(),
                hle_os::GxRamWatch::new(0x80010004, 3, 4, u16::MAX).unwrap(),
            ]
        );
        for spec in [
            "80010006:r3:0:4",
            "80010004:r32:0:4",
            "80010004:r3:0:0",
            "80010004:r3:0:65536",
            "80010004:r3:-2147483649:4",
            "80010004:r3:0",
        ] {
            assert!(parse_gx_ram_watch(spec)
                .unwrap_err()
                .contains("--gx-trace-ram"));
        }
        assert!(parse(&["--gx-trace-ram", "80010004:r3:0:4"])
            .err()
            .unwrap()
            .contains("needs --gx-trace"));
        assert!(parse(&[
            "--interpreter",
            "--gx-trace",
            "trace.out",
            "1:2",
            "80010008",
            "--gx-trace-ram",
            "80010004:r3:0:4",
        ])
        .err()
        .unwrap()
        .contains("PC must appear"));
    }

    #[test]
    fn hash_efb_requires_the_headless_game_mode_and_nonzero_interval() {
        let valid = parse(&[
            "--hash-efb",
            "--headless",
            "--frames",
            "10",
            "--hash-every",
            "2",
            "--renderer",
            "vulkan",
        ])
        .unwrap();
        assert_eq!(
            valid.efb_hash_interval.map(std::num::NonZeroU64::get),
            Some(2)
        );
        assert_eq!(valid.settings.renderer, settings::RendererChoice::Vulkan);
        assert!(
            parse(&["--headless", "--frames", "10", "--hash-every", "2"])
                .unwrap()
                .efb_hash_interval
                .is_none()
        );

        for invalid in [
            &["--hash-efb", "--hash-every", "2"][..],
            &["--hash-efb", "--headless", "--frames", "10"][..],
            &[
                "--hash-efb",
                "--headless",
                "--frames",
                "10",
                "--hash-every",
                "0",
            ][..],
            &[
                "--hash-efb",
                "--headless",
                "--frames",
                "10",
                "--hash-every",
                "2",
                "--replay",
                "quad.dff",
            ][..],
        ] {
            assert!(parse(invalid).err().unwrap().contains("--hash-efb"));
        }
    }

    #[test]
    fn stop_on_save_state_requires_one_local_headless_checkpoint() {
        const STOP: &str = "--stop-on-save-state";
        let checkpoint = [STOP, "--headless", "--frames", "5", "--save-state", "3:map.state"];
        let valid = parse(&checkpoint).unwrap();
        assert!(valid.stop_on_save_state);
        assert_eq!(valid.save_states, vec![(3, PathBuf::from("map.state"))]);

        for invalid in [
            &[STOP, "--frames", "5", "--save-state", "3:map.state"][..],
            &[STOP, "--headless", "--frames", "5"],
        ] {
            assert!(parse(invalid).err().unwrap().contains(STOP));
        }
        assert!(parse(&[STOP, "--headless", "--save-state", "3:map.state"])
            .err()
            .unwrap()
            .contains("--frames"));
        for extra in [
            &["--save-state", "4:next.state"][..],
            &["--check"],
            &["--boot"],
            &["--replay", "demo.dff"],
            &["--host", "16000"],
            &["--join", "127.0.0.1:16000"],
        ] {
            let mut args = checkpoint.to_vec();
            args.extend_from_slice(extra);
            assert!(parse(&args).err().unwrap().contains(STOP));
        }
    }

    #[test]
    fn sdk_hooks_selects_a_map_for_local_game_runs() {
        let args = parse(&["--headless", "--frames", "1", "--sdk-hooks", "SDK map.txt"]).unwrap();
        assert_eq!(args.sdk_hooks.as_deref(), Some(Path::new("SDK map.txt")));
        for args in [
            &["--sdk-hooks"][..],
            &["--sdk-hooks", "SDK map.txt", "--check"][..],
            &["--sdk-hooks", "SDK map.txt", "--boot"][..],
            &["--sdk-hooks", "SDK map.txt", "--replay", "demo.dff"][..],
            &["--sdk-hooks", "SDK map.txt", "--host", "16000"][..],
        ] {
            assert!(parse(args).err().unwrap().contains("--sdk-hooks"));
        }
    }

    #[test]
    fn e1_sdk_map_has_a_revision_and_loadable_operations() {
        let version = game_version::Version::E1;
        for profile in [
            include_str!("../../../scripts/phase3-sdk-e1.txt"),
            include_str!("../../../scripts/phase3-sdk-e1-alarm.txt"),
            include_str!("../../../scripts/phase3-sdk-e1-heap.txt"),
            include_str!("../../../scripts/phase3-sdk-e1-scheduler.txt"),
        ] {
            let (required, entries) = sdk_hook_header(profile).unwrap();
            assert_eq!(required, Some(version));
            assert!(native_hooks::sdk::HookMap::parse(entries).is_ok());
        }
        assert!(check_sdk_disc(version, b"SMNE01\0\x01").is_ok());
        assert!(check_sdk_disc(version, b"SMNE01\0\x02")
            .unwrap_err()
            .contains("found E2"));
        assert!(check_sdk_disc(version, b"TEST00\0\x01")
            .unwrap_err()
            .contains("unrecognized"));
        assert!(check_sdk_disc(version, b"SMNE01\0").is_err());
    }

    #[test]
    fn sdk_map_header_preserves_legacy_maps_and_rejects_invalid_versions() {
        let legacy = "# Map\n0x80001000 memcpy\n";
        assert_eq!(sdk_hook_header(legacy).unwrap(), (None, legacy));
        assert_eq!(
            sdk_hook_header("\u{feff}\r\n  # Map\r\n disc-version e1 # USA\r\n0x80001000 memcpy")
                .unwrap(),
            (Some(game_version::Version::E1), "0x80001000 memcpy")
        );
        for malformed in ["disc-version", "disc-version Q6", "disc-version E1 E2"] {
            assert!(sdk_hook_header(malformed).is_err());
        }
        let (_, late) = sdk_hook_header("0x80001000 memcpy\ndisc-version E1\n").unwrap();
        assert!(native_hooks::sdk::HookMap::parse(late).is_err());
    }

    #[test]
    fn native_ax_pcm16_is_opt_in_for_game_runs() {
        assert!(!parse(&[]).unwrap().native_ax_pcm16);
        let args = parse(&["--headless", "--frames", "1", "--native-ax-pcm16"]).unwrap();
        assert!(args.native_ax_pcm16);
        assert!(parse(&["--native-ax-pcm16", "--replay", "render.dff"])
            .err()
            .unwrap()
            .contains("--native-ax-pcm16"));
    }

    #[test]
    fn native_ax_adpcm_can_be_selected_independently_of_pcm16() {
        assert!(!parse(&[]).unwrap().native_ax_adpcm);
        let args = parse(&["--headless", "--frames", "1", "--native-ax-adpcm"]).unwrap();
        assert!(args.native_ax_adpcm);
        assert!(!args.native_ax_pcm16);
        assert!(parse(&["--native-ax-adpcm", "--check"])
            .err()
            .unwrap()
            .contains("--native-ax-adpcm"));
    }

    #[test]
    fn native_ax_pcm8_is_opt_in_and_independent_of_other_formats() {
        assert!(!parse(&[]).unwrap().native_ax_pcm8);
        let args = parse(&["--headless", "--frames", "1", "--native-ax-pcm8"]).unwrap();
        assert!(args.native_ax_pcm8);
        assert!(!args.native_ax_pcm16);
        assert!(!args.native_ax_adpcm);
        assert!(parse(&["--native-ax-pcm8", "--check"])
            .err()
            .unwrap()
            .contains("--native-ax-pcm8"));
    }

    #[test]
    fn benchmark_path_is_accepted_for_a_bounded_headless_run() {
        let args = ["--headless", "--frames", "2", "--bench-json", "run.json"];
        let parsed = parse(&args).unwrap();
        assert_eq!(parsed.bench_json.as_deref(), Some(Path::new("run.json")));
    }

    #[test]
    fn benchmark_path_is_required_and_non_runtime_modes_are_rejected() {
        for (args, message) in [
            (&["--bench-json", "--unpaced"][..], "needs a path"),
            (&["--bench-json", "a", "--bench-json", "b"], "only be specified once"),
            (&["--check", "--bench-json", "a"], "requires a headless or windowed game run"),
        ] {
            let result = parse(args);
            assert!(result.err().is_some_and(|error| error.contains(message)), "{args:?}");
        }
    }

    #[test]
    fn benchmark_assertions_can_run_with_or_without_json() {
        let parsed = parse(&["--headless", "--frames", "120", "--bench-assert-fps", "59.94"]).unwrap();
        assert_eq!(parsed.bench_assertions.min_fps, Some(59.94));
        assert!(parsed.bench_json.is_none());
        let parsed = parse(&["--bench-json", "report.json", "--bench-assert-zero-dropouts"]).unwrap();
        assert!(parsed.bench_assertions.zero_dropouts);
        assert_eq!(parsed.bench_json.as_deref(), Some(Path::new("report.json")));
    }

    #[test]
    fn invalid_benchmark_fps_thresholds_are_rejected() {
        for threshold in ["0", "-60", "NaN", "inf", "fast"] {
            assert!(parse(&["--bench-assert-fps", threshold]).is_err(), "{threshold}");
        }
        assert!(parse(&["--bench-assert-fps"]).is_err());
    }

    #[test]
    fn duplicate_benchmark_assertions_are_rejected() {
        assert!(parse(&["--bench-assert-fps", "60", "--bench-assert-fps", "50"]).is_err());
        assert!(parse(&["--bench-assert-zero-dropouts", "--bench-assert-zero-dropouts"]).is_err());
    }

    #[test]
    fn benchmark_assertions_are_rejected_outside_gameplay() {
        assert!(parse(&["--check", "--bench-assert-fps", "60"]).is_err());
        assert!(parse(&["--boot", "--bench-assert-zero-dropouts"]).is_err());
    }

    #[test]
    fn failed_benchmark_assertion_is_returned_and_written_to_json() {
        let path = std::env::temp_dir().join(format!("bench-assertion-{}.json", std::process::id()));
        let run = bench::Run::new(true, false);
        let assertions = bench::Assertions { min_fps: Some(60.0), zero_dropouts: false };
        assert!(!finish_benchmark(Some(&path), Some(run), &assertions, None));
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let report: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(report["passed"], false);
        assert_eq!(report["assertions"]["minimum_fps"], 60.0);
        assert_eq!(report["error"], "minimum FPS: no field timings were measured");
    }

    #[test]
    fn parity_suite_cli_accepts_toml_and_json() {
        let parse = |args: &[&str]| parity_suite_args(args.iter().copied().map(std::ffi::OsString::from));
        assert_eq!(parse(&["my suite"]), Some((PathBuf::from("my suite"), false)));
        assert_eq!(parse(&["my suite", "--json"]), Some((PathBuf::from("my suite"), true)));
        assert_eq!(parse(&["--json", "my suite"]), Some((PathBuf::from("my suite"), true)));
    }

    #[test]
    fn parity_suite_cli_rejects_missing_paths_and_extra_options() {
        let parse = |args: &[&str]| parity_suite_args(args.iter().copied().map(std::ffi::OsString::from));
        for args in [
            &["--json"][..],
            &["suite", "other"],
            &["suite", "--json", "--json"],
            &["suite", "--toml"],
        ] {
            assert_eq!(parse(args), None);
        }
    }
}

fn finish_benchmark(
    path: Option<&Path>,
    run: Option<bench::Run>,
    assertions: &bench::Assertions,
    error: Option<&str>,
) -> bool {
    let Some(mut run) = run else {
        return true;
    };
    let failures = if error.is_none() { assertions.failures(&run) } else { Vec::new() };
    for failure in &failures {
        eprintln!("benchmark: {failure}");
    }
    let gate_error = (!failures.is_empty()).then(|| failures.join("; "));
    let error = error.or(gate_error.as_deref());
    if let Some(path) = path {
        if let Err(e) = run.write(path, error, assertions) {
            eprintln!("{e}");
            return false;
        }
    }
    error.is_none()
}

fn parity_suite_args(args: impl Iterator<Item = std::ffi::OsString>) -> Option<(PathBuf, bool)> {
    let mut dir = None;
    let mut json = false;
    for arg in args {
        if arg == "--json" {
            if std::mem::replace(&mut json, true) {
                return None;
            }
        } else if arg.as_encoded_bytes().starts_with(b"--") || dir.replace(PathBuf::from(arg)).is_some() {
            return None;
        }
    }
    Some((dir?, json))
}

fn runtime_diagnostics(mut raw_args: impl Iterator<Item = std::ffi::OsString>) -> ExitCode {
    use serde_json::json;

    let Some(dir) = raw_args.next().filter(|arg| !arg.as_encoded_bytes().starts_with(b"--")) else {
        eprintln!("usage: nsmbw-port --runtime-diagnostics <version-dir> [port options]");
        return ExitCode::from(2);
    };
    let dir = PathBuf::from(dir);
    let options: Result<Vec<_>, _> = raw_args.map(std::ffi::OsString::into_string).collect();
    let settings = settings::Settings::load(&dir.join(settings::FILE));
    let args = match options
        .map_err(|_| "runtime options must be UTF-8".to_owned())
        .and_then(|options| parse_args_from(options.into_iter(), settings))
    {
        Ok(args) => args,
        Err(error) => {
            eprintln!("runtime diagnostics: {error}");
            return ExitCode::from(2);
        }
    };
    let requested = args.settings.renderer.key();
    let renderer = gfx::headless(
        args.settings.renderer,
        render::Options {
            scale: 1.0,
            vsync: false,
            pipeline_cache: None,
            efb_copies_to_ram: false,
        },
    );
    let renderer = match renderer {
        Ok(renderer) => json!({
            "passed": true, "scope": "headless", "requested": requested,
            "api": renderer.api().name(), "device": renderer.device_name(),
        }),
        Err(error) => json!({ "passed": false, "scope": "headless", "requested": requested, "error": error }),
    };
    let saves = native_assets::save_readiness(&dir);
    let passed = renderer["passed"] == true && saves["passed"] == true;
    // Backends may print initialization messages. The final stdout line is the report.
    println!("{}", json!({
        "schema_version": 1,
        "passed": passed,
        "renderer": renderer,
        "saves": saves,
        "native_mode": {
            "presentation_fps": args.settings.fps,
            "battery_saver": args.settings.battery_saver,
            "vsync": args.settings.vsync,
            "gpu_vertex_pull_requested": args.gpu_vertex_pull || args.settings.gpu_vertex_pull,
            "interpreter_requested": args.interpreter,
            "sdk_hooks_requested": args.sdk_hooks.is_some(),
            "unpaced": args.unpaced,
            "audio_requested": !args.no_audio && !args.unpaced,
            "ax_requested": {
                "pcm16": args.native_ax_pcm16,
                "adpcm": args.native_ax_adpcm,
                "pcm8": args.native_ax_pcm8,
                "cubic_src": args.native_ax_cubic_src,
                "direct_src2": args.native_ax_direct_src2,
                "fixed_src1": args.native_ax_fixed_src1,
            },
        },
    }));
    if passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn main() -> ExitCode {
    let mut raw_args = std::env::args_os().skip(1);
    let command = raw_args.next();
    if command.as_deref().is_some_and(|arg| arg == "--bench-compare") {
        return bench::compare_reports(raw_args);
    }
    if command.as_deref().is_some_and(|arg| arg == "--runtime-diagnostics") {
        return runtime_diagnostics(raw_args);
    }
    if command
        .as_deref()
        .is_some_and(|arg| arg == "--check-parity-dir")
    {
        if let Some((dir, json)) = parity_suite_args(raw_args) {
            return match capture_parity::check_suite(&dir, json) {
                Ok((report, passed)) => {
                    print!("{report}");
                    if passed {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
                Err(error) => {
                    eprintln!("parity suite: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        eprintln!("usage: nsmbw-port --check-parity-dir <suite-dir> [--json]");
        return ExitCode::from(2);
    }
    if command
        .as_ref()
        .is_some_and(|arg| arg == "--phase4-native-check")
    {
        return native_assets::run(raw_args);
    }
    if command.as_ref().is_some_and(|arg| arg == "--check-parity") {
        let paths: Vec<_> = raw_args.map(PathBuf::from).collect();
        let [reference_log, reference_wav, candidate_log, candidate_wav] = paths.as_slice() else {
            eprintln!("usage: nsmbw-port --check-parity <reference.log> <reference.wav> <candidate.log> <candidate.wav>");
            return ExitCode::from(2);
        };
        return match capture_parity::check(
            reference_log,
            reference_wav,
            candidate_log,
            candidate_wav,
        ) {
            Ok((checkpoints, pcm_frames)) => {
                println!("parity matched {checkpoints} RAM/EFB/XFB checkpoints and {pcm_frames} stereo PCM frames");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("parity: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if command.is_some_and(|arg| arg == "--inspect-e1-stream-binding") {
        let (Some(path), None) = (raw_args.next(), raw_args.next()) else {
            eprintln!("usage: nsmbw-port --inspect-e1-stream-binding <file.toml>");
            return ExitCode::from(2);
        };
        return match e1_stream_binding::Binding::read(Path::new(&path)) {
            Ok(binding) => {
                println!("{}", binding.input_report());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(2)
            }
        };
    }
    if cfg!(all(target_arch = "x86_64", not(target_feature = "avx2"))) {
        eprintln!("compat build (x86-64-v2, for processors without AVX2)");
    }
    if std::env::args().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Some(log) = args.replay {
        let scale = if args.settings.scale == 0.0 { 1.0 } else { args.settings.scale };
        let opts = replay::Options { log, frame: args.frame, scale, screenshot: args.screenshot, compare: args.compare, min_psnr: args.min_psnr, renderer: args.settings.renderer };
        return match replay::run(&opts) {
            Ok(true) if render::validation_errors() == 0 => ExitCode::SUCCESS,
            Ok(_) => ExitCode::FAILURE,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let game = match game_dir(args.game, Path::new("port.toml")) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let sdk_hooks = match args.sdk_hooks.as_deref().map(|map| read_sdk_hooks(map, &game)).transpose() {
        Ok(hooks) => hooks,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };

    if args.check || args.boot {
        let ok = if args.check { gamefiles::check(&game, Some(Path::new("work"))) } else { boot::run(&game, args.steps) };
        return if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }

    let read_image = |path: Option<&Path>, flag| {
        path.map(|path| read_ax_dsp_coefficients(path, flag)).transpose()
    };
    let (ax_main_dsp_coefficients, ax_remote_dsp_coefficients) = match (
        read_image(args.ax_main_dsp_coefficients.as_deref(), "--ax-main-dsp-coefficients"),
        read_image(args.ax_remote_dsp_coefficients.as_deref(), "--ax-remote-dsp-coefficients"),
    ) {
        (Ok(main), Ok(remote)) => (main, remote),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let e1_stream_binding = match args.e1_stream_binding.as_deref().map(e1_stream_binding::Binding::read).transpose() {
        Ok(binding) => binding,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };

    // A window always applies settings.toml's Gameplay options (play.rs).
    let gameplay = if args.gameplay_options { play::gameplay_options(&args.settings) } else { Default::default() };
    let (texture_pack, mods) = (mods::PackSpec::from_settings(&args.settings), args.settings.mods.clone());
    let mut benchmark = (args.bench_json.is_some() || args.bench_assertions.enabled())
        .then(|| bench::Run::new(args.headless, args.unpaced));
    let opts = play::Options { game, max_frames: args.frames, screenshot: args.screenshot, unpaced: args.unpaced, gpu_vertex_pull: args.gpu_vertex_pull, ir_pointer: args.ir_pointer || args.settings.ir_pointer, controller_profiles: args.controller_profiles, settings: args.settings, shots: args.shots, log_fps: args.log_fps, perf: args.perf, emu: emu::EmuOptions { snap_to_sprites: args.snap_to_sprites, snap_combat: args.snap_combat, snap_goal: args.snap_goal, snap_players: args.players, snap_worldmap: args.snap_worldmap, benchmark: benchmark.is_some(), unpaced: args.unpaced, trace_ios: args.trace_ios, profile: args.profile, script: args.script, gx_inline: args.gx_inline, watch_player: args.watch_player, save_states: args.save_states, stop_on_save_state: args.stop_on_save_state, load_state: args.load_state, hash_every: args.hash_every, hash_gx: args.hash_gx, no_feedback: args.no_feedback, net: args.net, dump_ram: args.dump_ram, view_player: args.view_player, view_zoom: args.view_zoom, game_camera: args.game_camera, wav: args.wav, audio: !args.no_audio, code_profile: args.code_profile, gx_trace: args.gx_trace, interpreter: args.interpreter, sdk_hooks, native_ax_pcm16: args.native_ax_pcm16, native_ax_adpcm: args.native_ax_adpcm, native_ax_pcm8: args.native_ax_pcm8, native_ax_cubic_src: args.native_ax_cubic_src, native_ax_direct_src2: args.native_ax_direct_src2, native_ax_fixed_src1: args.native_ax_fixed_src1, ax_main_dsp_coefficients, ax_remote_dsp_coefficients, e1_stream_binding, stop_after: None, settings_label: (args.settings_buttons || args.snap_worldmap).then(|| "Settings".into()), force_settings_buttons: args.settings_buttons || args.snap_worldmap, auto_close_settings: false, cheats: Default::default(), gameplay, force_gameplay_options: args.gameplay_options, characters: Default::default(), clicks: args.clicks, wide: args.wide, texture_pack, mods, course: args.course, bt_passthrough: false } };
    if args.headless {
        let efb = match args
            .efb_hash_interval
            .map(|n| efb_hash::EfbHash::new(opts.settings.renderer, n))
            .transpose()
        {
            Ok(renderer) => renderer,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
        };
        // As a window would, before the game boots: the game reads its
        // aspect ratio from SYSCONF once.
        if let Err(e) = hle_ios::nand::set_widescreen(Path::new("saves/nand"), opts.settings.widescreen) {
            eprintln!("SYSCONF: {e}");
        }
        win::tune_process();
        let emu = emu::EmuOptions {
            stop_after: opts.max_frames,
            auto_close_settings: true,
            no_feedback: opts.emu.no_feedback || efb.is_some(),
            ..opts.emu
        };
        let perf = match opts.perf.as_ref().map(perf::Perf::open).transpose() {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
        let samples = benchmark.as_mut().map(|b| (&mut b.output, &mut b.game));
        let result = emu::run_headless(opts.game, emu, perf, efb, samples);
        let passed = finish_benchmark(
            args.bench_json.as_deref(),
            benchmark,
            &args.bench_assertions,
            result.as_ref().err().map(String::as_str),
        );
        return match result {
            Ok((totals, fields)) => {
                play::report(&totals);
                println!("{fields} game frames, headless");
                if passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let result = play::run(opts, benchmark.as_mut());
    let errors = render::validation_errors();
    let validation = (errors != 0).then(|| format!("renderer reported {errors} validation errors"));
    let error = result.as_ref().err().map(String::as_str).or(validation.as_deref());
    let passed = finish_benchmark(args.bench_json.as_deref(), benchmark, &args.bench_assertions, error);
    match result {
        Ok((games, presented)) => {
            println!("{games} game frames, {presented} presented; validation errors: {errors}, warnings: {}", render::validation_warnings());
            if errors == 0 && passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
