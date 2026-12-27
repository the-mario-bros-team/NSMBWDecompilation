//! Animation curves of an emitter and their key, range and random tables.
//!
//! Layout evidence is the game's samplers in `src/render/gx_band.rs`, chosen
//! by the curve's kind (`nw4r_ef_particle_manager_calc`):
//!
//! | kind | sampler | address |
//! | --- | --- | --- |
//! | 0 | `nw4r_ef_anim_curve_execute_u8` | `0x80289410` |
//! | 2, 3, 7, 11 | `nw4r_ef_anim_curve_execute_f32` | `0x8028A6F0` |
//! | 4 | `nw4r_ef_anim_curve_execute_texture` | `0x8028C7A0` |
//! | 5 | `nw4r_ef_anim_curve_execute_child`, `nw4r_ef_create_child` | `0x8028CEE0`, `0x8028CD70` |
//! | 6 | `nw4r_ef_anim_curve_execute_rotate` | `0x8028B6C0` |
//! | baked (`0xAB`) | `nw4r_ef_anim_baked_execute_u8` / `_f32` | `0x8028DC70`, `0x8028DFC0` |
//!
//! Every table of a curve that is not baked is a `u16` record count, two bytes
//! of padding and the records. The names of the child parameter fields come
//! from BrawlLib (`SSBB/Types/REFF.cs`, LGPL-3.0, no code copied); only
//! `kind` and `name` are confirmed by the repository's code.

use super::{bytes, string};
use crate::{array, be16, be32, Error};

/// Bytes before the key table.
pub(crate) const HEADER: usize = 0x20;

/// Where a key's or record's values come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source<T> {
    /// Key type 0: stored in the key itself.
    Fixed(T),
    /// A record of the range table, by index.
    Range(u16),
    /// Key type with bit 1: a record of the random table picked from the
    /// particle's seed; the number only enters that pick's hash.
    Random(u16),
}

fn source<T>(kind: u8, index: u16, fixed: impl FnOnce() -> T) -> Source<T> {
    match kind {
        0 => Source::Fixed(fixed()),
        k if k & 2 == 0 => Source::Range(index),
        _ => Source::Random(index),
    }
}

/// A key of a byte or float curve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key<T> {
    pub frame: u16,
    pub value_type: u8,
    pub unk_3: u8,
    /// How to blend towards the next key, per channel bit: low two bits 0
    /// linear, 1 smooth (bits 2 and 3 pick the end slopes), 2 step.
    pub blend: [u8; 8],
    /// Fixed: one value for each enabled channel, lowest bit first.
    pub value: Source<Vec<T>>,
}

/// Values picked per particle: `base + spread * random`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Range<T> {
    /// (base, spread) for each enabled channel.
    pub pairs: Vec<(T, T)>,
    /// Rotation curves only: byte 0 non-zero lets the sign flip at random.
    pub unk_tail: Option<[u8; 4]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sampled<T> {
    pub keys: Vec<Key<T>>,
    pub ranges: Vec<Range<T>>,
    pub randoms: Vec<Range<T>>,
}

/// Which texture a layer shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureValue {
    /// Low four bits replace the layer's wrap bits.
    pub wrap: u8,
    /// Low two bits replace the layer's reverse bits.
    pub reverse: u8,
    /// Index into the curve's `names`.
    pub name: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureRange {
    pub value: TextureValue,
    /// Which reverse bits are drawn at random: 1 bit 0, 2 bit 1, 3 both.
    pub random_reverse: u8,
    pub unk_5: [u8; 3],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextureKey {
    pub frame: u16,
    pub value_type: u8,
    pub unk_3: u8,
    pub unk_4: [u8; 8],
    pub value: Source<TextureValue>,
}

/// A child to spawn and what it inherits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Child {
    pub speed: i16,
    pub scale: u8,
    pub alpha: u8,
    pub color: u8,
    pub weight: u8,
    /// 0 a particle, otherwise an emitter.
    pub kind: u8,
    pub flags: u8,
    pub unk_8: [u8; 2],
    /// Index into the curve's `names`.
    pub name: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChildKey {
    pub frame: u16,
    pub value_type: u8,
    pub unk_3: u8,
    pub unk_4: [u8; 8],
    pub value: Source<Child>,
}

/// The constant parameters of a field (kind 7) curve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub unk_0: u8,
    pub unk_1: u8,
    pub unk_2: u8,
    /// Option bits.
    pub unk_3: u8,
    /// Mostly `f32` bit patterns; a key curve animates them from the first.
    pub words: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CurveData {
    Bytes(Sampled<u8>),
    /// `f32` bit patterns: kinds 2, 3, 6 and 11.
    Floats(Sampled<u32>),
    Texture {
        keys: Vec<TextureKey>,
        ranges: Vec<TextureRange>,
        randoms: Vec<TextureValue>,
    },
    Child {
        keys: Vec<ChildKey>,
        randoms: Vec<Child>,
    },
    /// Kind 7; the sampled part is empty if the field is not animated.
    Field {
        field: Field,
        curve: Sampled<u32>,
    },
    /// One row of channel values per frame.
    BakedBytes(Vec<Vec<u8>>),
    BakedFloats(Vec<Vec<u32>>),
}

/// The records of a table: `[count][pad][records of size]`, at most three
/// bytes of padding after them. An empty table has no records.
fn records(table: &[u8], size: usize) -> Result<Vec<&[u8]>, Error> {
    if table.is_empty() {
        return Ok(Vec::new());
    }
    let count = usize::from(be16(bytes(table, 0, 4)?, 0));
    let all = bytes(table, 4, count * size)?;
    if table.len() - 4 - all.len() > 3 {
        return Err(Error(format!(
            "{count} records of {size} bytes in a table of {}",
            table.len()
        )));
    }
    Ok(all.chunks_exact(size.max(1)).collect())
}

trait Channel: Copy {
    const SIZE: usize;
    fn read(b: &[u8]) -> Self;
}

impl Channel for u8 {
    const SIZE: usize = 1;
    fn read(b: &[u8]) -> Self {
        b[0]
    }
}

impl Channel for u32 {
    const SIZE: usize = 4;
    fn read(b: &[u8]) -> Self {
        be32(b, 0)
    }
}

fn values<T: Channel>(b: &[u8], count: usize) -> Vec<T> {
    (0..count).map(|i| T::read(&b[i * T::SIZE..])).collect()
}

fn sampled<T: Channel>(
    channels: usize,
    rotate: bool,
    keys: &[u8],
    ranges: &[u8],
    randoms: &[u8],
) -> Result<Sampled<T>, Error> {
    // A byte key is rounded to even; its value is at least the two-byte index.
    let key_size = if T::SIZE == 1 {
        (channels + 0x0D) & !1
    } else {
        0x0C + channels * 4
    };
    let tail = if rotate { 4 } else { 0 };
    let range_size = channels * 2 * T::SIZE + tail;
    let range = |r: &[u8]| Range {
        pairs: (0..channels)
            .map(|i| {
                (
                    T::read(&r[i * 2 * T::SIZE..]),
                    T::read(&r[(i * 2 + 1) * T::SIZE..]),
                )
            })
            .collect(),
        unk_tail: rotate.then(|| array(r, channels * 2 * T::SIZE)),
    };
    Ok(Sampled {
        keys: records(keys, key_size)?
            .into_iter()
            .map(|k| Key {
                frame: be16(k, 0),
                value_type: k[2],
                unk_3: k[3],
                blend: array(k, 4),
                value: source(k[2], be16(k, 0x0C), || values(&k[0x0C..], channels)),
            })
            .collect(),
        ranges: records(ranges, range_size)?
            .into_iter()
            .map(range)
            .collect(),
        randoms: records(randoms, range_size)?
            .into_iter()
            .map(range)
            .collect(),
    })
}

fn texture_value(b: &[u8]) -> TextureValue {
    TextureValue {
        wrap: b[0],
        reverse: b[1],
        name: be16(b, 2),
    }
}

fn child(b: &[u8]) -> Child {
    Child {
        speed: be16(b, 0) as i16,
        scale: b[2],
        alpha: b[3],
        color: b[4],
        weight: b[5],
        kind: b[6],
        flags: b[7],
        unk_8: array(b, 8),
        name: be16(b, 10),
    }
}

/// One animated value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Curve {
    /// Magic `0xAB` instead of `0xAC`: the values are stored per frame.
    pub baked: bool,
    /// What is animated: an offset into the particle or emitter parameters,
    /// or for a field its number (0 gravity, 1 speed, 2 magnet, 3 newton,
    /// 4 vortex, 6 spin, 7 random, 8 tail).
    pub target: u8,
    /// 0 byte, 2 post field, 3 float, 4 texture, 5 child, 6 rotation,
    /// 7 field, 11 emitter float.
    pub kind: u8,
    /// Which channels of the target are animated, one bit each.
    pub enabled: u8,
    /// `0x04` one random draw for all channels, `0x08` skipped, `0x10` timed
    /// by the emitter, `0x20` loops for ever, `0x40` ping-pong, `0x80`
    /// stretched over the lifetime.
    pub process_flags: u8,
    pub loop_count: u8,
    pub random_seed: u16,
    pub frames: u16,
    pub data: CurveData,
    /// Textures or child emitters the curve switches between.
    pub names: Vec<String>,
    /// The fifth table where it is not a field's parameters (post fields).
    pub infos: Vec<u8>,
}

impl Curve {
    pub(crate) fn parse(b: &[u8]) -> Result<Self, Error> {
        let head = bytes(b, 0, HEADER)?;
        if head[0] != 0xAC && head[0] != 0xAB {
            return Err(Error(format!("curve magic {:#x}", head[0])));
        }
        let (baked, kind, enabled, frames) = (head[0] == 0xAB, head[2], head[3], be16(head, 8));
        let mut at = HEADER;
        let mut table = |i: usize| -> Result<&[u8], Error> {
            let part = bytes(b, at, be32(head, 0x0C + i * 4) as usize)?;
            at += part.len();
            Ok(part)
        };
        let (keys, ranges, randoms, name_table, mut infos) =
            (table(0)?, table(1)?, table(2)?, table(3)?, table(4)?);
        if at != b.len() {
            return Err(Error(format!(
                "curve of {} bytes has tables for {at}",
                b.len()
            )));
        }
        let channels = enabled.count_ones() as usize;
        let floats = || sampled::<u32>(channels, kind == 6, keys, ranges, randoms);
        let data = if baked {
            // Bytes past the last frame are left over.
            match kind {
                0 => CurveData::BakedBytes(
                    bytes(keys, 0, usize::from(frames) * channels)?
                        .chunks(channels.max(1))
                        .map(<[u8]>::to_vec)
                        .collect(),
                ),
                3 | 6 => CurveData::BakedFloats(
                    bytes(keys, 0, usize::from(frames) * channels * 4)?
                        .chunks((channels * 4).max(1))
                        .map(|row| values(row, channels))
                        .collect(),
                ),
                k => return Err(Error(format!("baked curve of kind {k}"))),
            }
        } else {
            match kind {
                0 => CurveData::Bytes(sampled(channels, false, keys, ranges, randoms)?),
                2 | 3 | 6 | 11 => CurveData::Floats(floats()?),
                4 => CurveData::Texture {
                    keys: records(keys, 0x10)?
                        .into_iter()
                        .map(|k| TextureKey {
                            frame: be16(k, 0),
                            value_type: k[2],
                            unk_3: k[3],
                            unk_4: array(k, 4),
                            value: source(k[2], be16(k, 0x0C), || texture_value(&k[0x0C..])),
                        })
                        .collect(),
                    ranges: records(ranges, 8)?
                        .into_iter()
                        .map(|r| TextureRange {
                            value: texture_value(r),
                            random_reverse: r[4],
                            unk_5: array(r, 5),
                        })
                        .collect(),
                    randoms: records(randoms, 4)?
                        .into_iter()
                        .map(texture_value)
                        .collect(),
                },
                5 => CurveData::Child {
                    keys: records(keys, 0x18)?
                        .into_iter()
                        .map(|k| ChildKey {
                            frame: be16(k, 0),
                            value_type: k[2],
                            unk_3: k[3],
                            unk_4: array(k, 4),
                            value: source(k[2], be16(k, 0x0C), || child(&k[0x0C..])),
                        })
                        .collect(),
                    randoms: records(randoms, 0x0C)?.into_iter().map(child).collect(),
                },
                7 => {
                    let info = bytes(infos, 0, 4)?;
                    let field = Field {
                        unk_0: info[0],
                        unk_1: info[1],
                        unk_2: info[2],
                        unk_3: info[3],
                        words: infos[4..]
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .map(|w| be32(w, 0))
                            .collect(),
                    };
                    infos = &[];
                    CurveData::Field {
                        field,
                        curve: floats()?,
                    }
                }
                k => return Err(Error(format!("curve of kind {k}"))),
            }
        };
        let mut names = Vec::new();
        if !name_table.is_empty() {
            let count = be16(bytes(name_table, 0, 4)?, 0);
            // A pointer word per name, which the game fills in, then the names.
            let mut at = 4 + usize::from(count) * 4;
            for _ in 0..count {
                names.push(string(name_table, &mut at)?);
            }
        }
        Ok(Self {
            baked,
            target: head[1],
            kind,
            enabled,
            process_flags: head[4],
            loop_count: head[5],
            random_seed: be16(head, 6),
            frames,
            data,
            names,
            infos: infos.to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A curve of the given header fields and five tables.
    fn curve(magic: u8, kind: u8, enabled: u8, frames: u16, tables: [&[u8]; 5]) -> Vec<u8> {
        let mut b = vec![0u8; HEADER];
        b[..4].copy_from_slice(&[magic, 0, kind, enabled]);
        b[8..10].copy_from_slice(&frames.to_be_bytes());
        for (i, t) in tables.iter().enumerate() {
            b[0x0C + i * 4..0x10 + i * 4].copy_from_slice(&(t.len() as u32).to_be_bytes());
        }
        tables.iter().for_each(|t| b.extend_from_slice(t));
        b
    }

    fn table(records: &[&[u8]]) -> Vec<u8> {
        let mut b = vec![0, records.len() as u8, 0, 0];
        records.iter().for_each(|r| b.extend_from_slice(r));
        b
    }

    fn key(frame: u8, value_type: u8, value: &[u8]) -> Vec<u8> {
        let mut k = vec![0, frame, value_type, 0, 1, 0, 0, 0, 0, 0, 0, 0];
        k.extend_from_slice(value);
        k
    }

    #[test]
    fn byte_keys_ranges_and_randoms() {
        // Two channels: key size 14, range record 4 bytes.
        let keys = table(&[
            &key(0, 0, &[10, 20]),
            &key(5, 1, &[0, 0]),
            &key(9, 2, &[0, 7]),
        ]);
        let ranges = table(&[&[100, 1, 200, 2]]);
        let c = Curve::parse(&curve(
            0xAC,
            0,
            0b1001,
            10,
            [&keys, &ranges, &ranges, &[], &[]],
        ))
        .unwrap();
        let CurveData::Bytes(s) = c.data else {
            panic!()
        };
        assert_eq!(s.keys[0].value, Source::Fixed(vec![10, 20]));
        assert_eq!(
            (s.keys[1].frame, s.keys[1].blend[0], &s.keys[1].value),
            (5, 1, &Source::Range(0))
        );
        assert_eq!(s.keys[2].value, Source::Random(7));
        assert_eq!(
            (s.ranges[0].pairs.clone(), s.randoms.len()),
            (vec![(100, 1), (200, 2)], 1)
        );
    }

    #[test]
    fn rotation_ranges_have_a_tail() {
        let keys = table(&[&key(0, 1, &[0, 0, 0, 0])]);
        let mut record = [
            2.0f32.to_bits().to_be_bytes(),
            0.5f32.to_bits().to_be_bytes(),
        ]
        .concat();
        record.extend([1, 0, 0, 0]);
        let c = Curve::parse(&curve(
            0xAC,
            6,
            4,
            1,
            [&keys, &table(&[&record]), &[], &[], &[]],
        ))
        .unwrap();
        let CurveData::Floats(s) = c.data else {
            panic!()
        };
        assert_eq!(s.ranges[0].pairs, [(2.0f32.to_bits(), 0.5f32.to_bits())]);
        assert_eq!(s.ranges[0].unk_tail, Some([1, 0, 0, 0]));
    }

    #[test]
    fn texture_child_field_and_baked() {
        let mut texture = vec![0u8; 16];
        texture[12..].copy_from_slice(&[5, 1, 0, 3]);
        let range = [5, 1, 0, 3, 2, 0, 0, 0];
        let c = curve(
            0xAC,
            4,
            1,
            1,
            [
                &table(&[&texture]),
                &table(&[&range]),
                &table(&[&range[..4]]),
                &[],
                &[],
            ],
        );
        let CurveData::Texture {
            keys,
            ranges,
            randoms,
        } = Curve::parse(&c).unwrap().data
        else {
            panic!()
        };
        let value = TextureValue {
            wrap: 5,
            reverse: 1,
            name: 3,
        };
        assert_eq!(keys[0].value, Source::Fixed(value));
        assert_eq!(
            (ranges[0].value, ranges[0].random_reverse, randoms[0]),
            (value, 2, value)
        );

        let mut spawn = vec![0u8; 0x18];
        spawn[18] = 1;
        spawn[23] = 4;
        let c = curve(0xAC, 5, 1, 1, [&table(&[&spawn]), &[], &[], &[], &[]]);
        let CurveData::Child { keys, .. } = Curve::parse(&c).unwrap().data else {
            panic!()
        };
        let Source::Fixed(got) = keys[0].value else {
            panic!()
        };
        assert_eq!((got.kind, got.name), (1, 4));

        let info = [1, 0, 0, 2, 0x3F, 0x80, 0, 0];
        let c = Curve::parse(&curve(0xAC, 7, 0, 1, [&[], &[], &[], &[], &info])).unwrap();
        let CurveData::Field {
            field,
            curve: animated,
        } = c.data
        else {
            panic!()
        };
        assert_eq!(
            (field.unk_3, field.words, animated.keys.len()),
            (2, vec![0x3F80_0000], 0)
        );
        assert!(c.infos.is_empty());

        let c = curve(0xAB, 0, 0b11, 2, [&[1, 2, 3, 4], &[], &[], &[], &[]]);
        assert_eq!(
            Curve::parse(&c).unwrap().data,
            CurveData::BakedBytes(vec![vec![1, 2], vec![3, 4]])
        );
    }

    #[test]
    fn rejects_tables_that_do_not_hold_their_records() {
        assert!(Curve::parse(&curve(0xAC, 0, 1, 1, [&[0, 2, 0, 0], &[], &[], &[], &[]])).is_err());
        assert!(Curve::parse(&curve(0xAB, 3, 1, 2, [&[0; 4], &[], &[], &[], &[]])).is_err());
        assert!(Curve::parse(&curve(0xAC, 9, 1, 1, [&[], &[], &[], &[], &[]])).is_err());
    }
}
