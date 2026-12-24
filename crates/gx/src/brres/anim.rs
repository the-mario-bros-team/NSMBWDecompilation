//! Native, owned readers and samplers for CLR0, PAT0, SRT0 and VIS0, beside
//! the CHR0 reader in `chr0.rs`. A clip is loaded once into owned data and
//! needs neither the archive nor a model to be sampled.
//!
//! The model-bound samplers in `clr0.rs`, `pat0.rs`, `srt0.rs` and
//! `ModelVisibility` are separate and narrower: they accept only what the GX
//! path can draw. These readers accept every clip the game ships.
//!
//! The game ships no SHP0 (vertex morph) clip, so there is no reader for it.
//!
//! Layout and interpolation facts: zeldaret/ss (CC0-1.0),
//! `include/nw4r/g3d/res/g3d_resanm{,clr,texpat,texsrt,vis}.h` and the matching
//! `src/nw4r/g3d/res/*.cpp` at commit 9c3c480b245295475919a8192e9cafd37f5d84f2.
//!
//! Frames are clamped to the clip's ends. Looping is the caller's job.

use super::{half, relative, word, Archive, Dictionary, Error, Member};
use std::collections::HashSet;

/// A scalar track of SRT0 or SCN0: one value, or Hermite keys of
/// `[frame, value, slope]` in frame order. Two keys may share a frame (a step).
#[derive(Clone, Debug, PartialEq)]
pub enum Curve {
    Constant(f32),
    Keys(Vec<[f32; 3]>),
}

impl Curve {
    pub fn sample(&self, frame: f32) -> f32 {
        match self {
            Self::Constant(value) => *value,
            Self::Keys(keys) => sample_keys(keys, frame),
        }
    }
}

/// `nw4r::g3d::detail::GetResKeyFrameAnmResult` (main.dol 0x8023F000), with the
/// same single-precision operations in the same order. The game starts from an
/// estimated index and walks to the last key at or before `frame`.
fn sample_keys(keys: &[[f32; 3]], frame: f32) -> f32 {
    let (first, last) = (keys[0], keys[keys.len() - 1]);
    if frame <= first[0] {
        return first[1];
    }
    if last[0] <= frame {
        return last[1];
    }
    let right = keys.partition_point(|key| key[0] <= frame);
    let [start, value, slope] = keys[right - 1];
    if start == frame {
        return value;
    }
    let [end, next_value, next_slope] = keys[right];
    let elapsed = frame - start;
    let span = end - start;
    // `fres` and one Newton step (0x8023F0D4..0x8023F0F0). The estimate is the
    // exact reciprocal here, as in guest-cpu; the console's is a table lookup.
    let estimate = 1.0 / span;
    let inverse = -span.mul_add(estimate * estimate, -(estimate + estimate));
    let u = elapsed * inverse;
    let v = u - 1.0;
    let curve = u * (u * ((2.0 * u - 3.0) * (value - next_value)));
    (value + curve) + (elapsed * v) * (v * slope + u * next_slope)
}

/// Checked big-endian reads.
pub(super) fn get(bytes: &[u8], at: usize) -> Result<u32, Error> {
    at.checked_add(4)
        .and_then(|end| bytes.get(at..end))
        .map(|b| word(b, 0))
        .ok_or(Error::Malformed)
}

pub(super) fn get_half(bytes: &[u8], at: usize) -> Result<u16, Error> {
    at.checked_add(2)
        .and_then(|end| bytes.get(at..end))
        .map(|b| half(b, 0))
        .ok_or(Error::Malformed)
}

/// Resolves the self-relative offset stored at `at`.
fn follow(bytes: &[u8], at: usize, base: usize) -> Result<usize, Error> {
    relative(base, get(bytes, at)?)
        .filter(|&to| to < bytes.len())
        .ok_or(Error::Malformed)
}

/// The value word at `at`: a float if `constant`, else the offset from itself
/// to a `u16 count, u16 pad, f32 inverse range, {frame, value, slope}` table.
pub(super) fn curve(bytes: &[u8], at: usize, constant: bool) -> Result<Curve, Error> {
    if constant {
        return Ok(Curve::Constant(f32::from_bits(get(bytes, at)?)));
    }
    let keys = key_table(bytes, follow(bytes, at, at)?)?;
    if keys.is_empty() || !keys.is_sorted_by(|a, b| a[0] <= b[0]) {
        return Err(Error::Malformed);
    }
    Ok(Curve::Keys(keys))
}

/// The keys of the table at `data`, bounds-checked only.
pub(super) fn key_table(bytes: &[u8], data: usize) -> Result<Vec<[f32; 3]>, Error> {
    let count = usize::from(get_half(bytes, data)?);
    let keys = bytes
        .get(data + 8..data + 8 + count * 12)
        .ok_or(Error::Malformed)?;
    Ok(keys
        .as_chunks::<12>()
        .0
        .iter()
        .map(|key| [0, 4, 8].map(|i| f32::from_bits(word(key, i))))
        .collect())
}

/// An RGBA track: one color, or one per frame (`frame_count + 1` of them).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColorCurve {
    Constant(u32),
    Frames(Vec<u32>),
}

impl ColorCurve {
    pub(super) fn parse(
        bytes: &[u8],
        at: usize,
        constant: bool,
        frame_count: u16,
    ) -> Result<Self, Error> {
        if constant {
            return Ok(Self::Constant(get(bytes, at)?));
        }
        let data = follow(bytes, at, at)?;
        let len = (usize::from(frame_count) + 1) * 4;
        let colors = bytes.get(data..data + len).ok_or(Error::Malformed)?;
        Ok(Self::Frames(
            colors.as_chunks::<4>().0.iter().map(|c| word(c, 0)).collect(),
        ))
    }

    /// RGBA bytes at `frame`, blended in the game's 1.15 fixed point.
    pub fn sample(&self, frame: f32) -> [u8; 4] {
        match self {
            Self::Constant(color) => color.to_be_bytes(),
            Self::Frames(colors) => {
                let at = frame.max(0.0).min((colors.len() - 1) as f32);
                let low = at as usize;
                let ratio = (32768.0 * (at - low as f32)) as i32;
                let left = colors[low].to_be_bytes();
                if at == low as f32 {
                    return left;
                }
                let right = colors[low + 1].to_be_bytes();
                std::array::from_fn(|i| {
                    let (a, b) = (i32::from(left[i]), i32::from(right[i]));
                    (a + (((b - a) * ratio) >> 15)) as u8
                })
            }
        }
    }
}

/// An on/off track: fixed, or one bit per frame (MSB first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoolCurve {
    Constant(bool),
    Frames { bits: Vec<u32>, frame_count: u16 },
}

impl BoolCurve {
    /// Reads `frame_count + 1` bits starting at `at`.
    pub(super) fn frames(bytes: &[u8], at: usize, frame_count: u16) -> Result<Self, Error> {
        let len = (usize::from(frame_count) + 1).div_ceil(32) * 4;
        let data = at
            .checked_add(len)
            .and_then(|end| bytes.get(at..end))
            .ok_or(Error::Malformed)?;
        Ok(Self::Frames {
            bits: data.as_chunks::<4>().0.iter().map(|w| word(w, 0)).collect(),
            frame_count,
        })
    }

    pub fn sample(&self, frame: f32) -> bool {
        match self {
            Self::Constant(on) => *on,
            Self::Frames { bits, frame_count } => {
                let at = frame.max(0.0).min(f32::from(*frame_count)) as usize;
                bits[at / 32] & (0x8000_0000 >> (at % 32)) != 0
            }
        }
    }
}

/// CLR0 targets in bit order: two material colors, two ambient colors, three
/// TEV registers and four TEV constants.
pub const CLR0_TARGETS: usize = 11;

#[derive(Clone, Debug)]
pub struct Clr0Target {
    /// Bits of the material's own color that survive: `new = (old & keep) | animated`.
    pub keep: u32,
    pub color: ColorCurve,
}

#[derive(Clone, Debug)]
pub struct Clr0Material {
    pub name: Box<[u8]>,
    pub targets: [Option<Clr0Target>; CLR0_TARGETS],
}

#[derive(Clone, Debug)]
pub struct Clr0 {
    pub name: Box<[u8]>,
    pub frame_count: u16,
    pub looped: bool,
    pub materials: Vec<Clr0Material>,
}

/// PAT0 has one slot per GX texture map.
pub const PAT0_SLOTS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pat0Key {
    pub frame: f32,
    /// Index into [`Pat0::textures`].
    pub texture: u16,
    /// Index into [`Pat0::palettes`].
    pub palette: u16,
}

#[derive(Clone, Debug)]
pub struct Pat0Slot {
    pub swaps_texture: bool,
    pub swaps_palette: bool,
    pub keys: Vec<Pat0Key>,
}

impl Pat0Slot {
    /// `SearchFrame` (main.dol 0x8023F4E0): the last key at or before `frame`,
    /// and the first key up to and including its own frame.
    pub fn sample(&self, frame: f32) -> Pat0Key {
        if frame <= self.keys[0].frame {
            return self.keys[0];
        }
        let after = self.keys.partition_point(|key| key.frame <= frame);
        self.keys[after.saturating_sub(1)]
    }
}

#[derive(Clone, Debug)]
pub struct Pat0Material {
    pub name: Box<[u8]>,
    pub slots: [Option<Pat0Slot>; PAT0_SLOTS],
}

#[derive(Clone, Debug)]
pub struct Pat0 {
    pub name: Box<[u8]>,
    pub frame_count: u16,
    pub looped: bool,
    /// TEX0 names, in the archive that holds the model's textures.
    pub textures: Vec<Box<[u8]>>,
    pub palettes: Vec<Box<[u8]>>,
    pub materials: Vec<Pat0Material>,
}

pub const SRT0_TEXTURES: usize = 8;
pub const SRT0_INDIRECT: usize = 3;

/// One animated texture matrix. Rotation is in degrees. How the five values
/// compose depends on [`Srt0::matrix_mode`].
#[derive(Clone, Debug)]
pub struct Srt0Matrix {
    /// The stored flags word. The game picks its matrix builder from bits
    /// 1 (scale one), 2 (no rotation) and 3 (no translation).
    pub flags: u32,
    pub scale: [Curve; 2],
    pub rotation: Curve,
    pub translation: [Curve; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureSrtValue {
    pub scale: [f32; 2],
    pub rotation: f32,
    pub translation: [f32; 2],
}

impl Srt0Matrix {
    pub fn sample(&self, frame: f32) -> TextureSrtValue {
        TextureSrtValue {
            scale: self.scale.each_ref().map(|axis| axis.sample(frame)),
            rotation: self.rotation.sample(frame),
            translation: self.translation.each_ref().map(|axis| axis.sample(frame)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Srt0Material {
    pub name: Box<[u8]>,
    pub textures: [Option<Srt0Matrix>; SRT0_TEXTURES],
    pub indirect: [Option<Srt0Matrix>; SRT0_INDIRECT],
}

#[derive(Clone, Debug)]
pub struct Srt0 {
    pub name: Box<[u8]>,
    pub frame_count: u16,
    pub looped: bool,
    /// 0 Maya, 1 XSI, 2 3ds Max.
    pub matrix_mode: u32,
    pub materials: Vec<Srt0Material>,
}

#[derive(Clone, Debug)]
pub struct Vis0Node {
    pub name: Box<[u8]>,
    pub visible: BoolCurve,
}

#[derive(Clone, Debug)]
pub struct Vis0 {
    pub name: Box<[u8]>,
    pub frame_count: u16,
    pub looped: bool,
    pub nodes: Vec<Vis0Node>,
}

/// The fields CLR0, SRT0 and VIS0 share, and each track's name and offset.
struct Tracks<'a> {
    bytes: &'a [u8],
    name: &'a [u8],
    frame_count: u16,
    looped: bool,
    tracks: Vec<(&'a [u8], usize)>,
}

fn find<'m, 'a>(members: &'m [Member<'a>], name: &[u8]) -> Option<&'m Member<'a>> {
    members.iter().find(|member| member.name == name)
}

impl<'a> Archive<'a> {
    fn tracks(
        &self,
        member: &Member<'a>,
        tag: &[u8; 4],
        version: u32,
        policy_at: usize,
        unsupported: Error,
        wrong_version: fn(u32) -> Error,
    ) -> Result<Tracks<'a>, Error> {
        let bytes = member.payload(tag)?;
        if get(bytes, 8)? != version {
            return Err(wrong_version(get(bytes, 8)?));
        }
        let header = bytes.get(..policy_at + 4).ok_or(Error::Malformed)?;
        let (frame_count, dir) =
            self.animation_dictionary(member, bytes, header, policy_at, unsupported)?;
        let mut names = HashSet::new();
        let tracks = dir
            .entries()
            .iter()
            .map(|entry| self.animation_track(member, bytes, &dir, entry, &mut names))
            .collect::<Result<_, _>>()?;
        Ok(Tracks {
            bytes,
            name: member.name,
            frame_count,
            looped: word(header, policy_at) != 0,
            tracks,
        })
    }

    pub fn clr0_names(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.color_animations.iter().map(|clip| clip.name)
    }

    pub fn load_clr0(&self, name: &[u8]) -> Result<Option<Clr0>, Error> {
        let Some(member) = find(&self.color_animations, name) else {
            return Ok(None);
        };
        let clip = self.tracks(
            member,
            b"CLR0",
            4,
            0x24,
            Error::UnsupportedColorAnimation("CLR0 policy or user data"),
            Error::UnsupportedColorAnimationVersion,
        )?;
        let materials = clip
            .tracks
            .iter()
            .map(|&(name, at)| {
                let flags = get(clip.bytes, at + 4)?;
                if flags >> (2 * CLR0_TARGETS) != 0 {
                    return Err(Error::UnsupportedColorAnimation("CLR0 target register"));
                }
                let mut record = at + 8;
                let mut targets = std::array::from_fn(|_| None);
                for (slot, target) in targets.iter_mut().enumerate() {
                    let flags = flags >> (2 * slot);
                    if flags & 1 == 0 {
                        continue;
                    }
                    *target = Some(Clr0Target {
                        keep: get(clip.bytes, record)?,
                        color: ColorCurve::parse(
                            clip.bytes,
                            record + 4,
                            flags & 2 != 0,
                            clip.frame_count,
                        )?,
                    });
                    record += 8;
                }
                Ok(Clr0Material {
                    name: name.into(),
                    targets,
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Some(Clr0 {
            name: clip.name.into(),
            frame_count: clip.frame_count,
            looped: clip.looped,
            materials,
        }))
    }

    pub fn pat0_names(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.texture_patterns.iter().map(|clip| clip.name)
    }

    pub fn load_pat0(&self, name: &[u8]) -> Result<Option<Pat0>, Error> {
        let Some(member) = find(&self.texture_patterns, name) else {
            return Ok(None);
        };
        let bytes = member.payload(b"PAT0")?;
        if get(bytes, 8)? != 4 {
            return Err(Error::UnsupportedTexturePatternVersion(get(bytes, 8)?));
        }
        let header = bytes.get(..0x3c).ok_or(Error::Malformed)?;
        let frame_count = half(header, 0x30);
        let dir = Dictionary::parse(bytes, word(header, 0x10) as usize).ok_or(Error::Malformed)?;
        if frame_count == 0 || dir.entries().len() != usize::from(half(header, 0x32)) {
            return Err(Error::Malformed);
        }
        let resource_names = |table: usize, count: usize| -> Result<Vec<Box<[u8]>>, Error> {
            let table = word(header, table) as usize;
            (0..usize::from(half(header, count)))
                .map(|i| {
                    let offset = get(bytes, table + i * 4)?;
                    self.name_at(member.start + table, offset).map(Box::from)
                })
                .collect()
        };
        let textures = resource_names(0x14, 0x34)?;
        let palettes = resource_names(0x18, 0x36)?;
        let mut names = HashSet::new();
        let materials = dir
            .entries()
            .iter()
            .map(|entry| {
                let (name, at) =
                    self.animation_track(member, bytes, &dir, entry, &mut names)?;
                let flags = get(bytes, at + 4)?;
                let mut record = at + 8;
                let mut slots = std::array::from_fn(|_| None);
                for (slot, out) in slots.iter_mut().enumerate() {
                    let flags = (flags >> (4 * slot)) & 0xf;
                    if flags & 1 == 0 {
                        continue;
                    }
                    let (swaps_texture, swaps_palette) = (flags & 4 != 0, flags & 8 != 0);
                    let key = |frame: f32, at: usize| -> Result<Pat0Key, Error> {
                        let key = Pat0Key {
                            frame,
                            texture: get_half(bytes, at)?,
                            palette: get_half(bytes, at + 2)?,
                        };
                        if swaps_texture && usize::from(key.texture) >= textures.len()
                            || swaps_palette && usize::from(key.palette) >= palettes.len()
                        {
                            return Err(Error::Malformed);
                        }
                        Ok(key)
                    };
                    let keys = if flags & 2 != 0 {
                        vec![key(0.0, record)?]
                    } else {
                        let table = follow(bytes, record, at)?;
                        (0..usize::from(get_half(bytes, table)?))
                            .map(|i| {
                                let at = table + 8 + i * 8;
                                key(f32::from_bits(get(bytes, at)?), at + 4)
                            })
                            .collect::<Result<_, _>>()?
                    };
                    if keys.is_empty() || !keys.is_sorted_by(|a, b| a.frame <= b.frame) {
                        return Err(Error::Malformed);
                    }
                    *out = Some(Pat0Slot {
                        swaps_texture,
                        swaps_palette,
                        keys,
                    });
                    record += 4;
                }
                Ok(Pat0Material {
                    name: name.into(),
                    slots,
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Some(Pat0 {
            name: member.name.into(),
            frame_count,
            looped: word(header, 0x38) != 0,
            textures,
            palettes,
            materials,
        }))
    }

    pub fn srt0_names(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.texture_srts.iter().map(|clip| clip.name)
    }

    pub fn load_srt0(&self, name: &[u8]) -> Result<Option<Srt0>, Error> {
        let Some(member) = find(&self.texture_srts, name) else {
            return Ok(None);
        };
        let clip = self.tracks(
            member,
            b"SRT0",
            5,
            0x28,
            Error::UnsupportedTextureSrt("SRT0 user data, policy or frame count"),
            Error::UnsupportedTextureSrtVersion,
        )?;
        let matrix_mode = get(clip.bytes, 0x24)?;
        if matrix_mode > 2 {
            return Err(Error::UnsupportedTextureSrt("SRT0 matrix mode"));
        }
        let materials = clip
            .tracks
            .iter()
            .map(|&(name, at)| {
                let textures = get(clip.bytes, at + 4)?;
                let indirect = get(clip.bytes, at + 8)?;
                if textures >> SRT0_TEXTURES != 0 || indirect >> SRT0_INDIRECT != 0 {
                    return Err(Error::UnsupportedTextureSrt("SRT0 texture matrix slots"));
                }
                // One offset per set bit: textures first, then indirect.
                let mut offset_at = at + 12;
                let mut next = |present: bool| {
                    if !present {
                        return Ok(None);
                    }
                    let data = follow(clip.bytes, offset_at, at)?;
                    offset_at += 4;
                    srt0_matrix(clip.bytes, data).map(Some)
                };
                let mut material = Srt0Material {
                    name: name.into(),
                    textures: std::array::from_fn(|_| None),
                    indirect: std::array::from_fn(|_| None),
                };
                for (slot, out) in material.textures.iter_mut().enumerate() {
                    *out = next(textures & (1 << slot) != 0)?;
                }
                for (slot, out) in material.indirect.iter_mut().enumerate() {
                    *out = next(indirect & (1 << slot) != 0)?;
                }
                Ok(material)
            })
            .collect::<Result<_, _>>()?;
        Ok(Some(Srt0 {
            name: clip.name.into(),
            frame_count: clip.frame_count,
            looped: clip.looped,
            matrix_mode,
            materials,
        }))
    }

    pub fn vis0_names(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.visibility.iter().map(|clip| clip.name)
    }

    pub fn load_vis0(&self, name: &[u8]) -> Result<Option<Vis0>, Error> {
        let Some(member) = find(&self.visibility, name) else {
            return Ok(None);
        };
        let clip = self.tracks(
            member,
            b"VIS0",
            4,
            0x24,
            Error::UnsupportedVisibility("VIS0 flags, user data or frame range"),
            Error::UnsupportedVisibilityVersion,
        )?;
        let nodes = clip
            .tracks
            .iter()
            .map(|&(name, at)| {
                let flags = get(clip.bytes, at + 4)?;
                let visible = if flags & 2 != 0 {
                    BoolCurve::Constant(flags & 1 != 0)
                } else {
                    BoolCurve::frames(clip.bytes, at + 8, clip.frame_count)?
                };
                Ok(Vis0Node {
                    name: name.into(),
                    visible,
                })
            })
            .collect::<Result<_, Error>>()?;
        Ok(Some(Vis0 {
            name: clip.name.into(),
            frame_count: clip.frame_count,
            looped: clip.looped,
            nodes,
        }))
    }
}

/// A flags word, then one value word for each channel the flags leave animated.
fn srt0_matrix(bytes: &[u8], at: usize) -> Result<Srt0Matrix, Error> {
    let flags = get(bytes, at)?;
    let mut field = at + 4;
    let mut next = |constant_bit: u32| {
        let value = curve(bytes, field, flags & (1 << constant_bit) != 0);
        field += 4;
        value
    };
    let one = || Curve::Constant(1.0);
    let zero = || Curve::Constant(0.0);
    let scale = if flags & (1 << 1) != 0 {
        [one(), one()]
    } else {
        let u = next(5)?;
        let v = if flags & (1 << 4) != 0 { u.clone() } else { next(6)? };
        [u, v]
    };
    let rotation = if flags & (1 << 2) != 0 { zero() } else { next(7)? };
    let translation = if flags & (1 << 3) != 0 {
        [zero(), zero()]
    } else {
        [next(8)?, next(9)?]
    };
    Ok(Srt0Matrix {
        flags,
        scale,
        rotation,
        translation,
    })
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
    fn color_frames_blend_in_fixed_point() {
        // The word at 0 points 4 bytes ahead, at three frames.
        let data = words(&[4, 0x0000_00ff, 0xff80_0100, 0x1020_3040]);
        let clip = ColorCurve::parse(&data, 0, false, 2).unwrap();
        assert_eq!(clip.sample(0.5), [0x7f, 0x40, 0x00, 0x7f]);
        assert_eq!(clip.sample(2.0), [0x10, 0x20, 0x30, 0x40]);
        assert_eq!(clip.sample(9.0), [0x10, 0x20, 0x30, 0x40]);
        assert_eq!(clip.sample(-1.0), [0, 0, 0, 0xff]);
        assert_eq!(
            ColorCurve::parse(&data, 0, false, 3),
            Err(Error::Malformed)
        );
    }

    #[test]
    fn bool_frames_hold_one_bit_past_the_last_frame() {
        // 32 frames need a 33rd bit, in a second word.
        let data = words(&[0x8000_0001, 0x8000_0000]);
        let clip = BoolCurve::frames(&data, 0, 32).unwrap();
        assert!(clip.sample(0.0) && !clip.sample(1.0));
        assert!(clip.sample(31.9) && clip.sample(32.0) && clip.sample(99.0));
        assert_eq!(BoolCurve::frames(&data[..4], 0, 32), Err(Error::Malformed));
    }

    #[test]
    fn srt0_flags_select_the_stored_channels() {
        // Uniform keyed scale, rotation omitted, U constant and V constant.
        let flags = 1 | (1 << 2) | (1 << 4) | (1 << 8) | (1 << 9);
        let mut data = words(&[flags, 12, f(0.25), f(0.5)]);
        data.extend(words(&[2 << 16, f(0.1)]));
        data.extend(words(&[f(0.0), f(1.0), f(0.0), f(10.0), f(3.0), f(0.0)]));
        let value = srt0_matrix(&data, 0).unwrap().sample(5.0);
        // The game's reciprocal step leaves the midpoint one ulp short.
        assert!(value.scale.iter().all(|s| (s - 2.0).abs() < 1e-6));
        assert_eq!(value.rotation, 0.0);
        assert_eq!(value.translation, [0.25, 0.5]);
    }

    #[test]
    fn a_step_takes_the_later_key_on_its_own_frame() {
        // Two keys on frame 10: the value jumps from 1 to 5 there.
        let curve = Curve::Keys(vec![
            [0.0, 1.0, 0.0],
            [10.0, 1.0, 0.0],
            [10.0, 5.0, 0.0],
            [13.0, 8.0, 1.0],
        ]);
        let got = [-1.0, 9.5, 10.0, 13.0, 20.0].map(|frame| curve.sample(frame));
        assert_eq!(got, [1.0, 1.0, 5.0, 8.0, 8.0]);
        // A third of the way, against the exact polynomial 5 + 3(3u^2 - 2u^3)
        // + 3 (u - 1) u^2.
        assert!((curve.sample(11.0) - (5.0 + 7.0 / 9.0 - 2.0 / 9.0)).abs() < 1e-5);
    }

    #[test]
    fn pat0_holds_each_key_until_the_next() {
        let key = |frame, texture| Pat0Key {
            frame,
            texture,
            palette: 0,
        };
        let slot = Pat0Slot {
            swaps_texture: true,
            swaps_palette: false,
            keys: vec![key(1.0, 0), key(4.0, 1)],
        };
        let picked = [0.0, 1.0, 3.9, 4.0, 9.0].map(|frame| slot.sample(frame).texture);
        assert_eq!(picked, [0, 0, 0, 1, 1]);
    }
}
