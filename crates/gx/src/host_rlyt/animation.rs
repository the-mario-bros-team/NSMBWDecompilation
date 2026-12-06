//! Pane motion from a big-endian version 8 RLAN resource.

use super::{float_at, u16_at, u32_at, Error, Pane};
use crate::u8_archive;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const PANE_NAME_BYTES: usize = 16;
type PaneName = [u8; PANE_NAME_BYTES];

/// A single `pai1` clip with pane X/Y translation and visibility tracks.
/// Sampling uses the caller's absolute frame and clamps each track at its
/// endpoints. It does not advance a playhead or wrap a looping clip.
pub struct PictureAnimation {
    frame_count: u16,
    panes: BTreeMap<PaneName, PaneTracks>,
}

/// A clip and its absolute frame for a single full-tree submission.
#[derive(Clone, Copy)]
pub struct AnimationFrame<'a> {
    pub animation: &'a PictureAnimation,
    pub frame: f32,
}

struct Key<T> {
    frame: f32,
    value: T,
}

#[derive(Default)]
struct PaneTracks {
    translation: [Option<Vec<Key<[f32; 2]>>>; 2],
    visibility: Option<Vec<Key<u16>>>,
}

#[derive(Default)]
pub(super) struct PaneSample {
    pub translation: [Option<f32>; 2],
    pub visible: Option<bool>,
}

/// The SDK compares the first 16 bytes as a bounded C string for panes.
pub(super) fn pane_name(bytes: &[u8]) -> PaneName {
    let mut name = [0; PANE_NAME_BYTES];
    let bytes = &bytes[..PANE_NAME_BYTES];
    let end = bytes
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(bytes.len());
    name[..end].copy_from_slice(&bytes[..end]);
    name
}

impl PictureAnimation {
    /// Reads an exact U8 member. The archive and the loaded layout may be
    /// released independently of the parsed clip.
    pub fn from_u8(archive: &u8_archive::Archive<'_>, path: &[u8]) -> Result<Self, Error> {
        let bytes = archive
            .file(path)
            .map_err(Error::Archive)?
            .ok_or(Error::MissingArchiveAnimation)?;
        Self::parse(bytes)
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < 36
            || &bytes[..8] != b"RLAN\xfe\xff\0\x08"
            || u32_at(bytes, 8) as usize != bytes.len()
            || u16_at(bytes, 12) != 16
        {
            return Err(Error::InvalidAnimationHeader);
        }
        const BLOCK: usize = 16;
        let block = &bytes[BLOCK..];
        if u16_at(bytes, 14) != 1 || &block[..4] != b"pai1" || u16_at(block, 12) != 0 {
            return Err(Error::UnsupportedAnimation { offset: BLOCK });
        }
        if u32_at(block, 4) as usize != block.len() || block[10] > 1 {
            return Err(Error::MalformedAnimation { offset: BLOCK });
        }
        let frame_count = u16_at(block, 8);
        let table = u32_at(block, 16) as usize;
        let count = usize::from(u16_at(block, 14));
        let mut panes = BTreeMap::new();
        for (at, content) in records(block, BLOCK, 20, table, count)? {
            if content.len() < 24 {
                return Err(Error::MalformedAnimation { offset: at });
            }
            if content[21] != 0 {
                return Err(Error::UnsupportedAnimation { offset: at });
            }
            let name = pane_name(content);
            if name[0] == 0 {
                return Err(Error::MalformedAnimation { offset: at });
            }
            let tracks = PaneTracks::parse(content, at)?;
            if panes.insert(name, tracks).is_some() {
                return Err(Error::AmbiguousAnimationPane(name));
            }
        }
        Ok(Self { frame_count, panes })
    }

    pub fn frame_count(&self) -> u16 {
        self.frame_count
    }

    pub(super) fn sample(&self, frame: f32, panes: &[Pane]) -> Result<Vec<PaneSample>, Error> {
        if !frame.is_finite() {
            return Err(Error::InvalidAnimationFrame);
        }
        let mut bound = BTreeSet::new();
        let mut samples = Vec::with_capacity(panes.len());
        for pane in panes {
            let mut sample = PaneSample::default();
            if let Some(tracks) = self.panes.get(&pane.name) {
                if !bound.insert(pane.name) {
                    return Err(Error::AmbiguousAnimationPane(pane.name));
                }
                for (output, track) in sample.translation.iter_mut().zip(&tracks.translation) {
                    if let Some(keys) = track {
                        let value = hermite(keys, frame);
                        if !value.is_finite() {
                            return Err(Error::InvalidAnimationFrame);
                        }
                        *output = Some(value);
                    }
                }
                sample.visible = tracks.visibility.as_ref().map(|keys| step(keys, frame));
            }
            samples.push(sample);
        }
        if bound.len() != self.panes.len() {
            let name = *self
                .panes
                .keys()
                .find(|name| !bound.contains(*name))
                .unwrap();
            return Err(Error::MissingAnimationPane(name));
        }
        Ok(samples)
    }
}

impl PaneTracks {
    fn parse(bytes: &[u8], base: usize) -> Result<Self, Error> {
        let mut tracks = Self::default();
        for (at, info) in records(bytes, base, 24, 24, usize::from(bytes[20]))? {
            if info.len() < 8 {
                return Err(Error::MalformedAnimation { offset: at });
            }
            let kind = &info[..4];
            for (at, target) in records(info, at, 8, 8, usize::from(info[4]))? {
                if target.len() < 12 {
                    return Err(Error::MalformedAnimation { offset: at });
                }
                match (kind, target[1], target[2]) {
                    (b"RLPA", axis @ 0..=1, 2)
                        if tracks.translation[usize::from(axis)].is_none() =>
                    {
                        tracks.translation[usize::from(axis)] =
                            Some(keys::<12, _>(target, at, |key| {
                                let value = [float_at(key, 4), float_at(key, 8)];
                                value.into_iter().all(f32::is_finite).then_some(value)
                            })?);
                    }
                    (b"RLVI", 0, 1) if tracks.visibility.is_none() => {
                        tracks.visibility =
                            Some(keys::<8, _>(target, at, |key| Some(u16_at(key, 4)))?);
                    }
                    _ => return Err(Error::UnsupportedAnimation { offset: at }),
                }
            }
        }
        Ok(tracks)
    }
}

// Child offsets are relative to their containing record. Sorting offsets
// lets each child borrow only its own range, regardless of table order.
fn records(
    bytes: &[u8],
    base: usize,
    header: usize,
    table: usize,
    count: usize,
) -> Result<Vec<(usize, &[u8])>, Error> {
    let malformed = Error::MalformedAnimation { offset: base };
    if count == 0 || table < header || !table.is_multiple_of(4) {
        return Err(malformed);
    }
    let end = table.checked_add(4 * count).ok_or(malformed)?;
    let mut offsets: Vec<_> = bytes
        .get(table..end)
        .ok_or(malformed)?
        .as_chunks::<4>()
        .0
        .iter()
        .map(|offset| u32_at(offset, 0) as usize)
        .collect();
    offsets.sort_unstable();
    offsets.push(bytes.len());
    offsets
        .windows(2)
        .map(|bounds| {
            let (start, stop) = (bounds[0], bounds[1]);
            if start < end || start >= stop || !start.is_multiple_of(4) {
                return Err(malformed);
            }
            let child = bytes.get(start..stop).ok_or(malformed)?;
            Ok((base + start, child))
        })
        .collect()
}

fn keys<const N: usize, T>(
    target: &[u8],
    at: usize,
    value: impl Fn(&[u8]) -> Option<T>,
) -> Result<Vec<Key<T>>, Error> {
    let malformed = Error::MalformedAnimation { offset: at };
    let count = usize::from(u16_at(target, 4));
    let offset = u32_at(target, 8) as usize;
    if count == 0 || offset < 12 || !offset.is_multiple_of(4) {
        return Err(malformed);
    }
    let end = offset.checked_add(N * count).ok_or(malformed)?;
    let raw = target.get(offset..end).ok_or(malformed)?;
    let mut previous = f32::NEG_INFINITY;
    let mut keys = Vec::with_capacity(count);
    for key in raw.as_chunks::<N>().0 {
        let frame = float_at(key, 0);
        if !frame.is_finite() || frame <= previous {
            return Err(malformed);
        }
        keys.push(Key {
            frame,
            value: value(key).ok_or(malformed)?,
        });
        previous = frame;
    }
    Ok(keys)
}

fn hermite(keys: &[Key<[f32; 2]>], frame: f32) -> f32 {
    let last = keys.len() - 1;
    if frame <= keys[0].frame {
        return keys[0].value[0];
    }
    if frame >= keys[last].frame {
        return keys[last].value[0];
    }
    let upper = keys.partition_point(|key| key.frame < frame);
    let (left, right) = (&keys[upper - 1], &keys[upper]);
    let [v0, s0] = left.value;
    let [v1, s1] = right.value;
    if near_key(frame, right.frame) {
        return v1;
    }
    let delta = frame - left.frame;
    let reciprocal = 1.0 / (right.frame - left.frame);
    let square_over_span = delta * delta * reciprocal;
    let t2 = square_over_span * reciprocal;
    let cube_over_span_squared = delta * t2;
    let t3 = cube_over_span_squared * reciprocal;
    v0 * (2.0 * t3 - 3.0 * t2 + 1.0)
        + v1 * (-2.0 * t3 + 3.0 * t2)
        + s0 * (delta + (cube_over_span_squared - 2.0 * square_over_span))
        + s1 * (cube_over_span_squared - square_over_span)
}

fn step(keys: &[Key<u16>], frame: f32) -> bool {
    let last = keys.len() - 1;
    if frame <= keys[0].frame {
        return keys[0].value != 0;
    }
    if frame >= keys[last].frame {
        return keys[last].value != 0;
    }
    let upper = keys.partition_point(|key| key.frame <= frame);
    let selected = if near_key(frame, keys[upper].frame) {
        upper
    } else {
        upper - 1
    };
    keys[selected].value != 0
}

fn near_key(frame: f32, key: f32) -> bool {
    (frame - key).abs() < 0.001
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pane_curves_clamp_and_use_the_upcoming_key_tolerance() {
        let translation = [
            Key {
                frame: 0.0,
                value: [2.0, 0.0],
            },
            Key {
                frame: 2.0,
                value: [10.0, 100.0],
            },
            Key {
                frame: 4.0,
                value: [16.0, 0.0],
            },
        ];
        // A large tangent distinguishes an actual key snap from interpolation.
        assert!(hermite(&translation, 1.998) < 9.9);
        assert_eq!(hermite(&translation, 1.9995), 10.0);
        assert_eq!(hermite(&translation, 2.0), 10.0);
        assert_eq!(hermite(&translation, -1.0), 2.0);
        assert_eq!(hermite(&translation, 5.0), 16.0);
        let visibility = [
            Key {
                frame: 0.0,
                value: 1,
            },
            Key {
                frame: 2.0,
                value: 0,
            },
            Key {
                frame: 4.0,
                value: 3,
            },
        ];
        assert!(step(&visibility, 1.998));
        assert!(!step(&visibility, 1.9995));
        assert!(!step(&visibility, 2.0));
        assert!(step(&visibility, 3.9995));
        assert!(step(&visibility, 5.0));
    }

    #[test]
    fn child_and_key_offsets_cannot_reach_other_records() {
        let table = [
            0, 0, 0, 12, // a later record listed before its sibling
            0, 0, 0, 8, // earlier record begins immediately after the table
            1, 2, 3, 4, // earlier record
            5, 6, 7, 8, // later record
        ];
        assert_eq!(
            records(&table, 16, 0, 0, 2).unwrap(),
            [(24, &[1, 2, 3, 4][..]), (28, &[5, 6, 7, 8][..])]
        );
        for bad_offset in [4, 9, 12, 16, u8::MAX] {
            let mut malformed = table;
            malformed[7] = bad_offset;
            assert_eq!(
                records(&malformed, 16, 0, 0, 2),
                Err(Error::MalformedAnimation { offset: 16 })
            );
        }
        let key = [0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0];
        assert!(matches!(
            keys::<8, _>(&key, 64, |_| Some(true)),
            Err(Error::MalformedAnimation { offset: 64 })
        ));
    }
}
