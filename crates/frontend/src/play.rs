//! The game in a window. The game runs on its own thread (`emu`), one
//! video field at a time at 59.94 Hz; this thread renders each field's GX
//! output as it arrives and presents:
//!
//! - at 60 fps (native), every field as it is;
//! - at higher rates (90 .. 360, or unlocked), in-between frames: the two
//!   newest fields are drawn with every paired draw's matrices interpolated
//!   (`gx::interp`), one field behind real time. The game itself still
//!   advances 59.94 times a second.
//!
//! Hotkeys (F1 shows them) change the display settings and save them to
//! `settings.toml`.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::gfx::Renderer;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use crate::emu::{Controls, Emu, EmuOptions, GameFrame, ToEmu, FIELD};
use crate::overlay;
use crate::say::{say, say_err};
use crate::settings::{self, Settings, WideMode};
use hle_ios::bt::{RemoteStatus, REMOTES};

pub struct Options {
    pub game: PathBuf,
    /// Exit after this many game frames.
    pub max_frames: Option<u64>,
    /// With `max_frames`: save the last frame's XFB here.
    pub screenshot: Option<PathBuf>,
    /// Run the game as fast as possible (frames shown as they come).
    pub unpaced: bool,
    pub gpu_vertex_pull: bool,
    pub ir_pointer: bool,
    pub controller_profiles: [Option<bool>; input::PLAYERS],
    pub settings: Settings,
    /// Tracing, profiling and scripted input for the game thread.
    pub emu: EmuOptions,
    /// Screenshots of given game frames (1-based field numbers; after
    /// `--load-state` they carry on from the state's).
    pub shots: Vec<(u64, PathBuf)>,
    /// Print frames shown and game speed once a second.
    pub log_fps: bool,
    /// Time every field (`crate::perf`).
    pub perf: Option<crate::perf::Options>,
}

/// Fields kept for interpolation; older ones are dropped and their evicted
/// textures released.
const QUEUE: usize = 3;

/// A field kept for frames shown in between; its output is shared with the
/// [`Mover`] thread while it pairs the field with the one before.
struct Queued {
    index: u64,
    time: Instant,
    xfb: u32,
    out: Arc<gx::Output>,
}

/// What moves a field's draws between it and the field before
/// (`gx::interp::pair` and `moves`, about 3 ms a field on the world map),
/// built on a thread of its own as soon as the field arrives: by the time
/// frames are shown between the two (a field later), the window thread only
/// uploads it.
struct Mover {
    jobs: Sender<(u64, u64, Arc<gx::Output>, Arc<gx::Output>)>,
    done: Receiver<((u64, u64), gx::interp::Moves)>,
    ready: VecDeque<((u64, u64), gx::interp::Moves)>,
}

impl Mover {
    fn spawn() -> Self {
        let (jobs, rx) = mpsc::channel::<(u64, u64, Arc<gx::Output>, Arc<gx::Output>)>();
        let (tx, done) = mpsc::channel();
        std::thread::Builder::new()
            .name("interp".into())
            .spawn(move || {
                for (ia, ib, a, b) in rx {
                    let moves = gx::interp::moves(&a, &b, &gx::interp::pair(&a, &b));
                    if tx.send(((ia, ib), moves)).is_err() {
                        break;
                    }
                }
            })
            .expect("spawn the interpolation thread");
        Self { jobs, done, ready: VecDeque::new() }
    }

    /// The moves for `key` if they are built; older ones are dropped.
    fn take(&mut self, key: (u64, u64)) -> Option<gx::interp::Moves> {
        self.ready.extend(self.done.try_iter());
        self.ready.retain(|(k, _)| k.1 >= key.1);
        let i = self.ready.iter().position(|(k, _)| *k == key)?;
        self.ready.remove(i).map(|(_, m)| m)
    }
}

/// A field whose emulation takes longer than this is logged.
const SLOW_FIELD: Duration = Duration::from_millis(20);

struct App {
    opts: Options,
    settings: Settings,
    emu: Option<Emu>,
    wake_window: EventLoopProxy<()>,
    native_wake: NativeWake,
    // Declared before `window`: the Vulkan surface must be destroyed first.
    renderer: Option<Renderer>,
    window: Option<Window>,
    error: Option<String>,
    queue: VecDeque<Queued>,
    mover: Option<Mover>,
    games: u64,
    presented: u64,
    bench_samples: Option<crate::perf::BenchmarkSamples>,
    bench_game: Option<crate::emu::BenchmarkGame>,
    last_present: Instant,
    next_display: Instant,
    /// Recent display frame times (ms) for the performance monitor.
    times: VecDeque<f32>,
    title_at: Instant,
    title_presents: PresentCounts,
    title_games: u64,
    title_coalesced: u64,
    shown_fps: f32,
    game_fps: f32,
    emu_ms: f32,
    /// The newest field's call totals, those a second ago, and the share of
    /// that second's game calls the Rust rewrite did not run (percent).
    calls: (u64, u64),
    calls_at: (u64, u64),
    not_rust: f32,
    render_ms: f32,
    /// Render-thread time this second (for --log-fps): new fields taken in,
    /// fields prepared for in-between frames, and frames shown.
    spent: [Duration; 3],
    help: bool,
    slow_fields: u64,
    /// `--perf`.
    perf: Option<crate::perf::Perf>,
    done: bool,
    inputs: input::Inputs,
    sent_input: Option<Controls>,
    /// What the game thread was last told about interpolation records.
    sent_interpolate: Option<bool>,
    /// What `ToEmu::GpuVertices` last said.
    sent_gpu_vertices: Option<bool>,
    direct3d_vertex_pull: bool,
    /// A `--shot` to take from the next in-between frame.
    pending_shot: Option<PathBuf>,
    remotes: [RemoteStatus; REMOTES],
    /// The game started in widescreen (it reads 4:3 or not at boot).
    booted_widescreen: bool,
    /// What the game thread was last told about the picture.
    sent_display: Option<crate::emu::DisplayOptions>,
    /// Optional cross-renderer field probe (`NSMBW_PROBE_FIELD`).
    probe_field: Option<u64>,
    textures: HashMap<u32, gx::texture::NewTexture>,
}

/// Sleeps until `deadline`, then spins the last stretch: a sleep can
/// overshoot by a millisecond, a third of a 360 fps frame.
fn wait_until(deadline: Instant) {
    // A high-resolution timer wakes within a fraction of a millisecond; the
    // rest is a short spin (at 400 fps a frame is only 2.5 ms).
    const SPIN: Duration = Duration::from_micros(250);
    let now = Instant::now();
    if deadline > now + SPIN {
        crate::win::sleep(deadline - now - SPIN);
    }
    while Instant::now() < deadline {
        std::thread::yield_now();
    }
}

/// Whether to omit draws and whether to present a field in the window.
fn field_draw_plan(
    skip_candidate: bool,
    present: bool,
    needs_readback: bool,
    native_shot: bool,
) -> (bool, bool) {
    let skip = skip_candidate && !needs_readback;
    (skip && !native_shot, present && !skip)
}

struct NativeWake {
    next_poll: Instant,
    poll_requested: bool,
}

#[derive(Default)]
struct PresentCounts {
    shown: u64,
    declined: u64,
}

impl PresentCounts {
    fn record(&mut self, requested: bool, shown: bool) {
        if shown {
            self.shown += 1;
        } else if requested {
            self.declined += 1;
        }
    }
}

#[test]
fn native_present_count_excludes_declined_and_coalesced_fields() {
    let mut counts = PresentCounts::default();
    counts.record(true, true);
    counts.record(true, false);
    counts.record(false, false);
    assert_eq!((counts.shown, counts.declined), (1, 1));
}

impl NativeWake {
    /// Fields and digital input changes can wake the window early. The
    /// deadline also polls controllers when fields are absent.
    fn should_poll(&mut self, now: Instant) -> bool {
        if !std::mem::take(&mut self.poll_requested) && now < self.next_poll {
            return false;
        }
        self.next_poll = now + FIELD;
        true
    }
}

#[test]
fn native_updates_wake_before_the_controller_poll_deadline() {
    let start = Instant::now();
    let mut wake = NativeWake {
        next_poll: start,
        poll_requested: false,
    };
    assert!(wake.should_poll(start));
    assert!(!wake.should_poll(start + FIELD / 2));

    wake.poll_requested = true;
    let field = start + FIELD / 2;
    assert!(wake.should_poll(field));
    assert!(!wake.should_poll(field));
    assert_eq!(wake.next_poll, field + FIELD);
    assert!(wake.should_poll(field + FIELD));
}

#[test]
fn native_shots_keep_full_draws_without_changing_skip_policy() {
    // A half-rate field keeps its window presentation decision.
    assert_eq!(field_draw_plan(true, true, false, false), (true, false));
    assert_eq!(field_draw_plan(true, true, false, true), (false, false));
    // A coalesced field can also be captured without presenting it.
    assert_eq!(field_draw_plan(true, false, false, true), (false, false));
    assert_eq!(field_draw_plan(true, true, true, false), (false, true));
    assert_eq!(field_draw_plan(false, true, false, true), (false, true));
}

/// The Music, Sound Effects and Menu Sounds volumes, for the mixer.
fn volumes(s: &Settings) -> [u32; 3] {
    [s.volume[1], s.volume[2], s.volume[3]]
}

/// The console's language number (SYSCONF IPL.LNG) for a settings code.
pub fn language_code(language: &str) -> u8 {
    match language {
        "de" => 2,
        "fr" => 3,
        "es" => 4,
        "it" => 5,
        _ => 1,
    }
}

fn on(b: bool) -> &'static str {
    if b {
        "ON"
    } else {
        "OFF"
    }
}

fn gpu_vertices_allowed() -> bool {
    // Cross-renderer field probes always need CPU vertices.
    std::env::var_os("NSMBW_CPU_VERTICES").is_none()
        && std::env::var_os("NSMBW_PROBE_FIELD").is_none()
}

/// Native field presentation has no interpolated frames.
pub(crate) fn uses_native_presentation(fps: u32, unpaced: bool) -> bool {
    matches!(fps, 60 | 30) || unpaced
}

impl App {
    /// 60 or 30 fps, or unpaced runs: no interpolation.
    fn native(&self) -> bool {
        uses_native_presentation(self.settings.fps, self.opts.unpaced)
    }

    /// Every other field is not shown (30 fps, or the battery saver).
    fn half_rate(&self) -> bool {
        (self.settings.fps == 30 || self.settings.battery_saver) && !self.opts.unpaced
    }

    fn start(&mut self, event_loop: &ActiveEventLoop) -> Result<(), String> {
        let mut attrs = Window::default_attributes()
            .with_title(self.title())
            .with_inner_size(LogicalSize::new(1280.0, 720.0));
        if self.settings.fullscreen {
            attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }
        let window = event_loop.create_window(attrs).map_err(|e| e.to_string())?;
        let display = window.display_handle().map_err(|e| e.to_string())?.as_raw();
        let handle = window.window_handle().map_err(|e| e.to_string())?.as_raw();
        // "Native" resolution: enough 480-line multiples to cover the window.
        let scale = if self.settings.scale == 0.0 {
            let monitor = window.current_monitor().map(|m| m.size().height);
            let h = if self.settings.fullscreen {
                monitor.unwrap_or(window.inner_size().height)
            } else {
                window.inner_size().height
            };
            h.div_ceil(480).clamp(1, 8) as f32
        } else {
            self.settings.scale
        };
        let _ = std::fs::create_dir_all("cache");
        let ropts = render::Options {
            scale,
            vsync: self.settings.vsync,
            pipeline_cache: Some(PathBuf::from("cache/pipelines.bin")),
            efb_copies_to_ram: self.settings.efb_copies_to_ram,
        };
        let renderer = crate::gfx::create(self.settings.renderer, display, handle, ropts)?;
        self.direct3d_vertex_pull = false;
        if (self.opts.gpu_vertex_pull || self.settings.gpu_vertex_pull)
            && renderer.api() != render::Api::Vulkan
            && gpu_vertices_allowed()
        {
            match crate::gfx::check_vertex_pull(renderer.as_ref()) {
                Ok(()) => {
                    self.direct3d_vertex_pull = true;
                    println!("{}: GPU vertex pulling verified", renderer.api().name());
                }
                Err(e) => eprintln!(
                    "{}: GPU vertex pulling unavailable: {e}",
                    renderer.api().name()
                ),
            }
        }
        self.booted_widescreen = self.settings.widescreen;
        println!(
            "{} device: {} (debug layer: {}); EFB {}x; {} fps; V-Sync {}",
            renderer.api().name(),
            renderer.device_name(),
            if renderer.validation() { "on" } else { "not available" },
            scale,
            settings::fps_label(self.settings.fps),
            on(self.settings.vsync)
        );
        println!("keys: F1 help, F3 performance monitor, F4 battery saver, F5/F6 frame rate, F7 V-Sync, F9 aspect, F11 fullscreen");
        println!("controls (sideways Wii Remote): arrows D-pad, X/Space 2, Z/Shift 1, C/Ctrl shake, Q/E tilt, B the A button, Enter/Esc +, Tab/- minus, Home HOME; gamepads too");
        // The game reads its aspect ratio and language from SYSCONF once, at boot.
        if let Err(e) = hle_ios::nand::set_widescreen(Path::new("saves/nand"), self.settings.widescreen) {
            eprintln!("SYSCONF: {e}");
        }
        if let Err(e) = hle_ios::nand::set_language(Path::new("saves/nand"), language_code(&self.settings.language)) {
            eprintln!("SYSCONF: {e}");
        }
        crate::audio::VOLUME.store(
            self.settings.volume[0].min(100) as u8,
            std::sync::atomic::Ordering::Relaxed,
        );
        self.apply_controls();
        // Before the game opens its save.
        for r in crate::save_backup::backup(
            Path::new("saves/nand"),
            Path::new(crate::save_backup::DIR),
            std::time::SystemTime::now(),
        ) {
            match r {
                Ok(p) => println!("save backup: {}", p.display()),
                Err(e) => eprintln!("save backup: {e}"),
            }
        }
        let emu = Emu::spawn(
            self.opts.game.clone(),
            EmuOptions {
                unpaced: self.opts.unpaced,
                ..self.opts.emu.clone()
            },
            Some(self.wake_window.clone()),
        );
        let _ = emu.to_emu.send(ToEmu::Volumes(volumes(&self.settings)));
        self.emu = Some(emu);
        self.renderer = Some(renderer);
        self.window = Some(window);
        let now = Instant::now();
        (self.last_present, self.next_display, self.title_at) = (now, now, now);
        Ok(())
    }

    /// The picture's aspect, and whether it widens the game's view: 4:3 (or
    /// 16:9 while the game still runs in 4:3 until the next start), the
    /// game's 16:9, 16:10, or for Ultrawide the window's when it is wider
    /// than 16:9.
    fn picture(&self) -> (f32, bool) {
        const WIDE: f32 = hle_os::display::ASPECT_16_9;
        if !self.settings.widescreen {
            return (4.0 / 3.0, false);
        }
        if !self.booted_widescreen {
            return (WIDE, false);
        }
        match self.settings.wide_mode {
            WideMode::Sixteen9 => (WIDE, false),
            WideMode::Sixteen10 => (1.6, true),
            WideMode::Fill => {
                let size = self
                    .window
                    .as_ref()
                    .map(|w| w.inner_size())
                    .filter(|s| s.width > 0 && s.height > 0);
                // A window a little off 16:9 keeps the game's own picture.
                match size.map(|s| s.width as f32 / s.height as f32) {
                    Some(a) if a > WIDE * 1.01 => (a, true),
                    _ => (WIDE, false),
                }
            }
        }
    }

    /// The picture's shape to the renderer, and to the game thread with the
    /// display options, when they change.
    fn update_picture(&mut self) {
        let (aspect, widened) = self.picture();
        if let Some(r) = &mut self.renderer {
            r.set_aspect(aspect);
            r.set_stretch(if widened {
                aspect / hle_os::display::ASPECT_16_9
            } else {
                1.0
            });
        }
        let d = crate::emu::DisplayOptions {
            aspect: if widened {
                aspect
            } else {
                hle_os::display::ASPECT_16_9
            },
            spinning_coins: self.settings.spinning_coins,
            depth_blur: self.settings.depth_blur,
        };
        if self.sent_display != Some(d) {
            if let Some(emu) = &self.emu {
                let _ = emu.to_emu.send(ToEmu::Display(d));
                self.sent_display = Some(d);
            }
        }
    }

    fn frame(&mut self, event_loop: &ActiveEventLoop) -> Result<(), String> {
        self.update_picture();
        let Some(emu) = &self.emu else { return Ok(()) };
        let interpolate = !self.native();
        if self.sent_interpolate != Some(interpolate) {
            let _ = emu.to_emu.send(ToEmu::Interpolate(interpolate));
            self.sent_interpolate = Some(interpolate);
        }
        let gpu_vertices = gpu_vertices_allowed()
            && self.renderer.as_ref().is_some_and(|r| {
                r.api() == render::Api::Vulkan || (self.direct3d_vertex_pull && !interpolate)
            });
        if self.sent_gpu_vertices != Some(gpu_vertices) {
            let _ = emu.to_emu.send(ToEmu::GpuVertices(gpu_vertices));
            self.sent_gpu_vertices = Some(gpu_vertices);
        }
        self.inputs.set_player(emu.player());
        let controls = self.inputs.poll();
        for (i, r) in self.remotes.iter().enumerate() {
            self.inputs.rumble(i, r.rumble);
        }
        let frame_input = (controls, self.inputs.ir_pointers());
        if self.sent_input != Some(frame_input) {
            let _ = emu.to_emu.send(ToEmu::Input(frame_input));
            self.sent_input = Some(frame_input);
        }
        let mut new = Vec::new();
        let mut shut_down = false;
        loop {
            match emu.frames.try_recv() {
                Ok(Ok(Some(f))) => new.push(f),
                Ok(Ok(None)) => {
                    shut_down = true;
                    break;
                }
                Ok(Err(e)) => return Err(e),
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    return Err("the game thread stopped".into())
                }
            }
        }
        let count = new.len();
        let native = self.native();
        for (i, f) in new.into_iter().enumerate() {
            self.ingest(f, native && i + 1 == count)?;
            if self.done {
                event_loop.exit();
                return Ok(());
            }
        }
        if shut_down {
            event_loop.exit();
            return Ok(());
        }
        if !native {
            self.present_interpolated()?;
        }
        self.update_counters();
        Ok(())
    }

    /// Renders a new field once (uploading its textures and reading back its
    /// EFB copies), presenting it when `present`.
    fn ingest(&mut self, mut f: GameFrame, present: bool) -> Result<(), String> {
        self.games += 1;
        self.title_games += 1;
        self.calls = f.calls;
        let last = self.opts.max_frames.is_some_and(|m| self.games >= m);
        // 30 fps (or the battery saver): every other field is not shown,
        // and only partly drawn (below), unless its EFB is read back.
        let copies = f.out.cmds.iter().any(|c| matches!(c, gx::Cmd::CopyTex(_)));
        let native = self.native();
        let shot = self
            .opts
            .shots
            .iter()
            .find(|(n, _)| *n == f.index + 1)
            .map(|(_, path)| path);
        let coalesced = native && !present && !last;
        if self.opts.log_fps && coalesced {
            self.title_coalesced += 1;
        }
        let alternate_field = self.half_rate() && f.index % 2 == 1;
        let (skip, show) = field_draw_plan(
            alternate_field,
            present || last,
            last || f.wants_efb,
            native && shot.is_some(),
        );
        // Interpolating, a new field is only shown by the in-between frames,
        // which draw it again: unless its EFB is read back (copies to RAM, CPU
        // peeks, a screenshot), it only needs its textures uploaded and its
        // copy targets made.
        let prepare_only = !present
            && !native
            && !last
            && !f.wants_efb
            && !(copies && self.settings.efb_copies_to_ram);
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()) else { return Ok(()) };
        let rects = if show {
            self.overlay_rects(size.width, size.height)
        } else {
            Vec::new()
        };
        let (w, h) = if show { (size.width, size.height) } else { (0, 0) };
        let (Some(renderer), Some(emu)) = (&mut self.renderer, &self.emu) else { return Ok(()) };
        if last {
            renderer.set_screenshot(self.opts.screenshot.clone());
        }
        if let Some(path) = shot {
            // Interpolating, the shot is the next frame shown (in between
            // this field and the one before).
            if native {
                renderer.set_screenshot(Some(path.clone()));
            } else {
                self.pending_shot = Some(path.clone());
            }
            say!(
                "frame {}: {} draws, {} texture copies",
                f.index + 1,
                f.out.cmds.iter().filter(|c| matches!(c, gx::Cmd::Draw(_))).count(),
                f.out.cmds.iter().filter(|c| matches!(c, gx::Cmd::CopyTex(_))).count()
            );
        }
        renderer.set_overlay(rects);
        if let Some(p) = &self.perf {
            p.filter(&mut f.out);
        }
        if let Some(probe) = self.probe_field {
            for t in &f.out.new_textures {
                self.textures.insert(t.id, t.clone());
            }
            for id in &f.out.evicted {
                self.textures.remove(id);
            }
            if probe == f.index + 1 {
                crate::probe::run(&self.textures, &f.out);
            }
        }
        let started = Instant::now();
        let presented = if skip {
            // Its draws up to its last EFB-to-texture copy still run (later
            // fields sample the copies: light textures, every field in a
            // course), and its clears and copies after that (the next field
            // finds the EFB cleared as the game left it); the draws after
            // the last copy, the bulk of the scene, do not.
            let cmds = std::mem::take(&mut f.out.cmds);
            let last_copy = cmds.iter().rposition(|c| matches!(c, gx::Cmd::CopyTex(_)));
            f.out.cmds = cmds
                .iter()
                .enumerate()
                .filter(|&(i, c)| last_copy.is_some_and(|l| i <= l) || !matches!(c, gx::Cmd::Draw(_)))
                .map(|(_, c)| *c)
                .collect();
            let used = f.out.cmds.iter().filter_map(|c| match c {
                gx::Cmd::Draw(d) => f
                    .out
                    .indices
                    .get(d.first as usize..(d.first + d.count) as usize)?
                    .iter()
                    .max()
                    .map(|&m| m as usize + 1),
                _ => None,
            });
            let used = used.max().unwrap_or(0).min(f.out.vertices.len());
            let r = renderer.render(&f.out, &f.out.vertices[..used], true, f.xfb, 0, 0);
            f.out.cmds = cmds;
            r.map_err(|e| e.to_string())?;
            false
        } else if prepare_only {
            // The copies make their target textures (their contents come
            // from the in-between frames, which run them again).
            let cmds = f
                .out
                .cmds
                .iter()
                .filter(|c| matches!(c, gx::Cmd::CopyTex(_)))
                .copied()
                .collect();
            let uploads = gx::Output {
                new_textures: std::mem::take(&mut f.out.new_textures),
                cmds,
                ..Default::default()
            };
            renderer
                .render(&uploads, &[], true, f.xfb, 0, 0)
                .map_err(|e| e.to_string())?;
            false
        } else {
            renderer
                .render(&f.out, &f.out.vertices, true, f.xfb, w, h)
                .map_err(|e| e.to_string())?
        };
        if native && presented {
            if let Some(samples) = &mut self.bench_samples {
                samples.record(f.started, Instant::now());
            }
        }
        self.render_ms = started.elapsed().as_secs_f32() * 1000.0;
        self.spent[0] += started.elapsed();
        if let Some(p) = &mut self.perf {
            p.field(&f, started.elapsed(), renderer.gpu_time());
        }
        let writebacks = renderer.take_writebacks();
        if !writebacks.is_empty() {
            let _ = emu.to_emu.send(ToEmu::Writebacks(writebacks));
        }
        if f.wants_efb {
            let snap = renderer.efb_snapshot().map_err(|e| e.to_string())?;
            let _ = emu.to_emu.send(ToEmu::Efb(snap));
        }
        self.emu_ms = f.emu.as_secs_f32() * 1000.0;
        for (i, (old, new)) in self.remotes.iter().zip(f.remotes).enumerate() {
            if old.connected != new.connected {
                say!(
                    "Wii Remote {}: {}",
                    i + 1,
                    if new.connected { "connected" } else { "disconnected" }
                );
            }
        }
        self.remotes = f.remotes;
        if f.emu > SLOW_FIELD {
            self.slow_fields += 1;
            if self.slow_fields <= 20 || self.slow_fields.is_power_of_two() {
                say_err!(
                    "slow field {}: emulation {:.1} ms, render {:.1} ms ({} slow so far)",
                    f.index,
                    self.emu_ms,
                    self.render_ms,
                    self.slow_fields
                );
            }
        }
        self.record_present(show, presented);
        let queued = Queued { index: f.index, time: f.time, xfb: f.xfb, out: Arc::new(f.out) };
        if !native {
            if let Some(prev) = self.queue.back() {
                let mover = self.mover.get_or_insert_with(Mover::spawn);
                let _ = mover
                    .jobs
                    .send((prev.index, queued.index, prev.out.clone(), queued.out.clone()));
            }
        }
        self.queue.push_back(queued);
        while self.queue.len() > QUEUE {
            let old = self.queue.pop_front().unwrap();
            if let Some(r) = &mut self.renderer {
                r.evict(&old.out.evicted);
            }
            // Its buffers go back to the GX threads unless the mover still
            // holds it (then they are freed).
            if let (Some(emu), Ok(out)) = (&self.emu, Arc::try_unwrap(old.out)) {
                let _ = emu.to_emu.send(ToEmu::Recycle(Box::new(out)));
            }
        }
        if last {
            self.done = true;
        }
        Ok(())
    }

    /// One in-between frame, one field behind real time.
    fn present_interpolated(&mut self) -> Result<(), String> {
        if self.settings.fps != 0 {
            let period = Duration::from_secs_f64(1.0 / f64::from(self.settings.fps));
            wait_until(self.next_display);
            // Catch up after a slow frame, but not by more than two.
            self.next_display += period;
            let now = Instant::now();
            if now > self.next_display + 2 * period {
                self.next_display = now;
            }
        }
        if self.queue.is_empty() {
            return Ok(());
        }
        let now = Instant::now();
        let shown = now.checked_sub(FIELD).unwrap_or(now);
        let q = &self.queue;
        let (a, b, t) = match (0..q.len() - 1).find(|&i| q[i].time <= shown && shown < q[i + 1].time)
        {
            Some(i) => {
                let span = (q[i + 1].time - q[i].time).as_secs_f32().max(1e-6);
                (i, i + 1, (shown - q[i].time).as_secs_f32() / span)
            }
            None if q.len() >= 2 && shown >= q[q.len() - 1].time => {
                (q.len() - 2, q.len() - 1, 1.0)
            }
            None => (0, 0, 1.0),
        };
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()) else { return Ok(()) };
        let rects = self.overlay_rects(size.width, size.height);
        let started = Instant::now();
        // Once per pair of fields: the newer one goes to the GPU with what
        // moves its draws (built by the mover, or here if it has not got to
        // them yet); every frame shown in between only records draws.
        let key = (self.queue[a].index, self.queue[b].index);
        let prepare = self.renderer.as_ref().is_some_and(|r| r.prepared() != Some(key));
        let moves = if prepare && a != b {
            let built = self.mover.as_mut().and_then(|m| m.take(key));
            let (fa, fb) = (&self.queue[a], &self.queue[b]);
            Some(built.unwrap_or_else(|| {
                gx::interp::moves(&fa.out, &fb.out, &gx::interp::pair(&fa.out, &fb.out))
            }))
        } else {
            None
        };
        let Some(renderer) = &mut self.renderer else { return Ok(()) };
        renderer.set_overlay(rects);
        if let Some(path) = self.pending_shot.take() {
            renderer.set_screenshot(Some(path));
        }
        let fb = &self.queue[b];
        if prepare {
            renderer
                .prepare(key, &fb.out, moves.as_ref())
                .map_err(|e| e.to_string())?;
            self.spent[1] += started.elapsed();
        }
        let shown = Instant::now();
        let presented = renderer
            .render_prepared(&fb.out, t.clamp(0.0, 1.0), fb.xfb, size.width, size.height)
            .map_err(|e| e.to_string())?;
        self.spent[2] += shown.elapsed();
        self.render_ms = started.elapsed().as_secs_f32() * 1000.0;
        self.record_present(true, presented);
        Ok(())
    }

    /// Keybinds and controller settings to the controls.
    fn apply_controls(&mut self) {
        self.inputs.set_keymap(self.settings.keymap.clone());
        let swap_jump_run = std::array::from_fn(|i| {
            self.opts.controller_profiles[i].unwrap_or(self.settings.swap_jump_run[i])
        });
        self.inputs
            .set_pad_profiles(self.settings.padmap.clone(), swap_jump_run);
        self.inputs.set_rumble_enabled(self.settings.rumble);
        self.inputs.set_smart_spin(self.settings.smart_spin);
        self.inputs.set_mouse_gyro(self.settings.mouse_gyro);
        self.inputs.set_reverse_tilt(self.settings.reverse_tilt);
    }

    fn record_present(&mut self, requested: bool, shown: bool) {
        self.title_presents.record(requested, shown);
        if !shown {
            return;
        }
        let now = Instant::now();
        self.times
            .push_back((now - self.last_present).as_secs_f32() * 1000.0);
        if self.times.len() > 120 {
            self.times.pop_front();
        }
        self.last_present = now;
        self.presented += 1;
    }

    fn update_counters(&mut self) {
        let now = Instant::now();
        let secs = (now - self.title_at).as_secs_f32();
        if secs < 1.0 {
            return;
        }
        let presents = std::mem::take(&mut self.title_presents);
        self.shown_fps = presents.shown as f32 / secs;
        self.game_fps = self.title_games as f32 / secs;
        (self.title_at, self.title_games) = (now, 0);
        let (rust, all) = (self.calls.0 - self.calls_at.0, self.calls.1 - self.calls_at.1);
        self.calls_at = self.calls;
        if all > 0 {
            self.not_rust = 100.0 * (1.0 - rust.min(all) as f32 / all as f32);
        }
        let set = Instant::now();
        if let Some(w) = &self.window {
            w.set_title(&self.title());
        }
        if self.opts.log_fps {
            let coalesced = std::mem::take(&mut self.title_coalesced);
            say!(
                "title: \"{}\", set in {:.1} ms",
                self.title(),
                set.elapsed().as_secs_f32() * 1000.0
            );
            let [i, p, f] = std::mem::take(&mut self.spent).map(|d| d.as_secs_f32() / secs * 100.0);
            say!(
                "game frame {}: shown {:.1} fps, game {:.1} fps ({:.0}%), emulation {:.1} ms, render {:.2} ms (thread: fields {i:.0}%, prepare {p:.0}%, frames {f:.0}%)",
                self.games,
                self.shown_fps,
                self.game_fps,
                self.game_fps / 59.94 * 100.0,
                self.emu_ms,
                self.render_ms
            );
            if self.native() {
                say!("native presentation: {coalesced} fields coalesced");
                if presents.declined != 0 {
                    say!(
                        "native renderer: {} presentation requests skipped",
                        presents.declined
                    );
                }
            }
        }
    }

    /// The window title, rewritten once a second: the frame rate shown, and
    /// the share of the game's function calls the Rust rewrite did not run.
    fn title(&self) -> String {
        format!(
            "New Super Mario Bros. Wii - {:.0} FPS - not rewritten in Rust: {:.1}%",
            self.shown_fps, self.not_rust
        )
    }

    fn overlay_rects(&self, width: u32, height: u32) -> Vec<render::OverlayRect> {
        let mut out = Vec::new();
        let px = (height / 360).clamp(1, 4) as i32;
        let margin = 4 * px;
        if self.settings.perf_monitor {
            let budget = match self.settings.fps {
                0 => 1000.0 / self.shown_fps.max(1.0),
                60 => 1000.0 / 59.94,
                n => 1000.0 / n as f32,
            };
            let lines = vec![
                (
                    overlay::WHITE,
                    format!(
                        "FPS {:.1} / {}",
                        self.shown_fps,
                        settings::fps_label(self.settings.fps)
                    ),
                ),
                (
                    overlay::WHITE,
                    format!(
                        "GAME {:.1} FPS ({:.0}%)  CPU {:.1} MS",
                        self.game_fps,
                        self.game_fps / 59.94 * 100.0,
                        self.emu_ms
                    ),
                ),
                (
                    overlay::WHITE,
                    format!(
                        "RENDER {:.1} MS  VSYNC {}",
                        self.render_ms,
                        on(self.settings.vsync)
                    ),
                ),
                (overlay::WHITE, {
                    let on: Vec<String> = self
                        .remotes
                        .iter()
                        .enumerate()
                        .filter(|(_, r)| r.connected)
                        .map(|(i, _)| format!("P{}", i + 1))
                        .collect();
                    format!(
                        "WII REMOTES {}",
                        if on.is_empty() {
                            "NONE".to_string()
                        } else {
                            on.join(" ")
                        }
                    )
                }),
            ];
            let px = ((px * self.settings.perf_size as i32 + 25) / 50).max(1);
            let (_, h) = overlay::panel(&mut out, margin, margin, px, &lines);
            let times: Vec<f32> = self.times.iter().copied().collect();
            overlay::graph(&mut out, margin, margin + h + px, px, &times, budget);
        }
        if self.help {
            let lines: Vec<(u8, String)> = [
                "F1  THIS HELP".to_string(),
                format!("F3  PERFORMANCE MONITOR ({})", on(self.settings.perf_monitor)),
                format!("F4  BATTERY SAVER ({})", on(self.settings.battery_saver)),
                format!("F5/F6  FRAME RATE ({})", settings::fps_label(self.settings.fps)),
                format!("F7  V-SYNC ({})", on(self.settings.vsync)),
                format!(
                    "F9  ASPECT ({}; GAME AT NEXT START)",
                    self.settings.aspect_name().to_uppercase()
                ),
                format!("F11 FULLSCREEN ({})", on(self.settings.fullscreen)),
            ]
            .into_iter()
            .map(|l| (overlay::WHITE, l))
            .collect();
            let w = lines.iter().map(|(_, l)| l.len() as i32).max().unwrap_or(0) * 6 * px + 4 * px;
            overlay::panel(&mut out, (width as i32 - w - margin).max(0), margin, px, &lines);
        }
        out
    }

    fn key(&mut self, code: KeyCode) {
        let changed = match code {
            KeyCode::F1 => {
                self.help = !self.help;
                false
            }
            KeyCode::F3 => {
                self.settings.perf_monitor = !self.settings.perf_monitor;
                true
            }
            KeyCode::F4 => {
                self.settings.battery_saver = !self.settings.battery_saver;
                true
            }
            KeyCode::F5 | KeyCode::F6 => {
                self.settings.step_fps(code == KeyCode::F6);
                self.next_display = Instant::now();
                say!("frame rate: {}", settings::fps_label(self.settings.fps));
                if let Some(w) = &self.window {
                    w.set_title(&self.title());
                }
                true
            }
            KeyCode::F7 => {
                self.settings.vsync = !self.settings.vsync;
                if let Some(r) = &mut self.renderer {
                    r.set_vsync(self.settings.vsync);
                }
                true
            }
            KeyCode::F9 => {
                self.settings.widescreen = !self.settings.widescreen;
                if let Err(e) =
                    hle_ios::nand::set_widescreen(Path::new("saves/nand"), self.settings.widescreen)
                {
                    say_err!("SYSCONF: {e}");
                }
                true
            }
            KeyCode::F11 => {
                self.settings.fullscreen = !self.settings.fullscreen;
                if let Some(w) = &self.window {
                    w.set_fullscreen(
                        self.settings
                            .fullscreen
                            .then_some(Fullscreen::Borderless(None)),
                    );
                }
                true
            }
            _ => false,
        };
        if changed {
            self.settings.save(Path::new(settings::FILE));
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::Poll);
        if self.window.is_none() {
            if let Err(e) = self.start(event_loop) {
                self.error = Some(e);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => {
                if let Some(r) = &mut self.renderer {
                    r.resized();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    let (aspect, _) = self.picture();
                    self.inputs.pointer(position.x as f32, size.width as f32);
                    if self.opts.ir_pointer {
                        self.inputs.set_mouse_ir(input::ir::IrPointer::from_window(
                            position.x,
                            position.y,
                            size.width,
                            size.height,
                            f64::from(aspect),
                        ));
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let n = mouse_button(button);
                let down = state == ElementState::Pressed;
                if self.inputs.mouse_button(n, down) {
                    self.native_wake.poll_requested = true;
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    let down = event.state == ElementState::Pressed;
                    if !event.repeat {
                        if self.inputs.key(code, down) {
                            self.native_wake.poll_requested = true;
                        } else if down {
                            self.key(code);
                        }
                    }
                }
            }
            WindowEvent::Focused(false) => {
                self.inputs.release_keys();
                self.inputs.set_mouse_ir(None);
                self.native_wake.poll_requested = true;
            }
            WindowEvent::CursorLeft { .. } => self.inputs.set_mouse_ir(None),
            _ => {}
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, (): ()) {
        self.native_wake.poll_requested = true;
    }

    /// Use game-thread events for native presentation. Windows can hold
    /// back paint messages, and the event loop needs to dispatch input and
    /// window messages even when the next field is late.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() || self.done {
            return;
        }
        if self.native() {
            let ready = self.native_wake.should_poll(Instant::now());
            event_loop.set_control_flow(ControlFlow::WaitUntil(self.native_wake.next_poll));
            if !ready {
                return;
            }
        } else {
            event_loop.set_control_flow(ControlFlow::Poll);
        }
        if let Err(e) = self.frame(event_loop) {
            self.error = Some(e);
            event_loop.exit();
        }
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        crate::say::flush();
        if let Some(emu) = &mut self.emu {
            let mut totals = emu.stop();
            self.bench_game = totals.bench.take();
            report(&totals);
        }
        self.renderer = None;
    }
}

/// A mouse button as a binding's number: 1 left, 2 middle, 3 right, 4 back,
/// 5 forward; 0 for others.
fn mouse_button(b: winit::event::MouseButton) -> u8 {
    use winit::event::MouseButton;
    match b {
        MouseButton::Left => 1,
        MouseButton::Middle => 2,
        MouseButton::Right => 3,
        MouseButton::Back => 4,
        MouseButton::Forward => 5,
        MouseButton::Other(_) => 0,
    }
}

/// The exit report: guest speed, waits, recompiled share, light textures.
pub fn report(t: &crate::emu::Totals) {
    let secs = t.cpu_time.as_secs_f64();
    println!(
        "guest: {} instructions in {secs:.2}s of host time ({:.1} M/s)",
        t.steps,
        t.steps as f64 / secs.max(1e-9) / 1e6
    );
    if !t.gx_wait.is_zero() {
        println!(
            "of which {:.2}s waiting for the GX thread",
            t.gx_wait.as_secs_f64()
        );
    }
    if !t.output_wait.is_zero() {
        println!(
            "and {:.2}s more waiting for the GX thread's output at the ends of fields",
            t.output_wait.as_secs_f64()
        );
    }
    if !t.thread_cpu.is_zero() {
        println!(
            "game thread: {:.2}s of CPU time",
            t.thread_cpu.as_secs_f64()
        );
    }
    if t.recomp_steps > 0 {
        println!(
            "recompiled code ran {:.2}% of them, entered from the dispatcher {} times ({} functions found changed in memory)",
            100.0 * t.recomp_steps as f64 / t.steps.max(1) as f64,
            t.recomp_entries,
            t.recomp_changed
        );
    }
    if !t.slow_fields.is_empty() {
        let mut worst = t.slow_fields.clone();
        worst.sort_by_key(|entry| std::cmp::Reverse(entry.1));
        let ms = |d: &Duration| d.as_secs_f64() * 1e3;
        let list: Vec<String> = worst
            .iter()
            .take(8)
            .map(|(i, d, gx)| format!("{i} ({:.1} ms, GX wait {:.1})", ms(d), ms(gx)))
            .collect();
        println!(
            "{} fields took longer than 16.7 ms to emulate; slowest: {}",
            t.slow_fields.len(),
            list.join(", ")
        );
    }
    if t.audio_dropouts > 0 {
        println!(
            "audio: {} dropouts (the game fell behind)",
            t.audio_dropouts
        );
    }
    if t.light_texture_calls > 0 {
        println!(
            "light textures: {} of {} redraws skipped (nothing they read changed)",
            t.light_texture_skips, t.light_texture_calls
        );
    }
    if let Some(s) = &t.texture_pack {
        let n = |c: &std::sync::atomic::AtomicU64| c.load(std::sync::atomic::Ordering::Relaxed);
        println!(
            "texture pack: {} distinct textures with a replacement, {} without; {} files unreadable; {} dumped",
            n(&s.matched),
            n(&s.missed),
            n(&s.failed),
            n(&s.dumped)
        );
    }
}

/// Runs until the window closes (or `max_frames` game frames); returns
/// (game frames, frames presented).
pub fn run(opts: Options, bench: Option<&mut crate::bench::Run>) -> Result<(u64, u64), String> {
    crate::win::tune_process();
    let event_loop = EventLoop::<()>::with_user_event()
        .build()
        .map_err(|e| e.to_string())?;
    let now = Instant::now();
    let settings = opts.settings.clone();
    let perf = opts.perf.as_ref().map(crate::perf::Perf::open).transpose()?;
    let mut inputs = input::Inputs::new();
    if opts.ir_pointer {
        inputs.enable_ir_pointer();
    }
    let probe_field = std::env::var("NSMBW_PROBE_FIELD")
        .ok()
        .and_then(|v| v.parse::<u64>().ok());
    let mut app = App {
        opts,
        settings,
        emu: None,
        wake_window: event_loop.create_proxy(),
        native_wake: NativeWake {
            next_poll: now,
            poll_requested: false,
        },
        renderer: None,
        window: None,
        error: None,
        queue: VecDeque::new(),
        mover: None,
        games: 0,
        presented: 0,
        bench_samples: bench.is_some().then(crate::perf::BenchmarkSamples::default),
        bench_game: None,
        last_present: now,
        next_display: now,
        times: VecDeque::new(),
        title_at: now,
        title_presents: PresentCounts::default(),
        title_games: 0,
        title_coalesced: 0,
        shown_fps: 0.0,
        game_fps: 0.0,
        emu_ms: 0.0,
        calls: (0, 0),
        calls_at: (0, 0),
        not_rust: 100.0,
        render_ms: 0.0,
        spent: [Duration::ZERO; 3],
        help: false,
        slow_fields: 0,
        perf,
        done: false,
        inputs,
        sent_input: None,
        sent_interpolate: None,
        sent_gpu_vertices: None,
        direct3d_vertex_pull: false,
        pending_shot: None,
        remotes: [RemoteStatus::default(); REMOTES],
        booted_widescreen: true,
        sent_display: None,
        probe_field,
        textures: HashMap::new(),
    };
    let result = event_loop.run_app(&mut app).map_err(|e| e.to_string());
    if let Some(bench) = bench {
        bench.output = app.bench_samples.take().unwrap_or_default();
        bench.game = app.bench_game.take().unwrap_or_default();
    }
    result?;
    if let Some(p) = &mut app.perf {
        p.finish();
    }
    match app.error {
        Some(e) => Err(e),
        None => Ok((app.games, app.presented)),
    }
}
