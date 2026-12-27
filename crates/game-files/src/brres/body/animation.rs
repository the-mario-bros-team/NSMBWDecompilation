use super::{bad, be16, slice, target, word, Error, Named, Section};

mod playback;
pub use playback::*;

#[derive(Debug)]
pub struct Animation<'a> {
    pub frames: u16,
    pub looping: bool,
    pub tracks: Vec<Named<'a, Track<'a>>>,
    /// PAT0 resource names, indexed by pattern keys.
    pub textures: Vec<&'a [u8]>,
    pub palettes: Vec<&'a [u8]>,
}

#[derive(Debug)]
pub enum Track<'a> {
    Bone {
        flags: u32,
        channels: Vec<Channel<'a>>,
    },
    TextureTransforms(Vec<Transform<'a>>),
    Patterns(Vec<Pattern<'a>>),
    Colors(Vec<Color<'a>>),
    Visibility {
        constant: Option<bool>,
        bits: &'a [u8],
    },
}

#[derive(Debug)]
pub struct Transform<'a> {
    /// Slots 0..7 are regular texture matrices, 8..10 are indirect.
    pub slot: u8,
    pub flags: u32,
    pub channels: Vec<Channel<'a>>,
}

#[derive(Debug)]
pub struct Channel<'a> {
    /// Bone channels: scale XYZ, rotation XYZ, translation XYZ.
    /// Texture channels: scale ST, rotation, translation ST.
    pub index: u8,
    pub values: Values<'a>,
}

/// A bounded view of the encoded keys. Indexed records include their
/// quantization header. Baked records hold one sample per frame, including
/// the last frame. Constant channels store the float directly.
#[derive(Debug)]
pub enum Values<'a> {
    Constant(f32),
    Indexed {
        count: u16,
        stride: u8,
        bytes: &'a [u8],
    },
    Baked {
        stride: u8,
        bytes: &'a [u8],
    },
}

#[derive(Debug)]
pub struct Pattern<'a> {
    pub slot: u8,
    pub flags: u8,
    /// A fixed texture/palette pair or big-endian (frame, texture, palette) keys.
    pub fixed: Option<[u16; 2]>,
    pub keys: &'a [[u8; 8]],
}

#[derive(Debug)]
pub struct Color<'a> {
    pub register: u8,
    pub mask: u32,
    /// One RGBA value if constant, otherwise one per frame.
    pub rgba: &'a [[u8; 4]],
}

fn values(
    b: &[u8],
    field: usize,
    base: usize,
    fixed: bool,
    code: u32,
    samples: usize,
) -> Result<Values<'_>, Error> {
    if fixed {
        return Ok(Values::Constant(f32::from_bits(word(b, field)? as u32)));
    }
    let at = target(b, base, field)?;
    match code {
        1..=3 => {
            let count = be16(slice(b, at, 2)?, 0);
            let (header, stride) = match code {
                1 => (16, 4),
                2 => (16, 6),
                _ => (8, 12),
            };
            let bytes = slice(b, at, header + usize::from(count) * stride)?;
            Ok(Values::Indexed {
                count,
                stride: stride as u8,
                bytes,
            })
        }
        4..=6 => {
            let stride = 1usize << (code - 4);
            let bytes = slice(b, at, if code == 6 { 0 } else { 8 } + samples * stride)?;
            Ok(Values::Baked {
                stride: stride as u8,
                bytes,
            })
        }
        _ => Err(bad()),
    }
}

fn bone(b: &[u8], at: usize, flags: u32, samples: usize) -> Result<Track<'_>, Error> {
    let mut channels = Vec::new();
    let mut field = at + 8;
    for (group, code) in [flags >> 25 & 3, flags >> 27 & 7, flags >> 30]
        .into_iter()
        .enumerate()
    {
        if flags & (1 << (22 + group)) == 0 {
            continue;
        }
        let axes = if group == 0 && flags & 16 != 0 { 1 } else { 3 };
        for axis in 0..axes {
            let index = group * 3 + axis;
            let fixed = flags & (1 << (13 + index)) != 0;
            channels.push(Channel {
                index: index as u8,
                values: values(b, field, at, fixed, code, samples)?,
            });
            field += 4;
        }
    }
    Ok(Track::Bone { flags, channels })
}

fn transforms(b: &[u8], at: usize, mask: u32, samples: usize) -> Result<Track<'_>, Error> {
    let mut matrices = Vec::new();
    let active = mask & 255 | (word(b, at + 8)? as u32 & 7) << 8;
    for slot in 0..11 {
        if active & (1 << slot) == 0 {
            continue;
        }
        let start = target(b, at, at + 12 + 4 * matrices.len())?;
        let flags = word(b, start)? as u32;
        let mut channels = Vec::new();
        for (index, omit) in [2, 18, 4, 8, 8].into_iter().enumerate() {
            if flags & omit != 0 {
                continue;
            }
            let field = start + 4 + 4 * channels.len();
            channels.push(Channel {
                index: index as u8,
                values: values(b, field, field, flags & (32 << index) != 0, 3, samples)?,
            });
        }
        matrices.push(Transform {
            slot,
            flags,
            channels,
        });
    }
    Ok(Track::TextureTransforms(matrices))
}

fn patterns(b: &[u8], at: usize, mask: u32) -> Result<Track<'_>, Error> {
    let mut result = Vec::new();
    for slot in 0..8 {
        let flags = (mask >> (slot * 4) & 15) as u8;
        if flags & 1 == 0 {
            continue;
        }
        let field = at + 8 + 4 * result.len();
        let (fixed, keys) = if flags & 2 != 0 {
            let pair = slice(b, field, 4)?;
            (Some([be16(pair, 0), be16(pair, 2)]), &[][..])
        } else {
            let table = target(b, at, field)?;
            let count = be16(slice(b, table, 8)?, 0);
            (
                None,
                slice(b, table + 8, 8 * usize::from(count))?
                    .as_chunks::<8>()
                    .0,
            )
        };
        result.push(Pattern {
            slot,
            flags,
            fixed,
            keys,
        });
    }
    Ok(Track::Patterns(result))
}

fn colors(b: &[u8], at: usize, flags: u32, samples: usize) -> Result<Track<'_>, Error> {
    let mut result = Vec::new();
    for register in 0..11 {
        let bits = flags >> (register * 2);
        if bits & 1 == 0 {
            continue;
        }
        let field = at + 8 + 8 * result.len();
        let mask = word(b, field)? as u32;
        let rgba = if bits & 2 != 0 {
            slice(b, field + 4, 4)?
        } else {
            slice(b, target(b, field + 4, field + 4)?, 4 * samples)?
        };
        result.push(Color {
            register,
            mask,
            rgba: rgba.as_chunks::<4>().0,
        });
    }
    Ok(Track::Colors(result))
}

impl<'a> Animation<'a> {
    pub(super) fn parse(s: &mut Section<'a>, magic: [u8; 4]) -> Result<Self, Error> {
        let b = s.data;
        let frame_at = if &magic == b"PAT0" { 48 } else { 32 };
        let loop_at = match &magic {
            b"PAT0" => 56,
            b"SRT0" => 40,
            _ => 36,
        };
        let looping = match word(b, loop_at)? {
            0 => false,
            1 => true,
            _ => return Err(bad()),
        };
        let frames = be16(b, frame_at);
        let samples = usize::from(frames) + 1;
        let entries = s.entries(word(b, 16)?)?;
        if entries.len() != usize::from(be16(b, frame_at + 2)) {
            return Err(bad());
        }
        let mut tracks = Vec::new();
        for (name, at) in entries {
            let flags = word(b, at + 4)? as u32;
            if s.name(at, at)? != name {
                return Err(bad());
            }
            let value = match &magic {
                b"CHR0" => bone(b, at, flags, samples)?,
                b"SRT0" => transforms(b, at, flags, samples)?,
                b"PAT0" => patterns(b, at, flags)?,
                b"CLR0" => colors(b, at, flags, samples)?,
                b"VIS0" => {
                    let constant = (flags & 2 != 0).then_some(flags & 1 != 0);
                    let len = if constant.is_some() {
                        0
                    } else {
                        samples.div_ceil(32) * 4
                    };
                    Track::Visibility {
                        constant,
                        bits: slice(b, at + 8, len)?,
                    }
                }
                _ => return Err(bad()),
            };
            tracks.push(Named { name, value });
        }
        let names = |offset, count| -> Result<Vec<_>, Error> {
            if &magic != b"PAT0" {
                return Ok(vec![]);
            }
            let start = word(b, offset)?;
            let len = usize::from(be16(b, count));
            slice(b, start, 4 * len)?;
            (0..len).map(|i| s.name(start, start + 4 * i)).collect()
        };
        Ok(Self {
            frames,
            looping,
            tracks,
            textures: names(20, 52)?,
            palettes: names(24, 54)?,
        })
    }
}
