//! The AX audio microcode (Wii version), done on the host: it runs the
//! command lists the game's AX library sends the DSP every 3 ms frame
//! (96 samples at 32 kHz).
//!
//! The layout follows what NSMBW sends (found by dumping its lists and
//! parameter blocks) and Dolphin's `AXWii` HLE:
//!
//! | Command | Arguments | Here |
//! |---|---|---|
//! | `0x00` setup | studio address | seeds the main and aux buses with guest depop ramps |
//! | `0x01`/`0x02` surround feedback | address of 96 `s32` | add to both channels in mode 0, subtract from L and add to R in mode 1 |
//! | `0x03` add/subtract to L/R | address of two `s32` planes | first added to L, second subtracted from R |
//! | `0x04` process | head of the parameter-block list | every running voice |
//! | `0x05`–`0x07` aux A/B/C | volume, write address, read address | the bus goes to the CPU's effect callback; its return is mixed back only with [`Ax::aux_return`] |
//! | `0x08`/`0x09` DPL2 aux A/B | volume, two write addresses, four read addresses | upload the aux buses and mix four effect returns |
//! | `0x0A` compressor | threshold, release frames, gain table | gain envelope applied to main L/R |
//! | `0x0B`/`0x0C` output | volume, feedback address, L/R address | AI stereo PCM and one or two feedback planes |
//! | `0x0D` Wii Remote speakers | four addresses | publishes studio PCM and eligible opt-in remote voices |
//! | `0x0E` end | | |
//!
//! A voice is decoded (ADPCM, PCM16, PCM8) by the accelerator model, resampled
//! to 32 kHz, scaled by its volume envelope, filtered (one-pole low-pass,
//! biquad), and added to the buses its mixer-control word selects, with
//! per-sample volume ramps.

use game_version::E1;
use guest_mem::snap::Snap;
use guest_mem::Mem;

use crate::audio::mixer;
use crate::brstm::{
    AdpcmChannel, AxBlock, AxPcmLoopHistory, AxPcmMode, AxSourceSeed, Error as BrstmError,
    PcmCodec, PreparedAxBlock,
};

#[path = "audio/adpcm.rs"]
pub(crate) mod adpcm;
#[path = "audio/polyphase.rs"]
mod polyphase;
#[path = "audio/remote.rs"]
mod remote;

/// Samples per frame (3 ms at 32 kHz).
pub const FRAME: usize = 96;
const AX_FRAME_COMMANDS: usize = 64;
const LEGACY_MAX_WORDS: usize = AX_FRAME_COMMANDS * 14; // Longest command is 14 words.
const MAIL_COMMAND_CAPACITY: usize = 512;
const COMMAND_OPERANDS: [usize; 14] = [2, 2, 2, 2, 2, 5, 5, 5, 13, 13, 4, 5, 5, 8];
/// The gain table has eleven attack rows indexed by remaining release frames.
pub(crate) const MAX_COMPRESSOR_RELEASE: u16 = 10;

/// Byte offsets in a Wii AX parameter block (0x140 bytes).
pub mod pb {
    pub const NEXT: u32 = 0x00;
    pub const SRC_TYPE: u32 = 0x08;
    pub const SRC_COEF_SELECT: u32 = 0x0A;
    pub const MIXER_CONTROL: u32 = 0x0C;
    pub const RUNNING: u32 = 0x10;
    pub const IS_STREAM: u32 = 0x12;
    /// Volume and delta pairs: main L, R, aux A L, R, aux B L, R, aux C L,
    /// R, then main S, aux A S, aux B S, aux C S.
    pub const MIXER: u32 = 0x14;
    /// Last mixed sample per bus channel: L of main, A, B, C; R of the
    /// same; then S of the same.
    pub const DPOP: u32 = 0x52;
    pub const VOL_ENV: u32 = 0x6A;
    pub const LOOPING: u32 = 0x6E;
    pub const FORMAT: u32 = 0x70;
    pub const LOOP_ADDR: u32 = 0x72;
    pub const END_ADDR: u32 = 0x76;
    pub const CUR_ADDR: u32 = 0x7A;
    pub const COEFS: u32 = 0x7E;
    pub const ADPCM_GAIN: u32 = 0x9E;
    pub const PRED_SCALE: u32 = 0xA0;
    pub const YN1: u32 = 0xA2;
    pub const YN2: u32 = 0xA4;
    pub const RATIO: u32 = 0xA6;
    pub const FRAC: u32 = 0xAA;
    pub const LAST_SAMPLES: u32 = 0xAC;
    pub const LOOP_PRED_SCALE: u32 = 0xB4;
    pub const LOOP_YN1: u32 = 0xB6;
    pub const LOOP_YN2: u32 = 0xB8;
    pub const LPF: u32 = 0xBA;
    pub const BIQUAD: u32 = 0xC2;
    pub const REMOTE: u32 = 0xD6;
    pub(super) const REMOTE_CONTROL: u32 = 0xD8;
    pub(super) const REMOTE_MIXER: u32 = 0xDA;
    pub(super) const REMOTE_DPOP: u32 = 0xFA;
    pub(super) const REMOTE_FRAC: u32 = 0x10A;
    pub(super) const REMOTE_FILTER: u32 = 0x114;
    pub const SIZE: usize = 0x140;
}

pub const FMT_ADPCM: u16 = 0x00;
pub const FMT_PCM16: u16 = 0x0A;
pub const FMT_PCM8: u16 = 0x19;

/// Mixer-control bit of the first bus channel per bus (main, aux A, B, C);
/// within a bus: +0 L, +1 R, +2 ramp both L/R, +3 S, +4 ramp S.
/// Ramp bits enable their channels without the corresponding fixed-volume bits.
const BUS_BITS: [u32; 4] = [0, 16, 21, 26];
const BUS_CONTROL_MASK: u32 =
    (0x1F << BUS_BITS[0]) | (0x1F << BUS_BITS[1]) | (0x1F << BUS_BITS[2]) | (0x1F << BUS_BITS[3]);
/// Parameter blocks walked per frame at most (the SDK has 96).
const MAX_VOICES: usize = 128;

/// One parameter block, as 16-bit words.
struct Pb([u16; pb::SIZE / 2]);

impl Pb {
    fn get(&self, off: u32) -> u16 {
        self.0[off as usize / 2]
    }
    fn get_i(&self, off: u32) -> i16 {
        self.get(off) as i16
    }
    fn get32(&self, off: u32) -> u32 {
        u32::from(self.get(off)) << 16 | u32::from(self.get(off + 2))
    }
    fn set(&mut self, off: u32, v: u16) {
        self.0[off as usize / 2] = v;
    }
    fn set32(&mut self, off: u32, v: u32) {
        self.set(off, (v >> 16) as u16);
        self.set(off + 2, v as u16);
    }

    fn read_from(bytes: &[u8]) -> Self {
        Self(std::array::from_fn(|i| {
            u16::from_be_bytes([bytes[2 * i], bytes[2 * i + 1]])
        }))
    }

    fn write_to(&self, bytes: &mut [u8]) {
        for (word, value) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(&self.0) {
            *word = value.to_be_bytes();
        }
    }
}

fn read_pb(mem: &Mem, addr: u32) -> Option<Pb> {
    mem.ram(addr, pb::SIZE).map(Pb::read_from)
}

fn write_pb(mem: &mut Mem, addr: u32, p: &Pb) {
    if let Some(b) = mem.ram_mut(addr, pb::SIZE) {
        p.write_to(b);
    }
}

pub(crate) struct PreparedSourcePb {
    address: u32,
    words: Pb,
}

impl PreparedSourcePb {
    pub(crate) fn address(&self) -> u32 {
        self.address
    }

    pub(crate) fn seed_pcm_seek(&mut self, cursor: u32, fraction: u16, history: [i16; 4]) {
        self.words.set32(pb::CUR_ADDR, cursor);
        self.words.set(pb::FRAC, fraction);
        for (index, sample) in history.into_iter().enumerate() {
            self.words
                .set(pb::LAST_SAMPLES + 2 * index as u32, sample as u16);
        }
    }

    pub(crate) fn write(self, mem: &mut Mem) {
        let bytes = mem
            .ram_mut(self.address, pb::SIZE)
            .expect("preflighted AX PB");
        self.words.write_to(bytes);
    }
}

pub(crate) enum AdpcmEnd {
    Refill,
    Stop(u32),
    Loop(u32),
}

fn source_parameter_block(
    mem: &Mem,
    pb_addr: u32,
    buffer_start: usize,
    buffer_len: usize,
) -> Result<Pb, BrstmError> {
    if pb_addr & 1 != 0 || !matches!(pb_addr >> 29, 0 | 4 | 6) {
        return Err(BrstmError::InvalidGuestRange);
    }
    let p = read_pb(mem, pb_addr).ok_or(BrstmError::InvalidGuestRange)?;
    let pb_start = (pb_addr & 0x1FFF_FFFF) as usize;
    if pb_start < buffer_start + buffer_len && buffer_start < pb_start + pb::SIZE {
        return Err(BrstmError::AliasedRanges);
    }
    Ok(p)
}

pub(crate) fn prepare_pcm_pb(
    mem: &Mem,
    pb_addr: u32,
    block: AxBlock,
    buffer_len: usize,
    codec: PcmCodec,
    mode: AxPcmMode,
    wrap_address: u32,
) -> Result<PreparedSourcePb, BrstmError> {
    let mut p = source_parameter_block(
        mem,
        pb_addr,
        block.start as usize * codec.bytes_per_sample(),
        buffer_len,
    )?;
    let (format, gain) = match codec {
        PcmCodec::Pcm8 => (FMT_PCM8, 0x0100),
        PcmCodec::Pcm16 => (FMT_PCM16, 0x0800),
    };
    match mode {
        AxPcmMode::OneShot { .. } | AxPcmMode::BeginStream | AxPcmMode::LoopAtMarker { .. } => {
            // The Wii AX PCM address setter zeroes these fields and installs the codec's gain.
            for offset in (pb::COEFS..=pb::YN2).step_by(2) {
                p.set(offset, 0);
            }
            p.set(pb::ADPCM_GAIN, gain);
        }
        AxPcmMode::RefillStream { previous } | AxPcmMode::FinishStream { previous, .. } => {
            let accel = Accel::load(&p);
            if accel.format != format
                || !accel.pcm_history
                || p.get(pb::LOOPING) != 1
                || p.get(pb::IS_STREAM) != 1
                || p.get(pb::RUNNING) != 1
                || accel.cur > accel.end
                || (accel.cur, accel.loop_addr, accel.end)
                    != (previous.start, previous.start, previous.end)
            {
                return Err(BrstmError::InvalidContinuation);
            }
        }
    }
    p.set(pb::FORMAT, format);
    p.set32(pb::CUR_ADDR, block.start);
    p.set32(pb::END_ADDR, block.end);
    match mode {
        AxPcmMode::OneShot { stop_address } | AxPcmMode::FinishStream { stop_address, .. } => {
            p.set(pb::LOOPING, 0);
            p.set(pb::IS_STREAM, 0);
            p.set32(pb::LOOP_ADDR, stop_address);
        }
        AxPcmMode::BeginStream
        | AxPcmMode::RefillStream { .. }
        | AxPcmMode::LoopAtMarker {
            history: AxPcmLoopHistory::Carry,
        } => {
            p.set(pb::LOOPING, 1);
            p.set(pb::IS_STREAM, 1);
            p.set32(pb::LOOP_ADDR, wrap_address);
            p.set(pb::LOOP_PRED_SCALE, p.get(pb::PRED_SCALE));
        }
        AxPcmMode::LoopAtMarker {
            history: AxPcmLoopHistory::Reset { recent, previous },
        } => {
            p.set(pb::LOOPING, 1);
            p.set(pb::IS_STREAM, 0);
            p.set32(pb::LOOP_ADDR, wrap_address);
            p.set(pb::LOOP_YN1, recent as u16);
            p.set(pb::LOOP_YN2, previous as u16);
        }
    }
    Ok(PreparedSourcePb {
        address: pb_addr,
        words: p,
    })
}

pub(crate) fn prepare_adpcm_pb(
    mem: &Mem,
    pb_addr: u32,
    block: &PreparedAxBlock<'_>,
    channel: &AdpcmChannel,
    seed: Option<AxSourceSeed>,
    end: AdpcmEnd,
) -> Result<PreparedSourcePb, BrstmError> {
    let mut p = source_parameter_block(
        mem,
        pb_addr,
        (block.window.start / 2) as usize,
        block.copy_len(),
    )?;
    let cursor = match seed {
        Some(seed) => {
            for (i, &tap) in channel.coefficients.iter().enumerate() {
                p.set(pb::COEFS + 2 * i as u32, tap as u16);
            }
            p.set(pb::ADPCM_GAIN, 0); // The RSTM reader accepts zero gain only.
            p.set(pb::PRED_SCALE, seed.context.predictor_scale);
            p.set(pb::YN1, seed.context.recent as u16);
            p.set(pb::YN2, seed.context.previous as u16);
            p.set(pb::FRAC, seed.fraction);
            for (i, sample) in seed.history.into_iter().enumerate() {
                p.set(pb::LAST_SAMPLES + 2 * i as u32, sample as u16);
            }
            seed.cursor
        }
        None => {
            let cursor = p.get32(pb::CUR_ADDR);
            if p.get(pb::FORMAT) != FMT_ADPCM
                || p.get(pb::LOOPING) != 1
                || p.get(pb::IS_STREAM) != 1
                || cursor & 15 != 0
                || cursor != p.get32(pb::LOOP_ADDR)
                || cursor > p.get32(pb::END_ADDR)
                || p.get(pb::ADPCM_GAIN) != 0
                || channel
                    .coefficients
                    .iter()
                    .enumerate()
                    .any(|(i, &tap)| p.get_i(pb::COEFS + 2 * i as u32) != tap)
            {
                return Err(BrstmError::InvalidContinuation);
            }
            block.window.start
        }
    };
    p.set(pb::FORMAT, FMT_ADPCM);
    p.set32(pb::CUR_ADDR, cursor);
    p.set32(pb::END_ADDR, block.window.end);
    match end {
        AdpcmEnd::Refill => {
            p.set(pb::LOOPING, 1);
            p.set(pb::IS_STREAM, 1);
            p.set32(pb::LOOP_ADDR, block.window.start);
            p.set(pb::LOOP_PRED_SCALE, block.initial_predictor());
        }
        AdpcmEnd::Stop(address) => {
            p.set(pb::LOOPING, 0);
            p.set(pb::IS_STREAM, 0);
            p.set32(pb::LOOP_ADDR, address);
        }
        AdpcmEnd::Loop(address) => {
            p.set(pb::LOOPING, 1);
            p.set(pb::IS_STREAM, 0);
            p.set32(pb::LOOP_ADDR, address);
            p.set(pb::LOOP_PRED_SCALE, channel.on_loop.predictor_scale);
            p.set(pb::LOOP_YN1, channel.on_loop.recent as u16);
            p.set(pb::LOOP_YN2, channel.on_loop.previous as u16);
        }
    }

    Ok(PreparedSourcePb {
        address: pb_addr,
        words: p,
    })
}

/// Effective address of a DSP accelerator byte (physical MEM1 or MEM2).
fn accel_byte(mem: &Mem, phys: u32) -> u8 {
    mem.ram(0x8000_0000 | (phys & 0x1FFF_FFFF), 1)
        .map_or(0, |b| b[0])
}

fn pcm8_sample(byte: u8) -> i16 {
    i16::from(byte as i8) << 8
}

enum NativeSrc<'a> {
    Polyphase(u32, &'a polyphase::Bank),
    Cubic(u32),
    Linear(u32),
    FixedLinear(u32),
    Unresampled,
    Direct,
}

impl NativeSrc<'_> {
    fn frame_fetches(&self, fraction: u32) -> u64 {
        // Each phase advance carries whole samples and retains the low 16 bits.
        let ratio = match *self {
            Self::Polyphase(ratio, _)
            | Self::Cubic(ratio)
            | Self::Linear(ratio)
            | Self::FixedLinear(ratio) => ratio,
            Self::Unresampled | Self::Direct => return FRAME as u64,
        };
        (u64::from(fraction) + u64::from(ratio) * FRAME as u64) >> 16
    }
}

const MAX_ADPCM_NIBBLE: u32 = 0x3FFF_FFFF;

struct ForwardPcm<'a, const WIDTH: usize> {
    before_start: u32,
    before: &'a [[u8; WIDTH]],
    after_start: u32,
    after: &'a [[u8; WIDTH]],
}

/// The DSP's sample accelerator for one voice: reads samples at the
/// voice's current address, decoding ADPCM, and loops or stops after reading
/// the inclusive end address.
struct Accel {
    format: u16,
    looping: bool,
    stream: bool,
    loop_addr: u32,
    end: u32,
    cur: u32,
    coefs: [i16; 16],
    adpcm: adpcm::AdpcmDecoder,
    pcm_history: bool,
    native_stream_one_shot: bool,
    loop_pred_scale: u16,
    loop_yn1: i16,
    loop_yn2: i16,
    /// A one-shot's end sample has been fetched.
    ended: bool,
}

impl Accel {
    fn load(p: &Pb) -> Self {
        let format = p.get(pb::FORMAT);
        let stream_flag = p.get(pb::IS_STREAM);
        let stream = stream_flag != 0;
        let looping = p.get(pb::LOOPING) != 0;
        let coefs = std::array::from_fn(|i| p.get_i(pb::COEFS + 2 * i as u32));
        // The SDK sets these gains and zero taps for standard PCM. The
        // accelerator's PCM arithmetic then matches the direct sample reads.
        let gain = p.get(pb::ADPCM_GAIN);
        let standard_pcm =
            matches!((format, gain), (FMT_PCM8, 0x0100) | (FMT_PCM16, 0x0800)) && coefs == [0; 16];
        let pcm_history = (!stream || (stream_flag == 1 && looping)) && standard_pcm;
        let end = p.get32(pb::END_ADDR);
        // A streaming stop still uses the interpreter's PCM history policy.
        // ADPCM finite streams must stop on an actual sample nibble.
        let native_stream_one_shot = stream_flag == 1
            && !looping
            && (standard_pcm || (format == FMT_ADPCM && gain == 0 && end & 15 >= 2));
        Self {
            format,
            looping,
            stream,
            loop_addr: p.get32(pb::LOOP_ADDR),
            end,
            cur: p.get32(pb::CUR_ADDR),
            coefs,
            adpcm: adpcm::AdpcmDecoder {
                predictor_scale: p.get(pb::PRED_SCALE),
                recent: p.get_i(pb::YN1),
                previous: p.get_i(pb::YN2),
            },
            pcm_history,
            native_stream_one_shot,
            loop_pred_scale: p.get(pb::LOOP_PRED_SCALE),
            loop_yn1: p.get_i(pb::LOOP_YN1),
            loop_yn2: p.get_i(pb::LOOP_YN2),
            ended: false,
        }
    }

    fn store(&self, p: &mut Pb) {
        p.set32(pb::CUR_ADDR, self.cur);
        p.set(pb::PRED_SCALE, self.adpcm.predictor_scale);
        p.set(pb::YN1, self.adpcm.recent as u16);
        p.set(pb::YN2, self.adpcm.previous as u16);
    }

    #[inline(never)]
    fn native_source_frame(
        &mut self,
        mem: &Mem,
        src: NativeSrc<'_>,
        frac: &mut u32,
        hist: &mut [i16; 4],
    ) -> Option<[i32; FRAME]> {
        // The reference adds the step and its 16-bit phase in a u32.
        const MAX_RATIO: u32 = u32::MAX - u16::MAX as u32;
        let forward_loop = self.looping && self.loop_addr > self.end;
        // Native PCM streaming requires the SDK's standard gain and taps.
        if (self.stream
            && !self.native_stream_one_shot
            && (!self.looping || (self.format != FMT_ADPCM && !self.pcm_history)))
            || (!forward_loop && self.cur > self.end)
            || matches!(src, NativeSrc::Cubic(ratio) | NativeSrc::Linear(ratio) if !(1..=MAX_RATIO).contains(&ratio))
            || matches!(src, NativeSrc::FixedLinear(ratio) if ratio > MAX_RATIO)
            || matches!(src, NativeSrc::Polyphase(ratio, _) if ratio > 0x4_0000)
        {
            return None;
        }
        // Validate all possible reads before modifying the accelerator or PB history.
        enum Source<'a> {
            Pcm8(u32, &'a [[u8; 1]]),
            Pcm16(u32, &'a [[u8; 2]]),
            ForwardPcm8(ForwardPcm<'a, 1>),
            ForwardPcm16(ForwardPcm<'a, 2>),
            Adpcm,
        }
        let forward_fetches = forward_loop.then(|| src.frame_fetches(*frac));
        let source = match (self.format, forward_fetches) {
            (FMT_PCM8, None) => {
                let (start, bytes) = self.pcm_source(mem)?;
                Source::Pcm8(start, bytes)
            }
            (FMT_PCM16, None) => {
                let (start, bytes) = self.pcm_source(mem)?;
                Source::Pcm16(start, bytes)
            }
            (FMT_PCM8, Some(fetches)) => {
                Source::ForwardPcm8(self.forward_pcm_source(mem, fetches)?)
            }
            (FMT_PCM16, Some(fetches)) => {
                Source::ForwardPcm16(self.forward_pcm_source(mem, fetches)?)
            }
            (FMT_ADPCM, fetches) => {
                self.validate_adpcm_source(mem, fetches)?;
                Source::Adpcm
            }
            _ => return None,
        };

        let mut advance_source = |advances: usize, hist: &mut [i16; 4]| {
            if advances == 0 {
                return;
            }
            let kept = advances.min(hist.len());
            let first = hist.len() - kept;
            hist.rotate_left(kept);
            let tail = &mut hist[first..];
            match &source {
                Source::Pcm8(start, bytes) => {
                    self.advance_pcm(*start, bytes, advances, tail, |[byte]| pcm8_sample(byte));
                }
                Source::Pcm16(start, bytes) => {
                    self.advance_pcm(*start, bytes, advances, tail, i16::from_be_bytes);
                }
                Source::ForwardPcm8(source) => {
                    self.advance_forward_pcm(source, advances, tail, |[byte]| pcm8_sample(byte));
                }
                Source::ForwardPcm16(source) => {
                    self.advance_forward_pcm(source, advances, tail, i16::from_be_bytes);
                }
                Source::Adpcm => {
                    // Skipped ADPCM samples still advance the predictor and loop state.
                    for _ in kept..advances {
                        if self.ended {
                            break;
                        }
                        self.read(mem);
                    }
                    for sample in tail {
                        *sample = self.read(mem);
                    }
                }
            }
        };

        let mut output = [0; FRAME];
        if let NativeSrc::Polyphase(ratio, bank) = src {
            for sample in &mut output {
                // The coefficient-backed converter advances before evaluating the four taps.
                advance_source(mixer::advance_ax_phase(frac, ratio), hist);
                *sample = i32::from(bank.sample(hist, *frac));
            }
            return Some(output);
        }
        if matches!(src, NativeSrc::Direct) {
            for sample in &mut output {
                advance_source(1, hist);
                *sample = i32::from(hist[3]);
            }
            return Some(output);
        }
        if let NativeSrc::FixedLinear(ratio) = src {
            for sample in &mut output {
                advance_source(mixer::advance_ax_phase(frac, ratio), hist);
                let fraction = *frac as i32;
                let weighted =
                    i32::from(hist[0]) * (0x1_0000 - fraction) + i32::from(hist[1]) * fraction;
                *sample = weighted >> 16;
            }
            return Some(output);
        }
        for sample in &mut output {
            let (value, advances) = match src {
                NativeSrc::Cubic(ratio) => {
                    let value = cubic(*hist, *frac as f32 / 65536.0);
                    (value, mixer::advance_ax_phase(frac, ratio))
                }
                NativeSrc::Linear(ratio) => {
                    let value =
                        mixer::interpolate_pcm_f32(hist[1], hist[2], *frac as f32 / 65536.0);
                    (value, mixer::advance_ax_phase(frac, ratio))
                }
                // The reference ignores RATIO and leaves FRAC unchanged in this mode.
                NativeSrc::Unresampled => (hist[2], 1),
                NativeSrc::Polyphase(_, _) | NativeSrc::Direct | NativeSrc::FixedLinear(_) => {
                    unreachable!("handled before interpolation")
                }
            };
            *sample = i32::from(value);
            advance_source(advances, hist);
        }
        Some(output)
    }

    fn pcm_source<'a, const WIDTH: usize>(&self, mem: &'a Mem) -> Option<(u32, &'a [[u8; WIDTH]])> {
        let start = if self.looping {
            self.cur.min(self.loop_addr)
        } else {
            self.cur
        };
        if self.end > 0x1FFF_FFFF / WIDTH as u32 {
            return None;
        }
        let bytes = WIDTH * (self.end - start + 1) as usize;
        let source = mem
            .ram(0x8000_0000 | (start * WIDTH as u32), bytes)?
            .as_chunks::<WIDTH>()
            .0;
        Some((start, source))
    }

    fn forward_pcm_source<'a, const WIDTH: usize>(
        &self,
        mem: &'a Mem,
        fetches: u64,
    ) -> Option<ForwardPcm<'a, WIDTH>> {
        if self.cur > self.end && self.cur < self.loop_addr {
            return None;
        }
        let before = fetches.min(self.pcm_samples_to_end() as u64);
        let after_start = self.loop_addr.max(self.cur);
        Some(ForwardPcm {
            before_start: self.cur,
            before: pcm_span(mem, self.cur, before)?,
            after_start,
            after: pcm_span(mem, after_start, fetches - before)?,
        })
    }

    fn pcm_samples_to_end(&self) -> usize {
        self.end
            .checked_sub(self.cur)
            .map_or(0, |left| left as usize + 1)
    }

    fn advance_forward_pcm<const WIDTH: usize>(
        &mut self,
        source: &ForwardPcm<'_, WIDTH>,
        advances: usize,
        tail: &mut [i16],
        decode: impl Fn([u8; WIDTH]) -> i16,
    ) {
        let until_end = self.pcm_samples_to_end();
        let before = advances.min(until_end);
        let after = advances - before;
        let jumped = until_end != 0 && advances >= until_end;
        let after_cursor = if jumped { self.loop_addr } else { self.cur };

        // Only the last four reads affect the SRC taps, including when one
        // step fetches samples on both sides of the skipped address range.
        let first = advances - tail.len();
        for (sample, offset) in tail.iter_mut().zip(first..) {
            let bytes = if offset < before {
                source.before[(self.cur - source.before_start) as usize + offset]
            } else {
                source.after[(after_cursor - source.after_start) as usize + offset - before]
            };
            *sample = decode(bytes);
        }
        self.cur = if jumped {
            self.restore_loop_registers();
            after_cursor + after as u32
        } else {
            self.cur + advances as u32
        };

        if self.pcm_history {
            // Streaming keeps reads across END. Normal looping resumes from
            // the loop histories and records only samples read after END.
            let recent = if jumped && !self.stream {
                after
            } else {
                advances
            };
            for &sample in &tail[tail.len() - recent.min(2)..] {
                self.record_pcm_read(sample);
            }
        }
    }

    fn advance_pcm<const WIDTH: usize>(
        &mut self,
        start: u32,
        source: &[[u8; WIDTH]],
        advances: usize,
        tail: &mut [i16],
        decode: impl Fn([u8; WIDTH]) -> i16,
    ) {
        if self.ended {
            tail.fill(0);
            return;
        }
        // Source reads outside the retained SRC taps still determine YN1 and YN2.
        let current = (self.cur - start) as usize;
        let next = current + advances;
        let first = next - tail.len();
        // Only offsets past the inclusive end skip the lead-in.
        let wrap = |offset| {
            let loop_index = (self.loop_addr - start) as usize;
            loop_index + (offset - source.len()) % (source.len() - loop_index)
        };
        for (sample, offset) in tail.iter_mut().zip(first..) {
            let bytes = if self.looping && offset >= source.len() {
                source.get(wrap(offset))
            } else {
                source.get(offset)
            };
            *sample = bytes.map_or(0, |&bytes| decode(bytes));
        }
        let history = if next < source.len() {
            self.cur = start + next as u32;
            current..next
        } else if self.looping {
            let cursor = wrap(next);
            self.cur = start + cursor as u32;
            self.restore_loop_registers();
            (self.loop_addr - start) as usize..cursor
        } else {
            self.ended = true;
            self.cur = self.loop_addr;
            current..source.len()
        };
        if self.pcm_history {
            if self.stream && self.looping {
                // A stream keeps the final accelerator reads across any wraps.
                for &sample in &tail[tail.len().saturating_sub(2)..] {
                    self.record_pcm_read(sample);
                }
            } else {
                // Normal loops seed history at the wrap. Finite sources
                // record only actual reads, even when their SRC taps contain zeros.
                let first = history.start.max(history.end.saturating_sub(2));
                for &bytes in &source[first..history.end] {
                    self.record_pcm_read(decode(bytes));
                }
            }
        }
    }

    #[inline]
    fn record_pcm_read(&mut self, sample: i16) {
        self.adpcm.previous = self.adpcm.recent;
        self.adpcm.recent = sample;
    }

    #[inline]
    fn restore_loop_registers(&mut self) {
        if self.format == FMT_ADPCM || (self.pcm_history && self.stream) {
            self.adpcm.predictor_scale = self.loop_pred_scale;
        }
        if !self.stream && (self.format == FMT_ADPCM || self.pcm_history) {
            self.adpcm.recent = self.loop_yn1;
            self.adpcm.previous = self.loop_yn2;
        }
    }

    fn validate_adpcm_source(&self, mem: &Mem, forward_fetches: Option<u64>) -> Option<()> {
        // A header may start a read or loop.
        if self.end > MAX_ADPCM_NIBBLE
            || self.cur & 15 == 1
            || (self.looping && self.loop_addr & 15 == 1)
            // Two minimum taps can overflow the reference's i32 sum.
            || self.coefs.as_chunks::<2>().0.contains(&[i16::MIN; 2])
        {
            return None;
        }
        if let Some(fetches) = forward_fetches {
            return self.validate_forward_adpcm_source(mem, fetches);
        }
        let (start, end) = if self.end & 15 < 2 {
            let (boundary, target) = self.adpcm_header_wrap()?;
            if self.cur >= boundary {
                return None;
            }
            (self.cur.min(target), boundary - 1)
        } else if self.looping {
            // The first block can start in the lead-in before the loop address.
            (self.cur.min(self.loop_addr), self.end)
        } else {
            (self.cur, self.end)
        };
        validate_adpcm_memory(mem, start, end)
    }

    fn validate_forward_adpcm_source(&self, mem: &Mem, fetches: u64) -> Option<()> {
        // A forward target needs an ordinary end exception at a data nibble.
        // Crossing a header-half END follows the existing fallback path.
        if self.end & 15 < 2 || self.loop_addr > MAX_ADPCM_NIBBLE || self.cur > MAX_ADPCM_NIBBLE {
            return None;
        }
        if self.cur > self.end {
            // A previous block has already taken the forward jump. It can
            // continue beyond the old END without eager header reads.
            if self.cur < self.loop_addr {
                return None;
            }
            return validate_forward_adpcm_span(mem, self.cur, fetches, None);
        }

        // A header cursor denotes the first sample of its packed frame.
        let ordinal = |addr: u32| u64::from((addr >> 4) * 14 + (addr & 15).saturating_sub(2));
        let to_end = ordinal(self.end) - ordinal(self.cur) + 1;
        let before_jump = fetches.min(to_end);
        validate_forward_adpcm_span(mem, self.cur, before_jump, Some(self.end))?;
        validate_forward_adpcm_span(mem, self.loop_addr, fetches - before_jump, None)
    }

    fn adpcm_header_wrap(&self) -> Option<(u32, u32)> {
        let boundary = self.end & !15;
        let target = match self.end & 15 {
            0 => self.loop_addr.checked_add(1)?,
            1 => self.loop_addr,
            _ => return None,
        };
        (target & 15 >= 2 && target < boundary).then_some((boundary, target))
    }

    fn read_adpcm_header(&mut self, mem: &Mem) {
        self.adpcm.predictor_scale = u16::from(accel_byte(mem, self.cur >> 1));
        self.cur += 2;
    }

    fn read(&mut self, mem: &Mem) -> i16 {
        if self.ended {
            return 0;
        }
        let at = self.cur;
        let sample = match self.format {
            FMT_ADPCM => {
                if at & 15 == 0 {
                    // Starts, loops and older checkpoints can point to an unread header.
                    self.read_adpcm_header(mem);
                }
                let at = self.cur;
                let byte = accel_byte(mem, at >> 1);
                self.adpcm.decode(&self.coefs, byte, at & 1 != 0)
            }
            FMT_PCM16 => {
                let b = at.wrapping_mul(2);
                i16::from_be_bytes([accel_byte(mem, b), accel_byte(mem, b + 1)])
            }
            FMT_PCM8 => pcm8_sample(accel_byte(mem, at)),
            _ => 0,
        };
        if self.pcm_history {
            self.record_pcm_read(sample);
        }
        let at = self.cur;
        if at == self.end {
            // The accelerator always goes back to the loop address; the
            // microcode then stops a voice that does not loop. NW4R relies on
            // this: a one-shot's loop address is its zero buffer, and it
            // counts the sound finished once the voice's address is there.
            self.cur = self.loop_addr;
            if self.looping {
                self.restore_loop_registers();
            } else {
                self.ended = true;
            }
        } else {
            self.cur = at.wrapping_add(1);
            if self.cur & 15 == 0 && self.format == FMT_ADPCM && at < self.end {
                match self.adpcm_header_wrap() {
                    Some((boundary, target)) if self.cur == boundary => {
                        // The accelerator changes address without an end exception
                        // or reading the next predictor header.
                        self.cur = target;
                    }
                    _ if self.end - self.cur >= 2 => self.read_adpcm_header(mem),
                    _ => (),
                }
            }
        }
        sample
    }
}

fn pcm_span<const WIDTH: usize>(mem: &Mem, start: u32, samples: u64) -> Option<&[[u8; WIDTH]]> {
    const PHYSICAL_SIZE: u64 = 0x2000_0000;
    let start = u64::from(start) * WIDTH as u64;
    let bytes = samples.checked_mul(WIDTH as u64)?;
    if start >= PHYSICAL_SIZE || start.checked_add(bytes)? > PHYSICAL_SIZE {
        return None;
    }
    if bytes == 0 {
        return Some(&[]);
    }
    Some(
        mem.ram(0x8000_0000 | start as u32, bytes as usize)?
            .as_chunks::<WIDTH>()
            .0,
    )
}

fn validate_adpcm_memory(mem: &Mem, start: u32, end: u32) -> Option<()> {
    let start_byte = start >> 1;
    let bytes = ((end >> 1) - start_byte + 1) as usize;
    mem.ram(0x8000_0000 | start_byte, bytes)?;
    Some(())
}

fn validate_forward_adpcm_span(
    mem: &Mem,
    cursor: u32,
    fetches: u64,
    eager_until: Option<u32>,
) -> Option<()> {
    if fetches == 0 {
        return Some(());
    }
    let position = u64::from((cursor & 15).saturating_sub(2)) + fetches - 1;
    let mut last = u64::from(cursor & !15) + (position / 14) * 16 + 2 + position % 14;
    // AX reads a subsequent frame header eagerly when the last fetch was
    // followed by another frame before END, even if no sample is requested.
    if last & 15 == 15 && eager_until.is_some_and(|end| last < u64::from(end)) {
        last += 1;
    }
    let last = u32::try_from(last)
        .ok()
        .filter(|&nibble| nibble <= MAX_ADPCM_NIBBLE)?;
    validate_adpcm_memory(mem, cursor, last)
}

/// 4-point cubic (Catmull-Rom) between `h[1]` and `h[2]` at `t` in [0, 1).
fn cubic(h: [i16; 4], t: f32) -> i16 {
    let [a, b, c, d] = h.map(f32::from);
    let v =
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
    // The float-to-i16 conversion saturates after rounding.
    v.round() as i16
}

/// Accumulates fixed-point filter taps before the filter's output conversion.
#[inline]
fn filter_sum<const N: usize>(coefficients: [i64; N], samples: [i32; N]) -> i64 {
    coefficients
        .into_iter()
        .zip(samples)
        .map(|(c, x)| c * i64::from(x))
        .sum()
}

/// One-pole Q15 filter with signed feedback and signed 16-bit history.
#[inline]
fn low_pass_sample(sample: i32, history: i16, a0: u16, b0: i16) -> i16 {
    let sum = i64::from(a0) * i64::from(sample) + i64::from(b0) * i64::from(history);
    (sum >> 15).clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
}

/// Rounds the Q14 sum to nearest-even as DSP CLRL does, then saturates to signed 16-bit.
#[inline]
fn biquad_sample(sum: i64) -> i16 {
    let odd = (sum >> 14) & 1;
    let rounded = (sum + 0x1fff + odd) >> 14;
    rounded.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
}

/// AXWii command volume advances before each sample of the frame.
fn ramp(from: u16, to: u16) -> [i32; FRAME] {
    if from == to {
        return [i32::from(to); FRAME];
    }
    let mut volume = f32::from(from);
    let step = (f32::from(to) - volume) / FRAME as f32;
    std::array::from_fn(|_| {
        volume += step;
        volume as i32
    })
}

/// Bus buffers: L, R, S of main, aux A, aux B, aux C.
type Buses = [[[i32; FRAME]; 3]; 4];

pub struct Ax {
    buses: Buses,
    remote_coefficients: Option<polyphase::Coefficients>,
    remote_src_blocks: u64,
    native_polyphase_coefficients: Option<polyphase::Coefficients>,
    native_polyphase_src_blocks: u64,
    native_linear_pcm8: bool,
    native_linear_pcm8_blocks: u64,
    native_linear_pcm16: bool,
    native_linear_pcm16_blocks: u64,
    native_linear_adpcm: bool,
    native_linear_adpcm_blocks: u64,
    native_cubic_src: bool,
    native_cubic_src_blocks: u64,
    native_direct_src2: bool,
    native_direct_src2_blocks: u64,
    native_fixed_src1: bool,
    native_fixed_src1_blocks: u64,
    /// The output command's last volume and the aux returns' (for ramps).
    pub last_main_volume: u16,
    pub last_aux_volume: [u16; 3],
    /// Release blocks still due after a compressor attack.
    pub(crate) compressor_release: u16,
    /// Mix the aux buses back after the CPU's effect callbacks. Off while
    /// `hle-os` answers those callbacks at once: their buffers then hold
    /// the dry signal, and mixing it back would double it 3 ms late.
    pub aux_return: bool,
    /// One-shot voices that played to their end.
    pub voices_ended: u64,
    pub frames: u64,
    /// The player's volumes for music, sound effects and menu sounds
    /// ([`Kind`]), Q15: 0x8000 leaves a voice as the game mixes it. While
    /// all three are 0x8000 no voice is looked at and the mix is the game's
    /// own, bit for bit.
    pub gains: [u16; 3],
}

impl Default for Ax {
    fn default() -> Self {
        Self {
            buses: [[[0; FRAME]; 3]; 4],
            remote_coefficients: None,
            remote_src_blocks: 0,
            native_polyphase_coefficients: None,
            native_polyphase_src_blocks: 0,
            native_linear_pcm8: false,
            native_linear_pcm8_blocks: 0,
            native_linear_pcm16: false,
            native_linear_pcm16_blocks: 0,
            native_linear_adpcm: false,
            native_linear_adpcm_blocks: 0,
            native_cubic_src: false,
            native_cubic_src_blocks: 0,
            native_direct_src2: false,
            native_direct_src2_blocks: 0,
            native_fixed_src1: false,
            native_fixed_src1_blocks: 0,
            last_main_volume: 0x8000,
            last_aux_volume: [0x8000; 3],
            compressor_release: 0,
            aux_return: false,
            voices_ended: 0,
            frames: 0,
            gains: [0x8000; 3],
        }
    }
}

/// What a voice plays, for the volume sliders.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Music = 0,
    Effects = 1,
    Menu = 2,
}

/// The way from an AX voice to the sound it plays, through `nw4r::snd`
/// (USA rev 1 addresses, after WitherBlitz's NSMB-Wii-Recompilation's
/// `ax_voice_tags`): each level's callback is checked before its data is
/// trusted, and a voice whose chain doesn't hold is told apart by the
/// mixer's own rule (a stream is music, the rest effects).
struct VoiceTags {
    /// `__AXPB` (the DSP's parameter blocks), `__AXVPB` (the CPU's voices)
    /// and the voice count.
    pbs: u32,
    vpbs: u32,
    count: u32,
    /// The sound archive player's sound players and their count.
    players: u32,
    player_count: u32,
    /// The callbacks below, at the running version's addresses.
    callbacks: [u32; 6],
}

impl VoiceTags {
    const AX_PB: E1 = E1(0x8042_A608);
    const AX_VPB: E1 = E1(0x8042_A610);
    const AX_MAX_VOICES: E1 = E1(0x8042_A614);
    const PB_SIZE: u32 = 0x140;
    const VPB_SIZE: u32 = 0x168;
    /// `AxVoice::VoiceCallback` (VPB +0x10; +0x14 the AxVoice).
    const AX_VOICE_CALLBACK: E1 = E1(0x8026_26F0);
    /// `Voice::AxVoiceCallbackFunc` (AxVoice +0x38; +0x3C the Voice).
    const VOICE_AX_CALLBACK: E1 = E1(0x8028_1EF0);
    /// The Voice's player callback (+0x94; +0x98 its data).
    const STRM_VOICE_CALLBACK: E1 = E1(0x8027_EEF0);
    const CHANNEL_VOICE_CALLBACK: E1 = E1(0x8026_8910);
    /// The Channel's callback (+0xC0; +0xC4 its data).
    const WSD_CHANNEL_CALLBACK: E1 = E1(0x8028_5500);
    const SEQ_CHANNEL_CALLBACK: E1 = E1(0x8027_3B50);
    /// `SndAudioMgr::sInstance`; +0x5BC its SoundArchivePlayer, whose +0x3C
    /// is the sound-player count and +0x40 the array (0x64 bytes each).
    const SND_AUDIO_MGR: E1 = E1(0x8042_A488);
    /// Players 16-21 play music (`PLAYER_BGM_*`).
    const MUSIC_PLAYERS: std::ops::RangeInclusive<u32> = 16..=21;

    fn read(mem: &Mem) -> Option<Self> {
        let manager = r32(mem, Self::SND_AUDIO_MGR.va());
        let archive = if manager == 0 {
            0
        } else {
            r32(mem, manager + 0x5BC)
        };
        if archive == 0 {
            return None;
        }
        let callbacks = [
            Self::AX_VOICE_CALLBACK,
            Self::VOICE_AX_CALLBACK,
            Self::STRM_VOICE_CALLBACK,
            Self::CHANNEL_VOICE_CALLBACK,
            Self::WSD_CHANNEL_CALLBACK,
            Self::SEQ_CHANNEL_CALLBACK,
        ]
        .map(E1::va);
        let tags = Self {
            pbs: r32(mem, Self::AX_PB.va()),
            vpbs: r32(mem, Self::AX_VPB.va()),
            count: r32(mem, Self::AX_MAX_VOICES.va()).min(MAX_VOICES as u32),
            players: r32(mem, archive + 0x40),
            player_count: r32(mem, archive + 0x3C),
            callbacks,
        };
        (archive != 0 && tags.vpbs != 0 && tags.players != 0).then_some(tags)
    }

    /// What the voice whose parameter block is at `pb_addr` plays.
    fn kind(&self, mem: &Mem, pb_addr: u32, stream: bool) -> Kind {
        let own_rule = if stream { Kind::Music } else { Kind::Effects };
        let (pb, base) = (pb_addr & 0x1FFF_FFFF, self.pbs & 0x1FFF_FFFF);
        if pb < base
            || (pb - base) % Self::PB_SIZE != 0
            || (pb - base) / Self::PB_SIZE >= self.count
        {
            return own_rule;
        }
        let index = (pb - base) / Self::PB_SIZE;
        let vpb = self.vpbs + index * Self::VPB_SIZE;
        if r32(mem, vpb + 0x18) != index {
            return own_rule;
        }
        match self.owner(mem, vpb) {
            Some((id, player))
                if player == 0
                    || player == 11
                    || (player == 1
                        && matches!(id, 160..=163 | 1498..=1500 | 1615..=1617 | 1672..=1675 | 1678..=1680)) =>
            {
                Kind::Menu
            }
            Some((_, player)) if Self::MUSIC_PLAYERS.contains(&player) => Kind::Music,
            Some(_) => Kind::Effects,
            None => own_rule,
        }
    }

    /// The sound playing on the voice at `vpb`: its id and sound player.
    fn owner(&self, mem: &Mem, vpb: u32) -> Option<(u32, u32)> {
        let nonzero = |v: u32| (v != 0).then_some(v);
        let [ax_voice_callback, voice_ax_callback, strm, channel, wsd, seq] = self.callbacks;
        if r32(mem, vpb + 0x10) != ax_voice_callback {
            return None;
        }
        let ax_voice = nonzero(r32(mem, vpb + 0x14))?;
        if r32(mem, ax_voice + 0x38) != voice_ax_callback {
            return None;
        }
        let voice = nonzero(r32(mem, ax_voice + 0x3C))?;
        let (callback, data) = (r32(mem, voice + 0x94), nonzero(r32(mem, voice + 0x98))?);
        let player_object = match callback {
            // The data is one of the StrmPlayer's channels (+0xB58, 0x38
            // each, +4 the Voice): the one whose player then checks out.
            _ if callback == strm => {
                return (0..8u32).find_map(|channel| {
                    let player = data.checked_sub(0xB58 + channel * 0x38)?;
                    let channels = r32(mem, player + 0x80C);
                    (channel < channels && channels <= 8 && r32(mem, data + 4) == voice)
                        .then(|| self.sound_of(mem, player))
                        .flatten()
                });
            }
            _ if callback == channel => match r32(mem, data + 0xC0) {
                c if c == wsd => r32(mem, data + 0xC4),
                c if c == seq => r32(mem, r32(mem, data + 0xC4) + 0xC4),
                _ => return None,
            },
            _ => return None,
        };
        self.sound_of(mem, player_object)
    }

    /// The sound whose StrmPlayer, WsdPlayer or SeqPlayer is at `object`
    /// (+0x110 of the sound): its id (+0x9C) and which of the archive's
    /// sound players (+0x10) it plays on.
    fn sound_of(&self, mem: &Mem, object: u32) -> Option<(u32, u32)> {
        let sound = object.checked_sub(0x110)?;
        let player = r32(mem, sound + 0x10).checked_sub(self.players)?;
        (player % 0x64 == 0 && player / 0x64 < self.player_count)
            .then(|| (r32(mem, sound + 0x9C), player / 0x64))
    }
}

#[cfg(test)]
fn r16(mem: &Mem, a: u32) -> u16 {
    mem.ram(a, 2)
        .map_or(0, |b| u16::from_be_bytes([b[0], b[1]]))
}

fn r32(mem: &Mem, a: u32) -> u32 {
    mem.ram(a, 4)
        .map_or(0, |b| u32::from_be_bytes(b.try_into().unwrap()))
}

fn upload_planes(mem: &mut Mem, address: u32, planes: &[&[i32; FRAME]]) {
    if let Some(bytes) = mem.ram_mut(address, planes.len() * FRAME * 4) {
        for (word, sample) in bytes
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(planes.iter().flat_map(|plane| plane.iter()))
        {
            *word = sample.to_be_bytes();
        }
    }
}

fn studio_ramp<const N: usize>(record: &[u8; 6]) -> [i32; N] {
    let [a, b, c, d, e, f] = *record;
    let start = i32::from_be_bytes([a, b, c, d]);
    if start == 0 {
        return [0; N];
    }
    let step = i32::from(i16::from_be_bytes([e, f]));
    std::array::from_fn(|i| start.wrapping_add(i as i32 * step))
}

fn output_remote(mem: &mut Mem, addresses: [u32; 4], samples: &remote::Buses) {
    for (address, plane) in addresses.into_iter().zip(samples.iter().step_by(2)) {
        if address == 0 || address & 1 != 0 {
            continue;
        }
        let Some(bytes) = mem.ram_mut(address, 2 * remote::FRAME_SAMPLES) else {
            continue;
        };
        for (word, &sample) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(plane) {
            let sample = sample.clamp(i16::MIN.into(), i16::MAX.into()) as i16;
            *word = sample.to_be_bytes();
        }
    }
}

fn supported_remote_list(mem: &Mem, mut addr: u32) -> bool {
    let mut starts = [0usize; MAX_VOICES];
    for i in 0..MAX_VOICES {
        if addr == 0 {
            return true;
        }
        let Some(bytes) = mem.ram(addr, pb::SIZE) else {
            return false;
        };
        // Use the backing RAM addresses so cached and uncached mirrors
        // cannot alias another PB's fields during remote writeback.
        let start = bytes.as_ptr().addr();
        if starts[..i]
            .iter()
            .any(|&other| start.abs_diff(other) < pb::SIZE)
        {
            return false;
        }
        starts[i] = start;
        let p = Pb::read_from(bytes);
        if p.get(pb::RUNNING) == 1 && p.get(pb::REMOTE) != 0 && p.get(pb::REMOTE_FILTER) > 2 {
            return false;
        }
        addr = p.get32(pb::NEXT);
    }
    addr == 0
}

impl Ax {
    /// Configures the remote SRC from a 4096-byte big-endian DSP
    /// coefficient image. Supply the same image when resuming playback.
    /// `None` disables the opt-in. An invalid size returns false and preserves
    /// the current configuration.
    pub fn set_remote_dsp_coefficients(&mut self, image: Option<&[u8]>) -> bool {
        polyphase::Coefficients::configure(&mut self.remote_coefficients, image)
    }

    /// Counts active voice blocks through the configured remote SRC.
    pub fn remote_src_blocks(&self) -> u64 {
        self.remote_src_blocks
    }

    /// Enables main AX polyphase SRC with a 4096-byte big-endian DSP coefficient image.
    /// Supply the same image when resuming a checkpoint. `None` disables the
    /// opt-in. An invalid size returns false and preserves the previous image.
    pub fn set_native_polyphase_src(&mut self, image: Option<&[u8]>) -> bool {
        polyphase::Coefficients::configure(&mut self.native_polyphase_coefficients, image)
    }

    /// Counts voice blocks rendered with one of the supplied coefficient banks.
    pub fn native_polyphase_src_blocks(&self) -> u64 {
        self.native_polyphase_src_blocks
    }

    /// Opts into native source-frame preparation for eligible linear and no-SRC PCM8 voices.
    pub fn set_native_linear_pcm8(&mut self, enabled: bool) {
        self.native_linear_pcm8 = enabled;
    }

    /// Counts PCM8 voice blocks prepared through the opt-in route.
    pub fn native_linear_pcm8_blocks(&self) -> u64 {
        self.native_linear_pcm8_blocks
    }

    /// Opts into native source-frame preparation for eligible linear and no-SRC PCM16 voices.
    pub fn set_native_linear_pcm16(&mut self, enabled: bool) {
        self.native_linear_pcm16 = enabled;
    }

    /// Counts PCM16 voice blocks prepared through the opt-in route.
    pub fn native_linear_pcm16_blocks(&self) -> u64 {
        self.native_linear_pcm16_blocks
    }

    /// Opts into native source-frame preparation for eligible linear and no-SRC ADPCM voices.
    pub fn set_native_linear_adpcm(&mut self, enabled: bool) {
        self.native_linear_adpcm = enabled;
    }

    /// Counts ADPCM voice blocks prepared through the opt-in route.
    pub fn native_linear_adpcm_blocks(&self) -> u64 {
        self.native_linear_adpcm_blocks
    }

    /// Opts supported PCM8, PCM16 and ADPCM cubic voices into native source
    /// preparation using the port's existing Catmull–Rom interpolation.
    pub fn set_native_cubic_src(&mut self, enabled: bool) {
        self.native_cubic_src = enabled;
    }

    /// Counts cubic voice blocks prepared through the opt-in route.
    pub fn native_cubic_src_blocks(&self) -> u64 {
        self.native_cubic_src_blocks
    }

    /// Opts eligible SRC2 voices into direct accelerator reads.
    pub fn set_native_direct_src2(&mut self, enabled: bool) {
        self.native_direct_src2 = enabled;
    }

    /// Counts blocks rendered through the direct SRC2 route.
    pub fn native_direct_src2_blocks(&self) -> u64 {
        self.native_direct_src2_blocks
    }

    /// Opts eligible SRC1 voices into post-fetch, signed Q16 interpolation.
    pub fn set_native_fixed_src1(&mut self, enabled: bool) {
        self.native_fixed_src1 = enabled;
    }

    /// Counts blocks rendered through the fixed-point SRC1 route.
    pub fn native_fixed_src1_blocks(&self) -> u64 {
        self.native_fixed_src1_blocks
    }

    /// Runs the command list at `list`.
    pub fn frame(&mut self, list: u32, mem: &mut Mem) {
        self.frame_with_word_count(list, None, mem);
    }

    /// Drops the outgoing task's working mix before a fresh AX upload.
    pub(crate) fn reset_task_mix(&mut self) {
        self.buses = [[[0; FRAME]; 3]; 4];
        self.last_main_volume = 0x8000;
        self.last_aux_volume = [0x8000; 3];
        self.compressor_release = 0;
    }

    pub(crate) fn has_working_mix(&self) -> bool {
        self.buses
            .iter()
            .flatten()
            .flatten()
            .any(|&sample| sample != 0)
    }

    pub(crate) fn snap_working_mix(&mut self, s: &mut Snap, present: bool) {
        if present {
            guest_mem::snap!(s; self.buses);
        } else if s.loading() {
            self.buses = [[[0; FRAME]; 3]; 4];
        }
    }

    /// Runs the command words copied from guest RAM at the pending AX advance.
    /// Older checkpoints did not record the length and retain the command cap.
    /// Returns the number of completed stereo output commands.
    pub(crate) fn frame_with_word_count(
        &mut self,
        list: u32,
        count: Option<u16>,
        mem: &mut Mem,
    ) -> usize {
        self.frames += 1;
        let bytes = match count.map(usize::from) {
            Some(count) if count < MAIL_COMMAND_CAPACITY => mem.ram(list, count * 2),
            Some(_) => None,
            None => mem
                .ram_to_bank_end(list)
                .map(|tail| &tail[..tail.len().min(LEGACY_MAX_WORDS * 2)]),
        };
        let Some(bytes) = bytes else {
            return 0;
        };
        let (encoded, _) = bytes.as_chunks::<2>();
        let mut words = [0; LEGACY_MAX_WORDS];
        let copied = &mut words[..encoded.len()];
        for (word, &bytes) in copied.iter_mut().zip(encoded) {
            *word = u16::from_be_bytes(bytes);
        }

        let mut remaining = &*copied;
        let mut remotes = None;
        let mut outputs = 0;
        for _ in 0..AX_FRAME_COMMANDS {
            let Some((&cmd, operands)) = remaining.split_first() else {
                break;
            };
            // 0x0E ends the list. Unknown opcodes also stop dispatch.
            let Some(&count) = COMMAND_OPERANDS.get(usize::from(cmd)) else {
                break;
            };
            let Some((operands, next)) = operands.split_at_checked(count) else {
                break;
            };
            let arg = |i| operands[i];
            let addr = |i| u32::from(arg(i)) << 16 | u32::from(arg(i + 1));
            match cmd {
                0x00 => {
                    remotes = self.setup_studio(mem, addr(0));
                }
                0x01 | 0x02 => {
                    let a = addr(0);
                    self.add_to_lr(mem, a, cmd == 0x02);
                }
                0x03 => {
                    self.add_sub_to_lr(mem, addr(0));
                }
                0x04 => {
                    self.process(mem, addr(0), &mut remotes);
                }
                0x05..=0x07 => {
                    let (volume, write, read) = (arg(0), addr(1), addr(3));
                    self.mix_aux(mem, usize::from(cmd - 0x05), volume, write, read);
                }
                0x08 | 0x09 => {
                    let addresses = std::array::from_fn(|i| addr(1 + 2 * i));
                    self.mix_aux_dpl2(mem, usize::from(cmd - 0x08), arg(0), addresses);
                }
                0x0A => {
                    self.compress(mem, arg(0), arg(1), addr(2));
                }
                0x0B | 0x0C => {
                    let (volume, surround, lr) = (arg(0), addr(1), addr(3));
                    outputs += usize::from(self.output(mem, volume, surround, lr, cmd == 0x0C));
                }
                0x0D => {
                    if let Some(samples) = &remotes {
                        output_remote(mem, std::array::from_fn(|i| addr(2 * i)), samples);
                    }
                }
                _ => unreachable!("command operand count was checked"),
            }
            remaining = next;
        }
        outputs
    }

    fn setup_studio(&mut self, mem: &Mem, address: u32) -> Option<remote::Buses> {
        // __AXPrintStudio publishes twelve main/aux L/R/S records followed by
        // eight remote records. Each holds a signed 32-bit start and 16-bit step.
        let Some(table) = mem.ram(address, 20 * 6).filter(|_| address != 0) else {
            self.buses = [[[0; FRAME]; 3]; 4];
            return None;
        };
        let (records, _) = table.as_chunks::<6>();
        for (plane, record) in self.buses.iter_mut().flatten().zip(records) {
            *plane = studio_ramp(record);
        }
        Some(std::array::from_fn(|i| studio_ramp(&records[12 + i])))
    }

    /// Mixes one surround plane into main L/R, with inverted phase on L in mode 1.
    fn add_to_lr(&mut self, mem: &Mem, addr: u32, invert_left: bool) {
        let Some(b) = mem.ram(addr, FRAME * 4) else {
            return;
        };
        let [left, right, _] = &mut self.buses[0];
        for (i, &word) in b.as_chunks::<4>().0.iter().enumerate() {
            let sample = i32::from_be_bytes(word);
            left[i] = if invert_left {
                left[i].wrapping_sub(sample)
            } else {
                left[i].wrapping_add(sample)
            };
            right[i] = right[i].wrapping_add(sample);
        }
    }

    fn add_sub_to_lr(&mut self, mem: &Mem, addr: u32) {
        let Some(feedback) = mem.ram(addr, 2 * FRAME * 4) else {
            return;
        };
        let (left, right) = feedback.as_chunks::<4>().0.split_at(FRAME);
        for (i, (&left, &right)) in left.iter().zip(right).enumerate() {
            self.buses[0][0][i] = self.buses[0][0][i].wrapping_add(i32::from_be_bytes(left));
            self.buses[0][1][i] = self.buses[0][1][i].wrapping_sub(i32::from_be_bytes(right));
        }
    }

    fn process(&mut self, mem: &mut Mem, head: u32, remotes: &mut Option<remote::Buses>) {
        let tags = if self.gains == [0x8000; 3] {
            None
        } else {
            VoiceTags::read(mem)
        };
        let remote_configured = self.remote_coefficients.is_some();
        // Verify all remote producers before updating any remote voice state.
        if remote_configured && remotes.is_some() && !supported_remote_list(mem, head) {
            *remotes = None;
        }
        let mut addr = head;
        for _ in 0..MAX_VOICES {
            if addr == 0 {
                break;
            }
            let Some(mut p) = read_pb(mem, addr) else {
                break;
            };
            if p.get(pb::RUNNING) == 1 {
                if !remote_configured && p.get(pb::REMOTE) != 0 {
                    *remotes = None;
                }
                let gain = match &tags {
                    Some(t) => self.gains[t.kind(mem, addr, p.get(pb::IS_STREAM) != 0) as usize],
                    None if self.gains == [0x8000; 3] => 0x8000,
                    // The sound library isn't up yet: the mixer's own rule.
                    None => {
                        self.gains[if p.get(pb::IS_STREAM) != 0 {
                            Kind::Music
                        } else {
                            Kind::Effects
                        } as usize]
                    }
                };
                if self.voice(mem, &mut p, gain, remotes) {
                    self.voices_ended += 1;
                }
                write_pb(mem, addr, &p);
            }
            addr = p.get32(pb::NEXT);
        }
        if addr != 0 {
            *remotes = None;
        }
    }

    /// One frame of one running voice, at the player's `gain` (Q15) for
    /// what it plays; true if a one-shot voice ended.
    fn voice(
        &mut self,
        mem: &Mem,
        p: &mut Pb,
        gain: u16,
        remotes: &mut Option<remote::Buses>,
    ) -> bool {
        let mut acc = Accel::load(p);
        let ratio = p.get32(pb::RATIO);
        let src = p.get(pb::SRC_TYPE);
        let mut frac = u32::from(p.get(pb::FRAC));
        let mut hist: [i16; 4] = std::array::from_fn(|i| p.get_i(pb::LAST_SAMPLES + 2 * i as u32));
        let mc = p.get32(pb::MIXER_CONTROL);
        let fixed_src1 = src == 1 && self.native_fixed_src1;
        let direct_src2 = src == 2 && self.native_direct_src2;
        let native_format = match acc.format {
            FMT_PCM8 => self.native_linear_pcm8,
            FMT_PCM16 => self.native_linear_pcm16,
            FMT_ADPCM => self.native_linear_adpcm,
            _ => false,
        };
        // Source preparation feeds the shared filters and bus mixer below.
        let supported_bus_control = mc & !BUS_CONTROL_MASK == 0;
        let polyphase = if src == 0 && supported_bus_control {
            self.native_polyphase_coefficients
                .as_ref()
                .and_then(|coefficients| coefficients.bank(p.get(pb::SRC_COEF_SELECT)))
                .and_then(|bank| {
                    acc.native_source_frame(
                        mem,
                        NativeSrc::Polyphase(ratio, bank),
                        &mut frac,
                        &mut hist,
                    )
                })
        } else {
            None
        };
        let prepared = if polyphase.is_none() && supported_bus_control {
            let preparation = match src {
                0 if self.native_cubic_src => Some(NativeSrc::Cubic(ratio)),
                1 if fixed_src1 => Some(NativeSrc::FixedLinear(ratio)),
                1 if native_format => Some(NativeSrc::Linear(ratio)),
                2 if direct_src2 => Some(NativeSrc::Direct),
                2 if native_format => Some(NativeSrc::Unresampled),
                _ => None,
            };
            preparation.and_then(|preparation| {
                acc.native_source_frame(mem, preparation, &mut frac, &mut hist)
            })
        } else {
            None
        };
        let mut s = if let Some(samples) = polyphase {
            self.native_polyphase_src_blocks += 1;
            samples
        } else if let Some(prepared) = prepared {
            if fixed_src1 {
                self.native_fixed_src1_blocks += 1;
            } else if direct_src2 {
                self.native_direct_src2_blocks += 1;
            } else {
                match (src, acc.format) {
                    (0, _) => self.native_cubic_src_blocks += 1,
                    (_, FMT_PCM8) => self.native_linear_pcm8_blocks += 1,
                    (_, FMT_PCM16) => self.native_linear_pcm16_blocks += 1,
                    (_, FMT_ADPCM) => self.native_linear_adpcm_blocks += 1,
                    _ => unreachable!(),
                }
            }
            prepared
        } else {
            let mut samples = [0; FRAME];
            for out in &mut samples {
                let t = frac as f32 / 65536.0;
                *out = i32::from(match src {
                    0 => cubic(hist, t),
                    1 => mixer::interpolate_pcm_f32(hist[1], hist[2], t),
                    _ => hist[2],
                });
                frac += if src >= 2 { 0x1_0000 } else { ratio };
                while frac >= 0x1_0000 {
                    hist.rotate_left(1);
                    hist[3] = acc.read(mem);
                    frac -= 0x1_0000;
                }
            }
            samples
        };
        acc.store(p);
        p.set(pb::FRAC, frac as u16);
        for (i, h) in hist.iter().enumerate() {
            p.set(pb::LAST_SAMPLES + 2 * i as u32, *h as u16);
        }

        // The Wii envelope uses an unsigned Q15 gain and signed PCM saturation.
        let (mut vol, delta) = (p.get(pb::VOL_ENV), p.get(pb::VOL_ENV + 2));
        for v in s.iter_mut() {
            *v = ((*v * i32::from(vol)) >> 15).clamp(i32::from(i16::MIN), i32::from(i16::MAX));
            vol = vol.wrapping_add(delta);
        }
        p.set(pb::VOL_ENV, vol);
        if gain != 0x8000 {
            for v in s.iter_mut() {
                *v = (*v * i32::from(gain)) >> 15;
            }
        }

        if p.get(pb::LPF) != 0 {
            let mut history = p.get_i(pb::LPF + 2);
            let a0 = p.get(pb::LPF + 4);
            let b0 = p.get_i(pb::LPF + 6);
            for v in s.iter_mut() {
                history = low_pass_sample(*v, history, a0, b0);
                *v = i32::from(history);
            }
            p.set(pb::LPF + 2, history as u16);
        }
        // Biquad, Q14 coefficients with the feedback terms added (NSMBW's
        // high-pass: b = 0.84, -1.68, 0.84; a = 1.765, -0.799).
        if p.get(pb::BIQUAD) != 0 {
            let g = |k: u32| i32::from(p.get_i(pb::BIQUAD + 2 * k));
            let (mut x1, mut x2, mut y1, mut y2) = (g(1), g(2), g(3), g(4));
            let coefficients = [g(5), g(6), g(7), g(8), g(9)].map(i64::from);
            for v in s.iter_mut() {
                let sum = filter_sum(coefficients, [*v, x1, x2, y1, y2]);
                let y = i32::from(biquad_sample(sum));
                (x2, x1, y2, y1) = (x1, *v, y1, y);
                *v = y;
            }
            for (k, v) in [(1, x1), (2, x2), (3, y1), (4, y2)] {
                p.set(pb::BIQUAD + 2 * k, v as u16);
            }
        }

        // The buses, with per-sample volume ramps.
        for (bus, &bit) in BUS_BITS.iter().enumerate() {
            for (ch, output) in self.buses[bus].iter_mut().enumerate() {
                let (enable, ramp_bit) = match ch {
                    0 => (bit, bit + 2),
                    1 => (bit + 1, bit + 2),
                    _ => (bit + 3, bit + 4),
                };
                let dpop = pb::DPOP + 2 * (4 * ch + bus) as u32;
                let ramping = mc & (1 << ramp_bit) != 0;
                if !ramping && mc & (1 << enable) == 0 {
                    // The guest later fades the last contribution of every route.
                    p.set(dpop, 0);
                    continue;
                }
                // Volume word index: L/R pairs per bus first, then S per bus.
                let vi = if ch < 2 {
                    4 * bus + 2 * ch
                } else {
                    16 + 2 * bus
                };
                let vaddr = pb::MIXER + 2 * vi as u32;
                let mut vol = p.get(vaddr);
                let delta = if ramping { p.get(vaddr + 2) } else { 0 };
                let last = mixer::mix_mono_q15(output, &s, &mut vol, delta);
                p.set(vaddr, vol);
                p.set(dpop, last as u16);
            }
        }

        if p.get(pb::REMOTE) != 0 {
            // The remote converter always uses the first bank.
            let bank = self
                .remote_coefficients
                .as_ref()
                .and_then(|image| image.bank(0));
            if let (Some(buses), Some(bank)) = (remotes.as_mut(), bank) {
                if bank.mix_voice(&s, p, buses) {
                    self.remote_src_blocks += 1;
                } else {
                    *remotes = None;
                }
            }
        }

        if acc.ended {
            p.set(pb::RUNNING, 0);
            return true;
        }
        false
    }

    /// Aux bus `aux` (A, B, C) to the CPU at `write`; with
    /// [`Ax::aux_return`], what the effect callback left at `read` mixed into
    /// main at `volume`.
    #[allow(clippy::needless_range_loop)] // samples index the ramp and the guest buffer together
    fn mix_aux(&mut self, mem: &mut Mem, aux: usize, volume: u16, write: u32, read: u32) {
        let bus = aux + 1;
        if write != 0 {
            if let Some(b) = mem.ram_mut(write, 3 * FRAME * 4) {
                for ch in 0..3 {
                    for i in 0..FRAME {
                        let at = 4 * (ch * FRAME + i);
                        b[at..at + 4].copy_from_slice(&self.buses[bus][ch][i].to_be_bytes());
                    }
                }
            }
        }
        let r = ramp(self.last_aux_volume[aux], volume);
        self.last_aux_volume[aux] = volume;
        if !self.aux_return {
            return;
        }
        let Some(b) = mem.ram(read, 3 * FRAME * 4) else {
            return;
        };
        for ch in 0..3 {
            for i in 0..FRAME {
                let at = 4 * (ch * FRAME + i);
                let v = i64::from(i32::from_be_bytes(b[at..at + 4].try_into().unwrap()));
                let dest = &mut self.buses[0][ch][i];
                *dest = dest.wrapping_add(((v * i64::from(r[i])) >> 15) as i32);
            }
        }
    }

    fn mix_aux_dpl2(&mut self, mem: &mut Mem, aux: usize, volume: u16, addresses: [u32; 6]) {
        let [send, fourth, left, right, surround, aux_c_left] = addresses;
        let [l, r, s] = &self.buses[aux + 1];
        upload_planes(mem, send, &[l, r, s]);
        // Aux C right feeds A's fourth channel, and Aux C surround feeds B's.
        upload_planes(mem, fourth, &[&self.buses[3][aux + 1]]);

        let gain = ramp(self.last_aux_volume[aux], volume);
        self.last_aux_volume[aux] = volume;
        if !self.aux_return {
            return;
        }
        for ((bus, channel), address) in [
            ((0, 0), left),
            ((0, 1), right),
            ((0, 2), surround),
            ((3, 0), aux_c_left),
        ] {
            let Some(data) = mem.ram(address, FRAME * 4) else {
                continue;
            };
            for (i, (&word, &gain)) in data.as_chunks::<4>().0.iter().zip(&gain).enumerate() {
                let sample = i32::from_be_bytes(word);
                // Downloads reuse the aux left plane as the transfer buffer.
                self.buses[aux + 1][0][i] = sample;
                let dest = &mut self.buses[bus][channel][i];
                *dest = dest.wrapping_add(((i64::from(sample) * i64::from(gain)) >> 15) as i32);
            }
        }
    }

    fn compress(&mut self, mem: &Mem, threshold: u16, release: u16, table: u32) {
        if release > MAX_COMPRESSOR_RELEASE {
            return;
        }
        let triggered = self.buses[0][..2]
            .iter()
            .flatten()
            .any(|sample| sample.unsigned_abs() > u32::from(threshold));
        let (row, next_release) = if triggered {
            (usize::from(self.compressor_release), release)
        } else if let Some(next) = self.compressor_release.checked_sub(1) {
            // Release ramps immediately follow the eleven attack ramps.
            (usize::from(MAX_COMPRESSOR_RELEASE + 1 + next), next)
        } else {
            return;
        };
        let row_start = row * FRAME * 2;
        let row_end = row_start + FRAME * 2;
        let Some(table) = mem.ram(table, row_end) else {
            return;
        };
        let gains = table[row_start..].as_chunks::<2>().0;
        for channel in &mut self.buses[0][..2] {
            for (sample, &gain) in channel.iter_mut().zip(gains) {
                *sample = ((i64::from(*sample) * i64::from(u16::from_be_bytes(gain))) >> 15) as i32;
            }
        }
        self.compressor_release = next_release;
    }

    /// Upload the surround feedback planes and send right/left PCM to the AI.
    fn output(&mut self, mem: &mut Mem, volume: u16, surround: u32, lr: u32, dpl2: bool) -> bool {
        let feedback = [&self.buses[0][2], &self.buses[3][0]];
        upload_planes(mem, surround, &feedback[..1 + usize::from(dpl2)]);
        let r = ramp(self.last_main_volume, volume);
        self.last_main_volume = volume;
        let Some(b) = mem.ram_mut(lr, FRAME * 4) else {
            return false;
        };
        for i in 0..FRAME {
            let ch = |c: usize| {
                let sample = (i64::from(self.buses[0][c][i]) * i64::from(r[i])) >> 15;
                (sample.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16).to_be_bytes()
            };
            b[4 * i..4 * i + 2].copy_from_slice(&ch(1));
            b[4 * i + 2..4 * i + 4].copy_from_slice(&ch(0));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brstm::{AxBlockEnd, AxBlockSpan, AxPublication, AxSourceState};
    use crate::Dsp;
    use guest_mem::{LOCKED_CACHE_SIZE, MEM1_SIZE, MEM2_SIZE};

    fn w16(mem: &mut Mem, a: u32, v: u16) {
        mem.write_u16(a, v).unwrap();
    }
    fn w32(mem: &mut Mem, a: u32, v: u32) {
        mem.write_u32(a, v).unwrap();
    }

    fn filter_voice(sample: i16) -> (Mem, u32, u32, u32) {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let (list, pbs, samples, out, surround) = (
            0x8000_1000u32,
            0x8000_2000u32,
            0x8000_4000u32,
            0x8000_6000u32,
            0x8000_7000u32,
        );
        // Preload the first two samples in the SRC history, then one frame
        // at the supplied amplitude followed by zeros.
        for i in 0..FRAME as u32 - 2 {
            w16(&mut mem, samples + 2 * i, sample as u16);
        }
        let mut p = Pb([0; pb::SIZE / 2]);
        p.set(pb::RUNNING, 1);
        p.set(pb::SRC_TYPE, 2);
        p.set32(pb::MIXER_CONTROL, 1);
        p.set(pb::MIXER, 0x8000);
        p.set(pb::VOL_ENV, 0x8000);
        p.set(pb::FORMAT, FMT_PCM16);
        p.set(pb::LAST_SAMPLES + 4, sample as u16);
        p.set(pb::LAST_SAMPLES + 6, sample as u16);
        let start = (samples & 0x1FFF_FFFF) / 2;
        p.set32(pb::CUR_ADDR, start);
        p.set32(pb::END_ADDR, start + 2 * FRAME as u32 - 1);
        write_pb(&mut mem, pbs, &p);

        let setup = [0, 0, 0];
        let process = [0x0004, (pbs >> 16) as u16, pbs as u16];
        let output = [
            0x000B,
            0x8000,
            (surround >> 16) as u16,
            surround as u16,
            (out >> 16) as u16,
            out as u16,
        ];
        let commands = [&setup[..], &process, &output, &[0x000E]];
        for (i, &word) in commands.into_iter().flatten().enumerate() {
            w16(&mut mem, list + 2 * i as u32, word);
        }
        (mem, list, pbs, out)
    }

    fn left_sample(mem: &Mem, out: u32, i: u32) -> i16 {
        r16(mem, out + 4 * i + 2) as i16
    }

    #[test]
    fn main_output_clamps_before_packing_right_then_left() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut ax = Ax::default();
        ax.buses[0][0].fill(i32::MIN);
        ax.buses[0][1].fill(i32::MAX);
        assert!(ax.output(&mut mem, 0x8000, 0x2000, 0x3000, false));
        for i in 0..FRAME as u32 {
            assert_eq!(mem.read_u32(0x3000 + 4 * i), Ok(0x7fff_8000));
        }
    }

    #[test]
    fn main_output_rejects_a_one_byte_short_buffer_atomically() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut ax = Ax::default();
        let end = MEM1_SIZE as u32;
        let start = end - (FRAME * 4) as u32;
        w32(&mut mem, end - 4, 0xaabb_ccdd);
        assert!(!ax.output(&mut mem, 0x8000, 0x2000, start + 1, false));
        assert_eq!(mem.read_u32(end - 4), Ok(0xaabb_ccdd));
        assert!(ax.output(&mut mem, 0x8000, 0x2000, start, false));
        assert_eq!(mem.read_u32(end - 4), Ok(0));
    }

    #[test]
    fn descending_main_gain_reaches_silence_on_last_sample() {
        let gains = ramp(96, 0);
        assert_eq!(gains[0], 95);
        assert_eq!(gains[FRAME - 1], 0);
        assert!(gains.windows(2).all(|w| w[0] - w[1] == 1));
    }

    #[test]
    fn stopped_voice_does_not_consume_pcm_or_contribute_to_mix() {
        let (mut mem, list, pbs, out) = filter_voice(12345);
        w16(&mut mem, pbs + pb::RUNNING, 0);
        let address = mem.read_u32(pbs + pb::CUR_ADDR).unwrap();
        let mut ax = Ax::default();
        assert!(mem.fill_ram(out, 0xff, FRAME * 4));
        ax.frame(list, &mut mem);
        assert_eq!(mem.read_u32(pbs + pb::CUR_ADDR), Ok(address));
        assert_eq!(mem.ram(out, FRAME * 4).unwrap(), &[0; FRAME * 4]);
    }

    #[test]
    fn volume_ramp_accumulates_single_precision_before_truncating() {
        // At 32768, each positive 1/96 step rounds to 3/256. Step 86
        // crosses the integer boundary, since 85*3 < 256 <= 86*3.
        let gains = ramp(0x8000, 0x8001);
        assert_eq!(&gains[..85], &[0x8000; 85]);
        assert_eq!(&gains[85..], &[0x8001; 11]);
    }

    #[test]
    fn low_pass_clips_a_wide_negative_sum_and_keeps_signed_feedback() {
        let (mut mem, list, pbs, out) = filter_voice(-32767);
        let low_pass = pbs + pb::LPF;
        w16(&mut mem, low_pass, 1);
        w16(&mut mem, low_pass + 2, -32767i16 as u16);
        w16(&mut mem, low_pass + 4, u16::MAX);
        w16(&mut mem, low_pass + 6, i16::MAX as u16);

        let mut ax = Ax::default();
        ax.frame(list, &mut mem);
        for i in 0..FRAME as u32 {
            assert_eq!(left_sample(&mem, out, i), i16::MIN, "sample {i}");
        }
        assert_eq!(r16(&mem, low_pass + 2) as i16, i16::MIN);

        // With zero input and half feedback, signed shifts round downward.
        w16(&mut mem, low_pass + 6, 0x4000);
        ax.frame(list, &mut mem);
        assert_eq!(
            [0, 1, 2, 95].map(|i| left_sample(&mem, out, i)),
            [-16384, -8192, -4096, -1]
        );
        assert_eq!(r16(&mem, low_pass + 2) as i16, -1);
    }

    #[test]
    fn biquad_clips_a_wide_positive_sum_and_keeps_both_history_pairs() {
        let (mut mem, list, pbs, out) = filter_voice(32767);
        let biquad = pbs + pb::BIQUAD;
        w16(&mut mem, biquad, 1);
        for k in [1, 2, 5, 6, 7] {
            w16(&mut mem, biquad + 2 * k, 32767);
        }

        let mut ax = Ax::default();
        ax.frame(list, &mut mem);
        for i in 0..FRAME as u32 {
            assert_eq!(left_sample(&mem, out, i), 32767, "sample {i}");
        }
        let history = |mem: &Mem| [1, 2, 3, 4].map(|k| r16(mem, biquad + 2 * k) as i16);
        assert_eq!(history(&mem), [32767; 4]);

        // The next frame has zero input. Each saved history term starts at
        // 32767 and contributes one quarter of its value.
        w16(&mut mem, biquad + 2 * 5, 0);
        for k in 6..=9 {
            w16(&mut mem, biquad + 2 * k, 0x1000);
        }
        ax.frame(list, &mut mem);
        assert_eq!(
            [0, 1, 2, 3, 95].map(|i| left_sample(&mem, out, i)),
            [32767, 24575, 14336, 9728, 0]
        );
        assert_eq!(history(&mem), [0; 4]);
    }

    /// A PCM16 voice at 1:1, no SRC, full volume to main L only: the output
    /// frame carries its samples on the left, silence on the right.
    #[test]
    fn pcm16_voice_reaches_the_left_channel() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let (list, pbs, samples, out, surround) = (
            0x8000_1000u32,
            0x8000_2000u32,
            0x8000_4000u32,
            0x8000_6000u32,
            0x8000_7000u32,
        );
        for i in 0..200u32 {
            w16(&mut mem, samples + 2 * i, (i as u16) * 100);
        }
        w16(&mut mem, pbs + pb::RUNNING, 1);
        w16(&mut mem, pbs + pb::SRC_TYPE, 2);
        w32(&mut mem, pbs + pb::MIXER_CONTROL, 1); // main L
        w16(&mut mem, pbs + pb::MIXER, 0x8000);
        w16(&mut mem, pbs + pb::VOL_ENV, 0x8000);
        w16(&mut mem, pbs + pb::FORMAT, FMT_PCM16);
        w32(
            &mut mem,
            pbs + pb::END_ADDR,
            (samples & 0x1FFF_FFFF) / 2 + 199,
        );
        w32(&mut mem, pbs + pb::CUR_ADDR, (samples & 0x1FFF_FFFF) / 2);
        w32(&mut mem, pbs + pb::RATIO, 0x1_0000);
        for (i, w) in [
            0x0000,
            0x8000,
            0x3000,
            0x0004,
            (pbs >> 16) as u16,
            pbs as u16,
            0x000B,
            0x8000,
            (surround >> 16) as u16,
            surround as u16,
            (out >> 16) as u16,
            out as u16,
            0x000E,
        ]
        .iter()
        .enumerate()
        {
            w16(&mut mem, list + 2 * i as u32, *w);
        }
        let mut ax = Ax::default();
        ax.frame(list, &mut mem);
        // Without SRC, output i is input i - 2 (the history starts with
        // zeros); right channel first.
        let at = |i: u32| {
            (
                r16(&mem, out + 4 * i) as i16,
                r16(&mem, out + 4 * i + 2) as i16,
            )
        };
        assert_eq!(at(10), (0, 800));
        assert_eq!(at(95), (0, 9300));
        assert_eq!(
            mem.read_u32(pbs + pb::CUR_ADDR).unwrap(),
            (samples & 0x1FFF_FFFF) / 2 + 96
        );
        // It runs out of samples on the third frame and stops, its address
        // back at its loop address (0 here), as NW4R expects.
        ax.frame(list, &mut mem);
        ax.frame(list, &mut mem);
        assert_eq!(mem.read_u16(pbs + pb::RUNNING).unwrap(), 0);
        assert_eq!(mem.read_u32(pbs + pb::CUR_ADDR).unwrap(), 0);
        assert_eq!(ax.voices_ended, 1);

        // The Sound Effects volume at half: with no sound library to ask,
        // a voice that isn't a stream is an effect, and plays at half.
        w16(&mut mem, pbs + pb::RUNNING, 1);
        w16(&mut mem, pbs + pb::VOL_ENV, 0x8000);
        w32(&mut mem, pbs + pb::CUR_ADDR, (samples & 0x1FFF_FFFF) / 2);
        for i in 0..4 {
            w16(&mut mem, pbs + pb::LAST_SAMPLES + 2 * i, 0);
        }
        let mut ax = Ax {
            gains: [0x8000, 0x4000, 0x8000],
            ..Ax::default()
        };
        ax.frame(list, &mut mem);
        let at = |i: u32| {
            (
                r16(&mem, out + 4 * i) as i16,
                r16(&mem, out + 4 * i + 2) as i16,
            )
        };
        assert_eq!(at(10), (0, 400));
        assert_eq!(at(95), (0, 4650));
    }

    #[test]
    fn overlapping_pcm_voices_clip_only_the_louder_channel() {
        use crate::audio::{PcmMixer, PcmVoice};

        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let (list, first, second, samples, out) = (
            0x8000_1000u32,
            0x8000_2000u32,
            0x8000_3000u32,
            0x8000_4000u32,
            0x8000_6000u32,
        );
        let source: [i16; FRAME] = std::array::from_fn(|i| if i % 2 == 0 { 24000 } else { -24000 });
        for (i, &sample) in source.iter().enumerate() {
            w16(&mut mem, samples + 2 * i as u32, sample as u16);
        }
        for (addr, channels) in [(first, 0b11), (second, 0b01)] {
            w16(&mut mem, addr + pb::RUNNING, 1);
            w16(&mut mem, addr + pb::SRC_TYPE, 2);
            w32(&mut mem, addr + pb::MIXER_CONTROL, channels);
            w16(&mut mem, addr + pb::MIXER, 0x8000);
            w16(&mut mem, addr + pb::MIXER + 4, 0x4000);
            w16(&mut mem, addr + pb::VOL_ENV, 0x8000);
            w16(&mut mem, addr + pb::FORMAT, FMT_PCM16);
            let start = (samples & 0x1FFF_FFFF) / 2;
            w32(&mut mem, addr + pb::CUR_ADDR, start);
            w32(&mut mem, addr + pb::END_ADDR, start + FRAME as u32 - 1);
        }
        w32(&mut mem, first + pb::NEXT, second);
        let commands = [
            0x0000,
            0,
            0,
            0x0004,
            (first >> 16) as u16,
            first as u16,
            0x000B,
            0x8000,
            0,
            0,
            (out >> 16) as u16,
            out as u16,
            0x000E,
        ];
        for (i, word) in commands.into_iter().enumerate() {
            w16(&mut mem, list + 2 * i as u32, word);
        }

        Ax::default().frame(list, &mut mem);

        // AX's unity-rate SRC emits two initialized history samples before PCM.
        let mut host_source = [0; FRAME + 2];
        host_source[2..].copy_from_slice(&source);
        let mut mixer = PcmMixer::new(2);
        for gains in [[0x8000, 0x4000], [0x8000, 0]] {
            mixer.start(PcmVoice::new(&host_source), gains).unwrap();
        }
        let mut host_pcm = [[0; 2]; FRAME];
        mixer.render(&mut host_pcm);

        for (i, host_frame) in host_pcm.into_iter().enumerate() {
            let expected = match i {
                0 | 1 => (0, 0),
                i if i % 2 == 0 => (12000, 32767),
                _ => (-12000, i16::MIN),
            };
            let addr = out + 4 * i as u32;
            let right = r16(&mem, addr) as i16;
            let left = r16(&mem, addr + 2) as i16;
            assert_eq!((right, left), expected, "sample {i}");
            assert_eq!([left, right], host_frame, "native parity at sample {i}");
        }
        assert_eq!(r16(&mem, first + pb::DPOP) as i16, -24000);
        assert_eq!(r16(&mem, first + pb::DPOP + 8) as i16, -12000);
        assert_eq!(r16(&mem, second + pb::DPOP + 8) as i16, 0);
    }

    fn linear_pcm16_fixture(
        source: &[i16],
        ratio: u32,
        loop_start: usize,
    ) -> (Mem, u32, u32, u32, u32) {
        const SOURCE: u32 = 0x8000_5000;
        let (mut mem, list, pbs, out) = filter_voice(0);
        for (i, &sample) in source.iter().enumerate() {
            w16(&mut mem, SOURCE + 2 * i as u32, sample as u16);
        }
        let start = (SOURCE & 0x1FFF_FFFF) / 2;
        let mut p = read_pb(&mem, pbs).unwrap();
        p.set(pb::SRC_TYPE, 1);
        p.set32(pb::RATIO, ratio);
        p.set(pb::LOOPING, 1);
        p.set32(pb::LOOP_ADDR, start + loop_start as u32);
        p.set32(pb::END_ADDR, start + source.len() as u32 - 1);
        // Linear SRC reads history slots 1 and 2. Slot 3 is lookahead.
        p.set32(pb::CUR_ADDR, start + 3);
        for (i, &sample) in source[..3].iter().enumerate() {
            p.set(pb::LAST_SAMPLES + 2 + 2 * i as u32, sample as u16);
        }
        p.set32(pb::MIXER_CONTROL, 0b111); // Main L/R with a gain step.
        p.set(pb::MIXER + 4, 0x2000);
        p.set(pb::MIXER + 6, 0x0040);
        write_pb(&mut mem, pbs, &p);
        (mem, list, pbs, out, start)
    }

    #[test]
    fn linear_src_loop_resumes_at_the_ax_block_boundary() {
        use crate::audio::{PcmMixer, PcmVoice};

        const RATIO: u32 = 0x8001;
        const LOOP_START: usize = 1;
        let source = [-20_000i16, 30_000, 29_999, -17_000, 21_000, -3000, 8000];
        let (mut mem, list, pbs, out, start) = linear_pcm16_fixture(&source, RATIO, LOOP_START);

        let mut host = PcmMixer::new(1);
        let voice = PcmVoice::with_loop(&source, LOOP_START..source.len())
            .unwrap()
            .with_ax_linear_src(RATIO)
            .unwrap();
        let id = host.start(voice, [0x8000, 0x2000]).unwrap();
        assert!(host.set_gains(id, [0x8000, 0x5000], 2 * FRAME as u32));
        let mut ax = Ax::default();
        let mut restarted: Option<PcmMixer<'_>> = None;

        for (block, (frac, right_gain)) in [(96, 0x3800), (192, 0x5000)].into_iter().enumerate() {
            ax.frame(list, &mut mem);
            let played: [[i16; 2]; FRAME] = std::array::from_fn(|i| {
                let at = out + 4 * i as u32;
                [r16(&mem, at + 2) as i16, r16(&mem, at) as i16]
            });
            if block == 0 {
                // At 2/65536, AX rounds the 30000-to-29999 blend back to 30000.
                assert_eq!(played[2], [30_000, 7617]);
                // Frame 13 interpolates between the last sample and loop start.
                assert_eq!(played[13], [19_004, 5233]);
            } else {
                assert_eq!(played[0], [8032, 3514]);
                assert_eq!(played[1], [19_032, 8363]);
            }
            let mut native = [[0; 2]; FRAME];
            host.render(&mut native);
            for (i, (actual, expected)) in played.into_iter().zip(native).enumerate() {
                assert_eq!(actual, expected, "AX block {block}, sample {i}");
            }
            if block == 1 {
                let restarted = restarted.as_mut().unwrap();
                let mut resumed = [[0; 2]; FRAME];
                restarted.render(&mut resumed);
                for (i, (actual, expected)) in resumed.into_iter().zip(played).enumerate() {
                    assert_eq!(actual, expected, "resumed AX sample {i}");
                }
            }

            let p = read_pb(&mem, pbs).unwrap();
            assert_eq!(p.get(pb::RUNNING), 1);
            assert_eq!(p.get(pb::FRAC), frac);
            assert_eq!(p.get32(pb::CUR_ADDR), start + 3);
            let history = [0, 2, 4, 6].map(|off| p.get_i(pb::LAST_SAMPLES + off));
            assert_eq!(history, [-3000, 8000, 30_000, 29_999]);
            assert_eq!(p.get(pb::MIXER + 4), right_gain);
            assert_eq!(
                [p.get_i(pb::DPOP), p.get_i(pb::DPOP + 8)],
                played[FRAME - 1]
            );
            if block == 0 {
                // Playback is already looping. The accelerator's next read
                // is three samples ahead and has wrapped past the seam.
                let prefetch = (p.get32(pb::CUR_ADDR) - start) as usize;
                let loop_len = source.len() - LOOP_START;
                let lookahead = 3 % loop_len;
                let cursor = LOOP_START + (prefetch - LOOP_START + loop_len - lookahead) % loop_len;
                assert_eq!(cursor, source.len() - 1);
                let voice = PcmVoice::with_loop(&source, LOOP_START..source.len())
                    .unwrap()
                    .with_ax_linear_src_state(
                        p.get32(pb::RATIO),
                        cursor,
                        p.get(pb::FRAC),
                        [history[1], history[2], history[3]],
                    )
                    .unwrap();
                let mut mixer = PcmMixer::new(1);
                let id = mixer
                    .start(voice, [p.get(pb::MIXER), p.get(pb::MIXER + 4)])
                    .unwrap();
                assert!(mixer.set_gains(id, [0x8000, 0x5000], FRAME as u32));
                restarted = Some(mixer);
            }
        }
    }

    const DMA_TEST_START: u64 = 128;
    const AX_FRAME_CYCLES: u64 = 2_187_000; // 96 frames at 32 kHz.
    const MASKS: u16 = 0x110;
    const AI_IRQ: u16 = 0x8;
    const DSP_IRQ: u16 = 0x80;

    fn start_test_dma(dsp: &mut Dsp, mem: &mut Mem, out: u32) {
        dsp.write16(0x0A, MASKS);
        assert_eq!(dsp.read16(0x04), 0x8071);
        assert_eq!(dsp.read16(0x06), 0xFEED);
        dsp.ai_write(0, 0x40, DMA_TEST_START);
        dsp.write16(0x30, (out >> 16) as u16);
        dsp.write16(0x32, out as u16);
        dsp.write16(0x36, 0x8000 | (FRAME as u16 / 8));
        dsp.advance(DMA_TEST_START, mem);
        assert_eq!(dsp.read16(0x0A), MASKS | AI_IRQ);
        dsp.write16(0x0A, MASKS | AI_IRQ);
    }

    fn play_test_dma_block(
        dsp: &mut Dsp,
        mem: &mut Mem,
        list: u32,
        list_bytes: u16,
        block: u64,
    ) -> Vec<i16> {
        let start = DMA_TEST_START + block * AX_FRAME_CYCLES;
        for mail in [0xBABE_0000 | u32::from(list_bytes / 2), list] {
            dsp.write16(0, (mail >> 16) as u16);
            dsp.write16(2, mail as u16);
        }
        dsp.advance(start + 1, mem);
        assert_eq!(dsp.read16(0x0A), MASKS | DSP_IRQ);
        dsp.write16(0x0A, MASKS | DSP_IRQ);
        assert_eq!(dsp.read16(0x04), 0xDCD1);
        assert_eq!(dsp.read16(0x06), 4);
        dsp.advance(start + 1999, mem);
        assert_eq!(dsp.read16(0x0A), MASKS);
        assert_eq!(dsp.read16(0x04) & 0x8000, 0);
        dsp.advance(start + 2000, mem);
        assert_eq!(dsp.read16(0x0A), MASKS | DSP_IRQ);
        assert_eq!(dsp.read16(0x04), 0xDCD1);
        assert_eq!(dsp.read16(0x06), 2);
        dsp.write16(0x0A, MASKS | DSP_IRQ);

        dsp.advance(start + AX_FRAME_CYCLES - 1, mem);
        assert_eq!(dsp.read16(0x0A), MASKS);
        assert!(dsp.drain_audio().next().is_none());
        dsp.advance(start + AX_FRAME_CYCLES, mem);
        assert_eq!(dsp.read16(0x0A), MASKS | AI_IRQ);
        dsp.write16(0x0A, MASKS | AI_IRQ);
        let mut played = dsp.drain_audio();
        let audio = played.next().unwrap();
        assert_eq!(audio.rate, 32_000);
        assert_eq!(audio.samples.len(), 2 * FRAME);
        assert!(played.next().is_none());
        audio.samples
    }

    fn assert_test_ram_equal(native: &Mem, reference: &Mem, block: u64) {
        for (base, size) in [
            (0x8000_0000, MEM1_SIZE),
            (0x9000_0000, MEM2_SIZE),
            (0xE000_0000, LOCKED_CACHE_SIZE),
        ] {
            assert!(
                native.ram(base, size).unwrap() == reference.ram(base, size).unwrap(),
                "guest RAM at {base:#x} after block {block}"
            );
        }
    }

    #[test]
    fn main_biquad_rounds_signed_ties_and_carries_history_through_ai_dma() {
        let (mut mem, list, pbs, out) = filter_voice(0);
        let mut pb = read_pb(&mem, pbs).unwrap();
        let source = [1, 3, -3, -3, 5, -6, 13, -4, 0, 2, -9];
        let wave: [i16; 2 * FRAME + 2] = std::array::from_fn(|i| source[i % source.len()]);
        let start = pb.get32(pb::CUR_ADDR);
        pb.set32(pb::END_ADDR, start + 2 * FRAME as u32);
        pb.set(pb::LAST_SAMPLES + 4, wave[0] as u16);
        pb.set(pb::LAST_SAMPLES + 6, wave[1] as u16);
        for (i, &input) in wave[2..].iter().enumerate() {
            w16(&mut mem, 2 * (start + i as u32), input as u16);
        }
        pb.set(pb::BIQUAD, 1);
        pb.set(pb::BIQUAD + 10, 0x2000); // Half the input.
        pb.set(pb::BIQUAD + 16, 0x2000); // Half the previous output.
        write_pb(&mut mem, pbs, &pb);

        let mut dsp = Dsp::default();
        start_test_dma(&mut dsp, &mut mem, out);
        let mut y1 = 0;
        for block in 0..2 {
            let begin = block as usize * FRAME;
            let mut expected = [0; FRAME];
            for (&x, output) in wave[begin..begin + FRAME].iter().zip(&mut expected) {
                y1 = (f64::from(x + y1) / 2.0).round_ties_even() as i16;
                *output = y1;
            }
            if block == 0 {
                assert_eq!(expected[..4], [0, 2, 0, -2]);
            }
            let pcm = play_test_dma_block(&mut dsp, &mut mem, list, 26, block);
            for (i, (&stereo, left)) in pcm.as_chunks::<2>().0.iter().zip(expected).enumerate() {
                assert_eq!(stereo, [left, 0], "block {block}, sample {i}");
            }
            let end = begin + FRAME;
            let pb = read_pb(&mem, pbs).unwrap();
            assert_eq!(
                [2, 4, 6, 8].map(|at| pb.get_i(pb::BIQUAD + at)),
                [
                    wave[end - 1],
                    wave[end - 2],
                    expected[FRAME - 1],
                    expected[FRAME - 2],
                ]
            );
        }
    }

    #[test]
    fn ax_ramp_only_masks_mix_main_and_aux_channels_through_ai_dma() {
        const AUX: u32 = 0x8000_8000;
        const SURROUND: u32 = 0x8000_7000;
        let routes = [
            (0, 0, 0, 16),
            (4, 8, 8192, -32),
            (32, 16, 64, 8),
            (8, 2, 512, 6),
            (12, 10, 0, 4),
            (36, 18, 512, -2),
        ];
        let words = |address: u32| [(address >> 16) as u16, address as u16];
        for native in [false, true] {
            let (mut mem, list, pbs, out) = filter_voice(0x4000);
            let mut pb = read_pb(&mem, pbs).unwrap();
            let start = pb.get32(pb::CUR_ADDR);
            pb.set(pb::LOOPING, 1);
            pb.set32(pb::LOOP_ADDR, start);
            pb.set32(pb::END_ADDR, start + FRAME as u32 - 3);
            // Only the paired and surround delta bits are set on main and aux A.
            pb.set32(
                pb::MIXER_CONTROL,
                (1 << 2) | (1 << 4) | (1 << 18) | (1 << 20),
            );
            for (volume, _, initial, delta) in routes {
                pb.set(pb::MIXER + volume, initial as u16);
                pb.set(pb::MIXER + volume + 2, delta as u16);
            }
            // Aux B's fixed volume has no active route. Its previous depop clears.
            pb.set(pb::MIXER + 16, 1234);
            pb.set(pb::DPOP + 4, 0xffff);
            write_pb(&mut mem, pbs, &pb);

            let commands = [
                &[0, 0, 0, 4][..],
                &words(pbs),
                &[5, 0x8000],
                &words(AUX),
                &words(AUX),
                &[0x0b, 0x8000],
                &words(SURROUND),
                &words(out),
                &[0x0e],
            ];
            let mut size = 0;
            for (i, &word) in commands.iter().copied().flatten().enumerate() {
                w16(&mut mem, list + 2 * i as u32, word);
                size += 2;
            }
            let mut dsp = Dsp::default();
            dsp.ax.set_native_linear_pcm16(native);
            dsp.ax.aux_return = true;
            start_test_dma(&mut dsp, &mut mem, out);
            for block in 0..2 {
                let pcm = play_test_dma_block(&mut dsp, &mut mem, list, size, block);
                for (i, &stereo) in pcm.as_chunks::<2>().0.iter().enumerate() {
                    let sample = (block as usize * FRAME + i) as i32;
                    assert_eq!(
                        stereo,
                        [(256 + 11 * sample) as i16, (4096 - 14 * sample) as i16]
                    );
                    let offset = 4 * i as u32;
                    assert_eq!(r32(&mem, SURROUND + offset), (288 + 3 * sample) as u32);
                    for (channel, send) in [256 + 3 * sample, 2 * sample, 256 - sample]
                        .into_iter()
                        .enumerate()
                    {
                        assert_eq!(
                            r32(&mem, AUX + 4 * (channel * FRAME) as u32 + offset),
                            send as u32
                        );
                    }
                }
                let pb = read_pb(&mem, pbs).unwrap();
                let processed = (block + 1) as i32 * FRAME as i32;
                for (volume, depop, initial, delta) in routes {
                    let next = initial + processed * delta;
                    assert_eq!(pb.get(pb::MIXER + volume), next as u16);
                    assert_eq!(pb.get(pb::DPOP + depop), ((next - delta) / 2) as u16);
                }
                assert_eq!(pb.get(pb::MIXER + 16), 1234);
                assert_eq!(pb.get(pb::DPOP + 4), 0);
            }
            assert_eq!(
                dsp.ax.native_linear_pcm16_blocks(),
                if native { 2 } else { 0 }
            );
        }
    }

    #[test]
    fn opted_in_linear_pcm16_matches_the_reference_through_ai_dma() {
        let source = [-32768i16, 30_000, 29_999, -17_000, 21_000, -3000, 8000];
        let (mut reference_mem, list, pbs, out, _) = linear_pcm16_fixture(&source, 0x8001, 1);
        let (mut native_mem, _, _, _, _) = linear_pcm16_fixture(&source, 0x8001, 1);
        let mut reference = Dsp::default();
        let mut native = Dsp::default();
        native.ax.set_native_linear_pcm16(true);

        start_test_dma(&mut reference, &mut reference_mem, out);
        start_test_dma(&mut native, &mut native_mem, out);

        for block in 0..7u64 {
            let render = |dsp: &mut Dsp, mem: &mut Mem| {
                if block != 0 {
                    let mut p = read_pb(mem, pbs).unwrap();
                    // The faster step skips more than a full pass of the six-sample loop.
                    p.set32(pb::RATIO, 0x7_4001);
                    // Decline a reserved mixer bit, a PCM stream and out-of-RAM reads.
                    p.set32(pb::MIXER_CONTROL, 0b111 | (u32::from(block == 3) << 31));
                    p.set(pb::IS_STREAM, u16::from(block == 4));
                    if block >= 5 {
                        let last = MEM1_SIZE as u32 / 2 - 1;
                        p.set(pb::LOOPING, u16::from(block == 5));
                        p.set32(pb::LOOP_ADDR, last + u32::from(block == 5));
                        p.set32(pb::CUR_ADDR, last);
                        p.set32(pb::END_ADDR, last + 1);
                    }
                    write_pb(mem, pbs, &p);
                }
                play_test_dma_block(dsp, mem, list, 26, block)
            };
            let expected = render(&mut reference, &mut reference_mem);
            let actual = render(&mut native, &mut native_mem);
            assert_eq!(actual, expected, "AI DMA block {block}");
            assert_eq!(native.command_lists, reference.command_lists);
            assert_eq!(native.ai_blocks, reference.ai_blocks);
            assert_eq!(reference.ax.native_linear_pcm16_blocks(), 0);
            assert_eq!(native.ax.native_linear_pcm16_blocks(), (block + 1).min(3));
            assert_eq!(
                native_mem.ram(pbs, pb::SIZE),
                reference_mem.ram(pbs, pb::SIZE)
            );
            assert_test_ram_equal(&native_mem, &reference_mem, block);
        }
    }

    #[test]
    fn compressor_attack_and_release_reach_ai_and_resume_from_a_checkpoint() {
        use guest_mem::snap::{Snap, Snapshot};

        const TABLE: u32 = 0x9000_a000;
        const ROW_BYTES: u32 = (FRAME * 2) as u32;
        const FEEDBACK: u32 = 0x8000_7000;
        const SURROUND: u32 = 0x8000_7800;
        const THRESHOLD: u16 = 2048;

        let (mut mem, list, pbs, out) = filter_voice(512);
        let mut p = read_pb(&mem, pbs).unwrap();
        let start = p.get32(pb::CUR_ADDR);
        p.set(pb::LOOPING, 1);
        p.set32(pb::LOOP_ADDR, start);
        p.set32(pb::END_ADDR, start);
        p.set32(pb::MIXER_CONTROL, 0b1011);
        p.set(pb::MIXER + 4, 0x4000);
        p.set(pb::MIXER + 32, 0x2000);
        write_pb(&mut mem, pbs, &p);
        for i in 0..4 {
            p.set(pb::LAST_SAMPLES + 2 * i, 512);
        }
        p.set(pb::DPOP, 512);
        p.set(pb::DPOP + 8, 256);
        p.set(pb::DPOP + 16, 128);
        let mut expected_pb = [0; pb::SIZE];
        p.write_to(&mut expected_pb);

        for (row, gains) in [
            (0, [0x4000, 0x2000]), // Initial attack, with two per-sample gains.
            (10, [0x6000; 2]),     // Attack again during the SDK's ten-block release.
            (13, [0x3000; 2]),     // Release starts at the highest remaining row.
            (12, [0x5000; 2]),
            (11, [0x7000; 2]),
        ] {
            for i in 0..FRAME {
                w16(
                    &mut mem,
                    TABLE + row * ROW_BYTES + 2 * i as u32,
                    gains[i % 2],
                );
            }
        }
        let halfwords = |address: u32| [(address >> 16) as u16, address as u16];
        let render =
            |dsp: &mut Dsp, mem: &mut Mem, block, table, release, [left, right]: [i32; 2]| {
                for i in 0..FRAME {
                    let offset = 4 * i as u32;
                    w32(mem, FEEDBACK + offset, (left - 512) as u32);
                    w32(
                        mem,
                        FEEDBACK + 4 * FRAME as u32 + offset,
                        (256 - right) as u32,
                    );
                }
                let mut commands = vec![0, 0, 0, 3];
                commands.extend(halfwords(FEEDBACK));
                commands.push(4);
                commands.extend(halfwords(pbs));
                commands.extend([0x0A, THRESHOLD, release]);
                commands.extend(halfwords(table));
                commands.extend([0x0B, 0x8000]);
                commands.extend(halfwords(SURROUND));
                commands.extend(halfwords(out));
                commands.push(0x0E);
                for (i, &word) in commands.iter().enumerate() {
                    w16(mem, list + 2 * i as u32, word);
                }
                let pcm = play_test_dma_block(dsp, mem, list, (2 * commands.len()) as u16, block);
                assert_eq!(mem.ram(pbs, pb::SIZE).unwrap(), expected_pb);
                for i in 0..FRAME {
                    assert_eq!(r32(mem, SURROUND + 4 * i as u32), 128);
                }
                pcm
            };

        let mut dsp = Dsp::default();
        start_test_dma(&mut dsp, &mut mem, out);
        let mut resumed = None;
        // Row 12 starts in MEM1 but only half of it is backed by RAM.
        let short = 0x8180_0000 - 12 * ROW_BYTES - ROW_BYTES / 2;
        for (i, (table, release, input, stereo)) in [
            (TABLE, 3, [2048, -2048], [[2048, -2048]; 2]),
            (TABLE, 10, [1536, -4097], [[768, -2049], [384, -1025]]),
            (TABLE, 3, [3072, -1537], [[2304, -1153]; 2]),
            (TABLE, 3, [1025, -1537], [[384, -577]; 2]),
            (short, 3, [1025, -1537], [[1025, -1537]; 2]),
            (0xCC00_0000, 3, [1025, -1537], [[1025, -1537]; 2]),
            (TABLE, 3, [1025, -1537], [[640, -961]; 2]),
            (TABLE, 3, [1025, -1537], [[896, -1345]; 2]),
            (TABLE, 3, [1025, -1537], [[1025, -1537]; 2]),
            (TABLE, 11, [4096, -1000], [[4096, -1000]; 2]),
        ]
        .into_iter()
        .enumerate()
        {
            let played = render(&mut dsp, &mut mem, i as u64, table, release, input);
            for (frame, &sample) in played.as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(sample, stereo[frame % 2], "block {i}, sample {frame}");
            }
            if let Some((dsp, mem)) = &mut resumed {
                let restored = render(dsp, mem, i as u64, table, release, input);
                assert_eq!(restored, played, "resumed block {i}");
            }
            if i == 3 {
                let mut snapshot = Snap::saver();
                mem.snap(&mut snapshot);
                dsp.snap(&mut snapshot);
                let mut restore = Snap::loader(snapshot.into_bytes());
                let mut new_mem = Mem::new(Box::new(guest_mem::NullMmio));
                let mut new_dsp = Dsp::default();
                new_mem.snap(&mut restore);
                new_dsp.snap(&mut restore);
                restore.finish().unwrap();
                resumed = Some((new_dsp, new_mem));
            }
        }
    }

    #[test]
    fn mailbox_copies_commands_before_ax_writes_back_to_guest_ram() {
        const STUDIO: u32 = 0x8000_5000;
        let (mut mem, list, _, out) = filter_voice(0);
        w32(&mut mem, STUDIO, 1600);
        w32(&mut mem, STUDIO + 6, -800i32 as u32);
        let words = |address: u32| [(address >> 16) as u16, address as u16];
        // Setup and AUX A consume nine words. The AUX send clears the guest
        // address of the output opcode before DSP dispatch reaches it.
        let output_command = list + 18;
        let commands = [
            &[0][..],
            &words(STUDIO),
            &[5, 0x8000],
            &words(output_command),
            &words(0),
            &[0x0b, 0x8000, 0, 0],
            &words(out),
            &[0x0e],
        ];
        let mut size = 0;
        for (i, &word) in commands.iter().copied().flatten().enumerate() {
            w16(&mut mem, list + 2 * i as u32, word);
            size += 2;
        }
        let mut dsp = Dsp::default();
        start_test_dma(&mut dsp, &mut mem, out);
        let played = play_test_dma_block(&mut dsp, &mut mem, list, size, 0);
        assert_eq!(r16(&mem, output_command), 0);
        for frame in played.as_chunks::<2>().0 {
            assert_eq!(*frame, [1600, -800]);
        }
    }

    #[test]
    fn studio_setup_adds_guest_depop_ramps_to_ai_and_aux_output() {
        const STUDIO: u32 = 0x9000_5000;
        const SURROUND: u32 = 0x8000_7000;
        const AUX: [u32; 3] = [0x8000_8000, 0x8000_8800, 0x8000_9000];
        let (mut mem, list, pbs, out) = filter_voice(1600);
        // __AXPrintStudio writes records in main/A/B/C order, each L/R/S.
        let records = [
            [(1000, -10), (-501, 5), (288, -3)],
            [(381, -3), (-494, 5), (0, 7)],
            [(622, -6), (740, -7), (-855, 8)],
            [(-980, 10), (1097, -11), (1212, -12)],
        ];
        for (i, &(start, step)) in records.iter().flatten().enumerate() {
            let address = STUDIO + 6 * i as u32;
            w32(&mut mem, address, start as u32);
            w16(&mut mem, address + 4, step as u16);
        }
        let short_table = MEM1_SIZE as u32 - 118;
        mem.ram_mut(short_table, 118).unwrap().fill(0x55);
        let words = |address: u32| [(address >> 16) as u16, address as u16];
        let mut dsp = Dsp::default();
        start_test_dma(&mut dsp, &mut mem, out);

        for (block, studio) in [STUDIO, short_table, 0].into_iter().enumerate() {
            let has_depop = block == 0;
            let mut commands = vec![0];
            commands.extend(words(studio));
            commands.push(4);
            commands.extend(words(if has_depop { pbs } else { 0 }));
            for (i, address) in AUX.into_iter().enumerate() {
                commands.extend([5 + i as u16, 0x8000]);
                commands.extend(words(address));
                commands.extend(words(0));
            }
            commands.extend([0x0b, 0x8000]);
            commands.extend(words(SURROUND));
            commands.extend(words(out));
            commands.push(0x0e);
            for (i, &word) in commands.iter().enumerate() {
                w16(&mut mem, list + 2 * i as u32, word);
            }
            let played = play_test_dma_block(
                &mut dsp,
                &mut mem,
                list,
                (commands.len() * 2) as u16,
                block as u64,
            );
            for (i, &frame) in played.as_chunks::<2>().0.iter().enumerate() {
                let expected = |(start, step), sample| {
                    if has_depop && start != 0 {
                        start + sample * step
                    } else {
                        0
                    }
                };
                let sample = i as i32;
                let offset = 4 * i as u32;
                let voice = if has_depop { 1600 } else { 0 };
                assert_eq!(
                    frame,
                    [
                        (voice + expected(records[0][0], sample)) as i16,
                        expected(records[0][1], sample) as i16
                    ],
                    "block {block}, sample {i}"
                );
                assert_eq!(
                    r32(&mem, SURROUND + offset) as i32,
                    expected(records[0][2], sample)
                );
                for (address, record) in AUX.into_iter().zip(&records[1..]) {
                    for (ch, &ramp) in record.iter().enumerate() {
                        let channel = address + 4 * FRAME as u32 * ch as u32;
                        assert_eq!(r32(&mem, channel + offset) as i32, expected(ramp, sample));
                    }
                }
            }
            let p = read_pb(&mem, pbs).unwrap();
            assert_eq!(p.get_i(pb::DPOP), 1600); // Voice tail excludes the studio ramp.
            assert_eq!(p.get(pb::RUNNING), 1);
        }
    }

    #[test]
    fn muted_voice_routes_do_not_reappear_in_the_following_depop_frame() {
        const STUDIO: u32 = 0x9000_5000;
        const AUX: u32 = 0x8000_8000;
        const SURROUND: u32 = 0x8000_7000;
        let (mut mem, list, pbs, out) = filter_voice(2048);
        let mut p = read_pb(&mem, pbs).unwrap();
        let start = p.get32(pb::CUR_ADDR);
        p.set(pb::LOOPING, 1);
        p.set32(pb::LOOP_ADDR, start);
        p.set32(pb::END_ADDR, start);
        p.set32(pb::MIXER_CONTROL, 0b1011 | (1 << 16));
        p.set(pb::MIXER + 4, 0x4000);
        p.set(pb::MIXER + 8, 0x1000);
        p.set(pb::MIXER + 32, 0x2000);
        write_pb(&mut mem, pbs, &p);

        let words = |address: u32| [(address >> 16) as u16, address as u16];
        let mut commands = vec![0];
        commands.extend(words(STUDIO));
        commands.push(4);
        commands.extend(words(pbs));
        commands.extend([5, 0x8000]);
        commands.extend(words(AUX));
        commands.extend(words(0));
        commands.extend([0x0b, 0x8000]);
        commands.extend(words(SURROUND));
        commands.extend(words(out));
        commands.push(0x0e);
        for (i, &word) in commands.iter().enumerate() {
            w16(&mut mem, list + 2 * i as u32, word);
        }

        let mut dsp = Dsp::default();
        start_test_dma(&mut dsp, &mut mem, out);
        let bytes = (commands.len() * 2) as u16;
        let first = play_test_dma_block(&mut dsp, &mut mem, list, bytes, 0);
        for frame in first.as_chunks::<2>().0 {
            assert_eq!(*frame, [2048, 1024]);
        }
        assert_eq!(r32(&mem, AUX), 256);
        assert_eq!(r32(&mem, SURROUND), 512);

        w32(&mut mem, pbs + pb::MIXER_CONTROL, 1);
        let second = play_test_dma_block(&mut dsp, &mut mem, list, bytes, 1);
        for frame in second.as_chunks::<2>().0 {
            assert_eq!(*frame, [2048, 0]);
        }
        assert_eq!(r32(&mem, AUX), 0);
        assert_eq!(r32(&mem, SURROUND), 0);

        // Model the guest's removal handoff. One voice's twelve saved tails
        // become the studio values in bus order, with the SDK's signed fade.
        w16(&mut mem, pbs + pb::RUNNING, 0);
        let stopped_pb = mem.ram(pbs, pb::SIZE).unwrap().to_vec();
        for bus in 0..4 {
            for channel in 0..3 {
                let tail = i32::from(r16(&mem, pbs + pb::DPOP + 2 * (4 * channel + bus)) as i16);
                let step = -(tail / 96).clamp(-20, 20);
                let record = STUDIO + 6 * (3 * bus + channel);
                w32(&mut mem, record, if step == 0 { 0 } else { tail as u32 });
                w16(&mut mem, record + 4, step as u16);
            }
        }
        let depop = play_test_dma_block(&mut dsp, &mut mem, list, bytes, 2);
        for (i, &frame) in depop.as_chunks::<2>().0.iter().enumerate() {
            assert_eq!(frame, [2048 - 20 * i as i16, 0], "sample {i}");
            assert_eq!(r32(&mem, AUX + 4 * i as u32), 0);
            assert_eq!(r32(&mem, SURROUND + 4 * i as u32), 0);
        }
        assert_eq!(
            std::array::from_fn(|i| r16(&mem, pbs + pb::DPOP + 2 * i as u32)),
            [2048, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(mem.ram(pbs, pb::SIZE), Some(stopped_pb.as_slice()));
    }

    #[test]
    fn supplied_dsp_coefficients_mix_active_remotes_through_the_mailbox() {
        use guest_mem::snap::{Snap, Snapshot};

        const STUDIO: u32 = 0x9000_5000;
        const REMOTES: [u32; 4] = [0x9000_6000, 0x9000_6100, 0x9000_6200, 0x9000_6300];
        const ROWS: [[i16; 4]; 4] = [
            [16384, -8192, 4096, 8192],
            [0, 0, 0, -16384],
            [0, 24576, 0, 0],
            [-24576, 0, 8192, 0],
        ];
        // Authored taps test phase selection and signed multiplication. A
        // distinct fill in the other banks detects a wrong bank selection.
        let mut image = [0x71; 4096];
        for (i, row) in image[..1024].as_chunks_mut::<8>().0.iter_mut().enumerate() {
            for (bytes, coefficient) in row.as_chunks_mut::<2>().0.iter_mut().zip(ROWS[i % 4]) {
                *bytes = coefficient.to_be_bytes();
            }
        }

        let (mut mem, list, pbs, out) = filter_voice(0);
        let mut p = read_pb(&mem, pbs).unwrap();
        let start = p.get32(pb::CUR_ADDR);
        let input = |i: u32| (64 * i as i32 - 4096) as i16;
        p.set32(pb::END_ADDR, start + 288);
        for i in 0..288 {
            w16(&mut mem, 2 * (start + i), input(i + 2) as u16);
        }
        p.set(pb::LAST_SAMPLES + 4, input(0) as u16);
        p.set(pb::LAST_SAMPLES + 6, input(1) as u16);
        p.set(pb::REMOTE, 1);
        p.set(0xD8, 0x0016); // Remote 0 main ramps, aux fixed; remote 1 main fixed.
        p.set(0xDA, 0x4000);
        p.set(0xDC, 64);
        p.set(0xDE, 0x8000);
        p.set(0xE0, 512); // Fixed routes keep this delta idle.
        p.set(0xE2, 0x8000);
        p.set(0x10A, 3); // 95 fetched inputs in this block, then 96.
        for i in 0..8 {
            p.set(0xFA + 2 * i, 0x5555);
        }
        write_pb(&mut mem, pbs, &p);
        // Remote 2 carries only this studio ramp.
        w32(&mut mem, STUDIO + 96, 192);
        w16(&mut mem, STUDIO + 100, -2i16 as u16);

        let words = |address: u32| [(address >> 16) as u16, address as u16];
        let mut commands = vec![0];
        commands.extend(words(STUDIO));
        commands.push(4);
        commands.extend(words(pbs));
        commands.push(0x0d);
        for address in REMOTES {
            commands.extend(words(address));
        }
        commands.extend([0x0b, 0x8000, 0x8000, 0x7000]);
        commands.extend(words(out));
        commands.push(0x0e);
        for (i, &word) in commands.iter().enumerate() {
            w16(&mut mem, list + 2 * i as u32, word);
        }

        let mut dsp = Dsp::default();
        assert!(dsp.ax.set_remote_dsp_coefficients(Some(&image)));
        assert!(!dsp.ax.set_remote_dsp_coefficients(Some(&image[..4095])));
        start_test_dma(&mut dsp, &mut mem, out);
        let bytes = (commands.len() * 2) as u16;
        let expected = [
            (
                [
                    -1488, 883, -1024, -1117, 633, -710, -737, 378, -388, -348, 116, 100, 50, -152,
                    -169, 457, -425, -444,
                ],
                [
                    -2976, 1760, -2032, -2208, 1248, -1392, -1440, 736, -752, -672, 224, 192, 96,
                    -288, -320, 864, -800, -832,
                ],
                0xfffd,
                [1728, 1792, 1856, 1920],
                0x4480,
            ),
            (
                [
                    899, -722, -742, 1324, -1008, -1029, 1758, -1300, -1322, 2202, -1598, -1621,
                    2654, -1902, -1926, 3115, -2212, -2238,
                ],
                [
                    1680, -1344, -1376, 2448, -1856, -1888, 3216, -2368, -2400, 3984, -2880, -2912,
                    4752, -3392, -3424, 5520, -3904, -3936,
                ],
                0xfff7,
                [7936, 8000, 8064, 8128],
                0x4900,
            ),
        ];
        for (block, (main, unity, phase, history, gain)) in expected.into_iter().enumerate() {
            let played = play_test_dma_block(&mut dsp, &mut mem, list, bytes, block as u64);
            for (i, &sample) in played.as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(sample, [input((block * FRAME + i) as u32), 0]);
            }
            for i in 0..18 {
                let sample = |remote: usize| r16(&mem, REMOTES[remote] + 2 * i as u32) as i16;
                assert_eq!(
                    [sample(0), sample(1), sample(2), sample(3)],
                    [main[i], unity[i], 192 - 2 * i as i16, 0],
                    "block {block}, remote sample {i}"
                );
            }
            let p = read_pb(&mem, pbs).unwrap();
            assert_eq!(p.get(0x10A), phase);
            assert_eq!([0x10C, 0x10E, 0x110, 0x112].map(|at| p.get_i(at)), history);
            assert_eq!(
                [0xDA, 0xDE, 0xE2].map(|at| p.get(at)),
                [gain, 0x8000, 0x8000]
            );
            assert_eq!(
                std::array::from_fn(|i| p.get_i(0xFA + 2 * i as u32)),
                [main[17], unity[17], 0, 0, unity[17], 0, 0, 0]
            );
            assert_eq!(dsp.ax.remote_src_blocks(), 1);
            if block == 0 {
                let mut saved = Snap::saver();
                mem.snap(&mut saved);
                dsp.snap(&mut saved);
                mem = Mem::new(Box::new(guest_mem::NullMmio));
                dsp = Dsp::default();
                assert!(dsp.ax.set_remote_dsp_coefficients(Some(&image)));
                let mut saved = Snap::loader(saved.into_bytes());
                mem.snap(&mut saved);
                dsp.snap(&mut saved);
                saved.finish().unwrap();
            }
        }

        // An unsupported remote after the eligible one leaves both remote
        // states intact. Its main mixer is muted, so AI still has one voice.
        let filtered = pbs + 0x200;
        let mut second = read_pb(&mem, pbs).unwrap();
        second.set32(pb::MIXER_CONTROL, 0);
        second.set(0x114, 0x8000);
        write_pb(&mut mem, filtered, &second);
        w32(&mut mem, pbs + pb::NEXT, filtered);
        let old_remote = mem.ram(pbs + 0xDA, 0x3a).unwrap().to_vec();
        for address in REMOTES {
            mem.ram_mut(address, 36).unwrap().fill(0xA5);
        }
        let played = play_test_dma_block(&mut dsp, &mut mem, list, bytes, 2);
        for (i, &sample) in played.as_chunks::<2>().0.iter().enumerate() {
            assert_eq!(sample, [input((2 * FRAME + i) as u32), 0]);
        }
        assert_eq!(dsp.ax.remote_src_blocks(), 1);
        assert_eq!(mem.ram(pbs + 0xDA, 0x3a), Some(old_remote.as_slice()));
        assert_eq!(mem.ram(filtered + 0xDA, 0x3a), Some(old_remote.as_slice()));
        for address in REMOTES {
            assert_eq!(mem.ram(address, 36), Some([0xA5; 36].as_slice()));
        }
    }

    #[test]
    fn remote_filters_keep_their_history_through_checkpoint_and_leave_ai_invariant() {
        use guest_mem::snap::{Snap, Snapshot};

        const STUDIO: u32 = 0x9000_5000;
        const REMOTE: u32 = 0x9000_6000;
        const SURROUND: u32 = 0x8000_7000;
        let input = |i: u32| ((13 * i + 5) % 47) as i16 - 23;
        let mut image = [0; 4096];
        // Each authored phase negates the newest filter sample exactly.
        for row in image[..1024].as_chunks_mut::<8>().0 {
            row[6] = 0x80;
        }

        for (flag, registers, history_words, expected) in [
            (
                1u16,
                [513, 0xc000u16 as i16, -16_384, 123, -456, 789, 11, 22, 33],
                1,
                [
                    (
                        [
                            49, -5, 32, -6, 38, -7, 36, -15, 39, -17, -25, 32, -27, -5, -7, -7, -9,
                            39,
                        ],
                        [12, 0, 0, 0],
                        [4, 2, 23, -39],
                    ),
                    (
                        [
                            37, -14, -13, -16, -24, 33, -26, -4, -6, -6, -8, 35, -10, 38, -18, 36,
                            -2, -28,
                        ],
                        [28, 0, 0, 0],
                        [-39, 12, 6, 28],
                    ),
                ],
            ),
            (
                2,
                [-13, 7, 9, -17, 8192, 8192, -4096, 4096, -8192],
                4,
                [
                    (
                        [
                            -5, 4, -12, 2, -6, 2, -8, 22, -6, 23, -20, -12, -22, 17, 2, 15, 1, -6,
                        ],
                        [-5, -18, -24, 6],
                        [-18, -5, 20, 6],
                    ),
                    (
                        [
                            -7, 22, 0, 22, -20, -11, -21, 18, 3, 16, 2, -8, 0, -6, 22, -7, 5, -27,
                        ],
                        [21, 8, 27, -3],
                        [6, -24, -3, 27],
                    ),
                ],
            ),
        ] {
            let (mut mem, list, pbs, out) = filter_voice(0);
            let mut p = read_pb(&mem, pbs).unwrap();
            let start = p.get32(pb::CUR_ADDR);
            p.set32(pb::END_ADDR, start + 192);
            for i in 0..192 {
                w16(&mut mem, 2 * (start + i), input(i + 2) as u16);
            }
            p.set(pb::LAST_SAMPLES + 4, input(0) as u16);
            p.set(pb::LAST_SAMPLES + 6, input(1) as u16);
            p.set(pb::REMOTE, 1);
            p.set(0xD8, 1);
            p.set(0xDA, 0x8000);
            p.set(0x10A, 3);
            p.set(0x114, flag);
            for (i, &value) in registers.iter().enumerate() {
                p.set(0x116 + 2 * i as u32, value as u16);
            }
            write_pb(&mut mem, pbs, &p);
            mem.ram_mut(REMOTE, 36).unwrap().fill(0xA5);

            let words = |address: u32| [(address >> 16) as u16, address as u16];
            let commands = [
                &[0][..],
                &words(STUDIO),
                &[4],
                &words(pbs),
                &[0x0d],
                &words(REMOTE),
                &[0; 6],
                &[0x0b, 0x8000],
                &words(SURROUND),
                &words(out),
                &[0x0e],
            ];
            let mut size = 0;
            for (i, &word) in commands.iter().copied().flatten().enumerate() {
                w16(&mut mem, list + 2 * i as u32, word);
                size += 2;
            }

            let mut dsp = Dsp::default();
            assert!(dsp.ax.set_remote_dsp_coefficients(Some(&image)));
            start_test_dma(&mut dsp, &mut mem, out);
            for (block, (pcm, filter_history, src_history)) in expected.into_iter().enumerate() {
                let played = play_test_dma_block(&mut dsp, &mut mem, list, size, block as u64);
                for (i, &frame) in played.as_chunks::<2>().0.iter().enumerate() {
                    assert_eq!(frame, [input((block * FRAME + i) as u32), 0]);
                }
                let remote = std::array::from_fn(|i| r16(&mem, REMOTE + 2 * i as u32) as i16);
                assert_eq!(remote, pcm, "filter {flag}, block {block}");
                let p = read_pb(&mem, pbs).unwrap();
                assert_eq!(p.get_i(0xFA), pcm[17]);
                assert_eq!(p.get(0x10A), [0xfffd, 0xfff7][block]);
                assert_eq!(
                    std::array::from_fn(|i| p.get_i(0x10C + 2 * i as u32)),
                    src_history
                );
                let mut saved_registers = registers;
                saved_registers[..history_words].copy_from_slice(&filter_history[..history_words]);
                assert_eq!(p.get(0x114), flag);
                assert_eq!(
                    std::array::from_fn(|i| p.get_i(0x116 + 2 * i as u32)),
                    saved_registers
                );
                assert_eq!(dsp.ax.remote_src_blocks(), 1);

                if block == 0 {
                    let mut saved = Snap::saver();
                    mem.snap(&mut saved);
                    dsp.snap(&mut saved);
                    mem = Mem::new(Box::new(guest_mem::NullMmio));
                    dsp = Dsp::default();
                    assert!(dsp.ax.set_remote_dsp_coefficients(Some(&image)));
                    let mut saved = Snap::loader(saved.into_bytes());
                    mem.snap(&mut saved);
                    dsp.snap(&mut saved);
                    saved.finish().unwrap();
                }
            }
        }
    }

    #[test]
    fn overlapping_remote_parameter_blocks_leave_remote_state_and_ai_intact() {
        const STUDIO: u32 = 0x9000_5000;
        const REMOTE: u32 = 0x9000_6000;
        let image = [0; 4096];
        for mirror in [0, 0x4000_0000] {
            let (mut mem, list, head, out) = filter_voice(1600);
            let next = (head - 10) | mirror;
            w32(&mut mem, head + pb::NEXT, next);
            w16(&mut mem, next + pb::RUNNING, 1);
            w16(&mut mem, head + pb::REMOTE, 1);
            w16(&mut mem, next + pb::REMOTE, 1);
            // Rendering the first PB would write 0xfffa to its starting
            // phase of zero, which aliases the second PB's filter flag.
            assert_eq!(r16(&mem, head + pb::REMOTE_FRAC), 0);
            assert_eq!(r16(&mem, next + pb::REMOTE_FILTER), 0);
            let state_start = next + pb::REMOTE;
            let state_len = (pb::REMOTE_FILTER + 20 - pb::REMOTE + 10) as usize;
            let remote_state = mem.ram(state_start, state_len).unwrap().to_vec();
            mem.ram_mut(REMOTE, 36).unwrap().fill(0xA5);

            let words = |address: u32| [(address >> 16) as u16, address as u16];
            let commands = [
                &[0][..],
                &words(STUDIO),
                &[4],
                &words(head),
                &[0x0d],
                &words(REMOTE),
                &[0; 6],
                &[0x0b, 0x8000, 0x8000, 0x7000],
                &words(out),
                &[0x0e],
            ];
            let mut size = 0;
            for (i, &word) in commands.iter().copied().flatten().enumerate() {
                w16(&mut mem, list + 2 * i as u32, word);
                size += 2;
            }
            let mut dsp = Dsp::default();
            assert!(dsp.ax.set_remote_dsp_coefficients(Some(&image)));
            start_test_dma(&mut dsp, &mut mem, out);
            let played = play_test_dma_block(&mut dsp, &mut mem, list, size, 0);
            for frame in played.as_chunks::<2>().0 {
                assert_eq!(*frame, [1600, 0]);
            }
            assert_eq!(dsp.ax.remote_src_blocks(), 0);
            assert_eq!(mem.ram(REMOTE, 36), Some([0xA5; 36].as_slice()));
            assert_eq!(
                mem.ram(state_start, state_len),
                Some(remote_state.as_slice())
            );
        }
    }

    #[test]
    fn remote_output_writes_only_complete_studio_slots_and_preserves_ai() {
        const STUDIO: u32 = 0x9000_5000;
        const REMOTE: [u32; 4] = [0x8000_8000, 0xD000_5220, 0x9000_5600, 0x8000_8200];
        const SHORT: u32 = MEM1_SIZE as u32 - 34;
        let (mut mem, list, pbs, out) = filter_voice(1600);
        let voice = read_pb(&mem, pbs).unwrap();
        let mut dsp = Dsp::default();
        start_test_dma(&mut dsp, &mut mem, out);

        // Main/aux pairs for each remote. Only the first record of each pair
        // goes to the guest ring. Deliberately give its neighbor a distinct value.
        for (i, (start, step)) in [(32770i32, -1i16), (-32772, 2), (1201, -17), (0, 9)]
            .into_iter()
            .enumerate()
        {
            let record = STUDIO + 72 + 12 * i as u32;
            w32(&mut mem, record, start as u32);
            w16(&mut mem, record + 4, step as u16);
            w32(&mut mem, record + 6, 1900 + 100 * i as u32);
            w16(&mut mem, record + 10, 12);
        }
        let words = |address: u32| [(address >> 16) as u16, address as u16];
        for (block, (destinations, active_remote)) in [
            (REMOTE, false),
            ([REMOTE[0], SHORT, 0, REMOTE[3] + 1], false),
            (REMOTE, true),
        ]
        .into_iter()
        .enumerate()
        {
            for address in REMOTE {
                mem.ram_mut(address - 2, 40).unwrap().fill(0xA5);
            }
            mem.ram_mut(0, 36).unwrap().fill(0xA5);
            mem.ram_mut(SHORT, 34).unwrap().fill(0xA5);
            write_pb(&mut mem, pbs, &voice);
            w16(&mut mem, pbs + pb::REMOTE, u16::from(active_remote));
            w16(&mut mem, pbs + 0xD8, u16::from(active_remote));
            let mut commands = vec![0];
            commands.extend(words(STUDIO));
            commands.push(4);
            commands.extend(words(pbs));
            commands.push(0x0d);
            for address in destinations {
                commands.extend(words(address));
            }
            commands.extend([0x0b, 0x8000, 0x8000, 0x7000]);
            commands.extend(words(out));
            commands.push(0x0e);
            for (i, &word) in commands.iter().enumerate() {
                w16(&mut mem, list + 2 * i as u32, word);
            }
            let played = play_test_dma_block(
                &mut dsp,
                &mut mem,
                list,
                (commands.len() * 2) as u16,
                block as u64,
            );
            assert!(played
                .as_chunks::<2>()
                .0
                .iter()
                .all(|frame| *frame == [1600, 0]));
            for (channel, address) in REMOTE.into_iter().enumerate() {
                let expected: [i16; 18] = std::array::from_fn(|i| {
                    let i = i as i16;
                    if block == 2 || (block == 1 && channel != 0) {
                        return 0xA5A5u16 as i16;
                    }
                    match channel {
                        0 if i < 4 => i16::MAX,
                        0 => i16::MAX - (i - 3),
                        1 if i < 3 => i16::MIN,
                        1 => i16::MIN + 2 * (i - 2),
                        2 => 1201 - 17 * i,
                        _ => 0,
                    }
                });
                let actual = std::array::from_fn(|i| r16(&mem, address + 2 * i as u32) as i16);
                assert_eq!(actual, expected, "block {block}, remote {channel}");
                assert_eq!(r16(&mem, address - 2), 0xA5A5);
                assert_eq!(r16(&mem, address + 36), 0xA5A5);
            }
            assert_eq!(mem.ram(0, 36), Some([0xA5; 36].as_slice()));
            assert_eq!(mem.ram(SHORT, 34), Some([0xA5; 34].as_slice()));
            assert_eq!(r16(&mem, pbs + pb::REMOTE), u16::from(active_remote));
            assert_eq!(r16(&mem, pbs + pb::DPOP), 1600);
        }
    }

    #[test]
    fn surround_feedback_modes_apply_their_stereo_matrix_through_ai_dma() {
        const FEEDBACK: u32 = 0x8000_7000;
        const SURROUND: u32 = 0x8000_7800;
        let (mut mem, list, pbs, out) = filter_voice(1600);
        let mut p = read_pb(&mem, pbs).unwrap();
        let start = p.get32(pb::CUR_ADDR);
        p.set(pb::LOOPING, 1);
        p.set32(pb::LOOP_ADDR, start);
        p.set32(pb::END_ADDR, start);
        p.set32(pb::MIXER_CONTROL, 0b1011);
        p.set(pb::MIXER + 4, 0x4000);
        p.set(pb::MIXER + 32, 0x2000);
        write_pb(&mut mem, pbs, &p);
        for i in 0..4 {
            p.set(pb::LAST_SAMPLES + 2 * i, 1600);
        }
        p.set(pb::DPOP, 1600);
        p.set(pb::DPOP + 8, 800);
        p.set(pb::DPOP + 16, 400);
        let mut expected_pb = [0; pb::SIZE];
        p.write_to(&mut expected_pb);

        for i in 0..FRAME {
            let offset = 4 * i as u32;
            let first = [300i32, -200][i % 2] as u32;
            let second = [-400i32, 100][i % 2] as u32;
            w32(&mut mem, FEEDBACK + offset, first);
            w32(&mut mem, FEEDBACK + 4 * FRAME as u32 + offset, second);
        }
        let words = |address: u32| [(address >> 16) as u16, address as u16];
        let mut dsp = Dsp::default();
        start_test_dma(&mut dsp, &mut mem, out);
        for (mode, expected) in [
            [[1900, 1100], [1400, 600]], // Add the first plane to both channels.
            [[1300, 1100], [1800, 600]], // Subtract from left, add to right.
            [[1900, 1200], [1400, 700]], // Add the first plane, subtract the second.
        ]
        .into_iter()
        .enumerate()
        {
            let mut commands = vec![0, 0, 0, mode as u16 + 1];
            commands.extend(words(FEEDBACK));
            commands.push(4);
            commands.extend(words(pbs));
            commands.extend([if mode == 2 { 0x0c } else { 0x0b }, 0x8000]);
            commands.extend(words(SURROUND));
            commands.extend(words(out));
            commands.push(0x0e);
            for (i, &word) in commands.iter().enumerate() {
                w16(&mut mem, list + 2 * i as u32, word);
            }
            let played = play_test_dma_block(
                &mut dsp,
                &mut mem,
                list,
                (commands.len() * 2) as u16,
                mode as u64,
            );
            for (i, &frame) in played.as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(frame, expected[i % 2], "mode {mode}, sample {i}");
                assert_eq!(r32(&mem, SURROUND + 4 * i as u32), 400);
            }
            assert_eq!(mem.ram(pbs, pb::SIZE).unwrap(), expected_pb);
        }
    }

    #[test]
    fn dpl2_commands_return_four_planes_and_feed_back_into_ai_pcm() {
        const PLANE_BYTES: u32 = (FRAME * 4) as u32;
        const FEEDBACK: u32 = 0x8000_7000;
        const SENDS: [[u32; 2]; 2] = [[0x8000_8000, 0x8000_8a00], [0x8000_9000, 0x8000_9a00]];
        // Effect returns come from four independently addressed planes.
        const RETURNS: [[u32; 4]; 2] = [
            [0x8000_a000, 0x8000_a400, 0x8000_a800, 0x8000_ac00],
            [0x8000_b000, 0x8000_b400, 0x8000_b800, 0x8000_bc00],
        ];
        let (mut mem, list, pbs, out) = filter_voice(1024);
        let mut p = read_pb(&mem, pbs).unwrap();
        let start = p.get32(pb::CUR_ADDR);
        p.set(pb::LOOPING, 1);
        p.set32(pb::LOOP_ADDR, start);
        p.set32(pb::END_ADDR, start);
        p.set32(
            pb::MIXER_CONTROL,
            BUS_BITS
                .iter()
                .map(|&bit| 0b1011 << bit)
                .fold(0, |a, b| a | b),
        );
        for (i, gain) in [
            0x8000, 0x4000, // Main left and right
            0x4000, 0x2000, // Aux A
            0x2000, 0x8000, // Aux B
            0x1000, 0x4000, // Aux C
            0x2000, 0x8000, 0x4000, 0x2000, // Surround for all four buses
        ]
        .into_iter()
        .enumerate()
        {
            p.set(pb::MIXER + 4 * i as u32, gain);
        }
        write_pb(&mut mem, pbs, &p);
        for i in 0..4 {
            p.set(pb::LAST_SAMPLES + 2 * i, 1024);
        }
        for (i, sample) in [
            1024, 512, 256, 128, // Left by bus.
            512, 256, 1024, 512, // Right by bus.
            256, 1024, 512, 256, // Surround by bus.
        ]
        .into_iter()
        .enumerate()
        {
            p.set(pb::DPOP + 2 * i as u32, sample);
        }
        let mut expected_pb = [0; pb::SIZE];
        p.write_to(&mut expected_pb);
        let fill_plane = |mem: &mut Mem, address, value: i32| {
            for i in 0..FRAME {
                w32(mem, address + 4 * i as u32, value as u32);
            }
        };
        fill_plane(&mut mem, FEEDBACK, 40);
        fill_plane(&mut mem, FEEDBACK + PLANE_BYTES, -24);
        for (addresses, values) in RETURNS
            .into_iter()
            .zip([[128, -64, 32, -16], [-40, 80, -20, 40]])
        {
            for (address, value) in addresses.into_iter().zip(values) {
                fill_plane(&mut mem, address, value);
            }
        }

        let words = |address: u32| [(address >> 16) as u16, address as u16];
        let mut commands = vec![0, 0, 0, 3];
        commands.extend(words(FEEDBACK));
        commands.push(4);
        commands.extend(words(pbs));
        for (aux, gain) in [0x8000, 0x4000].into_iter().enumerate() {
            commands.extend([8 + aux as u16, gain]);
            commands.extend(SENDS[aux].into_iter().chain(RETURNS[aux]).flat_map(words));
        }
        commands.extend([0x0d, 0, 0, 0, 0, 0, 0, 0, 0]);
        commands.extend([0x0c, 0x8000]);
        commands.extend(words(FEEDBACK));
        commands.extend(words(out));
        commands.push(0x0e);
        for (i, &word) in commands.iter().enumerate() {
            w16(&mut mem, list + 2 * i as u32, word);
        }

        let mut dsp = Dsp::default();
        dsp.ax.set_native_linear_pcm16(true);
        dsp.ax.last_aux_volume[1] = 0x4000;
        start_test_dma(&mut dsp, &mut mem, out);
        let check_plane = |mem: &Mem, address, expected: i32| {
            let data = mem.ram(address, PLANE_BYTES as usize).unwrap();
            assert!(data
                .as_chunks::<4>()
                .0
                .iter()
                .all(|bytes| *bytes == expected.to_be_bytes()));
        };
        for (block, (aux_return, pcm, feedback)) in [
            (false, [1064, 536], [256, 128]),
            (true, [1388, 360], [278, 132]),
            (true, [1410, 356], [278, 132]),
        ]
        .into_iter()
        .enumerate()
        {
            dsp.ax.aux_return = aux_return;
            let played = play_test_dma_block(
                &mut dsp,
                &mut mem,
                list,
                (2 * commands.len()) as u16,
                block as u64,
            );
            // Mix the constant voice with the previous feedback (+L, -R), then
            // add the A returns at unity and the B returns at half gain.
            for (i, frame) in played.as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(*frame, pcm, "AI block {block}, sample {i}");
            }
            check_plane(&mem, FEEDBACK, feedback[0]);
            check_plane(&mem, FEEDBACK + PLANE_BYTES, feedback[1]);
            for (aux, values) in [[512, 256, 1024, 512], [256, 1024, 512, 256]]
                .into_iter()
                .enumerate()
            {
                for (ch, value) in values[..3].iter().copied().enumerate() {
                    check_plane(&mem, SENDS[aux][0] + ch as u32 * PLANE_BYTES, value);
                }
                check_plane(&mem, SENDS[aux][1], values[3]);
            }
            assert_eq!(mem.ram(pbs, pb::SIZE).unwrap(), expected_pb);
            assert_eq!(dsp.ax.native_linear_pcm16_blocks(), block as u64 + 1);
        }
    }

    #[test]
    fn native_linear_source_keeps_filters_and_aux_buses_exact_through_ai_dma() {
        const SURROUND: u32 = 0x8000_7000;
        const SENDS: [u32; 3] = [0x8000_8000, 0x8000_9000, 0x8000_A000];
        const INTRO: [i16; 7] = [2048, 4096, 6144, -4096, 8192, -2048, -1024];
        const LOOP_PCM: [i16; 3] = [2560, -3072, 512];
        // The first block ends just before the loop start, the next wraps repeatedly.
        const LOOP_START: usize = 532;
        const STEP: u32 = 0x5_8000;
        const BUS_MASK: u32 = 0x7FFF_001F; // All modeled channels and ramps.
        const STEPS: [u16; 3] = [0, 0x20, 0x10];
        let gain = |bus, channel: usize, frame: usize| {
            ([0x8000, 0x4000, 0x2000][channel] >> bus) + i32::from(STEPS[channel]) * frame as i32
        };
        let volume_offset = |bus, channel| match channel {
            0 => pb::MIXER + 8 * bus,
            1 => pb::MIXER + 8 * bus + 4,
            _ => pb::MIXER + 32 + 4 * bus,
        };
        let aux_return = |aux: usize, channel: usize| [256, -128, 64][channel] * (aux as i32 + 1);
        let planar_addr = |base, channel, frame| base + 4 * (channel * FRAME + frame) as u32;
        let samples: Vec<_> = INTRO
            .into_iter()
            .cycle()
            .take(LOOP_START)
            .chain(LOOP_PCM)
            .collect();
        let (mut reference_mem, list, pbs, out, start) =
            linear_pcm16_fixture(&samples, STEP, LOOP_START);
        let (mut native_mem, _, _, _, _) = linear_pcm16_fixture(&samples, STEP, LOOP_START);
        let mut reference = Dsp::default();
        let mut native = Dsp::default();
        native.ax.set_native_linear_pcm16(true);

        for (dsp, mem) in [
            (&mut reference, &mut reference_mem),
            (&mut native, &mut native_mem),
        ] {
            let mut p = read_pb(mem, pbs).unwrap();
            p.set32(pb::MIXER_CONTROL, BUS_MASK);
            p.set(pb::LPF, 1);
            p.set(pb::LPF + 4, 0x4000); // Half input and half prior output.
            p.set(pb::LPF + 6, 0x4000);
            p.set(pb::BIQUAD, 1);
            p.set(pb::BIQUAD + 10, 0x1000); // Quarter input, quarter prior input,
            p.set(pb::BIQUAD + 12, 0x1000); // and half prior output.
            p.set(pb::BIQUAD + 16, 0x2000);
            for bus in 0..4 {
                for (channel, step) in STEPS.into_iter().enumerate() {
                    let offset = volume_offset(bus as u32, channel);
                    p.set(offset, gain(bus, channel, 0) as u16);
                    p.set(offset + 2, step);
                }
            }
            write_pb(mem, pbs, &p);

            let mut words = vec![0, 0, 0, 4, (pbs >> 16) as u16, pbs as u16];
            for (aux, send) in SENDS.into_iter().enumerate() {
                let receive = send + 0x800;
                for channel in 0..3 {
                    for i in 0..FRAME {
                        w32(
                            mem,
                            planar_addr(receive, channel, i),
                            aux_return(aux, channel) as u32,
                        );
                    }
                }
                words.extend([
                    5 + aux as u16,
                    0x8000,
                    (send >> 16) as u16,
                    send as u16,
                    (receive >> 16) as u16,
                    receive as u16,
                ]);
            }
            words.extend([
                0xB,
                0x8000,
                (SURROUND >> 16) as u16,
                SURROUND as u16,
                (out >> 16) as u16,
                out as u16,
                0xE,
            ]);
            for (i, word) in words.into_iter().enumerate() {
                w16(mem, list + 2 * i as u32, word);
            }
            dsp.ax.aux_return = true;
            start_test_dma(dsp, mem, out);
        }

        let source = |index| {
            i32::from(if index < LOOP_START {
                INTRO[index % INTRO.len()]
            } else {
                LOOP_PCM[(index - LOOP_START) % LOOP_PCM.len()]
            })
        };
        let mut low_pass = 0;
        let mut biquad_state = [0; 4];
        for block in 0..2 {
            let expected = play_test_dma_block(&mut reference, &mut reference_mem, list, 62, block);
            let actual = play_test_dma_block(&mut native, &mut native_mem, list, 62, block);
            assert_eq!(actual, expected);
            assert_test_ram_equal(&native_mem, &reference_mem, block);
            assert_eq!(native.ax.native_linear_pcm16_blocks(), block + 1);
            assert_eq!(reference.ax.native_linear_pcm16_blocks(), 0);
            assert_eq!(native.command_lists, reference.command_lists);
            assert_eq!(native.ai_blocks, reference.ai_blocks);

            for (i, frame) in actual.as_chunks::<2>().0.iter().enumerate() {
                let frame_index = block as usize * FRAME + i;
                let index = 11 * frame_index / 2; // 5.5 source samples per output frame.
                let input = if frame_index.is_multiple_of(2) {
                    source(index)
                } else {
                    (source(index) + source(index + 1)) / 2
                };
                low_pass = (input + low_pass) >> 1;
                let [x1, _, y1, _] = biquad_state;
                let y = (f64::from(low_pass + x1 + 2 * y1) / 4.0).round_ties_even() as i32;
                biquad_state = [low_pass, x1, y, y1];

                let main: [i32; 3] = std::array::from_fn(|channel| {
                    ((y * gain(0, channel, frame_index)) >> 15)
                        + (0..3).map(|aux| aux_return(aux, channel)).sum::<i32>()
                });
                assert_eq!(*frame, [main[0] as i16, main[1] as i16]);
                assert_eq!(r32(&native_mem, SURROUND + 4 * i as u32) as i32, main[2]);
                for (aux, send) in SENDS.into_iter().enumerate() {
                    for channel in 0..3 {
                        let expected = (y * gain(aux + 1, channel, frame_index)) >> 15;
                        assert_eq!(
                            r32(&native_mem, planar_addr(send, channel, i)) as i32,
                            expected
                        );
                    }
                }
            }
            let p = read_pb(&native_mem, pbs).unwrap();
            let (cursor, history) = if block == 0 {
                (531, [6144, -4096, 8192, -2048])
            } else {
                (534, [-3072, 512, 2560, -3072])
            };
            assert_eq!(p.get32(pb::CUR_ADDR), start + cursor);
            assert_eq!(
                [0, 2, 4, 6].map(|off| p.get_i(pb::LAST_SAMPLES + off)),
                history
            );
            assert_eq!(p.get_i(pb::LPF + 2) as i32, low_pass);
            assert_eq!(
                [2, 4, 6, 8].map(|off| i32::from(p.get_i(pb::BIQUAD + off))),
                biquad_state
            );
            let next_frame = (block as usize + 1) * FRAME;
            for bus in 0..4 {
                for channel in 0..3 {
                    let offset = volume_offset(bus as u32, channel);
                    assert_eq!(i32::from(p.get(offset)), gain(bus, channel, next_frame));
                    let last = (biquad_state[2] * gain(bus, channel, next_frame - 1)) >> 15;
                    assert_eq!(
                        i32::from(p.get_i(pb::DPOP + 2 * (4 * channel + bus) as u32)),
                        last
                    );
                }
            }
        }
    }

    #[test]
    fn native_linear_src_checks_the_reference_phase_addition_bound() {
        let source = [100, 200, 300, 400, 500];
        let (mem, _, pbs, _, start) = linear_pcm16_fixture(&source, 0xFFFF_0000, 0);
        let mut p = read_pb(&mem, pbs).unwrap();
        p.set(pb::LOOPING, 0);
        let mut acc = Accel::load(&p);
        let mut fraction = 0xFFFF;
        let mut hist = [0, 100, 200, 300];

        assert!(acc
            .native_source_frame(
                &mem,
                NativeSrc::Linear(0xFFFF_0001),
                &mut fraction,
                &mut hist
            )
            .is_none());
        assert_eq!(acc.cur, start + 3);
        assert!(!acc.ended);
        assert_eq!(fraction, 0xFFFF);
        assert_eq!(hist, [0, 100, 200, 300]);

        let samples = acc
            .native_source_frame(
                &mem,
                NativeSrc::Linear(0xFFFF_0000),
                &mut fraction,
                &mut hist,
            )
            .unwrap();
        assert_eq!(samples[0], 199);
        assert_eq!(samples[1..], [0; FRAME - 1]);
        assert_eq!(acc.cur, start);
        assert!(acc.ended);
        assert_eq!(fraction, 0xFFFF);
        assert_eq!(hist, [0; 4]);
    }

    fn linear_adpcm_fixture(
        ratio: u32,
        looping: bool,
        header_half: bool,
    ) -> (Mem, u32, u32, u32, u32) {
        const DATA: u32 = 0x8000_5000;
        let (mut mem, list, pbs, out) = filter_voice(0);
        for (i, byte) in [
            [0x11, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F],
            [0x22, 0x2E, 0x2E, 0x2E, 0x2E, 0x2E, 0x2E, 0x2E],
        ]
        .into_iter()
        .flatten()
        .enumerate()
        {
            mem.write_u8(DATA + i as u32, byte).unwrap();
        }
        let start = (DATA & 0x1FFF_FFFF) * 2;
        let mut p = read_pb(&mem, pbs).unwrap();
        p.set(pb::FORMAT, FMT_ADPCM);
        p.set(pb::SRC_TYPE, 1);
        p.set32(pb::RATIO, ratio);
        p.set(pb::FRAC, 0x2000);
        p.set(pb::LOOPING, u16::from(looping));
        p.set32(pb::CUR_ADDR, start + u32::from(header_half));
        p.set32(pb::END_ADDR, start + 23);
        p.set32(pb::LOOP_ADDR, if looping { start + 6 } else { start - 16 });
        p.set(pb::LOOP_PRED_SCALE, 0x12);
        p.set(pb::LOOP_YN1, -7i16 as u16);
        p.set(pb::LOOP_YN2, 11);
        p.set(pb::COEFS + 4, 2048); // Predictor 1 reads the most recent sample.
        p.set(pb::COEFS + 10, 2048); // Predictor 2 reads the previous sample.
        p.set(pb::YN1, 10);
        p.set(pb::YN2, 6);
        for (offset, sample) in [(0, 0), (2, 100), (4, -100), (6, 30)] {
            p.set(pb::LAST_SAMPLES + offset, sample as u16);
        }
        p.set32(pb::MIXER_CONTROL, 0b11);
        p.set(pb::MIXER + 4, 0x4000);
        write_pb(&mut mem, pbs, &p);
        (mem, list, pbs, out, start)
    }

    #[test]
    fn cubic_src_keeps_and_saturates_both_signed_pcm_rails_through_ai() {
        const MIN: i16 = i16::MIN;
        const MAX: i16 = i16::MAX;
        for native in [false, true] {
            // The half-phase weights are [-1, 9, 9, -1]/16. A constant
            // window is unchanged. Opposite outer taps overshoot, then
            // the outgoing tap yields two midrange samples as it shifts.
            for (rail, history, prefix) in [
                (MIN, [MIN; 4], [MIN; 4]),
                (MAX, [MAX; 4], [MAX; 4]),
                (MIN, [MAX, MIN, MIN, MAX], [MIN, 4095, 4095, MIN]),
                (MAX, [MIN, MAX, MAX, MIN], [MAX, -4096, -4096, MAX]),
            ] {
                let (mut mem, list, pbs, out, start) =
                    linear_pcm16_fixture(&[rail; 4], 0x1_0000, 0);
                let mut p = read_pb(&mem, pbs).unwrap();
                p.set(pb::SRC_TYPE, 0);
                p.set(pb::FRAC, 0x8000);
                p.set32(pb::MIXER_CONTROL, 3);
                p.set(pb::MIXER + 4, 0x8000);
                for (i, sample) in history.into_iter().enumerate() {
                    p.set(pb::LAST_SAMPLES + 2 * i as u32, sample as u16);
                }
                write_pb(&mut mem, pbs, &p);

                let mut dsp = Dsp::default();
                dsp.ax.set_native_cubic_src(native);
                start_test_dma(&mut dsp, &mut mem, out);
                let pcm = play_test_dma_block(&mut dsp, &mut mem, list, 26, 0);
                assert_eq!(
                    &pcm[..8],
                    prefix.map(|sample| [sample; 2]).as_flattened(),
                    "native cubic {native}, history {history:?}"
                );
                assert_eq!(&pcm[8..], &[rail; 2 * (FRAME - 4)]);
                assert_eq!(dsp.ax.native_cubic_src_blocks(), u64::from(native));
                let p = read_pb(&mem, pbs).unwrap();
                assert_eq!(p.get(pb::FRAC), 0x8000);
                assert_eq!(p.get32(pb::CUR_ADDR), start + 3);
                assert_eq!(p.get(pb::RUNNING), 1);
            }
        }
    }

    #[test]
    fn opted_in_cubic_src_matches_interpreter_through_ax_and_ai_dma() {
        for (format, ratio, looping, header_half) in [
            (FMT_PCM16, 0x8000, true, false),
            (FMT_PCM8, 0x7_4001, true, false),
            (FMT_ADPCM, 0x5_4001, true, false),
            (FMT_ADPCM, 0x6001, false, false),
            (FMT_ADPCM, 0x5_4001, true, true),
        ] {
            let setup = || {
                let source = [-32768, 30_000, 29_999, -17_000, 21_000, -3000, 8000];
                let (mut mem, list, pbs, out, start) = if format == FMT_ADPCM {
                    linear_adpcm_fixture(ratio, looping, header_half)
                } else {
                    linear_pcm16_fixture(&source, ratio, 1)
                };
                let mut p = read_pb(&mem, pbs).unwrap();
                p.set(pb::SRC_TYPE, 0);
                p.set(pb::FRAC, 0x8000);
                for (i, sample) in [-32768i16, 30_000, 30_000, -32768].into_iter().enumerate() {
                    p.set(pb::LAST_SAMPLES + 2 * i as u32, sample as u16);
                }
                if format == FMT_PCM8 {
                    let start = start * 2;
                    let bytes = [0x80, 0x71, 0x5E, 0xA0, 0x44, 0xF2, 0x11];
                    mem.ram_mut(0x8000_0000 | start, bytes.len())
                        .unwrap()
                        .copy_from_slice(&bytes);
                    p.set(pb::FORMAT, FMT_PCM8);
                    p.set32(pb::CUR_ADDR, start + 3);
                    p.set32(pb::LOOP_ADDR, start + 1);
                    p.set32(pb::END_ADDR, start + bytes.len() as u32 - 1);
                }
                if format == FMT_ADPCM && looping {
                    p.set(pb::IS_STREAM, 1);
                }
                p.set32(pb::MIXER_CONTROL, 3);
                p.set(pb::MIXER + 4, 0x4000);
                write_pb(&mut mem, pbs, &p);
                (mem, list, pbs, out)
            };
            let (mut reference_mem, list, pbs, out) = setup();
            let (mut native_mem, _, _, _) = setup();
            let mut reference = Dsp::default();
            let mut native = Dsp::default();
            // Existing opt-ins leave cubic voices on the comparison path.
            reference.ax.set_native_linear_pcm8(true);
            reference.ax.set_native_linear_pcm16(true);
            reference.ax.set_native_linear_adpcm(true);
            native.ax.set_native_cubic_src(true);
            start_test_dma(&mut reference, &mut reference_mem, out);
            start_test_dma(&mut native, &mut native_mem, out);

            let mut native_blocks = 0;
            for block in 0..3 {
                if block == 2 && looping {
                    // A reserved SRC mode continues through the interpreter.
                    w16(&mut reference_mem, pbs + pb::SRC_TYPE, 3);
                    w16(&mut native_mem, pbs + pb::SRC_TYPE, 3);
                }
                let expected =
                    play_test_dma_block(&mut reference, &mut reference_mem, list, 26, block);
                let actual = play_test_dma_block(&mut native, &mut native_mem, list, 26, block);
                assert_eq!(actual, expected, "format {format:#x}, AI DMA block {block}");
                assert_test_ram_equal(&native_mem, &reference_mem, block);
                if block == 0 {
                    // At phase 1/2, weights [-1, 9, 9, -1]/16 overshoot
                    // full scale. The AX mixer sends half the clipped sample right.
                    assert_eq!(actual[..2], [32767, 16383]);
                    if header_half {
                        // Only the first block starts on the reserved nibble.
                        let cursor = read_pb(&native_mem, pbs).unwrap().get32(pb::CUR_ADDR);
                        assert_ne!(cursor & 15, 1);
                    }
                }
                if !looping {
                    let p = read_pb(&native_mem, pbs).unwrap();
                    assert_eq!(p.get(pb::RUNNING), 0);
                    assert_eq!(p.get32(pb::CUR_ADDR), p.get32(pb::LOOP_ADDR));
                    assert_eq!(p.get(pb::PRED_SCALE), 0x22);
                    assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [-14, 36]);
                    assert_eq!(native.ax.voices_ended, 1);
                    if block != 0 {
                        assert!(actual.iter().all(|&sample| sample == 0));
                    }
                }
                if block == 0 && !header_half || block == 1 && looping {
                    native_blocks += 1;
                }
                assert_eq!(native.ax.native_cubic_src_blocks(), native_blocks);
                assert_eq!(reference.ax.native_cubic_src_blocks(), 0);
                assert_eq!(reference.ax.native_linear_pcm8_blocks(), 0);
                assert_eq!(reference.ax.native_linear_pcm16_blocks(), 0);
                assert_eq!(reference.ax.native_linear_adpcm_blocks(), 0);
            }
        }
    }

    #[test]
    fn opted_in_linear_adpcm_matches_the_reference_through_ai_dma() {
        // Predictor 1 adds alternating ±2 to the latest sample. The next
        // header selects a two-sample delay and alternating ±8 residuals.
        let prefix = [100i16, -100, 30];
        let intro: [i16; 20] = [
            12, 10, 12, 10, 12, 10, 12, 10, 12, 10, 12, 10, 12, 10, 20, 2, 28, -6, 36, -14,
        ];
        // Starting at nibble 6 uses the loop's scale 4 and recent sample -7.
        let cycle: [i16; 16] = [
            -3, -7, -3, -7, -3, -7, -3, -7, -3, -7, 5, -15, 13, -23, 21, -31,
        ];
        for (ratio, looping, header_half) in [
            (0x6001, true, false),
            (0x6001, false, false),
            (0x5_4001, true, false),
            (0x5_4001, false, false),
            (0x5_4001, true, true),
        ] {
            let (mut reference_mem, list, pbs, out, start) =
                linear_adpcm_fixture(ratio, looping, header_half);
            let (mut native_mem, _, _, _, _) = linear_adpcm_fixture(ratio, looping, header_half);
            let mut reference = Dsp::default();
            let mut native = Dsp::default();
            reference.ax.set_native_linear_pcm16(true);
            native.ax.set_native_linear_adpcm(true);
            start_test_dma(&mut reference, &mut reference_mem, out);
            start_test_dma(&mut native, &mut native_mem, out);

            let source = |i: usize| {
                if i < prefix.len() {
                    i32::from(prefix[i])
                } else if i < prefix.len() + intro.len() {
                    i32::from(intro[i - prefix.len()])
                } else if looping {
                    i32::from(cycle[(i - prefix.len() - intro.len()) % cycle.len()])
                } else {
                    0
                }
            };
            let blocks = if header_half { 1 } else { 2 };
            for block in 0..blocks {
                let expected =
                    play_test_dma_block(&mut reference, &mut reference_mem, list, 26, block);
                let actual = play_test_dma_block(&mut native, &mut native_mem, list, 26, block);
                assert_eq!(actual, expected, "ADPCM DMA block {block}");
                assert_test_ram_equal(&native_mem, &reference_mem, block);
                assert_eq!(native.ax.native_linear_pcm16_blocks(), 0);
                assert_eq!(reference.ax.native_linear_adpcm_blocks(), 0);
                if header_half {
                    assert_eq!(native.ax.native_linear_adpcm_blocks(), 0);
                    continue;
                }

                let active_blocks = if looping { block + 1 } else { 1 };
                for (i, frame) in actual.as_chunks::<2>().0.iter().enumerate() {
                    let left = if looping || block == 0 {
                        let position = 0x2000 + ratio as usize * (block as usize * FRAME + i);
                        let index = position >> 16;
                        let frac = (position & 0xFFFF) as i32;
                        (source(index) * (65_536 - frac) + source(index + 1) * frac) / 65_536
                    } else {
                        0
                    };
                    assert_eq!(
                        *frame,
                        [left as i16, (left >> 1) as i16],
                        "block {block}, frame {i}"
                    );
                }
                let p = read_pb(&native_mem, pbs).unwrap();
                let (cursor, pred, yn) = match (looping, ratio, block) {
                    (true, 0x6001, 0) => (start + 6, 0x12, [-7, 11]),
                    (true, 0x5_4001, 1) => (start + 20, 0x22, [-15, 5]),
                    (true, _, _) => (start + 10, 0x12, [-7, -3]),
                    _ => (start - 16, 0x22, [-14, 36]),
                };
                assert_eq!(p.get32(pb::CUR_ADDR), cursor);
                assert_eq!(p.get(pb::PRED_SCALE), pred);
                assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], yn);
                assert_eq!(p.get(pb::FRAC), 0x2000 + active_blocks as u16 * 96);
                assert_eq!(p.get(pb::RUNNING), u16::from(looping));
                let shifts = (0x2000 + ratio as usize * active_blocks as usize * FRAME) >> 16;
                assert_eq!(
                    [0, 2, 4, 6].map(|off| p.get_i(pb::LAST_SAMPLES + off)),
                    [shifts - 1, shifts, shifts + 1, shifts + 2].map(|i| source(i) as i16)
                );
                assert_eq!(native.ax.voices_ended, u64::from(!looping));
                assert_eq!(native.ax.native_linear_adpcm_blocks(), active_blocks);
            }
        }
    }

    #[test]
    fn native_adpcm_follows_forward_jump_in_all_src_modes_through_ai() {
        assert_forward_source_through_ai(FMT_ADPCM);
    }

    #[test]
    fn native_pcm_follows_forward_jump_in_all_src_modes_through_ai() {
        for format in [FMT_PCM8, FMT_PCM16] {
            assert_forward_source_through_ai(format);
        }
    }

    fn fixture_src_mode(
        ax: &mut Ax,
        format: u16,
        src: &NativeSrc<'_>,
        image: &[u8],
    ) -> (u16, fn(&Ax) -> u64) {
        match src {
            NativeSrc::Linear(_) | NativeSrc::Unresampled => {
                let covered = match format {
                    FMT_PCM8 => {
                        ax.set_native_linear_pcm8(true);
                        Ax::native_linear_pcm8_blocks
                    }
                    FMT_PCM16 => {
                        ax.set_native_linear_pcm16(true);
                        Ax::native_linear_pcm16_blocks
                    }
                    _ => {
                        ax.set_native_linear_adpcm(true);
                        Ax::native_linear_adpcm_blocks
                    }
                };
                let src_type = if matches!(src, NativeSrc::Linear(_)) {
                    1
                } else {
                    2
                };
                (src_type, covered)
            }
            NativeSrc::Cubic(_) => {
                ax.set_native_cubic_src(true);
                (0, Ax::native_cubic_src_blocks)
            }
            NativeSrc::FixedLinear(_) => {
                ax.set_native_fixed_src1(true);
                (1, Ax::native_fixed_src1_blocks)
            }
            NativeSrc::Polyphase(..) => {
                assert!(ax.set_native_polyphase_src(Some(image)));
                (0, Ax::native_polyphase_src_blocks)
            }
            NativeSrc::Direct => {
                ax.set_native_direct_src2(true);
                (2, Ax::native_direct_src2_blocks)
            }
        }
    }

    fn fixture_src_sample(src: &NativeSrc<'_>, frame: usize, sample: impl Fn(usize) -> i32) -> i16 {
        // Authored ratios are integral steps of one quarter with an initial quarter phase.
        let ratio = match *src {
            NativeSrc::Linear(ratio)
            | NativeSrc::Cubic(ratio)
            | NativeSrc::FixedLinear(ratio)
            | NativeSrc::Polyphase(ratio, _) => ratio,
            NativeSrc::Unresampled => return sample(frame + 2) as i16,
            NativeSrc::Direct => return sample(frame + 4) as i16,
        };
        assert!(ratio.is_multiple_of(0x4000));
        let step = (ratio / 0x4000) as usize;
        let phase_before = 1 + frame * step;
        let phase_after = phase_before + step;
        let (before, phase) = (phase_before / 4, (phase_before % 4) as i32);
        let (after, next_phase) = (phase_after / 4, (phase_after % 4) as i32);
        // Quarter-phase Catmull-Rom tap numerators over 128.
        const CUBIC: [[i32; 4]; 4] = [
            [0, 128, 0, 0],
            [-9, 111, 29, -3],
            [-8, 72, 72, -8],
            [-3, 29, 111, -9],
        ];
        let expected = match src {
            NativeSrc::Linear(_) => {
                (sample(before + 1) * (4 - phase) + sample(before + 2) * phase) / 4
            }
            NativeSrc::Cubic(_) => {
                let sum: i32 = CUBIC[phase as usize]
                    .into_iter()
                    .enumerate()
                    .map(|(tap, weight)| sample(before + tap) * weight)
                    .sum();
                (sum + sum.signum() * 64) / 128
            }
            NativeSrc::FixedLinear(_) => {
                (sample(after) * (4 - next_phase) + sample(after + 1) * next_phase).div_euclid(4)
            }
            NativeSrc::Polyphase(..) => sample(after + 3).div_euclid(2),
            NativeSrc::Unresampled | NativeSrc::Direct => unreachable!(),
        };
        expected as i16
    }

    fn assert_forward_source_through_ai(format: u16) {
        const OLD: u32 = 0x8000_0000 + MEM1_SIZE as u32 - 16;
        const NEW: u32 = 0x9000_1000;
        const RATIO: u32 = 0x4000;
        const FRAC: u16 = 0x4000;
        const SEED: [i16; 4] = [10, 40, -60, 80];
        let mut image = [0; 4096];
        for row in image[..1024].as_chunks_mut::<8>().0 {
            row[6..].copy_from_slice(&0x4000u16.to_be_bytes());
        }
        let coefficients = polyphase::Coefficients::from_image(&image).unwrap();
        let adpcm = format == FMT_ADPCM;
        let pcm8 = format == FMT_PCM8;
        let width = if pcm8 { 1 } else { 2 };
        let address = |base| {
            let physical = base & 0x1FFF_FFFF;
            if adpcm {
                physical * 2
            } else {
                physical / width
            }
        };
        let start = address(OLD) + if adpcm { 14 } else { 0 };
        let end = start + if adpcm { 5 } else { 3 };
        let target = address(NEW);
        let pcm = |i: usize| {
            let value = if i < 4 {
                [-7, 11, -31, 40][i]
            } else {
                [-13, 29, -2, 7][(i - 4) % 4]
            };
            value * if pcm8 { 256 } else { 257 }
        };
        let source = |i: usize| -> i32 {
            if !adpcm && i >= 4 {
                return pcm(i - 4);
            }
            match i {
                0..4 => i32::from(SEED[i]),
                4..8 => [1, 2, 12, 16][i - 4],
                _ => {
                    let n = i - 8;
                    [-2, 3][n % 2] * (1 << ((n / 14) % 3 + 1))
                }
            }
        };
        for src in [
            NativeSrc::Linear(RATIO),
            NativeSrc::Cubic(RATIO),
            NativeSrc::FixedLinear(RATIO),
            NativeSrc::Polyphase(RATIO, coefficients.bank(0).unwrap()),
            NativeSrc::Unresampled,
            NativeSrc::Direct,
        ] {
            let (mut mem, list, pbs, out) = filter_voice(0);
            if adpcm {
                mem.write_u8(OLD + 7, 0x12).unwrap(); // The old frame's last two samples.
                mem.write_u8(OLD + 8, 0x02).unwrap(); // The terminal frame scales by four.
                mem.write_u8(OLD + 9, 0x34).unwrap();
                for (i, frame) in mem
                    .ram_mut(NEW, 16 * 8)
                    .unwrap()
                    .as_chunks_mut::<8>()
                    .0
                    .iter_mut()
                    .enumerate()
                {
                    frame[0] = (i % 3 + 1) as u8;
                    frame[1..].fill(0xE3);
                }
            } else {
                for i in 0..2 * FRAME {
                    let addr = if i < 4 {
                        OLD + i as u32 * width
                    } else {
                        NEW + (i - 4) as u32 * width
                    };
                    if pcm8 {
                        mem.write_u8(addr, (pcm(i) >> 8) as u8).unwrap();
                    } else {
                        w16(&mut mem, addr, pcm(i) as u16);
                    }
                }
            }
            let mut dsp = Dsp::default();
            let (src_type, covered) = fixture_src_mode(&mut dsp.ax, format, &src, &image);
            let mut p = read_pb(&mem, pbs).unwrap();
            p.set(pb::FORMAT, format);
            p.set(pb::IS_STREAM, u16::from(!adpcm));
            p.set(
                pb::ADPCM_GAIN,
                match format {
                    FMT_PCM8 => 0x100,
                    FMT_PCM16 => 0x800,
                    _ => 0,
                },
            );
            p.set(pb::SRC_TYPE, src_type);
            p.set32(pb::MIXER_CONTROL, 3);
            p.set(pb::MIXER + 4, 0x8000);
            p.set(pb::FRAC, FRAC);
            p.set32(pb::RATIO, RATIO);
            p.set(pb::LOOPING, 1);
            p.set32(pb::CUR_ADDR, start);
            p.set32(pb::END_ADDR, end);
            p.set32(pb::LOOP_ADDR, target); // A different RAM bank (ADPCM starts at a header).
            p.set(pb::LOOP_PRED_SCALE, 0x0F);
            for (i, sample) in SEED.into_iter().enumerate() {
                p.set(pb::LAST_SAMPLES + 2 * i as u32, sample as u16);
            }
            write_pb(&mut mem, pbs, &p);
            start_test_dma(&mut dsp, &mut mem, out);
            for block in 0..2 {
                let pcm = play_test_dma_block(&mut dsp, &mut mem, list, 26, block);
                assert_eq!(
                    covered(&dsp.ax),
                    block + 1,
                    "format {format}, SRC {src_type}, DMA {block}"
                );
                for (i, &stereo) in pcm.as_chunks::<2>().0.iter().enumerate() {
                    let i = block as usize * FRAME + i;
                    assert_eq!(
                        stereo,
                        [fixture_src_sample(&src, i, source); 2],
                        "SRC {src_type}, frame {i}"
                    );
                }
                let samples = (block as usize + 1) * if src_type == 2 { FRAME } else { FRAME / 4 };
                let from_target = (samples - 4) as u32;
                let (frame, offset) = (from_target / 14, from_target % 14);
                let p = read_pb(&mem, pbs).unwrap();
                let cursor = if adpcm {
                    target + 16 * frame + if offset == 0 { 0 } else { offset + 2 }
                } else {
                    target + from_target
                };
                assert_eq!(p.get32(pb::CUR_ADDR), cursor);
                assert_eq!(p.get32(pb::END_ADDR), end);
                assert_eq!(
                    p.get(pb::PRED_SCALE),
                    if adpcm {
                        (((from_target - 1) / 14) % 3 + 1) as u16
                    } else {
                        0x0F
                    }
                );
                assert_eq!(
                    [p.get_i(pb::YN1), p.get_i(pb::YN2)],
                    [source(samples + 3) as i16, source(samples + 2) as i16]
                );
                assert_eq!(
                    std::array::from_fn(|i| p.get_i(pb::LAST_SAMPLES + 2 * i as u32)),
                    std::array::from_fn::<_, 4, _>(|i| source(samples + i) as i16)
                );
                assert_eq!(p.get(pb::FRAC), FRAC);
                assert_eq!(p.get(pb::RUNNING), 1);
            }
        }
    }

    #[test]
    fn native_streaming_one_shot_stops_through_ai_in_all_src_modes() {
        const DATA: u32 = 0x8000_5000;
        const STOP: u32 = 0x9000_1000;
        const PHASE: u16 = 0x4000;
        const SEED: [i16; 4] = [10, 40, -60, 80];
        let mut image = [0; 4096];
        for row in image[..1024].as_chunks_mut::<8>().0 {
            row[6..].copy_from_slice(&0x4000u16.to_be_bytes());
        }
        let coefficients = polyphase::Coefficients::from_image(&image).unwrap();
        let bank = coefficients.bank(0).unwrap();
        for (format, gain, width) in [
            (FMT_PCM8, 0x100, 1),
            (FMT_PCM16, 0x800, 2),
            (FMT_ADPCM, 0, 1),
        ] {
            let adpcm = format == FMT_ADPCM;
            let address = |base| {
                let physical = base & 0x1FFF_FFFF;
                if adpcm {
                    physical * 2
                } else {
                    physical / width
                }
            };
            let cursor = |index: usize| {
                let i = index as u32;
                address(DATA) + if adpcm { 16 * (i / 14) + 2 + i % 14 } else { i }
            };
            let stop = address(STOP) + u32::from(adpcm) * 2;
            let pcm = |i: usize| -> i32 {
                if adpcm {
                    [-2, 3][i % 2] * (1 << (i / 14 % 3 + 1))
                } else {
                    [-13, 29, -2, 7][i % 4] * if width == 1 { 256 } else { 257 }
                }
            };
            for ratio in [0x4000, 0x5_0000] {
                let poly_ratio = ratio.min(0x4_0000);
                let inputs = FRAME * ratio as usize / 65536;
                let poly_inputs = FRAME * poly_ratio as usize / 65536;
                for (src, fetches) in [
                    (NativeSrc::Linear(ratio), inputs),
                    (NativeSrc::Cubic(ratio), inputs),
                    (NativeSrc::FixedLinear(ratio), inputs),
                    (NativeSrc::Polyphase(poly_ratio, bank), poly_inputs),
                    (NativeSrc::Unresampled, FRAME),
                    (NativeSrc::Direct, FRAME),
                ] {
                    for remaining in [3, fetches, fetches + 1] {
                        let (mut mem, list, pbs, out) = filter_voice(0);
                        // Both the bytes after END and the stop address are nonzero.
                        mem.ram_mut(STOP, 16).unwrap().fill(0x7F);
                        if adpcm {
                            let packed = (remaining.div_ceil(14) + 1) * 8;
                            for (i, frame) in mem
                                .ram_mut(DATA, packed)
                                .unwrap()
                                .as_chunks_mut::<8>()
                                .0
                                .iter_mut()
                                .enumerate()
                            {
                                frame[0] = (i % 3 + 1) as u8;
                                frame[1..].fill(0xE3);
                            }
                        } else {
                            for i in 0..remaining + 4 {
                                let addr = DATA + i as u32 * width;
                                if width == 1 {
                                    mem.write_u8(addr, (pcm(i) >> 8) as u8).unwrap();
                                } else {
                                    w16(&mut mem, addr, pcm(i) as u16);
                                }
                            }
                        }
                        let mut dsp = Dsp::default();
                        let (src_type, covered) =
                            fixture_src_mode(&mut dsp.ax, format, &src, &image);
                        let mut p = read_pb(&mem, pbs).unwrap();
                        p.set(pb::FORMAT, format);
                        p.set(pb::ADPCM_GAIN, gain);
                        p.set(pb::IS_STREAM, 1);
                        p.set(pb::LOOPING, 0);
                        p.set(pb::SRC_TYPE, src_type);
                        p.set(pb::FRAC, PHASE);
                        p.set(pb::PRED_SCALE, 0x31);
                        p.set(pb::YN1, 201);
                        p.set(pb::YN2, -302i16 as u16);
                        p.set(pb::LOOP_PRED_SCALE, 0x42);
                        p.set(pb::LOOP_YN1, 114);
                        p.set(pb::LOOP_YN2, 157);
                        p.set32(pb::MIXER_CONTROL, 3);
                        p.set(pb::MIXER + 4, 0x8000);
                        p.set32(
                            pb::RATIO,
                            if src_type == 0 && matches!(src, NativeSrc::Polyphase(..)) {
                                poly_ratio
                            } else {
                                ratio
                            },
                        );
                        p.set32(pb::CUR_ADDR, address(DATA));
                        p.set32(pb::END_ADDR, cursor(remaining - 1));
                        p.set32(pb::LOOP_ADDR, stop);
                        for (i, sample) in SEED.into_iter().enumerate() {
                            p.set(pb::LAST_SAMPLES + 2 * i as u32, sample as u16);
                        }
                        write_pb(&mut mem, pbs, &p);
                        start_test_dma(&mut dsp, &mut mem, out);
                        let active = remaining.div_ceil(fetches);
                        let source = |i: usize| {
                            if i < 4 {
                                i32::from(SEED[i])
                            } else if i - 4 < remaining {
                                pcm(i - 4)
                            } else {
                                0
                            }
                        };
                        for block in 0..=active {
                            let played =
                                play_test_dma_block(&mut dsp, &mut mem, list, 26, block as u64);
                            let prepared = (block + 1).min(active);
                            assert_eq!(
                                covered(&dsp.ax),
                                prepared as u64,
                                "format {format}, SRC {src_type}, {remaining} samples, DMA {block}"
                            );
                            for (i, &stereo) in played.as_chunks::<2>().0.iter().enumerate() {
                                let expected = if block < active {
                                    fixture_src_sample(&src, block * FRAME + i, source)
                                } else {
                                    0
                                };
                                assert_eq!(
                                    stereo, [expected; 2],
                                    "format {format}, SRC {src_type}, DMA {block}, frame {i}"
                                );
                            }
                            let shifts = prepared * fetches;
                            let read = shifts.min(remaining);
                            let ended = read == remaining;
                            let p = read_pb(&mem, pbs).unwrap();
                            let next = if ended { stop } else { cursor(read) };
                            assert_eq!(p.get32(pb::CUR_ADDR), next);
                            assert_eq!(p.get32(pb::END_ADDR), cursor(remaining - 1));
                            assert_eq!(p.get32(pb::LOOP_ADDR), stop);
                            assert_eq!(p.get(pb::IS_STREAM), 1);
                            assert_eq!(p.get(pb::LOOPING), 0);
                            assert_eq!(p.get(pb::RUNNING), u16::from(!ended));
                            assert_eq!(p.get(pb::FRAC), PHASE);
                            assert_eq!(
                                p.get(pb::PRED_SCALE),
                                if adpcm {
                                    (((read - 1) / 14) % 3 + 1) as u16
                                } else {
                                    0x31
                                }
                            );
                            let yn = if adpcm {
                                [pcm(read - 1) as i16, pcm(read - 2) as i16]
                            } else {
                                [201, -302]
                            };
                            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], yn);
                            assert_eq!(
                                std::array::from_fn(|i| p.get_i(pb::LAST_SAMPLES + 2 * i as u32)),
                                std::array::from_fn::<_, 4, _>(|i| source(shifts + i) as i16)
                            );
                            assert_eq!(dsp.ax.voices_ended, u64::from(ended));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_terminal_stream_declines_noncanonical_parameter_blocks() {
        let mem = Mem::new(Box::new(guest_mem::NullMmio));
        for (format, stream_flag, gain, coefficient, end) in [
            (FMT_PCM8, 2, 0x100, 0, 0x5003),
            (FMT_PCM8, 1, 0, 0, 0x5003),
            (FMT_PCM16, 1, 0x800, 1, 0x5003),
            (FMT_ADPCM, 1, 1, 0, 0x5003),
            (FMT_ADPCM, 1, 0, 0, 0x5010),
            (FMT_ADPCM, 1, 0, 0, 0x5011),
        ] {
            let mut p = Pb([0; pb::SIZE / 2]);
            p.set(pb::FORMAT, format);
            p.set(pb::IS_STREAM, stream_flag);
            p.set(pb::ADPCM_GAIN, gain);
            p.set(pb::COEFS, coefficient);
            p.set32(pb::CUR_ADDR, 0x5002);
            p.set32(pb::END_ADDR, end);
            p.set32(pb::LOOP_ADDR, 0x4002);
            p.set(pb::PRED_SCALE, 0x31);
            p.set(pb::YN1, 201);
            p.set(pb::YN2, -302i16 as u16);
            let mut acc = Accel::load(&p);
            let mut phase = 0x4000;
            let mut taps = [4, 19, -12, 31];
            let before = p.0;
            assert!(acc
                .native_source_frame(&mem, NativeSrc::Direct, &mut phase, &mut taps)
                .is_none());
            acc.store(&mut p);
            assert_eq!(p.0, before);
            assert_eq!((phase, taps, acc.ended), (0x4000, [4, 19, -12, 31], false));
        }
    }

    #[test]
    fn finite_pcm_advance_records_only_real_fetches_when_history_is_enabled() {
        // Exercise finite stream bookkeeping independently of which PCM PBs
        // publish decoder history in the interpreter.
        let mut p = Pb([0; pb::SIZE / 2]);
        p.set(pb::FORMAT, FMT_PCM16);
        p.set(pb::IS_STREAM, 1);
        p.set32(pb::CUR_ADDR, 0x1000);
        p.set32(pb::END_ADDR, 0x1001);
        p.set32(pb::LOOP_ADDR, 0x2000);
        p.set(pb::PRED_SCALE, 0x31);
        p.set(pb::YN1, 501);
        p.set(pb::YN2, 502);
        let mut acc = Accel::load(&p);
        acc.pcm_history = true;
        let samples = [135i16.to_be_bytes(), (-246i16).to_be_bytes()];
        let mut tail = [999; 4];
        acc.advance_pcm(0x1000, &samples, 7, &mut tail, i16::from_be_bytes);
        assert_eq!(tail, [0; 4]);
        assert_eq!([acc.adpcm.recent, acc.adpcm.previous], [-246, 135]);
        assert_eq!(acc.cur, 0x2000);
        assert!(acc.ended);
        acc.advance_pcm(0x1000, &samples, 9, &mut tail, i16::from_be_bytes);
        assert_eq!([acc.adpcm.recent, acc.adpcm.previous], [-246, 135]);
        assert_eq!(acc.adpcm.predictor_scale, 0x31);
    }

    #[test]
    fn forward_pcm_preflight_preserves_the_end_transition_and_failed_state() {
        const MANY: u32 = 0x9000_2000;
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        for (format, width, gain, raw_scale) in
            [(FMT_PCM8, 1, 0x100, 256), (FMT_PCM16, 2, 0x800, 257)]
        {
            let old = 0x8000_0000 + MEM1_SIZE as u32 - 2 * width;
            let new = 0x9000_0000 + MEM2_SIZE as u32 - 2 * width;
            let address = |base| (base & 0x1FFF_FFFF) / width;
            let (start, target, many, hole) = (
                address(old),
                address(new),
                address(MANY),
                address(0x8200_0000u32),
            );
            let mut write = |location, samples: &[i16]| {
                for (i, &value) in samples.iter().enumerate() {
                    let addr = location + i as u32 * width;
                    if width == 1 {
                        mem.write_u8(addr, value as u8).unwrap();
                    } else {
                        w16(&mut mem, addr, (value * raw_scale) as u16);
                    }
                }
            };
            write(old, &[-4, 9]);
            write(new, &[3, -7]);
            let repeated: Vec<_> = [3, -7].into_iter().cycle().take(5 * FRAME).collect();
            write(MANY, &repeated);
            let osc = |cursor, end, loop_addr, stream, gain| {
                let mut p = Pb([0; pb::SIZE / 2]);
                p.set(pb::FORMAT, format);
                p.set(pb::ADPCM_GAIN, gain);
                p.set(pb::RUNNING, 1);
                p.set(pb::LOOPING, 1);
                p.set(pb::IS_STREAM, u16::from(stream));
                p.set32(pb::CUR_ADDR, cursor);
                p.set32(pb::END_ADDR, end);
                p.set32(pb::LOOP_ADDR, loop_addr);
                p.set(pb::PRED_SCALE, 0x31);
                p.set(pb::LOOP_PRED_SCALE, 0x42);
                p.set(pb::YN1, 200);
                p.set(pb::YN2, 300);
                p.set(pb::LOOP_YN1, 123);
                p.set(pb::LOOP_YN2, -456i16 as u16);
                Accel::load(&p)
            };
            let ratio = |samples: u32| (samples << 16).div_ceil(FRAME as u32);
            let decode = |sample| sample * raw_scale;
            for (stream, fetches, histories) in [
                (true, 2, [decode(9), decode(-4)]),
                (true, 3, [decode(3), decode(9)]),
                (false, 2, [123, -456]),
                (false, 3, [decode(3), 123]),
            ] {
                let mut acc = osc(start, start + 1, target, stream, gain);
                let mut phase = 0;
                let mut taps = [101, -102, 103, -104];
                acc.native_source_frame(
                    &mem,
                    NativeSrc::Linear(ratio(fetches)),
                    &mut phase,
                    &mut taps,
                )
                .unwrap();
                assert_eq!(acc.cur, target + fetches - 2);
                assert_eq!(acc.adpcm.predictor_scale, if stream { 0x42 } else { 0x31 });
                assert_eq!([acc.adpcm.recent, acc.adpcm.previous], histories);
                assert_eq!(
                    &taps[4 - fetches as usize..],
                    &[decode(-4), decode(9), decode(3)][..fetches as usize]
                );
            }

            let mut high = osc(start, start + 1, many, false, gain);
            let mut taps = [0; 4];
            let samples = high
                .native_source_frame(&mem, NativeSrc::FixedLinear(0x5_0000), &mut 0, &mut taps)
                .unwrap();
            assert_eq!(samples[0], i32::from(decode(9)));
            assert_eq!(high.cur, many + (5 * FRAME - 2) as u32);
            assert_eq!(taps, [decode(3), decode(-7), decode(3), decode(-7)]);
            assert_eq!(
                [high.adpcm.recent, high.adpcm.previous],
                [decode(-7), decode(3)]
            );

            let mut unconventional = osc(start, start + 1, target, false, 0);
            unconventional
                .native_source_frame(&mem, NativeSrc::Linear(ratio(3)), &mut 0, &mut taps)
                .unwrap();
            assert_eq!(unconventional.cur, target + 1);
            assert_eq!(taps[3], decode(3));
            assert_eq!(unconventional.adpcm.predictor_scale, 0x31);
            assert_eq!(
                [unconventional.adpcm.recent, unconventional.adpcm.previous],
                [200, 300]
            );

            let mut exact = osc(start, start + 1, hole, false, gain);
            exact
                .native_source_frame(&mem, NativeSrc::Linear(ratio(2)), &mut 0, &mut taps)
                .unwrap();
            assert_eq!(exact.cur, hole); // Exact END fetch does not read the target.
            for (mut acc, count) in [
                (exact, 1),
                (osc(start, start + 2, target, true, gain), 3), // Old span leaves MEM1.
                (osc(start, start + 1, hole, true, gain), 3),   // Target is needed and unmapped.
                (osc(target + 1, start + 1, target, true, gain), 2), // Continued span leaves MEM2.
                (osc(start + 2, start + 1, target, true, gain), 1), // Cursor lies in the gap.
            ] {
                let mut p = Pb([0; pb::SIZE / 2]);
                acc.store(&mut p);
                let before = p.0;
                let mut phase = 0;
                let mut taps = [101, -102, 103, -104];
                assert!(acc
                    .native_source_frame(
                        &mem,
                        NativeSrc::Linear(ratio(count)),
                        &mut phase,
                        &mut taps
                    )
                    .is_none());
                acc.store(&mut p);
                assert_eq!(p.0, before);
                assert_eq!((phase, taps, acc.ended), (0, [101, -102, 103, -104], false));
            }
        }
    }

    #[test]
    fn forward_adpcm_preflight_checks_only_fetched_data_and_eager_headers() {
        const OLD: u32 = 0x8000_0000 + MEM1_SIZE as u32 - 16;
        const LAST_NEW: u32 = 0x9000_0000 + MEM2_SIZE as u32 - 8;
        const START: u32 = (OLD & 0x1FFF_FFFF) * 2;
        const TARGET: u32 = (LAST_NEW & 0x1FFF_FFFF) * 2;
        const HOLE: u32 = 0x0400_0000;
        const ONE: u32 = 683; // With initial FRAC 0, 96 steps fetch one sample.
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        mem.write_u8(OLD + 7, 0xF2).unwrap();
        mem.write_u8(OLD + 8, 0x05).unwrap();
        mem.write_u8(OLD + 15, 0x03).unwrap();
        mem.write_u8(LAST_NEW + 7, 0x0E).unwrap();
        let accel = |cursor, end, target| {
            let mut p = Pb([0; pb::SIZE / 2]);
            p.set(pb::FORMAT, FMT_ADPCM);
            p.set(pb::LOOPING, 1);
            p.set32(pb::CUR_ADDR, cursor);
            p.set32(pb::END_ADDR, end);
            p.set32(pb::LOOP_ADDR, target);
            p.set(pb::LOOP_PRED_SCALE, 3);
            p.set(pb::LOOP_YN1, 15);
            p.set(pb::LOOP_YN2, -12i16 as u16);
            Accel::load(&p)
        };
        let check_decline = |mut acc: Accel, ratio| {
            let mut p = Pb([0; pb::SIZE / 2]);
            acc.store(&mut p);
            let before = p.0;
            let mut phase = 0;
            let mut history = [100, 200, -100, -200];
            assert!(acc
                .native_source_frame(&mem, NativeSrc::Linear(ratio), &mut phase, &mut history)
                .is_none());
            acc.store(&mut p);
            assert_eq!(p.0, before);
            assert_eq!(phase, 0);
            assert_eq!(history, [100, 200, -100, -200]);
            assert!(!acc.ended);
        };

        let mut phase = 0;
        let mut hist = [0; 4];
        let mut eager = accel(START + 15, START + 19, TARGET);
        eager
            .native_source_frame(&mem, NativeSrc::Linear(ONE), &mut phase, &mut hist)
            .unwrap();
        assert_eq!((eager.cur, eager.adpcm.predictor_scale), (START + 18, 5));
        assert_eq!(hist, [0, 0, 0, 2]);
        // Same eager lookahead at MEM1's last data nibble hits an unmapped header.
        check_decline(accel(START + 31, START + 34, TARGET), ONE);

        let mut end = accel(START + 31, START + 31, HOLE);
        phase = 0;
        end.native_source_frame(&mem, NativeSrc::Linear(ONE), &mut phase, &mut hist)
            .unwrap();
        assert_eq!((end.cur, end.adpcm.predictor_scale), (HOLE, 3));
        assert_eq!((end.adpcm.recent, end.adpcm.previous), (15, -12));
        check_decline(end, ONE); // This time a new-window read is required.
        check_decline(accel(START + 32, START + 31, TARGET), ONE); // Between the windows.
        for header_half in [0, 1] {
            check_decline(accel(START + 15, START + 16 + header_half, TARGET), ONE);
        }

        let mut continued = accel(TARGET + 15, START + 31, TARGET);
        phase = 0;
        continued
            .native_source_frame(&mem, NativeSrc::Linear(ONE), &mut phase, &mut hist)
            .unwrap();
        assert_eq!(continued.cur, TARGET + 16); // No eager header past the abandoned END.
        assert_eq!(hist[3], -2);
        check_decline(accel(TARGET + 15, START + 31, TARGET), 2 * ONE);
        let mut idle = accel(HOLE, START + 31, HOLE);
        let prior = hist;
        phase = 0x1234;
        idle.native_source_frame(&mem, NativeSrc::FixedLinear(0), &mut phase, &mut hist)
            .unwrap();
        assert_eq!((idle.cur, phase, hist), (HOLE, 0x1234, prior));
    }

    #[test]
    fn native_linear_pcm16_one_shot_stops_at_the_inclusive_end_fetch() {
        const FRAC: u16 = 0x4000;
        for (ratio, remaining, active_blocks) in [
            (0x8001, 3, 1),
            (0x8001, FRAME / 2, 1),
            (0x8001, FRAME / 2 + 1, 2),
            (0x5_0000, 3, 1),
            (0x5_0000, FRAME * 5, 1),
            (0x5_0000, FRAME * 5 + 1, 2),
        ] {
            let source: Vec<i16> = (0..remaining + 3)
                .map(|i| 400 + 100 * (i % 120) as i16)
                .collect();
            let (mut reference_mem, list, pbs, out, start) =
                linear_pcm16_fixture(&source, ratio, 0);
            let (mut native_mem, _, _, _, _) = linear_pcm16_fixture(&source, ratio, 0);
            let stop = start - 16;
            let end = start + source.len() as u32 - 1;
            for mem in [&mut reference_mem, &mut native_mem] {
                // A one-shot publishes LOOP_ADDR on stop, but later reads in its
                // final block yield zero even if that address contains sound.
                w16(mem, 0x8000_0000 | (stop * 2), 30_000);
                let mut p = read_pb(mem, pbs).unwrap();
                p.set(pb::LOOPING, 0);
                p.set32(pb::LOOP_ADDR, stop);
                p.set(pb::FRAC, FRAC);
                write_pb(mem, pbs, &p);
            }
            let mut reference = Ax::default();
            let mut native = Ax::default();
            native.set_native_linear_pcm16(true);
            let mut halted_pb = None;
            let sample = |i| i32::from(source.get(i).copied().unwrap_or(0));

            for block in 0..=active_blocks {
                reference.frame(list, &mut reference_mem);
                native.frame(list, &mut native_mem);
                assert_eq!(
                    native_mem.ram(out, FRAME * 4),
                    reference_mem.ram(out, FRAME * 4),
                    "PCM with {remaining} pending source reads at start, AX block {block}"
                );
                let pb_bytes = native_mem.ram(pbs, pb::SIZE).unwrap();
                assert_eq!(pb_bytes, reference_mem.ram(pbs, pb::SIZE).unwrap());
                let mut last = [0; 2];
                for i in 0..FRAME {
                    let frame = block * FRAME + i;
                    let expected = if block < active_blocks {
                        let phase = u32::from(FRAC) + ratio * frame as u32;
                        let cursor = (phase >> 16) as usize;
                        let frac = (phase & 0xFFFF) as i32;
                        let left =
                            (sample(cursor) * (65_536 - frac) + sample(cursor + 1) * frac) / 65_536;
                        let gain = 0x2000 + 0x40 * frame as i32;
                        [left as i16, ((left * gain) >> 15) as i16]
                    } else {
                        [0; 2]
                    };
                    let at = out + 4 * i as u32;
                    let actual = [r16(&native_mem, at + 2) as i16, r16(&native_mem, at) as i16];
                    assert_eq!(actual, expected, "one-shot PCM frame {frame}");
                    last = actual;
                }

                let p = read_pb(&native_mem, pbs).unwrap();
                let ended = block + 1 >= active_blocks;
                let phase =
                    usize::from(FRAC) + ratio as usize * (block + 1).min(active_blocks) * FRAME;
                let consumed = phase >> 16;
                let next = if ended {
                    stop
                } else {
                    start + 3 + consumed as u32
                };
                assert_eq!(p.get(pb::RUNNING), u16::from(!ended));
                assert_eq!(p.get32(pb::CUR_ADDR), next);
                assert_eq!(p.get32(pb::END_ADDR), end);
                assert_eq!(p.get(pb::FRAC), phase as u16);
                assert_eq!(native.frames, reference.frames);
                assert_eq!(native.voices_ended, u64::from(ended));
                assert_eq!(native.voices_ended, reference.voices_ended);
                if block < active_blocks {
                    assert_eq!(
                        [0, 2, 4, 6].map(|off| p.get_i(pb::LAST_SAMPLES + off)),
                        [-1isize, 0, 1, 2]
                            .map(|off| sample((consumed as isize + off) as usize) as i16)
                    );
                    assert_eq!([p.get_i(pb::DPOP), p.get_i(pb::DPOP + 8)], last);
                    assert_eq!(p.get(pb::MIXER + 4), 0x2000 + (block + 1) as u16 * 0x1800);
                    if ended {
                        halted_pb = Some(pb_bytes.to_vec());
                    }
                } else {
                    assert_eq!(pb_bytes, halted_pb.as_deref().unwrap());
                }
                assert_eq!(
                    native.native_linear_pcm16_blocks(),
                    (block + 1).min(active_blocks) as u64
                );
                assert_eq!(reference.native_linear_pcm16_blocks(), 0);
            }
        }
    }

    /// ADPCM: a frame whose nibbles are all +1 at scale 1 with no
    /// prediction decodes to a run of ones, and the header is skipped.
    #[test]
    fn adpcm_decodes_and_skips_headers() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let data = 0x8000_4000u32;
        for f in 0..4 {
            w16(&mut mem, data + 8 * f, 0x0111); // header: predictor 0, scale 1; then nibbles 1, 1
            for k in 1..4 {
                w16(&mut mem, data + 8 * f + 2 * k, 0x1111);
            }
        }
        let mut p = Pb([0; pb::SIZE / 2]);
        p.set(pb::FORMAT, FMT_ADPCM);
        let nib = (data & 0x1FFF_FFFF) * 2;
        p.set32(pb::CUR_ADDR, nib + 2);
        p.set32(pb::END_ADDR, nib + 16 * 4 - 1);
        p.set(pb::PRED_SCALE, 0x01);
        let mut acc = Accel::load(&p);
        let got: Vec<i16> = (0..20).map(|_| acc.read(&mem)).collect();
        assert!(got.iter().all(|&v| v == 2), "{got:?}");
        // 20 nibbles: 14 in the first frame, 6 in the second (after its header).
        assert_eq!(acc.cur, nib + 16 + 2 + 6);
    }

    #[test]
    fn adpcm_loop_resets_history_only_for_non_streaming_voices() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let data = 0x8000_4000u32;
        w16(&mut mem, data, 0x212F);
        let start = (data & 0x1FFF_FFFF) * 2 + 2;

        for (stream, first_loop_sample, previous) in [(0, 8, 40), (1, 10, 6)] {
            let mut p = Pb([0; pb::SIZE / 2]);
            p.set(pb::FORMAT, FMT_ADPCM);
            p.set(pb::LOOPING, 1);
            p.set(pb::IS_STREAM, stream);
            p.set32(pb::CUR_ADDR, start);
            p.set32(pb::END_ADDR, start + 1);
            p.set32(pb::LOOP_ADDR, start);
            p.set(pb::COEFS + 4, 512);
            p.set(pb::COEFS + 6, 1024);
            p.set(pb::COEFS + 8, 2048);
            p.set(pb::COEFS + 10, -1024i16 as u16);
            p.set(pb::PRED_SCALE, 0x21);
            p.set(pb::YN1, 9);
            p.set(pb::YN2, 2);
            p.set(pb::LOOP_PRED_SCALE, 0x10);
            p.set(pb::LOOP_YN1, 40);
            p.set(pb::LOOP_YN2, -8i16 as u16);

            let mut acc = Accel::load(&p);
            assert_eq!([acc.read(&mem), acc.read(&mem)], [12, 6]);
            assert_eq!(acc.cur, start);
            assert!(!acc.ended);
            assert_eq!(acc.read(&mem), first_loop_sample);

            acc.store(&mut p);
            assert_eq!(p.get32(pb::CUR_ADDR), start + 1);
            assert_eq!(p.get(pb::PRED_SCALE), 0x10);
            assert_eq!(p.get_i(pb::YN1), first_loop_sample);
            assert_eq!(p.get_i(pb::YN2), previous);
        }
    }

    const RSTM_DATA: usize = 0x180;
    const RSTM_FULL_BYTES: usize = 384;
    const RSTM_FULL_SAMPLES: usize = 7 * FRAME;
    const RSTM_FULL_BLOCKS: usize = 2;

    fn authored_adpcm_stream() -> Vec<u8> {
        authored_adpcm_stream_with_block_samples(RSTM_FULL_SAMPLES)
    }

    fn authored_adpcm_stream_with_block_samples(full_samples: usize) -> Vec<u8> {
        // 0x40-byte file header, HEAD at 0x40, ADPC at 0x140 and DATA at 0x160.
        // The first eight-byte frame of every channel carries its own predictor.
        let full_bytes = full_samples / 14 * 8;
        let mut file = vec![0; RSTM_DATA + 2 * full_bytes * RSTM_FULL_BLOCKS + 64];
        file[..8].copy_from_slice(b"RSTM\xFE\xFF\x01\x00");
        let file_size = file.len() as u32;
        for (offset, value) in [
            (0x08, file_size),
            (0x0C, 0x0040_0003),
            (0x10, 0x40),
            (0x14, 0x100),
            (0x18, 0x140),
            (0x1C, 0x20),
            (0x20, 0x160),
            (0x24, file_size - 0x160),
            (0x40, u32::from_be_bytes(*b"HEAD")),
            (0x44, 0x100),
            (0x48, 0x0100_0000),
            (0x4C, 0x18),
            (0x50, 0x0100_0000),
            (0x54, 0x4C),
            (0x58, 0x0100_0000),
            (0x5C, 0x5C),
            (0x60, 0x0200_0200), // DSP ADPCM, two channels, no file loop.
            (0x64, 32_000 << 16),
            (0x6C, (full_samples * RSTM_FULL_BLOCKS) as u32 + 10),
            (0x70, RSTM_DATA as u32),
            (0x74, RSTM_FULL_BLOCKS as u32 + 1),
            (0x78, full_bytes as u32),
            (0x7C, full_samples as u32),
            (0x80, 6), // Ten samples, one frame header and five packed bytes.
            (0x84, 10),
            (0x88, 32), // Padded final stride per channel.
            (0x8C, full_samples as u32),
            (0x90, 4),
            (0x94, 0x0100_0000),
            (0x98, 0x0100_0000),
            (0x9C, 0x58),
            (0xA0, 0x0200_0100),
            (0xA4, 0x0200_0000),
            (0xA8, 0x0100_0000),
            (0xAC, 0x70),
            (0xB0, 0x0100_0000),
            (0xB4, 0xA8),
            (0xB8, 0x0100_0000),
            (0xBC, 0x78),
            (0xC4, 0x0400_0200), // First channel predictor 1 taps.
            (0xE0, 0x0000_0010), // Zero gain, predictor 1 and residual multiplier 1.
            (0xE4, 0x000D_FFF9),
            (0xF0, 0x0100_0000),
            (0xF4, 0xB0),
            (0x140, u32::from_be_bytes(*b"ADPC")),
            (0x144, 0x20),
            (0x148, 0x000D_FFF9), // Block 0, channel 0, YN1 then YN2.
            (0x150, 0xFFFF_0004), // Block 1, channel 0.
            (0x154, 0x0004_0004), // Block 1, channel 1.
            (0x158, 0x0000_FFFB), // Block 2, channel 0.
            (0x15C, 0x0002_0002), // Block 2, channel 1.
            (0x160, u32::from_be_bytes(*b"DATA")),
            (0x164, file_size - 0x160),
            (0x168, 0x18),
        ] {
            file[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
        }
        let split = RSTM_DATA + full_bytes;
        let second = split + full_bytes;
        let second_split = second + full_bytes;
        let tail = second_split + full_bytes;
        for frame in file[RSTM_DATA..split].as_chunks_mut::<8>().0 {
            *frame = [0x10, 0x3D, 0x3D, 0x3D, 0x3D, 0x3D, 0x3D, 0x3D];
        }
        for frame in file[split..second].as_chunks_mut::<8>().0 {
            *frame = [0x00, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44];
        }
        for frame in file[second..second_split].as_chunks_mut::<8>().0 {
            *frame = [0x11, 0xE1, 0xE1, 0xE1, 0xE1, 0xE1, 0xE1, 0xE1];
        }
        for frame in file[second_split..tail].as_chunks_mut::<8>().0 {
            *frame = [0, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22];
        }
        file[tail..].fill(0xCC);
        file[tail..tail + 6].copy_from_slice(&[0x10, 0xD2, 0xD2, 0xD2, 0xD2, 0xD2]);
        file[tail + 32..tail + 38].copy_from_slice(&[0, 0x11, 0x11, 0x11, 0x11, 0x11]);
        file
    }

    #[test]
    fn brstm_checks_layout_and_stages_only_the_selected_channel() {
        use crate::brstm::{Brstm, Error};

        let file = authored_adpcm_stream();
        let stream = Brstm::parse(&file).unwrap();
        assert_eq!(stream.sample_rate(), 32_000);
        assert_eq!(stream.sample_count(), 1354);
        assert_eq!(stream.loop_start(), None);
        assert_eq!(stream.block_count(), 3);
        assert_eq!(stream.channels().len(), 2);
        assert_eq!(stream.channels()[0].coefficients[2..4], [1024, 512]);
        assert_eq!(stream.channels()[1].coefficients, [0; 16]);
        let block = RSTM_DATA + 2 * RSTM_FULL_BYTES;
        let tail = block + 2 * RSTM_FULL_BYTES;
        assert_eq!(
            stream.match_stereo_ring_read(block, RSTM_FULL_BYTES, &file[block..tail]),
            Some(1)
        );
        assert_eq!(
            stream.match_stereo_ring_read(tail, 32, &file[tail..]),
            Some(2)
        );
        assert_eq!(
            stream.match_stereo_ring_read(tail + 1, 32, &file[tail..]),
            None
        );
        let mut looped = file.clone();
        looped[0x61] = 1;
        looped[0x68..0x6C].copy_from_slice(&(RSTM_FULL_SAMPLES as u32).to_be_bytes());
        looped[0xE8..0xEE].copy_from_slice(&[0, 0x10, 0xFF, 0xFF, 0, 4]);
        let looped = Brstm::parse(&looped).unwrap();
        assert_eq!(looped.loop_start(), Some(672));
        let context = looped.channels()[0].on_loop;
        assert_eq!(
            (context.predictor_scale, context.recent, context.previous),
            (0x10, -1, 4)
        );
        assert_eq!(
            Brstm::parse(&file[..file.len() - 1]).err(),
            Some(Error::Malformed)
        );
        for (offset, value) in [(0x5C, u32::MAX), (0x88, 5), (0x70, 0x164), (0x24, 8)] {
            let mut invalid = file.clone();
            invalid[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
            assert_eq!(Brstm::parse(&invalid).err(), Some(Error::Malformed));
        }

        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let buffer = 0xD000_5000;
        mem.ram_mut(buffer, 32).unwrap().fill(0x55);
        assert_eq!(
            stream.stage_ax_block(3, 1, &mut mem, buffer),
            Err(Error::InvalidBlock)
        );
        assert_eq!(
            stream.stage_ax_block(0, 2, &mut mem, buffer),
            Err(Error::InvalidBlock)
        );
        assert_eq!(
            stream.stage_ax_block(2, 1, &mut mem, buffer + 1),
            Err(Error::InvalidGuestRange)
        );
        let bank_edge = MEM1_SIZE as u32 - 8;
        mem.ram_mut(bank_edge, 8).unwrap().fill(0x55);
        assert_eq!(
            stream.stage_ax_block(0, 0, &mut mem, bank_edge),
            Err(Error::InvalidGuestRange)
        );
        assert_eq!(mem.ram(bank_edge, 8).unwrap(), &[0x55; 8]);
        let mut bad_frames = file.clone();
        bad_frames[RSTM_DATA] = 0x80;
        let bad_stream = Brstm::parse(&bad_frames).unwrap();
        assert_eq!(
            bad_stream.stage_ax_block(0, 0, &mut mem, buffer),
            Err(Error::InvalidBlock)
        );
        assert_eq!(mem.ram(buffer, 32).unwrap(), &[0x55; 32]);

        let staged = stream.stage_ax_block(2, 1, &mut mem, buffer).unwrap();
        assert_eq!(
            (staged.start, staged.end, staged.samples),
            (0x2000_A000, 0x2000_A00B, 10)
        );
        assert_eq!(
            mem.ram(buffer, 6).unwrap(),
            &[0, 0x11, 0x11, 0x11, 0x11, 0x11]
        );
        assert_eq!(mem.ram(buffer + 6, 26).unwrap(), &[0x55; 26]);
    }

    #[test]
    fn brstm_adjacent_blocks_keep_decoder_history_inside_an_ai_dma_frame() {
        let file = authored_adpcm_stream_with_block_samples(112);
        let stream = crate::brstm::Brstm::parse(&file).unwrap();
        let buffer = 0x9000_5000;
        let start = 0x2000_A000;
        let stop = start - 16;
        // The live YN at the join is -1 and 4. With the new header's doubled
        // residuals, its first two decoded values are -3 and 0, then -5 and 0
        // repeat. The no-SRC path emits the two seeded history samples first.
        let expected: Vec<_> = [100, -100, 8, 4, 7, 2, 6, 1, 5, 0]
            .into_iter()
            .chain([4, -1].into_iter().cycle().take(104))
            .chain([-3, 0])
            .chain([-5, 0].into_iter().cycle().take(110))
            .chain(std::iter::repeat_n(0, 3 * FRAME - 226))
            .collect();
        assert_eq!(&expected[112..118], &[4, -1, -3, 0, -5, 0]);

        for native in [false, true] {
            let (mut mem, list, pbs, out) = filter_voice(0);
            let mut p = read_pb(&mem, pbs).unwrap();
            p.set32(pb::MIXER_CONTROL, 3);
            p.set(pb::MIXER + 4, 0x4000);
            write_pb(&mut mem, pbs, &p);
            let publication = AxPublication {
                buffer,
                parameter_block: pbs,
                state: AxSourceState::Start {
                    fraction: 0x1234,
                    history: [0, 0, 100, -100],
                },
                end: AxBlockEnd::Stop { address: stop },
            };
            stream
                .publish_ax_block(0, 0, &mut mem, publication)
                .unwrap();
            let pb_before = mem.ram(pbs, pb::SIZE).unwrap().to_vec();
            let window = stream.stage_ax_block_pair(0, 0, &mut mem, buffer).unwrap();
            assert_eq!(
                (window.start, window.end, window.samples),
                (start, start + 255, 224)
            );
            assert_eq!(mem.ram(pbs, pb::SIZE), Some(pb_before.as_slice()));
            assert_eq!(mem.ram(buffer, 64), Some(&file[RSTM_DATA..RSTM_DATA + 64]));
            assert_eq!(
                mem.ram(buffer + 64, 64),
                Some(&file[RSTM_DATA + 128..RSTM_DATA + 192])
            );
            w32(&mut mem, pbs + pb::END_ADDR, window.end);

            let mut dsp = Dsp::default();
            dsp.ax.set_native_linear_adpcm(native);
            start_test_dma(&mut dsp, &mut mem, out);
            let (blocks, tail) = expected.as_chunks::<FRAME>();
            assert!(tail.is_empty());
            for (block, (expected, (cursor, predictor, yn, running))) in blocks
                .iter()
                .zip([
                    (start + 0x6E, 0x10, [-1, 4], 1),
                    (start + 0xDC, 0x11, [0, -5], 1),
                    (stop, 0x11, [0, -5], 0),
                ])
                .enumerate()
            {
                let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, block as u64);
                for (i, (&left, &frame)) in
                    expected.iter().zip(played.as_chunks::<2>().0).enumerate()
                {
                    assert_eq!(
                        frame,
                        [left, left >> 1],
                        "native={native} block={block} sample={i}"
                    );
                }
                let live = read_pb(&mem, pbs).unwrap();
                assert_eq!(live.get32(pb::CUR_ADDR), cursor);
                assert_eq!(live.get32(pb::END_ADDR), window.end);
                assert_eq!(live.get(pb::PRED_SCALE), predictor);
                assert_eq!([live.get_i(pb::YN1), live.get_i(pb::YN2)], yn);
                assert_eq!(live.get(pb::RUNNING), running);
                assert_eq!(live.get(pb::FRAC), 0x1234);
            }
            assert_eq!(
                dsp.ax.native_linear_adpcm_blocks(),
                if native { 3 } else { 0 }
            );
        }
    }

    #[test]
    fn brstm_adjacent_blocks_preflight_both_spans_and_exclude_tail_padding() {
        use crate::brstm::{Brstm, Error};

        let mut file = authored_adpcm_stream_with_block_samples(112);
        let start_of_second_block = RSTM_DATA + 128;
        file[start_of_second_block] = 0x80;
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let buffer = 0xD000_5000;
        mem.ram_mut(buffer, 128).unwrap().fill(0x55);
        let malformed = Brstm::parse(&file).unwrap();
        assert_eq!(
            malformed.stage_ax_block_pair(0, 0, &mut mem, buffer),
            Err(Error::InvalidBlock)
        );
        assert_eq!(mem.ram(buffer, 128).unwrap(), &[0x55; 128]);

        file[start_of_second_block] = 0x11;
        let stream = Brstm::parse(&file).unwrap();
        let bank_edge = MEM1_SIZE as u32 - 64;
        mem.ram_mut(bank_edge, 64).unwrap().fill(0x55);
        assert_eq!(
            stream.stage_ax_block_pair(0, 0, &mut mem, bank_edge),
            Err(Error::InvalidGuestRange)
        );
        assert_eq!(mem.ram(bank_edge, 64).unwrap(), &[0x55; 64]);
        assert_eq!(
            stream.stage_ax_block_pair(2, 0, &mut mem, buffer),
            Err(Error::InvalidBlock)
        );
        assert_eq!(mem.ram(buffer, 128).unwrap(), &[0x55; 128]);

        let tail = stream.stage_ax_block_pair(1, 1, &mut mem, buffer).unwrap();
        assert_eq!(
            (tail.start, tail.end, tail.samples),
            (0x2000_A000, 0x2000_A08B, 122)
        );
        assert_eq!(
            mem.ram(buffer, 64),
            Some(&file[RSTM_DATA + 192..RSTM_DATA + 256])
        );
        assert_eq!(
            mem.ram(buffer + 64, 6).unwrap(),
            &[0, 0x11, 0x11, 0x11, 0x11, 0x11]
        );
        assert_eq!(mem.ram(buffer + 70, 58).unwrap(), &[0x55; 58]);
    }

    #[test]
    fn brstm_publication_fails_without_writing_either_span() {
        let file = authored_adpcm_stream();
        let stream = crate::brstm::Brstm::parse(&file).unwrap();
        let buffer = 0x9000_5000;
        let pb_addr = 0x8000_3000;
        let target = AxPublication {
            buffer,
            parameter_block: pb_addr,
            state: AxSourceState::Start {
                fraction: 0,
                history: [0; 4],
            },
            end: AxBlockEnd::Refill,
        };
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        mem.ram_mut(buffer, 0x300).unwrap().fill(0xBA);
        mem.ram_mut(pb_addr, pb::SIZE).unwrap().fill(0xCE);
        let edge = MEM1_SIZE as u32 - 8;
        mem.ram_mut(edge, 8).unwrap().fill(0xFF);
        for (block, destination, error) in [
            (
                0,
                AxPublication {
                    parameter_block: edge,
                    ..target
                },
                BrstmError::InvalidGuestRange,
            ),
            (
                0,
                AxPublication {
                    parameter_block: 0xD000_5100,
                    ..target
                },
                BrstmError::AliasedRanges,
            ),
            (
                0,
                AxPublication {
                    buffer: edge,
                    ..target
                },
                BrstmError::InvalidGuestRange,
            ),
            (
                1,
                AxPublication {
                    state: AxSourceState::Continue,
                    ..target
                },
                BrstmError::InvalidContinuation,
            ),
        ] {
            assert_eq!(
                stream.publish_ax_block(block, 0, &mut mem, destination),
                Err(error)
            );
            assert_eq!(mem.ram(buffer, 0x300), Some([0xBA; 0x300].as_slice()));
            assert_eq!(
                mem.ram(pb_addr, pb::SIZE),
                Some([0xCE; pb::SIZE].as_slice())
            );
            assert_eq!(mem.ram(edge, 8), Some([0xFF; 8].as_slice()));
        }
        let mut bad_frames = file.clone();
        bad_frames[RSTM_DATA] = 0x80;
        let bad_stream = crate::brstm::Brstm::parse(&bad_frames).unwrap();
        assert_eq!(
            bad_stream.publish_ax_block(0, 0, &mut mem, target),
            Err(BrstmError::InvalidBlock)
        );
        assert_eq!(mem.ram(buffer, 0x300), Some([0xBA; 0x300].as_slice()));
        assert_eq!(
            mem.ram(pb_addr, pb::SIZE),
            Some([0xCE; pb::SIZE].as_slice())
        );
    }

    #[test]
    fn brstm_seeks_to_loop_marker_then_refills_through_ax_and_ai_dma() {
        let full_samples = FRAME + 16;
        let mut file = authored_adpcm_stream_with_block_samples(full_samples);
        file[0x61] = 1;
        file[0x68..0x6C].copy_from_slice(&128u32.to_be_bytes());
        file[0xC8..0xCC].copy_from_slice(&0x0800_0000u32.to_be_bytes());
        file[0xE8..0xEE].copy_from_slice(&[0, 0x11, 0xFF, 0xFF, 0xFF, 0xFB]);
        file[0x158..0x15C].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0xFA]);
        let second = RSTM_DATA + 2 * (full_samples / 14 * 8);
        // Predictor 2 copies YN1 with unit weight. This frame has no residuals
        // so the sample at the marker still depends on the block's ADPC history.
        file[second..second + 8].copy_from_slice(&[0x20, 0, 0, 0, 0, 0, 0, 0]);
        let stream = crate::brstm::Brstm::parse(&file).unwrap();
        let (index, sample_in_block) = stream.sample_block(stream.loop_start().unwrap()).unwrap();
        assert_eq!((index, sample_in_block), (1, 16));
        assert_eq!(stream.sample_block(233), Some((2, 9)));
        assert_eq!(stream.sample_block(234), None);
        let (mut mem, list, pbs, out) = filter_voice(0);
        let mut p = read_pb(&mem, pbs).unwrap();
        p.set32(pb::MIXER_CONTROL, 3);
        p.set(pb::MIXER + 4, 0x4000);
        write_pb(&mut mem, pbs, &p);
        let buffer = 0x9000_5000;
        let target = AxPublication {
            buffer,
            parameter_block: pbs,
            state: AxSourceState::Seek {
                sample_in_block,
                fraction: 0x4567,
                history: [0, 0, 100, -100],
            },
            end: AxBlockEnd::Refill,
        };
        let window = stream.publish_ax_block(index, 0, &mut mem, target).unwrap();
        let p = read_pb(&mem, pbs).unwrap();
        assert_eq!(p.get32(pb::CUR_ADDR), window.start + 20);
        assert_eq!(p.get32(pb::END_ADDR), window.end);
        assert_eq!(p.get(pb::PRED_SCALE), 0x11);
        // From the table's [-1, 4], predictor 2 repeats -1. The next frame's
        // taps are [1/2, 1/4] and its first residuals are [-4, 2], giving [-5, -1].
        assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [-1, -5]);
        assert_eq!(p.get(pb::FRAC), 0x4567);

        let mut dsp = Dsp::default();
        dsp.ax.set_native_linear_adpcm(true);
        start_test_dma(&mut dsp, &mut mem, out);
        let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 0);
        let expected = [100i16, -100]
            .into_iter()
            .chain([-6, -1].into_iter().cycle().take(FRAME - 2))
            .flat_map(|left| [left, left >> 1])
            .collect::<Vec<_>>();
        assert_eq!(played, expected);
        let p = read_pb(&mem, pbs).unwrap();
        assert_eq!(p.get32(pb::CUR_ADDR), window.start);
        assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [-1, -6]);

        let stop = window.start - 16;
        let finish = AxPublication {
            buffer: buffer + 0x200,
            state: AxSourceState::Continue,
            end: AxBlockEnd::Stop { address: stop },
            ..target
        };
        let tail = stream.publish_ax_block(2, 0, &mut mem, finish).unwrap();
        assert_eq!(tail.samples, 10);
        let resumed = read_pb(&mem, pbs).unwrap();
        assert_eq!(resumed.get32(pb::CUR_ADDR), tail.start);
        assert_eq!(resumed.get(pb::PRED_SCALE), 0x20);
        assert_eq!(resumed.get(pb::FRAC), 0x4567);
        assert_eq!([resumed.get_i(pb::YN1), resumed.get_i(pb::YN2)], [-1, -6]);
        let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 1);
        let expected = [-6i16, -1]
            .into_iter()
            .chain([-5, -1].into_iter().cycle().take(10))
            .chain(std::iter::repeat_n(0, FRAME - 12))
            .flat_map(|left| [left, left >> 1])
            .collect::<Vec<_>>();
        assert_eq!(played, expected);
        let p = read_pb(&mem, pbs).unwrap();
        assert_eq!(p.get32(pb::CUR_ADDR), stop);
        assert_eq!(p.get(pb::RUNNING), 0);
        assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [-1, -5]);
        assert_eq!(p.get(pb::FRAC), 0x4567);
        assert_eq!(dsp.ax.native_linear_adpcm_blocks(), 2);
        assert_eq!(dsp.ax.voices_ended, 1);

        // Re-arm the voice explicitly and seek to a low nibble in the short
        // final frame. Only its last three samples should be fetched.
        let mut p = p;
        p.set(pb::RUNNING, 1);
        write_pb(&mut mem, pbs, &p);
        let seek_tail = AxPublication {
            state: AxSourceState::Seek {
                sample_in_block: 7,
                fraction: 0,
                history: [0, 0, 6, -6],
            },
            ..finish
        };
        stream.publish_ax_block(2, 0, &mut mem, seek_tail).unwrap();
        let p = read_pb(&mem, pbs).unwrap();
        assert_eq!(p.get32(pb::CUR_ADDR), tail.start + 9);
        assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [-5, -1]);
        let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 2);
        assert_eq!(played[..10], [6, 3, -6, -3, -1, -1, -5, -3, -1, -1]);
        assert!(played[10..].iter().all(|&sample| sample == 0));
        let p = read_pb(&mem, pbs).unwrap();
        assert_eq!(p.get32(pb::CUR_ADDR), stop);
        assert_eq!(p.get(pb::RUNNING), 0);
        assert_eq!(dsp.ax.native_linear_adpcm_blocks(), 3);
        assert_eq!(dsp.ax.voices_ended, 2);
    }

    #[test]
    fn brstm_file_loop_restores_each_channels_head_history_through_ai() {
        let mut file = authored_adpcm_stream_with_block_samples(14);
        file[0x61] = 1;
        file[0x68..0x6C].copy_from_slice(&31u32.to_be_bytes()); // Tail sample 3.
        file[0xC4..0xC8].copy_from_slice(&[8, 0, 0, 0]); // Left predictor 1 copies YN1.
        file[0x100..0x104].copy_from_slice(&[8, 0, 0, 0]); // Right predictor 2 does the same.
        file[0xE8..0xEE].copy_from_slice(&[0, 0x10, 0, 100, 0xFF, 0xF9]);
        file[0x120..0x126].copy_from_slice(&[0, 0x20, 0xFF, 0xD8, 0, 32]);
        file[0x150..0x158].copy_from_slice(&[0, 10, 0, 9, 0xFF, 0xF6, 0xFF, 0xF8]);
        let full = RSTM_DATA + 16;
        let tail = full + 16;
        for (offset, size, predictor, residual) in [
            (full, 8, 0x10, 0x11),
            (full + 8, 8, 0x20, 0xEE),
            (tail, 6, 0x10, 0x11),
            (tail + 32, 6, 0x20, 0xEE),
        ] {
            file[offset] = predictor;
            file[offset + 1..offset + size].fill(residual);
        }
        let stream = crate::brstm::Brstm::parse(&file).unwrap();
        let (mut mem, list, left, out) = filter_voice(0);
        let pbs = [left, left + 0x200];
        let buffers = [0x9000_5000, 0xD000_5800];
        let mut p = read_pb(&mem, left).unwrap();
        p.set32(pb::NEXT, pbs[1]);
        write_pb(&mut mem, pbs[0], &p);
        p.set32(pb::NEXT, 0);
        p.set32(pb::MIXER_CONTROL, 2);
        p.set(pb::MIXER + 4, 0x8000);
        write_pb(&mut mem, pbs[1], &p);

        let targets = std::array::from_fn(|i| AxPublication {
            buffer: buffers[i],
            parameter_block: pbs[i],
            state: AxSourceState::Seek {
                sample_in_block: 0,
                fraction: 0x1234,
                history: [1, 2, 3, 4],
            },
            end: AxBlockEnd::LoopAtMarker,
        });
        let window = stream
            .publish_ax_stereo_ring(AxBlockSpan::AdjacentPair(1), &mut mem, targets)
            .unwrap();
        let loop_addresses = window.map(|channel| channel.start + 21);
        for (i, buffer) in buffers.into_iter().enumerate() {
            let p = read_pb(&mem, pbs[i]).unwrap();
            assert_eq!(p.get(pb::LOOPING), 1);
            assert_eq!(p.get(pb::IS_STREAM), 0);
            assert_eq!(p.get32(pb::LOOP_ADDR), loop_addresses[i]);
            assert_eq!(p.get32(pb::CUR_ADDR), window[i].start + 2);
            assert_eq!(p.get32(pb::END_ADDR), window[i].start + 27);
            assert_eq!(p.get(pb::LOOP_PRED_SCALE), [0x10, 0x20][i]);
            assert_eq!(
                [p.get_i(pb::LOOP_YN1), p.get_i(pb::LOOP_YN2)],
                [[100, -7], [-40, 32]][i]
            );
            assert_eq!(mem.ram(buffer + 14, 26), Some([0xCC; 26].as_slice()));
        }

        let mut dsp = Dsp::default();
        dsp.ax.set_native_direct_src2(true);
        start_test_dma(&mut dsp, &mut mem, out);
        for block in 0..2 {
            let pcm = play_test_dma_block(&mut dsp, &mut mem, list, 26, block as u64);
            for (i, &frame) in pcm.as_chunks::<2>().0.iter().enumerate() {
                let sample = (block * FRAME + i) as i16;
                let expected = if sample < 24 {
                    [11 + sample, -12 - 2 * sample]
                } else {
                    let loop_sample = (sample - 24) % 7;
                    [101 + loop_sample, -42 - 2 * loop_sample]
                };
                assert_eq!(frame, expected, "frame {sample}");
            }
            for (i, address) in pbs.into_iter().enumerate() {
                let p = read_pb(&mem, address).unwrap();
                assert_eq!(p.get32(pb::CUR_ADDR), loop_addresses[i] + [2, 0][block]);
                assert_eq!(p.get(pb::PRED_SCALE), [0x10, 0x20][i]);
                assert_eq!(
                    [p.get_i(pb::YN1), p.get_i(pb::YN2)],
                    [[[102, 101], [-44, -42]], [[100, -7], [-40, 32]]][block][i]
                );
                assert_eq!(p.get(pb::FRAC), 0x1234);
                assert_eq!(p.get(pb::RUNNING), 1);
            }
        }
        assert_eq!(dsp.ax.native_direct_src2_blocks(), 4);
        assert_eq!(window.map(|channel| channel.samples), [24; 2]);

        let before_pbs = pbs.map(|address| mem.ram(address, pb::SIZE).unwrap().to_vec());
        let before_buffers = buffers.map(|address| mem.ram(address, 40).unwrap().to_vec());
        let mut earlier_loop = file.clone();
        earlier_loop[0x68..0x6C].copy_from_slice(&13u32.to_be_bytes());
        let earlier = crate::brstm::Brstm::parse(&earlier_loop).unwrap();
        for (file, partial) in [
            (&stream, AxBlockSpan::Single(1)),
            (&earlier, AxBlockSpan::AdjacentPair(1)),
            (&stream, AxBlockSpan::AdjacentPair(usize::MAX)),
        ] {
            assert_eq!(
                file.publish_ax_stereo_ring(partial, &mut mem, targets),
                Err(BrstmError::InvalidBlock)
            );
            for i in 0..2 {
                assert_eq!(mem.ram(pbs[i], pb::SIZE), Some(before_pbs[i].as_slice()));
                assert_eq!(mem.ram(buffers[i], 40), Some(before_buffers[i].as_slice()));
            }
        }
    }

    #[test]
    fn brstm_adpcm_complete_window_seeks_and_loops_through_ai() {
        use crate::brstm::AxRingBatch::Pair;
        use crate::brstm::Brstm;

        const FULL: usize = 14;
        const SAMPLES: usize = 2 * FULL + 10;
        const MARKER: usize = 5;
        const SEEK: usize = 3;
        const BUFFERS: [u32; 2] = [0x9000_5000, 0xD000_5800];
        const LENGTH: usize = 48;
        const PREDICTORS: [[u8; 2]; 3] = [[0x10, 0x20], [0x11, 0x21], [0x10, 0x20]];
        const RESIDUALS: [[u8; 2]; 3] = [[0x11, 0xEE], [0x11, 0xEE], [0xFF, 0x33]];
        const LOOP_YN: [[i16; 2]; 2] = [[100, -7], [-40, 32]];
        let mut file = authored_adpcm_stream_with_block_samples(FULL);
        file[0x61] = 1;
        file[0x68..0x6C].copy_from_slice(&(MARKER as u32).to_be_bytes());
        file[0xC4..0xC8].copy_from_slice(&[8, 0, 0, 0]); // Left predictor 1 copies YN1.
        file[0x100..0x104].copy_from_slice(&[8, 0, 0, 0]); // Right predictor 2 copies YN1.
        file[0xE4..0xE8].copy_from_slice(&[0, 80, 0, 77]); // Distinct from ADPC.
        file[0xE8..0xEE].copy_from_slice(&[0, 0x10, 0, 100, 0xFF, 0xF9]);
        file[0x120..0x126].copy_from_slice(&[0, 0x20, 0xFF, 0xD8, 0, 32]);
        file[0x148..0x150].copy_from_slice(&[0, 10, 0, 9, 0xFF, 0xF6, 0xFF, 0xF8]);
        let tail = RSTM_DATA + 32;
        for i in 0..2 {
            for block in 0..3 {
                let (offset, bytes) = if block == 2 {
                    (tail + i * 32, 6)
                } else {
                    (RSTM_DATA + 16 * block + 8 * i, 8)
                };
                file[offset] = PREDICTORS[block][i];
                file[offset + 1..offset + bytes].fill(RESIDUALS[block][i]);
            }
        }
        file[tail + 38..tail + 64].fill(0xA9);
        let stream = Brstm::parse(&file).unwrap();

        let (mut mem, list, left, out) = filter_voice(0);
        let pbs = [left, left + 0x200];
        let mut p = read_pb(&mem, left).unwrap();
        p.set32(pb::NEXT, pbs[1]);
        write_pb(&mut mem, left, &p);
        p.set32(pb::NEXT, 0);
        p.set32(pb::MIXER_CONTROL, 2);
        p.set(pb::MIXER + 4, 0x8000);
        write_pb(&mut mem, pbs[1], &p);
        let targets = std::array::from_fn(|i| AxPublication {
            buffer: BUFFERS[i],
            parameter_block: pbs[i],
            state: AxSourceState::Seek {
                sample_in_block: SEEK as u32,
                fraction: 0x1234,
                history: [3, -4, 5, -6],
            },
            end: AxBlockEnd::LoopAtMarker,
        });
        let span = AxBlockSpan::ThroughTerminal(0);
        let before_pbs = pbs.map(|address| read_pb(&mem, address).unwrap().0);
        for buffer in BUFFERS {
            mem.ram_mut(buffer, 2 * LENGTH).unwrap().fill(0x57);
        }
        let mut broken = file.clone();
        broken[RSTM_DATA + 24] = 0x80; // Right channel, middle frame only.
        let broken = Brstm::parse(&broken).unwrap();
        let mut missing_history = file.clone();
        missing_history[0x8C..0x90].copy_from_slice(&28u32.to_be_bytes());
        let missing_history = Brstm::parse(&missing_history).unwrap();
        let mut overlaps = targets;
        overlaps[1].buffer = 0xD000_5028; // Intersects only the left channel's padding.
        let mut refills = targets;
        refills[1].end = AxBlockEnd::Refill;
        for (stream, span, targets, expected) in [
            (&broken, span, targets, BrstmError::InvalidBlock),
            (
                &missing_history,
                span,
                targets,
                BrstmError::MissingSeekHistory,
            ),
            (
                &stream,
                AxBlockSpan::ThroughTerminal(1),
                targets,
                BrstmError::InvalidBlock,
            ),
            (&stream, span, refills, BrstmError::InvalidBlock),
            (&stream, span, overlaps, BrstmError::AliasedRanges),
        ] {
            assert_eq!(
                stream.publish_ax_ring_batch(span, 0, 2, &mut mem, Pair(targets)),
                Err(expected)
            );
            for i in 0..2 {
                assert_eq!(read_pb(&mem, pbs[i]).unwrap().0, before_pbs[i]);
                assert_eq!(
                    mem.ram(BUFFERS[i], 2 * LENGTH),
                    Some([0x57; 2 * LENGTH].as_slice())
                );
            }
        }
        let Pair(windows) = stream
            .publish_ax_ring_batch(span, 0, 2, &mut mem, Pair(targets))
            .unwrap()
        else {
            panic!("expected both staged ADPCM channels");
        };
        let mut history = [[13, 12], [-16, -14]];
        for i in 0..2 {
            let p = read_pb(&mem, pbs[i]).unwrap();
            let start = (BUFFERS[i] & 0x1FFF_FFFF) * 2;
            assert_eq!(
                windows[i],
                AxBlock {
                    start,
                    end: start + 43,
                    samples: SAMPLES as u32
                }
            );
            assert_eq!(p.get32(pb::CUR_ADDR), start + 5);
            assert_eq!(p.get32(pb::END_ADDR), start + 43);
            assert_eq!(p.get32(pb::LOOP_ADDR), start + 7);
            assert_eq!(p.get(pb::IS_STREAM), 0);
            assert_eq!(p.get(pb::LOOPING), 1);
            assert_eq!(p.get(pb::LOOP_PRED_SCALE), u16::from(PREDICTORS[0][i]));
            assert_eq!([p.get_i(pb::LOOP_YN1), p.get_i(pb::LOOP_YN2)], LOOP_YN[i]);
            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], history[i]);
            let payload = mem.ram(BUFFERS[i], LENGTH).unwrap();
            assert_eq!(
                &payload[..8],
                &file[RSTM_DATA + i * 8..RSTM_DATA + (i + 1) * 8]
            );
            assert_eq!(
                &payload[8..16],
                &file[RSTM_DATA + 16 + i * 8..RSTM_DATA + 16 + (i + 1) * 8]
            );
            assert_eq!(&payload[16..], &file[tail + i * 32..tail + (i + 1) * 32]);
        }

        let mut dsp = Dsp::default();
        dsp.ax.set_native_direct_src2(true);
        start_test_dma(&mut dsp, &mut mem, out);
        let mut position = SEEK;
        for block in 0..2 {
            let pcm = play_test_dma_block(&mut dsp, &mut mem, list, 26, block as u64);
            for (i, &frame) in pcm.as_chunks::<2>().0.iter().enumerate() {
                let step = [[1, -2], [2, -4], [-1, 3]][position / FULL];
                let expected = std::array::from_fn(|channel| {
                    let recent = history[channel][0];
                    let sample = recent + step[channel];
                    history[channel] = [sample, recent];
                    sample
                });
                assert_eq!(frame, expected, "AI block {block}, sample {i}");
                position += 1;
                if position == SAMPLES {
                    position = MARKER;
                    history = LOOP_YN;
                }
            }
            for i in 0..2 {
                let p = read_pb(&mem, pbs[i]).unwrap();
                assert_eq!(p.get32(pb::CUR_ADDR), windows[i].start + [39, 36][block]);
                assert_eq!(p.get(pb::PRED_SCALE), u16::from(PREDICTORS[2][i]));
                assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], history[i]);
                assert_eq!(p.get(pb::RUNNING), 1);
                assert_eq!(p.get(pb::FRAC), 0x1234);
            }
        }
        assert_eq!(dsp.ax.native_direct_src2_blocks(), 4);

        let mut position = [FULL + 3, 2 * FULL + 3];
        let seek = |channel: usize, sample: usize| AxSourceState::SeekInWindow {
            sample: sample as u32,
            fraction: 0x2410 + channel as u16,
            history: [191, -292, 393, -494],
        };
        let late_targets = std::array::from_fn(|channel| AxPublication {
            state: seek(channel, position[channel]),
            ..targets[channel]
        });
        let mut beyond_end = late_targets;
        beyond_end[1].state = seek(1, SAMPLES);
        let mut before_window = late_targets;
        before_window[1].state = seek(1, FULL - 1);
        before_window[0].end = AxBlockEnd::Stop { address: 0x2000 };
        before_window[1].end = AxBlockEnd::Stop { address: 0x3000 };
        let mut without_adpc = file.clone();
        without_adpc[0x0E..0x10].copy_from_slice(&2u16.to_be_bytes());
        without_adpc[0x18..0x20].fill(0);
        let without_adpc = Brstm::parse(&without_adpc).unwrap();
        let mut head_then_missing = late_targets;
        head_then_missing[0].state = seek(0, SEEK);
        let before_pbs = pbs.map(|address| read_pb(&mem, address).unwrap().0);
        for buffer in BUFFERS {
            mem.ram_mut(buffer, LENGTH).unwrap().fill(0x67);
        }
        for (stream, span, rejected, expected) in [
            (&stream, span, beyond_end, BrstmError::InvalidBlock),
            (
                &stream,
                AxBlockSpan::Single(1),
                before_window,
                BrstmError::InvalidBlock,
            ),
            (
                &without_adpc,
                span,
                head_then_missing,
                BrstmError::MissingSeekHistory,
            ),
        ] {
            assert_eq!(
                stream.publish_ax_ring_batch(span, 0, 2, &mut mem, Pair(rejected)),
                Err(expected)
            );
            for i in 0..2 {
                assert_eq!(read_pb(&mem, pbs[i]).unwrap().0, before_pbs[i]);
                assert_eq!(mem.ram(BUFFERS[i], LENGTH), Some([0x67; LENGTH].as_slice()));
            }
        }
        let Pair(seek_windows) = stream
            .publish_ax_ring_batch(span, 0, 2, &mut mem, Pair(late_targets))
            .unwrap()
        else {
            panic!("expected both ADPCM seek windows");
        };
        assert_eq!(seek_windows, windows);
        let mut history = [[5, 3], [11, 8]];
        for i in 0..2 {
            let p = read_pb(&mem, pbs[i]).unwrap();
            assert_eq!(p.get32(pb::CUR_ADDR), windows[i].start + [21, 37][i]);
            assert_eq!(p.get32(pb::LOOP_ADDR), windows[i].start + 7);
            assert_eq!(p.get32(pb::END_ADDR), windows[i].start + 43);
            assert_eq!(p.get(pb::PRED_SCALE), [0x11, 0x20][i]);
            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], history[i]);
            assert_eq!(p.get(pb::FRAC), 0x2410 + i as u16);
            assert_eq!(
                std::array::from_fn(|lane| p.get_i(pb::LAST_SAMPLES + lane as u32 * 2)),
                [191, -292, 393, -494]
            );
        }
        let pcm = play_test_dma_block(&mut dsp, &mut mem, list, 26, 2);
        for (i, &frame) in pcm.as_chunks::<2>().0.iter().enumerate() {
            let expected = std::array::from_fn(|channel| {
                let recent = history[channel][0];
                let sample =
                    recent + [[1, -2], [2, -4], [-1, 3]][position[channel] / FULL][channel];
                history[channel] = [sample, recent];
                position[channel] += 1;
                if position[channel] == SAMPLES {
                    position[channel] = MARKER;
                    history[channel] = LOOP_YN[channel];
                }
                sample
            });
            assert_eq!(frame, expected, "late-seek sample {i}");
        }
        for i in 0..2 {
            let p = read_pb(&mem, pbs[i]).unwrap();
            assert_eq!(p.get32(pb::CUR_ADDR), windows[i].start + [18, 34][i]);
            assert_eq!(p.get(pb::PRED_SCALE), [0x11, 0x20][i]);
            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], history[i]);
            assert_eq!(p.get(pb::FRAC), 0x2410 + i as u16);
        }
        assert_eq!(dsp.ax.native_direct_src2_blocks(), 6);

        let stops = [0x2000, 0x3000];
        let one_shots = std::array::from_fn(|i| AxPublication {
            end: AxBlockEnd::Stop { address: stops[i] },
            ..late_targets[i]
        });
        let Pair(adjacent) = stream
            .publish_ax_ring_batch(
                AxBlockSpan::AdjacentPair(1),
                0,
                2,
                &mut mem,
                Pair(one_shots),
            )
            .unwrap()
        else {
            panic!("expected both ADPCM seek windows");
        };
        for i in 0..2 {
            let p = read_pb(&mem, pbs[i]).unwrap();
            assert_eq!(p.get32(pb::CUR_ADDR), adjacent[i].start + [5, 21][i]);
            assert_eq!(p.get32(pb::LOOP_ADDR), stops[i]);
            assert_eq!(p.get32(pb::END_ADDR), adjacent[i].start + 27);
            assert_eq!(p.get(pb::LOOPING), 0);
        }
    }

    #[test]
    fn brstm_first_block_seek_uses_head_without_an_adpc_table() {
        let mut file = authored_adpcm_stream_with_block_samples(14);
        // Predictor 1 has a unity YN1 tap and no YN2 tap. HEAD and ADPC
        // deliberately disagree so the selected history is observable.
        file[0xC4..0xC8].copy_from_slice(&[0x08, 0, 0, 0]);
        file[0xE4..0xE8].copy_from_slice(&[0, 10, 0xFF, 0xFC]);
        file[0x148..0x14C].copy_from_slice(&[0, 30, 0xFF, 0xFB]);
        file[RSTM_DATA..RSTM_DATA + 8].copy_from_slice(&[0x10, 0x1E, 0x34, 0, 0, 0, 0, 0]);
        let mut without_adpc = file.clone();
        without_adpc[0x0E..0x10].copy_from_slice(&2u16.to_be_bytes());
        without_adpc[0x18..0x20].fill(0);
        without_adpc[0x140..0x160].fill(0);

        let (mut mem, list, pbs, out) = filter_voice(0);
        let mut p = read_pb(&mem, pbs).unwrap();
        p.set32(pb::MIXER_CONTROL, 3);
        p.set(pb::MIXER + 4, 0x4000);
        write_pb(&mut mem, pbs, &p);
        let target = AxPublication {
            buffer: 0x9000_5000,
            parameter_block: pbs,
            state: AxSourceState::Seek {
                sample_in_block: 2,
                fraction: 0x4567,
                history: [101, -102, 103, -104],
            },
            end: AxBlockEnd::Stop { address: 0x3000 },
        };

        let no_table = crate::brstm::Brstm::parse(&without_adpc).unwrap();
        let mut unsupported_cadence = file.clone();
        unsupported_cadence[0x8C..0x90].copy_from_slice(&28u32.to_be_bytes());
        let unsupported = crate::brstm::Brstm::parse(&unsupported_cadence).unwrap();
        assert!(mem.fill_ram(target.buffer, 0xA5, 16));
        let initial_pb = mem.ram(pbs, pb::SIZE).unwrap().to_vec();
        for (stream, block) in [(&no_table, 1), (&unsupported, 0)] {
            assert_eq!(
                stream.publish_ax_block(block, 0, &mut mem, target),
                Err(BrstmError::MissingSeekHistory)
            );
            assert_eq!(mem.ram(target.buffer, 16), Some([0xA5; 16].as_slice()));
            assert_eq!(mem.ram(pbs, pb::SIZE), Some(initial_pb.as_slice()));
        }

        let with_table = crate::brstm::Brstm::parse(&file).unwrap();
        let mut dsp = Dsp::default();
        start_test_dma(&mut dsp, &mut mem, out);
        for (block, (stream, base)) in [(no_table, 10i16), (with_table, 30)]
            .into_iter()
            .enumerate()
        {
            mem.ram_mut(pbs, pb::SIZE)
                .unwrap()
                .copy_from_slice(&initial_pb);
            let window = stream.publish_ax_block(0, 0, &mut mem, target).unwrap();
            let p = read_pb(&mem, pbs).unwrap();
            assert_eq!(p.get32(pb::CUR_ADDR), window.start + 4);
            assert_eq!(p.get32(pb::END_ADDR), window.start + 15);
            assert_eq!(p.get(pb::PRED_SCALE), 0x10);
            // The first two residuals are +1 and -2. A seek to sample 2
            // leaves their decoded results in YN2 and YN1 respectively.
            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [base - 1, base + 1]);
            assert_eq!(p.get(pb::FRAC), 0x4567);
            let output = play_test_dma_block(&mut dsp, &mut mem, list, 26, block as u64);
            let expected: Vec<_> = [103, -104, base + 2]
                .into_iter()
                .chain(std::iter::repeat_n(base + 6, 11))
                .chain(std::iter::repeat_n(0, FRAME - 14))
                .flat_map(|left| [left, left >> 1])
                .collect();
            assert_eq!(output, expected);
            let p = read_pb(&mem, pbs).unwrap();
            assert_eq!(p.get32(pb::CUR_ADDR), 0x3000);
            assert_eq!(p.get(pb::RUNNING), 0);
            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [base + 6; 2]);
            assert_eq!(p.get(pb::FRAC), 0x4567);
        }
    }

    #[test]
    fn brstm_seek_rejects_bad_history_and_offsets_before_publication() {
        let file = authored_adpcm_stream();
        let stream = crate::brstm::Brstm::parse(&file).unwrap();
        let mut truncated = file.clone();
        for offset in [0x1C, 0x144] {
            truncated[offset..offset + 4].copy_from_slice(&0x18u32.to_be_bytes());
        }
        assert_eq!(
            crate::brstm::Brstm::parse(&truncated).err(),
            Some(BrstmError::Malformed)
        );
        let mut alternate_cadence = file.clone();
        alternate_cadence[0x8C..0x90].copy_from_slice(&14u32.to_be_bytes());
        let no_seek = crate::brstm::Brstm::parse(&alternate_cadence).unwrap();
        let (mut mem, _, pbs, _) = filter_voice(0);
        let buffer = 0x9000_5000;
        mem.ram_mut(buffer, 64).unwrap().fill(0x5A);
        let before = mem.ram(pbs, pb::SIZE).unwrap().to_vec();
        for (stream, sample_in_block, error) in [
            (&stream, 10, BrstmError::InvalidBlock),
            (&no_seek, 9, BrstmError::MissingSeekHistory),
        ] {
            assert_eq!(
                stream.publish_ax_block(
                    2,
                    0,
                    &mut mem,
                    AxPublication {
                        buffer,
                        parameter_block: pbs,
                        state: AxSourceState::Seek {
                            sample_in_block,
                            fraction: 0,
                            history: [0; 4],
                        },
                        end: AxBlockEnd::Stop { address: 0 },
                    },
                ),
                Err(error)
            );
            assert_eq!(mem.ram(buffer, 64).unwrap(), &[0x5A; 64]);
            assert_eq!(mem.ram(pbs, pb::SIZE).unwrap(), before);
        }
    }

    #[test]
    fn brstm_stereo_seek_and_refill_publish_both_channels_through_ai() {
        use guest_mem::snap::{Snap, Snapshot};

        let file = authored_adpcm_stream();
        let stream = crate::brstm::Brstm::parse(&file).unwrap();
        let (mut mem, list, pbs, out) = filter_voice(0);
        let pbs = [pbs, pbs + 0x200];
        let buffers = [0x9000_5000, 0xD000_5800];
        let next_buffers = [buffers[0] + 0x200, buffers[1] + 0x200];
        let fractions = [0x1234, 0x4321];
        let histories = [[0, 0, 20, -20], [0, 0, 6, -6]];
        let mut p = read_pb(&mem, pbs[0]).unwrap();
        p.set32(pb::NEXT, pbs[1]);
        write_pb(&mut mem, pbs[0], &p);
        p.set32(pb::NEXT, 0);
        p.set32(pb::MIXER_CONTROL, 2);
        p.set(pb::MIXER + 4, 0x8000);
        write_pb(&mut mem, pbs[1], &p);

        let seek = std::array::from_fn(|i| AxPublication {
            buffer: buffers[i],
            parameter_block: pbs[i],
            state: AxSourceState::Seek {
                sample_in_block: (RSTM_FULL_SAMPLES - FRAME) as u32,
                fraction: fractions[i],
                history: histories[i],
            },
            end: AxBlockEnd::Refill,
        });
        let initial_pbs = pbs.map(|address| mem.ram(address, pb::SIZE).unwrap().to_vec());
        let aliased = AxPublication {
            buffer: pbs[0] | 0x4000_0000,
            ..seek[1]
        };
        assert_eq!(
            stream.publish_ax_stereo_block(1, &mut mem, [seek[0], aliased]),
            Err(BrstmError::AliasedRanges)
        );
        for (address, before) in pbs.into_iter().zip(initial_pbs) {
            assert_eq!(mem.ram(address, pb::SIZE), Some(before.as_slice()));
        }
        for address in buffers {
            assert_eq!(
                mem.ram(address, RSTM_FULL_BYTES),
                Some([0; RSTM_FULL_BYTES].as_slice())
            );
        }

        let pair = stream.publish_ax_stereo_block(1, &mut mem, seek).unwrap();
        for (i, context) in [[0, -5], [2, 2]].into_iter().enumerate() {
            let p = read_pb(&mem, pbs[i]).unwrap();
            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], context);
            assert_eq!(p.get(pb::PRED_SCALE), [0x11, 0][i]);
            assert_eq!(p.get32(pb::CUR_ADDR), pair[i].start + 660);
        }

        let mut dsp = Dsp::default();
        dsp.ax.set_native_linear_adpcm(true);
        start_test_dma(&mut dsp, &mut mem, out);
        let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 0);
        let (played, _) = played.as_chunks::<2>();
        assert_eq!(played[..2], [[20, 6], [-20, -6]]);
        for (i, &frame) in played[2..].iter().enumerate() {
            assert_eq!(frame, [[-5, 2], [0, 2]][i % 2], "seek sample {i}");
        }
        assert_eq!(dsp.ax.native_linear_adpcm_blocks(), 2);

        let stop = pair.map(|window| window.start - 16);
        let finish = std::array::from_fn(|i| AxPublication {
            buffer: next_buffers[i],
            parameter_block: pbs[i],
            state: AxSourceState::Continue,
            end: AxBlockEnd::Stop { address: stop[i] },
        });
        for address in next_buffers {
            mem.ram_mut(address, 40).unwrap().fill(0xA5);
        }
        w32(&mut mem, pbs[1] + pb::CUR_ADDR, pair[1].start + 2);
        let before = pbs.map(|address| mem.ram(address, pb::SIZE).unwrap().to_vec());
        assert_eq!(
            stream.publish_ax_stereo_ring(AxBlockSpan::Single(2), &mut mem, finish),
            Err(BrstmError::InvalidContinuation)
        );
        for (i, saved) in before.iter().enumerate() {
            assert_eq!(mem.ram(pbs[i], pb::SIZE), Some(saved.as_slice()));
            assert_eq!(mem.ram(next_buffers[i], 40).unwrap(), &[0xA5; 40]);
        }
        w32(&mut mem, pbs[1] + pb::CUR_ADDR, pair[1].start);
        let edge = MEM1_SIZE as u32 - 8;
        mem.ram_mut(edge, 8).unwrap().fill(0x5A);
        let right_at_edge = AxPublication {
            buffer: edge,
            ..finish[1]
        };
        let before = pbs.map(|address| mem.ram(address, pb::SIZE).unwrap().to_vec());
        assert_eq!(
            stream.publish_ax_stereo_ring(
                AxBlockSpan::Single(2),
                &mut mem,
                [finish[0], right_at_edge]
            ),
            Err(BrstmError::InvalidGuestRange)
        );
        for (i, saved) in before.iter().enumerate() {
            assert_eq!(mem.ram(pbs[i], pb::SIZE), Some(saved.as_slice()));
            assert_eq!(mem.ram(next_buffers[i], 40).unwrap(), &[0xA5; 40]);
        }
        assert_eq!(mem.ram(edge, 8).unwrap(), &[0x5A; 8]);
        let tail = stream
            .publish_ax_stereo_ring(AxBlockSpan::Single(2), &mut mem, finish)
            .unwrap();
        for (i, &window) in tail.iter().enumerate() {
            let p = read_pb(&mem, pbs[i]).unwrap();
            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [[0, -5], [2, 2]][i]);
            assert_eq!(p.get(pb::FRAC), fractions[i]);
            assert_eq!(p.get32(pb::CUR_ADDR), window.start);
            assert_eq!(window.end, window.start + 11);
            assert_eq!(window.samples, 10);
        }
        let packed_tail = [
            [0x10, 0xd2, 0xd2, 0xd2, 0xd2, 0xd2],
            [0, 0x11, 0x11, 0x11, 0x11, 0x11],
        ];
        for (address, expected) in next_buffers.into_iter().zip(packed_tail) {
            assert_eq!(mem.ram(address, 6), Some(expected.as_slice()));
            assert_eq!(mem.ram(address + 6, 26).unwrap(), &[0xCC; 26]);
            assert_eq!(mem.ram(address + 32, 8).unwrap(), &[0xA5; 8]);
        }

        let mut saved = Snap::saver();
        mem.snap(&mut saved);
        dsp.snap(&mut saved);
        let mut restored_mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut restored = Dsp::default();
        restored.ax.set_native_linear_adpcm(true);
        let mut saved = Snap::loader(saved.into_bytes());
        restored_mem.snap(&mut saved);
        restored.snap(&mut saved);
        saved.finish().unwrap();

        let played = play_test_dma_block(&mut restored, &mut restored_mem, list, 26, 1);
        let (played, _) = played.as_chunks::<2>();
        assert_eq!(played[..2], [[-5, 2], [0, 2]]);
        for (i, &frame) in played[2..12].iter().enumerate() {
            assert_eq!(frame, [[-4, 1], [0, 1]][i % 2], "tail sample {i}");
        }
        assert_eq!(played[12..], [[0, 0]; FRAME - 12]);
        for (i, address) in pbs.into_iter().enumerate() {
            let p = read_pb(&restored_mem, address).unwrap();
            assert_eq!(p.get(pb::RUNNING), 0);
            assert_eq!(p.get32(pb::CUR_ADDR), stop[i]);
            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [[0, -4], [1, 1]][i]);
        }
        assert_eq!(restored.ax.voices_ended, 2);

        let refill = std::array::from_fn(|i| AxPublication {
            state: AxSourceState::Seek {
                sample_in_block: 0,
                fraction: fractions[i],
                history: [[0, 0, -5, 0], [0, 0, 2, 2]][i],
            },
            end: AxBlockEnd::Refill,
            ..finish[i]
        });
        assert_eq!(
            stream.publish_ax_stereo_ring(AxBlockSpan::Single(2), &mut mem, refill),
            Ok(tail)
        );
        let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 1);
        let (played, _) = played.as_chunks::<2>();
        assert_eq!(played[..2], [[-5, 2], [0, 2]]);
        for (i, &frame) in played[2..].iter().enumerate() {
            assert_eq!(frame, [[-4, 1], [0, 1]][i % 2], "looped tail sample {i}");
        }
        for (i, address) in pbs.into_iter().enumerate() {
            let p = read_pb(&mem, address).unwrap();
            assert_eq!(p.get(pb::RUNNING), 1);
            assert_eq!(p.get32(pb::LOOP_ADDR), tail[i].start);
            assert_eq!(p.get32(pb::END_ADDR), tail[i].end);
            assert_eq!(p.get32(pb::CUR_ADDR), tail[i].start + 8);
            assert_eq!(mem.ram(next_buffers[i] + 6, 26).unwrap(), &[0xCC; 26]);
        }
        assert_eq!(dsp.ax.voices_ended, 0);
    }

    #[test]
    fn brstm_stereo_prefill_keeps_both_live_histories_across_the_ai_join() {
        let mut file = authored_adpcm_stream_with_block_samples(112);
        let block = RSTM_DATA + 2 * 64;
        let tail = block + 2 * 64;
        // Right predictor 2 copies its latest sample, so block 1 counts up
        // from the ADPC seed of 4 and the tail counts down from the live 116.
        file[0x100..0x102].copy_from_slice(&2048i16.to_be_bytes());
        for frame in file[block + 64..tail].as_chunks_mut::<8>().0 {
            *frame = [0x20, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11];
        }
        file[tail + 32..tail + 38].copy_from_slice(&[0x20, 0xEE, 0xEE, 0xEE, 0xEE, 0xEE]);
        for (i, pad) in file[tail + 6..tail + 32].iter_mut().enumerate() {
            *pad = 0xA0 | i as u8;
        }
        let stream = crate::brstm::Brstm::parse(&file).unwrap();
        let mut malformed = file.clone();
        malformed[tail + 32] = 0x80;
        let malformed = crate::brstm::Brstm::parse(&malformed).unwrap();

        let (mut mem, list, pbs, out) = filter_voice(0);
        let pbs = [pbs, pbs + 0x200];
        let buffers = [0x9000_5000, 0xD000_5800];
        let starts = [0x2000_A000, 0x2000_B000];
        let stops = starts.map(|start| start - 16);
        let (fractions, histories) = ([0x1234, 0x4321], [[0, 0, 20, -20], [0, 0, 6, -6]]);
        let mut p = read_pb(&mem, pbs[0]).unwrap();
        p.set32(pb::NEXT, pbs[1]);
        write_pb(&mut mem, pbs[0], &p);
        p.set32(pb::NEXT, 0);
        p.set32(pb::MIXER_CONTROL, 2);
        p.set(pb::MIXER + 4, 0x8000);
        write_pb(&mut mem, pbs[1], &p);
        for addr in buffers {
            mem.ram_mut(addr, 104).unwrap().fill(0x5A);
        }
        let targets = std::array::from_fn(|i| AxPublication {
            buffer: buffers[i],
            parameter_block: pbs[i],
            state: AxSourceState::Seek {
                sample_in_block: 20,
                fraction: fractions[i],
                history: histories[i],
            },
            end: AxBlockEnd::Stop { address: stops[i] },
        });
        let initial_pbs = pbs.map(|addr| mem.ram(addr, pb::SIZE).unwrap().to_vec());
        let aliases_tail = AxPublication {
            parameter_block: (buffers[0] | 0x4000_0000) + 64,
            ..targets[1]
        };
        let aliases_padding = AxPublication {
            parameter_block: (buffers[0] | 0x4000_0000) + 72,
            ..targets[1]
        };
        let alias_before = mem
            .ram(aliases_padding.parameter_block, pb::SIZE)
            .unwrap()
            .to_vec();
        assert_eq!(
            stream.publish_ax_stereo_ring(
                AxBlockSpan::AdjacentPair(1),
                &mut mem,
                [targets[0], aliases_padding]
            ),
            Err(BrstmError::AliasedRanges)
        );
        assert_eq!(
            mem.ram(aliases_padding.parameter_block, pb::SIZE),
            Some(alias_before.as_slice())
        );
        let seeks_past_first = AxPublication {
            state: AxSourceState::Seek {
                sample_in_block: 112,
                fraction: 0,
                history: [0; 4],
            },
            ..targets[1]
        };
        for (stream, right, error) in [
            (&stream, aliases_tail, BrstmError::AliasedRanges),
            (&malformed, targets[1], BrstmError::InvalidBlock),
            (&stream, seeks_past_first, BrstmError::InvalidBlock),
        ] {
            assert_eq!(
                stream.publish_ax_stereo_block_pair(1, &mut mem, [targets[0], right]),
                Err(error)
            );
            for (i, before) in initial_pbs.iter().enumerate() {
                assert_eq!(mem.ram(pbs[i], pb::SIZE), Some(before.as_slice()));
                assert_eq!(mem.ram(buffers[i], 104).unwrap(), &[0x5A; 104]);
            }
        }

        let pair = stream
            .publish_ax_stereo_block_pair(1, &mut mem, targets)
            .unwrap();
        let playback_pbs = pbs.map(|addr| mem.ram(addr, pb::SIZE).unwrap().to_vec());
        for addr in buffers {
            assert_eq!(mem.ram(addr + 70, 34).unwrap(), &[0x5A; 34]);
        }
        assert_eq!(
            stream.publish_ax_stereo_ring(AxBlockSpan::AdjacentPair(1), &mut mem, targets),
            Ok(pair)
        );
        for (i, window) in pair.iter().enumerate() {
            let p = read_pb(&mem, pbs[i]).unwrap();
            assert_eq!(mem.ram(pbs[i], pb::SIZE), Some(playback_pbs[i].as_slice()));
            assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [[0, -5], [24, 23]][i]);
            assert_eq!(p.get32(pb::CUR_ADDR), starts[i] + 24);
            assert_eq!(
                (window.start, window.end, window.samples),
                (starts[i], starts[i] + 139, 122)
            );
            assert_eq!(
                mem.ram(buffers[i], 64),
                Some(&file[block + i * 64..block + (i + 1) * 64])
            );
            assert_eq!(
                mem.ram(buffers[i] + 64, 32),
                Some(&file[tail + i * 32..tail + (i + 1) * 32])
            );
            assert_eq!(mem.ram(buffers[i] + 96, 8).unwrap(), &[0x5A; 8]);
        }

        let expected: Vec<_> = [[20, 6], [-20, -6]]
            .into_iter()
            .chain(
                (25..=116)
                    .zip([-5, 0].into_iter().cycle())
                    .map(|(r, l)| [l, r]),
            )
            .chain(
                (96..=114)
                    .rev()
                    .step_by(2)
                    .zip([-4, 0].into_iter().cycle())
                    .map(|(r, l)| [l, r]),
            )
            .chain(std::iter::repeat_n([0, 0], 2 * FRAME - 104))
            .collect();
        let mut dsp = Dsp::default();
        dsp.ax.set_native_linear_adpcm(true);
        start_test_dma(&mut dsp, &mut mem, out);
        let (expected, remainder) = expected.as_chunks::<FRAME>();
        assert!(remainder.is_empty());
        for (block, expected) in expected.iter().enumerate() {
            let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, block as u64);
            assert_eq!(played.as_chunks::<2>().0, expected, "AI block {block}");
            for (i, addr) in pbs.into_iter().enumerate() {
                let p = read_pb(&mem, addr).unwrap();
                let (cursor, yn, running) = if block == 0 {
                    (starts[i] + 134, [[0, -4], [108, 110]][i], 1)
                } else {
                    (stops[i], [[0, -4], [96, 98]][i], 0)
                };
                assert_eq!(p.get32(pb::CUR_ADDR), cursor);
                assert_eq!(p.get32(pb::END_ADDR), pair[i].end);
                assert_eq!(p.get(pb::PRED_SCALE), [0x10, 0x20][i]);
                assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], yn);
                assert_eq!(p.get(pb::RUNNING), running);
                assert_eq!(p.get(pb::FRAC), fractions[i]);
            }
        }
        assert_eq!(dsp.ax.native_linear_adpcm_blocks(), 4);
        assert_eq!(dsp.ax.voices_ended, 2);
    }

    fn pcm_brstm_fixture<const N: usize, const WIDTH: usize>(
        codec: u32,
        full: &[[[u8; WIDTH]; N]],
        tail: &[[u8; WIDTH]],
    ) -> (Vec<u8>, Vec<usize>) {
        const DATA: usize = 0x100;
        const PAYLOAD: usize = DATA + 0x20;
        const TAIL_STRIDE: usize = 32;
        let full_bytes = N * WIDTH;
        let tail_bytes = tail.len() * WIDTH;
        let tail_start = PAYLOAD + 2 * full.len() * full_bytes;
        let selected_tail = tail_start + TAIL_STRIDE;
        let mut file = vec![0; selected_tail + TAIL_STRIDE];
        file[..8].copy_from_slice(b"RSTM\xFE\xFF\x01\x00");
        let file_len = file.len() as u32;
        for (at, word) in [
            (0x08, file_len),
            (0x0C, 0x0040_0002),
            (0x10, 0x40),
            (0x14, 0xC0),
            (0x20, DATA as u32),
            (0x24, file_len - DATA as u32),
            (0x40, u32::from_be_bytes(*b"HEAD")),
            (0x44, 0xC0),
            (0x48, 0x0100_0000),
            (0x4C, 0x18),
            (0x50, 0x0100_0000),
            (0x54, 0x4C),
            (0x58, 0x0100_0000),
            (0x5C, 0x58),
            (0x60, (codec << 24) | 0x200),
            (0x64, 32_000 << 16),
            (0x6C, (full.len() * N + tail.len()) as u32),
            (0x70, PAYLOAD as u32),
            (0x74, (full.len() + 1) as u32),
            (0x78, full_bytes as u32),
            (0x7C, N as u32),
            (0x80, tail_bytes as u32),
            (0x84, tail.len() as u32),
            (0x88, TAIL_STRIDE as u32),
            (0x94, 0x0100_0000),
            (0x98, 0x0100_0000),
            (0x9C, 0x70),
            (0xA0, 0x0200_0000),
            (0xA4, 0x0100_0000),
            (0xA8, 0x78),
            (0xAC, 0x0100_0000),
            (0xB0, 0x80),
            (DATA, u32::from_be_bytes(*b"DATA")),
            (DATA + 4, file_len - DATA as u32),
            (DATA + 8, 0x18),
        ] {
            file[at..at + 4].copy_from_slice(&word.to_be_bytes());
        }
        file[0xB8..0xBB].copy_from_slice(&[2, 0, 1]);
        file[PAYLOAD..tail_start].fill(0x66);
        file[tail_start..selected_tail].fill(0x99);
        file[selected_tail..].fill(0xC7);
        let offsets = (0..full.len())
            .map(|i| PAYLOAD + (2 * i + 1) * full_bytes)
            .chain(std::iter::once(selected_tail))
            .collect::<Vec<_>>();
        for (&at, samples) in offsets
            .iter()
            .zip(full.iter().map(|block| block.as_slice()).chain([tail]))
        {
            let bytes = samples.as_flattened();
            file[at..at + bytes.len()].copy_from_slice(bytes);
        }
        (file, offsets)
    }

    #[test]
    fn brstm_pcm16_publishes_selected_full_and_padded_final_blocks_through_ai() {
        use crate::brstm::BrstmPcm16;

        const FULL: [i16; 16] = [
            i16::MIN,
            -1234,
            -1,
            0,
            1,
            1234,
            i16::MAX,
            42,
            700,
            -700,
            7,
            -7,
            123,
            -124,
            16384,
            -16384,
        ];
        const TAIL: [i16; 3] = [-2345, 2222, -17];
        let (file, file_offsets) = pcm_brstm_fixture(
            1,
            &[FULL.map(i16::to_be_bytes)],
            &TAIL.map(i16::to_be_bytes),
        );
        let stream = BrstmPcm16::parse(&file).unwrap();
        assert_eq!(stream.sample_rate(), 32_000);
        assert_eq!(stream.sample_count(), 19);
        assert_eq!(stream.channel_count(), 2);
        assert_eq!(stream.block_count(), 2);
        assert!(matches!(
            crate::brstm::Brstm::parse(&file),
            Err(BrstmError::Unsupported)
        ));
        let mut short_sample = file.clone();
        short_sample[0x80..0x84].copy_from_slice(&5u32.to_be_bytes());
        assert!(matches!(
            BrstmPcm16::parse(&short_sample),
            Err(BrstmError::Malformed)
        ));

        let (mut mem, list, pb_addr, out) = filter_voice(0);
        let buffer = 0x9000_5800;
        let start = 0x0800_2C00;
        let stop = start - 16;
        let mut dsp = Dsp::default();
        dsp.ax.set_native_direct_src2(true);
        start_test_dma(&mut dsp, &mut mem, out);

        for (index, (source, file_offset)) in [FULL.as_slice(), &TAIL]
            .into_iter()
            .zip(file_offsets)
            .enumerate()
        {
            let mut p = read_pb(&mem, pb_addr).unwrap();
            p.set(pb::RUNNING, 1);
            p.set(pb::LOOPING, 1);
            p.set(pb::IS_STREAM, 1);
            p.set(pb::FORMAT, FMT_ADPCM);
            p.set32(pb::RATIO, 0x0001_4321);
            p.set(pb::FRAC, 0x3355);
            for (lane, sample) in [10, 20, 30, 40].into_iter().enumerate() {
                p.set(pb::LAST_SAMPLES + 2 * lane as u32, sample);
            }
            for offset in (pb::COEFS..=pb::YN2).step_by(2) {
                p.set(offset, 0x5A5A);
            }
            write_pb(&mut mem, pb_addr, &p);
            mem.ram_mut(buffer, 33).unwrap().fill(0xD9);

            if index == 1 {
                let before = mem.ram(pb_addr, pb::SIZE).unwrap().to_vec();
                let alias = (buffer | 0x4000_0000) + 8;
                let alias_before = mem.ram(alias, pb::SIZE).unwrap().to_vec();
                let short_buffer = 0x9000_0000 + MEM2_SIZE as u32 - 8;
                mem.ram_mut(short_buffer, 8).unwrap().fill(0xA4);
                assert_eq!(
                    stream.publish_ax_block(index, 1, &mut mem, buffer, alias, stop),
                    Err(BrstmError::AliasedRanges)
                );
                assert_eq!(
                    stream.publish_ax_block(index, 1, &mut mem, short_buffer, pb_addr, stop),
                    Err(BrstmError::InvalidGuestRange)
                );
                assert_eq!(
                    stream.publish_ax_block(index, 2, &mut mem, buffer, pb_addr, stop),
                    Err(BrstmError::InvalidBlock)
                );
                assert_eq!(mem.ram(pb_addr, pb::SIZE), Some(before.as_slice()));
                assert_eq!(mem.ram(alias, pb::SIZE), Some(alias_before.as_slice()));
                assert_eq!(mem.ram(buffer, 33), Some([0xD9; 33].as_slice()));
                assert_eq!(mem.ram(short_buffer, 8), Some([0xA4; 8].as_slice()));
            }

            let window = stream
                .publish_ax_block(index, 1, &mut mem, buffer, pb_addr, stop)
                .unwrap();
            let end = start + source.len() as u32 - 1;
            assert_eq!(
                window,
                AxBlock {
                    start,
                    end,
                    samples: source.len() as u32
                }
            );
            assert_eq!(
                mem.ram(buffer, 32),
                Some(&file[file_offset..file_offset + 32])
            );
            assert_eq!(mem.ram(buffer + 32, 1), Some([0xD9].as_slice()));
            let p = read_pb(&mem, pb_addr).unwrap();
            assert_eq!(p.get(pb::FORMAT), FMT_PCM16);
            assert_eq!(p.get(pb::ADPCM_GAIN), 0x0800);
            assert_eq!(
                [p.get(pb::LOOPING), p.get(pb::IS_STREAM), p.get(pb::RUNNING)],
                [0, 0, 1]
            );
            assert_eq!(
                [
                    p.get32(pb::CUR_ADDR),
                    p.get32(pb::END_ADDR),
                    p.get32(pb::LOOP_ADDR)
                ],
                [start, end, stop]
            );
            assert_eq!(p.get32(pb::RATIO), 0x0001_4321);
            assert_eq!(p.get(pb::FRAC), 0x3355);
            for (lane, sample) in [10, 20, 30, 40].into_iter().enumerate() {
                assert_eq!(p.get(pb::LAST_SAMPLES + 2 * lane as u32), sample);
            }
            for offset in (pb::COEFS..=pb::YN2)
                .step_by(2)
                .filter(|&offset| offset != pb::ADPCM_GAIN)
            {
                assert_eq!(p.get(offset), 0);
            }
            let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, index as u64);
            let expected: [[i16; 2]; FRAME] =
                std::array::from_fn(|i| [source.get(i).copied().unwrap_or(0), 0]);
            assert_eq!(played.as_chunks::<2>().0, &expected);
            let p = read_pb(&mem, pb_addr).unwrap();
            assert_eq!(p.get(pb::RUNNING), 0);
            assert_eq!(p.get32(pb::CUR_ADDR), stop);
            assert_eq!(
                [p.get_i(pb::YN1), p.get_i(pb::YN2)],
                [source[source.len() - 1], source[source.len() - 2]]
            );
        }
        assert_eq!(dsp.ax.native_direct_src2_blocks(), 2);
    }

    #[test]
    fn brstm_pcm16_refill_keeps_live_state_through_ai() {
        use crate::brstm::{AxPcm16Mode, BrstmPcm16};
        use guest_mem::snap::Snapshot;

        const TAIL: i16 = -10001;
        const FRAC: u16 = 0x395B;
        const LOOP_PRED: u16 = 0x21;
        const FIRST: u32 = 0x8000_5000;
        const SECOND: u32 = 0x9000_6800;
        const STOP: u32 = 0x2800 - 16;
        let first: [i16; FRAME] = std::array::from_fn(|i| 4000 - 97 * i as i16);
        let second: [i16; FRAME] = std::array::from_fn(|i| -3000 + 109 * i as i16);
        let (file, file_offsets) = pcm_brstm_fixture(
            1,
            &[first.map(i16::to_be_bytes), second.map(i16::to_be_bytes)],
            &[TAIL.to_be_bytes()],
        );
        let stream = BrstmPcm16::parse(&file).unwrap();
        let (mut mem, list, pb_addr, out) = filter_voice(0);
        let mut dsp = Dsp::default();
        dsp.ax.set_native_direct_src2(true);
        start_test_dma(&mut dsp, &mut mem, out);
        let first_window = stream
            .publish_ax_block_with_mode(0, 1, &mut mem, FIRST, pb_addr, AxPcm16Mode::BeginStream)
            .unwrap();
        let mut p = read_pb(&mem, pb_addr).unwrap();
        p.set(pb::FRAC, FRAC);
        p.set(pb::LOOP_PRED_SCALE, LOOP_PRED);
        for (lane, value) in [0x101, 0x202, 0x303, 0x404].into_iter().enumerate() {
            p.set(pb::LAST_SAMPLES + 2 * lane as u32, value);
        }
        write_pb(&mut mem, pb_addr, &p);

        let check_full =
            |dsp: &mut Dsp, mem: &mut Mem, i, window: AxBlock, source: [i16; FRAME]| {
                let played = play_test_dma_block(dsp, mem, list, 26, i);
                assert_eq!(played.as_chunks::<2>().0, &source.map(|sample| [sample, 0]));
                let p = read_pb(mem, pb_addr).unwrap();
                assert_eq!(p.get(pb::RUNNING), 1, "a consumed stream remains active");
                assert_eq!(p.get32(pb::CUR_ADDR), window.start);
                assert_eq!(p.get32(pb::LOOP_ADDR), window.start);
                assert_eq!(p.get32(pb::END_ADDR), window.end);
                assert_eq!(p.get_i(pb::YN1), source[FRAME - 1]);
                assert_eq!(p.get_i(pb::YN2), source[FRAME - 2]);
                assert_eq!(p.get(pb::PRED_SCALE), LOOP_PRED);
                assert_eq!(p.get(pb::FRAC), FRAC);
                p
            };
        let check_live = |before: &Pb, after: &Pb| {
            for offset in [
                pb::RUNNING,
                pb::MIXER,
                pb::VOL_ENV,
                pb::PRED_SCALE,
                pb::YN1,
                pb::YN2,
            ]
            .into_iter()
            .chain((pb::FRAC..pb::FRAC + 10).step_by(2))
            {
                assert_eq!(
                    after.get(offset),
                    before.get(offset),
                    "PB offset {offset:#x}"
                );
            }
        };
        let p = check_full(&mut dsp, &mut mem, 0, first_window, first);
        let second_window = stream
            .publish_ax_block_with_mode(
                1,
                1,
                &mut mem,
                SECOND,
                pb_addr,
                AxPcm16Mode::RefillStream {
                    previous: first_window,
                },
            )
            .unwrap();
        check_live(&p, &read_pb(&mem, pb_addr).unwrap());
        let p = check_full(&mut dsp, &mut mem, 1, second_window, second);

        let mut saved = Snap::saver();
        mem.snap(&mut saved);
        dsp.snap(&mut saved);
        let mut restored_mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut restored_dsp = Dsp::default();
        restored_dsp.ax.set_native_direct_src2(true);
        let mut saved = Snap::loader(saved.into_bytes());
        restored_mem.snap(&mut saved);
        restored_dsp.snap(&mut saved);
        saved.finish().unwrap();

        for (dsp, mem) in [(&mut dsp, &mut mem), (&mut restored_dsp, &mut restored_mem)] {
            let payload = mem.ram(FIRST, 33).unwrap().to_vec();
            let voice = mem.ram(pb_addr, pb::SIZE).unwrap().to_vec();
            let finish = |mem: &mut Mem, previous| {
                stream.publish_ax_block_with_mode(
                    2,
                    1,
                    mem,
                    FIRST,
                    pb_addr,
                    AxPcm16Mode::FinishStream {
                        previous,
                        stop_address: STOP,
                    },
                )
            };
            assert_eq!(
                finish(mem, first_window),
                Err(BrstmError::InvalidContinuation)
            );
            assert_eq!(mem.ram(FIRST, 33), Some(payload.as_slice()));
            assert_eq!(mem.ram(pb_addr, pb::SIZE), Some(voice.as_slice()));
            let terminal = finish(mem, second_window).unwrap();
            assert_eq!(
                terminal,
                AxBlock {
                    start: first_window.start,
                    end: first_window.start,
                    samples: 1
                }
            );
            let tail_at = file_offsets[2];
            assert_eq!(mem.ram(FIRST, 32), Some(&file[tail_at..tail_at + 32]));
            assert_eq!(mem.ram(FIRST + 32, 1), Some(&payload[32..33]));
            let terminal_pb = read_pb(mem, pb_addr).unwrap();
            check_live(&p, &terminal_pb);
            assert_eq!(
                [terminal_pb.get(pb::LOOPING), terminal_pb.get(pb::IS_STREAM)],
                [0, 0]
            );
            let played = play_test_dma_block(dsp, mem, list, 26, 2);
            assert_eq!(played[..2], [TAIL, 0]);
            assert!(played[2..].iter().all(|&sample| sample == 0));
            let p = read_pb(mem, pb_addr).unwrap();
            assert_eq!(p.get(pb::RUNNING), 0);
            assert_eq!(p.get32(pb::CUR_ADDR), STOP);
            assert_eq!(
                [p.get_i(pb::YN1), p.get_i(pb::YN2)],
                [TAIL, second[FRAME - 1]]
            );
            assert_eq!(p.get(pb::FRAC), FRAC);
        }
        assert_eq!(dsp.ax.native_direct_src2_blocks(), 3);
        assert_eq!(restored_dsp.ax.native_direct_src2_blocks(), 1);
    }

    #[test]
    fn brstm_pcm8_publishes_byte_addressed_stream_through_ai() {
        use crate::brstm::{AxPcmMode, Brstm, BrstmPcm16, BrstmPcm8};

        const FIRST: u32 = 0xD000_5800;
        const LAST: u32 = 0x8000_5000;
        const STOP: u32 = 0x4FFF;
        const FRAC: u16 = 0x1234;
        let cycle = [0x80, 0xff, 0x00, 0x01, 0x7f, 0xa4];
        let expected_cycle = [-32768, -256, 0, 256, 32512, -23552];
        let full: [[u8; 1]; FRAME] = std::array::from_fn(|i| [cycle[i % cycle.len()]]);
        let tail = [[0x91], [0x28], [0xfe]];
        let (file, offsets) = pcm_brstm_fixture(0, &[full], &tail);
        let stream = BrstmPcm8::parse(&file).expect("codec-0 BRSTM should be publishable");
        assert_eq!(stream.sample_count(), FRAME as u32 + 3);
        assert_eq!(stream.channel_count(), 2);
        assert!(matches!(
            BrstmPcm16::parse(&file),
            Err(BrstmError::Unsupported)
        ));
        assert!(matches!(Brstm::parse(&file), Err(BrstmError::Unsupported)));
        let mut short_tail = file.clone();
        short_tail[0x80..0x84].copy_from_slice(&2u32.to_be_bytes());
        assert!(matches!(
            BrstmPcm8::parse(&short_tail),
            Err(BrstmError::Malformed)
        ));

        let (mut mem, list, pb_addr, out) = filter_voice(0);
        let mut p = read_pb(&mem, pb_addr).unwrap();
        p.set(pb::FRAC, FRAC);
        for offset in (pb::COEFS..=pb::YN2).step_by(2) {
            p.set(offset, 0xA5A5);
        }
        write_pb(&mut mem, pb_addr, &p);
        let mut dsp = Dsp::default();
        dsp.ax.set_native_direct_src2(true);
        start_test_dma(&mut dsp, &mut mem, out);

        let window = stream
            .publish_ax_block_with_mode(0, 1, &mut mem, FIRST, pb_addr, AxPcmMode::BeginStream)
            .unwrap();
        assert_eq!(
            window,
            AxBlock {
                start: 0x1000_5800,
                end: 0x1000_585F,
                samples: 96
            }
        );
        assert_eq!(
            mem.ram(FIRST, FRAME),
            Some(&file[offsets[0]..offsets[0] + FRAME])
        );
        let p = read_pb(&mem, pb_addr).unwrap();
        assert_eq!(p.get(pb::FORMAT), FMT_PCM8);
        assert_eq!(p.get(pb::ADPCM_GAIN), 0x0100);
        for offset in (pb::COEFS..=pb::YN2)
            .step_by(2)
            .filter(|&offset| offset != pb::ADPCM_GAIN)
        {
            assert_eq!(p.get(offset), 0);
        }
        let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 0);
        for (i, &frame) in played.as_chunks::<2>().0.iter().enumerate() {
            assert_eq!(frame, [expected_cycle[i % expected_cycle.len()], 0]);
        }
        let p = read_pb(&mem, pb_addr).unwrap();
        assert_eq!(p.get(pb::RUNNING), 1);
        assert_eq!(p.get32(pb::CUR_ADDR), window.start);
        assert_eq!(p.get32(pb::END_ADDR), window.end);
        assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [-23552, 32512]);
        let history = [0, 2, 4, 6].map(|offset| p.get(pb::LAST_SAMPLES + offset));

        let finish = |mem: &mut Mem, pb_addr, previous| {
            stream.publish_ax_block_with_mode(
                1,
                1,
                mem,
                LAST,
                pb_addr,
                AxPcmMode::FinishStream {
                    previous,
                    stop_address: STOP,
                },
            )
        };
        mem.ram_mut(LAST, 33).unwrap().fill(0x5A);
        let alias = (LAST | 0x4000_0000) + 4; // Overlaps only the padded tail.
        let alias_before = mem.ram(alias, pb::SIZE).unwrap().to_vec();
        let pb_before = mem.ram(pb_addr, pb::SIZE).unwrap().to_vec();
        let stale = AxBlock {
            end: window.end - 1,
            ..window
        };
        assert_eq!(
            finish(&mut mem, pb_addr, stale),
            Err(BrstmError::InvalidContinuation)
        );
        assert_eq!(
            finish(&mut mem, alias, window),
            Err(BrstmError::AliasedRanges)
        );
        assert_eq!(mem.ram(LAST, 33), Some([0x5A; 33].as_slice()));
        assert_eq!(mem.ram(pb_addr, pb::SIZE), Some(pb_before.as_slice()));
        assert_eq!(mem.ram(alias, pb::SIZE), Some(alias_before.as_slice()));

        let terminal = finish(&mut mem, pb_addr, window).unwrap();
        assert_eq!(
            terminal,
            AxBlock {
                start: 0x5000,
                end: 0x5002,
                samples: 3
            }
        );
        assert_eq!(mem.ram(LAST, 32), Some(&file[offsets[1]..offsets[1] + 32]));
        assert_eq!(mem.ram(LAST + 3, 29), Some([0xC7; 29].as_slice()));
        assert_eq!(mem.ram(LAST + 32, 1), Some([0x5A].as_slice()));
        let p = read_pb(&mem, pb_addr).unwrap();
        assert_eq!(p.get32(pb::CUR_ADDR), terminal.start);
        assert_eq!(p.get32(pb::END_ADDR), terminal.end);
        assert_eq!(p.get(pb::FRAC), FRAC);
        assert_eq!(
            [0, 2, 4, 6].map(|offset| p.get(pb::LAST_SAMPLES + offset)),
            history
        );
        assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [-23552, 32512]);
        let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 1);
        assert_eq!(played[..6], [-28416, 0, 10240, 0, -512, 0]);
        assert!(played[6..].iter().all(|&sample| sample == 0));
        let p = read_pb(&mem, pb_addr).unwrap();
        assert_eq!(p.get(pb::RUNNING), 0);
        assert_eq!(p.get32(pb::CUR_ADDR), STOP);
        assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [-512, 10240]);
        assert_eq!(dsp.ax.native_direct_src2_blocks(), 2);
    }

    #[test]
    fn brstm_pcm_complete_window_loops_at_the_file_marker_through_ai() {
        use crate::brstm::AxRingBatch::Pair;
        use crate::brstm::{AxPcmLoopHistory, AxPcmMode, AxPcmPublication, BrstmPcm};

        fn check<const SIXTEEN_BIT: bool>(mut file: Vec<u8>, left: &[u8], expected: [[i16; 2]; 4]) {
            const BUFFERS: [u32; 2] = [0x8000_5000, 0xD000_5800];
            const RESET: [i16; 2] = [-271, 311];
            const FRAC: u16 = 0x4321;
            let width = if SIXTEEN_BIT { 2 } else { 1 };
            let left_tail = file.len() - 64;
            file[left_tail..left_tail + left.len()].copy_from_slice(left);
            file[0x61] = 1;
            file[0x68..0x6c].copy_from_slice(&(FRAME as u32 + 2).to_be_bytes());
            let stream = BrstmPcm::<'_, SIXTEEN_BIT>::parse(&file).unwrap();

            let (mut mem, list, left_pb, out) = filter_voice(0);
            let pbs = [left_pb, 0x8000_3000];
            let mut p = read_pb(&mem, left_pb).unwrap();
            p.set32(pb::NEXT, pbs[1]);
            p.set(pb::FRAC, FRAC);
            write_pb(&mut mem, left_pb, &p);
            p.set32(pb::NEXT, 0);
            p.set32(pb::MIXER_CONTROL, 2);
            p.set(pb::MIXER + 4, 0x8000);
            write_pb(&mut mem, pbs[1], &p);

            let histories = [
                AxPcmLoopHistory::Carry,
                AxPcmLoopHistory::Reset {
                    recent: RESET[0],
                    previous: RESET[1],
                },
            ];
            let targets = std::array::from_fn(|i| AxPcmPublication {
                buffer: BUFFERS[i],
                parameter_block: pbs[i],
                mode: AxPcmMode::LoopAtMarker {
                    history: histories[i],
                },
            });

            let fill = vec![0x5A; FRAME * width + 1];
            for address in BUFFERS {
                mem.ram_mut(address, fill.len())
                    .unwrap()
                    .copy_from_slice(&fill);
            }
            let before = pbs.map(|address| mem.ram(address, pb::SIZE).unwrap().to_vec());
            let mut offloop = file.clone();
            offloop[0x61] = 0;
            let mut partial = file.clone();
            partial[0x68..0x6c].copy_from_slice(&2u32.to_be_bytes());
            let one_shot = AxPcmPublication {
                mode: AxPcmMode::OneShot {
                    stop_address: 0x4000,
                },
                ..targets[0]
            };
            for (candidate, block) in [(&file, 0), (&offloop, 1), (&partial, 1)] {
                let candidate = BrstmPcm::<'_, SIXTEEN_BIT>::parse(candidate).unwrap();
                assert_eq!(
                    candidate.publish_ax_ring_batch(
                        block,
                        0,
                        2,
                        &mut mem,
                        Pair([one_shot, targets[1]])
                    ),
                    Err(BrstmError::InvalidBlock)
                );
                for i in 0..2 {
                    assert_eq!(mem.ram(BUFFERS[i], fill.len()), Some(fill.as_slice()));
                    assert_eq!(mem.ram(pbs[i], pb::SIZE), Some(before[i].as_slice()));
                }
            }

            let Pair(windows) = stream
                .publish_ax_ring_batch(1, 0, 2, &mut mem, Pair(targets))
                .unwrap()
            else {
                panic!("two PCM file loops");
            };
            for i in 0..2 {
                let start = (BUFFERS[i] & 0x1fff_ffff) / width as u32;
                assert_eq!(
                    windows[i],
                    AxBlock {
                        start,
                        end: start + 3,
                        samples: 4
                    }
                );
                let p = read_pb(&mem, pbs[i]).unwrap();
                assert_eq!(p.get(pb::LOOPING), 1);
                assert_eq!(p.get(pb::IS_STREAM), u16::from(i == 0));
                assert_eq!(p.get32(pb::CUR_ADDR), start);
                assert_eq!(p.get32(pb::LOOP_ADDR), start + 2);
                assert_eq!(p.get32(pb::END_ADDR), start + 3);
                let tail_start = left_tail + i * 32;
                assert_eq!(
                    mem.ram(BUFFERS[i], 32),
                    Some(&file[tail_start..tail_start + 32])
                );
                assert_eq!(mem.ram(BUFFERS[i] + 32, 1), Some([0x5A].as_slice()));
            }

            let mut dsp = Dsp::default();
            dsp.ax.set_native_direct_src2(true);
            start_test_dma(&mut dsp, &mut mem, out);
            let loop_history = [[expected[3][0], expected[2][0]], RESET];
            for block in 0..2 {
                let samples = play_test_dma_block(&mut dsp, &mut mem, list, 26, block);
                for (i, sample) in samples.as_chunks::<2>().0.iter().enumerate() {
                    let file_sample = if block == 0 && i < 4 { i } else { 2 + i % 2 };
                    assert_eq!(
                        *sample, expected[file_sample],
                        "DMA block {block} sample {i}"
                    );
                }
                for i in 0..2 {
                    let p = read_pb(&mem, pbs[i]).unwrap();
                    assert_eq!(p.get(pb::RUNNING), 1);
                    assert_eq!(p.get32(pb::CUR_ADDR), windows[i].start + 2);
                    assert_eq!(p.get(pb::FRAC), FRAC);
                    assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], loop_history[i]);
                }
            }
            assert_eq!(dsp.ax.native_direct_src2_blocks(), 4);
        }

        let (pcm8, _) = pcm_brstm_fixture(0, &[[[0]; FRAME]], &[[0x08], [0xC0], [0x40], [0xFF]]);
        check::<false>(
            pcm8,
            &[0x80, 0x01, 0xFE, 0x7F],
            [[-32768, 2048], [256, -16384], [-512, 16384], [32512, -256]],
        );
        let (pcm16, _) = pcm_brstm_fixture(
            1,
            &[[[0, 0]; FRAME]],
            &[
                2001i16.to_be_bytes(),
                (-16385i16).to_be_bytes(),
                16385i16.to_be_bytes(),
                (-255i16).to_be_bytes(),
            ],
        );
        let left = [-32767i16, 257, -513, 32511].map(i16::to_be_bytes);
        check::<true>(
            pcm16,
            left.as_flattened(),
            [[-32767, 2001], [257, -16385], [-513, 16385], [32511, -255]],
        );
    }

    #[test]
    fn brstm_pcm_adjacent_window_loops_across_the_join_through_ai() {
        use crate::brstm::AxRingBatch::Pair;
        use crate::brstm::{AxPcmLoopHistory, AxPcmMode, AxPcmPublication, BrstmPcm};

        fn check<const SIXTEEN_BIT: bool, const WIDTH: usize>(
            codec: u32,
            magnitude: i16,
            encode: impl Fn(i16) -> [u8; WIDTH],
        ) {
            const FULL: usize = 16;
            const SAMPLES: usize = FULL + 4;
            const BUFFERS: [u32; 2] = [0x8000_5000, 0xD000_5800];
            const RESET: [i16; 2] = [-271, 311];
            const FRAC: u16 = 0x5913;
            let left: [i16; SAMPLES] = std::array::from_fn(|i| (i as i16 - 9) * 7 * magnitude);
            let right: [i16; SAMPLES] =
                std::array::from_fn(|i| (i as i16 * 3 % 17 - 8) * 9 * magnitude);
            let right_packed = right.map(&encode);
            let (mut file, offsets) = pcm_brstm_fixture(
                codec,
                &[[[0; WIDTH]; FULL], right_packed[..FULL].try_into().unwrap()],
                &right_packed[FULL..],
            );
            let left_packed = left.map(&encode);
            let full = offsets[1] - FULL * WIDTH;
            let tail = offsets[2] - 32;
            file[full..offsets[1]].copy_from_slice(left_packed[..FULL].as_flattened());
            file[tail..tail + 4 * WIDTH].copy_from_slice(left_packed[FULL..].as_flattened());
            file[0x61] = 1;
            file[0x68..0x6c].copy_from_slice(&(FULL as u32 + 1).to_be_bytes());
            let stream = BrstmPcm::<'_, SIXTEEN_BIT>::parse(&file).unwrap();

            let (mut mem, list, left_pb, out) = filter_voice(0);
            let pbs = [left_pb, 0x8000_3000];
            let mut p = read_pb(&mem, left_pb).unwrap();
            p.set32(pb::NEXT, pbs[1]);
            p.set(pb::FRAC, FRAC);
            write_pb(&mut mem, left_pb, &p);
            p.set32(pb::NEXT, 0);
            p.set32(pb::MIXER_CONTROL, 2);
            p.set(pb::MIXER + 4, 0x8000);
            write_pb(&mut mem, pbs[1], &p);
            let histories = [
                AxPcmLoopHistory::Carry,
                AxPcmLoopHistory::Reset {
                    recent: RESET[0],
                    previous: RESET[1],
                },
            ];
            let targets = std::array::from_fn(|i| AxPcmPublication {
                buffer: BUFFERS[i],
                parameter_block: pbs[i],
                mode: AxPcmMode::LoopAtMarker {
                    history: histories[i],
                },
            });

            let copy_len = FULL * WIDTH + 32;
            let alias = (pbs[1] | 0x4000_0000) - (SAMPLES * WIDTH).next_multiple_of(8) as u32;
            let guest_edge = MEM1_SIZE as u32 - (SAMPLES * WIDTH).next_multiple_of(8) as u32;
            for address in BUFFERS {
                mem.ram_mut(address, copy_len + 1).unwrap().fill(0x5A);
            }
            let ranges = [
                (BUFFERS[0], copy_len + 1),
                (BUFFERS[1], copy_len + 1),
                (pbs[0], pb::SIZE),
                (pbs[1], pb::SIZE),
                (alias, copy_len),
                (guest_edge, (SAMPLES * WIDTH).next_multiple_of(8)),
            ];
            let before = ranges.map(|(address, len)| mem.ram(address, len).unwrap().to_vec());
            let mut distant = file.clone();
            distant[0x68..0x6c].copy_from_slice(&2u32.to_be_bytes());
            let distant = BrstmPcm::<'_, SIXTEEN_BIT>::parse(&distant).unwrap();
            let valid = AxBlockSpan::AdjacentPair(1);
            let bad_cases = [
                (
                    &stream,
                    AxBlockSpan::Single(2),
                    targets,
                    BrstmError::InvalidBlock,
                ),
                (
                    &stream,
                    AxBlockSpan::AdjacentPair(0),
                    targets,
                    BrstmError::InvalidBlock,
                ),
                (&distant, valid, targets, BrstmError::InvalidBlock),
                (
                    &stream,
                    valid,
                    [
                        AxPcmPublication {
                            buffer: alias,
                            ..targets[0]
                        },
                        targets[1],
                    ],
                    BrstmError::AliasedRanges,
                ),
                (
                    &stream,
                    valid,
                    [
                        targets[0],
                        AxPcmPublication {
                            buffer: guest_edge,
                            ..targets[1]
                        },
                    ],
                    BrstmError::InvalidGuestRange,
                ),
            ];
            for (candidate, span, outputs, error) in bad_cases {
                assert_eq!(
                    candidate.publish_ax_ring_batch_span(span, 0, 2, &mut mem, Pair(outputs)),
                    Err(error)
                );
                for ((address, len), bytes) in ranges.into_iter().zip(&before) {
                    assert!(
                        mem.ram(address, len) == Some(bytes.as_slice()),
                        "span {address:#x} changed"
                    );
                }
            }

            let Pair(windows) = stream
                .publish_ax_ring_batch_span(valid, 0, 2, &mut mem, Pair(targets))
                .expect("previous full block and terminal block contain the entire loop")
            else {
                panic!("two PCM file loops");
            };
            for i in 0..2 {
                let start = (BUFFERS[i] & 0x1fff_ffff) / WIDTH as u32;
                assert_eq!(
                    windows[i],
                    AxBlock {
                        start,
                        end: start + SAMPLES as u32 - 1,
                        samples: SAMPLES as u32
                    }
                );
                let p = read_pb(&mem, pbs[i]).unwrap();
                assert_eq!(p.get32(pb::CUR_ADDR), start);
                assert_eq!(p.get32(pb::LOOP_ADDR), start + 1);
                assert_eq!(p.get32(pb::END_ADDR), start + SAMPLES as u32 - 1);
                assert_eq!(p.get(pb::LOOPING), 1);
                assert_eq!(p.get(pb::IS_STREAM), u16::from(i == 0));
                let size = FULL * WIDTH;
                let full_at = full + i * size;
                let tail_at = tail + i * 32;
                assert_eq!(
                    mem.ram(BUFFERS[i], size),
                    Some(&file[full_at..full_at + size])
                );
                assert_eq!(
                    mem.ram(BUFFERS[i] + size as u32, 32),
                    Some(&file[tail_at..tail_at + 32])
                );
                assert_eq!(
                    mem.ram(BUFFERS[i] + copy_len as u32, 1),
                    Some([0x5A].as_slice())
                );
            }

            let mut dsp = Dsp::default();
            dsp.ax.set_native_direct_src2(true);
            start_test_dma(&mut dsp, &mut mem, out);
            let expected_history = [
                [[left[SAMPLES - 1], left[SAMPLES - 2]], RESET],
                [[left[1], left[SAMPLES - 1]], [right[1], RESET[0]]],
            ];
            for (block, history) in expected_history.into_iter().enumerate() {
                let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, block as u64);
                for (i, sample) in played.as_chunks::<2>().0.iter().enumerate() {
                    let cursor = block * FRAME + i;
                    let source = if cursor < SAMPLES {
                        cursor
                    } else {
                        1 + (cursor - SAMPLES) % (SAMPLES - 1)
                    };
                    assert_eq!(
                        *sample,
                        [left[source], right[source]],
                        "DMA block {block}, sample {i}"
                    );
                }
                // The first frame ends at a wrap; the second reads one sample past it.
                for i in 0..2 {
                    let p = read_pb(&mem, pbs[i]).unwrap();
                    assert_eq!(p.get(pb::RUNNING), 1);
                    assert_eq!(p.get32(pb::CUR_ADDR), windows[i].start + 1 + block as u32);
                    assert_eq!(p.get(pb::FRAC), FRAC);
                    assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], history[i]);
                }
            }
            assert_eq!(dsp.ax.native_direct_src2_blocks(), 4);
        }

        check::<false, 1>(0, 256, |sample| [(sample / 256) as u8]);
        check::<true, 2>(1, 257, i16::to_be_bytes);
    }

    #[test]
    fn brstm_pcm_long_window_crosses_complete_blocks_and_wraps_through_ai() {
        use crate::brstm::AxRingBatch::Pair;
        use crate::brstm::{AxPcmLoopHistory, AxPcmMode, AxPcmPublication, BrstmPcm};

        fn check<const SIXTEEN_BIT: bool, const WIDTH: usize>(
            codec: u32,
            magnitude: i16,
            encode: impl Fn(i16) -> [u8; WIDTH],
        ) {
            const FULL: usize = 16;
            const SAMPLES: usize = 3 * FULL + 4;
            const MARKER: usize = 8;
            const BUFFERS: [u32; 2] = [0x8000_5000, 0xD000_5800];
            const RESET: [i16; 2] = [-419, 177];
            const FRAC: u16 = 0x553B;
            let left: [i16; SAMPLES] = std::array::from_fn(|i| (i as i16 - 24) * 4 * magnitude);
            let right: [i16; SAMPLES] =
                std::array::from_fn(|i| ((i as i16 * 3) % 17 - 8) * 9 * magnitude);
            let right_bytes = right.map(&encode);
            let (mut file, offsets) = pcm_brstm_fixture(
                codec,
                &[
                    [[0; WIDTH]; FULL],
                    right_bytes[..FULL].try_into().unwrap(),
                    right_bytes[FULL..2 * FULL].try_into().unwrap(),
                    right_bytes[2 * FULL..3 * FULL].try_into().unwrap(),
                ],
                &right_bytes[3 * FULL..],
            );
            let left_bytes = left.map(&encode);
            for (offset, payload) in [
                (offsets[1] - FULL * WIDTH, &left_bytes[..FULL]),
                (offsets[2] - FULL * WIDTH, &left_bytes[FULL..2 * FULL]),
                (offsets[3] - FULL * WIDTH, &left_bytes[2 * FULL..3 * FULL]),
                (offsets[4] - 32, &left_bytes[3 * FULL..]),
            ] {
                let payload = payload.as_flattened();
                file[offset..offset + payload.len()].copy_from_slice(payload);
            }
            file[0x61] = 1;
            file[0x68..0x6c].copy_from_slice(&((FULL + MARKER) as u32).to_be_bytes());
            let stream = BrstmPcm::<'_, SIXTEEN_BIT>::parse(&file).unwrap();

            let (mut mem, list, left_pb, out) = filter_voice(0);
            let pbs = [left_pb, 0x8000_3000];
            let mut p = read_pb(&mem, left_pb).unwrap();
            p.set32(pb::NEXT, pbs[1]);
            p.set(pb::FRAC, FRAC);
            write_pb(&mut mem, left_pb, &p);
            p.set32(pb::NEXT, 0);
            p.set32(pb::MIXER_CONTROL, 2);
            p.set(pb::MIXER + 4, 0x8000);
            write_pb(&mut mem, pbs[1], &p);
            let histories = [
                AxPcmLoopHistory::Carry,
                AxPcmLoopHistory::Reset {
                    recent: RESET[0],
                    previous: RESET[1],
                },
            ];
            let targets = std::array::from_fn(|i| AxPcmPublication {
                buffer: BUFFERS[i],
                parameter_block: pbs[i],
                mode: AxPcmMode::LoopAtMarker {
                    history: histories[i],
                },
            });
            let span = AxBlockSpan::ThroughTerminal(1);
            let length = 3 * FULL * WIDTH + 32;
            let playable = SAMPLES * WIDTH;
            let mapped = playable.next_multiple_of(8);
            let truncated = MEM1_SIZE as u32 - mapped as u32;
            let alias = (pbs[1] | 0x4000_0000) - (FULL * WIDTH) as u32;
            for address in BUFFERS {
                mem.ram_mut(address, length + 1).unwrap().fill(0xD5);
            }
            let ranges = [
                (BUFFERS[0], length + 1),
                (BUFFERS[1], length + 1),
                (pbs[0], pb::SIZE),
                (pbs[1], pb::SIZE),
                (alias, length),
                (truncated, mapped),
            ];
            let before = ranges.map(|(address, len)| mem.ram(address, len).unwrap().to_vec());
            for (candidate, outputs, error) in [
                (
                    AxBlockSpan::AdjacentPair(3),
                    targets,
                    BrstmError::InvalidBlock,
                ),
                (
                    AxBlockSpan::ThroughTerminal(2),
                    targets,
                    BrstmError::InvalidBlock,
                ),
                (
                    span,
                    [
                        targets[0],
                        AxPcmPublication {
                            buffer: truncated,
                            ..targets[1]
                        },
                    ],
                    BrstmError::InvalidGuestRange,
                ),
                (
                    span,
                    [
                        AxPcmPublication {
                            buffer: alias,
                            ..targets[0]
                        },
                        targets[1],
                    ],
                    BrstmError::AliasedRanges,
                ),
            ] {
                assert_eq!(
                    stream.publish_ax_ring_batch_span(candidate, 0, 2, &mut mem, Pair(outputs)),
                    Err(error)
                );
                for ((address, len), original) in ranges.into_iter().zip(&before) {
                    assert!(
                        mem.ram(address, len) == Some(original.as_slice()),
                        "span {address:#x} changed"
                    );
                }
            }

            let Pair(windows) = stream
                .publish_ax_ring_batch_span(span, 0, 2, &mut mem, Pair(targets))
                .expect("the staged full blocks and terminal block contain the entire loop")
            else {
                panic!("two PCM file loops");
            };
            for (i, bytes) in [left_bytes, right_bytes].iter().enumerate() {
                let start = (BUFFERS[i] & 0x1FFF_FFFF) / WIDTH as u32;
                assert_eq!(
                    windows[i],
                    AxBlock {
                        start,
                        end: start + SAMPLES as u32 - 1,
                        samples: SAMPLES as u32
                    }
                );
                let p = read_pb(&mem, pbs[i]).unwrap();
                assert_eq!(p.get32(pb::CUR_ADDR), start);
                assert_eq!(p.get32(pb::LOOP_ADDR), start + MARKER as u32);
                assert_eq!(p.get32(pb::END_ADDR), windows[i].end);
                assert_eq!(p.get(pb::IS_STREAM), u16::from(i == 0));
                assert_eq!(mem.ram(BUFFERS[i], playable), Some(bytes.as_flattened()));
                let padding = [[0x99; 32], [0xc7; 32]];
                assert_eq!(
                    mem.ram(BUFFERS[i] + playable as u32, length - playable),
                    Some(&padding[i][..length - playable])
                );
                assert_eq!(
                    mem.ram(BUFFERS[i] + length as u32, 1),
                    Some([0xD5].as_slice())
                );
            }

            let mut dsp = Dsp::default();
            dsp.ax.set_native_direct_src2(true);
            start_test_dma(&mut dsp, &mut mem, out);
            let expected_history = [
                [[left[SAMPLES - 1], left[SAMPLES - 2]], RESET],
                [[left[15], left[14]], [right[15], right[14]]],
            ];
            for (block, history) in expected_history.into_iter().enumerate() {
                let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, block as u64);
                for (i, sample) in played.as_chunks::<2>().0.iter().enumerate() {
                    let index = block * FRAME + i;
                    let source = if index < SAMPLES {
                        index
                    } else {
                        MARKER + (index - SAMPLES) % (SAMPLES - MARKER)
                    };
                    assert_eq!(
                        *sample,
                        [left[source], right[source]],
                        "DMA block {block}, sample {i}"
                    );
                }
                // The first DMA block ends at the wrap. The second ends eight samples past it.
                for i in 0..2 {
                    let p = read_pb(&mem, pbs[i]).unwrap();
                    assert_eq!(
                        p.get32(pb::CUR_ADDR),
                        windows[i].start + MARKER as u32 + 8 * block as u32
                    );
                    assert_eq!(p.get(pb::RUNNING), 1);
                    assert_eq!(p.get(pb::FRAC), FRAC);
                    assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], history[i]);
                }
            }
            assert_eq!(dsp.ax.native_direct_src2_blocks(), 4);
        }

        check::<false, 1>(0, 256, |sample| [(sample / 256) as u8]);
        check::<true, 2>(1, 257, i16::to_be_bytes);
    }

    #[test]
    fn brstm_pcm_seek_uses_the_file_cursor_and_src_seed_through_ai() {
        use crate::brstm::AxRingBatch::Pair;
        use crate::brstm::{AxPcmLoopHistory, AxPcmMode, AxPcmPublication, AxPcmSeek, BrstmPcm};

        fn check<const SIXTEEN_BIT: bool, const WIDTH: usize>(
            codec: u32,
            magnitude: i16,
            encode: impl Fn(i16) -> [u8; WIDTH],
        ) {
            const FULL: usize = 16;
            const SAMPLES: usize = FULL + 4;
            const BUFFERS: [u32; 2] = [0x8000_5000, 0xD000_5800];
            const SEEDS: [AxPcmSeek; 2] = [
                AxPcmSeek {
                    sample: (2 * FULL - 1) as u32,
                    fraction: 0x2357,
                    history: [120, -300, 400, -500],
                },
                AxPcmSeek {
                    sample: (2 * FULL + 1) as u32,
                    fraction: 0x8000,
                    history: [-1802, 1601, -3000, 7001],
                },
            ];
            let left: [i16; SAMPLES] = std::array::from_fn(|i| (i as i16 - 12) * 7 * magnitude);
            let right: [i16; SAMPLES] =
                std::array::from_fn(|i| ((i as i16 * 3) % 17 - 8) * 11 * magnitude);
            let right_bytes = right.map(&encode);
            let (mut file, offsets) = pcm_brstm_fixture(
                codec,
                &[[[0; WIDTH]; FULL], right_bytes[..FULL].try_into().unwrap()],
                &right_bytes[FULL..],
            );
            let left_bytes = left.map(&encode);
            let full = offsets[1] - FULL * WIDTH;
            let tail = offsets[2] - 32;
            file[full..offsets[1]].copy_from_slice(left_bytes[..FULL].as_flattened());
            file[tail..tail + 4 * WIDTH].copy_from_slice(left_bytes[FULL..].as_flattened());
            file[0x61] = 1;
            file[0x68..0x6c].copy_from_slice(&(FULL as u32 + 2).to_be_bytes());
            let stream = BrstmPcm::<'_, SIXTEEN_BIT>::parse(&file).unwrap();

            let (mut mem, list, left_pb, out) = filter_voice(0);
            let pbs = [left_pb, 0x8000_3000];
            let mut p = read_pb(&mem, left_pb).unwrap();
            p.set32(pb::NEXT, pbs[1]);
            write_pb(&mut mem, left_pb, &p);
            p.set32(pb::NEXT, 0);
            p.set32(pb::MIXER_CONTROL, 2);
            p.set(pb::MIXER + 4, 0x8000);
            p.set(pb::SRC_TYPE, 1);
            p.set32(pb::RATIO, 0x10000);
            write_pb(&mut mem, pbs[1], &p);
            let targets = std::array::from_fn(|i| {
                (
                    AxPcmPublication {
                        buffer: BUFFERS[i],
                        parameter_block: pbs[i],
                        mode: AxPcmMode::LoopAtMarker {
                            history: AxPcmLoopHistory::Carry,
                        },
                    },
                    SEEDS[i],
                )
            });
            let span = AxBlockSpan::ThroughTerminal(1);
            let length = FULL * WIDTH + 32;
            let original_pbs = pbs.map(|pb| read_pb(&mem, pb).unwrap().0);
            for buffer in BUFFERS {
                mem.ram_mut(buffer, length).unwrap().fill(0xD5);
            }
            for invalid in [FULL - 1, FULL + SAMPLES] {
                let mut rejected = targets;
                rejected[1].1.sample = invalid as u32;
                assert_eq!(
                    stream.publish_ax_ring_batch_seek(span, 0, 2, &mut mem, Pair(rejected)),
                    Err(crate::brstm::Error::InvalidBlock)
                );
                for i in 0..2 {
                    assert_eq!(read_pb(&mem, pbs[i]).unwrap().0, original_pbs[i]);
                    assert!(mem
                        .ram(BUFFERS[i], length)
                        .unwrap()
                        .iter()
                        .all(|&b| b == 0xD5));
                }
            }
            let Pair(windows) = stream
                .publish_ax_ring_batch_seek(span, 0, 2, &mut mem, Pair(targets))
                .unwrap()
            else {
                panic!("expected both staged PCM channels");
            };
            for i in 0..2 {
                let p = read_pb(&mem, pbs[i]).unwrap();
                let start = (BUFFERS[i] & 0x1FFF_FFFF) / WIDTH as u32;
                assert_eq!(windows[i].start, start);
                assert_eq!(p.get32(pb::CUR_ADDR), start + [15, 17][i]);
                assert_eq!(p.get32(pb::END_ADDR), start + 19);
                assert_eq!(p.get32(pb::LOOP_ADDR), start + 2);
                assert_eq!(p.get(pb::LOOPING), 1);
                assert_eq!(p.get(pb::IS_STREAM), 1);
                assert_eq!(p.get(pb::SRC_TYPE), [2, 1][i]);
                assert_eq!(
                    p.get(pb::ADPCM_GAIN),
                    if SIXTEEN_BIT { 0x0800 } else { 0x0100 }
                );
                assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [0, 0]);
                assert_eq!(p.get(pb::FRAC), SEEDS[i].fraction);
                assert_eq!(
                    std::array::from_fn(|j| p.get_i(pb::LAST_SAMPLES + 2 * j as u32)),
                    SEEDS[i].history
                );
            }

            let mut dsp = Dsp::default();
            dsp.ax.set_native_direct_src2(true);
            dsp.ax.set_native_fixed_src1(true);
            start_test_dma(&mut dsp, &mut mem, out);
            let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 0);
            let loop_index = |index| {
                if index < SAMPLES {
                    index
                } else {
                    2 + (index - SAMPLES) % (SAMPLES - 2)
                }
            };
            // At unity, SRC1 shifts history once and interpolates the oldest pair.
            let phase_half = |a, b| (i32::from(a) + i32::from(b)).div_euclid(2) as i16;
            let right_history = |i| {
                if i < 3 {
                    SEEDS[1].history[i + 1]
                } else {
                    right[loop_index(17 + i - 3)]
                }
            };
            for (i, sample) in played.as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(
                    *sample,
                    [
                        left[loop_index(15 + i)],
                        phase_half(right_history(i), right_history(i + 1))
                    ],
                    "looped stereo sample {i}"
                );
            }
            for i in 0..2 {
                let p = read_pb(&mem, pbs[i]).unwrap();
                assert_eq!(
                    p.get32(pb::CUR_ADDR),
                    windows[i].start + loop_index([15, 17][i] + FRAME) as u32
                );
                assert_eq!(p.get(pb::FRAC), SEEDS[i].fraction);
                assert_eq!(p.get(pb::RUNNING), 1);
            }

            let stops = [0x6000, 0x6800];
            let one_shots = std::array::from_fn(|i| {
                let (mut publication, mut seek) = targets[i];
                publication.mode = AxPcmMode::OneShot {
                    stop_address: stops[i],
                };
                seek.sample = (FULL + [3, 5][i]) as u32;
                (publication, seek)
            });
            stream
                .publish_ax_ring_batch_seek(AxBlockSpan::Single(1), 0, 2, &mut mem, Pair(one_shots))
                .unwrap();
            let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 1);
            let one_shot_right = |i| {
                if i < 3 {
                    SEEDS[1].history[i + 1]
                } else {
                    right[..FULL].get(5 + i - 3).copied().unwrap_or(0)
                }
            };
            for (i, sample) in played.as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(
                    *sample,
                    [
                        left[..FULL].get(3 + i).copied().unwrap_or(0),
                        phase_half(one_shot_right(i), one_shot_right(i + 1))
                    ],
                    "one-shot stereo sample {i}"
                );
            }
            for i in 0..2 {
                let p = read_pb(&mem, pbs[i]).unwrap();
                assert_eq!(p.get32(pb::CUR_ADDR), stops[i]);
                assert_eq!(p.get(pb::RUNNING), 0);
            }
            assert_eq!(dsp.ax.native_direct_src2_blocks(), 2);
            assert_eq!(dsp.ax.native_fixed_src1_blocks(), 2);
        }

        check::<false, 1>(0, 256, |sample| [(sample / 256) as u8]);
        check::<true, 2>(1, 257, i16::to_be_bytes);
    }

    #[test]
    fn brstm_pcm_ring_batch_keeps_stereo_refill_atomic_through_ai() {
        use crate::brstm::AxRingBatch::{Pair, Single};
        use crate::brstm::{AxPcmMode, AxPcmPublication, BrstmPcm, BrstmPcm16, BrstmPcm8};

        fn check<const SIXTEEN_BIT: bool>(
            stream: BrstmPcm<'_, SIXTEEN_BIT>,
            full: [i16; 2],
            tail: [[i16; 2]; 3],
        ) {
            const FIRST: [u32; 2] = [0x8000_5000, 0xD000_5800];
            const LAST: [u32; 2] = [0xC000_5200, 0x9000_5A00];
            const STOP: [u32; 2] = [0x4ff0, 0x4ff1];
            const FRAC: [u16; 2] = [0x2173, 0x4491];
            let width = if SIXTEEN_BIT { 2 } else { 1 };
            let (mut mem, list, left_pb, out) = filter_voice(0);
            let pbs = [left_pb, 0x8000_3000];
            let mut p = read_pb(&mem, left_pb).unwrap();
            p.set32(pb::NEXT, pbs[1]);
            p.set(pb::FRAC, FRAC[0]);
            write_pb(&mut mem, left_pb, &p);
            p.set32(pb::NEXT, 0);
            p.set(pb::FRAC, FRAC[1]);
            p.set32(pb::MIXER_CONTROL, 2);
            p.set(pb::MIXER + 4, 0x8000);
            write_pb(&mut mem, pbs[1], &p);
            let mut dsp = Dsp::default();
            dsp.ax.set_native_direct_src2(true);
            start_test_dma(&mut dsp, &mut mem, out);

            let start = std::array::from_fn(|i| AxPcmPublication {
                buffer: FIRST[i],
                parameter_block: pbs[i],
                mode: AxPcmMode::BeginStream,
            });
            let Pair(first) = stream
                .publish_ax_ring_batch(0, 0, 2, &mut mem, Pair(start))
                .unwrap()
            else {
                panic!("two live PCM voices");
            };
            let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 0);
            assert_eq!(played.as_chunks::<2>().0, &[full; FRAME]);
            for i in 0..2 {
                let expected_start = (FIRST[i] & 0x1fff_ffff) / width;
                assert_eq!(
                    first[i],
                    AxBlock {
                        start: expected_start,
                        end: expected_start + FRAME as u32 - 1,
                        samples: FRAME as u32
                    }
                );
                let p = read_pb(&mem, pbs[i]).unwrap();
                assert_eq!(p.get32(pb::CUR_ADDR), first[i].start);
                assert_eq!(p.get_i(pb::YN1), full[i]);
            }

            let finish = std::array::from_fn(|i| AxPcmPublication {
                buffer: LAST[i],
                parameter_block: pbs[i],
                mode: AxPcmMode::FinishStream {
                    previous: first[i],
                    stop_address: STOP[i],
                },
            });
            let stale = AxBlock {
                end: first[1].end - 1,
                ..first[1]
            };
            let stale_right = AxPcmPublication {
                mode: AxPcmMode::FinishStream {
                    previous: stale,
                    stop_address: STOP[1],
                },
                ..finish[1]
            };
            // The last eight bytes of the padded left destination alias the right PB.
            let aliased_left = AxPcmPublication {
                buffer: (pbs[1] | 0x4000_0000) - 24,
                ..finish[0]
            };
            let aliased_right_pb = AxPcmPublication {
                parameter_block: pbs[0] | 0x4000_0000,
                mode: AxPcmMode::FinishStream {
                    previous: first[0],
                    stop_address: STOP[1],
                },
                ..finish[1]
            };
            for address in LAST {
                mem.ram_mut(address, 33).unwrap().fill(0x5A);
            }
            let ranges = [
                (pbs[0], pb::SIZE),
                (pbs[1], pb::SIZE),
                (aliased_left.buffer, 32),
            ];
            let before = ranges.map(|(address, size)| mem.ram(address, size).unwrap().to_vec());
            for (targets, error) in [
                ([finish[0], stale_right], BrstmError::InvalidContinuation),
                ([aliased_left, finish[1]], BrstmError::AliasedRanges),
                ([finish[0], aliased_right_pb], BrstmError::AliasedRanges),
            ] {
                assert_eq!(
                    stream.publish_ax_ring_batch(1, 0, 2, &mut mem, Pair(targets)),
                    Err(error)
                );
                for ((address, size), previous) in ranges.into_iter().zip(&before) {
                    assert!(
                        mem.ram(address, size) == Some(previous.as_slice()),
                        "span {address:#x} changed"
                    );
                }
                for address in LAST {
                    assert_eq!(mem.ram(address, 33), Some([0x5A; 33].as_slice()));
                }
            }
            let Pair(last) = stream
                .publish_ax_ring_batch(1, 0, 2, &mut mem, Pair(finish))
                .unwrap()
            else {
                panic!("two terminal PCM voices");
            };
            for i in 0..2 {
                let expected_start = (LAST[i] & 0x1fff_ffff) / width;
                assert_eq!(
                    last[i],
                    AxBlock {
                        start: expected_start,
                        end: expected_start + 2,
                        samples: 3
                    }
                );
                let p = read_pb(&mem, pbs[i]).unwrap();
                assert_eq!(p.get32(pb::CUR_ADDR), last[i].start);
                assert_eq!(p.get32(pb::END_ADDR), last[i].end);
                assert_eq!(p.get(pb::FRAC), FRAC[i]);
                assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [full[i]; 2]);
                let remaining = (32 - 3 * width) as usize;
                assert_eq!(
                    mem.ram(LAST[i] + 3 * width, remaining),
                    Some(&[[0x99; 32], [0xC7; 32]][i][..remaining])
                );
                assert_eq!(mem.ram(LAST[i] + 32, 1), Some([0x5A].as_slice()));
            }
            let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 1);
            assert_eq!(&played.as_chunks::<2>().0[..3], &tail);
            assert!(played[6..].iter().all(|&sample| sample == 0));
            for i in 0..2 {
                let p = read_pb(&mem, pbs[i]).unwrap();
                assert_eq!(p.get(pb::RUNNING), 0);
                assert_eq!(p.get32(pb::CUR_ADDR), STOP[i]);
                assert_eq!(
                    [p.get_i(pb::YN1), p.get_i(pb::YN2)],
                    [tail[2][i], tail[1][i]]
                );
            }
            assert_eq!(dsp.ax.native_direct_src2_blocks(), 4);

            let one_shot = AxPcmPublication {
                mode: AxPcmMode::OneShot {
                    stop_address: STOP[0],
                },
                ..finish[0]
            };
            assert_eq!(
                stream.publish_ax_ring_batch(1, 0, 2, &mut mem, Single(one_shot)),
                Err(BrstmError::InvalidBlock)
            );
            let right_before = mem.ram(pbs[1], pb::SIZE).unwrap().to_vec();
            assert_eq!(
                stream.publish_ax_ring_batch(1, 0, 1, &mut mem, Single(one_shot)),
                Ok(Single(last[0]))
            );
            assert_eq!(mem.ram(pbs[1], pb::SIZE), Some(right_before.as_slice()));
        }

        let (file, _) = pcm_brstm_fixture(0, &[[[0x80]; FRAME]], &[[0x7f], [0x20], [0xff]]);
        check(
            BrstmPcm8::parse(&file).unwrap(),
            [26112, -32768],
            [[-26368, 32512], [-26368, 8192], [-26368, -256]],
        );
        let (file, _) = pcm_brstm_fixture(
            1,
            &[[[0x80, 0x01]; FRAME]],
            &[[0x7f, 0xfe], [0x20, 0x01], [0xff, 0xff]],
        );
        check(
            BrstmPcm16::parse(&file).unwrap(),
            [26214, -32767],
            [[-26215, 32766], [-26215, 8193], [-26215, -1]],
        );
    }

    #[test]
    fn brstm_publishes_later_padded_pair_and_final_singleton_through_ai() {
        use crate::brstm::AxRingBatch::{Pair, Single};

        const HEAD_BASE: usize = 0x48;
        const ADPC: usize = 0x1C0;
        const DATA: usize = 0x200;
        const PAYLOAD: usize = DATA + 0x20;
        const TAIL: usize = PAYLOAD + 4 * 8;
        const PADDED: usize = 32;
        let mut file = vec![0; TAIL + 4 * PADDED];
        file[..8].copy_from_slice(b"RSTM\xFE\xFF\x01\x00");
        let file_size = file.len() as u32;
        for (at, value) in [
            (0x08, file_size),
            (0x0C, 0x0040_0003),
            (0x10, 0x40),
            (0x14, 0x180),
            (0x18, ADPC as u32),
            (0x1C, 0x40),
            (0x20, DATA as u32),
            (0x24, file_size - DATA as u32),
            (0x40, u32::from_be_bytes(*b"HEAD")),
            (0x44, 0x180),
            (0x48, 0x0100_0000),
            (0x4C, 0x18),
            (0x50, 0x0100_0000),
            (0x54, 0x4C),
            (0x58, 0x0100_0000),
            (0x5C, 0x58),
            (0x60, 0x0200_0400), // DSP ADPCM, four file channels.
            (0x64, 32_000 << 16),
            (0x6C, 24), // Fourteen full-block samples and ten final samples.
            (0x70, PAYLOAD as u32),
            (0x74, 2),
            (0x78, 8),
            (0x7C, 14),
            (0x80, 6),
            (0x84, 10),
            (0x88, PADDED as u32),
            (0x8C, 14),
            (0x90, 4),
            (0x94, 0x0100_0000),
            (0x98, 0x0100_0000),
            (0x9C, (0x1A8 - HEAD_BASE) as u32),
            (0xA0, 0x0400_0000),
            (ADPC, u32::from_be_bytes(*b"ADPC")),
            (ADPC + 4, 0x40),
            (DATA, u32::from_be_bytes(*b"DATA")),
            (DATA + 4, file_size - DATA as u32),
            (DATA + 8, 0x18),
        ] {
            file[at..at + 4].copy_from_slice(&value.to_be_bytes());
        }
        file[0x1A8..0x1AD].copy_from_slice(&[4, 0, 1, 2, 3]);
        for (channel, (header, packed, pad, seed)) in [
            (0u8, 0x33, 0xA1, [0i16, 0]),
            (0, 0x44, 0xB2, [0, 0]),
            (0x10, 0x11, 0xC3, [100, 99]),
            (0x21, 0xFF, 0xD4, [-300, -298]),
        ]
        .into_iter()
        .enumerate()
        {
            let entry = 0xA4 + 8 * channel;
            let reference = 0xC8 + 8 * channel;
            let record = 0xE8 + 0x30 * channel;
            for (at, value) in [
                (entry, 0x0100_0000),
                (entry + 4, (reference - HEAD_BASE) as u32),
                (reference, 0x0100_0000),
                (reference + 4, (record - HEAD_BASE) as u32),
            ] {
                file[at..at + 4].copy_from_slice(&value.to_be_bytes());
            }
            // The selected predictor copies the most recent decoded sample.
            let tap = record + 4 * usize::from(header >> 4);
            file[tap..tap + 2].copy_from_slice(&2048i16.to_be_bytes());
            let adpc = ADPC + 8 + 4 * (4 + channel);
            file[adpc..adpc + 4].copy_from_slice(seed.map(i16::to_be_bytes).as_flattened());
            let tail = TAIL + channel * PADDED;
            file[tail..tail + PADDED].fill(pad);
            file[tail] = header;
            file[tail + 1..tail + 6].fill(packed);
        }
        let stream = crate::brstm::Brstm::parse(&file).unwrap();
        let (mut mem, list, pb_addr, out) = filter_voice(0);
        let pbs = [pb_addr, pb_addr + 0x200];
        let buffers = [0x9000_5000, 0xD000_5800];
        let starts = [0x2000_A000, 0x2000_B000];
        let stops = starts.map(|start| start - 16);
        let mut p = read_pb(&mem, pbs[0]).unwrap();
        p.set32(pb::NEXT, pbs[1]);
        write_pb(&mut mem, pbs[0], &p);
        p.set32(pb::NEXT, 0);
        p.set32(pb::MIXER_CONTROL, 2);
        p.set(pb::MIXER + 4, 0x8000);
        write_pb(&mut mem, pbs[1], &p);
        let targets = std::array::from_fn(|i| AxPublication {
            buffer: buffers[i],
            parameter_block: pbs[i],
            state: AxSourceState::Seek {
                sample_in_block: 0,
                fraction: 0,
                history: [0; 4],
            },
            end: AxBlockEnd::Stop { address: stops[i] },
        });
        for address in buffers {
            mem.ram_mut(address, PADDED + 1).unwrap().fill(0x5A);
        }
        let block = AxBlockSpan::Single(1);
        let initial_pbs = pbs.map(|address| mem.ram(address, pb::SIZE).unwrap().to_vec());
        let aliases_padding = AxPublication {
            parameter_block: (buffers[0] | 0x4000_0000) + 8,
            ..targets[1]
        };
        let alias_before = mem
            .ram(aliases_padding.parameter_block, pb::SIZE)
            .unwrap()
            .to_vec();
        assert_eq!(
            stream.publish_ax_ring_batch(
                block,
                2,
                4,
                &mut mem,
                Pair([targets[0], aliases_padding])
            ),
            Err(BrstmError::AliasedRanges)
        );
        assert_eq!(
            stream.publish_ax_ring_batch(block, 2, 3, &mut mem, Pair(targets)),
            Err(BrstmError::InvalidBlock)
        );
        assert_eq!(
            stream.publish_ax_ring_batch(block, 3, 4, &mut mem, Single(targets[1])),
            Err(BrstmError::InvalidBlock)
        );
        assert_eq!(
            mem.ram(aliases_padding.parameter_block, pb::SIZE),
            Some(alias_before.as_slice())
        );
        for i in 0..2 {
            assert_eq!(mem.ram(pbs[i], pb::SIZE), Some(initial_pbs[i].as_slice()));
            assert_eq!(
                mem.ram(buffers[i], PADDED + 1),
                Some([0x5A; PADDED + 1].as_slice())
            );
        }
        let Pair(windows) = stream
            .publish_ax_ring_batch(block, 2, 4, &mut mem, Pair(targets))
            .unwrap()
        else {
            panic!("four active channels end with a pair");
        };
        for (i, window) in windows.into_iter().enumerate() {
            let tail = TAIL + (2 + i) * PADDED;
            assert_eq!(
                mem.ram(buffers[i], PADDED),
                Some(&file[tail..tail + PADDED])
            );
            assert_eq!(
                mem.ram(buffers[i] + PADDED as u32, 1),
                Some([0x5A].as_slice())
            );
            assert_eq!(
                (window.start, window.end, window.samples),
                (starts[i], starts[i] + 11, 10)
            );
            let p = read_pb(&mem, pbs[i]).unwrap();
            assert_eq!(p.get(pb::PRED_SCALE), [0x10, 0x21][i]);
            assert_eq!(
                [p.get_i(pb::YN1), p.get_i(pb::YN2)],
                [[100, 99], [-300, -298]][i]
            );
        }
        let mut dsp = Dsp::default();
        dsp.ax.set_native_direct_src2(true);
        start_test_dma(&mut dsp, &mut mem, out);
        let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 0);
        let expected: [[i16; 2]; FRAME] = std::array::from_fn(|i| {
            let step = i as i16 + 1;
            if i < 10 {
                [100 + step, -300 - 2 * step]
            } else {
                [0, 0]
            }
        });
        assert_eq!(played.as_chunks::<2>().0, &expected);
        for (i, address) in pbs.into_iter().enumerate() {
            let p = read_pb(&mem, address).unwrap();
            assert_eq!(p.get32(pb::CUR_ADDR), stops[i]);
            assert_eq!(p.get(pb::RUNNING), 0);
            assert_eq!(
                [p.get_i(pb::YN1), p.get_i(pb::YN2)],
                [[110, 109], [-320, -318]][i]
            );
        }
        assert_eq!(dsp.ax.native_direct_src2_blocks(), 2);

        // The guest can activate a three-channel prefix of the same file.
        // Its last batch publishes only channel 2, using the full file stride.
        let right_pb = mem.ram(pbs[1], pb::SIZE).unwrap().to_vec();
        let right_ring = mem.ram(buffers[1], PADDED + 1).unwrap().to_vec();
        w16(&mut mem, pbs[0] + pb::RUNNING, 1);
        mem.ram_mut(buffers[0], PADDED + 1).unwrap().fill(0x5A);
        assert_eq!(
            stream.publish_ax_ring_batch(block, 2, 3, &mut mem, Single(targets[0])),
            Ok(Single(windows[0]))
        );
        let tail = TAIL + 2 * PADDED;
        assert_eq!(
            mem.ram(buffers[0], PADDED),
            Some(&file[tail..tail + PADDED])
        );
        assert_eq!(
            mem.ram(buffers[0] + PADDED as u32, 1),
            Some([0x5A].as_slice())
        );
        assert_eq!(mem.ram(buffers[1], PADDED + 1), Some(right_ring.as_slice()));
        let p = read_pb(&mem, pbs[0]).unwrap();
        assert_eq!(p.get32(pb::CUR_ADDR), starts[0] + 2);
        assert_eq!(p.get32(pb::END_ADDR), windows[0].end);
        assert_eq!(p.get(pb::PRED_SCALE), 0x10);
        assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [100, 99]);
        let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, 1);
        assert_eq!(
            played.as_chunks::<2>().0,
            &expected.map(|[left, _]| [left, 0])
        );
        assert_eq!(mem.ram(pbs[1], pb::SIZE), Some(right_pb.as_slice()));
        assert_eq!(dsp.ax.native_direct_src2_blocks(), 3);
    }

    #[test]
    fn brstm_published_blocks_keep_adpcm_history_through_ax_and_ai_dma() {
        let file = authored_adpcm_stream();
        let stream = crate::brstm::Brstm::parse(&file).unwrap();
        let (mut mem, list, pbs, out) = filter_voice(0);
        let buffer = 0x9000_5000;
        let alternate_buffer = buffer + 0x200;
        let mut p = read_pb(&mem, pbs).unwrap();
        p.set(pb::ADPCM_GAIN, 0x1234);
        p.set(pb::SRC_TYPE, 2);
        p.set32(pb::RATIO, 0xFEDC_BA98);
        p.set32(pb::MIXER_CONTROL, 3);
        p.set(pb::MIXER + 4, 0x4000);
        p.set(pb::LPF + 4, 0x1111);
        write_pb(&mut mem, pbs, &p);
        let target = AxPublication {
            buffer,
            parameter_block: pbs,
            state: AxSourceState::Start {
                fraction: 0x1234,
                history: [0, 0, 100, -100],
            },
            end: AxBlockEnd::Refill,
        };
        let first = stream.publish_ax_block(0, 0, &mut mem, target).unwrap();
        assert_eq!(
            (first.start, first.end, first.samples),
            (0x2000_A000, 0x2000_A2FF, 672)
        );
        let p = read_pb(&mem, pbs).unwrap();
        assert_eq!(p.get(pb::ADPCM_GAIN), 0);
        assert_eq!(p.get(pb::LOOP_PRED_SCALE), 0x10);
        let mut dsp = Dsp::default();
        dsp.ax.set_native_linear_adpcm(true);
        start_test_dma(&mut dsp, &mut mem, out);

        // Independently computed from half the recent sample and a quarter of
        // the earlier one, rounded with +0.5 before adding the signed residual.
        // Refills change the residuals and scale, while carrying the previous YN.
        let samples: Vec<i16> = [100, -100, 8, 4, 7, 2, 6, 1, 5, 0]
            .into_iter()
            .chain([4, -1].into_iter().cycle().take(RSTM_FULL_SAMPLES - 8))
            .chain([-3, 0])
            .chain([-5, 0].into_iter().cycle().take(RSTM_FULL_SAMPLES - 2))
            .chain([-4, 0].into_iter().cycle().take(10))
            .chain(std::iter::repeat_n(0, FRAME - 12))
            .collect();
        let stop = first.start - 16;
        let decoder_state = |p: &Pb| {
            [
                pb::PRED_SCALE,
                pb::YN1,
                pb::YN2,
                pb::FRAC,
                pb::LAST_SAMPLES,
                pb::LAST_SAMPLES + 2,
                pb::LAST_SAMPLES + 4,
                pb::LAST_SAMPLES + 6,
            ]
            .map(|offset| p.get(offset))
        };
        let refill = AxPublication {
            buffer: alternate_buffer,
            state: AxSourceState::Continue,
            ..target
        };
        let finish = AxPublication {
            buffer,
            end: AxBlockEnd::Stop { address: stop },
            ..refill
        };
        let frames_per_full_block = RSTM_FULL_SAMPLES / FRAME;
        let (blocks, remainder) = samples.as_chunks::<FRAME>();
        assert!(remainder.is_empty());
        for (block, block_samples) in blocks.iter().enumerate() {
            if block != 0 && block.is_multiple_of(frames_per_full_block) {
                let index = block / frames_per_full_block;
                let old = read_pb(&mem, pbs).unwrap();
                let (next, previous_cursor, yn) = if index == 1 {
                    (refill, 0x2000_A000, [-1, 4])
                } else {
                    (finish, 0x2000_A400, [0, -5])
                };
                assert_eq!(old.get32(pb::CUR_ADDR), previous_cursor);
                assert_eq!([old.get_i(pb::YN1), old.get_i(pb::YN2)], yn);
                let published = stream.publish_ax_block(index, 0, &mut mem, next).unwrap();
                let p = read_pb(&mem, pbs).unwrap();
                assert_eq!(decoder_state(&p), decoder_state(&old));
                assert_eq!(p.get32(pb::CUR_ADDR), published.start);
                assert_eq!(p.get32(pb::END_ADDR), published.end);
                if index == 1 {
                    assert_eq!(p.get(pb::LOOP_PRED_SCALE), 0x11);
                    assert_eq!(p.get32(pb::LOOP_ADDR), published.start);
                }
            }
            let played = play_test_dma_block(&mut dsp, &mut mem, list, 26, block as u64);
            for (i, (frame, &left)) in played
                .as_chunks::<2>()
                .0
                .iter()
                .zip(block_samples)
                .enumerate()
            {
                assert_eq!(*frame, [left, left >> 1], "block {block}, frame {i}");
            }
            assert_eq!(dsp.ax.native_linear_adpcm_blocks(), block as u64 + 1);
            if block == 0 {
                let pb_before = mem.ram(pbs, pb::SIZE).unwrap().to_vec();
                assert_eq!(
                    stream.publish_ax_block(1, 0, &mut mem, refill),
                    Err(BrstmError::InvalidContinuation)
                );
                assert_eq!(mem.ram(pbs, pb::SIZE), Some(pb_before.as_slice()));
                assert_eq!(
                    mem.ram(alternate_buffer, RSTM_FULL_BYTES),
                    Some([0; RSTM_FULL_BYTES].as_slice())
                );
            }
        }
        let p = read_pb(&mem, pbs).unwrap();
        assert_eq!(p.get(pb::RUNNING), 0);
        assert_eq!(p.get32(pb::CUR_ADDR), stop);
        assert_eq!([p.get_i(pb::YN1), p.get_i(pb::YN2)], [0, -4]);
        assert_eq!(p.get(pb::FRAC), 0x1234);
        assert_eq!(p.get(pb::SRC_TYPE), 2);
        assert_eq!(p.get32(pb::RATIO), 0xFEDC_BA98);
        assert_eq!(p.get32(pb::MIXER_CONTROL), 3);
        assert_eq!(p.get(pb::MIXER + 4), 0x4000);
        assert_eq!(p.get(pb::LPF + 4), 0x1111);
        assert_eq!(dsp.ax.voices_ended, 1);
    }
}
