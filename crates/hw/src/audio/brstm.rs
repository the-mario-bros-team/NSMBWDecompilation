//! Checked RSTM 1.0 DSP ADPCM, PCM8, and PCM16 data.
//!
//! The container describes sample rates, channel state and block interleave.
//! Callers can decode native PCM, stage blocks, or publish source fields in AX.

use guest_mem::Mem;

use crate::ax::adpcm::AdpcmDecoder;
use crate::ax::PreparedSourcePb;

const DSP_FRAME_BYTES: usize = 8;
const DSP_FRAME_SAMPLES: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Malformed,
    Unsupported,
    InvalidBlock,
    InvalidGuestRange,
    AliasedRanges,
    InvalidContinuation,
    MissingSeekHistory,
    ShortOutput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdpcmContext {
    pub predictor_scale: u16,
    pub recent: i16,
    pub previous: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdpcmChannel {
    pub coefficients: [i16; 16],
    pub initial: AdpcmContext,
    pub on_loop: AdpcmContext,
}

/// AX source addresses in nibble units for DSP ADPCM, bytes for PCM8, and
/// 16-bit words for PCM16.
/// For ADPCM, the start marks a frame header. The inclusive end excludes padding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxBlock {
    pub start: u32,
    pub end: u32,
    pub samples: u32,
}

/// How the caller wants to initialize the AX source state for a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxSourceState {
    /// Use the file's initial predictor state for block zero. The caller
    /// supplies the SRC seed because it belongs to the playback pipeline.
    Start { fraction: u16, history: [i16; 4] },
    /// Reposition within the first staged block using its ADPC entry. Without
    /// ADPC, block zero can use its initial HEAD history. The caller supplies
    /// the SRC state for the new position.
    Seek {
        sample_in_block: u32,
        fraction: u16,
        history: [i16; 4],
    },
    /// Reposition to a zero-based file sample anywhere in the staged window.
    /// The selected block supplies the decoder seed under the same rules as
    /// `Seek`. The caller supplies the SRC state and the window's end policy.
    SeekInWindow {
        sample: u32,
        fraction: u16,
        history: [i16; 4],
    },
    /// Carry live predictor and SRC state from the consumed preceding block
    /// of this channel. The caller is responsible for their timing and order.
    Continue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxBlockEnd {
    /// Use a streamed AX loop back to this scratch buffer. The caller
    /// must replace the buffer at the block boundary.
    Refill,
    /// Make this a one-shot. AX publishes the supplied nibble address on stop.
    Stop { address: u32 },
    /// Repeat the file's loop using its HEAD context. The staged window
    /// must contain the entire loop, from the marker through the last sample.
    LoopAtMarker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxPublication {
    pub buffer: u32,
    pub parameter_block: u32,
    pub state: AxSourceState,
    pub end: AxBlockEnd,
}

pub(crate) struct AxSourceSeed {
    pub(crate) cursor: u32,
    pub(crate) context: AdpcmContext,
    pub(crate) fraction: u16,
    pub(crate) history: [i16; 4],
}

pub(crate) struct PreparedAxBlock<'a> {
    pub(crate) window: AxBlock,
    first: &'a [u8],
    middle: Option<InterleavedFullBlocks<'a>>,
    following: &'a [u8],
    destination: u32,
}

struct InterleavedFullBlocks<'a> {
    bytes: &'a [u8],
    stride: usize,
    channel_offset: usize,
    block_bytes: usize,
}

impl InterleavedFullBlocks<'_> {
    fn copy_len(&self) -> usize {
        self.bytes.len() / self.stride * self.block_bytes
    }

    fn channel_blocks(&self) -> impl Iterator<Item = &[u8]> {
        let range = self.channel_offset..self.channel_offset + self.block_bytes;
        self.bytes
            .chunks_exact(self.stride)
            .map(move |block| &block[range.clone()])
    }

    fn copy_channel(&self, destination: &mut [u8]) {
        for (dst, source) in destination
            .chunks_exact_mut(self.block_bytes)
            .zip(self.channel_blocks())
        {
            dst.copy_from_slice(source);
        }
    }
}

impl PreparedAxBlock<'_> {
    pub(crate) fn copy_len(&self) -> usize {
        self.first.len()
            + self.following.len()
            + self
                .middle
                .as_ref()
                .map_or(0, InterleavedFullBlocks::copy_len)
    }

    pub(crate) fn initial_predictor(&self) -> u16 {
        u16::from(self.first[0])
    }

    fn write_payload(&self, mem: &mut Mem) {
        let bytes = mem
            .ram_mut(self.destination, self.copy_len())
            .expect("preflighted BRSTM buffer");
        let (full, following) = bytes.split_at_mut(bytes.len() - self.following.len());
        let (first, middle) = full.split_at_mut(self.first.len());
        first.copy_from_slice(self.first);
        if let Some(blocks) = &self.middle {
            blocks.copy_channel(middle);
        }
        following.copy_from_slice(self.following);
    }
}

fn publish_ax_pair(
    mem: &mut Mem,
    (left_data, left_pb): (PreparedAxBlock<'_>, PreparedSourcePb),
    (right_data, right_pb): (PreparedAxBlock<'_>, PreparedSourcePb),
) -> Result<[AxBlock; 2], Error> {
    let span = |addr: u32, size: usize| {
        let start = (addr & 0x1fff_ffff) as usize;
        start..start + size
    };
    let left_spans = [
        span(left_data.destination, left_data.copy_len()),
        span(left_pb.address(), crate::ax::pb::SIZE),
    ];
    let right_spans = [
        span(right_data.destination, right_data.copy_len()),
        span(right_pb.address(), crate::ax::pb::SIZE),
    ];
    for left in &left_spans {
        if right_spans
            .iter()
            .any(|right| left.start < right.end && right.start < left.end)
        {
            return Err(Error::AliasedRanges);
        }
    }
    left_data.write_payload(mem);
    right_data.write_payload(mem);
    left_pb.write(mem);
    right_pb.write(mem);
    Ok([left_data.window, right_data.window])
}

/// File blocks placed into each channel's AX ring window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxBlockSpan {
    /// One zero-based block index.
    Single(usize),
    /// The zero-based first block and its immediate successor.
    AdjacentPair(usize),
    /// A zero-based first block through the terminal block, for file loops.
    ThroughTerminal(usize),
}

/// One E1 loader batch, with a singleton for the final odd channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxRingBatch<T> {
    Single(T),
    Pair([T; 2]),
}

impl<T> AxRingBatch<T> {
    fn map<U>(self, mut map: impl FnMut(T) -> U) -> AxRingBatch<U> {
        match self {
            Self::Single(target) => AxRingBatch::Single(map(target)),
            Self::Pair(targets) => AxRingBatch::Pair(targets.map(map)),
        }
    }
}

#[derive(Clone, Copy)]
enum AxTailCopy {
    Playable,
    Padded,
}

enum SeekHistory<'a> {
    Head,
    Adpc(&'a [[u8; 4]]),
    Unsupported,
}

#[derive(Clone, Copy)]
pub(crate) enum PcmCodec {
    Pcm8 = 0,
    Pcm16 = 1,
}

impl PcmCodec {
    pub(crate) const fn bytes_per_sample(self) -> usize {
        match self {
            Self::Pcm8 => 1,
            Self::Pcm16 => 2,
        }
    }
}

/// The three codecs supported for an RSTM 1.0 data stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrstmCodec {
    Pcm8,
    Pcm16,
    DspAdpcm,
}

impl From<PcmCodec> for BrstmCodec {
    fn from(codec: PcmCodec) -> Self {
        match codec {
            PcmCodec::Pcm8 => Self::Pcm8,
            PcmCodec::Pcm16 => Self::Pcm16,
        }
    }
}

struct StreamLayout<'a> {
    data: &'a [u8],
    data_offset: usize,
    sample_rate: u16,
    sample_count: u32,
    loop_start: Option<u32>,
    channel_count: usize,
    block_count: usize,
    block_bytes: usize,
    block_samples: usize,
    tail_bytes: usize,
    tail_samples: usize,
    tail_stride: usize,
}

struct StreamHeader<'a> {
    layout: StreamLayout<'a>,
    codec: BrstmCodec,
    head: &'a [u8],
    info_at: usize,
    histories: Option<&'a [u8]>,
}

impl<'a> StreamHeader<'a> {
    fn parse(file: &'a [u8], expected: Option<BrstmCodec>) -> Result<Self, Error> {
        let header = span(file, 0, 0x28)?;
        if &header[..4] != b"RSTM" || word(header, 8)? != file.len() {
            return Err(Error::Malformed);
        }
        if &header[4..8] != b"\xFE\xFF\x01\x00" {
            return Err(Error::Unsupported);
        }
        let header_size = usize::from(half(header, 0x0C)?);
        let head_start = word(header, 0x10)?;
        let head = chunk(file, head_start, word(header, 0x14)?, b"HEAD")?;
        let histories_start = word(header, 0x18)?;
        let histories_size = word(header, 0x1C)?;
        let data_start = word(header, 0x20)?;
        let data_chunk = chunk(file, data_start, word(header, 0x24)?, b"DATA")?;
        if !matches!(half(header, 0x0E)?, 2 | 3)
            || header_size < header.len()
            || head_start < header_size
            || head_start + head.len() > data_start
        {
            return Err(Error::Malformed);
        }
        let histories = if histories_start != 0 || histories_size != 0 {
            let histories = chunk(file, histories_start, histories_size, b"ADPC")?;
            if histories_start < head_start + head.len()
                || histories_start + histories.len() > data_start
            {
                return Err(Error::Malformed);
            }
            Some(histories)
        } else {
            None
        };

        // HEAD references are offsets from the first reference, after the chunk header.
        let head = &head[8..];
        let info_at = reference(head, 0)?;
        let info = span(head, info_at, 0x2C)?;
        let channel_count = usize::from(info[2]);
        let codec = match info[0] {
            0 => BrstmCodec::Pcm8,
            1 => BrstmCodec::Pcm16,
            2 => BrstmCodec::DspAdpcm,
            _ => return Err(Error::Unsupported),
        };
        if expected.is_some_and(|expected| expected != codec)
            || info[3] != 0
            || half(info, 6)? != 0
            || !(1..=16).contains(&channel_count)
        {
            return Err(Error::Unsupported);
        }
        let sample_rate = half(info, 4)?;
        let sample_count = word(info, 0x0C)?;
        let loop_start = match info[1] {
            0 => None,
            1 => Some(word(info, 8)?),
            _ => return Err(Error::Malformed),
        };
        let block_count = word(info, 0x14)?;
        let block_bytes = word(info, 0x18)?;
        let block_samples = word(info, 0x1C)?;
        let tail_bytes = word(info, 0x20)?;
        let tail_samples = word(info, 0x24)?;
        let tail_stride = word(info, 0x28)?;
        let full_blocks = block_count.checked_sub(1).ok_or(Error::Malformed)?;
        let samples = full_blocks
            .checked_mul(block_samples)
            .and_then(|samples| samples.checked_add(tail_samples))
            .ok_or(Error::Malformed)?;
        if sample_rate == 0
            || block_samples == 0
            || tail_samples == 0
            || tail_samples > block_samples
            || tail_bytes > tail_stride
            || samples != sample_count
            || loop_start.is_some_and(|start| start >= sample_count)
        {
            return Err(Error::Malformed);
        }
        let valid_sizes = match codec {
            BrstmCodec::Pcm8 => block_samples == block_bytes && tail_samples == tail_bytes,
            BrstmCodec::Pcm16 => {
                block_samples.checked_mul(2) == Some(block_bytes)
                    && tail_samples.checked_mul(2) == Some(tail_bytes)
            }
            BrstmCodec::DspAdpcm => {
                let (tail_frames, partial_samples) = (
                    tail_samples / DSP_FRAME_SAMPLES,
                    tail_samples % DSP_FRAME_SAMPLES,
                );
                let partial_bytes = if partial_samples == 0 {
                    0
                } else {
                    1 + partial_samples.div_ceil(2)
                };
                block_samples.is_multiple_of(DSP_FRAME_SAMPLES)
                    && block_bytes == block_samples / DSP_FRAME_SAMPLES * DSP_FRAME_BYTES
                    && tail_bytes >= tail_frames * DSP_FRAME_BYTES + partial_bytes
                    && tail_bytes <= tail_samples.div_ceil(DSP_FRAME_SAMPLES) * DSP_FRAME_BYTES
            }
        };
        if !valid_sizes {
            return Err(Error::Malformed);
        }
        let payload_at = word(data_chunk, 8)?
            .checked_add(8)
            .ok_or(Error::Malformed)?;
        let data_offset = data_start.checked_add(payload_at).ok_or(Error::Malformed)?;
        if payload_at < 12 || data_offset != word(info, 0x10)? {
            return Err(Error::Malformed);
        }
        let payload_size = full_blocks
            .checked_mul(block_bytes)
            .and_then(|bytes| bytes.checked_add(tail_stride))
            .and_then(|bytes| bytes.checked_mul(channel_count))
            .ok_or(Error::Malformed)?;
        let data = span(data_chunk, payload_at, payload_size)?;
        Ok(Self {
            layout: StreamLayout {
                data,
                data_offset,
                sample_rate,
                sample_count: sample_count as u32,
                loop_start: loop_start.map(|sample| sample as u32),
                channel_count,
                block_count,
                block_bytes,
                block_samples,
                tail_bytes,
                tail_samples,
                tail_stride,
            },
            codec,
            head,
            info_at,
            histories,
        })
    }
}

/// A checked BRSTM view for matching padded reads, independent of AX publication.
pub struct BrstmRing<'a> {
    layout: StreamLayout<'a>,
    codec: BrstmCodec,
}

impl<'a> BrstmRing<'a> {
    pub fn parse(file: &'a [u8]) -> Result<Self, Error> {
        let header = StreamHeader::parse(file, None)?;
        let codec = header.codec;
        let layout = if codec == BrstmCodec::DspAdpcm {
            Brstm::from_header(header)?.layout
        } else {
            header.layout
        };
        Ok(Self { layout, codec })
    }

    pub fn codec(&self) -> BrstmCodec {
        self.codec
    }

    pub fn channel_count(&self) -> usize {
        self.layout.channel_count
    }

    /// File blocks covered by a loop whose start coincides with a block boundary.
    pub fn block_aligned_loop(&self) -> Option<std::ops::RangeInclusive<usize>> {
        let start = usize::try_from(self.layout.loop_start?).ok()?;
        let samples = self.layout.block_samples;
        start
            .is_multiple_of(samples)
            .then(|| start / samples..=self.layout.block_count - 1)
    }

    /// The last file block, when the stream has no loop.
    pub fn nonloop_terminal_block(&self) -> Option<usize> {
        self.layout
            .loop_start
            .is_none()
            .then_some(self.layout.block_count - 1)
    }

    /// The offset names a full file block. The read contains only the selected
    /// channels in file order, including each channel's terminal padding.
    pub fn match_active_ring_batch(
        &self,
        offset: usize,
        width: usize,
        read: &[u8],
        first_channel: usize,
        active_channels: usize,
    ) -> Option<usize> {
        let count = self
            .layout
            .ring_batch_width(first_channel, active_channels)?;
        self.layout
            .match_block_read(self.codec, offset, width, read, first_channel, count)
    }

    /// Inclusive playable range, in AX nibble, byte, or halfword units.
    pub fn ax_block_window(
        &self,
        block: usize,
        channel: usize,
        mem: &Mem,
        dst: u32,
    ) -> Result<AxBlock, Error> {
        let data = self.layout.channel_block(block, channel)?;
        data.ax_window(self.codec, mem, dst, data.bytes)
    }
}

/// A checked view of an RSTM 1.0 file for host PCM decoding.
///
/// The view borrows the file. Decoding uses caller-owned buffers and the
/// file's sample rate, without guest memory or an audio device.
pub struct BrstmAudio<'a> {
    layout: StreamLayout<'a>,
    codec: BrstmCodec,
    adpcm_channels: Vec<AdpcmChannel>,
}

impl<'a> BrstmAudio<'a> {
    pub fn parse(file: &'a [u8]) -> Result<Self, Error> {
        let header = StreamHeader::parse(file, None)?;
        let codec = header.codec;
        let (layout, adpcm_channels) = if codec == BrstmCodec::DspAdpcm {
            let Brstm {
                layout, channels, ..
            } = Brstm::from_header(header)?;
            (layout, channels)
        } else {
            (header.layout, Vec::new())
        };
        Ok(Self {
            layout,
            codec,
            adpcm_channels,
        })
    }

    pub fn codec(&self) -> BrstmCodec {
        self.codec
    }

    pub fn channel_count(&self) -> usize {
        self.layout.channel_count
    }

    pub fn sample_rate(&self) -> u16 {
        self.layout.sample_rate
    }

    pub fn sample_count(&self) -> u32 {
        self.layout.sample_count
    }

    /// The file's loop marker, as a sample index in each channel.
    pub fn loop_start(&self) -> Option<u32> {
        self.layout.loop_start
    }

    /// Decodes one traversal of a channel from its initial sample. DSP ADPCM
    /// starts with HEAD history and retains decoded history across block joins.
    /// Returns the number of samples written, leaving the rest of `output`
    /// intact. An invalid channel, a short buffer or an invalid selected
    /// channel's ADPCM frame leaves all of `output` intact.
    pub fn decode_channel_into(&self, channel: usize, output: &mut [i16]) -> Result<usize, Error> {
        self.decode_from(channel, None, output)
    }

    /// Decodes one repeat from the file's loop marker through its final sample.
    /// DSP ADPCM starts at the marker's data nibble with the HEAD loop
    /// predictor and history. Subsequent frames use their packed headers.
    /// Returns the number of samples written. A missing loop is
    /// [`Error::InvalidBlock`]. All errors leave the destination intact.
    pub fn decode_loop_channel_into(
        &self,
        channel: usize,
        output: &mut [i16],
    ) -> Result<usize, Error> {
        let marker = self.layout.loop_start.ok_or(Error::InvalidBlock)?;
        self.decode_from(channel, Some(marker), output)
    }

    fn decode_from(
        &self,
        channel: usize,
        loop_sample: Option<u32>,
        output: &mut [i16],
    ) -> Result<usize, Error> {
        if channel >= self.layout.channel_count {
            return Err(Error::InvalidBlock);
        }
        let start = loop_sample.unwrap_or(0) as usize;
        let first_block = start / self.layout.block_samples;
        let mut first_sample = start % self.layout.block_samples;
        let count = self.layout.sample_count as usize - start;
        let mut remaining = output.get_mut(..count).ok_or(Error::ShortOutput)?;
        let info = self.adpcm_channels.get(channel);
        if info.is_some() {
            for block in first_block..self.layout.block_count {
                let data = self.layout.channel_block(block, channel)?;
                let start_byte = if block == first_block {
                    first_sample / DSP_FRAME_SAMPLES * DSP_FRAME_BYTES
                } else {
                    0
                };
                if !valid_adpcm_frames(&data.padded[start_byte..data.bytes]) {
                    return Err(Error::InvalidBlock);
                }
            }
        }
        let mut adpcm = info.map(|info| {
            let context = if loop_sample.is_some() {
                info.on_loop
            } else {
                info.initial
            };
            AdpcmDecoder {
                predictor_scale: context.predictor_scale,
                recent: context.recent,
                previous: context.previous,
            }
        });

        for block in first_block..self.layout.block_count {
            let data = self.layout.channel_block(block, channel)?;
            let packed = &data.padded[..data.bytes];
            let (samples, rest) = remaining.split_at_mut(data.samples - first_sample);
            match self.codec {
                BrstmCodec::Pcm8 => {
                    for (sample, &byte) in samples.iter_mut().zip(&packed[first_sample..]) {
                        *sample = i16::from(byte as i8) << 8;
                    }
                }
                BrstmCodec::Pcm16 => {
                    let words = packed.as_chunks::<2>().0;
                    for (sample, &bytes) in samples.iter_mut().zip(&words[first_sample..]) {
                        *sample = i16::from_be_bytes(bytes);
                    }
                }
                BrstmCodec::DspAdpcm => {
                    let info = info.expect("the BRSTM parser checked this channel's DSP state");
                    let decoder = adpcm.as_mut().expect("DSP history is initialized");
                    let from_marker = loop_sample.is_some() && block == first_block;
                    for (index, sample) in (first_sample..).zip(samples) {
                        let read_header = !from_marker || index != first_sample;
                        *sample = decode_adpcm_sample(
                            decoder,
                            &info.coefficients,
                            packed,
                            index,
                            read_header,
                        );
                    }
                }
            }
            remaining = rest;
            first_sample = 0;
        }
        Ok(count)
    }
}

/// A big-endian RSTM 1.0 stream with up to sixteen DSP ADPCM channels.
/// Block lookup borrows the packed data. Sequential playback carries its
/// decoded state in AX from one block to the next.
pub struct Brstm<'a> {
    layout: StreamLayout<'a>,
    seek_history: SeekHistory<'a>,
    channels: Vec<AdpcmChannel>,
}

impl<'a> Brstm<'a> {
    pub fn parse(file: &'a [u8]) -> Result<Self, Error> {
        Self::from_header(StreamHeader::parse(file, Some(BrstmCodec::DspAdpcm))?)
    }

    fn from_header(header: StreamHeader<'a>) -> Result<Self, Error> {
        let StreamHeader {
            layout,
            head,
            info_at,
            histories,
            ..
        } = header;
        let channel_count = layout.channel_count;
        // The supported ADPC layout stores one YN1/YN2 pair per channel
        // per block in block-major order. Other cadences allow sequential playback.
        let seek_history = match (histories, span(head, info_at, 0x34)) {
            (None, _) => SeekHistory::Head,
            (Some(table), Ok(info))
                if word(info, 0x2C)? == layout.block_samples && word(info, 0x30)? == 4 =>
            {
                let size = layout
                    .block_count
                    .checked_mul(channel_count * 4)
                    .ok_or(Error::Malformed)?;
                SeekHistory::Adpc(span(table, 8, size)?.as_chunks::<4>().0)
            }
            _ => SeekHistory::Unsupported,
        };

        let table = reference(head, 0x10)?;
        let table_size = 4 + channel_count * 8;
        if usize::from(span(head, table, table_size)?[0]) != channel_count {
            return Err(Error::Malformed);
        }
        let mut channels = Vec::with_capacity(channel_count);
        for index in 0..channel_count {
            let channel = reference(head, table + 4 + index * 8)?;
            let record = span(head, reference(head, channel)?, 0x2E)?;
            let mut coefficients = [0; 16];
            for (i, coefficient) in coefficients.iter_mut().enumerate() {
                *coefficient = half(record, 2 * i)? as i16;
            }
            if half(record, 0x20)? != 0 || coefficients.as_chunks::<2>().0.contains(&[i16::MIN; 2])
            {
                return Err(Error::Unsupported);
            }
            channels.push(AdpcmChannel {
                coefficients,
                initial: context(record, 0x22)?,
                on_loop: context(record, 0x28)?,
            });
        }
        Ok(Self {
            layout,
            seek_history,
            channels,
        })
    }

    pub fn sample_rate(&self) -> u16 {
        self.layout.sample_rate
    }

    pub fn sample_count(&self) -> u32 {
        self.layout.sample_count
    }

    pub fn loop_start(&self) -> Option<u32> {
        self.layout.loop_start
    }

    pub fn channels(&self) -> &[AdpcmChannel] {
        &self.channels
    }

    pub fn block_count(&self) -> usize {
        self.layout.block_count
    }

    /// The playable AX window of a channel block at a guest destination.
    pub fn ax_block_window(
        &self,
        block: usize,
        channel: usize,
        mem: &Mem,
        dst: u32,
    ) -> Result<AxBlock, Error> {
        Ok(self
            .prepare_ax_block(block, channel, mem, dst, AxTailCopy::Playable)?
            .window)
    }

    /// Matches one file read of both channels at the exact DATA block offset,
    /// including the authored stride of each final channel block.
    pub fn match_stereo_ring_read(
        &self,
        offset: usize,
        width: usize,
        read: &[u8],
    ) -> Option<usize> {
        if self.channels.len() != 2 {
            return None;
        }
        self.match_ring_read(offset, width, read)
    }

    /// Matches a complete block read across all channels, including end padding.
    pub fn match_ring_read(&self, offset: usize, width: usize, read: &[u8]) -> Option<usize> {
        let channels = self.channels.len();
        self.match_block_read(offset, width, read, 0, channels)
    }

    /// Matches one E1 loader batch of up to two channels, including end padding.
    /// The file offset names the whole DATA block before selecting its channels.
    pub fn match_ring_batch(
        &self,
        offset: usize,
        width: usize,
        read: &[u8],
        first_channel: usize,
    ) -> Option<usize> {
        self.match_active_ring_batch(offset, width, read, first_channel, self.channels.len())
    }

    /// Matches a loader batch when the player loads only a prefix of the file's
    /// channels. Block placement still uses the full number of file channels.
    pub fn match_active_ring_batch(
        &self,
        offset: usize,
        width: usize,
        read: &[u8],
        first_channel: usize,
        active_channels: usize,
    ) -> Option<usize> {
        let channels = self
            .layout
            .ring_batch_width(first_channel, active_channels)?;
        self.match_block_read(offset, width, read, first_channel, channels)
    }

    fn match_block_read(
        &self,
        offset: usize,
        width: usize,
        read: &[u8],
        first_channel: usize,
        count: usize,
    ) -> Option<usize> {
        self.layout.match_block_read(
            BrstmCodec::DspAdpcm,
            offset,
            width,
            read,
            first_channel,
            count,
        )
    }

    /// Locates an absolute sample (such as the file's loop marker) as a block
    /// index and a zero-based sample in that block.
    pub fn sample_block(&self, sample: u32) -> Option<(usize, u32)> {
        if sample >= self.layout.sample_count {
            return None;
        }
        let sample = sample as usize;
        Some((
            sample / self.layout.block_samples,
            (sample % self.layout.block_samples) as u32,
        ))
    }

    /// Copies one channel of a block to an eight-byte-aligned, free MEM1 or
    /// MEM2 window. A caller may refill it after AX has consumed its previous
    /// contents. No PB fields are changed by staging.
    pub fn stage_ax_block(
        &self,
        block: usize,
        channel: usize,
        mem: &mut Mem,
        dst: u32,
    ) -> Result<AxBlock, Error> {
        let prepared = self.prepare_ax_block(block, channel, mem, dst, AxTailCopy::Playable)?;
        prepared.write_payload(mem);
        Ok(prepared.window)
    }

    /// Stages two adjacent blocks of one channel as a single AX source window.
    /// The first block ends on a complete DSP frame. AX reads the next header
    /// at the join and carries its live decoder history across it. The window
    /// ends at the last sample, including when the second block is a short tail.
    /// The caller owns the buffer, PB fields and playback timing.
    pub fn stage_ax_block_pair(
        &self,
        first_block: usize,
        channel: usize,
        mem: &mut Mem,
        dst: u32,
    ) -> Result<AxBlock, Error> {
        let last_block = first_block.checked_add(1).ok_or(Error::InvalidBlock)?;
        let prepared = self.prepare_ax_block_window(
            first_block,
            last_block,
            channel,
            mem,
            dst,
            AxTailCopy::Playable,
        )?;
        prepared.write_payload(mem);
        Ok(prepared.window)
    }

    /// Stages a block and publishes its source fields into one AX PB. Errors
    /// leave both RAM spans intact. The caller owns the voice, sets RUNNING,
    /// SRC type/ratio and mixing fields, and keeps AX idle across publication.
    pub fn publish_ax_block(
        &self,
        block: usize,
        channel: usize,
        mem: &mut Mem,
        target: AxPublication,
    ) -> Result<AxBlock, Error> {
        self.publish_ax_single(
            AxBlockSpan::Single(block),
            channel,
            mem,
            target,
            AxTailCopy::Playable,
        )
    }

    fn publish_ax_single(
        &self,
        blocks: AxBlockSpan,
        channel: usize,
        mem: &mut Mem,
        target: AxPublication,
        tail: AxTailCopy,
    ) -> Result<AxBlock, Error> {
        let (prepared, parameter_block) =
            self.prepare_ax_publication(blocks, channel, mem, target, tail)?;
        prepared.write_payload(mem);
        parameter_block.write(mem);
        Ok(prepared.window)
    }

    /// Stages the same block for channels 0 and 1, then publishes both AX PBs.
    /// All four guest spans must be disjoint, including through aliases.
    /// Errors leave the payloads and PBs intact. The caller keeps AX idle
    /// and supplies the playback states and destinations for the two voices.
    pub fn publish_ax_stereo_block(
        &self,
        block: usize,
        mem: &mut Mem,
        targets: [AxPublication; 2],
    ) -> Result<[AxBlock; 2], Error> {
        self.publish_ax_stereo(
            AxBlockSpan::Single(block),
            0,
            mem,
            targets,
            AxTailCopy::Playable,
        )
    }

    /// Publishes two adjacent blocks as one contiguous AX window per channel.
    /// `Seek` is relative to the first block; `SeekInWindow` names a file sample.
    /// During sequential playback, AX reads the second block's first frame
    /// header and carries the first block's live decoder history.
    /// The second block may be a short tail. The same disjoint spans and
    /// caller-owned playback rules as [`Self::publish_ax_stereo_block`] apply.
    pub fn publish_ax_stereo_block_pair(
        &self,
        first_block: usize,
        mem: &mut Mem,
        targets: [AxPublication; 2],
    ) -> Result<[AxBlock; 2], Error> {
        self.publish_ax_stereo(
            AxBlockSpan::AdjacentPair(first_block),
            0,
            mem,
            targets,
            AxTailCopy::Playable,
        )
    }

    /// Publishes a stereo ring window and copies each final file block's full
    /// authored stride, including padding. AX still ends on the last sample.
    /// A pair is contiguous within each channel and uses the state rules of
    /// [`Self::publish_ax_stereo_block_pair`]. `ThroughTerminal` also supports
    /// a longer contiguous window with `LoopAtMarker`. The disjoint-span
    /// checks cover every byte copied. The caller owns playback timing.
    pub fn publish_ax_stereo_ring(
        &self,
        blocks: AxBlockSpan,
        mem: &mut Mem,
        targets: [AxPublication; 2],
    ) -> Result<[AxBlock; 2], Error> {
        self.publish_ax_stereo(blocks, 0, mem, targets, AxTailCopy::Padded)
    }

    /// Publishes one padded batch from the active prefix of the file channels.
    /// Batches start at an even channel. Only the last batch of an odd prefix
    /// has one channel. File offsets still use the full channel count.
    /// `ThroughTerminal` requires the complete file loop in each window.
    /// The caller owns playback state and keeps AX idle across publication.
    /// Payloads and PBs must be disjoint through all guest address aliases.
    pub fn publish_ax_ring_batch(
        &self,
        blocks: AxBlockSpan,
        first_channel: usize,
        active_channels: usize,
        mem: &mut Mem,
        targets: AxRingBatch<AxPublication>,
    ) -> Result<AxRingBatch<AxBlock>, Error> {
        match (
            self.layout.ring_batch_width(first_channel, active_channels),
            targets,
        ) {
            (Some(1), AxRingBatch::Single(target)) => self
                .publish_ax_single(blocks, first_channel, mem, target, AxTailCopy::Padded)
                .map(AxRingBatch::Single),
            (Some(2), AxRingBatch::Pair(targets)) => self
                .publish_ax_stereo(blocks, first_channel, mem, targets, AxTailCopy::Padded)
                .map(AxRingBatch::Pair),
            _ => Err(Error::InvalidBlock),
        }
    }

    fn publish_ax_stereo(
        &self,
        blocks: AxBlockSpan,
        first_channel: usize,
        mem: &mut Mem,
        targets: [AxPublication; 2],
        tail: AxTailCopy,
    ) -> Result<[AxBlock; 2], Error> {
        let [left, right] = targets;
        let left = self.prepare_ax_publication(blocks, first_channel, mem, left, tail)?;
        let right = self.prepare_ax_publication(blocks, first_channel + 1, mem, right, tail)?;
        publish_ax_pair(mem, left, right)
    }

    fn prepare_ax_publication(
        &self,
        blocks: AxBlockSpan,
        channel: usize,
        mem: &Mem,
        target: AxPublication,
        tail: AxTailCopy,
    ) -> Result<(PreparedAxBlock<'_>, PreparedSourcePb), Error> {
        let terminal = self.layout.block_count - 1;
        let (block, last_block) = match blocks {
            AxBlockSpan::Single(block) => (block, block),
            AxBlockSpan::AdjacentPair(block) => {
                (block, block.checked_add(1).ok_or(Error::InvalidBlock)?)
            }
            AxBlockSpan::ThroughTerminal(block)
                if target.end == AxBlockEnd::LoopAtMarker && block <= terminal =>
            {
                (block, terminal)
            }
            AxBlockSpan::ThroughTerminal(_) => return Err(Error::InvalidBlock),
        };
        let prepared =
            self.prepare_ax_block_window(block, last_block, channel, mem, target.buffer, tail)?;
        let end = match target.end {
            AxBlockEnd::Refill => crate::ax::AdpcmEnd::Refill,
            AxBlockEnd::Stop { address } => crate::ax::AdpcmEnd::Stop(address),
            AxBlockEnd::LoopAtMarker => {
                let (marker_block, sample) = self
                    .layout
                    .loop_start
                    .and_then(|sample| self.sample_block(sample))
                    .ok_or(Error::InvalidBlock)?;
                if last_block != terminal || marker_block < block {
                    return Err(Error::InvalidBlock);
                }
                // Full preceding ADPCM blocks end at frame boundaries, so
                // the relative sample maps directly into the joined window.
                let offset = (marker_block - block) * self.layout.block_samples + sample as usize;
                crate::ax::AdpcmEnd::Loop(prepared.window.start + sample_nibble(offset) as u32)
            }
        };
        let channel_info = &self.channels[channel];
        let first_samples = prepared
            .window
            .samples
            .min(self.layout.block_samples as u32);
        let seek_seed =
            |seek_block, sample_in_block: u32, fraction, history| -> Result<AxSourceSeed, Error> {
                let data = self.layout.channel_block(seek_block, channel)?;
                let sample = sample_in_block as usize;
                // Every preceding packed block is composed of full DSP frames.
                let relative = (seek_block - block) * self.layout.block_samples + sample;
                Ok(AxSourceSeed {
                    cursor: prepared.window.start + sample_nibble(relative) as u32,
                    context: self.seek_context(
                        seek_block,
                        channel,
                        &data.padded[..data.bytes],
                        sample,
                    )?,
                    fraction,
                    history,
                })
            };
        let seed = match target.state {
            AxSourceState::Start { fraction, history } if block == 0 => Some(AxSourceSeed {
                cursor: prepared.window.start,
                context: channel_info.initial,
                fraction,
                history,
            }),
            AxSourceState::Seek {
                sample_in_block,
                fraction,
                history,
            } if sample_in_block < first_samples => {
                Some(seek_seed(block, sample_in_block, fraction, history)?)
            }
            AxSourceState::SeekInWindow {
                sample,
                fraction,
                history,
            } => {
                let (seek_block, in_block) = self
                    .sample_block(sample)
                    .filter(|(seek_block, _)| (block..=last_block).contains(seek_block))
                    .ok_or(Error::InvalidBlock)?;
                Some(seek_seed(seek_block, in_block, fraction, history)?)
            }
            AxSourceState::Continue if block != 0 => None,
            _ => return Err(Error::InvalidBlock),
        };
        let parameter_block = crate::ax::prepare_adpcm_pb(
            mem,
            target.parameter_block,
            &prepared,
            channel_info,
            seed,
            end,
        )?;
        Ok((prepared, parameter_block))
    }

    /// The authored history at the start of a block, without a HEAD fallback.
    pub fn adpc_block_history(&self, block: usize, channel: usize) -> Result<(i16, i16), Error> {
        if block >= self.layout.block_count || channel >= self.channels.len() {
            return Err(Error::InvalidBlock);
        }
        let SeekHistory::Adpc(histories) = self.seek_history else {
            return Err(Error::MissingSeekHistory);
        };
        let [a, b, c, d] = histories[block * self.channels.len() + channel];
        Ok((i16::from_be_bytes([a, b]), i16::from_be_bytes([c, d])))
    }

    fn seek_context(
        &self,
        block: usize,
        channel: usize,
        packed: &[u8],
        sample_in_block: usize,
    ) -> Result<AdpcmContext, Error> {
        let channel_info = &self.channels[channel];
        let (recent, previous) = match self.seek_history {
            SeekHistory::Head if block == 0 => {
                (channel_info.initial.recent, channel_info.initial.previous)
            }
            _ => self.adpc_block_history(block, channel)?,
        };
        let mut decoder = AdpcmDecoder {
            predictor_scale: 0,
            recent,
            previous,
        };
        let coefficients = &channel_info.coefficients;
        for sample in 0..sample_in_block {
            decode_adpcm_sample(&mut decoder, coefficients, packed, sample, true);
        }
        let header = packed[sample_in_block / DSP_FRAME_SAMPLES * DSP_FRAME_BYTES];
        Ok(AdpcmContext {
            predictor_scale: u16::from(header),
            recent: decoder.recent,
            previous: decoder.previous,
        })
    }

    fn prepare_ax_block_window(
        &self,
        first_block: usize,
        last_block: usize,
        channel: usize,
        mem: &Mem,
        dst: u32,
        tail: AxTailCopy,
    ) -> Result<PreparedAxBlock<'_>, Error> {
        let first = self.prepare_ax_block(first_block, channel, mem, dst, tail)?;
        if first_block == last_block {
            return Ok(first);
        }
        // Every full block ends on a packed frame boundary. Only the last
        // block can have padding, so the accelerator reads across each join.
        let middle = self
            .layout
            .middle_full_blocks(first_block, last_block, channel);
        let preceding_bytes =
            first.first.len() + middle.as_ref().map_or(0, InterleavedFullBlocks::copy_len);
        let last_dst = dst
            .checked_add(preceding_bytes as u32)
            .ok_or(Error::InvalidGuestRange)?;
        let last = self.prepare_ax_block(last_block, channel, mem, last_dst, tail)?;
        mem.ram(dst, preceding_bytes + last.first.len())
            .ok_or(Error::InvalidGuestRange)?;
        if middle
            .as_ref()
            .is_some_and(|blocks| !blocks.channel_blocks().all(valid_adpcm_frames))
        {
            return Err(Error::InvalidBlock);
        }
        Ok(PreparedAxBlock {
            window: AxBlock {
                start: first.window.start,
                end: last.window.end,
                samples: ((last_block - first_block) * self.layout.block_samples) as u32
                    + last.window.samples,
            },
            middle,
            following: last.first,
            ..first
        })
    }

    fn prepare_ax_block(
        &self,
        block: usize,
        channel: usize,
        mem: &Mem,
        dst: u32,
        tail: AxTailCopy,
    ) -> Result<PreparedAxBlock<'_>, Error> {
        let data = self.layout.channel_block(block, channel)?;
        let packed = &data.padded[..data.bytes];
        let payload = match tail {
            AxTailCopy::Playable => packed,
            AxTailCopy::Padded => data.padded,
        };
        Ok(PreparedAxBlock {
            window: data.ax_window(BrstmCodec::DspAdpcm, mem, dst, payload.len())?,
            first: payload,
            middle: None,
            following: &[],
            destination: dst,
        })
    }
}

/// AX accelerator history behavior at a PCM file loop marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxPcmLoopHistory {
    /// Keep the two latest source samples when the accelerator wraps.
    Carry,
    /// Reload the caller's two accelerator history words at every wrap.
    Reset { recent: i16, previous: i16 },
}

/// How a staged PCM block updates the AX source. Addresses are bytes for
/// PCM8 and 16-bit words for PCM16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxPcmMode {
    /// Initialize the source and stop at `stop_address` after the last sample.
    OneShot { stop_address: u32 },
    /// Initialize a streamed window that wraps to its beginning.
    BeginStream,
    /// Continue the stream with a new window that can be refilled again.
    RefillStream { previous: AxBlock },
    /// Continue the stream, then stop at `stop_address` after the last sample.
    FinishStream {
        previous: AxBlock,
        stop_address: u32,
    },
    /// Initialize a window containing the file's entire loop and ending at
    /// its last sample. AX starts at the window's beginning and wraps to the
    /// authored marker.
    LoopAtMarker { history: AxPcmLoopHistory },
}

pub use AxPcmMode as AxPcm16Mode;

/// Caller-owned AX destination and source update for one PCM channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxPcmPublication {
    pub buffer: u32,
    pub parameter_block: u32,
    pub mode: AxPcmMode,
}

/// First accelerator read and caller-supplied SRC state for a PCM seek.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxPcmSeek {
    /// Zero-based sample in the file channel.
    pub sample: u32,
    /// AX's Q16 fractional phase.
    pub fraction: u16,
    /// AX SRC history from oldest to newest.
    pub history: [i16; 4],
}

/// A signed PCM8 RSTM 1.0 stream. AX reads the staged bytes directly.
pub type BrstmPcm8<'a> = BrstmPcm<'a, false>;

/// A big-endian PCM16 RSTM 1.0 stream. AX reads the staged words directly.
pub type BrstmPcm16<'a> = BrstmPcm<'a, true>;

/// Checked PCM BRSTM data. Use [`BrstmPcm8`] or [`BrstmPcm16`] to select the codec.
pub struct BrstmPcm<'a, const SIXTEEN_BIT: bool> {
    layout: StreamLayout<'a>,
}

impl<'a, const SIXTEEN_BIT: bool> BrstmPcm<'a, SIXTEEN_BIT> {
    const CODEC: PcmCodec = if SIXTEEN_BIT {
        PcmCodec::Pcm16
    } else {
        PcmCodec::Pcm8
    };

    pub fn parse(file: &'a [u8]) -> Result<Self, Error> {
        let StreamHeader { layout, .. } = StreamHeader::parse(file, Some(Self::CODEC.into()))?;
        Ok(Self { layout })
    }

    pub fn sample_rate(&self) -> u16 {
        self.layout.sample_rate
    }

    pub fn sample_count(&self) -> u32 {
        self.layout.sample_count
    }

    pub fn channel_count(&self) -> usize {
        self.layout.channel_count
    }

    pub fn block_count(&self) -> usize {
        self.layout.block_count
    }

    /// Stages one file channel's block as a one-shot in an eight-byte-aligned
    /// guest buffer. The whole padded block is copied. AX stops after the last
    /// playable sample and publishes the caller's stop address in codec units.
    /// The caller keeps AX idle and supplies voice, SRC and mixer state.
    /// Errors leave both guest spans intact.
    pub fn publish_ax_block(
        &self,
        block: usize,
        channel: usize,
        mem: &mut Mem,
        buffer: u32,
        parameter_block: u32,
        stop_address: u32,
    ) -> Result<AxBlock, Error> {
        self.publish_ax_block_with_mode(
            block,
            channel,
            mem,
            buffer,
            parameter_block,
            AxPcmMode::OneShot { stop_address },
        )
    }

    /// Stages the padded file block and publishes its inclusive playable range.
    /// The caller supplies the voice, SRC and mixer state and schedules each
    /// publication while AX is idle. For refill and finish the caller supplies
    /// its consumed window after AX has wrapped to its start. AX's live decoder
    /// and SRC histories are carried into the new window. The caller owns the
    /// voice/channel binding and tracks playback to distinguish the wrap from
    /// the same cursor at initial publication. Errors leave both spans intact.
    /// A file loop requires a loop marker in the staged terminal block.
    pub fn publish_ax_block_with_mode(
        &self,
        block: usize,
        channel: usize,
        mem: &mut Mem,
        buffer: u32,
        parameter_block: u32,
        mode: AxPcmMode,
    ) -> Result<AxBlock, Error> {
        let target = AxPcmPublication {
            buffer,
            parameter_block,
            mode,
        };
        self.publish_ax_single(AxBlockSpan::Single(block), channel, mem, target, None)
    }

    fn publish_ax_single(
        &self,
        blocks: AxBlockSpan,
        channel: usize,
        mem: &mut Mem,
        target: AxPcmPublication,
        seek: Option<AxPcmSeek>,
    ) -> Result<AxBlock, Error> {
        let (block, parameter_block) =
            self.prepare_ax_publication(blocks, channel, mem, target, seek)?;
        block.write_payload(mem);
        parameter_block.write(mem);
        Ok(block.window)
    }

    /// Publishes one padded PCM batch from the active prefix of file channels.
    /// Batches begin at an even channel and only the final batch of an odd
    /// prefix is a singleton. File offsets use the full file channel count.
    /// Every padded destination and AX parameter block is checked before any
    /// writes. The caller owns the voices and schedules publication while AX
    /// is idle, using the same wrap and refill rules as a single channel.
    pub fn publish_ax_ring_batch(
        &self,
        block: usize,
        first_channel: usize,
        active_channels: usize,
        mem: &mut Mem,
        targets: AxRingBatch<AxPcmPublication>,
    ) -> Result<AxRingBatch<AxBlock>, Error> {
        self.publish_ax_ring_batch_span(
            AxBlockSpan::Single(block),
            first_channel,
            active_channels,
            mem,
            targets,
        )
    }

    /// Publishes a padded PCM batch using [`Self::publish_ax_ring_batch`]'s
    /// channel and transaction rules. `AdjacentPair` and `ThroughTerminal`
    /// require `LoopAtMarker` and must include its entire loop. Each channel's
    /// full blocks are copied consecutively, followed by its padded terminal
    /// block. Only playable samples are included in the AX window.
    pub fn publish_ax_ring_batch_span(
        &self,
        blocks: AxBlockSpan,
        first_channel: usize,
        active_channels: usize,
        mem: &mut Mem,
        targets: AxRingBatch<AxPcmPublication>,
    ) -> Result<AxRingBatch<AxBlock>, Error> {
        self.publish_ax_batch(
            blocks,
            first_channel,
            active_channels,
            mem,
            targets.map(|target| (target, None)),
        )
    }

    /// Publishes each PCM channel at the requested file sample within its
    /// staged window. The caller supplies the initial SRC history and phase.
    /// The source starts with the usual PCM decoder state, and the selected
    /// loop or stop address and inclusive end still describe the full window.
    /// Refill and finish require live state and cannot be combined with seek.
    /// The same span, timing and atomicity rules as [`Self::publish_ax_ring_batch_span`] apply.
    pub fn publish_ax_ring_batch_seek(
        &self,
        blocks: AxBlockSpan,
        first_channel: usize,
        active_channels: usize,
        mem: &mut Mem,
        targets: AxRingBatch<(AxPcmPublication, AxPcmSeek)>,
    ) -> Result<AxRingBatch<AxBlock>, Error> {
        self.publish_ax_batch(
            blocks,
            first_channel,
            active_channels,
            mem,
            targets.map(|(target, seek)| (target, Some(seek))),
        )
    }

    fn publish_ax_batch(
        &self,
        blocks: AxBlockSpan,
        first_channel: usize,
        active_channels: usize,
        mem: &mut Mem,
        targets: AxRingBatch<(AxPcmPublication, Option<AxPcmSeek>)>,
    ) -> Result<AxRingBatch<AxBlock>, Error> {
        match (
            self.layout.ring_batch_width(first_channel, active_channels),
            targets,
        ) {
            (Some(1), AxRingBatch::Single((target, seek))) => self
                .publish_ax_single(blocks, first_channel, mem, target, seek)
                .map(AxRingBatch::Single),
            (Some(2), AxRingBatch::Pair([(left, left_seek), (right, right_seek)])) => {
                let left =
                    self.prepare_ax_publication(blocks, first_channel, mem, left, left_seek)?;
                let right =
                    self.prepare_ax_publication(blocks, first_channel + 1, mem, right, right_seek)?;
                publish_ax_pair(mem, left, right).map(AxRingBatch::Pair)
            }
            _ => Err(Error::InvalidBlock),
        }
    }

    fn prepare_ax_publication(
        &self,
        blocks: AxBlockSpan,
        channel: usize,
        mem: &Mem,
        target: AxPcmPublication,
        seek: Option<AxPcmSeek>,
    ) -> Result<(PreparedAxBlock<'_>, PreparedSourcePb), Error> {
        let file_loop = matches!(target.mode, AxPcmMode::LoopAtMarker { .. });
        let terminal = self.layout.block_count - 1;
        let (first, last) = match blocks {
            AxBlockSpan::Single(block) => (block, block),
            AxBlockSpan::AdjacentPair(first)
                if file_loop && first.checked_add(1) == Some(terminal) =>
            {
                (first, terminal)
            }
            AxBlockSpan::ThroughTerminal(first) if file_loop && first <= terminal => {
                (first, terminal)
            }
            _ => return Err(Error::InvalidBlock),
        };
        let data = self.layout.channel_block(first, channel)?;
        let (following, following_samples) = if first == last {
            (&[][..], 0)
        } else {
            let tail = self.layout.channel_block(last, channel)?;
            (tail.padded, tail.samples)
        };
        // Full blocks use the same per-channel file stride. Borrow the middle
        // run as interleaved source bytes and extract its channel during commit.
        let middle_count = (last - first).saturating_sub(1);
        let middle = self.layout.middle_full_blocks(first, last, channel);
        let copy_len = data.padded.len()
            + following.len()
            + middle.as_ref().map_or(0, InterleavedFullBlocks::copy_len);
        let start =
            check_ax_buffer(mem, target.buffer, copy_len)? / Self::CODEC.bytes_per_sample() as u32;
        let samples =
            (data.samples + middle_count * self.layout.block_samples + following_samples) as u32;
        let window = AxBlock {
            start,
            end: start + samples - 1,
            samples,
        };
        let first_sample = (first * self.layout.block_samples) as u32;
        let wrap_address = if file_loop {
            let marker = self
                .layout
                .loop_start
                .filter(|&marker| last == terminal && marker >= first_sample)
                .ok_or(Error::InvalidBlock)?;
            start + (marker - first_sample)
        } else {
            start
        };
        let seek = if let Some(seek) = seek {
            if matches!(
                target.mode,
                AxPcmMode::RefillStream { .. } | AxPcmMode::FinishStream { .. }
            ) {
                return Err(Error::InvalidBlock);
            }
            let offset = seek
                .sample
                .checked_sub(first_sample)
                .filter(|&offset| offset < samples)
                .ok_or(Error::InvalidBlock)?;
            Some((start + offset, seek))
        } else {
            None
        };
        let mut parameter_block = crate::ax::prepare_pcm_pb(
            mem,
            target.parameter_block,
            window,
            copy_len,
            Self::CODEC,
            target.mode,
            wrap_address,
        )?;
        if let Some((cursor, seek)) = seek {
            parameter_block.seed_pcm_seek(cursor, seek.fraction, seek.history);
        }
        let prepared = PreparedAxBlock {
            window,
            first: data.padded,
            middle,
            following,
            destination: target.buffer,
        };
        Ok((prepared, parameter_block))
    }
}

struct ChannelBlock<'a> {
    padded: &'a [u8],
    bytes: usize,
    samples: usize,
}

impl ChannelBlock<'_> {
    fn ax_window(
        &self,
        codec: BrstmCodec,
        mem: &Mem,
        dst: u32,
        span: usize,
    ) -> Result<AxBlock, Error> {
        let address = check_ax_buffer(mem, dst, span)?;
        let last_sample = self.samples - 1;
        let (start, offset) = match codec {
            BrstmCodec::Pcm8 => (address, last_sample),
            BrstmCodec::Pcm16 => (address / 2, last_sample),
            BrstmCodec::DspAdpcm => {
                if !valid_adpcm_frames(&self.padded[..self.bytes]) {
                    return Err(Error::InvalidBlock);
                }
                (address * 2, sample_nibble(last_sample))
            }
        };
        let end = u32::try_from(offset)
            .ok()
            .and_then(|offset| start.checked_add(offset))
            .ok_or(Error::InvalidGuestRange)?;
        Ok(AxBlock {
            start,
            end,
            samples: self.samples as u32,
        })
    }
}

impl<'a> StreamLayout<'a> {
    fn match_block_read(
        &self,
        codec: BrstmCodec,
        offset: usize,
        width: usize,
        read: &[u8],
        first_channel: usize,
        count: usize,
    ) -> Option<usize> {
        let offset = offset.checked_sub(self.data_offset)?;
        let full_stride = self.block_bytes * self.channel_count;
        let block = offset / full_stride;
        if block >= self.block_count || !offset.is_multiple_of(full_stride) {
            return None;
        }
        let (packed, _, stride) = self.block_size(block);
        let start = offset.checked_add(stride * first_channel)?;
        let end = start.checked_add(stride * count)?;
        let block_data = self.data.get(start..end)?;
        (width == stride
            && block_data == read
            && (codec != BrstmCodec::DspAdpcm
                || block_data
                    .chunks_exact(stride)
                    .all(|channel| valid_adpcm_frames(&channel[..packed]))))
        .then_some(block)
    }

    fn middle_full_blocks(
        &self,
        first: usize,
        last: usize,
        channel: usize,
    ) -> Option<InterleavedFullBlocks<'a>> {
        let block_bytes = self.block_bytes;
        (first + 1 < last).then(|| {
            let stride = block_bytes * self.channel_count;
            InterleavedFullBlocks {
                bytes: &self.data[(first + 1) * stride..last * stride],
                stride,
                channel_offset: channel * block_bytes,
                block_bytes,
            }
        })
    }

    fn ring_batch_width(&self, first_channel: usize, active_channels: usize) -> Option<usize> {
        if active_channels > self.channel_count || !first_channel.is_multiple_of(2) {
            return None;
        }
        let remaining = active_channels.checked_sub(first_channel)?;
        (remaining != 0).then_some(remaining.min(2))
    }

    fn block_size(&self, block: usize) -> (usize, usize, usize) {
        if block == self.block_count - 1 {
            (self.tail_bytes, self.tail_samples, self.tail_stride)
        } else {
            (self.block_bytes, self.block_samples, self.block_bytes)
        }
    }

    fn channel_block(&self, block: usize, channel: usize) -> Result<ChannelBlock<'a>, Error> {
        if block >= self.block_count || channel >= self.channel_count {
            return Err(Error::InvalidBlock);
        }
        let (bytes, samples, stride) = self.block_size(block);
        // The parser bounded every full block and padded tail in the DATA span.
        let offset = block * self.block_bytes * self.channel_count + channel * stride;
        Ok(ChannelBlock {
            padded: &self.data[offset..offset + stride],
            bytes,
            samples,
        })
    }
}

fn check_ax_buffer(mem: &Mem, address: u32, len: usize) -> Result<u32, Error> {
    if address & 7 != 0 || !matches!(address >> 29, 0 | 4 | 6) || mem.ram(address, len).is_none() {
        return Err(Error::InvalidGuestRange);
    }
    Ok(address & 0x1FFF_FFFF)
}

fn valid_adpcm_frames(packed: &[u8]) -> bool {
    packed
        .chunks(DSP_FRAME_BYTES)
        .all(|frame| frame[0] & 0x80 == 0)
}

fn sample_nibble(sample: usize) -> usize {
    sample / DSP_FRAME_SAMPLES * (2 * DSP_FRAME_BYTES) + sample % DSP_FRAME_SAMPLES + 2
}

fn decode_adpcm_sample(
    decoder: &mut AdpcmDecoder,
    coefficients: &[i16; 16],
    packed: &[u8],
    sample: usize,
    read_header: bool,
) -> i16 {
    let nibble = sample_nibble(sample);
    if read_header && sample.is_multiple_of(DSP_FRAME_SAMPLES) {
        decoder.predictor_scale = u16::from(packed[nibble / 2 - 1]);
    }
    decoder.decode(coefficients, packed[nibble / 2], nibble & 1 != 0)
}

fn span(bytes: &[u8], offset: usize, size: usize) -> Result<&[u8], Error> {
    let end = offset.checked_add(size).ok_or(Error::Malformed)?;
    bytes.get(offset..end).ok_or(Error::Malformed)
}

fn half(bytes: &[u8], offset: usize) -> Result<u16, Error> {
    Ok(u16::from_be_bytes(
        span(bytes, offset, 2)?.try_into().unwrap(),
    ))
}

fn word(bytes: &[u8], offset: usize) -> Result<usize, Error> {
    Ok(u32::from_be_bytes(span(bytes, offset, 4)?.try_into().unwrap()) as usize)
}

fn chunk<'a>(file: &'a [u8], start: usize, size: usize, tag: &[u8; 4]) -> Result<&'a [u8], Error> {
    let bytes = span(file, start, size)?;
    if !bytes.starts_with(tag) || word(bytes, 4)? != size {
        return Err(Error::Malformed);
    }
    Ok(bytes)
}

fn reference(head: &[u8], offset: usize) -> Result<usize, Error> {
    let entry = span(head, offset, 8)?;
    let target = word(entry, 4)?;
    if entry[0] != 1 || target < 0x18 {
        return Err(Error::Malformed);
    }
    Ok(target)
}

fn context(record: &[u8], offset: usize) -> Result<AdpcmContext, Error> {
    let predictor_scale = half(record, offset)?;
    if predictor_scale > 0x7F {
        return Err(Error::Unsupported);
    }
    Ok(AdpcmContext {
        predictor_scale,
        recent: half(record, offset + 2)? as i16,
        previous: half(record, offset + 4)? as i16,
    })
}

#[cfg(test)]
#[path = "brstm/host_tests.rs"]
mod host_tests;
