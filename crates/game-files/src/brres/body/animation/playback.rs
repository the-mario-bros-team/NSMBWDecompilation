//! Owned animation tracks for one resource name. A model can use several
//! kinds of animation with the same name, each with its own frame clock.
use super::super::Sampler;
use crate::Error;
pub use gx::brres::{Archive, BonePose, TextureSrtValue};
use gx::brres::{Chr0, Clr0, Pat0, Srt0, Vis0};

#[derive(Debug, Default)]
pub struct Clip {
    bones: Option<Chr0>,
    colors: Option<Clr0>,
    patterns: Option<Pat0>,
    transforms: Option<Srt0>,
    visibility: Option<Vis0>,
}

fn frame(time: f32, end: u16, looping: bool) -> Option<f32> {
    if !time.is_finite() {
        return None;
    }
    let end = f32::from(end);
    Some(if looping && end > 0.0 {
        time.rem_euclid(end)
    } else {
        time.clamp(0.0, end)
    })
}

impl Clip {
    /// Parse the archive once with [Archive::parse], then load each desired
    /// name. The clip can outlive the archive. A missing name returns None.
    pub fn load(archive: &Archive<'_>, name: &[u8]) -> Result<Option<Self>, Error> {
        let bad = |e| Error(format!("BRRES animation {name:?}: {e:?}"));
        let clip = Self {
            bones: archive.load_chr0(name).map_err(bad)?,
            colors: archive.load_clr0(name).map_err(bad)?,
            patterns: archive.load_pat0(name).map_err(bad)?,
            transforms: archive.load_srt0(name).map_err(bad)?,
            visibility: archive.load_vis0(name).map_err(bad)?,
        };
        Ok((clip.bones.is_some()
            || clip.colors.is_some()
            || clip.patterns.is_some()
            || clip.transforms.is_some()
            || clip.visibility.is_some())
        .then_some(clip))
    }

    /// Local XYZ scale, Euler rotation in degrees and translation. Keep the
    /// MDL0 bind pose for joints without a track.
    pub fn bone(&self, joint: &[u8], time: f32) -> Option<BonePose> {
        let clip = self.bones.as_ref()?;
        let node = clip.nodes.iter().find(|n| &*n.name == joint)?;
        Some(node.sample(frame(time, clip.frame_count, clip.looped)?))
    }

    pub fn visible(&self, joint: &[u8], time: f32) -> Option<bool> {
        let clip = self.visibility.as_ref()?;
        let node = clip.nodes.iter().find(|n| &*n.name == joint)?;
        Some(
            node.visible
                .sample(frame(time, clip.frame_count, clip.looped)?),
        )
    }

    /// Apply the CLR0 keep mask to a material's original RGBA register.
    pub fn color(
        &self,
        material: &[u8],
        register: usize,
        base: [u8; 4],
        time: f32,
    ) -> Option<[u8; 4]> {
        let clip = self.colors.as_ref()?;
        let mat = clip.materials.iter().find(|m| &*m.name == material)?;
        let target = mat.targets.get(register)?.as_ref()?;
        let value = target
            .color
            .sample(frame(time, clip.frame_count, clip.looped)?);
        Some(((u32::from_be_bytes(base) & target.keep) | u32::from_be_bytes(value)).to_be_bytes())
    }

    /// Resolve the PAT0 slot for this MDL0 sampler. Unchanged names and
    /// filter settings survive. Pass the result to [Sampler::rgba].
    pub fn pattern<'a>(
        &'a self,
        material: &[u8],
        mut sampler: Sampler<'a>,
        time: f32,
    ) -> Option<Sampler<'a>> {
        let clip = self.patterns.as_ref()?;
        let mat = clip.materials.iter().find(|m| &*m.name == material)?;
        let slot = mat.slots.get(sampler.map as usize)?.as_ref()?;
        let key = slot.sample(frame(time, clip.frame_count, clip.looped)?);
        if slot.swaps_texture {
            sampler.texture = clip.textures.get(usize::from(key.texture))?;
        }
        if slot.swaps_palette {
            sampler.palette = Some(clip.palettes.get(usize::from(key.palette))?);
        }
        Some(sampler)
    }

    /// Slots 0..=7 are texture matrices and 8..=10 indirect matrices.
    pub fn transform(&self, material: &[u8], slot: usize, time: f32) -> Option<TextureSrtValue> {
        let clip = self.transforms.as_ref()?;
        let mat = clip.materials.iter().find(|m| &*m.name == material)?;
        let matrix = if slot < mat.textures.len() {
            &mat.textures[slot]
        } else {
            mat.indirect.get(slot - mat.textures.len())?
        };
        Some(
            matrix
                .as_ref()?
                .sample(frame(time, clip.frame_count, clip.looped)?),
        )
    }
}

#[cfg(test)]
mod tests;
