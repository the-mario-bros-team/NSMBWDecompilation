//! Sound out: the samples the emulated AI DMA plays (16-bit stereo at
//! 32 or 48 kHz) go to the default output device through `cpal`, and
//! optionally to a 32 kHz WAV file.
//!
//! The game thread pushes each field's samples into a queue; the device's
//! callback drains it in order, resampling each segment to the device rate.
//! Playback starts once [`TARGET_MS`] is queued to absorb field-to-field
//! jitter. Past [`MAX_MS`], the oldest samples are dropped. If it runs dry,
//! the device plays silence until the prebuffer fills again and counts one
//! dropout.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub const TARGET_MS: usize = 100;
const MAX_MS: usize = 250;
// A common clock with integral frame lengths at both AI DMA rates.
const PCM_TICKS_PER_SECOND: u64 = 96_000;
const PCM_TICKS_PER_MS: u64 = PCM_TICKS_PER_SECOND / 1000;
const TARGET_TICKS: u64 = TARGET_MS as u64 * PCM_TICKS_PER_MS;
const MAX_TICKS: u64 = MAX_MS as u64 * PCM_TICKS_PER_MS;

fn pcm_frame_ticks(rate: u32) -> u64 {
    match rate {
        32_000 => 3,
        48_000 => 2,
        _ => unreachable!("unsupported AI DMA sample rate {rate}"),
    }
}

struct Segment {
    frame_ticks: u64,
    frames: VecDeque<[f32; 2]>,
}

struct Queue {
    segments: VecDeque<Segment>,
    device_rate: u64,
    queued_ticks: u64,
    /// Offset from the queue head in source clock ticks scaled by the device rate.
    /// One output frame advances this by `PCM_TICKS_PER_SECOND`.
    pos: u64,
    playing: bool,
    played: bool,
    dropouts: u64,
}

impl Queue {
    fn new(device_rate: u32) -> Self {
        Self {
            segments: VecDeque::new(),
            device_rate: u64::from(device_rate),
            queued_ticks: 0,
            pos: 0,
            playing: false,
            played: false,
            dropouts: 0,
        }
    }

    fn fill(&mut self, out: &mut [f32], channels: usize) {
        if !self.playing && self.remaining() >= TARGET_TICKS * self.device_rate {
            self.playing = true;
        }
        self.played |= self.playing && !out.is_empty();
        for frame in out.chunks_mut(channels) {
            let pcm = if self.playing {
                self.read_frame()
            } else {
                None
            };
            let [l, r] = pcm.unwrap_or_else(|| {
                if self.playing {
                    self.playing = false;
                    self.dropouts += 1;
                }
                [0.0, 0.0]
            });
            for (c, s) in frame.iter_mut().enumerate() {
                *s = if c % 2 == 0 { l } else { r };
            }
        }
        self.discard_played();
    }

    fn read_frame(&mut self) -> Option<[f32; 2]> {
        loop {
            let segment = self.segments.front()?;
            let units_per_frame = segment.frame_ticks * self.device_rate;
            let i = (self.pos / units_per_frame) as usize;
            let Some(&a) = segment.frames.get(i) else {
                self.discard_played();
                continue;
            };
            // A closed segment holds its final frame until the boundary.
            // The growing tail waits for lookahead, including after rebuffering.
            let b = segment
                .frames
                .get(i + 1)
                .copied()
                .or_else(|| (self.segments.len() > 1).then_some(a))?;
            let t = ((self.pos % units_per_frame) as f64 / units_per_frame as f64) as f32;
            self.pos += PCM_TICKS_PER_SECOND;
            return Some([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }

    fn discard_played(&mut self) {
        while let Some(segment) = self.segments.front() {
            let units_per_frame = segment.frame_ticks * self.device_rate;
            let frames = (self.pos / units_per_frame).min(segment.frames.len() as u64);
            if frames == 0 {
                break;
            }
            self.pos -= frames * units_per_frame;
            self.discard_front(frames as usize);
        }
    }

    fn discard_front(&mut self, frames: usize) {
        let segment = self.segments.front_mut().unwrap();
        self.queued_ticks -= frames as u64 * segment.frame_ticks;
        if frames == segment.frames.len() {
            self.segments.pop_front();
        } else {
            segment.frames.drain(..frames);
        }
    }

    fn append(&mut self, frame_ticks: u64, frames: impl ExactSizeIterator<Item = [f32; 2]>) {
        if frames.len() == 0 {
            return;
        }
        if self
            .segments
            .back()
            .is_none_or(|segment| segment.frame_ticks != frame_ticks)
        {
            self.segments.push_back(Segment {
                frame_ticks,
                frames: VecDeque::new(),
            });
        }
        self.queued_ticks += frames.len() as u64 * frame_ticks;
        self.segments.back_mut().unwrap().frames.extend(frames);
    }

    fn push(&mut self, samples: &[i16], rate: u32, gain: f32) {
        let frames = samples
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[l, r]| [f32::from(l) * gain, f32::from(r) * gain]);
        self.append(pcm_frame_ticks(rate), frames);
        if self.queued_ticks > MAX_TICKS {
            self.pos = 0;
            while let Some(segment) = self.segments.front() {
                let drop = ((self.queued_ticks - TARGET_TICKS) / segment.frame_ticks)
                    .min(segment.frames.len() as u64);
                if drop == 0 {
                    break;
                }
                self.discard_front(drop as usize);
            }
        }
    }

    fn remaining(&self) -> u64 {
        (self.queued_ticks * self.device_rate).saturating_sub(self.pos)
    }

    fn queued_ms(&self) -> f32 {
        (self.remaining() as f64 / (PCM_TICKS_PER_MS * self.device_rate) as f64) as f32
    }

    fn fade_tail(&mut self, ms: u32) {
        let Some(last) = self.segments.back() else {
            return;
        };
        let span = (u64::from(ms) * PCM_TICKS_PER_MS)
            .max(last.frame_ticks)
            .min(self.queued_ticks);
        let mut elapsed = 0;
        for segment in self.segments.iter_mut().rev() {
            for frame in segment.frames.iter_mut().rev() {
                if elapsed >= span {
                    return;
                }
                let gain = 1.0 - (span - elapsed) as f32 / span as f32;
                frame[0] *= gain;
                frame[1] *= gain;
                elapsed += segment.frame_ticks;
            }
        }
    }

    fn fill_silence(&mut self, rate: u32) {
        let frame_ticks = pcm_frame_ticks(rate);
        let missing = (TARGET_TICKS * self.device_rate).saturating_sub(self.remaining());
        let frames = missing.div_ceil(frame_ticks * self.device_rate) as usize;
        self.append(frame_ticks, std::iter::repeat_n([0.0; 2], frames));
    }
}

fn fill_i16(out: &mut [i16], buf: &mut Vec<f32>, fill: impl FnOnce(&mut [f32])) {
    buf.resize(out.len(), 0.0);
    fill(buf);
    for (output, &sample) in out.iter_mut().zip(buf.iter()) {
        *output = cpal::Sample::to_sample::<i16>(sample);
    }
}

/// Output to the default device. Keep it on the thread that made it (the
/// stream is not `Send` on every platform).
/// The master volume in percent (the Settings window's Audio tab).
pub static VOLUME: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(100);

pub struct Audio {
    queue: Arc<Mutex<Queue>>,
    _stream: cpal::Stream,
    pub device_rate: u32,
}

impl Audio {
    /// Opens the default output device, or explains why not.
    pub fn open() -> Result<Self, String> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or("no audio output device")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        let device_rate = config.sample_rate().0;
        let channels = usize::from(config.channels());
        let queue = Arc::new(Mutex::new(Queue::new(device_rate)));
        let q = queue.clone();
        let fill = move |out: &mut [f32]| {
            q.lock().unwrap().fill(out, channels);
        };
        let err = |e| eprintln!("audio: {e}");
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_output_stream(&config.into(), move |out: &mut [f32], _| fill(out), err, None),
            cpal::SampleFormat::I16 => {
                let mut buf = Vec::new();
                device.build_output_stream(
                    &config.into(),
                    move |out: &mut [i16], _| fill_i16(out, &mut buf, &fill),
                    err,
                    None,
                )
            }
            f => return Err(format!("unsupported device sample format {f:?}")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self { queue, _stream: stream, device_rate })
    }

    /// Queues interleaved left/right samples at the AI DMA rate.
    pub fn push(&self, samples: &[i16], rate: u32) {
        let mut q = self.queue.lock().unwrap();
        let gain = f32::from(VOLUME.load(std::sync::atomic::Ordering::Relaxed)) / 100.0 / 32768.0;
        q.push(samples, rate, gain);
    }

    /// Sound queued and not yet played, in milliseconds.
    pub fn queued_ms(&self) -> f32 {
        self.queue.lock().unwrap().queued_ms()
    }

    /// Fades the last `ms` of what is queued out to silence (before
    /// [`Audio::fill_silence`], so the sound stops without a click).
    pub fn fade_tail(&self, ms: u32) {
        self.queue.lock().unwrap().fade_tail(ms);
    }

    /// Silence queued up to the playing level at `rate` (Unlimited speed,
    /// whose sound is not played): the output keeps going, with no dropout.
    pub fn fill_silence(&self, rate: u32) {
        self.queue.lock().unwrap().fill_silence(rate);
    }

    /// Whether the output callback played queued audio, and how often playback ran dry.
    pub fn playback_health(&self) -> (bool, u64) {
        let queue = self.queue.lock().unwrap();
        (queue.played, queue.dropouts)
    }
}

/// A 16-bit stereo WAV file, written as samples arrive.
pub struct Wav {
    file: BufWriter<File>,
    rate: u32,
    bytes: u32,
    /// Output deadline relative to the next source frame, or the pending frame.
    next_tick: i32,
    pending: Option<CaptureFrame>,
}

const WAV_FRAME_TICKS: i32 = (PCM_TICKS_PER_SECOND / 32_000) as i32;

// A fractional output needs this frame and the next one at the same rate.
#[derive(Clone, Copy)]
struct CaptureFrame {
    pcm: [i16; 2],
    ticks: i32,
}

impl Wav {
    pub fn create(path: &Path, rate: u32) -> std::io::Result<Self> {
        let mut w = Self {
            file: BufWriter::new(File::create(path)?),
            rate,
            bytes: 0,
            next_tick: 0,
            pending: None,
        };
        w.header()?;
        Ok(w)
    }

    fn header(&mut self) -> std::io::Result<()> {
        let f = &mut self.file;
        f.write_all(b"RIFF")?;
        f.write_all(&(36 + self.bytes).to_le_bytes())?;
        f.write_all(b"WAVEfmt ")?;
        f.write_all(&16u32.to_le_bytes())?;
        f.write_all(&1u16.to_le_bytes())?; // PCM
        f.write_all(&2u16.to_le_bytes())?;
        f.write_all(&self.rate.to_le_bytes())?;
        f.write_all(&(self.rate * 4).to_le_bytes())?;
        f.write_all(&4u16.to_le_bytes())?;
        f.write_all(&16u16.to_le_bytes())?;
        f.write_all(b"data")?;
        f.write_all(&self.bytes.to_le_bytes())
    }

    /// Writes interleaved stereo at the source rate. Aligned writes at the
    /// file rate copy directly. For mixed 32/48 kHz input the 32 kHz output
    /// clock continues across each rate change. Interpolation rounds toward
    /// zero and holds the old segment's last frame up to its end. Empty
    /// writes preserve the clock and pending frame.
    pub fn write(&mut self, samples: &[i16], source_rate: u32) -> std::io::Result<()> {
        let (frames, remainder) = samples.as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "incomplete stereo frame",
            ));
        }
        if frames.is_empty() {
            return Ok(());
        }
        if source_rate == self.rate && self.next_tick == 0 && self.pending.is_none() {
            return self.write_pcm(samples);
        }
        if self.rate != 32_000 || !matches!(source_rate, 32_000 | 48_000) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "unsupported WAV sample rate conversion",
            ));
        }
        let ticks = pcm_frame_ticks(source_rate) as i32;
        for &pcm in frames {
            let frame = CaptureFrame { pcm, ticks };
            self.write_pending(Some(frame))?;
            if self.next_tick == 0 {
                self.write_pcm(&pcm)?;
                self.next_tick = WAV_FRAME_TICKS - ticks;
            } else if self.next_tick < ticks {
                self.pending = Some(frame);
            } else {
                self.next_tick -= ticks;
            }
        }
        Ok(())
    }

    fn write_pcm(&mut self, samples: &[i16]) -> std::io::Result<()> {
        for s in samples {
            self.file.write_all(&s.to_le_bytes())?;
        }
        self.bytes += 2 * samples.len() as u32;
        Ok(())
    }

    fn write_pending(&mut self, following: Option<CaptureFrame>) -> std::io::Result<()> {
        if let Some(frame) = self.pending {
            let next = following
                .filter(|next| next.ticks == frame.ticks)
                .unwrap_or(frame);
            let offset = self.next_tick;
            let pcm = std::array::from_fn::<_, 2, _>(|i| {
                let a = i32::from(frame.pcm[i]);
                let b = i32::from(next.pcm[i]);
                ((a * (frame.ticks - offset) + b * offset) / frame.ticks) as i16
            });
            self.write_pcm(&pcm)?;
            self.pending = None;
            self.next_tick += WAV_FRAME_TICKS - frame.ticks;
        }
        Ok(())
    }

    /// Finishes the current segment and writes the final sizes into the header.
    pub fn finish(mut self) -> std::io::Result<()> {
        self.write_pending(None)?;
        self.file.seek(SeekFrom::Start(0))?;
        self.header()?;
        self.file.flush()
    }
}

// Exercise the shared host source and this sink together without a production dependency.
#[cfg(test)]
#[path = "../../hw/src/audio/mod.rs"]
mod host_audio;

#[cfg(test)]
mod tests {
    use super::host_audio::timeline::TimedPcmMixer;
    use super::host_audio::{PcmMixer, PcmVoice, VoiceId};
    use super::{fill_i16, pcm_frame_ticks, Queue, Wav, PCM_TICKS_PER_SECOND};
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    const DEVICE_GAIN: f32 = 1.0 / 32768.0;

    thread_local! {
        static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
    }

    struct TestAllocator;

    fn count_allocation() {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get().map(|n| n + 1)));
    }

    // Count only the exercising test thread, since other tests run in parallel.
    #[global_allocator]
    static TEST_ALLOCATOR: TestAllocator = TestAllocator;

    unsafe impl GlobalAlloc for TestAllocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            count_allocation();
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            unsafe { System.dealloc(ptr, layout) };
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
            count_allocation();
            unsafe { System.realloc(ptr, layout, size) }
        }
    }

    #[test]
    fn native_dma_queue_allocates_nothing_after_warmup() {
        const DEVICE_RATE: u32 = 48_000;
        let input = [[4096i16, -4096]; 4800];
        for rate in [32_000, 48_000] {
            let mut queue = Queue::new(DEVICE_RATE);
            let mut output = [[0i16; 2]; 801];
            let mut scratch = Vec::new();
            queue.push(
                input[..(rate / 10) as usize].as_flattened(),
                rate,
                DEVICE_GAIN,
            );
            let mut step = |field| {
                let frames =
                    |rate: u32, field: u64| (u64::from(rate) * field * 1001 / 60_000) as usize;
                let source = frames(rate, field + 1) - frames(rate, field);
                let device = frames(DEVICE_RATE, field + 1) - frames(DEVICE_RATE, field);
                queue.push(input[..source].as_flattened(), rate, DEVICE_GAIN);
                fill_i16(output[..device].as_flattened_mut(), &mut scratch, |samples| {
                    queue.fill(samples, 2);
                });
                assert!(output[..device].iter().all(|frame| *frame == [4096, -4096]));
            };
            for field in 0..5 {
                step(field);
            }

            ALLOCATIONS.set(Some(0));
            for field in 5..600 {
                step(field);
            }
            let allocations = ALLOCATIONS.replace(None);
            assert_eq!(allocations, Some(0), "{rate} Hz DMA");
            assert_eq!(queue.dropouts, 0);
            assert_eq!(queue.queued_ms(), 100.0);
        }
    }

    #[test]
    fn native_field_and_dma_clocks_stay_in_phase_through_a_short_host_stall() {
        use crate::emu::take_field_slot;
        use std::time::{Duration, Instant};

        const DEVICE_RATE: u64 = 44_100;
        const STALL_FIELD: u64 = 300;
        const STALL: Duration = Duration::from_millis(60);
        let input = [[4096i16, -4096]; 4800];
        assert!(crate::play::uses_native_presentation(60, false, 100));
        for (frequency, denominator) in [(60_000, 1001), (60, 1), (50, 1)] {
            let period = Duration::from_nanos(1_000_000_000 * denominator / frequency);
            for rate in [32_000u32, 48_000] {
                let mut queue = Queue::new(DEVICE_RATE as u32);
                let preload = u64::from(rate / 10);
                queue.push(input[..preload as usize].as_flattened(), rate, DEVICE_GAIN);
                let mut callback = [[0.0; 2]; 128];
                let start = Instant::now();
                let mut due = start;
                let mut played = 0;
                for field in 0..600u64 {
                    let delay = if field >= STALL_FIELD {
                        STALL
                    } else {
                        Duration::ZERO
                    };
                    let now = start + period * field as u32 + delay;
                    let slot = take_field_slot(&mut due, now, period);
                    assert_eq!(slot, now);
                    assert_eq!(due, slot + period);
                    // The integer-nanosecond deadline may round by less than
                    // a nanosecond per field against the rational video clock.
                    let elapsed = (slot - start).as_nanos() as u64;
                    let video = elapsed - delay.as_nanos() as u64;
                    let ideal = field * 1_000_000_000 * denominator / frequency;
                    assert!(video.abs_diff(ideal) <= field);

                    // The host callback keeps running while the video producer stalls.
                    let device_frames = elapsed * DEVICE_RATE / 1_000_000_000;
                    while played < device_frames {
                        let count = (device_frames - played).min(callback.len() as u64);
                        queue.fill(callback[..count as usize].as_flattened_mut(), 2);
                        assert!(callback[..count as usize]
                            .iter()
                            .all(|&frame| frame == [0.125, -0.125]));
                        played += count;
                    }
                    let source_frames = |field| u64::from(rate) * field * denominator / frequency;
                    let produced = source_frames(field + 1) - source_frames(field);
                    queue.push(input[..produced as usize].as_flattened(), rate, DEVICE_GAIN);
                    let lead =
                        (preload + source_frames(field + 1)) * pcm_frame_ticks(rate) * DEVICE_RATE
                            - played * PCM_TICKS_PER_SECOND;
                    assert_eq!(queue.remaining(), lead);
                    assert!((39.0..=121.0).contains(&queue.queued_ms()));
                }
                assert_eq!(
                    queue.dropouts, 0,
                    "{frequency}/{denominator} fields, {rate} Hz DMA"
                );
            }
        }
    }

    #[test]
    fn native_pacing_and_dma_recover_after_the_buffer_runs_dry() {
        use crate::emu::take_field_slot;
        use std::time::{Duration, Instant};

        let mut queue = Queue::new(48_000);
        let mut callback = [[0.0; 2]; 480];
        let input = [[4096i16, -4096]; 4800];
        queue.push(input.as_flattened(), 48_000, DEVICE_GAIN);
        let period = Duration::from_millis(20);
        let start = Instant::now();
        let mut due = start;
        let first = take_field_slot(&mut due, start, period);
        // An active device drains 300 ms during a stall. Only the transition
        // into silence counts as a dropout, even across repeated callbacks.
        for _ in 0..30 {
            queue.fill(callback.as_flattened_mut(), 2);
        }
        assert!(!queue.playing);
        assert_eq!(queue.dropouts, 1);

        let resumed = first + Duration::from_millis(300);
        for field in 0..10 {
            let now = resumed + period * field;
            assert_eq!(take_field_slot(&mut due, now, period), now);
            assert_eq!(due, now + period);
            queue.push(input[..960].as_flattened(), 48_000, DEVICE_GAIN);
            for _ in 0..2 {
                queue.fill(callback.as_flattened_mut(), 2);
                let expected = if field < 4 { [0.0; 2] } else { [0.125, -0.125] };
                assert!(callback.iter().all(|&frame| frame == expected));
            }
        }
        assert!(queue.playing);
        assert_eq!(queue.dropouts, 1);
    }

    #[test]
    fn signed_device_output_preserves_pcm_rails_and_interpolated_samples() {
        let unity = [[i16::MIN, i16::MAX], [-1, 1], [-23_456, 23_456]];
        let resampled = [[0, 0], [3001, -3001], [6002, -6002]];
        // At 48 kHz the second and third frames are at 2/3 and 4/3 of
        // a source frame. Their signed values truncate toward zero.
        for (rate, first, expected) in [
            (32_000, unity, unity),
            (48_000, resampled, [[0, 0], [2000, -2000], [4001, -4001]]),
        ] {
            let mut queue = Queue::new(rate);
            let mut input = vec![[0i16; 2]; 3200];
            input[..3].copy_from_slice(&first);
            queue.push(input.as_flattened(), 32_000, DEVICE_GAIN);
            let mut output = [[0; 2]; 3];
            fill_i16(output.as_flattened_mut(), &mut Vec::new(), |samples| {
                queue.fill(samples, 2);
            });
            assert_eq!(output, expected, "device rate {rate}");
            assert_eq!(queue.dropouts, 0);
        }
    }

    fn assert_device_frames(output: &[[f32; 2]], expected: &[[i16; 2]]) {
        assert_eq!(output.len(), expected.len());
        for (frame, (output, expected)) in output.iter().zip(expected).enumerate() {
            for (actual, pcm) in output.iter().zip(expected) {
                let want = f32::from(*pcm) * DEVICE_GAIN;
                assert!(
                    (actual - want).abs() < 1e-7,
                    "frame {frame}: {actual} != {want}"
                );
            }
        }
    }

    #[test]
    fn device_queue_preserves_mixed_rate_segments_and_clock_phase() {
        let mut queue = Queue::new(48_000);
        let first = [[1000i16, -2000], [4000, -5000], [7000, -8000]];
        let middle = [[7000i16, -4500], [9000, -6500]];
        let last = [[-6000i16, 12_000], [-3000, 9000], [0, 6000], [3000, 3000]];
        let prebuffer = vec![[123i16, -234]; 3200];
        queue.push(prebuffer.as_flattened(), 32_000, DEVICE_GAIN);
        queue.push(first.as_flattened(), 32_000, DEVICE_GAIN);
        let mut warmup = vec![[0.0f32; 2]; 4800];
        queue.fill(warmup.as_flattened_mut(), 2);
        assert_eq!(queue.queued_ms(), 0.09375);
        queue.push(middle.as_flattened(), 48_000, DEVICE_GAIN);
        queue.push(last.as_flattened(), 32_000, DEVICE_GAIN);

        let mut output = [[0.0f32; 2]; 10];
        // The source boundaries lie at device frames 4.5 and 6.5. Split
        // exactly where the first boundary must be crossed by the next call.
        let (before, after) = output.split_at_mut(5);
        queue.fill(before.as_flattened_mut(), 2);
        queue.fill(after.as_flattened_mut(), 2);
        assert_device_frames(
            &output,
            &[
                [1000, -2000],
                [3000, -4000],
                [5000, -6000],
                [7000, -8000],
                [7000, -8000],
                [8000, -5500],
                [9000, -6500],
                [-5000, 11_000],
                [-3000, 9000],
                [-1000, 7000],
            ],
        );
        assert_eq!(queue.dropouts, 0);
    }

    #[test]
    fn device_queue_rebuffers_on_underrun_and_keeps_audio_before_silence() {
        let mut queue = Queue::new(32_000);
        let frame = [16_384i16, -8192];
        let input = vec![frame; 3200];
        queue.push(input.as_flattened(), 32_000, DEVICE_GAIN);

        let mut output = vec![[0.0f32; 2]; 3201];
        queue.fill(output.as_flattened_mut(), 2);
        assert!(output[..3199]
            .iter()
            .all(|&samples| samples == [0.5, -0.25]));
        assert_eq!(output[3199..], [[0.0; 2]; 2]);
        queue.fill(output[..1].as_flattened_mut(), 2);
        assert_eq!(output[0], [0.0; 2]);
        assert_eq!(queue.dropouts, 1);
        assert_eq!(queue.queued_ms(), 0.03125);

        queue.fill_silence(48_000);
        let duration = queue.queued_ms();
        assert!((100.0..100.0 + 1.0 / 48.0).contains(&duration));
        queue.fill(output[..2].as_flattened_mut(), 2);
        assert_eq!(output[..2], [[0.5, -0.25], [0.0; 2]]);
        assert_eq!(queue.dropouts, 1);
    }

    #[test]
    fn device_queue_trims_and_fades_by_duration_across_rates() {
        let mut queue = Queue::new(48_000);
        let first = vec![[4096i16, 8192]; 1600];
        let middle = vec![[16_384i16, -8192]; 9600];
        let last = [[24_576i16, 8192]; 32];
        queue.push(first.as_flattened(), 32_000, DEVICE_GAIN);
        queue.push(middle.as_flattened(), 48_000, DEVICE_GAIN);
        assert_eq!(queue.queued_ms(), 250.0);
        queue.push(last.as_flattened(), 32_000, DEVICE_GAIN);
        assert_eq!(queue.queued_ms(), 100.0);
        queue.fade_tail(2);

        let mut output = vec![[0.0f32; 2]; 4753];
        queue.fill(output.as_flattened_mut(), 2);
        assert_eq!(output[0], [0.5, -0.25]);
        assert_eq!(output[4703], [0.5, -0.25]);
        assert_eq!(output[4751], [0.25, -0.125]);
        assert_eq!(output[4752], [0.36328125, 0.12109375]);
        assert_eq!(queue.dropouts, 0);
    }

    #[test]
    fn device_queue_preserves_steady_rate_prebuffer_and_interpolation() {
        let mut queue = Queue::new(48_000);
        let mut input = vec![[9000i16, -6000]; 3200];
        input[..3].copy_from_slice(&[[0, 3000], [3000, 0], [6000, -3000]]);
        queue.push(input[..3199].as_flattened(), 32_000, DEVICE_GAIN);
        let mut output = [[1.0f32; 2]; 4];
        queue.fill(output.as_flattened_mut(), 2);
        assert_eq!(output, [[0.0; 2]; 4]);
        queue.push(input[3199..].as_flattened(), 32_000, DEVICE_GAIN);
        queue.fill(output.as_flattened_mut(), 2);
        assert_device_frames(
            &output,
            &[[0, 3000], [2000, 1000], [4000, -1000], [6000, -3000]],
        );
        assert_eq!(queue.dropouts, 0);
    }

    fn capture_path(kind: &str) -> PathBuf {
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "native-pcm-{kind}-{}-{time}.wav",
            std::process::id()
        ))
    }

    fn capture_input(kind: &str, blocks: &[(u32, &[[i16; 2]])]) -> Vec<u8> {
        let path = capture_path(kind);
        let mut wav = Wav::create(&path, 32_000).unwrap();
        for &(rate, frames) in blocks {
            wav.write(frames.as_flattened(), rate).unwrap();
        }
        wav.finish().unwrap();
        let capture = fs::read(&path).unwrap();
        fs::remove_file(path).unwrap();
        capture
    }

    fn assert_six_frame_wav(capture: &[u8], samples: [[i16; 2]; 6]) {
        let header = b"RIFF\x3c\0\0\0WAVEfmt \
            \x10\0\0\0\x01\0\x02\0\x00\x7D\0\0\x00\xF4\x01\0\
            \x04\0\x10\0data\x18\0\0\0";
        let expected: Vec<_> = header
            .iter()
            .copied()
            .chain(samples.into_iter().flatten().flat_map(i16::to_le_bytes))
            .collect();
        assert_eq!(capture.len(), expected.len());
        assert_eq!(capture, expected);
    }

    #[test]
    fn wav_resamples_48khz_stereo_across_writes() {
        let source = [
            [100i16, -100],
            [3100, -3000],
            [1001, -1001],
            [i16::MIN, i16::MAX],
            [i16::MAX, i16::MIN],
            [i16::MIN, i16::MAX],
            [1200, -800],
            [1000, -901],
        ];
        let whole = capture_input("48khz", &[(48_000, &source)]);
        // Source positions 0, 1.5, 3, 4.5, 6, 7.5 (hold frame 7).
        assert_six_frame_wav(
            &whole,
            [
                [100, -100],
                [2050, -2000],
                [i16::MIN, i16::MAX],
                [0, 0],
                [1200, -800],
                [1000, -901],
            ],
        );
        for split in 0..=source.len() {
            let (before, after) = source.split_at(split);
            assert_eq!(
                capture_input("48khz", &[(48_000, before), (32_000, &[]), (48_000, after)]),
                whole,
                "split at source frame {split}"
            );
        }
        assert_eq!(
            capture_input("48khz", &[(48_000, &source[..6])]).len(),
            44 + 4 * 4
        );
    }

    #[test]
    fn wav_holds_segment_boundaries_and_interpolates_at_the_continuous_phase() {
        let first = [[800, -100], [100, -400]];
        let middle = [[i16::MAX, -1], [0, i16::MIN]];
        let last = [[31, -108], [98, 205], [200, -221]];
        let capture = capture_input(
            "rate-switch",
            &[(48_000, &first), (32_000, &middle), (48_000, &last)],
        );
        // Output ticks 0, 3, 6, 9, 12, 15. At tick 6, the output is
        // two-thirds of the way between the 32 kHz frames at ticks 4 and 7.
        assert_six_frame_wav(
            &capture,
            [
                [800, -100],
                [100, -400],
                [10_922, -21_845],
                [0, i16::MIN],
                [98, 205],
                [200, -221],
            ],
        );
        assert_eq!(
            capture_input(
                "split-rate-switch",
                &[
                    (48_000, &first),
                    (32_000, &middle[..1]),
                    (48_000, &[]),
                    (32_000, &middle[1..]),
                    (48_000, &last),
                ],
            ),
            capture
        );
    }

    #[test]
    fn wav_keeps_one_32khz_clock_across_alternating_dma_bursts() {
        let bursts = [
            (48_000, [[100i16, -100]; 8], 6),
            (32_000, [[200, -200]; 8], 8),
            (48_000, [[300, -300]; 8], 5),
            (32_000, [[400, -400]; 8], 8),
            (48_000, [[500, -500]; 8], 5),
        ];
        let blocks = bursts
            .each_ref()
            .map(|(rate, frames, _)| (*rate, frames.as_slice()));
        let whole = capture_input("alternating-bursts", &blocks);
        // The source intervals end at ticks 16, 40, 56, 80 and 96.
        // Output ticks 0, 3, ... 93 fit in those intervals as 6, 8, 5, 8, 5.
        assert_eq!(whole.len(), 44 + 32 * 4);
        assert_eq!(
            &whole[..44],
            b"RIFF\xA4\0\0\0WAVEfmt \
                \x10\0\0\0\x01\0\x02\0\x00\x7D\0\0\x00\xF4\x01\0\
                \x04\0\x10\0data\x80\0\0\0"
        );
        let expected: Vec<_> = bursts
            .into_iter()
            .flat_map(|(_, frames, count)| std::iter::repeat_n(frames[0], count))
            .flatten()
            .flat_map(i16::to_le_bytes)
            .collect();
        assert_eq!(&whole[44..], expected);
        for split in 0..=8 {
            let blocks: Vec<_> = blocks
                .iter()
                .flat_map(|&(rate, frames)| {
                    let (before, after) = frames.split_at(split);
                    [(rate, before), (32_000, &[]), (rate, after)]
                })
                .collect();
            assert_eq!(capture_input("split-bursts", &blocks), whole);
        }
    }

    #[test]
    fn native_pcm_mixer_finalizes_stereo_wav() {
        let path = capture_path("direct");
        let mut wav = Wav::create(&path, 32_000).unwrap();
        let mut mixer = PcmMixer::new(2);
        mixer
            .start(
                PcmVoice::new(&[0x1234, -2001, 0x4567, -0x3456]),
                [0x8000, 0x4000],
            )
            .unwrap();
        let effect: VoiceId = mixer
            .start(PcmVoice::new(&[8576, -10_000, 32_000]), [0, 0x8000])
            .unwrap();

        let mut block = [[0; 2]; 2];
        mixer.render(&mut block);
        wav.write(block.as_flattened(), 32_000).unwrap();
        assert!(mixer.stop(effect));
        mixer.render(&mut block);
        wav.write(block.as_flattened(), 32_000).unwrap();
        wav.finish().unwrap();

        let capture = fs::read(&path).unwrap();
        fs::remove_file(path).unwrap();
        assert_eq!(capture.len(), 60);
        assert_eq!(&capture[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(capture[4..8].try_into().unwrap()), 52);
        assert_eq!(&capture[8..16], b"WAVEfmt ");
        assert_eq!(&capture[20..24], &[1, 0, 2, 0]); // PCM, two channels.
        assert_eq!(
            u32::from_le_bytes(capture[24..28].try_into().unwrap()),
            32_000
        );
        assert_eq!(&capture[36..40], b"data");
        assert_eq!(u32::from_le_bytes(capture[40..44].try_into().unwrap()), 16);
        let pcm: Vec<_> = capture[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(i16::from_le_bytes)
            .collect();
        assert_eq!(
            pcm,
            [0x1234, 10_906, -2001, -11_001, 0x4567, 8883, -0x3456, -6699]
        );
    }

    #[test]
    fn timed_pcm_mixer_writes_exact_event_boundaries_to_wav() {
        let path = capture_path("timed");
        let mut wav = Wav::create(&path, 32_000).unwrap();
        let mut mixer = TimedPcmMixer::new(1, 3);
        let first = mixer
            .schedule_start(
                2,
                PcmVoice::new(&[0x1234, -0x2345, 0x7000]),
                [0x8000, 0x4000],
            )
            .unwrap();
        mixer.schedule_stop(4, first).unwrap();
        let second = PcmVoice::new(&[1200, -400])
            .with_rates(16_000, 32_000)
            .unwrap();
        mixer.schedule_start(4, second, [0, 0x8000]).unwrap();

        let mut buffer = [[i16::MAX; 2]; 4];
        for size in [2, 3, 4] {
            let block = &mut buffer[..size];
            assert_eq!(mixer.render(block), Ok(0));
            wav.write(block.as_flattened(), 32_000).unwrap();
        }
        wav.finish().unwrap();

        let capture = fs::read(&path).unwrap();
        fs::remove_file(path).unwrap();
        // Final RIFF size is 72, with nine 32 kHz stereo PCM16 frames (36 data bytes).
        let header = b"RIFF\x48\0\0\0WAVEfmt \
            \x10\0\0\0\x01\0\x02\0\x00\x7D\0\0\x00\xF4\x01\0\
            \x04\0\x10\0data\x24\0\0\0";
        let samples = [
            [0i16, 0],
            [0, 0],
            [0x1234, 2330],
            [-0x2345, -4515],
            [0, 1200],
            [0, 400],
            [0, -400],
            [0, -400],
            [0, 0],
        ];
        let expected: Vec<_> = header
            .iter()
            .copied()
            .chain(samples.into_iter().flatten().flat_map(i16::to_le_bytes))
            .collect();
        assert_eq!(capture, expected);
    }
}
