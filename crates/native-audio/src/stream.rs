//! BRSTM track decoding and allocation-free playback after construction.

use crate::adpcm::DspAdpcmDecoder;
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct ChannelConfig {
    pub coefficients: [i16; 16],
    pub history_1: i16,
    pub history_2: i16,
    pub loop_predictor_scale: u8,
    pub loop_history_1: i16,
    pub loop_history_2: i16,
}

/// A selected BRSTM track decoded into fixed channel buffers at construction.
/// Playback, loop wrapping, and pitch changes allocate no memory.
#[derive(Clone, Debug)]
pub struct BrstmStreamPlayer {
    sample_rate: u32,
    samples: usize,
    loop_start: Option<usize>,
    loop_blend: usize,
    channel_pcm: Arc<[Vec<i16>]>,
    cursor_q16: u64,
    step_q16: u32,
    volume_q15: u16,
    pan: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamError {
    BadTrack,
    MissingChannelConfig,
    InvalidBlock,
    MalformedChannelConfig,
    InvalidWav,
    InvalidLoop,
}

impl std::fmt::Display for StreamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "audio stream: {self:?}")
    }
}

impl std::error::Error for StreamError {}

impl BrstmStreamPlayer {
    /// Dispatch caller-supplied WAV (track 0) or BRSTM through the same player.
    pub fn decode(file: &[u8], track_index: usize) -> Result<Self, StreamError> {
        if file.starts_with(b"RIFF") {
            if track_index != 0 {
                return Err(StreamError::BadTrack);
            }
            Self::from_wav(file)
        } else {
            Self::from_bytes(file, track_index)
        }
    }

    pub fn from_wav(file: &[u8]) -> Result<Self, StreamError> {
        let (sample_rate, channels) = crate::wav::decode(file)?;
        Ok(Self {
            sample_rate,
            samples: channels[0].len(),
            loop_start: None,
            loop_blend: 0,
            channel_pcm: channels.into(),
            cursor_q16: 0,
            step_q16: 1 << 16,
            volume_q15: 32768,
            pan: 64,
        })
    }

    /// Blend the final frames into the start of a loop. On wrapping, skip
    /// the head frames already played in the blend.
    pub fn set_loop(&mut self, start: Option<usize>, blend: usize) -> Result<(), StreamError> {
        if let Some(start) = start {
            if start >= self.samples || blend > (self.samples - start) / 2 {
                return Err(StreamError::InvalidLoop);
            }
        } else if blend != 0 {
            return Err(StreamError::InvalidLoop);
        }
        self.loop_start = start;
        self.loop_blend = blend;
        Ok(())
    }

    /// Set a blend around the existing loop marker, in source-time
    /// milliseconds. Very short loops use at most half their length.
    pub fn set_loop_crossfade_ms(&mut self, milliseconds: u16) -> usize {
        let requested = u64::from(self.sample_rate) * u64::from(milliseconds) / 1000;
        self.loop_blend = self.loop_start.map_or(0, |start| {
            (requested.min(((self.samples - start) / 2) as u64)) as usize
        });
        self.loop_blend
    }

    pub fn rewind(&mut self) {
        self.cursor_q16 = 0;
    }
    /// Parse native ADPCM coefficient/history records from the BRSTM HEAD
    /// block, then decode a selected track using `game-files` layout checks.
    pub fn from_bytes(file: &[u8], track_index: usize) -> Result<Self, StreamError> {
        let parsed = game_files::brstm::parse(file).map_err(|_| StreamError::InvalidBlock)?;
        let configs = parse_channel_configs(file, parsed.channels as usize)?;
        Self::from_brstm(&parsed, track_index, &configs)
    }

    pub fn from_brstm(
        stream: &game_files::brstm::Stream<'_>,
        track_index: usize,
        configs: &[ChannelConfig],
    ) -> Result<Self, StreamError> {
        let track = stream
            .tracks
            .get(track_index)
            .ok_or(StreamError::BadTrack)?;
        if track.channels.is_empty() {
            return Err(StreamError::BadTrack);
        }
        let samples = stream.samples as usize;
        let mut channel_pcm = Vec::with_capacity(track.channels.len());
        for &channel in &track.channels {
            let config = *configs
                .get(usize::from(channel))
                .ok_or(StreamError::MissingChannelConfig)?;
            let mut pcm = Vec::new();
            pcm.try_reserve_exact(samples)
                .map_err(|_| StreamError::InvalidBlock)?;
            pcm.resize(samples, 0i16);
            let mut decoder =
                DspAdpcmDecoder::new(config.coefficients, config.history_1, config.history_2);
            let per_block = stream.samples_per_block as usize;
            for block in 0..stream.blocks {
                let start = block
                    .checked_mul(per_block)
                    .ok_or(StreamError::InvalidBlock)?;
                let count = per_block.min(samples.saturating_sub(start));
                if count == 0 {
                    break;
                }
                let encoded = stream
                    .block(block, channel)
                    .ok_or(StreamError::InvalidBlock)?;
                if count > (encoded.len() / 8) * 14 {
                    return Err(StreamError::InvalidBlock);
                }
                let wrote = decoder.decode_frames(encoded, &mut pcm[start..start + count]);
                if wrote != count {
                    return Err(StreamError::InvalidBlock);
                }
            }
            channel_pcm.push(pcm);
            if let Some(loop_start) = stream.loop_start {
                let loop_sample = loop_start as usize;
                decoder.set_history(config.loop_history_1, config.loop_history_2);
                let first_block = loop_sample / per_block;
                let mut dst_at = loop_sample;
                for block in first_block..stream.blocks {
                    let block_start = block * per_block;
                    let in_block = if block == first_block {
                        loop_sample - block_start
                    } else {
                        0
                    };
                    let count = per_block.min(samples.saturating_sub(block_start)) - in_block;
                    if count == 0 {
                        continue;
                    }
                    let encoded = stream
                        .block(block, channel)
                        .ok_or(StreamError::InvalidBlock)?;
                    let predictor = (block == first_block).then_some(config.loop_predictor_scale);
                    let wrote = decoder.decode_frames_from(
                        encoded,
                        in_block,
                        predictor,
                        &mut channel_pcm.last_mut().unwrap()[dst_at..dst_at + count],
                    );
                    if wrote != count {
                        return Err(StreamError::InvalidBlock);
                    }
                    dst_at += count;
                }
            }
        }
        Ok(Self {
            sample_rate: u32::from(stream.sample_rate),
            samples,
            loop_start: stream.loop_start.map(|n| n as usize),
            loop_blend: 0,
            channel_pcm: channel_pcm.into(),
            cursor_q16: 0,
            step_q16: 1 << 16,
            volume_q15: (u32::from(track.volume.min(127)) * 32768 / 127) as u16,
            pan: track.pan,
        })
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    pub(crate) fn remaining_frames(&self) -> u64 {
        ((self.samples as u64) << 16)
            .saturating_sub(self.cursor_q16)
            .div_ceil(u64::from(self.step_q16))
    }
    pub fn position(&self) -> usize {
        (self.cursor_q16 >> 16) as usize
    }
    pub fn set_pitch_q16(&mut self, ratio: u32) {
        self.step_q16 = ratio.max(1);
    }
    pub fn set_volume_q15(&mut self, volume: u16) {
        self.volume_q15 = volume.min(32768);
    }
    pub fn set_pan(&mut self, pan: u8) {
        self.pan = pan;
    }
    pub fn channels(&self) -> usize {
        self.channel_pcm.len()
    }

    pub fn next_stereo(&mut self) -> Option<[i16; 2]> {
        if self.samples == 0 {
            return None;
        }
        let loop_start = self.loop_start.unwrap_or(0);
        let end_q16 = (self.samples as u64) << 16;
        if self.cursor_q16 >= end_q16 {
            let after_preview = ((self.loop_start? + self.loop_blend) as u64) << 16;
            let span = end_q16 - after_preview;
            self.cursor_q16 = after_preview + (self.cursor_q16 - end_q16) % span;
        }
        let at = (self.cursor_q16 >> 16) as usize;
        let frac = (self.cursor_q16 & 0xffff) as i64;
        let next = if at + 1 == self.samples {
            if self.loop_blend == 0 {
                self.loop_start.map_or(at, |_| loop_start)
            } else {
                at
            }
        } else {
            at + 1
        };
        let read = |channel: &[i16]| {
            let tail = interpolate(channel[at], channel[next], frac);
            if self.loop_blend == 0 || at < self.samples - self.loop_blend {
                return tail;
            }
            let offset = at - (self.samples - self.loop_blend);
            let head_at = loop_start + offset;
            let head = interpolate(channel[head_at], channel[head_at + 1], frac);
            let weight = ((offset as i64) << 16) + frac;
            let span = (self.loop_blend as i64) << 16;
            ((i64::from(tail) * (span - weight) + i64::from(head) * weight) / span) as i16
        };
        let left = read(&self.channel_pcm[0]);
        let right = self
            .channel_pcm
            .get(1)
            .map_or(left, |channel| read(channel));
        let (left_gain, right_gain) = pan_gains(self.pan);
        let left = scale(left, u32::from(self.volume_q15) * left_gain / 32768);
        let right = scale(right, u32::from(self.volume_q15) * right_gain / 32768);
        self.cursor_q16 = self.cursor_q16.saturating_add(u64::from(self.step_q16));
        Some([left, right])
    }
}

fn parse_channel_configs(file: &[u8], channels: usize) -> Result<Vec<ChannelConfig>, StreamError> {
    let read_u32 = |at: usize| -> Result<u32, StreamError> {
        let end = at
            .checked_add(4)
            .ok_or(StreamError::MalformedChannelConfig)?;
        let b: [u8; 4] = file
            .get(at..end)
            .ok_or(StreamError::MalformedChannelConfig)?
            .try_into()
            .unwrap();
        Ok(u32::from_be_bytes(b))
    };
    let head_at = read_u32(16)? as usize;
    let head_size = read_u32(20)? as usize;
    let head_end = head_at
        .checked_add(head_size)
        .ok_or(StreamError::MalformedChannelConfig)?;
    let head_block = file
        .get(head_at..head_end)
        .ok_or(StreamError::MalformedChannelConfig)?;
    if head_block.get(..4) != Some(b"HEAD") || head_block.len() < 8 {
        return Err(StreamError::MalformedChannelConfig);
    }
    let head = &head_block[8..];
    let reference = |at: usize| -> Result<usize, StreamError> {
        if read_u32(head_at + 8 + at)? != 0x0100_0000 {
            return Err(StreamError::MalformedChannelConfig);
        }
        Ok(read_u32(head_at + 12 + at)? as usize)
    };
    let table = reference(16)?;
    if head.get(table).copied().map(usize::from) != Some(channels) {
        return Err(StreamError::MalformedChannelConfig);
    }
    let mut result = Vec::with_capacity(channels);
    for channel in 0..channels {
        let entry = table
            .checked_add(4 + channel * 8)
            .ok_or(StreamError::MalformedChannelConfig)?;
        if read_u32(head_at + 8 + entry)? != 0x0101_0000 {
            return Err(StreamError::MalformedChannelConfig);
        }
        let info_ref = read_u32(head_at + 12 + entry)? as usize;
        let record = reference(info_ref)?;
        let start = head_at
            .checked_add(8 + record)
            .ok_or(StreamError::MalformedChannelConfig)?;
        let end = start
            .checked_add(0x2e)
            .ok_or(StreamError::MalformedChannelConfig)?;
        let b = file
            .get(start..end)
            .ok_or(StreamError::MalformedChannelConfig)?;
        let half = |at: usize| -> i16 { i16::from_be_bytes([b[at], b[at + 1]]) };
        let mut coefficients = [0; 16];
        for (i, coefficient) in coefficients.iter_mut().enumerate() {
            *coefficient = half(i * 2);
        }
        let predictor = u16::from_be_bytes([b[0x22], b[0x23]]);
        let loop_predictor = u16::from_be_bytes([b[0x28], b[0x29]]);
        if predictor > 0x7f || loop_predictor > 0x7f || half(0x20) != 0 {
            return Err(StreamError::MalformedChannelConfig);
        }
        result.push(ChannelConfig {
            coefficients,
            history_1: half(0x24),
            history_2: half(0x26),
            loop_predictor_scale: loop_predictor as u8,
            loop_history_1: half(0x2a),
            loop_history_2: half(0x2c),
        });
    }
    Ok(result)
}

fn interpolate(a: i16, b: i16, frac: i64) -> i16 {
    (i64::from(a) + (((i64::from(b) - i64::from(a)) * frac) >> 16))
        .clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
}
fn scale(sample: i16, gain_q15: u32) -> i16 {
    (i32::from(sample) * gain_q15.min(32768) as i32 / 32768) as i16
}
fn pan_gains(pan: u8) -> (u32, u32) {
    let p = u32::from(pan).min(127);
    ((127 - p) * 32768 / 127, p * 32768 / 127)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use game_files::brstm;
    pub(crate) fn parsed() -> (Vec<u8>, [ChannelConfig; 2]) {
        let mut b = vec![0; 448];
        b[..8].copy_from_slice(b"RSTM\xfe\xff\x01\x00");
        for (at, v) in [
            (8, 448u32),
            (16, 64),
            (20, 320),
            (32, 384),
            (36, 64),
            (68, 128),
            (72, 0x01000000),
            (76, 24),
            (80, 0x01000000),
            (84, 76),
            (88, 0x01000000),
            (92, 100),
            (108, 42),
            (112, 400),
            (116, 2),
            (120, 16),
            (124, 28),
            (128, 8),
            (132, 14),
            (136, 8),
            (152, 0x01010000),
            (156, 88),
            (388, 64),
        ] {
            b[at..at + 4].copy_from_slice(&v.to_be_bytes());
        }
        b[64..68].copy_from_slice(b"HEAD");
        b[68..72].copy_from_slice(&320u32.to_be_bytes());
        b[96..102].copy_from_slice(&[2, 0, 2, 0, 0x7d, 0]);
        b[148..150].copy_from_slice(&[1, 1]);
        b[160..162].copy_from_slice(&[127, 64]);
        b[168..173].copy_from_slice(&[2, 0, 1, 0, 2]);
        for (entry, target) in [(176usize, 120u32), (184, 200)] {
            b[entry..entry + 4].copy_from_slice(&0x0101_0000u32.to_be_bytes());
            b[entry + 4..entry + 8].copy_from_slice(&target.to_be_bytes());
        }
        for (at, target) in [(192usize, 140u32), (272, 220)] {
            b[at..at + 4].copy_from_slice(&0x0100_0000u32.to_be_bytes());
            b[at + 4..at + 8].copy_from_slice(&target.to_be_bytes());
            let record = 72 + target as usize;
            for coefficient in 0..16 {
                b[record + coefficient * 2..record + coefficient * 2 + 2].copy_from_slice(
                    &(if coefficient % 2 == 0 { 2048i16 } else { 0 }).to_be_bytes(),
                );
            }
        }
        b[384..388].copy_from_slice(b"DATA");
        (
            b,
            [ChannelConfig {
                coefficients: [0; 16],
                history_1: 0,
                history_2: 0,
                loop_predictor_scale: 0,
                loop_history_1: 0,
                loop_history_2: 0,
            }; 2],
        )
    }
    #[test]
    fn constructs_selected_stereo_track() {
        let (b, c) = parsed();
        let s = brstm::parse(&b).unwrap();
        let p = BrstmStreamPlayer::from_brstm(&s, 0, &c).unwrap();
        assert_eq!(p.channels(), 2);
        assert_eq!(p.sample_rate(), 32000);
    }
    #[test]
    fn extracts_head_coefficients_and_decodes_from_file() {
        let (mut b, _) = parsed();
        b[401] = 0x77;
        b[417] = 0x77;
        let mut p = BrstmStreamPlayer::from_bytes(&b, 0).unwrap();
        assert_ne!(p.next_stereo(), Some([0, 0]));
    }
    #[test]
    fn generic_decode_uses_the_same_brstm_coefficients_and_frames() {
        let (mut bytes, _) = parsed();
        bytes[401] = 0x77;
        bytes[417] = 0x23;
        let mut direct = BrstmStreamPlayer::from_bytes(&bytes, 0).unwrap();
        let mut generic = BrstmStreamPlayer::decode(&bytes, 0).unwrap();
        assert_eq!(direct.sample_rate(), generic.sample_rate());
        assert_eq!(
            std::iter::from_fn(|| direct.next_stereo()).collect::<Vec<_>>(),
            std::iter::from_fn(|| generic.next_stereo()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn rejects_malformed_adpcm_channel_reference() {
        let (mut b, _) = parsed();
        b[176] = 0;
        assert_eq!(
            BrstmStreamPlayer::from_bytes(&b, 0).unwrap_err(),
            StreamError::MalformedChannelConfig
        );
    }
    #[test]
    fn rejects_sample_count_larger_than_encoded_frames() {
        let (mut b, _) = parsed();
        b[108..112].copy_from_slice(&56u32.to_be_bytes());
        b[132..136].copy_from_slice(&28u32.to_be_bytes());
        assert_eq!(
            BrstmStreamPlayer::from_bytes(&b, 0).unwrap_err(),
            StreamError::InvalidBlock
        );
    }
    #[test]
    fn invalid_track_is_rejected() {
        let (b, c) = parsed();
        let s = brstm::parse(&b).unwrap();
        assert_eq!(
            BrstmStreamPlayer::from_brstm(&s, 9, &c).unwrap_err(),
            StreamError::BadTrack
        );
    }
    #[test]
    fn missing_coefficients_are_rejected() {
        let (b, _) = parsed();
        let s = brstm::parse(&b).unwrap();
        assert_eq!(
            BrstmStreamPlayer::from_brstm(&s, 0, &[]).unwrap_err(),
            StreamError::MissingChannelConfig
        );
    }
    #[test]
    fn looped_stream_returns_samples_forever() {
        let (mut b, c) = parsed();
        b[97] = 1;
        b[104..108].copy_from_slice(&7u32.to_be_bytes());
        let s = brstm::parse(&b).unwrap();
        let mut p = BrstmStreamPlayer::from_brstm(&s, 0, &c).unwrap();
        for _ in 0..100 {
            assert!(p.next_stereo().is_some());
        }
    }
    #[test]
    fn adpcm_loop_marker_uses_head_loop_history_at_exact_sample() {
        let (mut b, mut configs) = parsed();
        b[97] = 1;
        b[104..108].copy_from_slice(&7u32.to_be_bytes());
        configs[0].coefficients[0] = 2048;
        configs[0].loop_history_1 = 101;
        let s = brstm::parse(&b).unwrap();
        let mut p = BrstmStreamPlayer::from_brstm(&s, 0, &configs).unwrap();
        p.set_pan(0);
        p.set_volume_q15(32768);
        for _ in 0..7 {
            p.next_stereo();
        }
        assert_eq!(p.next_stereo().unwrap()[0], 101);
    }
    #[test]
    fn unlooped_stream_stops_at_sample_count() {
        let (b, c) = parsed();
        let s = brstm::parse(&b).unwrap();
        let mut p = BrstmStreamPlayer::from_brstm(&s, 0, &c).unwrap();
        for _ in 0..42 {
            assert!(p.next_stereo().is_some());
        }
        assert_eq!(p.next_stereo(), None);
    }
    #[test]
    fn pitch_changes_integer_source_step() {
        let (b, c) = parsed();
        let s = brstm::parse(&b).unwrap();
        let mut p = BrstmStreamPlayer::from_brstm(&s, 0, &c).unwrap();
        p.set_pitch_q16(2 << 16);
        p.next_stereo();
        assert_eq!(p.position(), 2);
    }
    #[test]
    fn track_controls_can_be_overridden() {
        let (b, c) = parsed();
        let s = brstm::parse(&b).unwrap();
        let mut p = BrstmStreamPlayer::from_brstm(&s, 0, &c).unwrap();
        p.set_pan(0);
        p.set_volume_q15(0);
        assert_eq!(p.next_stereo(), Some([0, 0]));
    }
    #[test]
    #[ignore = "requires an extracted NSMBW disc in NSMBW_EXTRACT"]
    fn retail_brstm_can_be_parsed_and_decoded() {
        let root = std::path::PathBuf::from(std::env::var_os("NSMBW_EXTRACT").unwrap());
        let folder = [
            root.join("DATA/files/Sound/stream"),
            root.join("files/Sound/stream"),
            root.join("Sound/stream"),
        ]
        .into_iter()
        .find(|p| p.is_dir())
        .unwrap();
        let path = std::fs::read_dir(folder)
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|e| e == "brstm"))
            .unwrap();
        let data = std::fs::read(path).unwrap();
        let stream = BrstmStreamPlayer::from_bytes(&data, 0).unwrap();
        assert!(stream.sample_rate() > 0);
    }
}
