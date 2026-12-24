//! PAT0 v4 material texture and palette selection for authored GX samplers.

use super::{half, relative, word, Archive, Dictionary, Error, Member, Range};
use std::collections::HashSet;

const HEADER_BYTES: usize = 0x3c;
const EXISTS: u32 = 1;
const CONSTANT: u32 = 2;
const TEXTURE: u32 = 4;
const PALETTE: u32 = 8;

#[derive(Clone, Copy, Default)]
pub(super) struct PatternNames<'a> {
    pub texture: Option<&'a [u8]>,
    pub palette: Option<&'a [u8]>,
}

pub(super) type PatternSample<'a> = [Option<PatternNames<'a>>; 2];

impl<'a> Archive<'a> {
    pub(super) fn sample_pat0(
        &self,
        animation_name: &[u8],
        material_name: &[u8],
        frame: f32,
        resources: &Archive<'_>,
    ) -> Result<Option<PatternSample<'a>>, Error> {
        let Some(clip) = self
            .texture_patterns
            .iter()
            .find(|clip| clip.name == animation_name)
        else {
            return Ok(None);
        };
        let bytes = clip.payload(b"PAT0")?;
        let version = word(bytes, 8);
        if version != 4 {
            return Err(Error::UnsupportedTexturePatternVersion(version));
        }
        let header = bytes
            .first_chunk::<HEADER_BYTES>()
            .ok_or(Error::Malformed)?;
        if self.name_at(clip.start, word(header, 0x28))? != clip.name {
            return Err(Error::Malformed);
        }
        let frame_count = half(header, 0x30);
        if word(header, 0x24) != 0
            || word(header, 0x38) > 1
            || frame_count == 0
            || !frame.is_finite()
        {
            return Err(Error::UnsupportedTexturePattern(
                "PAT0 frame, policy or user data",
            ));
        }
        let dir_at = word(header, 0x10) as usize;
        let dir = Dictionary::parse(bytes, dir_at).ok_or(Error::Malformed)?;
        if dir_at < HEADER_BYTES
            || !dir_at.is_multiple_of(4)
            || !dir.has_sentinel()
            || dir.entries().len() != usize::from(half(header, 0x32))
        {
            return Err(Error::Malformed);
        }

        let mut spans = vec![dir.span()];
        let mut resource_names = |names, slots, count, resources: &[Member<'_>], missing| {
            let names = word(header, names) as usize;
            let slots = word(header, slots) as usize;
            let len = usize::from(half(header, count)) * 4;
            for at in [names, slots] {
                if len != 0 || at != 0 {
                    spans.push(span(bytes, at, len)?);
                }
            }
            if len == 0 {
                return Ok(Vec::new());
            }
            if bytes[slots..slots + len].iter().any(|&byte| byte != 0) {
                return Err(Error::UnsupportedTexturePattern(
                    "PAT0 serialized resource pointers",
                ));
            }
            let known: HashSet<_> = resources.iter().map(|resource| resource.name).collect();
            bytes[names..names + len]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&offset| {
                    let name = self.name_at(clip.start + names, u32::from_be_bytes(offset))?;
                    if !known.contains(name) {
                        return Err(missing);
                    }
                    Ok(name)
                })
                .collect()
        };
        let textures =
            resource_names(0x14, 0x1c, 0x34, &resources.textures, Error::MissingTexture)?;
        let palettes =
            resource_names(0x18, 0x20, 0x36, &resources.palettes, Error::MissingPalette)?;

        let mut tracks = Vec::with_capacity(dir.entries().len());
        // Materials may share one key table.
        let mut tables = Vec::new();
        let mut names = HashSet::new();
        for entry in dir.entries() {
            let (name, at) = self.animation_track(clip, bytes, &dir, entry, &mut names)?;
            span(bytes, at, 8)?;
            let flags = word(bytes, at + 4);
            if flags & !0xff != 0 {
                return Err(Error::UnsupportedTexturePattern("PAT0 texture slot"));
            }
            let mut record_at = at + 8;
            for (slot, shift) in [0, 4].into_iter().enumerate() {
                let flags = (flags >> shift) & 0xf;
                if flags == 0 {
                    continue;
                }
                if flags & EXISTS == 0 || flags & (TEXTURE | PALETTE) == 0 {
                    return Err(Error::UnsupportedTexturePattern("PAT0 texture slot flags"));
                }
                // Packed material words exist only for present slots.
                let record = &bytes[span(bytes, record_at, 4)?];
                record_at += 4;
                let data = if flags & CONSTANT != 0 {
                    record
                } else {
                    let key_at = relative(at, word(record, 0)).ok_or(Error::Malformed)?;
                    let key_header = &bytes[span(bytes, key_at, 8)?];
                    let count = usize::from(half(key_header, 0));
                    if count == 0 || half(key_header, 2) != 0 {
                        return Err(Error::Malformed);
                    }
                    let keys = span(bytes, key_at, 8 + count * 8)?;
                    tables.push(keys.clone());
                    &bytes[keys]
                };
                tracks.push((name, slot, flags, data));
            }
            spans.push(at..record_at);
        }
        tables.sort_unstable_by_key(|range| (range.start, range.end));
        tables.dedup();
        spans.append(&mut tables);
        spans.retain(|range| !range.is_empty());
        spans.sort_unstable_by_key(|range| range.start);
        if spans.windows(2).any(|pair| pair[0].end > pair[1].start) {
            return Err(Error::OverlappingMembers);
        }

        let mut selected = [None; 2];
        for (name, slot, flags, data) in tracks {
            let resolve = |record: &[u8]| {
                let texture = (flags & TEXTURE != 0)
                    .then(|| {
                        textures
                            .get(usize::from(half(record, 0)))
                            .copied()
                            .ok_or(Error::Malformed)
                    })
                    .transpose()?;
                let palette = (flags & PALETTE != 0)
                    .then(|| {
                        palettes
                            .get(usize::from(half(record, 2)))
                            .copied()
                            .ok_or(Error::Malformed)
                    })
                    .transpose()?;
                Ok(PatternNames { texture, palette })
            };
            let sample = if flags & CONSTANT != 0 {
                resolve(data)?
            } else {
                sample_keys(data, frame, frame_count, resolve)?
            };
            if name == material_name {
                selected[slot] = Some(sample);
            }
        }
        Ok(Some(selected))
    }
}

fn span(bytes: &[u8], at: usize, len: usize) -> Result<Range<usize>, Error> {
    let end = at.checked_add(len).ok_or(Error::Malformed)?;
    if at < HEADER_BYTES || !at.is_multiple_of(4) || end > bytes.len() {
        return Err(Error::Malformed);
    }
    Ok(at..end)
}

fn sample_keys<'a>(
    data: &[u8],
    frame: f32,
    frame_count: u16,
    resolve: impl Fn(&[u8]) -> Result<PatternNames<'a>, Error>,
) -> Result<PatternNames<'a>, Error> {
    let keys = data[8..].as_chunks::<8>().0;
    let first = f32::from_bits(word(&keys[0], 0));
    let last = f32::from_bits(word(&keys[keys.len() - 1], 0));
    let inverse = f32::from_bits(word(data, 4));
    // The SDK uses this scale as a starting guess, then walks to the floor
    // key. Reject a scale whose estimate could start outside the key table.
    let estimate = (last.next_down() - first) * f32::from(half(data, 0)) * inverse;
    if !inverse.is_finite()
        || (first < last && !(inverse > 0.0 && estimate < f32::from(half(data, 0))))
    {
        return Err(Error::Malformed);
    }
    let mut previous = f32::NEG_INFINITY;
    let mut selected = PatternNames::default();
    for (index, key) in keys.iter().enumerate() {
        let time = f32::from_bits(word(key, 0));
        if !(0.0..=f32::from(frame_count)).contains(&time) || time <= previous {
            return Err(Error::Malformed);
        }
        let sample = resolve(&key[4..])?;
        if index == 0 || time <= frame {
            selected = sample;
        }
        previous = time;
    }
    Ok(selected)
}
