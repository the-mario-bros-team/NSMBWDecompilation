#![forbid(unsafe_code)]

#[path = "native_nsmbw/actor_audit.rs"]
mod actor_audit;
#[path = "native_nsmbw/authored.rs"]
mod authored;
#[path = "native_nsmbw/blueprint.rs"]
mod blueprint;
#[path = "native_nsmbw/boss_rush.rs"]
mod boss_rush;
#[path = "native_nsmbw/campaign_soak.rs"]
mod campaign_soak;
#[path = "native_nsmbw/demo.rs"]
mod demo;
#[path = "native_nsmbw/full_suite.rs"]
mod full_suite;
#[path = "native_nsmbw/options.rs"]
mod options;
#[path = "native_nsmbw/retail.rs"]
mod retail;

use native_audio::{MixRate, NativeAudioMixer, PcmVoice};
use native_engine::{
    rasterizer::Framebuffer, replay::InputScript, EngineFrame, NativeEngine, SAMPLES_PER_TICK,
    SAMPLE_RATE,
};
use native_runtime::{
    party_replay::{PartyReplay, ReplayDigests},
    press::PressScript,
    Input, Vec3,
};
use options::{Mode, Options};
use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    io::{self, BufWriter, Write},
    path::Path,
    process::ExitCode,
    time::{Duration, Instant},
};

const CHANNELS: u16 = 2;
const SAMPLE_BYTES: u16 = 2;
const BLOCK_ALIGN: u16 = CHANNELS * SAMPLE_BYTES;
const PCM_BYTES: usize = SAMPLES_PER_TICK * BLOCK_ALIGN as usize;

fn main() -> ExitCode {
    let args = match options::parse(std::env::args_os().skip(1)) {
        Ok(Some(args)) => args,
        Ok(None) => {
            print!("{}", options::HELP);
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("native-nsmbw: {error}");
            return ExitCode::from(2);
        }
    };
    let outcome = match args.mode {
        Mode::Benchmark | Mode::CampaignBenchmark => benchmark(&args),
        Mode::ActorAudit => audit(&args),
        _ => headless_worker(&args),
    };
    match outcome.and_then(|summary| {
        if let Some(path) = &args.summary_json {
            let mut bytes = summary.as_bytes().to_vec();
            bytes.push(b'\n');
            write_new(path, &bytes)?;
        }
        Ok(summary)
    }) {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("native-nsmbw: {error}");
            ExitCode::FAILURE
        }
    }
}

fn audit(args: &Options) -> Result<String, Box<dyn Error>> {
    let input = args
        .actor_audit
        .as_deref()
        .ok_or("missing actor audit input")?;
    let bindings = actor_audit::ActorBindings::load(
        args.actor_profiles.as_deref(),
        args.actor_rules.as_deref(),
    )?;
    actor_audit::run(input, &bindings)
}

enum Driver {
    Free,
    Campaign(campaign_soak::Soak),
    Smoke(full_suite::Smoke),
    Rush(boss_rush::Rush),
}

impl Driver {
    fn stats(
        &self,
        engine: &NativeEngine,
        frame: &EngineFrame,
        tick_start: u64,
    ) -> (u64, usize, u32) {
        match self {
            Self::Campaign(soak) => (soak.gameplay_ticks, soak.cleared, soak.reloads),
            Self::Smoke(smoke) => (smoke.gameplay_ticks, smoke.cleared, smoke.reloads),
            Self::Rush(rush) => (rush.gameplay_ticks, usize::from(rush.cleared), 0),
            Self::Free => (
                engine.session().tick_count().wrapping_sub(tick_start),
                usize::from(frame.screen == native_ui::screens::Screen::CourseClear),
                0,
            ),
        }
    }
}

fn boot_run(args: &Options, players: u8) -> Result<(NativeEngine, Driver), Box<dyn Error>> {
    let (mut engine, driver) = match args.mode {
        Mode::BossRush => (
            boss_rush::Rush::boot(args.save_slot, players)?,
            Driver::Rush(boss_rush::Rush::default()),
        ),
        Mode::FullSuite => {
            let (engine, smoke) = full_suite::Smoke::boot(args.save_slot, players)?;
            (engine, Driver::Smoke(smoke))
        }
        Mode::Campaign => (
            campaign_soak::Soak::boot(&demo::blank_save(), args.save_slot, players)?,
            Driver::Campaign(campaign_soak::Soak::default()),
        ),
        _ => {
            let engine = match &args.archive {
                Some(options) => authored::boot(
                    options,
                    args.save_slot,
                    players,
                    actor_audit::ActorBindings::load(
                        args.actor_profiles.as_deref(),
                        args.actor_rules.as_deref(),
                    )?,
                )?,
                None => demo::boot(args.save_slot, players, args.mode == Mode::Boss)?,
            };
            (engine, Driver::Free)
        }
    };
    engine.set_challenges(args.challenges);
    Ok((engine, driver))
}

fn advance(
    engine: &mut NativeEngine,
    driver: &mut Driver,
    inputs: &[Input],
) -> Result<EngineFrame, Box<dyn Error>> {
    match driver {
        Driver::Smoke(smoke) => smoke.tick(engine, inputs),
        Driver::Campaign(soak) => soak.tick(engine, inputs),
        Driver::Rush(rush) => rush.tick(engine, inputs),
        Driver::Free => Ok(engine.tick(None, inputs)?),
    }
}

fn default_inputs(engine: &NativeEngine, driver: &Driver, tick: usize) -> [Input; 4] {
    if let Driver::Smoke(smoke) = driver {
        return smoke.inputs(engine);
    }
    let lead = if let Driver::Campaign(soak) = driver {
        soak.default_input()
    } else if let Some(arena) = engine.encounter() {
        use native_runtime::encounter::ArenaPhase;
        let move_to_exit = matches!(arena.phase(), ArenaPhase::Objective | ArenaPhase::Cleared);
        Input {
            right: move_to_exit,
            spin: !move_to_exit && tick.is_multiple_of(7),
            ..Input::default()
        }
    } else {
        demo::default_input(tick)
    };
    [lead, Input::default(), Input::default(), Input::default()]
}

fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = open_new(path)?;
    file.write_all(bytes)?;
    file.flush()
}

fn headless_worker(args: &Options) -> Result<String, Box<dyn Error>> {
    // Windows debug executables reserve a small main stack. Verification
    // carries two sessions, whose save images contain fixed-size records.
    std::thread::scope(|scope| {
        let worker = std::thread::Builder::new()
            .name("native-smoke".into())
            .stack_size(8 * 1024 * 1024)
            .spawn_scoped(scope, || {
                match args.mode {
                    Mode::ValidatePack => authored::validate_pack(args),
                    Mode::AuditRetail => retail::audit(args),
                    Mode::AuthorCourse | Mode::ValidateCourse => blueprint::run(args),
                    _ => headless(args),
                }
                .map_err(|err| err.to_string())
            })?;
        worker
            .join()
            .map_err(|_| "native headless worker terminated")?
            .map_err(Into::into)
    })
}

fn headless(args: &Options) -> Result<String, Box<dyn Error>> {
    let playback = args
        .play_replay
        .as_ref()
        .map(|path| PartyReplay::from_bytes(&fs::read(path)?).map_err(io::Error::other))
        .transpose()?;
    let tape_seed = playback.as_ref().and_then(PartyReplay::seed);
    let seed = args.seed.or(tape_seed).unwrap_or(0);
    if playback.is_some() && seed != tape_seed.unwrap_or(0) {
        return Err("replay seed differs from --seed".into());
    }
    if args.strict_replay && playback.as_ref().and_then(PartyReplay::digests).is_none() {
        return Err("--verify-replay requires a sealed recording".into());
    }
    let script_source = args
        .script_path
        .as_deref()
        .map(fs::read_to_string)
        .transpose()?;
    let is_press = args.force_press
        || args
            .script_path
            .as_deref()
            .and_then(Path::extension)
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|ext| ext.eq_ignore_ascii_case("press"));
    let press = script_source
        .as_deref()
        .filter(|_| is_press)
        .map(str::parse::<PressScript>)
        .transpose()
        .map_err(io::Error::other)?;
    let (ticks, players) = if let Some(tape) = &playback {
        let length = tape.ticks() as usize;
        if length == 0
            || args.ticks.is_some_and(|ticks| length != ticks)
            || args
                .players
                .is_some_and(|players| players != tape.players())
        {
            return Err("replay tick count or party size does not match the run".into());
        }
        (length, tape.players())
    } else {
        (
            args.ticks.ok_or("no ticks requested")?,
            args.players.unwrap_or_else(|| {
                press.as_ref().map_or(
                    if args.mode == Mode::FullSuite { 2 } else { 1 },
                    PressScript::players,
                )
            }),
        )
    };
    if (args.record_replay.is_some() || args.verify_determinism) && u32::try_from(ticks).is_err() {
        return Err("replay tick count must fit in 32 bits".into());
    }
    if press
        .as_ref()
        .is_some_and(|script| script.players() > players)
    {
        return Err("press script requires more player seats".into());
    }
    let header = (args.wav.is_some() || args.music_wav.is_some() || args.sfx_wav.is_some())
        .then(|| wav_header(ticks))
        .transpose()?;
    let file_script = script_source
        .as_deref()
        .filter(|_| !is_press)
        .map(str::parse::<InputScript>)
        .transpose()
        .map_err(io::Error::other)?;
    let script = args.inputs.as_ref().or(file_script.as_ref());
    let (mut engine, mut driver) = boot_run(args, players)?;
    let initial_state = engine.session().snapshot_digest();
    let expected = playback.as_ref().and_then(PartyReplay::digests);
    if expected.is_some_and(|digest| digest.initial_state != initial_state) {
        return Err("replay initial state differs from the selected course or save".into());
    }
    let ghost = args
        .ghost_replay
        .as_ref()
        .map(|path| PartyReplay::from_bytes(&fs::read(path)?).map_err(io::Error::other))
        .transpose()?;
    configure_presentation(&mut engine, args, ghost.as_ref())?;
    let screenshot_tick = args.screenshot_tick.unwrap_or(ticks);
    if screenshot_tick > ticks {
        return Err("screenshot tick exceeds the requested run".into());
    }
    let mut capture = args
        .record_replay
        .is_some()
        .then(|| PartyReplay::with_seed(players, seed))
        .transpose()?;
    let traced = capture.is_some() || tape_seed.is_some();
    let mut verification = args
        .verify_determinism
        .then(|| boot_run(args, players))
        .transpose()?;
    if let Some((peer, _)) = &mut verification {
        configure_presentation(peer, args, ghost.as_ref())?;
    }
    let tick_start = engine.session().tick_count();
    let mut png = args.png.as_deref().map(open_new).transpose()?;
    let mut ppm = args.ppm.as_deref().map(open_new).transpose()?;
    let mut audio = args.wav.as_deref().map(open_new).transpose()?;
    let mut music = args.music_wav.as_deref().map(open_new).transpose()?;
    let mut sfx = args.sfx_wav.as_deref().map(open_new).transpose()?;
    let mut save = args.save_out.as_deref().map(open_new).transpose()?;
    if let Some(header) = header {
        for output in [&mut audio, &mut music, &mut sfx].into_iter().flatten() {
            output.write_all(&header)?;
        }
    }
    let mut pcm_hash = 0xcbf29ce484222325_u64;
    let mut replay_hash = pcm_hash;
    let mut final_frame = None;
    let mut screenshot = None;
    for tick in 0..ticks {
        let inputs = match &playback {
            Some(tape) => tape.input_at(tick as u32).ok_or("replay ended early")?,
            None if press.is_some() => press.as_ref().unwrap().inputs_at(tick as u64),
            None => script.map_or_else(
                || default_inputs(&engine, &driver, tick),
                |script| {
                    [
                        script.input_at(tick),
                        Input::default(),
                        Input::default(),
                        Input::default(),
                    ]
                },
            ),
        };
        let count = usize::from(players);
        let frame = advance(&mut engine, &mut driver, &inputs[..count])?;
        let digests = frame.digests();
        let state = (traced || verification.is_some()).then(|| engine.session().snapshot());
        if traced {
            let observed = trace_outcome(seed, &frame, digests, state.as_deref().unwrap());
            if let Some(expected) = playback
                .as_ref()
                .and_then(|tape| tape.outcome_at(tick as u32))
            {
                if expected != observed {
                    return Err(format!("replay desync at tick {tick}: expected {expected:016x}, got {observed:016x}").into());
                }
            }
            if let Some(tape) = &mut capture {
                tape.push_traced(&inputs[..count], observed)?;
            }
        }
        if let Some((other, other_soak)) = &mut verification {
            let comparison = advance(other, other_soak, &inputs[..count])?;
            if comparison.tick != frame.tick
                || comparison.screen != frame.screen
                || comparison.digests() != digests
                || other.session().snapshot().as_slice() != state.as_deref().unwrap()
            {
                return Err(format!("determinism mismatch at tick {tick}").into());
            }
        }
        if !finite_frame(&engine, &frame) {
            return Err(format!("non-finite coordinates at scripted tick {tick}").into());
        }
        for value in [
            frame.tick,
            digests.world.unwrap_or(0),
            digests.ui,
            digests.pcm,
        ] {
            hash_bytes(&mut replay_hash, &value.to_le_bytes());
        }
        let block = pcm_block(&frame.pcm);
        hash_bytes(&mut pcm_hash, &block);
        if let Some(output) = &mut audio {
            output.write_all(&block)?;
        }
        if let Some(stems) = &frame.audio_stems {
            if let Some(output) = &mut music {
                output.write_all(&pcm_block(&stems.music))?;
            }
            if let Some(output) = &mut sfx {
                output.write_all(&pcm_block(&stems.effects))?;
            }
        }
        if tick + 1 == screenshot_tick && screenshot_tick != ticks {
            let mut captured = frame.clone();
            original_hud(&mut captured, engine.session().hud.lives);
            screenshot = Some(captured);
        }
        final_frame = Some(frame);
    }
    let smoke_summary = match &driver {
        Driver::Smoke(smoke) => smoke.finish(&engine)?,
        _ => String::new(),
    };
    let run_digests = ReplayDigests {
        initial_state,
        final_state: engine.session().snapshot_digest(),
        frames: replay_hash,
    };
    if expected.is_some_and(|digest| digest != run_digests) {
        return Err("replay state or frame digest mismatch".into());
    }
    if let Some(path) = &args.record_replay {
        let mut tape = capture.ok_or("recorded input is unavailable")?;
        tape.set_digests(run_digests);
        write_new(path, &tape.to_bytes())?;
    }
    for output in [&mut audio, &mut music, &mut sfx].into_iter().flatten() {
        output.flush()?;
    }
    if let Some(output) = &mut save {
        output.write_all(&engine.save_bytes())?;
        output.flush()?;
    }
    let mut frame = final_frame.ok_or("no frames requested")?;
    original_hud(&mut frame, engine.session().hud.lives);
    let mut pixels = Framebuffer::new(args.resolution);
    pixels.set_seed(seed);
    pixels.render(screenshot.as_ref().unwrap_or(&frame));
    if let Some(output) = &mut png {
        pixels.write_png(&mut *output)?;
        output.flush()?;
    }
    let (width, height) = pixels.dimensions();
    if let Some(output) = &mut ppm {
        pixels.write_ppm(&mut *output)?;
        output.flush()?;
    }
    let (gameplay_ticks, clears, reloads) = driver.stats(&engine, &frame, tick_start);
    let mode = match args.mode {
        Mode::Archive => "course-archive",
        Mode::RetailCourse => "play-retail-course",
        Mode::Campaign => "campaign-soak",
        Mode::FullSuite => "full-suite-smoke",
        Mode::Boss => "boss-demo",
        Mode::BossRush => "boss-rush",
        _ => "headless-demo",
    };
    let screen = frame.screen;
    let area = engine
        .session()
        .active_stage()
        .map_or_else(|| "null".into(), |stage| stage.current_area().to_string());
    let save_slot = engine.screen().save_slot + 1;
    let players = engine.screen().player_count;
    let verified = args.verify_determinism;
    let retail_summary = if args.mode == Mode::RetailCourse {
        retail::course_metadata(args)?
    } else {
        String::new()
    };
    let race_summary = engine
        .speedrun()
        .and_then(|clock| clock.current().or_else(|| clock.last_split()))
        .map_or_else(String::new, |split| {
            format!(
                ",\"course_ticks\":{},\"world_ticks\":{}",
                split.course_ticks, split.world_ticks
            )
        });
    Ok(format!(
        "{{\"mode\":\"{mode}\",\"ticks\":{},\"gameplay_ticks\":{gameplay_ticks},\"screen\":\"{screen:?}\",\"determinism_verified\":{verified},\"seed\":{seed},\"area\":{area},\"cleared_courses\":{clears},\"reloads\":{reloads},\"save_slot\":{save_slot},\"players\":{players},\"width\":{width},\"height\":{height},\"sample_rate\":{SAMPLE_RATE},\"pcm_frames\":{},\"pixel_digest\":\"{:016x}\",\"pcm_digest\":\"{pcm_hash:016x}\",\"replay_digest\":\"{replay_hash:016x}\",\"state_digest\":\"{:016x}\"{smoke_summary}{race_summary}{retail_summary}}}",
        ticks,
        ticks as u128 * SAMPLES_PER_TICK as u128,
        pixels.pixel_digest(),
        run_digests.final_state
    ))
}

fn pcm_block(pcm: &[[i16; 2]]) -> [u8; PCM_BYTES] {
    let mut block = [0; PCM_BYTES];
    for (word, &sample) in block
        .as_chunks_mut::<2>()
        .0
        .iter_mut()
        .zip(pcm.iter().flatten())
    {
        *word = sample.to_le_bytes();
    }
    block
}

fn configure_presentation(
    engine: &mut NativeEngine,
    args: &Options,
    ghost: Option<&PartyReplay>,
) -> Result<(), Box<dyn Error>> {
    engine.set_hud_palette(args.hud_palette);
    engine.set_sound_captions(args.sound_captions);
    engine.set_audio_stem_capture(args.music_wav.is_some() || args.sfx_wav.is_some());
    engine.set_debug_overlay(args.debug_osd.then(Default::default));
    engine.set_menu_motion(args.menu_motion);
    let stream = |path: Option<&Path>| -> Result<_, Box<dyn Error>> {
        path.map(|path| {
            Ok(native_audio::BrstmStreamPlayer::from_bytes(
                &fs::read(path)?,
                0,
            )?)
        })
        .transpose()
    };
    if args.bgm.is_some() {
        engine.set_bgm(stream(args.bgm.as_deref())?, 0);
    }
    engine.set_clear_fanfares(
        stream(args.victory_fanfare.as_deref())?,
        stream(args.castle_fanfare.as_deref())?,
    );
    if args.speedrun {
        engine.enable_speedrun();
    }
    if let Some(ghost) = ghost {
        engine.set_ghost_replay(ghost)?;
    }
    Ok(())
}

fn trace_outcome(
    seed: u64,
    frame: &EngineFrame,
    digests: native_engine::FrameDigests,
    state: &[u8],
) -> u64 {
    let mut hash = 0xcbf29ce484222325;
    for value in [
        seed,
        frame.tick,
        digests.world.unwrap_or(0),
        digests.ui,
        digests.pcm,
    ] {
        hash_bytes(&mut hash, &value.to_le_bytes());
    }
    hash_bytes(&mut hash, state);
    if let Some(save) = &frame.committed_save {
        hash_bytes(&mut hash, save);
    }
    hash
}

fn hash_bytes(hash: &mut u64, bytes: &[u8]) {
    for &byte in bytes {
        *hash = (*hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
}

fn finite_frame(engine: &NativeEngine, frame: &EngineFrame) -> bool {
    let finite = |v: Vec3| [v.x, v.y, v.z].into_iter().all(f32::is_finite);
    engine
        .session()
        .players
        .iter()
        .all(|p| finite(p.position) && finite(p.velocity))
        && frame.world.as_ref().is_none_or(|world| {
            finite(world.camera)
                && world.sprites.iter().all(|sprite| finite(sprite.position))
                && world
                    .tiles
                    .iter()
                    .all(|tile| finite(tile.position) && finite(tile.size))
        })
        && frame
            .spotlights
            .iter()
            .all(|light| finite(light.center) && light.radius.is_finite())
}

fn original_hud(frame: &mut EngineFrame, lives: u8) {
    for line in &mut frame.ui.texts {
        if line.pane == "lives" {
            line.text = format!("LIVES {lives:02}");
        }
    }
}

fn benchmark(args: &Options) -> Result<String, Box<dyn Error>> {
    let ticks = args.ticks.ok_or("no benchmark ticks requested")?;
    let campaign = args.mode == Mode::CampaignBenchmark;
    let (mut engine, mut driver) = if campaign {
        let (engine, smoke) = full_suite::Smoke::boot(None, 4)?;
        (engine, Driver::Smoke(smoke))
    } else {
        (demo::boot(None, 1, false)?, Driver::Free)
    };
    let mut pixels = Framebuffer::new(args.resolution);
    let frame = engine.tick(None, &[])?;
    pixels.render(&frame);
    let warmed = pixels.scene_capacity();

    let mut tick_time = Duration::ZERO;
    let mut raster_time = Duration::ZERO;
    for step in 0..ticks {
        let input = Input {
            right: (step / 24).is_multiple_of(2),
            left: !(step / 24).is_multiple_of(2),
            ..Input::default()
        };
        let mut inputs = [Input::default(); 4];
        inputs[0] = input;
        if campaign {
            inputs = default_inputs(&engine, &driver, step);
        }
        let start = Instant::now();
        let frame = advance(&mut engine, &mut driver, &inputs)?;
        tick_time += start.elapsed();
        let start = Instant::now();
        pixels.render(std::hint::black_box(&frame));
        raster_time += start.elapsed();
    }
    let milestones = if let Driver::Smoke(smoke) = &driver {
        smoke.finish(&engine)?
    } else {
        String::new()
    };
    let scratch_stable = warmed == pixels.scene_capacity();
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 8);
    for pan in [16, 48, 80, 112] {
        mixer.play(PcmVoice::new(
            demo::pulse(900, 1200),
            SAMPLE_RATE as u32,
            true,
            4,
            pan,
        ));
    }
    let mut samples = [[0; 2]; SAMPLES_PER_TICK];
    mixer.mix(&mut samples);
    let audio_start = Instant::now();
    for _ in 0..ticks {
        mixer.mix(std::hint::black_box(&mut samples));
    }
    let audio_time = audio_start.elapsed();
    let rate = |elapsed: Duration| ticks as f64 / elapsed.as_secs_f64().max(1e-9);
    let (width, height) = pixels.dimensions();
    let mode = if campaign {
        "benchmark-campaign"
    } else {
        "benchmark"
    };
    Ok(format!(
        "{{\"mode\":\"{mode}\",\"ticks\":{},\"width\":{width},\"height\":{height},\"ticks_per_sec\":{:.3},\"raster_fps\":{:.3},\"audio_frames_per_sec\":{:.3},\"raster_scratch_stable\":{scratch_stable},\"pixel_digest\":\"{:016x}\",\"audio_block_digest\":\"{:016x}\"{milestones}}}",
        ticks, rate(tick_time), rate(raster_time), rate(audio_time) * SAMPLES_PER_TICK as f64,
        pixels.pixel_digest(), native_audio::mixer::pcm_digest(&samples)
    ))
}

fn open_new(path: &Path) -> io::Result<BufWriter<File>> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map(BufWriter::new)
}

fn wav_header(ticks: usize) -> io::Result<[u8; 44]> {
    let size = ticks
        .checked_mul(PCM_BYTES)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| n.checked_add(36).is_some())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "audio exceeds RIFF/WAVE size limit",
            )
        })?;
    let rate = SAMPLE_RATE as u32;
    let mut header = [0; 44];
    header[..4].copy_from_slice(b"RIFF");
    header[4..8].copy_from_slice(&(size + 36).to_le_bytes());
    header[8..16].copy_from_slice(b"WAVEfmt ");
    header[16..20].copy_from_slice(&16u32.to_le_bytes());
    header[20..22].copy_from_slice(&1u16.to_le_bytes());
    header[22..24].copy_from_slice(&CHANNELS.to_le_bytes());
    header[24..28].copy_from_slice(&rate.to_le_bytes());
    header[28..32].copy_from_slice(&(rate * u32::from(BLOCK_ALIGN)).to_le_bytes());
    header[32..34].copy_from_slice(&BLOCK_ALIGN.to_le_bytes());
    header[34..36].copy_from_slice(&(SAMPLE_BYTES * 8).to_le_bytes());
    header[36..40].copy_from_slice(b"data");
    header[40..44].copy_from_slice(&size.to_le_bytes());
    Ok(header)
}
