//! BRSTM HEAD track routing and the interleaved DATA block layout.
//! The audio decoder in hw handles sample decoding. This reader exposes
//! the separate player tracks and their channel assignments.

use crate::{brsar::Bytes, Error};

#[derive(Debug, PartialEq, Eq)]
pub struct Track {
    pub volume: u8,
    pub pan: u8,
    pub channels: Vec<u8>,
}

#[derive(Debug)]
pub struct Stream<'a> {
    pub sample_rate: u16,
    pub samples: u32,
    pub loop_start: Option<u32>,
    pub channels: u8,
    pub tracks: Vec<Track>,
    pub blocks: usize,
    pub samples_per_block: u32,
    block_size: usize,
    last_size: usize,
    last_stride: usize,
    payload: &'a [u8],
}

fn bad() -> Error {
    Error("invalid BRSTM track or block layout".into())
}

fn reference(head: Bytes<'_>, at: usize, kind: u32) -> Result<usize, Error> {
    if head.u32(at)? != kind {
        return Err(bad());
    }
    head.at(at + 4)
}

fn tracks(head: Bytes<'_>, at: usize, channels: u8) -> Result<Vec<Track>, Error> {
    let count = usize::from(head.u8(at)?);
    if count == 0 || head.u8(at + 1)? != 1 {
        return Err(bad());
    }
    let mut result = Vec::new();
    for i in 0..count {
        let offset = reference(head, at + 4 + i * 8, 0x0101_0000)?;
        let entry = Bytes(head.slice(offset, 12)?);
        let n = usize::from(entry.u8(8)?);
        if !(1..=2).contains(&n) {
            return Err(bad());
        }
        let ids = entry.slice(9, n)?;
        if ids.iter().any(|&id| id >= channels) {
            return Err(bad());
        }
        result.push(Track {
            volume: entry.u8(0)?,
            pan: entry.u8(1)?,
            channels: ids.to_vec(),
        });
    }
    Ok(result)
}

/// The version 1.0 DSP ADPCM streams on the disc have extended track records.
pub fn parse(data: &[u8]) -> Result<Stream<'_>, Error> {
    let f = Bytes(data);
    if f.slice(0, 8)? != b"RSTM\xfe\xff\x01\x00" || f.at(8)? != data.len() {
        return Err(bad());
    }
    let header = Bytes(f.slice(f.at(16)?, f.at(20)?)?);
    let audio = Bytes(f.slice(f.at(32)?, f.at(36)?)?);
    if header.slice(0, 4)? != b"HEAD"
        || header.at(4)? != header.0.len()
        || audio.slice(0, 4)? != b"DATA"
        || audio.at(4)? != audio.0.len()
    {
        return Err(bad());
    }
    let head = Bytes(&header.0[8..]);
    let info = Bytes(head.slice(reference(head, 0, 0x0100_0000)?, 44)?);
    let channels = info.u8(2)?;
    let sample_rate = info.u16(4)?;
    let samples = info.u32(12)?;
    let loop_start = (info.u8(1)? != 0).then_some(info.u32(8)?);
    if info.u8(0)? != 2
        || sample_rate == 0
        || channels == 0
        || channels != head.u8(reference(head, 16, 0x0100_0000)?)?
        || loop_start.is_some_and(|start| start >= samples)
    {
        return Err(bad());
    }
    let tracks = tracks(head, reference(head, 8, 0x0100_0000)?, channels)?;
    let blocks = info.at(20)?;
    let block_size = info.at(24)?;
    let samples_per_block = info.u32(28)?;
    let last_size = info.at(32)?;
    let last_samples = info.u32(36)?;
    let last_stride = info.at(40)?;
    if blocks == 0
        || block_size == 0
        || last_size == 0
        || last_size > last_stride
        || last_samples == 0
        || last_samples > samples_per_block
        || (blocks - 1) as u64 * u64::from(samples_per_block) + u64::from(last_samples)
            != u64::from(samples)
    {
        return Err(bad());
    }
    let length = (blocks - 1)
        .checked_mul(block_size)
        .and_then(|n| n.checked_add(last_stride))
        .and_then(|n| n.checked_mul(usize::from(channels)))
        .ok_or_else(bad)?;
    let offset = info
        .at(16)?
        .checked_sub(f.at(32)?)
        .filter(|&n| n >= 8)
        .ok_or_else(bad)?;
    let payload = audio.slice(offset, length)?;
    Ok(Stream {
        sample_rate,
        samples,
        loop_start,
        channels,
        tracks,
        blocks,
        samples_per_block,
        block_size,
        last_size,
        last_stride,
        payload,
    })
}

/// Address of one sample in a channel's DSP ADPCM payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub block: usize,
    /// Offset of the eight-byte ADPCM frame within the channel block.
    pub frame_offset: usize,
    /// Sample index within the frame, excluding the predictor byte.
    pub in_frame: u8,
}

impl<'a> Stream<'a> {
    /// Map a sample to a block and frame, repeating only the loop region.
    pub fn position(&self, sample: u64) -> Option<Position> {
        let end = u64::from(self.samples);
        let sample = if sample < end {
            sample
        } else {
            let start = u64::from(self.loop_start?);
            start + (sample - end).checked_rem(end.checked_sub(start)?)?
        } as u32;
        let block = sample.checked_div(self.samples_per_block)? as usize;
        let within = sample % self.samples_per_block;
        let frame_offset = (within / 14 * 8) as usize;
        let in_frame = (within % 14) as u8;
        self.block(block, 0)?
            .get(frame_offset + 1 + usize::from(in_frame / 2))?;
        Some(Position {
            block,
            frame_offset,
            in_frame,
        })
    }

    /// Encoded bytes for one channel of a block, excluding final padding.
    pub fn block(&self, block: usize, channel: u8) -> Option<&'a [u8]> {
        if block >= self.blocks || channel >= self.channels {
            return None;
        }
        let (stride, size) = if block + 1 == self.blocks {
            (self.last_stride, self.last_size)
        } else {
            (self.block_size, self.block_size)
        };
        let start = block
            .checked_mul(usize::from(self.channels))?
            .checked_mul(self.block_size)?
            .checked_add(usize::from(channel).checked_mul(stride)?)?;
        self.payload.get(start..start.checked_add(size)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream() -> Vec<u8> {
        let mut b = vec![0; 256];
        b[..8].copy_from_slice(b"RSTM\xfe\xff\x01\x00");
        for (at, value) in [
            (8, 256u32),
            (16, 64),
            (20, 128),
            (32, 192),
            (36, 64),
            (68, 128),
            (72, 0x01000000),
            (76, 24),
            (80, 0x01000000),
            (84, 76),
            (88, 0x01000000),
            (92, 100),
            (108, 42),
            (112, 208),
            (116, 2),
            (120, 16),
            (124, 28),
            (128, 8),
            (132, 14),
            (136, 8),
            (152, 0x01010000),
            (156, 88),
            (196, 64),
        ] {
            b[at..at + 4].copy_from_slice(&value.to_be_bytes());
        }
        b[64..68].copy_from_slice(b"HEAD");
        b[96..102].copy_from_slice(&[2, 0, 2, 0, 0x7d, 0]);
        b[148..150].copy_from_slice(&[1, 1]);
        b[160..162].copy_from_slice(&[127, 64]);
        b[168..173].copy_from_slice(&[2, 0, 1, 0, 2]);
        b[192..196].copy_from_slice(b"DATA");
        b[248] = 17;
        b
    }

    #[test]
    fn final_partial_block_stops_at_sample_count() {
        let b = stream();
        let s = parse(&b).unwrap();
        assert_eq!(
            s.position(27),
            Some(Position {
                block: 0,
                frame_offset: 8,
                in_frame: 13
            })
        );
        assert_eq!(
            s.position(28),
            Some(Position {
                block: 1,
                frame_offset: 0,
                in_frame: 0
            })
        );
        assert_eq!(s.position(42), None);
        assert_eq!(s.position(u64::MAX), None);
    }

    #[test]
    fn loop_inside_a_frame_wraps_without_replaying_intro() {
        let mut b = stream();
        b[97] = 1;
        b[107] = 17;
        let s = parse(&b).unwrap();
        assert_eq!(s.position(42), s.position(17));
        assert_eq!(s.position(67), s.position(17));
        assert_eq!(s.position(66), s.position(41));
        assert_eq!(s.position(u64::MAX), s.position(17 + (u64::MAX - 42) % 25));
    }

    #[test]
    fn one_sample_loop_repeats_last_sample() {
        let mut b = stream();
        b[97] = 1;
        b[107] = 41;
        let s = parse(&b).unwrap();
        assert_eq!(
            s.position(u64::MAX),
            Some(Position {
                block: 1,
                frame_offset: 0,
                in_frame: 13
            })
        );
    }

    #[test]
    fn loop_start_cannot_name_padding() {
        let mut b = stream();
        b[97] = 1;
        b[107] = 42;
        assert!(parse(&b).is_err());
    }

    #[test]
    fn retail_stream_positions_are_in_channel_payloads() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let mut counts = [0; 3];
        for file in std::fs::read_dir(root.join("Sound/stream")).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|e| e != "brstm") {
                continue;
            }
            let raw = std::fs::read(path).unwrap();
            let s = parse(&raw).unwrap();
            counts[0] += 1;
            let end = u64::from(s.samples);
            for block in 0..s.blocks {
                let last = ((block as u64 + 1) * u64::from(s.samples_per_block)).min(end) - 1;
                let p = s.position(last).unwrap();
                assert_eq!(p.block, block);
                for channel in 0..s.channels {
                    assert!(
                        p.frame_offset + 1 + usize::from(p.in_frame / 2)
                            < s.block(block, channel).unwrap().len()
                    );
                }
                counts[1] += 1;
            }
            if let Some(start) = s.loop_start {
                let start = u64::from(start);
                counts[2] += 1;
                assert_eq!(s.position(end).unwrap(), s.position(start).unwrap());
                assert_eq!(s.position(end + end - start - 1), s.position(end - 1));
            } else {
                assert_eq!(s.position(end), None);
            }
        }
        assert_eq!(counts, [88, 8696, 64]);
    }

    #[test]
    fn channel_routing_and_final_block() {
        let b = stream();
        let s = parse(&b).unwrap();
        assert_eq!(s.tracks[0].channels, [0, 1]);
        assert_eq!(s.tracks[0].volume, 127);
        assert_eq!(s.block(0, 1).unwrap().len(), 16);
        assert_eq!(s.block(1, 1).unwrap()[0], 17);
        assert!(s.block(2, 0).is_none());
        assert!(s.block(0, 2).is_none());
        for at in [76, 84, 92, 108, 112, 116, 120, 136, 156, 168, 170] {
            let mut bad = b.clone();
            bad[at] = 255;
            assert!(parse(&bad).is_err(), "bad byte {at}");
        }
    }

    #[test]
    fn retail_tracks() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let mut totals = [0usize; 4];
        for file in std::fs::read_dir(root.join("Sound/stream")).unwrap() {
            let path = file.unwrap().path();
            if !path.extension().is_some_and(|ext| ext == "brstm") {
                continue;
            }
            let data = std::fs::read(path).unwrap();
            let stream = parse(&data).unwrap();
            let ids: Vec<_> = stream
                .tracks
                .iter()
                .flat_map(|t| t.channels.iter().copied())
                .collect();
            assert_eq!(ids, (0..stream.channels).collect::<Vec<_>>());
            assert!(stream
                .block(stream.blocks - 1, stream.channels - 1)
                .is_some());
            totals[0] += 1;
            totals[1] += stream.tracks.len();
            totals[2] += ids.len();
            totals[3] += stream.blocks;
        }
        assert_eq!(totals, [88, 108, 215, 8696]);
    }
}
