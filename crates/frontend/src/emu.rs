//! The game on its own thread (like Dolphin's dual-core mode and the
//! "graphics on a second CPU core" of WitherBlitz's port): it runs one
//! video field at a time, paced to 59.94 Hz, and hands each field's GX
//! output to the render thread. The render thread sends back what only the
//! GPU knows: EFB copies to write into RAM, and the EFB for CPU peeks.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use game_version::E1;
use hle_ios::bt::{RemoteStatus, REMOTES};
use hle_ios::wiimote::{button, Input};
use hle_os::System;
use input::ir::IrPointer;
use winit::event_loop::EventLoopProxy;

use crate::say::{say, say_err};

#[path = "snap_to_sprites.rs"]
mod snap_to_sprites;
use render::{EfbSnapshot, Writeback};

/// One NTSC field.
pub const FIELD: Duration = Duration::from_nanos(1_000_000_000 * 1001 / 60_000);
/// Guest cycles per field; a field that runs 4x longer without a retrace
/// (video interrupts off) is cut short so the window stays responsive.
const FIELD_CYCLES: u64 = 729_000_000 * 1001 / 60_000;

/// One field's picture.
pub struct GameFrame {
    pub(crate) started: Instant,
    pub out: gx::Output,
    /// The XFB the video interface scans out.
    pub xfb: u32,
    /// When this field is due on screen (paced), or when it was finished.
    pub time: Instant,
    /// Host time the guest took for it.
    pub emu: Duration,
    /// Of `emu`, waiting for the GX thread (syncs at PE events); then
    /// waiting for the GX threads to finish the field's output.
    pub gx_wait: Duration,
    pub output_wait: Duration,
    pub index: u64,
    /// Staged model and layout replacements committed in this GX output.
    gx_model_replacements: u64,
    gx_layout_replacements: u64,
    /// The game read the EFB recently: send a snapshot back.
    pub wants_efb: bool,
    pub remotes: [RemoteStatus; REMOTES],
    /// [`hle_os::System::call_counts`] when this field ended.
    pub calls: (u64, u64),
}

/// Scripted input (`--press`): `input` is held on remote `player` (0-based)
/// for `count` fields from field `start`, on top of the live controls.
/// Remotes 2-4 switch on at their first scripted press and stay on.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    pub player: usize,
    pub start: u64,
    pub count: u64,
    pub input: Input,
    /// An explicit aim, an explicit hide, or no pointer override.
    pub ir: Option<Option<IrPointer>>,
}

/// Wii Remote buttons by name, for scripted input (`--press`): a b 1 2 up
/// down left right (the remote's own D-pad) plus minus home, and shake.
fn parse_actions(names: &str) -> Result<(Input, Option<Option<IrPointer>>), String> {
    let mut input = Input { connected: true, ..Input::default() };
    let mut ir = None;
    for n in names.split('+').filter(|s| !s.is_empty()) {
        if let Some(value) = n.strip_prefix("ir=") {
            if ir.is_some() {
                return Err("--press can specify only one IR pointer".into());
            }
            ir = Some(if value == "off" {
                None
            } else {
                let pointer = value.split_once(',').and_then(|(x, y)| {
                    IrPointer::new(x.parse().ok()?, y.parse().ok()?)
                });
                Some(pointer.ok_or("--press ir expects x,y in 0..=1 or off")?)
            });
            continue;
        }
        input.buttons |= match n.to_ascii_lowercase().as_str() {
            "a" => button::A,
            "b" => button::B,
            "1" => button::ONE,
            "2" => button::TWO,
            "up" => button::UP,
            "down" => button::DOWN,
            "left" => button::LEFT,
            "right" => button::RIGHT,
            "plus" => button::PLUS,
            "minus" => button::MINUS,
            "home" => button::HOME,
            "shake" => {
                input.shake = true;
                0
            }
            other => return Err(format!("unknown Wii Remote button: {other}")),
        };
    }
    Ok((input, ir))
}

/// One scripted press: `[p<n>:]<frame>:<buttons>[:<frames>]` (6 frames
/// when not given).
pub fn parse_press(v: &str) -> Result<Press, String> {
    let (player, rest) = match v.strip_prefix('p').and_then(|r| r.split_once(':')) {
        Some((n, rest)) => match n.parse::<usize>() {
            Ok(n @ 1..=4) => (n - 1, rest),
            _ => return Err(format!("--press {v}: player is p1..p4")),
        },
        None => (0, v),
    };
    let mut parts = rest.split(':');
    let start = parts.next().and_then(|s| s.parse().ok()).ok_or(format!("--press {v}: expected <frame>:<buttons>[:<frames>]"))?;
    let buttons = parts.next().unwrap_or("");
    let (input, ir) = parse_actions(buttons)?;
    let count = match parts.next() {
        Some(n) => n.parse().map_err(|_| format!("--press {v}: bad frame count"))?,
        None => 6,
    };
    Ok(Press { player, start, count, input, ir })
}

/// A press file (`--press-file`; the Android app's `press`): one press per
/// line or several per line; `#` starts a comment.
pub fn parse_script(text: &str) -> Result<Vec<Press>, String> {
    text.lines().flat_map(|l| l.split('#').next().unwrap_or("").split_whitespace()).map(parse_press).collect()
}

pub type Controls = ([Input; REMOTES], [Option<IrPointer>; REMOTES]);

pub enum ToEmu {
    Writebacks(Vec<Writeback>),
    Efb(EfbSnapshot),
    /// The players' controls.
    Input(Controls),
    /// A field's GX output the renderer no longer needs (its buffers are reused).
    Recycle(Box<gx::Output>),
    /// Whether fields should carry frame-interpolation records.
    Interpolate(bool),
    /// Whether the renderer transforms triangles' vertices itself
    /// (`gx::Gpu::gpu_vertices`: the Vulkan renderer).
    GpuVertices(bool),
    /// The Music, Sound Effects and Menu Sounds volumes (percent), applied
    /// per voice by the mixer (`hw::ax`).
    Volumes([u32; 3]),
    /// The picture's shape and display options.
    Display(DisplayOptions),
}

pub(crate) fn take_field_slot(due: &mut Instant, now: Instant, period: Duration) -> Instant {
    if now.saturating_duration_since(*due) > period * 2 {
        // Rebase after a stall instead of publishing an overdue burst.
        *due = now;
    }
    let delivered = *due;
    *due += period;
    delivered
}

fn wait_for_field(due: &mut Instant) -> Instant {
    let now = Instant::now();
    if *due > now {
        std::thread::sleep(*due - now);
    }
    // Include oversleep in the same late-field check as an emulation stall.
    take_field_slot(due, Instant::now(), FIELD)
}

/// What the game thread does for the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayOptions {
    /// The picture's aspect: the game's 16:9 ([`hle_os::display::ASPECT_16_9`]),
    /// or wider or narrower (Ultrawide, 16:10), which widens the game's
    /// view. Net games always keep 16:9.
    pub aspect: f32,
    /// Animated tiles (`gx::Cmd::Patch`).
    pub spinning_coins: bool,
    pub depth_blur: bool,
}

impl Default for DisplayOptions {
    fn default() -> Self {
        Self { aspect: hle_os::display::ASPECT_16_9, spinning_coins: true, depth_blur: true }
    }
}

#[derive(Default)]
pub(crate) struct BenchmarkGame {
    pub fields: crate::perf::BenchmarkSamples,
    pub audio_output_active: bool,
    pub audio_playback_observed: bool,
    pub audio_dropouts: u64,
    pub native_bodies_run: u64,
    pub ppc_instructions: u64,
    pub fpu_off_skips: u64,
    pub fpu_off_skips_observed: bool,
}

/// Totals for the exit report.
#[derive(Default)]
pub struct Totals {
    pub(crate) bench: Option<BenchmarkGame>,
    pub steps: u64,
    pub cpu_time: Duration,
    /// Light-texture redraws: calls, and those skipped (`hle_os::light_texture`).
    pub light_texture_calls: u64,
    pub light_texture_skips: u64,
    /// Times sound output ran dry.
    pub audio_dropouts: u64,
    /// Instructions run by recompiled code, and functions found changed in
    /// memory (so interpreted instead).
    pub recomp_steps: u64,
    pub recomp_changed: u64,
    /// Times the dispatcher entered recompiled code.
    pub recomp_entries: u64,
    /// Of `cpu_time`, waiting for the GX thread (syncs at PE events).
    pub gx_wait: Duration,
    /// Waiting for the GX thread's output at the end of each field (not in
    /// `cpu_time`).
    pub output_wait: Duration,
    /// The game thread's own CPU time over the whole run (`win::thread_cpu_time`).
    pub thread_cpu: Duration,
    /// Fields whose emulation took longer than [`FIELD`]: index, time, and
    /// of that, waiting for the GX thread.
    pub slow_fields: Vec<(u64, Duration, Duration)>,
    /// The texture pack's counts, if one was in use at the end.
    pub texture_pack: Option<std::sync::Arc<gx::replace::Stats>>,
}

pub struct Emu {
    /// `Ok(None)` signals an orderly guest shutdown.
    pub frames: Receiver<Result<Option<GameFrame>, String>>,
    pub to_emu: Sender<ToEmu>,
    /// Player 1 after the last field ([`player_motion`],
    /// packed: the state in the high half, the move's bits in the low; 0
    /// for no player), for Space Smart Spin.
    player: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Totals>>,
}

/// Optional checked blocks, distinct from the legacy whole-function runtime.
/// Profile files contain code from the local disc. Never overwrite one.
pub(crate) struct DirectExecution {
    cpu: guest_cpu::direct::Session,
    profile: Option<std::fs::File>,
}

impl DirectExecution {
    /// Fail closed on invalid switches, even on a build with empty tables.
    pub(crate) fn start(version: game_version::Version) -> Result<Option<Self>, String> {
        let flag = |name: &str| match std::env::var(name) {
            Err(std::env::VarError::NotPresent) => Ok(false),
            Ok(s) if s == "0" || s == "1" => Ok(s == "1"),
            _ => Err(format!("{name} expects 0 or 1")),
        };
        let strict = flag("NSMBW_NO_INTERPRETER")?;
        let sdk = flag("NSMBW_DIRECT_SDK")?;
        let compiled = flag("NSMBW_DIRECT_AOT")? || strict || sdk;
        let path = std::env::var_os("NSMBW_DIRECT_PROFILE");
        if !compiled && path.is_none() {
            return Ok(None);
        }
        let shards = if compiled {
            game_recomp::direct_code(version)
        } else {
            &[]
        };
        let cpu = if sdk {
            if version != game_version::Version::E1 {
                return Err("NSMBW_DIRECT_SDK requires E1".into());
            }
            guest_cpu::direct::Session::start_with_native_steps(
                shards,
                path.is_some(),
                strict,
                hle_os::direct_sdk::select,
                hle_os::direct_sdk::select_step,
            )?
        } else {
            guest_cpu::direct::Session::start(shards, path.is_some(), strict)?
        };
        let profile = path
            .map(|path| {
                let mut options = std::fs::OpenOptions::new();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                options
                    .write(true)
                    .create_new(true)
                    .open(path)
                    .map_err(|e| format!("NSMBW_DIRECT_PROFILE: {e}"))
            })
            .transpose()?;
        let entries: usize = shards.iter().map(|s| s.len()).sum();
        println!(
            "direct CPU: {} blocks={entries} strict={strict} sdk={sdk}",
            version.name()
        );
        Ok(Some(Self { cpu, profile }))
    }

    /// A nested call may have caught a failed guest call to roll back its
    /// registers. The outer run must still fail at the original address.
    pub(crate) fn check(&self) -> Result<(), String> {
        if let Some(pc) = self.cpu.totals().first_miss {
            return Err(format!("strict CPU: no compiled block at {pc:#010x}"));
        }
        Ok(())
    }

    /// Include nested CPU work, even for a partial replay.
    pub(crate) fn finish(self, version: game_version::Version) -> Result<(), String> {
        let t = self.cpu.totals();
        println!(
            "direct CPU: compiled={} interpreted={} native_sdk={}",
            t.compiled,
            t.interpreted,
            self.cpu.native_instructions()
        );
        if let Some(file) = self.profile {
            self.cpu
                .write_profile(version.name(), std::io::BufWriter::new(file))
                .map_err(|e| format!("NSMBW_DIRECT_PROFILE: {e}"))?;
        }
        Ok(())
    }
}

/// Runs the guest until the next VI retrace (at most four fields' time).
fn run_field(sys: &mut System) -> Result<(), String> {
    let limit = sys.cpu.cycles + 4 * FIELD_CYCLES;
    sys.run_field(limit).map_err(|s| format!("guest stopped at {:#010x}: {s:?}", sys.cpu.pc))
}

pub use hle_os::camera::player_position;
use hle_os::camera::player_actor;

/// `_SDA_BASE_` (r13) of USA revision 1.
const SDA: u32 = 0x8042_F680;

fn read32(mem: &guest_mem::Mem, a: u32) -> Option<u32> {
    mem.ram(a, 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()))
}

/// Player `i`'s state and last frame's vertical move, for Space Smart Spin
/// (after WitherBlitz's port, `game_menus.cpp` `PlayerInSpinnableAir`):
/// the state manager at +0x1464 holds its method at +0x18, whose current
/// `StateID` is at +0x1C; the move is `dBaseActor_c`'s +0xC8 (position
/// minus the one before).
pub fn player_motion(mem: &guest_mem::Mem, i: usize) -> Option<(u32, f32)> {
    let base = player_actor(mem, i)?;
    Some((read32(mem, base + 0x1464 + 0x18 + 0x1C)?, f32::from_bits(read32(mem, base + 0xC8)?)))
}

/// `--course`: a course to play instead of the next one the game starts.
/// `world` and `level` are 0-based (`Stage/03-24.arc` is world 2, level 23).
#[derive(Clone, Copy, Debug)]
pub struct Course {
    pub world: u8,
    pub level: u8,
    pub area: Option<u8>,
    pub entrance: Option<u8>,
    /// Play the course's Super Guide recording (`Replay/otehon`).
    pub guide: bool,
    /// Play the course's Hint Movie recording (`Replay/otakara`): the letter's
    /// index in the game's table `SUCG` (`0x8042D13C`), the `+4` byte of the
    /// course record that `createReplayPath` takes as its variant.
    pub hint: Option<u8>,
    /// Play the course's 4-player title-screen attract demo (`Replay/title`).
    pub title: bool,
}

/// `dScene_c`'s requested scene (r13 - 0x6F50, a u16): the id waits there
/// until the new scene exists; 7 is a course. Its argument (entrance, and
/// area << 8) is at r13 - 0x5638.
const SCENE_REQUEST: E1 = E1(SDA - 0x6F50);
const SCENE_ARGUMENT: E1 = E1(SDA - 0x5638);
/// `dInfo_c::m_instance`, `dInfo_c::startGame`, and where `startGame` keeps
/// its 16-byte record (entrance at +5, area at +6, then world and level, and
/// the world and level shown, at +0xC..+0xF).
const INFO: E1 = E1(0x8042_9F7C);
const START_GAME: E1 = E1(0x800B_B780);
const START_RECORD: E1 = E1(0x8031_5B90);

/// Once the game has asked for a course (the world map's own entry: the
/// players are set up for it), starts `c` instead: `dInfo_c::startGame`
/// again with the game's record, changed. The scene request is already
/// waiting, so `startGame` leaves it, and its argument is set here.
fn switch_course(sys: &mut System, c: Course) -> Result<(), String> {
    let mut record = sys.mem.ram(START_RECORD.va(), 16).ok_or("course record")?.to_vec();
    let was = (record[12], record[13]);
    record[12..16].copy_from_slice(&[c.world, c.level, c.world, c.level]);
    if let Some(e) = c.entrance {
        record[5] = e;
    }
    if let Some(a) = c.area {
        record[6] = a;
    }
    if c.guide {
        // What `dScCrsin_c` reads to load a recording: playback on (bit 0 of
        // +7) and its kind at +8 (1 is the Super Guide's).
        record[7] |= 1;
        record[8..12].copy_from_slice(&1u32.to_be_bytes());
    }
    if let Some(variant) = c.hint {
        // Kind 4 is `otakara` (`createReplayPath`'s folder table); +4 picks
        // the S/U/C/G letter, and each player's file `_1`..`_4` that exists
        // is played (`dScCrsin_c` probes all four).
        record[4] = variant;
        record[7] |= 1;
        record[8..12].copy_from_slice(&4u32.to_be_bytes());
    }
    if c.title {
        // Kind 2 is `title` (`createReplayPath`'s folder table): plays all four
        // players' attract-mode recordings `Replay/title/<w>-<l>_1..4.bin`.
        record[7] |= 1;
        record[8..12].copy_from_slice(&2u32.to_be_bytes());
    }
    let info = sys.mem.read_u32(INFO.va()).map_err(|_| "dInfo_c")?;
    // As the world map does just before (d_basesNP 0x8079F790).
    let _ = sys.mem.write_u32(info + 0x50, u32::from(c.world));
    let _ = sys.mem.write_u32(info + 0x54, u32::from(c.level));
    sys.call_guest(START_GAME.va(), &[info, 0x8000_1800], &record)?;
    let _ = sys.mem.write_u32(SCENE_ARGUMENT.va(), u32::from(record[6] & 0xF) << 8 | u32::from(record[5]));
    println!("course: {:02}-{:02} (area {}, entrance {}) instead of {:02}-{:02}", c.world + 1, c.level + 1, record[6], record[5], was.0 + 1, was.1 + 1);
    Ok(())
}

fn apply(sys: &mut System, live: &mut Controls, msg: ToEmu) {
    match msg {
        ToEmu::Writebacks(list) => {
            for wb in list {
                let bytes = gx::texture::encode(wb.tex_format, wb.width as usize, wb.height as usize, &wb.rgba);
                // The copy's texels arrive late: write them only where the
                // game has not written since the copy (it may have reused
                // the buffer).
                let (w, h, stride) = (wb.width as usize, wb.height as usize, wb.stride as usize);
                if gx::texture::copy_bytes(&sys.mem, wb.addr, wb.tex_format, w, h, stride).is_none_or(|now| gx::texture::hash(&now) != wb.ram_hash) {
                    continue;
                }
                // Row by row: a copy into part of a wider texture has its
                // rows that texture's row apart.
                let mut from = 0;
                for (at, len) in gx::texture::copy_rows(wb.tex_format, w, h, stride) {
                    if let Some(dst) = sys.mem.ram_mut(wb.addr + at as u32, len) {
                        dst.copy_from_slice(&bytes[from..from + len]);
                    }
                    from += len;
                }
                sys.hw.borrow_mut().gpu.note_writeback(wb.addr, &bytes);
            }
        }
        ToEmu::Efb(s) => sys.hw.borrow_mut().efb = Some((s.color, s.depth)),
        ToEmu::Input(i) => *live = i,
        ToEmu::Recycle(out) => sys.hw.borrow_mut().gpu.recycle(*out),
        ToEmu::Interpolate(on) => sys.hw.borrow_mut().gpu.set_records(on),
        ToEmu::GpuVertices(on) => sys.hw.borrow_mut().gpu.set_gpu_vertices(on),
        ToEmu::Volumes(_) | ToEmu::Display(_) => {}
    }
}

/// Opens the texture pack `spec` says for the GX thread; returns its counts.
fn set_texture_pack(sys: &mut System, spec: &crate::mods::PackSpec) -> Option<Arc<gx::replace::Stats>> {
    let pack = spec.open();
    let stats = pack.as_ref().map(|p| p.stats.clone());
    sys.hw.borrow_mut().gpu.set_texture_pack(pack);
    stats
}

/// Live controls, headless exercise remotes, and presses scripted for this field.
fn controls(live: &Controls, script: &[Press], index: u64, exercise_players: usize) -> Controls {
    let (mut out, mut ir) = *live;
    for remote in out.iter_mut().take(exercise_players) {
        remote.connected = true;
    }
    for p in script.iter().filter(|p| index >= p.start) {
        out[p.player].connected = true;
        if index - p.start < p.count {
            out[p.player].buttons |= p.input.buttons;
            out[p.player].shake |= p.input.shake;
            if let Some(pointer) = p.ir {
                ir[p.player] = pointer;
            }
        }
    }
    (out, ir)
}

#[derive(Clone)]
pub struct GxTraceOptions {
    pub path: PathBuf,
    pub fields: std::ops::Range<u64>,
    pub pcs: Vec<u32>,
    pub ram_watches: Vec<hle_os::GxRamWatch>,
}

/// How the game thread runs.
#[derive(Clone, Default)]
pub struct EmuOptions {
    /// Exercise nearby live actors in a local E1 headless test.
    pub snap_to_sprites: bool,
    pub snap_combat: bool,
    pub snap_goal: bool,
    pub snap_players: Option<usize>,
    pub benchmark: bool,
    /// As fast as possible instead of 59.94 fields per second.
    pub unpaced: bool,
    /// Print every IOS request and the Bluetooth conversation.
    pub trace_ios: bool,
    /// Sample the guest PC and print the hottest functions at exit.
    pub profile: bool,
    pub script: Vec<Press>,
    /// Decode GX on the game thread instead of its own (for comparisons).
    pub gx_inline: bool,
    /// Print the players' positions every 10 fields (for scripting runs).
    pub watch_player: bool,
    /// Save the machine at the start of these fields (`--save-state`).
    pub save_states: Vec<(u64, PathBuf)>,
    /// Stop before running the field of the single requested save.
    pub stop_on_save_state: bool,
    /// Start from a saved state instead of power-on (`--load-state`).
    pub load_state: Option<PathBuf>,
    /// Print a hash of RAM every this many fields (0: never).
    pub hash_every: u64,
    /// With `hash_every`: also print a running digest of every field's GX
    /// output so far (`gx::Output::digest`), to check that a change to GX
    /// decoding leaves what the renderer gets alone.
    pub hash_gx: bool,
    /// Ignore what the renderer sends back (EFB copies to RAM, EFB
    /// snapshots for CPU peeks), so a paced run is as deterministic as an
    /// unpaced one; peeks then read zero.
    pub no_feedback: bool,
    /// Write MEM1 and MEM2 (0x80000000 and 0x90000000, back to back) to a
    /// file at the start of these fields, for reverse engineering.
    pub dump_ram: Vec<(u64, PathBuf)>,
    /// Also write the sound to this WAV file.
    pub wav: Option<PathBuf>,
    /// Write every block start the interpreter decoded here at exit.
    pub code_profile: Option<PathBuf>,
    pub gx_trace: Option<GxTraceOptions>,
    /// Interpret everything, even with recompiled code built in.
    pub interpreter: bool,
    /// Explicit SDK replacements, installed on the interpreter's switch table.
    pub sdk_hooks: Option<Arc<native_hooks::sdk::HookMap>>,
    pub native_ax_pcm16: bool,
    pub native_ax_adpcm: bool,
    pub native_ax_pcm8: bool,
    pub native_ax_cubic_src: bool,
    pub native_ax_direct_src2: bool,
    pub native_ax_fixed_src1: bool,
    pub ax_main_dsp_coefficients: Option<Arc<[u8]>>,
    pub ax_remote_dsp_coefficients: Option<Arc<[u8]>>,
    pub e1_stream_binding: Option<crate::e1_stream_binding::Binding>,
    /// Play sound on the default output device (paced runs only).
    pub audio: bool,
    /// Stop by itself after this many fields and one more (`--headless`
    /// with `--frames`): a windowed `--frames` run gets through the same
    /// fields, the last while the window closes.
    pub stop_after: Option<u64>,
    /// The picture's aspect until the window says otherwise (`--wide`, for
    /// headless runs).
    pub wide: Option<f32>,
    /// Textures replaced from a texture pack.
    pub texture_pack: crate::mods::PackSpec,
    /// The file mods turned on (`crate::mods`).
    pub mods: Vec<String>,
    /// Start this course when the game next starts one (`--course`).
    pub course: Option<Course>,
}

/// A state file: this magic, the field it was saved at, then
/// [`System::save_state`]'s bytes.
const STATE_FILE_MAGIC: &[u8; 8] = b"NSMBWfld";

fn write_state(path: &std::path::Path, index: u64, state: &[u8]) -> Result<(), String> {
    let mut b = Vec::with_capacity(16 + state.len());
    b.extend_from_slice(STATE_FILE_MAGIC);
    b.extend_from_slice(&index.to_le_bytes());
    b.extend_from_slice(state);
    std::fs::write(path, b).map_err(|e| format!("{}: {e}", path.display()))
}

fn read_state(path: &std::path::Path) -> Result<(u64, Vec<u8>), String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if b.len() < 16 || &b[..8] != STATE_FILE_MAGIC {
        return Err(format!("{}: not a save state", path.display()));
    }
    Ok((u64::from_le_bytes(b[8..16].try_into().unwrap()), b[16..].to_vec()))
}

/// Function starts from the ledger, for naming profile samples.
fn function_starts() -> Vec<(u32, String)> {
    let mut v: Vec<(u32, String)> = std::fs::read_to_string("ledger/functions.csv")
        .unwrap_or_default()
        .lines()
        .skip(1)
        .filter_map(|l| {
            let mut c = l.splitn(4, ',');
            let (_, a, n) = (c.next()?, c.next()?, c.next()?);
            Some((u32::from_str_radix(a, 16).ok()?, n.to_string()))
        })
        .collect();
    v.sort();
    v
}

fn print_profile(samples: &std::collections::HashMap<u32, u64>) {
    let starts = function_starts();
    let mut by_fn: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
    for (&pc, &n) in samples {
        let f = match starts.binary_search_by_key(&pc, |s| s.0) {
            Ok(i) => starts[i].0,
            Err(0) => pc,
            Err(i) => starts[i - 1].0,
        };
        *by_fn.entry(f).or_default() += n;
    }
    let total: u64 = by_fn.values().sum();
    let mut v: Vec<(u32, u64)> = by_fn.into_iter().collect();
    v.sort_by_key(|e| std::cmp::Reverse(e.1));
    println!("guest profile ({total} samples, one per slice):");
    for (f, n) in v.into_iter().take(30) {
        let name = starts.binary_search_by_key(&f, |s| s.0).map(|i| starts[i].1.as_str()).unwrap_or("?");
        println!("  {:5.1}%  {f:#010x} {name}", n as f64 * 100.0 / total.max(1) as f64);
    }
}

#[allow(clippy::too_many_arguments)]
fn run(
    game: PathBuf,
    opts: EmuOptions,
    frames: SyncSender<Result<Option<GameFrame>, String>>,
    to_emu: Receiver<ToEmu>,
    stop: Arc<AtomicBool>,
    player: Arc<AtomicU64>,
    wake_window: Option<&EventLoopProxy<()>>,
) -> Totals {
    let EmuOptions { snap_to_sprites, snap_combat, snap_goal, snap_players, benchmark, unpaced, trace_ios, profile, script, gx_inline, watch_player, save_states, stop_on_save_state, load_state, hash_every, hash_gx, no_feedback, dump_ram, wav, audio, code_profile, gx_trace, interpreter, sdk_hooks, native_ax_pcm16, native_ax_adpcm, native_ax_pcm8, native_ax_cubic_src, native_ax_direct_src2, native_ax_fixed_src1, ax_main_dsp_coefficients, ax_remote_dsp_coefficients, e1_stream_binding, stop_after, wide, texture_pack, mods, mut course } = opts;
    // Sound: to the device in real time, and to a WAV file if asked.
    let audio = if audio && !unpaced {
        let a = crate::audio::Audio::open().map_err(|e| eprintln!("audio: {e}; continuing without sound")).ok();
        if let Some(a) = &a {
            println!("audio: default output device at {} Hz", a.device_rate);
        }
        a
    } else {
        None
    };
    let mut wav = wav.and_then(|p| crate::audio::Wav::create(&p, 32_000).map_err(|e| eprintln!("{}: {e}", p.display())).ok());
    let mut totals = Totals {
        bench: benchmark.then(|| BenchmarkGame {
            audio_output_active: audio.is_some(),
            ..BenchmarkGame::default()
        }),
        ..Totals::default()
    };
    crate::win::raise_this_thread();
    let cpu_at_start = crate::win::thread_cpu_time();
    let nand = PathBuf::from("saves/nand");
    let mods = crate::mods::mod_files(&mods);
    let mut sys = match System::boot_with(&game, nand, mods) {
        Ok(s) => s,
        Err(e) => {
            let _ = frames.send(Err(e));
            return totals;
        }
    };
    let direct = match DirectExecution::start(sys.version) {
        Ok(direct) => direct,
        Err(e) => {
            let _ = frames.send(Err(e));
            return totals;
        }
    };
    if snap_to_sprites && sys.version != game_version::Version::E1 {
        let _ = frames.send(Err("--snap-to-sprites requires USA revision 1 (E1)".into()));
        return totals;
    }
    let mut sprite_exercise = snap_to_sprites::Exercise::enabled(snap_to_sprites, snap_combat, snap_goal, snap_players);
    // Opt-in switch table (NSMBW_RUST_BODIES=1): Rust bodies from the
    // reconstruction replace chosen guest functions in interpreted runs.
    native_hooks::install(&mut sys);
    if let Some(hooks) = &sdk_hooks {
        hooks.install(&mut sys);
    }
    let game_profile = sys.native_game_profile().map(|(budget, profile)| {
        (budget, port_update::install::sha256(&profile))
    });
    // Reverb, delay and chorus: the game's own effect callbacks, mixed back
    // by the DSP (NSMBW_AUXFX=off skips both).
    sys.aux_effects = std::env::var("NSMBW_AUXFX").map_or(true, |v| v != "off");
    // `NSMBW_INPUT_LOG=1`: each change of a remote's buttons, shake or tilt
    // (in tenths) as it goes to the emulated remote.
    let mut input_log = std::env::var("NSMBW_INPUT_LOG")
        .is_ok_and(|v| v == "1")
        .then_some([(0u16, false, 0i32); REMOTES]);
    {
        let mut hw = sys.hw.borrow_mut();
        hw.dsp.ax.aux_return = sys.aux_effects;
        hw.dsp.ax.set_native_linear_pcm16(native_ax_pcm16);
        hw.dsp.ax.set_native_linear_adpcm(native_ax_adpcm);
        hw.dsp.ax.set_native_linear_pcm8(native_ax_pcm8);
        hw.dsp.ax.set_native_cubic_src(native_ax_cubic_src);
        hw.dsp.ax.set_native_direct_src2(native_ax_direct_src2);
        hw.dsp.ax.set_native_fixed_src1(native_ax_fixed_src1);
        if let Some(image) = ax_main_dsp_coefficients.as_deref() {
            let configured = hw.dsp.ax.set_native_polyphase_src(Some(image));
            debug_assert!(configured, "the frontend validates the image length before boot");
        }
        if let Some(image) = ax_remote_dsp_coefficients.as_deref() {
            let configured = hw.dsp.ax.set_remote_dsp_coefficients(Some(image));
            debug_assert!(configured, "the frontend validates the image length before boot");
        }
    }
    if code_profile.is_some() {
        sys.blocks.starts = Some(Default::default());
    }
    if profile {
        sys.slices.borrow_mut().samples = Some(Default::default());
    }
    let (functions, generated_special) = game_recomp::code(sys.version);
    if direct.is_none()
        && !interpreter
        && sdk_hooks.is_none()
        && !sys.memcpy_uses_interpreter()
        && !functions.is_empty()
    {
        match guest_cpu::recomp::Rt::new(
            functions,
            &mut sys.mem,
            &hle_os::special(),
            generated_special,
        ) {
            Ok(rt) => {
                println!("recompiled code: {} functions ({})", rt.functions(), sys.version.describe());
                sys.set_recomp(rt);
            }
            Err(e) => eprintln!("recompiled code not used: {e}"),
        }
    }
    if !gx_inline {
        let ram = sys.mem.view();
        sys.hw.borrow_mut().gpu.start_thread(ram, crate::win::raise_this_thread);
    }
    let pack_stats = set_texture_pack(&mut sys, &texture_pack);
    if trace_ios {
        let mut hw = sys.hw.borrow_mut();
        hw.ios.trace = true;
        hw.ios.bt.trace = true;
    }
    let mut index = 0;
    if let Some(path) = &load_state {
        let loaded = read_state(path).and_then(|(i, bytes)| {
            index = i;
            sys.load_state(bytes).map_err(|e| format!("{}: {e}", path.display()))
        });
        if let Err(e) = loaded {
            let _ = frames.send(Err(e));
            return totals;
        }
        println!("loaded {} at field {index}", path.display());
    }
    if let Some(binding) = &e1_stream_binding {
        match binding.queue(&mut sys, index) {
            Ok(()) => say!("E1 stream binding: queued at field {index}"),
            Err(error) => say!("E1 stream binding: declined ({error})"),
        }
    }
    let initial_guest_steps = sys.steps;
    let last_field = stop_after.map(|n| index + n);
    let checkpoint_field = if stop_on_save_state {
        match save_states.as_slice() {
            [(field, _)] if *field >= index && last_field.is_some_and(|last| *field <= last) => {
                Some(*field)
            }
            _ => {
                let _ = frames.send(Err(
                    "--stop-on-save-state requires one checkpoint within the requested fields".into(),
                ));
                return totals;
            }
        }
    } else {
        None
    };
    if let Some(trace) = &gx_trace {
        if trace.fields.end <= index || last_field.is_some_and(|last| last < trace.fields.start) {
            let _ = frames.send(Err("--gx-trace field range does not overlap this run".into()));
            return totals;
        }
    }
    let mut gx_trace_started = false;
    let mut gx_digest = 0u64;
    let mut gx_models_so_far = sys.hw.borrow().native_gx_model_replacements;
    let mut gx_layouts_so_far = sys.hw.borrow().native_gx_layout_replacements;
    let mut due = Instant::now() + FIELD;
    let mut peeks = sys.hw.borrow().efb_peeks;
    // Wii Remote 1 is on from the start, as when the game is launched with it.
    let mut live = ([Input::default(); REMOTES], [None; REMOTES]);
    live.0[0].connected = true;
    let mut display = DisplayOptions { aspect: wide.unwrap_or(hle_os::display::ASPECT_16_9), ..Default::default() };
    // What the GX decoder was last told: the projections' widening and the
    // animated tiles.
    let mut sent_display = (0.0f32, true);
    'fields: while !stop.load(Ordering::Relaxed) && last_field.is_none_or(|l| index <= l) {
        while let Ok(msg) = to_emu.try_recv() {
            match msg {
                ToEmu::Volumes(v) => {
                    let gains = v.map(|p| (p.min(100) * 0x8000 / 100) as u16);
                    sys.hw.borrow_mut().dsp.ax.gains = gains;
                }
                ToEmu::Display(d) => display = d,
                ToEmu::Writebacks(_) | ToEmu::Efb(_) if no_feedback => {}
                msg => apply(&mut sys, &mut live, msg),
            }
        }
        for (_, path) in save_states.iter().filter(|s| s.0 == index) {
            let state = sys.save_state();
            match write_state(path, index, &state) {
                Ok(()) => say!("saved {} at field {index} ({} MB)", path.display(), state.len() >> 20),
                Err(e) if checkpoint_field.is_some() => {
                    let _ = frames.send(Err(format!("--save-state at field {index}: {e}")));
                }
                Err(e) => say_err!("{e}"),
            }
            if checkpoint_field.is_some() {
                break 'fields;
            }
        }
        for (_, path) in dump_ram.iter().filter(|s| s.0 == index) {
            let mut b = sys.mem.ram(0x8000_0000, guest_mem::MEM1_SIZE).unwrap_or_default().to_vec();
            b.extend_from_slice(sys.mem.ram(0x9000_0000, guest_mem::MEM2_SIZE).unwrap_or_default());
            match std::fs::write(path, b) {
                Ok(()) => say!("dumped RAM to {} at field {index} (r13 {:#010x}, r2 {:#010x})", path.display(), sys.cpu.gpr[13], sys.cpu.gpr[2]),
                Err(e) => say_err!("{}: {e}", path.display()),
            }
        }
        if course.is_some() && sys.mem.read_u16(SCENE_REQUEST.va()) == Ok(7) {
            if let Err(e) = switch_course(&mut sys, course.take().unwrap()) {
                let _ = frames.send(Err(format!("--course: {e}")));
                break;
            }
        }
        if hash_every != 0 && index % hash_every == 0 {
            say!("hash at field {index}: {:016x}", sys.mem.hash());
            if hash_gx {
                say!("gx hash at field {index}: {gx_digest:016x}");
            }
        }
        let (mut inputs, ir) = controls(&live, &script, index, snap_players.unwrap_or(0));
        if let Some(exercise) = &mut sprite_exercise {
            exercise.step_before_field(&mut sys, index, &mut inputs);
        }
        {
            let mut hw = sys.hw.borrow_mut();
            for (i, input) in inputs.into_iter().enumerate() {
                if let Some(log) = &mut input_log {
                    let now = (input.buttons, input.shake, (input.tilt * 10.0).round() as i32);
                    if now != log[i] {
                        log[i] = now;
                        say!("input: field {index} player {}: buttons {:#06x}{} tilt {:+.2}", i + 1, input.buttons, if input.shake { " shake" } else { "" }, input.tilt);
                    }
                }
                hw.ios.bt.set_input(i, input);
                hw.ios.bt.set_ir_lights(i, ir[i].map(IrPointer::lights));
            }
        }
        {
            let aspect = display.aspect;
            let wide = if (aspect - hle_os::display::ASPECT_16_9).abs() < 1e-4 { 0.0 } else { aspect };
            sys.set_screen_aspect(aspect);
            sys.display.wide = wide;
            sys.display.depth_blur = display.depth_blur;
            let mut hw = sys.hw.borrow_mut();
            if sent_display.0 != wide {
                hw.gpu.set_wide(wide);
            }
            if sent_display.1 != display.spinning_coins {
                hw.gpu.set_patches(display.spinning_coins);
            }
            sent_display = (wide, display.spinning_coins);
        }
        let started = Instant::now();
        let waited = sys.hw.borrow().gpu.waited();
        let trace_field = gx_trace.as_ref().filter(|trace| trace.fields.contains(&index));
        if let Some(trace) = trace_field {
            if !gx_trace_started {
                if let Err(error) = sys.start_gx_trace_with_ram(
                    &trace.path,
                    trace.pcs.clone(),
                    trace.ram_watches.clone(),
                ) {
                    let _ = frames.send(Err(format!("--gx-trace {error}")));
                    break;
                }
                gx_trace_started = true;
            }
            sys.hw.borrow_mut().begin_gx_trace_field(index, sys.cpu.cycles);
        }
        let r = run_field(&mut sys);
        let r = direct
            .as_ref()
            .map_or(Ok(()), DirectExecution::check)
            .and(r);
        let shut_down = sys.shutdown_requested();
        let trace_result = if let Some(trace) = trace_field {
            sys.hw
                .borrow_mut()
                .finish_gx_trace_field(sys.cpu.cycles, r.is_ok() && !shut_down)
                .map_err(|e| format!("--gx-trace {}: {e}", trace.path.display()))
        } else {
            Ok(())
        };
        if let Err(e) = r.and(trace_result) {
            let _ = frames.send(Err(e));
            break;
        }
        if shut_down {
            say!("Wii shut down");
            let _ = frames.send(match checkpoint_field {
                Some(field) => Err(format!("Wii shut down before checkpoint field {field}")),
                None => Ok(None),
            });
            break;
        }
        // Bulk writes the GX thread watches (`gx::texture::CHUNKED`) count
        // again now they are done.
        sys.mem.settle();
        if let Some(exercise) = &mut sprite_exercise {
            exercise.after_field(&sys);
        }
        // Player 1 for Space Smart Spin (reading changes nothing).
        let motion = player_motion(&sys.mem, 0);
        player.store(motion.map_or(0, |(state, vertical)| u64::from(state) << 32 | u64::from(vertical.to_bits())), Ordering::Relaxed);
        let emu = started.elapsed();
        let gx_wait = sys.hw.borrow().gpu.waited() - waited;
        if emu > FIELD {
            totals.slow_fields.push((index, emu, gx_wait));
        }
        totals.gx_wait += gx_wait;
        {
            let mut hw = sys.hw.borrow_mut();
            let played = hw.dsp.drain_audio();
            if audio.is_some() || wav.is_some() {
                for batch in played {
                    if let Some(a) = &audio {
                        a.push(&batch.samples, batch.rate);
                    }
                    if let Some(w) = &mut wav {
                        if let Err(e) = w.write(&batch.samples, batch.rate) {
                            say_err!("WAV: {e}");
                            wav = None;
                        }
                    }
                }
            }
        }
        if watch_player && index % 10 == 0 {
            for i in 0..REMOTES {
                if let Some([x, y]) = player_position(&sys.mem, i) {
                    let who = if i == 0 { String::new() } else { format!(" {}", i + 1) };
                    say!("player{who} at field {index}: x {x:.1} y {y:.1}");
                }
            }
        }
        totals.cpu_time += emu;
        totals.steps = sys.steps;
        totals.recomp_steps = sys.recomp_steps;
        totals.recomp_entries = sys.recomp_entries;
        totals.recomp_changed = sys.recomp.as_ref().map_or(0, |r| r.changed);
        (totals.light_texture_calls, totals.light_texture_skips) = (sys.light_textures.calls, sys.light_textures.skips);
        let (xfb, now_peeks, remotes) = {
            let mut hw = sys.hw.borrow_mut();
            let remotes = std::array::from_fn(|i| hw.ios.bt.remote_status(i));
            // The GX threads finish the field's output (transform, and the
            // interpolation records above 60 fps) while this thread sleeps
            // until the field's slot ends; it used to wait for them first.
            hw.gpu.request_output();
            (hw.xfb_addr(), hw.efb_peeks, remotes)
        };
        let wants_efb = now_peeks != peeks && !no_feedback;
        peeks = now_peeks;
        let time = if unpaced {
            Instant::now()
        } else {
            wait_for_field(&mut due)
        };
        let (out, output_wait, gx_model_replacements, gx_layout_replacements) = {
            let mut hw = sys.hw.borrow_mut();
            let waited = hw.gpu.waited();
            let out = hw.gpu.finish_output();
            let output_wait = hw.gpu.waited() - waited;
            totals.output_wait += output_wait;
            if hash_gx {
                gx_digest = (gx_digest.rotate_left(13) ^ out.digest()).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            }
            let models = hw.native_gx_model_replacements;
            let layouts = hw.native_gx_layout_replacements;
            let field_models = models - std::mem::replace(&mut gx_models_so_far, models);
            let field_layouts = layouts - std::mem::replace(&mut gx_layouts_so_far, layouts);
            (out, output_wait, field_models, field_layouts)
        };
        let frame = GameFrame {
            started,
            calls: sys.call_counts(),
            out,
            xfb,
            time,
            emu,
            gx_wait,
            output_wait,
            index,
            gx_model_replacements,
            gx_layout_replacements,
            wants_efb,
            remotes,
        };
        if frames.send(Ok(Some(frame))).is_err() {
            break;
        }
        if let Some(bench) = &mut totals.bench {
            bench.fields.record(started, Instant::now());
        }
        if let Some(window) = wake_window {
            let _ = window.send_event(());
        }
        index += 1;
    }
    if let Some(direct) = direct {
        if let Err(e) = direct.finish(sys.version) {
            let _ = frames.send(Err(e));
        }
    }
    // Lines from the loop first.
    crate::say::flush();
    if profile {
        print_profile(&sys.slices.borrow().samples.clone().unwrap_or_default());
    }
    if let Some(path) = code_profile {
        let mut starts: Vec<u32> = sys.blocks.starts.take().unwrap_or_default().into_iter().collect();
        starts.sort_unstable();
        let text: String = starts.iter().map(|a| format!("{a:08x}
")).collect();
        match std::fs::write(&path, text) {
            Ok(()) => println!("code profile: {} block starts in {}", starts.len(), path.display()),
            Err(e) => eprintln!("{}: {e}", path.display()),
        }
    }
    if let Some(w) = wav {
        if let Err(e) = w.finish() {
            eprintln!("WAV: {e}");
        }
    }
    let (played, dropouts) = audio.as_ref().map_or((false, 0), crate::audio::Audio::playback_health);
    totals.audio_dropouts = dropouts;
    if let Some(bench) = &mut totals.bench {
        bench.audio_playback_observed = played;
        bench.audio_dropouts = totals.audio_dropouts;
        bench.native_bodies_run = sys.call_counts().0 + sys.native_game_report().0;
        bench.ppc_instructions = sys.steps.saturating_sub(initial_guest_steps);
    }
    totals.thread_cpu = crate::win::thread_cpu_time() - cpu_at_start;
    totals.texture_pack = pack_stats;
    if let Some((calls, bytes)) = sys.native_memcpy_commits() {
        say!("native memcpy: committed_calls={calls} committed_bytes={bytes}");
    }
    if let Some((budget, profile)) = game_profile {
        let (validated, failed) = sys.native_game_report();
        let profile = port_update::install::hex(&profile);
        say!("native game bodies v1: mode=accounted profile={profile} budget={budget} validated={validated} failed={failed}");
    }
    if let Some(exercise) = sprite_exercise {
        say!("{}", exercise.summary());
    }
    if sys.native_count() > 0 {
        let (validated, failed) = sys.native_report();
        let waiting = sys.native_waiting().map(|a| format!(", still waiting on {a:#010x}")).unwrap_or_default();
        say!(
            "native bodies: {} switched, lockstep validated={validated} failed={failed} inconclusive={}{waiting}",
            sys.native_count(),
            sys.native_inconclusive()
        );
        for (addr, validated, failed, inconclusive) in sys.native_per_body() {
            say!("native body {addr:#010x}: validated={validated} failed={failed} inconclusive={inconclusive}");
        }
    }
    if let Some(([calls, guest_calls, other_thread, fpu_off], off)) = sys.native_direct_report() {
        if let Some(bench) = &mut totals.bench {
            bench.fpu_off_skips = fpu_off;
            bench.fpu_off_skips_observed = true;
        }
        say!("native direct: {calls} bodies run, {guest_calls} guest calls from them; left to the original: {other_thread} on another thread, {fpu_off} with the FPU off, {} bodies for good", off.len());
        say!(
            "native nested: {} of {guest_calls} calls went directly to Rust",
            sys.native_nested_calls()
        );
        for (addr, why) in off {
            say!("native direct {addr:#010x}: {why:?}");
        }
    }
    if native_ax_pcm16 {
        let blocks = sys.hw.borrow().dsp.ax.native_linear_pcm16_blocks();
        say!("native AX PCM16: blocks={blocks}");
    }
    if native_ax_adpcm {
        let blocks = sys.hw.borrow().dsp.ax.native_linear_adpcm_blocks();
        say!("native AX ADPCM: blocks={blocks}");
    }
    if native_ax_pcm8 {
        let blocks = sys.hw.borrow().dsp.ax.native_linear_pcm8_blocks();
        say!("native AX PCM8: blocks={blocks}");
    }
    if native_ax_cubic_src {
        let blocks = sys.hw.borrow().dsp.ax.native_cubic_src_blocks();
        say!("native AX cubic SRC: blocks={blocks}");
    }
    if native_ax_direct_src2 {
        let blocks = sys.hw.borrow().dsp.ax.native_direct_src2_blocks();
        say!("native AX direct SRC2: blocks={blocks}");
    }
    if native_ax_fixed_src1 {
        let blocks = sys.hw.borrow().dsp.ax.native_fixed_src1_blocks();
        say!("native AX fixed SRC1: blocks={blocks}");
    }
    if ax_main_dsp_coefficients.is_some() {
        let blocks = sys.hw.borrow().dsp.ax.native_polyphase_src_blocks();
        say!("native AX polyphase SRC: blocks={blocks}");
    }
    if ax_remote_dsp_coefficients.is_some() {
        let blocks = sys.hw.borrow().dsp.ax.remote_src_blocks();
        say!("native AX remote SRC: blocks={blocks}");
    }
    if let Some(binding) = &e1_stream_binding {
        say!("{}", binding.input_report());
        let (calls, bytes) = sys.e1_ring_copy_commits();
        say!("E1 stream binding: calls={calls} bytes={bytes}");
    }
    if hash_every != 0 {
        let hw = sys.hw.borrow();
        let models = hw.native_gx_model_replacements;
        let layouts = hw.native_gx_layout_replacements;
        say!("native GX model: replacements={models}");
        say!("native GX layout: replacements={layouts}");
    }
    if hash_every != 0
        || native_ax_pcm16
        || native_ax_adpcm
        || native_ax_pcm8
        || native_ax_cubic_src
        || native_ax_direct_src2
        || native_ax_fixed_src1
        || ax_main_dsp_coefficients.is_some()
        || ax_remote_dsp_coefficients.is_some()
        || e1_stream_binding.is_some()
        || sys.native_count() > 0
    {
        crate::say::flush();
    }
    totals
}

/// Runs the game thread without a window until it stops by itself
/// (`opts.stop_after`). With `efb`, render every field and sample EFB and XFB hashes.
/// The guest gets no renderer feedback or host input in either case.
/// Returns the totals and the fields run.
pub fn run_headless(
    game: PathBuf,
    opts: EmuOptions,
    mut perf: Option<crate::perf::Perf>,
    mut efb: Option<crate::efb_hash::EfbHash>,
    mut bench: Option<(&mut crate::perf::BenchmarkSamples, &mut BenchmarkGame)>,
) -> Result<(Totals, u64), String> {
    let mut emu = Emu::spawn(game, opts, None);
    // As a window at 60 fps (no frame interpolation) asks for.
    let _ = emu.to_emu.send(ToEmu::Interpolate(false));
    // GX output as the Vulkan renderer asks for it (for timing checks:
    // there is no renderer to draw it).
    if efb.is_none() && std::env::var_os("NSMBW_GPU_VERTICES").is_some() {
        let _ = emu.to_emu.send(ToEmu::GpuVertices(true));
    }
    let mut fields = 0;
    let mut error = None;
    // Ends when the game thread stops and drops its sender.
    for f in emu.frames.iter() {
        match f {
            Ok(Some(f)) => {
                fields += 1;
                if let Some(efb) = &mut efb {
                    match efb.draw_field(f.index, f.xfb, &f.out) {
                        Ok(Some(hashes)) => hashes.report_sample(
                            f.index,
                            [f.gx_model_replacements, f.gx_layout_replacements],
                            |line| println!("{line}"),
                        ),
                        Ok(None) => {}
                        Err(e) => {
                            error = Some(e);
                            break;
                        }
                    }
                }
                if let Some(p) = &mut perf {
                    p.field(&f, Duration::ZERO, None);
                }
                if let Some((samples, _)) = &mut bench {
                    samples.record(f.started, Instant::now());
                }
                let _ = emu.to_emu.send(ToEmu::Recycle(Box::new(f.out)));
            }
            Ok(None) => break,
            Err(e) => {
                error = Some(e);
                break;
            }
        }
    }
    let mut totals = emu.stop();
    if let Some((_, game)) = bench {
        *game = totals.bench.take().unwrap_or_default();
    }
    if error.is_none() {
        if let Some(efb) = &mut efb {
            error = efb.finish().err();
        }
    }
    if let Some(p) = &mut perf {
        p.finish();
    }
    error.map_or(Ok((totals, fields)), Err)
}

impl Emu {
    pub fn spawn(game: PathBuf, opts: EmuOptions, wake_window: Option<EventLoopProxy<()>>) -> Self {
        // Room for a few fields: the game thread sends a field's output
        // when its slot ends, and must not wait there for a render.
        let (frames_tx, frames) = mpsc::sync_channel(4);
        let (to_emu, to_emu_rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let player = Arc::new(AtomicU64::new(0));
        let (s, p) = (stop.clone(), player.clone());
        let thread = std::thread::Builder::new()
            .name("game".into())
            .stack_size(64 << 20)
            .spawn(move || {
                let totals = run(
                    game,
                    opts,
                    frames_tx,
                    to_emu_rx,
                    s,
                    p,
                    wake_window.as_ref(),
                );
                if let Some(window) = wake_window {
                    let _ = window.send_event(());
                }
                totals
            })
            .expect("spawn the game thread");
        Self { frames, to_emu, player, stop, thread: Some(thread) }
    }

    /// This machine's player after the last field: their state and vertical
    /// move ([`player_motion`]); `None` outside a course.
    pub fn player(&self) -> Option<(u32, f32)> {
        let v = self.player.load(Ordering::Relaxed);
        (v != 0).then(|| ((v >> 32) as u32, f32::from_bits(v as u32)))
    }

    /// Stops the game thread and returns its totals.
    pub fn stop(&mut self) -> Totals {
        self.stop.store(true, Ordering::Relaxed);
        // Unblock a pending send.
        while self.frames.try_recv().is_ok() {}
        self.thread.take().map(|t| t.join().unwrap_or_default()).unwrap_or_default()
    }
}

#[cfg(test)]
#[test]
fn strict_stop_survives_a_discarded_guest_error() {
    let direct = DirectExecution {
        cpu: guest_cpu::direct::Session::start(&[], false, true).unwrap(),
        profile: None,
    };
    direct.check().unwrap();
    let mut cpu = guest_cpu::Cpu::new();
    let mut mem = guest_mem::Mem::new(Box::new(guest_mem::NullMmio));
    cpu.pc = 0x8000_4000;
    let _ = cpu.step(&mut mem);
    assert_eq!(
        direct.check().unwrap_err(),
        "strict CPU: no compiled block at 0x80004000"
    );
    assert_eq!(cpu.cycles, 0);
}

#[cfg(test)]
mod press_tests {
    use super::*;

    #[test]
    fn scripted_ir_overlaps_buttons_and_expires_per_remote() {
        let script = parse_script("10:ir=0.25,0.75+a:4 p2:11:ir=1,0:2 12:ir=off:1").unwrap();
        let live = ([Input::default(); REMOTES], [None; REMOTES]);
        let left = IrPointer::new(0.25, 0.75);
        let corner = IrPointer::new(1.0, 0.0);
        for (field, expected) in [(9, [None; REMOTES]), (10, [left, None, None, None]),
            (11, [left, corner, None, None]), (12, [None, corner, None, None]),
            (13, [left, None, None, None]), (14, [None; REMOTES])]
        {
            let (pads, ir) = controls(&live, &script, field, 0);
            assert_eq!(ir, expected, "field {field}");
            assert_eq!(pads[0].buttons, if (10..14).contains(&field) { button::A } else { 0 });
        }
    }

    #[test]
    fn scripted_ir_rejects_invalid_aims_and_multiple_overrides() {
        for value in ["0:ir=nan,0", "0:ir=0,1.1", "0:ir=0", "0:ir=0,1,0", "0:ir=off+ir=0,1"] {
            assert!(parse_press(value).is_err(), "{value}");
        }
    }

    #[test]
    fn scripted_ir_only_overrides_its_remote_until_the_press_ends() {
        let script = parse_script("p2:10:ir=0,1:2 p3:10:ir=off:1 p4:11:ir=1,0+2:1").unwrap();
        let center = IrPointer::new(0.5, 0.5);
        let live = ([Input::default(); REMOTES], [center, None, center, None]);

        let (pads, ir) = controls(&live, &script, 10, 0);
        assert_eq!(pads.map(|pad| pad.connected), [false, true, true, false]);
        assert_eq!(ir, [center, IrPointer::new(0.0, 1.0), None, None]);

        let (pads, ir) = controls(&live, &script, 11, 0);
        assert_eq!(pads.map(|pad| pad.buttons), [0, 0, 0, button::TWO]);
        assert_eq!(
            ir,
            [
                center,
                IrPointer::new(0.0, 1.0),
                center,
                IrPointer::new(1.0, 0.0)
            ]
        );

        let (pads, ir) = controls(&live, &script, 12, 0);
        assert_eq!(pads.map(|pad| pad.connected), [false, true, true, true]);
        assert_eq!(ir, live.1);
    }

    #[test]
    fn multiplayer_exercise_connects_remotes_without_scripted_presses() {
        let mut live = ([Input::default(); REMOTES], [None; REMOTES]);
        live.0[0].connected = true;
        for players in 2..=REMOTES {
            let (pads, _) = controls(&live, &[], 6525, players);
            assert_eq!(
                pads.map(|pad| pad.connected),
                std::array::from_fn(|slot| slot < players)
            );
        }
        assert_eq!(live.0.map(|pad| pad.connected), [true, false, false, false]);
    }

    #[test]
    fn four_players_record_and_play_back_in_field_order() {
        use guest_mem::snap::{Snap, Snapshot};

        let script = parse_script("0:2:4 p2:1:1+right:3 p3:2:a:2 p4:3:shake+down:1").unwrap();
        let mut live = ([Input::default(); REMOTES], [None; REMOTES]);
        live.0[0].tilt = -0.25;
        live.0[3].tilt = 0.75;
        let recorded =
            std::array::from_fn::<_, 8, _>(|field| controls(&live, &script, field as u64, 0).0);
        assert_eq!(
            recorded[0].map(|input| input.connected),
            [true, false, false, false]
        );
        assert_eq!(recorded[3].map(|input| input.connected), [true; REMOTES]);
        assert!(recorded[3][3].shake);
        assert!(!recorded[4][3].shake);

        // The input snapshot encoding is also the netplay wire encoding.
        let mut writer = Snap::saver();
        let mut frames = recorded;
        frames.snap(&mut writer);
        let bytes = writer.into_bytes();
        let mut reader = Snap::loader(bytes.clone());
        let mut replayed = [[Input::default(); REMOTES]; 8];
        replayed.snap(&mut reader);
        reader.finish().unwrap();
        assert_eq!(replayed, recorded);
        let mut retake = Snap::saver();
        replayed.snap(&mut retake);
        assert_eq!(retake.into_bytes(), bytes);
    }

    #[test]
    fn stalled_native_field_uses_the_rebased_timestamp() {
        let now = Instant::now();
        let mut due = now - FIELD * 4;
        let slot = wait_for_field(&mut due);
        assert!(slot >= now);
        assert_eq!(due - slot, Duration::from_nanos(16_683_333));
    }

    #[test]
    fn native_field_wait_keeps_real_ntsc_cadence() {
        const NTSC_FIELD: Duration = Duration::from_nanos(16_683_333);
        let start = Instant::now();
        let mut due = start + NTSC_FIELD;
        for _ in 0..4 {
            let expected = due;
            let slot = wait_for_field(&mut due);
            assert!(slot >= expected);
            assert_eq!(due - slot, NTSC_FIELD);
            assert!(Instant::now() + Duration::from_micros(100) >= slot);
        }
        assert!(start.elapsed() >= NTSC_FIELD * 4 - Duration::from_micros(100));
    }

    #[test]
    fn scripted_buttons() {
        let (s, ir) = parse_actions("2+right+shake").unwrap();
        assert_eq!(ir, None);
        assert_eq!(s.buttons, button::TWO | button::RIGHT);
        assert!(s.shake);
        assert!(parse_actions("x").is_err());
        let p = parse_script("10:a # boot\np2:20:2+right:3").unwrap();
        assert_eq!((p[0].player, p[0].start, p[0].count, p[0].input.buttons), (0, 10, 6, button::A));
        assert_eq!((p[1].player, p[1].start, p[1].count), (1, 20, 3));
    }
}
