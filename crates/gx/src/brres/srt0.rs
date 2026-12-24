//! SRT0 v5 animation for ordinary TEX0 and TEX1 coordinate sources.

use super::anim::{key_table, Curve};
use super::{chr_sin_cos, float, relative, word, Archive, Error};
use crate::affine::Matrix3x4;
use crate::xf::Xf;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

const HEADER_BYTES: usize = 0x2c;
const TEX_SRT_AT: usize = 0x1a8;
const TEX_EFFECT_AT: usize = TEX_SRT_AT + 0xa8;
const SCALE_ONE: u32 = 1 << 1;
const ROTATION_ZERO: u32 = 1 << 2;
const TRANSLATION_ZERO: u32 = 1 << 3;
const SCALE_UNIFORM: u32 = 1 << 4;
const SCALE_U_CONSTANT: u32 = 1 << 5;
const SCALE_V_CONSTANT: u32 = 1 << 6;
const ROTATION_CONSTANT: u32 = 1 << 7;
const TRANSLATION_U_CONSTANT: u32 = 1 << 8;
const TRANSLATION_V_CONSTANT: u32 = 1 << 9;

pub(super) type SampledMatrices = [Option<Matrix3x4>; 2];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MatrixMode {
    Maya,
    Xsi,
    Max,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum PostMatrix {
    Write(Matrix3x4),
    Preserve(Matrix3x4),
}

/// Sampled ST matrices for one or two corresponding GX dual post slots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mdl0TextureSrt {
    posts: [Option<PostMatrix>; 2],
}

impl Mdl0TextureSrt {
    /// Updates animated post matrices in caller-owned XF. Both generators
    /// must match the requested ordinary ST configuration, and preserved
    /// matrices must already match their authored static values.
    /// A mismatch leaves all XF state unchanged.
    pub fn apply(self, xf: &mut Xf) -> Result<(), Error> {
        let count = if self.posts[1].is_some() { 2 } else { 1 };
        if !xf.tex_dual_st(count) {
            return Err(Error::UnsupportedTextureSrt("SRT0 XF texture generation"));
        }
        for (slot, matrix) in self.posts.iter().enumerate() {
            if let Some(PostMatrix::Preserve(expected)) = matrix {
                let at = 0x500 + slot * 12;
                if !xf.mem[at..at + 12]
                    .iter()
                    .copied()
                    .eq(expected.as_flattened().iter().map(|v| v.to_bits()))
                {
                    return Err(Error::UnsupportedTextureSrt("SRT0 XF static post matrix"));
                }
            }
        }
        for (slot, matrix) in self.posts.iter().enumerate() {
            if let Some(PostMatrix::Write(matrix)) = matrix {
                for (i, &value) in matrix.as_flattened().iter().enumerate() {
                    xf.write((0x500 + slot * 12 + i) as u32, value.to_bits());
                }
            }
        }
        Ok(())
    }
}

impl<'a> Archive<'a> {
    /// Samples an exact raw-named SRT0 v5 clip on a named MDL0 v11 material
    /// with a single ordinary TEX0 transform and identity effect matrix.
    /// Supports Maya, XSI and 3ds Max scale, rotation and translation with
    /// constant axes and bounded FVS96 curves. The caller supplies a frame
    /// after playback policy and owns the texture, transform and render
    /// state. Missing or unbound names return `Ok(None)`.
    pub fn mdl0_srt0_tex0(
        &self,
        model_name: &[u8],
        material_name: &[u8],
        animations: &Archive<'_>,
        clip_name: &[u8],
        frame: f32,
    ) -> Result<Option<Mdl0TextureSrt>, Error> {
        let Some((_, [Some(matrix), _])) =
            animations.sample_srt0(clip_name, material_name, frame, 1)?
        else {
            return Ok(None);
        };
        let Some(material) = self.mdl0_material(model_name, material_name)? else {
            return Ok(None);
        };
        let bytes = material.bytes;
        let flags = material_srt_flags(bytes)?;
        if flags & 1 == 0 {
            return Ok(None);
        }
        if bytes[0x14] != 1 || flags & !15 != 0 || !ordinary_effect(bytes, 0)? {
            return Err(Error::UnsupportedTextureSrt("MDL0 TEX0 matrix effect"));
        }
        Ok(Some(Mdl0TextureSrt {
            posts: [Some(PostMatrix::Write(matrix)), None],
        }))
    }

    /// Samples the TEX0 and TEX1 slots of a named two-slot MDL0 v11 material.
    /// Both slots must author ordinary identity effects. A sparse track
    /// preserves an already loaded static post matrix when its authored mode
    /// matches the clip or the untouched matrix is authored as identity.
    /// Missing or unbound names return `Ok(None)`.
    pub fn mdl0_srt0_two_slots(
        &self,
        model_name: &[u8],
        material_name: &[u8],
        animations: &Archive<'_>,
        clip_name: &[u8],
        frame: f32,
    ) -> Result<Option<Mdl0TextureSrt>, Error> {
        let Some((mode, matrices)) = animations.sample_srt0(clip_name, material_name, frame, 3)?
        else {
            return Ok(None);
        };
        let Some(material) = self.mdl0_material(model_name, material_name)? else {
            return Ok(None);
        };
        let bytes = material.bytes;
        let flags = material_srt_flags(bytes)?;
        if bytes[0x14] != 2
            || word(bytes, 0x2c) != 2
            || flags & !0xff != 0
            || flags & 0x11 != 0x11
            || !ordinary_effect(bytes, 0)?
            || !ordinary_effect(bytes, 1)?
        {
            return Err(Error::UnsupportedTextureSrt(
                "MDL0 two-slot TEX matrix effects",
            ));
        }
        let mut posts = [None; 2];
        for (slot, (post, matrix)) in posts.iter_mut().zip(matrices).enumerate() {
            *post = Some(match matrix {
                Some(matrix) => PostMatrix::Write(matrix),
                None => {
                    let flags = (flags >> (4 * slot)) & 15;
                    let static_mode = MatrixMode::from_word(word(bytes, TEX_SRT_AT + 4)).ok_or(
                        Error::UnsupportedTextureSrt("MDL0 static texture matrix mode"),
                    )?;
                    if flags != 15 && static_mode != mode {
                        return Err(Error::UnsupportedTextureSrt("SRT0 unbound slot mode"));
                    }
                    PostMatrix::Preserve(static_matrix(bytes, slot, flags, static_mode)?)
                }
            });
        }
        Ok(Some(Mdl0TextureSrt { posts }))
    }

    pub(super) fn sample_srt0(
        &self,
        clip_name: &[u8],
        material_name: &[u8],
        frame: f32,
        allowed: u32,
    ) -> Result<Option<(MatrixMode, SampledMatrices)>, Error> {
        let Some(clip) = self.texture_srts.iter().find(|clip| clip.name == clip_name) else {
            return Ok(None);
        };
        let bytes = clip.payload(b"SRT0")?;
        let version = word(bytes, 8);
        if version != 5 {
            return Err(Error::UnsupportedTextureSrtVersion(version));
        }
        let header = bytes
            .first_chunk::<HEADER_BYTES>()
            .ok_or(Error::Malformed)?;
        if relative(clip.start, word(header, 0x0c)) != Some(0) {
            return Err(Error::Malformed);
        }
        let bad_mode = Error::UnsupportedTextureSrt("SRT0 matrix mode or frame");
        let mode = MatrixMode::from_word(word(header, 0x24)).ok_or(bad_mode)?;
        if !frame.is_finite() {
            return Err(bad_mode);
        }
        let (frame_count, dir) = self.animation_dictionary(
            clip,
            bytes,
            header,
            0x28,
            Error::UnsupportedTextureSrt("SRT0 user data, policy or frame count"),
        )?;
        let frame = frame.clamp(0.0, f32::from(frame_count));
        let mut names = HashSet::new();
        let mut spans = vec![dir.span()];
        let mut curves = HashMap::new();
        let mut sampled = None;
        for entry in dir.entries() {
            let (name, at) = self.animation_track(clip, bytes, &dir, entry, &mut names)?;
            let flags = word(bytes.get(at..at + 12).ok_or(Error::Malformed)?, 4);
            let indirect = word(bytes, at + 8);
            if flags & !allowed != 0 || indirect != 0 {
                return Err(Error::UnsupportedTextureSrt("SRT0 texture matrix slots"));
            }
            if flags == 0 {
                spans.push(at..at + 12);
                continue;
            }
            let mut end = at + 12;
            let mut matrices = [None; 2];
            for (slot, matrix) in matrices.iter_mut().enumerate() {
                if flags & (1 << slot) != 0 {
                    let offset = word(bytes.get(end..end + 4).ok_or(Error::Malformed)?, 0);
                    end += 4;
                    let matrix_at = aligned_span_start(at, offset)?;
                    *matrix = Some(sample_matrix(
                        bytes,
                        matrix_at,
                        frame,
                        mode,
                        &mut curves,
                        &mut spans,
                    )?);
                }
            }
            spans.push(at..end);
            if name == material_name {
                sampled = Some((mode, matrices));
            }
        }
        spans.sort_unstable_by_key(|range| range.start);
        if spans.windows(2).any(|pair| pair[0].end > pair[1].start) {
            return Err(Error::OverlappingMembers);
        }
        Ok(sampled)
    }
}

fn material_srt_flags(bytes: &[u8]) -> Result<u32, Error> {
    Ok(word(
        bytes
            .get(TEX_SRT_AT..TEX_SRT_AT + 4)
            .ok_or(Error::Malformed)?,
        0,
    ))
}

fn ordinary_effect(bytes: &[u8], slot: usize) -> Result<bool, Error> {
    let at = TEX_EFFECT_AT + slot * 0x34;
    let effect = bytes.get(at..at + 4).ok_or(Error::Malformed)?;
    Ok(effect[2..] == [0, 1])
}

fn static_matrix(
    bytes: &[u8],
    slot: usize,
    flags: u32,
    mode: MatrixMode,
) -> Result<Matrix3x4, Error> {
    let start = TEX_SRT_AT + 8 + slot * 20;
    let data = bytes.get(start..start + 20).ok_or(Error::Malformed)?;
    let scale = if flags & SCALE_ONE != 0 {
        [1.0; 2]
    } else {
        [float(data, 0), float(data, 4)]
    };
    let rotation = (flags & ROTATION_ZERO == 0).then(|| float(data, 8));
    let translation = if flags & TRANSLATION_ZERO != 0 {
        [0.0; 2]
    } else {
        [float(data, 12), float(data, 16)]
    };
    if !scale
        .into_iter()
        .chain(rotation)
        .chain(translation)
        .all(f32::is_finite)
    {
        return Err(Error::UnsupportedTextureSrt(
            "MDL0 nonfinite static texture matrix",
        ));
    }
    matrix_from_axes(flags, mode, scale, rotation, translation)
}

fn aligned_span_start(base: usize, offset: u32) -> Result<usize, Error> {
    relative(base, offset)
        .filter(|&at| at >= HEADER_BYTES && at.is_multiple_of(4))
        .ok_or(Error::Malformed)
}

fn sample_matrix(
    bytes: &[u8],
    at: usize,
    frame: f32,
    mode: MatrixMode,
    curves: &mut HashMap<usize, Curve>,
    spans: &mut Vec<Range<usize>>,
) -> Result<Matrix3x4, Error> {
    let flags = word(bytes.get(at..at + 4).ok_or(Error::Malformed)?, 0);
    if flags & !0x3ff != 0 || flags & 1 == 0 {
        return Err(Error::UnsupportedTextureSrt("SRT0 matrix flags"));
    }
    let mut next_axis = at + 4;
    let mut axis = |constant: u32| -> Result<f32, Error> {
        let axis_word = bytes
            .get(next_axis..next_axis + 4)
            .ok_or(Error::Malformed)?;
        let value = if flags & constant != 0 {
            float(axis_word, 0)
        } else {
            let curve_at = aligned_span_start(next_axis, word(axis_word, 0))?;
            let curve = match curves.entry(curve_at) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let keys = key_table(bytes, curve_at)?;
                    // The game samples any ordered table, steps included.
                    if keys.is_empty()
                        || !keys.as_flattened().iter().all(|v| v.is_finite())
                        || !keys.is_sorted_by(|a, b| a[0] <= b[0])
                    {
                        return Err(Error::UnsupportedTextureSrt("SRT0 key timeline"));
                    }
                    spans.push(curve_at..curve_at + 8 + keys.len() * 12);
                    entry.insert(Curve::Keys(keys))
                }
            };
            curve.sample(frame)
        };
        next_axis += 4;
        if !value.is_finite() {
            return Err(Error::UnsupportedTextureSrt("SRT0 nonfinite axis"));
        }
        Ok(value)
    };
    let (su, sv) = if flags & SCALE_ONE != 0 {
        (1.0, 1.0)
    } else {
        let su = axis(SCALE_U_CONSTANT)?;
        let sv = if flags & SCALE_UNIFORM != 0 {
            su
        } else {
            axis(SCALE_V_CONSTANT)?
        };
        (su, sv)
    };
    let rotation = (flags & ROTATION_ZERO == 0)
        .then(|| axis(ROTATION_CONSTANT))
        .transpose()?;
    let (tu, tv) = if flags & TRANSLATION_ZERO != 0 {
        (0.0, 0.0)
    } else {
        (axis(TRANSLATION_U_CONSTANT)?, axis(TRANSLATION_V_CONSTANT)?)
    };
    spans.push(at..next_axis);
    matrix_from_axes(flags, mode, [su, sv], rotation, [tu, tv])
}

pub(super) fn matrix_from_axes(
    flags: u32,
    mode: MatrixMode,
    [su, sv]: [f32; 2],
    rotation: Option<f32>,
    [tu, tv]: [f32; 2],
) -> Result<Matrix3x4, Error> {
    let [s_row, t_row] = if let Some(degrees) = rotation {
        let trig = chr_sin_cos(degrees)
            .map_err(|_| Error::UnsupportedTextureSrt("SRT0 rotation angle range"))?;
        match mode {
            MatrixMode::Maya => maya_rotated_rows(flags, [su, sv], [tu, tv], trig)?,
            MatrixMode::Xsi => xsi_rotated_rows(flags, [su, sv], [tu, tv], trig)?,
            MatrixMode::Max => max_rotated_rows(flags, [su, sv], [tu, tv], trig)?,
        }
    } else {
        let (s_offset, t_offset) = mode.axis_aligned_offsets(flags, [su, sv], [tu, tv])?;
        [[su, 0.0, 0.0, s_offset], [0.0, sv, 0.0, t_offset]]
    };
    if !s_row.into_iter().chain(t_row).all(f32::is_finite) {
        return Err(Error::UnsupportedTextureSrt("SRT0 nonfinite matrix"));
    }
    Ok([s_row, t_row, [0.0, 0.0, 1.0, 0.0]])
}

fn maya_rotated_rows(
    flags: u32,
    [su, sv]: [f32; 2],
    [tu, tv]: [f32; 2],
    (sin, cos): (f32, f32),
) -> Result<[[f32; 4]; 2], Error> {
    let mode = MatrixMode::Maya;
    let [su_cos, su_sin, sv_cos, sv_sin] = [su * cos, su * sin, sv * cos, sv * sin];
    // Preserve the authored S/R/T flags: the SDK chooses distinct builders
    // for R, RT, SR and SRT, even when a sampled component equals its default.
    let (s_offset, t_offset) = if flags & SCALE_ONE != 0 {
        let cos_part = mode.offset(-0.5, cos, 0.5)?;
        let s = mode.offset(-0.5, sin, cos_part)?;
        let t = mode.offset(0.5, sin, cos_part)?;
        if flags & TRANSLATION_ZERO != 0 {
            (s, t)
        } else {
            (s - tu, t + tv)
        }
    } else if flags & TRANSLATION_ZERO != 0 {
        (
            -0.5 * (su_sin + su_cos - su),
            mode.offset(0.5, sv_sin - sv_cos - sv, 1.0)?,
        )
    } else {
        let sin_part = mode.offset(0.5, sin, -0.5)?;
        let cos_part = -0.5 * cos;
        (
            su * (cos_part - sin_part - tu),
            mode.offset(sv, cos_part + sin_part + tv, 1.0)?,
        )
    };
    Ok([
        [su_cos, su_sin, 0.0, s_offset],
        [-sv_sin, sv_cos, 0.0, t_offset],
    ])
}

fn xsi_rotated_rows(
    flags: u32,
    [su, sv]: [f32; 2],
    [tu, tv]: [f32; 2],
    (sin, cos): (f32, f32),
) -> Result<[[f32; 4]; 2], Error> {
    let mode = MatrixMode::Xsi;
    let [su_cos, su_sin, sv_cos, sv_sin] = [su * cos, su * sin, sv * cos, sv * sin];
    let (s_offset, t_offset) = if flags & TRANSLATION_ZERO != 0 {
        (su_sin, 1.0 - sv_cos)
    } else {
        let s = mode.offset(-su_cos, tu, su_sin)?;
        let t = mode.offset(-sv_sin, tu, -sv_cos)?;
        (
            mode.offset(-su_sin, tv, s)?,
            mode.offset(sv_cos, tv, t)? + 1.0,
        )
    };
    Ok([
        [su_cos, -su_sin, 0.0, s_offset],
        [sv_sin, sv_cos, 0.0, t_offset],
    ])
}

fn max_rotated_rows(
    flags: u32,
    [su, sv]: [f32; 2],
    [tu, tv]: [f32; 2],
    (sin, cos): (f32, f32),
) -> Result<[[f32; 4]; 2], Error> {
    let mode = MatrixMode::Max;
    let [su_cos, su_sin, sv_cos, sv_sin] = [su * cos, su * sin, sv * cos, sv * sin];
    let (s_offset, t_offset) = if flags & TRANSLATION_ZERO != 0 {
        (
            -0.5 * (su_cos + su_sin - 1.0),
            -0.5 * (-sv_sin + sv_cos - 1.0),
        )
    } else {
        let u = 0.5 + tu;
        let v = tv - 0.5;
        (
            mode.product_sum(-su_cos, u, su_sin, v)? + 0.5,
            mode.product_sum(sv_sin, u, sv_cos, v)? + 0.5,
        )
    };
    Ok([
        [su_cos, su_sin, 0.0, s_offset],
        [-sv_sin, sv_cos, 0.0, t_offset],
    ])
}

impl MatrixMode {
    pub(super) fn from_word(value: u32) -> Option<Self> {
        match value {
            0 => Some(Self::Maya),
            1 => Some(Self::Xsi),
            2 => Some(Self::Max),
            _ => None,
        }
    }
    fn axis_aligned_offsets(
        self,
        flags: u32,
        [su, sv]: [f32; 2],
        [tu, tv]: [f32; 2],
    ) -> Result<(f32, f32), Error> {
        let translation_zero = flags & TRANSLATION_ZERO != 0;
        if flags & SCALE_ONE != 0 {
            return Ok(if translation_zero {
                (0.0, 0.0)
            } else {
                (-tu, tv)
            });
        }
        if self == Self::Max {
            return if translation_zero {
                Ok((0.5 * (1.0 - su), 0.5 * (1.0 - sv)))
            } else {
                Ok((
                    self.offset(-su, 0.5 + tu, 0.5)?,
                    self.offset(sv, tv - 0.5, 0.5)?,
                ))
            };
        }
        Ok(if translation_zero {
            (0.0, 1.0 - sv)
        } else {
            (-su * tu, self.offset(sv, tv - 1.0, 1.0)?)
        })
    }

    fn product_sum(self, a: f32, b: f32, c: f32, d: f32) -> Result<f32, Error> {
        // Either of the products could fuse with the sum.
        self.offset(c, d, a * b)?;
        self.offset(a, b, c * d)
    }

    fn offset(self, factor: f32, value: f32, offset: f32) -> Result<f32, Error> {
        // Decline when contraction changes an offset at the source's
        // multiply/add boundary.
        let result = factor * value + offset;
        if result.to_bits() != factor.mul_add(value, offset).to_bits() {
            return Err(Error::UnsupportedTextureSrt(match self {
                Self::Maya => "SRT0 Maya offset rounding",
                Self::Xsi => "SRT0 XSI offset rounding",
                Self::Max => "SRT0 3ds Max offset rounding",
            }));
        }
        Ok(result)
    }
}
