#![forbid(unsafe_code)]

#[path = "native_nsmbw/demo.rs"]
mod demo;
#[path = "native_nsmbw/options.rs"]
mod options;

use native_audio::{MixRate, NativeAudioMixer, PcmVoice};
use native_engine::{rasterizer::Framebuffer, EngineFrame, SAMPLES_PER_TICK, SAMPLE_RATE};
use native_runtime::Input;
use options::{Mode, Options};
use std::{
    error::Error,
    fs::{File, OpenOptions},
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
        Mode::Demo => headless(&args),
        Mode::Benchmark => benchmark(&args),
    };
    match outcome {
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

fn headless(args: &Options) -> Result<String, Box<dyn Error>> {
    let header = args
        .wav
        .as_ref()
        .map(|_| wav_header(args.ticks))
        .transpose()?;
    let mut engine = demo::boot()?;
    let tick_start = engine.session().tick_count();
    let mut png = args.png.as_deref().map(open_new).transpose()?;
    let mut audio = args.wav.as_deref().map(open_new).transpose()?;
    if let (Some(output), Some(header)) = (&mut audio, header) {
        output.write_all(&header)?;
    }
    let mut pcm_hash = 0xcbf29ce484222325_u64;
    let mut final_frame = None;
    for tick in 0..args.ticks {
        let frame = engine.tick(None, &[demo::input_at(tick, args.inputs.as_deref())])?;
        let mut block = [0; PCM_BYTES];
        for (word, &sample) in block
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(frame.pcm.iter().flatten())
        {
            *word = sample.to_le_bytes();
        }
        for &byte in &block {
            pcm_hash = (pcm_hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
        if let Some(output) = &mut audio {
            output.write_all(&block)?;
        }
        final_frame = Some(frame);
    }
    if let Some(output) = &mut audio {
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
    let gameplay_ticks = engine.session().tick_count().wrapping_sub(tick_start);
    let screen = frame.screen;
    Ok(format!(
        "{{\"mode\":\"headless-demo\",\"ticks\":{},\"gameplay_ticks\":{gameplay_ticks},\"screen\":\"{screen:?}\",\"width\":{width},\"height\":{height},\"sample_rate\":{SAMPLE_RATE},\"pcm_frames\":{},\"pixel_digest\":\"{:016x}\",\"pcm_digest\":\"{pcm_hash:016x}\",\"state_digest\":\"{:016x}\"}}",
        args.ticks,
        args.ticks as u128 * SAMPLES_PER_TICK as u128,
        pixels.pixel_digest(),
        engine.session().snapshot_digest()
    ))
}

fn original_hud(frame: &mut EngineFrame, lives: u8) {
    for line in &mut frame.ui.texts {
        if line.pane == "lives" {
            line.text = format!("LIVES {lives:02}");
        }
    }
}

fn benchmark(args: &Options) -> Result<String, Box<dyn Error>> {
    let mut engine = demo::boot()?;
    let mut pixels = Framebuffer::new(args.resolution);
    let frame = engine.tick(None, &[])?;
    pixels.render(&frame);
    let warmed = pixels.scene_capacity();

    let mut tick_time = Duration::ZERO;
    let mut raster_time = Duration::ZERO;
    for step in 0..args.ticks {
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
    for _ in 0..args.ticks {
        mixer.mix(std::hint::black_box(&mut samples));
    }
    let audio_time = audio_start.elapsed();
    let rate = |elapsed: Duration| args.ticks as f64 / elapsed.as_secs_f64().max(1e-9);
    let (width, height) = pixels.dimensions();
    Ok(format!(
        "{{\"mode\":\"benchmark\",\"ticks\":{},\"width\":{width},\"height\":{height},\"ticks_per_sec\":{:.3},\"raster_fps\":{:.3},\"audio_frames_per_sec\":{:.3},\"raster_scratch_stable\":{scratch_stable},\"pixel_digest\":\"{:016x}\",\"audio_block_digest\":\"{:016x}\"}}",
        args.ticks, rate(tick_time), rate(raster_time), rate(audio_time) * SAMPLES_PER_TICK as f64,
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
