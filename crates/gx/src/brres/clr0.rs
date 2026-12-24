//! CLR0 v4 tracks for authored raster channels and TEV registers.

use super::{relative, word, Archive, Error, Mdl0TevColors};
use crate::xf::Xf;
use crate::Shading;
use std::collections::HashSet;
use std::ops::Range;

const HEADER_BYTES: usize = 0x28;
const TEV_REGISTERS: usize = 7;
const FIRST_TEV_TARGET: usize = 4;
const CHANNEL_TARGETS: usize = 4;
const MATERIAL_TARGETS: usize = CHANNEL_TARGETS + TEV_REGISTERS;
const CHANNEL_RECORD_AT: usize = 0x3f0;
const CHANNEL_RECORD_BYTES: usize = 0x14;

/// Authored XF color writes for the material's active raster channels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mdl0ChannelColors {
    channels: u8,
    material: [Option<u32>; 2],
    ambient: [Option<u32>; 2],
}

impl Mdl0ChannelColors {
    /// Applies enabled color writes to XF with the caller's channel controls,
    /// lights and channel count already resolved. Scene ambient modulates
    /// channel 0 ambient. A count mismatch leaves XF unchanged.
    pub fn apply(self, xf: &mut Xf, scene_ambient: [u8; 4]) -> Result<(), Error> {
        self.validate_xf(xf)?;
        self.write(xf, scene_ambient);
        Ok(())
    }

    fn validate_xf(self, xf: &Xf) -> Result<(), Error> {
        if xf.regs[0x09] & 3 != u32::from(self.channels) {
            return Err(Error::UnsupportedColorAnimation("CLR0 XF channel count"));
        }
        Ok(())
    }

    fn write(self, xf: &mut Xf, scene_ambient: [u8; 4]) {
        for (channel, (material, ambient)) in
            self.material.into_iter().zip(self.ambient).enumerate()
        {
            if let Some(material) = material {
                xf.write(0x100c + channel as u32, material);
            }
            if let Some(ambient) = ambient {
                let ambient = if channel == 0 {
                    let rgba = ambient.to_be_bytes();
                    // Round the SDK's per-byte product to the nearest byte.
                    u32::from_be_bytes(std::array::from_fn(|i| {
                        ((u16::from(scene_ambient[i]) * u16::from(rgba[i]) + 127) / 255) as u8
                    }))
                } else {
                    ambient
                };
                xf.write(0x100a + channel as u32, ambient);
            }
        }
    }

    fn from_material(bytes: &[u8], changes: &[Option<ColorPatch>]) -> Result<Self, Error> {
        let channels = bytes[0x15];
        if !matches!(channels, 1 | 2) {
            return Err(Error::UnsupportedMaterial("MDL0 channel color count"));
        }
        let mut colors = Self {
            channels,
            material: [None; 2],
            ambient: [None; 2],
        };
        for channel in 0..usize::from(channels) {
            let at = CHANNEL_RECORD_AT + channel * CHANNEL_RECORD_BYTES;
            let record = bytes
                .get(at..at + CHANNEL_RECORD_BYTES)
                .ok_or(Error::Malformed)?;
            let flags = word(record, 0);
            if flags & !0x3f != 0 {
                return Err(Error::UnsupportedMaterial("MDL0 channel color flags"));
            }
            // The SDK publishes the whole RGBA word when either component
            // flag is enabled, and does not publish when both are disabled.
            let mat = word(record, 4);
            let amb = word(record, 8);
            colors.material[channel] =
                (flags & 3 != 0).then(|| changes[channel].map_or(mat, |patch| patch.merge(mat)));
            colors.ambient[channel] = (flags & 12 != 0)
                .then(|| changes[channel + 2].map_or(amb, |patch| patch.merge(amb)));
        }
        Ok(colors)
    }
}

/// Combined authored XF raster colors and initial TEV colors for one material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mdl0MaterialColors {
    channels: Mdl0ChannelColors,
    tev: Mdl0TevColors,
}

impl Mdl0MaterialColors {
    /// Applies the sampled material colors with caller-owned XF controls,
    /// lights, scene ambient and draw state. The XF channel count and full
    /// incoming BP mask must both match before either state is changed.
    pub fn apply(
        self,
        xf: &mut Xf,
        scene_ambient: [u8; 4],
        incoming_bp_mask: u32,
        shading: &mut Shading,
    ) -> Result<(), Error> {
        self.channels.validate_xf(xf)?;
        self.tev.apply(incoming_bp_mask, shading)?;
        self.channels.write(xf, scene_ambient);
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub(super) struct ColorPatch {
    pub(super) preserve: u32,
    pub(super) rgba: u32,
}

impl ColorPatch {
    fn merge(self, base: u32) -> u32 {
        (base & self.preserve) | self.rgba
    }

    fn apply(self, words: &mut Option<[u32; 2]>, konst: bool) {
        let base = words.map_or(0x0000_00ff, |[ra, bg]| {
            // NW4R fetches the unsigned bytes even from an ordinary S10
            // register, then rewrites that target using its byte setter.
            u32::from_be_bytes([ra as u8, (bg >> 12) as u8, bg as u8, (ra >> 12) as u8])
        });
        let [r, g, b, a] = self.merge(base).to_be_bytes().map(u32::from);
        let kind = u32::from(konst) << 23;
        *words = Some([kind | r | (a << 12), kind | b | (g << 12)]);
    }
}

fn patch_tev_colors(colors: &mut Mdl0TevColors, changes: &[Option<ColorPatch>]) {
    for (slot, &patch) in changes.iter().enumerate() {
        if let Some(patch) = patch {
            if slot < colors.color.len() {
                patch.apply(&mut colors.color[slot], false);
            } else {
                patch.apply(&mut colors.konst[slot - colors.color.len()], true);
            }
        }
    }
}

enum ColorTrack<'a> {
    Constant(u32),
    Frames(&'a [u8]),
}

impl ColorTrack<'_> {
    fn sample(&self, frame: f32) -> u32 {
        let data = match self {
            Self::Constant(rgba) => return *rgba,
            Self::Frames(data) => data,
        };
        let left = frame as usize;
        let start = word(data, left * 4);
        let fraction = frame - left as f32;
        if fraction == 0.0 {
            return start;
        }
        let start = start.to_be_bytes();
        let end = word(data, (left + 1) * 4).to_be_bytes();
        let ratio = (fraction * 32768.0) as i32;
        u32::from_be_bytes(std::array::from_fn(|i| {
            let left = i32::from(start[i]);
            let right = i32::from(end[i]);
            (left + (((right - left) * ratio) >> 15)) as u8
        }))
    }
}

impl<'a> Archive<'a> {
    /// Samples an exact raw-named CLR0 v4 clip over an MDL0 v11 material's
    /// authored C0–C2 and K0–K3 registers. The caller supplies a finite frame
    /// after playback policy. Values outside the clip hold the endpoints.
    /// An unbound material retains the authored colors. A missing clip,
    /// model or material returns `Ok(None)`.
    pub fn mdl0_clr0_tev_colors(
        &self,
        model_name: &[u8],
        material_name: &[u8],
        animations: &Archive<'_>,
        animation_name: &[u8],
        frame: f32,
    ) -> Result<Option<Mdl0TevColors>, Error> {
        let Some(changes) = animations.sample_clr0::<TEV_REGISTERS>(
            animation_name,
            material_name,
            frame,
            FIRST_TEV_TARGET,
        )?
        else {
            return Ok(None);
        };
        let Some(mut colors) = self.mdl0_tev_colors(model_name, material_name)? else {
            return Ok(None);
        };
        patch_tev_colors(&mut colors, &changes);
        Ok(Some(colors))
    }

    /// Samples a raster-only CLR0 v4 clip over the named MDL0 v11 material's
    /// authored channel colors. The caller supplies a finite frame after
    /// playback policy. Untargeted channels keep authored colors and disabled
    /// writes leave the incoming XF registers intact. Missing names return
    /// `Ok(None)`.
    pub fn mdl0_clr0_channel_colors(
        &self,
        model_name: &[u8],
        material_name: &[u8],
        animations: &Archive<'_>,
        animation_name: &[u8],
        frame: f32,
    ) -> Result<Option<Mdl0ChannelColors>, Error> {
        let Some(changes) =
            animations.sample_clr0::<CHANNEL_TARGETS>(animation_name, material_name, frame, 0)?
        else {
            return Ok(None);
        };
        let Some(material) = self.mdl0_material(model_name, material_name)? else {
            return Ok(None);
        };
        Mdl0ChannelColors::from_material(material.bytes, &changes).map(Some)
    }

    /// Samples one exact raw-named CLR0 v4 clip over the authored raster and
    /// TEV colors of a named MDL0 v11 material with one or two raster channels.
    /// The caller supplies a finite frame after playback policy. A missing
    /// name returns `Ok(None)` and an unbound material keeps authored colors.
    /// Both color blocks must be valid before this returns a recipe.
    pub fn mdl0_clr0_material_colors(
        &self,
        model_name: &[u8],
        material_name: &[u8],
        animations: &Archive<'_>,
        animation_name: &[u8],
        frame: f32,
    ) -> Result<Option<Mdl0MaterialColors>, Error> {
        let Some(changes) =
            animations.sample_clr0::<MATERIAL_TARGETS>(animation_name, material_name, frame, 0)?
        else {
            return Ok(None);
        };
        let Some(material) = self.mdl0_material(model_name, material_name)? else {
            return Ok(None);
        };
        let (channels, tev) = changes.split_at(CHANNEL_TARGETS);
        let channels = Mdl0ChannelColors::from_material(material.bytes, channels)?;
        let mut tev_colors = Mdl0TevColors::from_material(&material)?;
        patch_tev_colors(&mut tev_colors, tev);
        Ok(Some(Mdl0MaterialColors {
            channels,
            tev: tev_colors,
        }))
    }

    pub(super) fn sample_clr0<const TARGETS: usize>(
        &self,
        animation_name: &[u8],
        material_name: &[u8],
        frame: f32,
        first_target: usize,
    ) -> Result<Option<[Option<ColorPatch>; TARGETS]>, Error> {
        let Some(clip) = self
            .color_animations
            .iter()
            .find(|clip| clip.name == animation_name)
        else {
            return Ok(None);
        };
        let bytes = clip.payload(b"CLR0")?;
        let version = word(bytes, 8);
        if version != 4 {
            return Err(Error::UnsupportedColorAnimationVersion(version));
        }
        if !frame.is_finite() {
            return Err(Error::UnsupportedColorAnimation("CLR0 frame"));
        }
        let header = bytes
            .first_chunk::<HEADER_BYTES>()
            .ok_or(Error::Malformed)?;
        let (frame_count, directory) = self.animation_dictionary(
            clip,
            bytes,
            header,
            0x24,
            Error::UnsupportedColorAnimation("CLR0 policy or user data"),
        )?;
        let frame = frame.clamp(0.0, f32::from(frame_count));
        let frame_bytes = (usize::from(frame_count) + 1) * 4;
        let mut names = HashSet::new();
        let mut spans = vec![directory.span()];
        // Materials may share one color table.
        let mut tables = Vec::new();
        let mut patches = [None; TARGETS];
        let allowed = ((1 << (2 * TARGETS)) - 1) << (2 * first_target);
        for entry in directory.entries() {
            let (name, at) = self.animation_track(clip, bytes, &directory, entry, &mut names)?;
            let flags = word(&bytes[span(bytes, at, 8)?], 4);
            if flags & !allowed != 0 {
                return Err(Error::UnsupportedColorAnimation("CLR0 target register"));
            }
            let mut record_at = at + 8;
            for (slot, selected) in patches.iter_mut().enumerate() {
                let flags = (flags >> ((slot + first_target) * 2)) & 3;
                if flags == 0 {
                    continue;
                }
                let record = &bytes[span(bytes, record_at, 8)?];
                let preserve = word(record, 0);
                let color = word(record, 4);
                let sample = match flags {
                    1 => {
                        let data_at = relative(record_at + 4, color).ok_or(Error::Malformed)?;
                        let colors = span(bytes, data_at, frame_bytes)?;
                        tables.push(colors.clone());
                        ColorTrack::Frames(&bytes[colors])
                    }
                    3 => ColorTrack::Constant(color),
                    _ => return Err(Error::UnsupportedColorAnimation("CLR0 track flags")),
                };
                if name == material_name {
                    *selected = Some(ColorPatch {
                        preserve,
                        rgba: sample.sample(frame),
                    });
                }
                record_at += 8;
            }
            spans.push(at..record_at);
        }
        tables.sort_unstable_by_key(|range| (range.start, range.end));
        tables.dedup();
        spans.append(&mut tables);
        spans.sort_unstable_by_key(|range| range.start);
        if spans.windows(2).any(|pair| pair[0].end > pair[1].start) {
            return Err(Error::OverlappingMembers);
        }
        Ok(Some(patches))
    }
}

fn span(bytes: &[u8], at: usize, len: usize) -> Result<Range<usize>, Error> {
    let end = at.checked_add(len).ok_or(Error::Malformed)?;
    if at < HEADER_BYTES || !at.is_multiple_of(4) || end > bytes.len() {
        return Err(Error::Malformed);
    }
    Ok(at..end)
}
