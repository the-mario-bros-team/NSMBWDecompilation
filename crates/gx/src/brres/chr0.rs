//! Native, owned reader and sampler for CHR0 skeletal animation.
//!
//! Every channel encoding is decoded to plain floats at load time.
//!
//! Layout and interpolation facts: zeldaret/ss (CC0-1.0),
//! `include/nw4r/g3d/res/g3d_resanmchr.h` and
//! `src/nw4r/g3d/res/g3d_resanmchr.cpp` at commit
//! 9c3c480b245295475919a8192e9cafd37f5d84f2.

use super::{float, half, relative, word, Archive, BonePose, Error, SkinnedModel};
use crate::affine::Matrix3x4;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum Chr0Channel {
    Constant(f32),
    /// Hermite keys of `[frame, value, slope]` in frame order.
    Keys(Vec<[f32; 3]>),
    /// One value per frame, `frame_count + 1` of them.
    Frames(Vec<f32>),
}

impl Chr0Channel {
    /// Value at `frame`; the ends are held outside the stored range.
    pub fn sample(&self, frame: f32) -> f32 {
        match self {
            Self::Constant(value) => *value,
            Self::Frames(values) => {
                let at = frame.max(0.0).min((values.len() - 1) as f32);
                let low = at as usize;
                let fraction = at - low as f32;
                if fraction == 0.0 {
                    values[low]
                } else {
                    fraction * (values[low + 1] - values[low]) + values[low]
                }
            }
            Self::Keys(keys) => {
                let right = keys.partition_point(|key| key[0] < frame);
                if right == keys.len() {
                    return keys[right - 1][1];
                }
                let [end, end_value, end_slope] = keys[right];
                if right == 0 || frame == end {
                    return end_value;
                }
                let [start, start_value, start_slope] = keys[right - 1];
                let elapsed = frame - start;
                let t = elapsed / (end - start);
                start_value
                    + t * t * (2.0 * t - 3.0) * (start_value - end_value)
                    + elapsed * (t - 1.0) * ((t - 1.0) * start_slope + t * end_slope)
            }
        }
    }
}

/// The animated transform of one bone, matched to a model by name.
#[derive(Clone, Debug)]
pub struct Chr0Node {
    pub name: Box<[u8]>,
    pub flags: u32,
    pub scale: [Chr0Channel; 3],
    /// XYZ Euler angles in degrees.
    pub rotation: [Chr0Channel; 3],
    pub translation: [Chr0Channel; 3],
}

impl Chr0Node {
    pub fn sample(&self, frame: f32) -> BonePose {
        let at = |axes: &[Chr0Channel; 3]| std::array::from_fn(|axis| axes[axis].sample(frame));
        BonePose {
            scale: at(&self.scale),
            rotation: at(&self.rotation),
            translation: at(&self.translation),
            segment_scale_compensated: self.flags & (1 << 10) != 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Chr0 {
    pub name: Box<[u8]>,
    pub version: u32,
    pub frame_count: u16,
    pub looped: bool,
    pub scaling_rule: u32,
    pub nodes: Vec<Chr0Node>,
}

impl Chr0 {
    /// Bone matrices of `model` at `frame`. Bones the clip does not name keep
    /// their bind transform.
    pub fn bone_matrices(
        &self,
        model: &SkinnedModel,
        frame: f32,
    ) -> Result<Vec<Matrix3x4>, Error> {
        let bound: Vec<_> = model
            .bones
            .iter()
            .map(|bone| self.nodes.iter().find(|node| node.name == bone.name))
            .collect();
        model.bone_matrices(|id| bound[id].map(|node| node.sample(frame)))
    }
}

impl<'a> Archive<'a> {
    /// Names of the archive's skeletal animations in directory order.
    pub fn chr0_names(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.transform_animations.iter().map(|clip| clip.name)
    }

    /// Loads a CHR0 version 5 clip (the only one the game ships) into owned
    /// channels.
    pub fn load_chr0(&self, name: &[u8]) -> Result<Option<Chr0>, Error> {
        let Some(animation) = self
            .transform_animations
            .iter()
            .find(|clip| clip.name == name)
        else {
            return Ok(None);
        };
        let bytes = animation.payload(b"CHR0")?;
        let version = word(bytes, 8);
        if version != 5 {
            return Err(Error::UnsupportedTransformAnimationVersion(version));
        }
        let header = bytes.get(..0x2c).ok_or(Error::Malformed)?;
        let frame_count = half(header, 0x20);
        let node_count = usize::from(half(header, 0x22));
        let dir_at = word(header, 0x10) as usize;
        let dir = super::Dictionary::parse(bytes, dir_at).ok_or(Error::Malformed)?;
        if dir.entries().len() != node_count || frame_count == 0 {
            return Err(Error::Malformed);
        }
        let mut names = HashSet::new();
        let nodes = dir
            .entries()
            .iter()
            .map(|entry| {
                let (name, at) = self.animation_track(animation, bytes, &dir, entry, &mut names)?;
                node(bytes, at, name, frame_count)
            })
            .collect::<Result<_, _>>()?;
        Ok(Some(Chr0 {
            name: animation.name.into(),
            version,
            frame_count,
            looped: word(header, 0x24) != 0,
            scaling_rule: word(header, 0x28),
            nodes,
        }))
    }
}

fn node(bytes: &[u8], at: usize, name: &[u8], frame_count: u16) -> Result<Chr0Node, Error> {
    let record = bytes.get(at..).ok_or(Error::Malformed)?;
    let flags = word(record.get(..8).ok_or(Error::Malformed)?, 4);
    let mut field = 8;
    let mut next = |present: bool, constant_bit: u32, format: u32| {
        if !present {
            return Ok(None);
        }
        let raw = word(record.get(field..field + 4).ok_or(Error::Malformed)?, 0);
        field += 4;
        if format == 0 || flags & (1 << constant_bit) != 0 {
            return Ok(Some(Chr0Channel::Constant(f32::from_bits(raw))));
        }
        let data = relative(at, raw)
            .and_then(|start| bytes.get(start..))
            .ok_or(Error::Malformed)?;
        channel(data, format, frame_count).map(Some)
    };
    let one = || Chr0Channel::Constant(1.0);
    let zero = || Chr0Channel::Constant(0.0);

    let mut scale = [one(), one(), one()];
    let has_scale = flags & (1 << 22) != 0;
    let uniform = flags & (1 << 4) != 0;
    for (axis, out) in scale.iter_mut().enumerate() {
        let present = has_scale && (axis == 0 || !uniform);
        if let Some(value) = next(present, 13 + axis as u32, (flags >> 25) & 3)? {
            *out = value;
        }
    }
    if has_scale && uniform {
        scale = [scale[0].clone(), scale[0].clone(), scale[0].clone()];
    }
    let mut rotation = [zero(), zero(), zero()];
    for (axis, out) in rotation.iter_mut().enumerate() {
        let present = flags & (1 << 23) != 0;
        if let Some(value) = next(present, 16 + axis as u32, (flags >> 27) & 7)? {
            *out = value;
        }
    }
    let mut translation = [zero(), zero(), zero()];
    for (axis, out) in translation.iter_mut().enumerate() {
        let present = flags & (1 << 24) != 0;
        if let Some(value) = next(present, 19 + axis as u32, flags >> 30)? {
            *out = value;
        }
    }
    Ok(Chr0Node {
        name: name.into(),
        flags,
        scale,
        rotation,
        translation,
    })
}

/// Formats 1-3 are keyed (32, 48 and 96 bits a key); 4-6 store every frame
/// (8, 16 and 32 bits a value) and only rotation can name them.
fn channel(data: &[u8], format: u32, frame_count: u16) -> Result<Chr0Channel, Error> {
    let take = |start: usize, len: usize| {
        data.get(start..start + len).ok_or(Error::Malformed)
    };
    if format <= 3 {
        let count = usize::from(half(take(0, 8)?, 0));
        let (start, width) = match format {
            1 => (16, 4),
            2 => (16, 6),
            _ => (8, 12),
        };
        let (scale, offset) = if start == 16 {
            let header = take(8, 8)?;
            (float(header, 0), float(header, 4))
        } else {
            (1.0, 0.0)
        };
        let keys: Vec<_> = take(start, count * width)?
            .chunks_exact(width)
            .map(|key| match format {
                1 => {
                    let packed = word(key, 0);
                    [
                        (packed >> 24) as f32,
                        scale * ((packed >> 12) & 0xfff) as f32 + offset,
                        (((packed << 20) as i32) >> 20) as f32 / 32.0,
                    ]
                }
                2 => [
                    f32::from(half(key, 0) as i16) / 32.0,
                    scale * f32::from(half(key, 2)) + offset,
                    f32::from(half(key, 4) as i16) / 256.0,
                ],
                _ => [float(key, 0), float(key, 4), float(key, 8)],
            })
            .collect();
        if keys.is_empty() || !keys.is_sorted_by(|a, b| a[0] <= b[0]) {
            return Err(Error::UnsupportedTransformAnimation("CHR0 key order"));
        }
        return Ok(Chr0Channel::Keys(keys));
    }
    let count = usize::from(frame_count) + 1;
    let values = match format {
        4 | 5 => {
            let header = take(0, 8)?;
            let (scale, offset) = (float(header, 0), float(header, 4));
            let width = if format == 4 { 1 } else { 2 };
            take(8, count * width)?
                .chunks_exact(width)
                .map(|value| {
                    let value = value.iter().fold(0u32, |sum, &b| sum << 8 | u32::from(b));
                    value as f32 * scale + offset
                })
                .collect()
        }
        6 => take(0, count * 4)?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|value| float(value, 0))
            .collect(),
        _ => return Err(Error::UnsupportedTransformAnimation("CHR0 channel format")),
    };
    Ok(Chr0Channel::Frames(values))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    }
    fn f(value: f32) -> u32 {
        value.to_bits()
    }

    #[test]
    fn every_keyed_format_decodes_to_the_same_keys() {
        // Keys (0, 1.0, slope 0.5) and (8, 5.0, slope -1.0).
        let head = [2 << 16, f(0.125), f(2.0), f(1.0)];
        let mut fvs32 = words(&head);
        fvs32.extend(words(&[16, (8 << 24) | (2 << 12) | (-32i32 as u32 & 0xfff)]));
        let mut fvs48 = words(&head);
        for half in [0i16, 0, 128, 8 * 32, 2, -256] {
            fvs48.extend(half.to_be_bytes());
        }
        let fvs96 = words(&[2 << 16, f(0.125), f(0.0), f(1.0), f(0.5), f(8.0), f(5.0), f(-1.0)]);
        for (format, data) in [(1, fvs32), (2, fvs48), (3, fvs96)] {
            let clip = channel(&data, format, 8).unwrap();
            assert_eq!(
                clip,
                Chr0Channel::Keys(vec![[0.0, 1.0, 0.5], [8.0, 5.0, -1.0]]),
                "format {format}"
            );
            // v0 + s^2(2s-3)(v0-v1) + d(s-1)((s-1)t0 + s t1) at s = 1/2.
            assert_eq!(clip.sample(4.0), 4.5);
            assert_eq!([clip.sample(-1.0), clip.sample(20.0)], [1.0, 5.0]);
        }
    }

    #[test]
    fn every_per_frame_format_holds_one_value_past_the_last_frame() {
        let mut cv8 = words(&[f(2.0), f(1.0)]);
        cv8.extend([0, 1, 2]);
        let mut cv16 = words(&[f(2.0), f(1.0)]);
        cv16.extend([0, 0, 0, 1, 0, 2]);
        let cv32 = words(&[f(1.0), f(3.0), f(5.0)]);
        for (format, data) in [(4, cv8), (5, cv16), (6, cv32)] {
            let clip = channel(&data, format, 2).unwrap();
            assert_eq!(clip, Chr0Channel::Frames(vec![1.0, 3.0, 5.0]), "format {format}");
            assert_eq!([clip.sample(0.5), clip.sample(2.0), clip.sample(9.0)], [2.0, 5.0, 5.0]);
            assert_eq!(channel(&data, format, 3), Err(Error::Malformed));
        }
    }

    #[test]
    fn node_flags_select_channels_and_constants() {
        // Uniform constant scale, X rotation keyed per frame, other axes and
        // all translation constant.
        let flags = 1 | (1 << 4) | (1 << 22) | (1 << 23) | (1 << 24) | (6 << 27)
            | (1 << 13) | (1 << 17) | (1 << 18) | (7 << 19);
        let mut record = words(&[0, flags, f(3.0), 36, f(20.0), f(30.0), f(1.0), f(2.0), f(3.0)]);
        record.extend(words(&[f(0.0), f(90.0)]));
        let node = node(&record, 0, b"bone", 1).unwrap();
        let pose = node.sample(0.5);
        assert_eq!(pose.scale, [3.0; 3]);
        assert_eq!(pose.rotation, [45.0, 20.0, 30.0]);
        assert_eq!(pose.translation, [1.0, 2.0, 3.0]);
        assert!(!pose.segment_scale_compensated);
    }
}
