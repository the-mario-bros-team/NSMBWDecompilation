//! Pane and material animation from a big-endian version 8 or 10 RLAN resource.

use super::{
    float_at, texture_srt_transform, u16_at, u32_at, Error, ModulateMaterial, Pane, Picture,
    PictureLayout, RegisterColor, TextureTransform, RESOURCE_QUAD_CORNERS, TEV_COLOR_COMPONENTS,
};
use crate::u8_archive;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const PANE_NAME_BYTES: usize = 16;
pub(super) const MATERIAL_NAME_BYTES: usize = 20;
type PaneName = [u8; PANE_NAME_BYTES];
type MaterialName = [u8; MATERIAL_NAME_BYTES];
type HermiteCurve = Vec<Key<[f32; 2]>>;
// X/Y translation, Z rotation, X/Y scale.
const POSE_TARGETS: [u8; 5] = [0, 1, 5, 6, 7];
const PANE_ALPHA_TARGET: u8 = 16;

/// A single `pai1` clip with 2D pane tracks and an optional material
/// texture transform, texture pattern, or material color track.
/// Sampling uses the caller's absolute frame and clamps each track at its
/// endpoints. It does not advance a playhead or wrap a looping clip.
pub struct PictureAnimation {
    frame_count: u16,
    panes: BTreeMap<PaneName, PaneTracks>,
    material: Option<MaterialTracks>,
    pattern_names: Vec<Box<[u8]>>,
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
    pose: [Option<HermiteCurve>; POSE_TARGETS.len()],
    size: [Option<HermiteCurve>; 2],
    alpha: Option<HermiteCurve>,
    corner_colors: BTreeMap<u8, HermiteCurve>,
    visibility: Option<Vec<Key<u16>>>,
}

struct MaterialTracks {
    name: MaterialName,
    kind: MaterialTrack,
}

enum MaterialTrack {
    Srt([Option<HermiteCurve>; 5]),
    Pattern(Vec<Key<u16>>),
    Color(BTreeMap<u8, HermiteCurve>),
}

#[derive(Clone, Copy)]
pub(super) struct MaterialColorSample {
    pub material: u16,
    pub register_color: Option<RegisterColor>,
    pub c1: Option<[u32; 2]>,
    pub konst: Option<[u32; 8]>,
}

#[derive(Default)]
pub(super) struct PaneSample {
    pub pose: [Option<f32>; POSE_TARGETS.len()],
    pub size: [Option<f32>; 2],
    pub alpha: Option<u8>,
    pub corner_colors: Option<[[Option<u8>; 4]; 4]>,
    pub visible: Option<bool>,
}

/// The SDK compares the first 16 bytes as a bounded C string for panes.
pub(super) fn pane_name(bytes: &[u8]) -> PaneName {
    fixed_name(bytes)
}

/// The SDK uses a separate 20-byte comparison for material instances.
pub(super) fn material_name(bytes: &[u8]) -> MaterialName {
    fixed_name(bytes)
}

fn fixed_name<const N: usize>(bytes: &[u8]) -> [u8; N] {
    let mut name = [0; N];
    let bytes = &bytes[..bytes.len().min(N)];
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

    /// Version 10 may name its part of the timeline and its pane groups in a
    /// `pat1` block, which sampling does not need, and may give two keys one
    /// frame: a jump.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < 36
            || &bytes[..6] != b"RLAN\xfe\xff"
            || !super::SUPPORTED_VERSIONS.contains(&u16_at(bytes, 6))
            || u32_at(bytes, 8) as usize != bytes.len()
            || u16_at(bytes, 12) != 16
        {
            return Err(Error::InvalidAnimationHeader);
        }
        let v10 = u16_at(bytes, 6) == 10;
        let mut at = 16;
        let mut blocks = u16_at(bytes, 14);
        if v10 && blocks == 2 && &bytes[at..at + 4] == b"pat1" {
            let size = u32_at(bytes, at + 4) as usize;
            if size < 8 || size > bytes.len() - at {
                return Err(Error::MalformedAnimation { offset: at });
            }
            at += size;
            blocks = 1;
        }
        let block = &bytes[at..];
        if blocks != 1 || !block.starts_with(b"pai1") {
            return Err(Error::UnsupportedAnimation { offset: at });
        }
        if block.len() < 20 || u32_at(block, 4) as usize != block.len() || block[10] > 1 {
            return Err(Error::MalformedAnimation { offset: at });
        }
        let frame_count = u16_at(block, 8);
        let table = u32_at(block, 16) as usize;
        let file_count = usize::from(u16_at(block, 12));
        let count = usize::from(u16_at(block, 14));
        let mut panes = BTreeMap::new();
        let mut material = None;
        for (at, content) in records(block, at, 20, table, count)? {
            if content.len() < 24 || content[0] == 0 {
                return Err(Error::MalformedAnimation { offset: at });
            }
            match content[21] {
                0 => {
                    let name = pane_name(content);
                    let tracks = PaneTracks::parse(content, at, v10)?;
                    if panes.insert(name, tracks).is_some() {
                        return Err(Error::AmbiguousAnimationPane(name));
                    }
                }
                1 if material.is_none() => {
                    material = Some(MaterialTracks::parse(content, at, v10)?);
                }
                _ => return Err(Error::UnsupportedAnimation { offset: at }),
            }
        }
        let pattern_names = if let Some(MaterialTrack::Pattern(keys)) =
            material.as_ref().map(|track| &track.kind)
        {
            if file_count == 0 || keys.iter().any(|key| usize::from(key.value) >= file_count) {
                return Err(Error::MalformedAnimation { offset: at });
            }
            pattern_names(block, table, file_count, at)?
        } else {
            if file_count != 0 {
                return Err(Error::UnsupportedAnimation { offset: at });
            }
            Vec::new()
        };
        Ok(Self {
            frame_count,
            panes,
            material,
            pattern_names,
        })
    }

    pub fn frame_count(&self) -> u16 {
        self.frame_count
    }

    pub(super) fn sample(&self, frame: f32, panes: &[Pane]) -> Result<Vec<PaneSample>, Error> {
        if !frame.is_finite() {
            return Err(Error::InvalidAnimationFrame);
        }
        let mut samples = Vec::with_capacity(panes.len());
        self.bind_panes(panes, |tracks| {
            let mut sample = PaneSample::default();
            if let Some(tracks) = tracks {
                for (output, track) in sample.pose.iter_mut().zip(&tracks.pose) {
                    if let Some(keys) = track {
                        *output = Some(sample_hermite(keys, frame)?);
                    }
                }
                for (output, track) in sample.size.iter_mut().zip(&tracks.size) {
                    if let Some(keys) = track {
                        let value = sample_hermite(keys, frame)?;
                        if value < 0.0 {
                            return Err(Error::InvalidAnimationFrame);
                        }
                        *output = Some(value);
                    }
                }
                if let Some(keys) = &tracks.alpha {
                    sample.alpha = Some(color_byte(keys, frame)?);
                }
                if !tracks.corner_colors.is_empty() {
                    let mut colors = [[None; 4]; 4];
                    for (&target, keys) in &tracks.corner_colors {
                        let target = usize::from(target);
                        let corner = RESOURCE_QUAD_CORNERS[target / 4];
                        colors[corner][target % 4] = Some(color_byte(keys, frame)?);
                    }
                    sample.corner_colors = Some(colors);
                }
                sample.visible = tracks
                    .visibility
                    .as_ref()
                    .map(|keys| step(keys, frame) != 0);
            }
            samples.push(sample);
            Ok(())
        })?;
        Ok(samples)
    }

    fn bind_panes(
        &self,
        panes: &[Pane],
        mut apply: impl FnMut(Option<&PaneTracks>) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut bound = BTreeSet::new();
        for pane in panes {
            let tracks = self.panes.get(&pane.name);
            if let Some(tracks) = tracks {
                if !bound.insert(pane.name) {
                    return Err(Error::AmbiguousAnimationPane(pane.name));
                }
                // Tracks for a text pane's surface have nothing to change.
                let surface_tracks = pane.text.is_none()
                    && (tracks.size.iter().any(Option::is_some)
                        || !tracks.corner_colors.is_empty());
                if surface_tracks
                    && !pane.picture.as_ref().is_some_and(|picture| {
                        // One-frame windows expand to the same four strips.
                        picture
                            .window
                            .as_ref()
                            .is_none_or(|window| window.frames.len() == 4)
                    })
                {
                    return Err(Error::UnsupportedAnimationPane(pane.name));
                }
            }
            apply(tracks)?;
        }
        if bound.len() != self.panes.len() {
            let name = *self
                .panes
                .keys()
                .find(|name| !bound.contains(*name))
                .unwrap();
            return Err(Error::MissingAnimationPane(name));
        }
        Ok(())
    }

    pub(super) fn sample_texture_transform(
        &self,
        frame: f32,
        layout: &PictureLayout,
    ) -> Result<Option<(u16, TextureTransform)>, Error> {
        let Some(track) = &self.material else {
            return Ok(None);
        };
        let MaterialTrack::Srt(curves) = &track.kind else {
            return Ok(None);
        };
        let (index, recipe, _) = material_instance(layout, track.name)?;
        let mut elements = recipe
            .source
            .texture()
            .and_then(|texture| texture.srt)
            .ok_or(Error::UnsupportedAnimationMaterial(track.name))?
            .elements;
        for (element, curve) in elements.iter_mut().zip(curves) {
            if let Some(keys) = curve {
                *element = sample_hermite(keys, frame)?;
            }
        }
        let rows = texture_srt_transform(elements).ok_or(Error::InvalidAnimationFrame)?;
        Ok(Some((index, rows)))
    }

    pub(super) fn sample_material_color(
        &self,
        frame: f32,
        layout: &PictureLayout,
    ) -> Result<Option<MaterialColorSample>, Error> {
        let Some(track) = &self.material else {
            return Ok(None);
        };
        let MaterialTrack::Color(curves) = &track.kind else {
            return Ok(None);
        };
        let (material, recipe, _) = material_instance(layout, track.name)?;
        let mut register_color = recipe.register_color;
        let mut c1 = recipe.c1;
        let mut konst = recipe.konst;
        let unsupported = Error::UnsupportedAnimationMaterial(track.name);
        for (&element, keys) in curves {
            // NW4R adds half before an unscaled signed-halfword store.
            let value = (sample_hermite(keys, frame)? + 0.5).trunc();
            match element {
                0..=3 if recipe.authored_register_color => {
                    let channel = register_color
                        .as_mut()
                        .and_then(|color| color.channel_mut(usize::from(element)))
                        .ok_or(unsupported)?;
                    *channel = value as u8;
                }
                8..=11 => {
                    let words = c1.as_mut().ok_or(unsupported)?;
                    if !(-1024.0..=1023.0).contains(&value) {
                        return Err(Error::InvalidAnimationFrame);
                    }
                    let (word, shift) = TEV_COLOR_COMPONENTS[usize::from(element - 8)];
                    let bits = (value as i16 as u32) & 0x7ff;
                    words[word] = (words[word] & !(0x7ff << shift)) | (bits << shift);
                }
                16..=31 => {
                    let konst = konst.as_mut().ok_or(unsupported)?;
                    if !konst.set_animated_channel(element - 16, value as u8) {
                        return Err(unsupported);
                    }
                }
                _ => return Err(unsupported),
            }
        }
        Ok(Some(MaterialColorSample {
            material,
            register_color,
            c1,
            konst: konst.map(|state| state.registers),
        }))
    }

    pub(super) fn pattern_binding(
        &self,
        layout: &PictureLayout,
    ) -> Result<(u16, MaterialName), Error> {
        let Some(track) = &self.material else {
            return Err(Error::UnboundAnimationPattern);
        };
        if !matches!(track.kind, MaterialTrack::Pattern(_)) {
            return Err(Error::UnboundAnimationPattern);
        }
        self.bind_panes(&layout.panes, |_| Ok(()))?;
        let (index, _, picture) = material_instance(layout, track.name)?;
        if picture.uv.is_none() {
            return Err(Error::MissingPictureUv(index));
        }
        Ok((index, track.name))
    }

    pub(super) fn pattern_names(&self) -> &[Box<[u8]>] {
        &self.pattern_names
    }

    pub(super) fn pattern_index(&self, frame: f32) -> Option<u16> {
        match &self.material.as_ref()?.kind {
            MaterialTrack::Pattern(keys) => Some(step(keys, frame)),
            MaterialTrack::Srt(_) | MaterialTrack::Color(_) => None,
        }
    }
}

fn material_instance(
    layout: &PictureLayout,
    name: MaterialName,
) -> Result<(u16, &ModulateMaterial, &Picture), Error> {
    let missing = Error::MissingAnimationMaterial(name);
    let ambiguous = Error::AmbiguousAnimationMaterial(name);
    let mut matches = layout
        .materials
        .iter()
        .enumerate()
        .filter_map(|(index, recipe)| {
            let recipe = recipe.as_ref().ok()?;
            (recipe.name == name).then_some((index as u16, recipe))
        });
    let (index, recipe) = matches.next().ok_or(missing)?;
    if matches.next().is_some() {
        return Err(ambiguous);
    }
    // NW4R binds a material instance. Pictures sharing a resource record
    // still own separate instances, and window frame binding is distinct.
    let mut found = None;
    for picture in layout.panes.iter().filter_map(|pane| pane.picture.as_ref()) {
        if let Some(window) = &picture.window {
            if picture.material == index || window.frames.iter().any(|item| item.material == index)
            {
                return Err(Error::UnsupportedAnimationMaterial(name));
            }
        } else if picture.material == index {
            if found.replace(picture).is_some() {
                return Err(ambiguous);
            }
        }
    }
    Ok((index, recipe, found.ok_or(missing)?))
}

fn pattern_names(
    block: &[u8],
    content_table: usize,
    count: usize,
    base: usize,
) -> Result<Vec<Box<[u8]>>, Error> {
    let malformed = Error::MalformedAnimation { offset: base };
    // NW4R GetStrTableStr offsets are relative to the string pointer table.
    let names = block.get(20..content_table).ok_or(malformed)?;
    let table_len = count * 4;
    names
        .get(..table_len)
        .ok_or(malformed)?
        .as_chunks::<4>()
        .0
        .iter()
        .map(|offset| {
            let start = u32_at(offset, 0) as usize;
            if start < table_len {
                return Err(malformed);
            }
            let tail = names.get(start..).ok_or(malformed)?;
            let end = tail.iter().position(|&byte| byte == 0).ok_or(malformed)?;
            if end == 0 || tail[..end].contains(&b'/') {
                return Err(malformed);
            }
            Ok(tail[..end].into())
        })
        .collect()
}

impl MaterialTracks {
    fn parse(bytes: &[u8], base: usize, jumps: bool) -> Result<Self, Error> {
        let categories = records(bytes, base, 24, 24, usize::from(bytes[20]))?;
        let [(at, info)] = categories.as_slice() else {
            return Err(Error::UnsupportedAnimation { offset: base });
        };
        if info.len() < 8 {
            return Err(Error::MalformedAnimation { offset: *at });
        }
        let name = material_name(bytes);
        if !matches!(&info[..4], b"RLTS" | b"RLTP" | b"RLMC") {
            return Err(Error::UnsupportedAnimation { offset: *at });
        }
        let targets = records(info, *at, 8, 8, usize::from(info[4]))?;
        if &info[..4] == b"RLTP" {
            let [(at, target)] = targets.as_slice() else {
                return Err(Error::UnsupportedAnimation { offset: *at });
            };
            if target.len() < 12 {
                return Err(Error::MalformedAnimation { offset: *at });
            }
            if target[..3] != [0, 0, 1] {
                return Err(Error::UnsupportedAnimation { offset: *at });
            }
            return Ok(Self {
                name,
                kind: MaterialTrack::Pattern(keys::<8, _>(target, *at, jumps, |key| {
                    Some(u16_at(key, 4))
                })?),
            });
        }
        if &info[..4] == b"RLMC" {
            let mut channels = BTreeMap::new();
            for (at, target) in targets {
                if target.len() < 12 {
                    return Err(Error::MalformedAnimation { offset: at });
                }
                let element = target[1];
                if target[2] != 2
                    || !matches!(element, 0..=3 | 8..=11 | 16..=31)
                    || channels.contains_key(&element)
                {
                    return Err(Error::UnsupportedAnimation { offset: at });
                }
                // Material color is addressed by element; the target ID is unused.
                channels.insert(element, hermite_keys(target, at, jumps)?);
            }
            return Ok(Self {
                name,
                kind: MaterialTrack::Color(channels),
            });
        }
        let mut srt: [Option<HermiteCurve>; 5] = Default::default();
        for (at, target) in targets {
            if target.len() < 12 {
                return Err(Error::MalformedAnimation { offset: at });
            }
            let (slot, element, curve) = (target[0], target[1], target[2]);
            if slot != 0 || !matches!(element, 0 | 1 | 3 | 4) || curve != 2 {
                return Err(Error::UnsupportedAnimation { offset: at });
            }
            let track = &mut srt[usize::from(element)];
            if track.is_some() {
                return Err(Error::UnsupportedAnimation { offset: at });
            }
            *track = Some(hermite_keys(target, at, jumps)?);
        }
        Ok(Self {
            name,
            kind: MaterialTrack::Srt(srt),
        })
    }
}

impl PaneTracks {
    fn parse(bytes: &[u8], base: usize, jumps: bool) -> Result<Self, Error> {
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
                    (b"RLPA", element, 2) => {
                        let unsupported = Error::UnsupportedAnimation { offset: at };
                        let track = if matches!(element, 8 | 9) {
                            &mut tracks.size[usize::from(element - 8)]
                        } else {
                            let index = POSE_TARGETS
                                .iter()
                                .position(|&id| id == element)
                                .ok_or(unsupported)?;
                            &mut tracks.pose[index]
                        };
                        if track.is_some() {
                            return Err(unsupported);
                        }
                        *track = Some(hermite_keys(target, at, jumps)?);
                    }
                    (b"RLVC", PANE_ALPHA_TARGET, 2) if tracks.alpha.is_none() => {
                        tracks.alpha = Some(hermite_keys(target, at, jumps)?);
                    }
                    (b"RLVC", channel @ 0..=15, 2)
                        if !tracks.corner_colors.contains_key(&channel) =>
                    {
                        tracks
                            .corner_colors
                            .insert(channel, hermite_keys(target, at, jumps)?);
                    }
                    (b"RLVI", 0, 1) if tracks.visibility.is_none() => {
                        tracks.visibility =
                            Some(keys::<8, _>(target, at, jumps, |key| Some(u16_at(key, 4)))?);
                    }
                    _ => return Err(Error::UnsupportedAnimation { offset: at }),
                }
            }
        }
        Ok(tracks)
    }
}

fn hermite_keys(target: &[u8], at: usize, jumps: bool) -> Result<HermiteCurve, Error> {
    keys::<12, _>(target, at, jumps, |key| {
        let value = [float_at(key, 4), float_at(key, 8)];
        value.into_iter().all(f32::is_finite).then_some(value)
    })
}

fn sample_hermite(keys: &[Key<[f32; 2]>], frame: f32) -> Result<f32, Error> {
    let value = hermite(keys, frame);
    value
        .is_finite()
        .then_some(value)
        .ok_or(Error::InvalidAnimationFrame)
}

fn color_byte(keys: &[Key<[f32; 2]>], frame: f32) -> Result<u8, Error> {
    // NW4R adds half, then uses an unscaled GQR2 U8 store which truncates
    // toward zero and saturates at the byte endpoints.
    Ok((sample_hermite(keys, frame)? + 0.5) as u8)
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
    jumps: bool,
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
        if !frame.is_finite() || frame < previous || (!jumps && frame == previous) {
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
        // On a doubled key the later value holds.
        return match keys.get(upper + 1) {
            Some(next) if next.frame == right.frame => next.value[0],
            _ => v1,
        };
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

fn step(keys: &[Key<u16>], frame: f32) -> u16 {
    let last = keys.len() - 1;
    if frame <= keys[0].frame {
        return keys[0].value;
    }
    if frame >= keys[last].frame {
        return keys[last].value;
    }
    let upper = keys.partition_point(|key| key.frame <= frame);
    let selected = if near_key(frame, keys[upper].frame) {
        upper
    } else {
        upper - 1
    };
    keys[selected].value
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
        assert_eq!(step(&visibility, 1.998), 1);
        assert_eq!(step(&visibility, 1.9995), 0);
        assert_eq!(step(&visibility, 2.0), 0);
        assert_eq!(step(&visibility, 3.9995), 3);
        assert_eq!(step(&visibility, 5.0), 3);
    }

    #[test]
    fn version_10_allows_a_tag_block_and_two_keys_on_one_frame() {
        let words =
            |values: &[u32]| -> Vec<u8> { values.iter().flat_map(|v| v.to_be_bytes()).collect() };
        let block = |tag: &[u8; 4], body: &[u8]| -> Vec<u8> {
            let size = (8 + body.len()) as u32;
            [&tag[..], &size.to_be_bytes(), body].concat()
        };
        let keys: Vec<u8> = [[0.0f32, 0.0], [5.0, 10.0], [5.0, 20.0], [10.0, 20.0]]
            .iter()
            .flat_map(|&[frame, value]| [frame, value, 0.0])
            .flat_map(f32::to_be_bytes)
            .collect();
        let target = [&[0, 0, 2, 0, 0, 4, 0, 0, 0, 0, 0, 12][..], &keys].concat();
        let info = [&b"RLPA\x01\0\0\0"[..], &words(&[12]), &target].concat();
        let mut content = b"root".to_vec();
        content.resize(20, 0);
        content.extend([1, 0, 0, 0]);
        content.extend(words(&[28]));
        content.extend(info);
        let pai1 = [&[0, 10, 0, 0, 0, 0, 0, 1][..], &words(&[20, 24]), &content].concat();
        let file = |version: u8, blocks: &[Vec<u8>]| -> Vec<u8> {
            let body = blocks.concat();
            let mut file = b"RLAN\xfe\xff\0".to_vec();
            file.push(version);
            file.extend(words(&[16 + body.len() as u32]));
            file.extend([0, 16, 0, blocks.len() as u8]);
            file.extend(body);
            file
        };
        let tagged = [block(b"pat1", &[0; 20]), block(b"pai1", &pai1)];
        let clip = PictureAnimation::parse(&file(10, &tagged)).unwrap();
        let curve = clip.panes[&pane_name(b"root")].pose[0].as_ref().unwrap();
        assert_eq!(hermite(curve, 4.9995), 20.0);
        assert_eq!(hermite(curve, 5.0), 20.0);
        assert!(hermite(curve, 4.0) < 10.0);
        assert!(matches!(
            PictureAnimation::parse(&file(8, &tagged)),
            Err(Error::UnsupportedAnimation { .. })
        ));
        assert!(matches!(
            PictureAnimation::parse(&file(8, &tagged[1..])),
            Err(Error::MalformedAnimation { .. })
        ));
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
            keys::<8, _>(&key, 64, false, |_| Some(true)),
            Err(Error::MalformedAnimation { offset: 64 })
        ));
    }
}
