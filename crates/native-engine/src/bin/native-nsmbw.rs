#![forbid(unsafe_code)]

#[path = "native_nsmbw/authored.rs"]
mod authored;
#[path = "native_nsmbw/campaign_soak.rs"]
mod campaign_soak;
#[path = "native_nsmbw/demo.rs"]
mod demo;
#[path = "native_nsmbw/options.rs"]
mod options;

use native_audio::{MixRate, NativeAudioMixer, PcmVoice};
use native_engine::{
    rasterizer::Framebuffer, replay::InputScript, EngineFrame, NativeEngine, SAMPLES_PER_TICK,
    SAMPLE_RATE,
};
use native_runtime::{
    party_replay::{PartyReplay, ReplayDigests},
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
        Mode::Benchmark => benchmark(&args),
        _ => headless(&args),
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

fn boot_run(
    args: &Options,
    players: u8,
) -> Result<(NativeEngine, Option<campaign_soak::Soak>), Box<dyn Error>> {
    let soak = (args.mode == Mode::Campaign).then(campaign_soak::Soak::default);
    let engine = match &args.archive {
        Some(options) => authored::boot(options, args.save_slot, players)?,
        None if soak.is_some() => {
            campaign_soak::Soak::boot(&demo::blank_save(), args.save_slot, players)?
        }
        None => demo::boot(args.save_slot, players, args.mode == Mode::Boss)?,
    };
    Ok((engine, soak))
}

fn advance(
    engine: &mut NativeEngine,
    soak: &mut Option<campaign_soak::Soak>,
    inputs: &[Input],
) -> Result<EngineFrame, Box<dyn Error>> {
    match soak {
        Some(soak) => soak.tick(engine, inputs),
        None => Ok(engine.tick(None, inputs)?),
    }
}

fn default_input(engine: &NativeEngine, soak: Option<&campaign_soak::Soak>, tick: usize) -> Input {
    if let Some(soak) = soak {
        return soak.default_input();
    }
    if let Some(arena) = engine.encounter() {
        use native_runtime::encounter::ArenaPhase;
        let move_to_exit = matches!(arena.phase(), ArenaPhase::Objective | ArenaPhase::Cleared);
        return Input {
            right: move_to_exit,
            spin: !move_to_exit && tick.is_multiple_of(7),
            ..Input::default()
        };
    }
    demo::default_input(tick)
}

fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = open_new(path)?;
    file.write_all(bytes)?;
    file.flush()
}

fn headless(args: &Options) -> Result<String, Box<dyn Error>> {
    let playback = args
        .play_replay
        .as_ref()
        .map(|path| PartyReplay::from_bytes(&fs::read(path)?).map_err(io::Error::other))
        .transpose()?;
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
            args.players.unwrap_or(1),
        )
    };
    if (args.record_replay.is_some() || args.verify_determinism) && u32::try_from(ticks).is_err() {
        return Err("replay tick count must fit in 32 bits".into());
    }
    let header = args.wav.as_ref().map(|_| wav_header(ticks)).transpose()?;
    let file_script = args
        .script_path
        .as_ref()
        .map(|path| {
            fs::read_to_string(path)?
                .parse::<InputScript>()
                .map_err(io::Error::other)
        })
        .transpose()?;
    let script = args.inputs.as_ref().or(file_script.as_ref());
    let (mut engine, mut soak) = boot_run(args, players)?;
    let initial_state = engine.session().snapshot_digest();
    let expected = playback.as_ref().and_then(PartyReplay::digests);
    if expected.is_some_and(|digest| digest.initial_state != initial_state) {
        return Err("replay initial state differs from the selected course or save".into());
    }
    let mut capture = (args.record_replay.is_some()
        || (args.verify_determinism && playback.is_none()))
    .then(|| PartyReplay::new(players))
    .transpose()?;
    let mut verification = args
        .verify_determinism
        .then(|| boot_run(args, players))
        .transpose()?;
    let tick_start = engine.session().tick_count();
    let mut png = args.png.as_deref().map(open_new).transpose()?;
    let mut audio = args.wav.as_deref().map(open_new).transpose()?;
    let mut save = args.save_out.as_deref().map(open_new).transpose()?;
    if let (Some(output), Some(header)) = (&mut audio, header) {
        output.write_all(&header)?;
    }
    let mut pcm_hash = 0xcbf29ce484222325_u64;
    let mut replay_hash = pcm_hash;
    let mut final_frame = None;
    for tick in 0..ticks {
        let inputs = match &playback {
            Some(tape) => tape.input_at(tick as u32).ok_or("replay ended early")?,
            None => {
                let mut inputs = [Input::default(); 4];
                inputs[0] = script.map_or_else(
                    || default_input(&engine, soak.as_ref(), tick),
                    |script| script.input_at(tick),
                );
                inputs
            }
        };
        let count = usize::from(players);
        if let Some(tape) = &mut capture {
            tape.push(&inputs[..count])?;
        }
        let frame = advance(&mut engine, &mut soak, &inputs[..count])?;
        if let Some((other, other_soak)) = &mut verification {
            let tape = playback
                .as_ref()
                .or(capture.as_ref())
                .ok_or("verification input is unavailable")?;
            let inputs = tape
                .input_at(tick as u32)
                .ok_or("verification input ended early")?;
            let comparison = advance(other, other_soak, &inputs[..count])?;
            if comparison.tick != frame.tick
                || comparison.screen != frame.screen
                || comparison.digests() != frame.digests()
                || other.session().snapshot() != engine.session().snapshot()
            {
                return Err(format!("determinism mismatch at tick {tick}").into());
            }
        }
        if !finite_frame(&engine, &frame) {
            return Err(format!("non-finite coordinates at scripted tick {tick}").into());
        }
        let digests = frame.digests();
        for value in [
            frame.tick,
            digests.world.unwrap_or(0),
            digests.ui,
            digests.pcm,
        ] {
            hash_bytes(&mut replay_hash, &value.to_le_bytes());
        }
        let mut block = [0; PCM_BYTES];
        for (word, &sample) in block
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(frame.pcm.iter().flatten())
        {
            *word = sample.to_le_bytes();
        }
        hash_bytes(&mut pcm_hash, &block);
        if let Some(output) = &mut audio {
            output.write_all(&block)?;
        }
        final_frame = Some(frame);
    }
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
    if let Some(output) = &mut audio {
        output.flush()?;
    }
    if let Some(output) = &mut save {
        output.write_all(&engine.save_bytes())?;
        output.flush()?;
    }
    let mut frame = final_frame.ok_or("no frames requested")?;
    original_hud(&mut frame, engine.session().hud.lives);
    let mut pixels = Framebuffer::new(args.resolution);
    pixels.render(&frame);
    if let Some(output) = &mut png {
        pixels.write_png(&mut *output)?;
        output.flush()?;
    }
    let (width, height) = pixels.dimensions();
    let gameplay_ticks = soak.as_ref().map_or_else(
        || engine.session().tick_count().wrapping_sub(tick_start),
        |soak| soak.gameplay_ticks,
    );
    let clears = soak.as_ref().map_or_else(
        || usize::from(frame.screen == native_ui::screens::Screen::CourseClear),
        |soak| soak.cleared,
    );
    let reloads = soak.as_ref().map_or(0, |soak| soak.reloads);
    let mode = match args.mode {
        Mode::Archive => "course-archive",
        Mode::Campaign => "campaign-soak",
        Mode::Boss => "boss-demo",
        _ => "headless-demo",
    };
    let screen = frame.screen;
    let save_slot = engine.screen().save_slot + 1;
    let players = engine.screen().player_count;
    let verified = args.verify_determinism;
    Ok(format!(
        "{{\"mode\":\"{mode}\",\"ticks\":{},\"gameplay_ticks\":{gameplay_ticks},\"screen\":\"{screen:?}\",\"determinism_verified\":{verified},\"cleared_courses\":{clears},\"reloads\":{reloads},\"save_slot\":{save_slot},\"players\":{players},\"width\":{width},\"height\":{height},\"sample_rate\":{SAMPLE_RATE},\"pcm_frames\":{},\"pixel_digest\":\"{:016x}\",\"pcm_digest\":\"{pcm_hash:016x}\",\"replay_digest\":\"{replay_hash:016x}\",\"state_digest\":\"{:016x}\"}}",
        ticks,
        ticks as u128 * SAMPLES_PER_TICK as u128,
        pixels.pixel_digest(),
        run_digests.final_state
    ))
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
    let mut engine = demo::boot(None, 1, false)?;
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
        let start = Instant::now();
        let frame = engine.tick(None, &[input])?;
        tick_time += start.elapsed();
        let start = Instant::now();
        pixels.render(std::hint::black_box(&frame));
        raster_time += start.elapsed();
    }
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
    Ok(format!(
        "{{\"mode\":\"benchmark\",\"ticks\":{},\"width\":{width},\"height\":{height},\"ticks_per_sec\":{:.3},\"raster_fps\":{:.3},\"audio_frames_per_sec\":{:.3},\"raster_scratch_stable\":{scratch_stable},\"pixel_digest\":\"{:016x}\",\"audio_block_digest\":\"{:016x}\"}}",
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
