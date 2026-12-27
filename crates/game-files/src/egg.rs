//! The lighting, fog and depth-of-field files of `Env/*.arc`: `light/*.blmap`
//! (`LMAP`), `light/*.blight` (`LGHT`), `fog/*.bfog` (`FOGM`) and
//! `dof/*.bdof` (`PDOF`).
//!
//! The layout follows the functions of `src/resource/archive.rs` that apply
//! these files to EGG's managers, and the names what the managers do with
//! the values:
//!
//! * `LGHT`: `row_table_load_transfer_block_802c8d10`, its lights
//!   `instance_apply_mode_record_802ca8e0`.
//! * `LMAP`: `egg_light_texture_manager_set_binary_inner`, its textures
//!   `light_texture_apply_binary_block_802ccab0`.
//! * `FOGM`: `apply_state_block_to_elements_802c66f0`, its fogs
//!   `apply_fog_binary_record_802c6170`.
//! * `PDOF`: `apply_draw_record_to_render_object_802c50b0`.
//!
//! Each block starts with a magic, its length and a version. The game's code
//! still reads older versions of `LGHT`, `LOBJ` and `LTEX`; no file has one,
//! so they are refused here.

use crate::{array, be16, be32, Error};

const HEADER: usize = 0x10;
const LIGHT_SIZE: usize = 0x50;
const FOG_SIZE: usize = 0x30;
const DOF_SIZE: usize = 0x50;
/// An `LTEX` before its weights.
const LIGHT_TEXTURE_SIZE: usize = 0x48;

#[derive(Clone, Debug, PartialEq)]
pub struct EnvFile {
    pub content: Content,
    /// Bytes past the file's own length. One file of the disc,
    /// `WaterScene.blight`, is followed by a second one of the same size.
    pub rest: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    LightMap(Vec<LightTexture>),
    LightSet(LightSet),
    Fog(Vec<Fog>),
    DepthOfField(DepthOfField),
}

/// `LGHT`: the lights and ambient colours of a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct LightSet {
    pub lights: Vec<Light>,
    pub ambient: Vec<[u8; 4]>,
    /// A colour kept at `+0x18` of the light manager.
    pub unk_14: [u8; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind {
    /// Shines from its position.
    Point,
    /// Shines along the line from its position to its target.
    Directional,
    /// Shines from its position towards its target.
    Spot,
}

/// `LOBJ`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// `GXSpotFn` and `GXDistAttnFn` of the attenuation.
    pub spot_fn: u8,
    pub distance_fn: u8,
    /// How `egg_light_object_calc_view` brings the light into view space;
    /// 2 is a light that is in view space already.
    pub space: u8,
    pub kind: LightKind,
    /// Its number in the file. The game reads it in older versions only.
    pub index: u16,
    /// See the `FLAG_*` constants.
    pub flags: u16,
    pub position: [f32; 3],
    pub target: [f32; 3],
    /// Scales the red, green and blue of `color`: [`Light::final_color`].
    pub intensity: f32,
    pub color: [u8; 4],
    /// The light's second colour, used where it is added to light textures.
    pub color2: [u8; 4],
    /// Cutoff angle for `spot_fn`, in degrees.
    pub spot_angle: f32,
    /// The distance attenuation is given at this part of the distance from
    /// position to target, where the light has `reference_brightness`.
    pub reference_distance: f32,
    pub reference_brightness: f32,
    pub unk_4c: u16,
}

impl Light {
    pub const FLAG_ENABLED: u16 = 0x0001;
    /// Added to the light textures.
    pub const FLAG_LIGHT_TEXTURE: u16 = 0x0020;
    /// Given to the models.
    pub const FLAG_MODEL: u16 = 0x0040;

    /// `color` as the game stores it in the light.
    pub fn final_color(&self) -> [u8; 4] {
        let [r, g, b, a] = self.color;
        let scale = |c: u8| (f32::from(c) * self.intensity) as i32 as u8;
        [scale(r), scale(g), scale(b), a]
    }
}

/// `LTEX`: a texture the game draws from the scene's lights each frame, which
/// models use as their environment map.
#[derive(Clone, Debug, PartialEq)]
pub struct LightTexture {
    /// Name the models refer to, such as `lm_0`.
    pub name: String,
    /// Starts from `ambient_scale` times ambient colour `ambient` of the
    /// light set, not from the default colour.
    pub use_ambient: bool,
    pub ambient: u8,
    pub ambient_scale: f32,
    /// How the lights are combined, 0 to 2.
    pub mode: u8,
    /// One entry for each light number.
    pub weights: Vec<LightWeight>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightWeight {
    /// Scales the light's colour if below 1.
    pub scale: f32,
    /// Which of the game's gradient textures the light is drawn with.
    pub gradient: u8,
    pub enabled: bool,
}

/// `FOGD`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fog {
    pub start: f32,
    pub end: f32,
    /// Copied to the fog object, which does not pass them on.
    pub unk_18: f32,
    pub unk_1c: f32,
    pub color: [u8; 4],
    /// `GXFogType`.
    pub kind: u8,
    pub enabled: bool,
    pub range_adjust: bool,
}

/// `PDOF`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthOfField {
    /// Bit 1 turns the shimmer on.
    pub flags: u16,
    pub unk_12: u8,
    /// Alpha the blurred picture is drawn with.
    pub alpha: u8,
    /// Index of the drawing mode.
    pub mode: u8,
    pub unk_15: u8,
    pub unk_16: u8,
    pub focus_center: f32,
    pub focus_range: f32,
    pub unk_20: f32,
    pub unk_24: f32,
    /// Shimmer texture (`shimmer.bti`), across and down: movement per step,
    pub shimmer_speed: [f32; 2],
    /// how far it moves the picture,
    pub shimmer_strength: [f32; 2],
    /// and how often it repeats.
    pub shimmer_repeat: [f32; 2],
}

fn bad(what: &str) -> Error {
    Error(format!("environment file: {what}"))
}

fn f32_at(b: &[u8], at: usize) -> f32 {
    f32::from_bits(be32(b, at))
}

fn floats<const N: usize>(b: &[u8], at: usize) -> [f32; N] {
    std::array::from_fn(|i| f32_at(b, at + i * 4))
}

/// The block at the start of `data`, cut to its own length, and the rest.
fn block<'a>(
    data: &'a [u8],
    magic: &[u8; 4],
    version: u8,
    min: usize,
) -> Result<(&'a [u8], &'a [u8]), Error> {
    if data.len() < HEADER || data[..4] != magic[..] {
        return Err(bad("no block where one should be"));
    }
    let length = be32(data, 4) as usize;
    if length < min || length > data.len() {
        return Err(bad("length does not fit"));
    }
    if data[8] != version {
        return Err(bad("unknown version"));
    }
    Ok(data.split_at(length))
}

fn blocks<T>(
    mut data: &[u8],
    count: u16,
    read: impl Fn(&[u8]) -> Result<(T, &[u8]), Error>,
) -> Result<(Vec<T>, &[u8]), Error> {
    let mut out = Vec::new();
    for _ in 0..count {
        let (item, rest) = read(data)?;
        out.push(item);
        data = rest;
    }
    Ok((out, data))
}

fn light(data: &[u8]) -> Result<(Light, &[u8]), Error> {
    let (b, rest) = block(data, b"LOBJ", 2, LIGHT_SIZE)?;
    if b.len() != LIGHT_SIZE {
        return Err(bad("light size"));
    }
    let kind = match b[0x13] {
        0 => LightKind::Point,
        1 => LightKind::Directional,
        2 => LightKind::Spot,
        _ => return Err(bad("light kind")),
    };
    let light = Light {
        spot_fn: b[0x10],
        distance_fn: b[0x11],
        space: b[0x12],
        kind,
        index: be16(b, 0x14),
        flags: be16(b, 0x16),
        position: floats(b, 0x18),
        target: floats(b, 0x24),
        intensity: f32_at(b, 0x30),
        color: array(b, 0x34),
        color2: array(b, 0x38),
        spot_angle: f32_at(b, 0x3c),
        reference_distance: f32_at(b, 0x40),
        reference_brightness: f32_at(b, 0x44),
        unk_4c: be16(b, 0x4c),
    };
    Ok((light, rest))
}

fn light_texture(data: &[u8]) -> Result<(LightTexture, &[u8]), Error> {
    let (b, rest) = block(data, b"LTEX", 2, LIGHT_TEXTURE_SIZE)?;
    let weights = &b[LIGHT_TEXTURE_SIZE..];
    if weights.len() != usize::from(be16(b, 0x10)) * 8 {
        return Err(bad("light texture size"));
    }
    let name = &b[0x14..0x34];
    let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    let texture = LightTexture {
        name: String::from_utf8(name[..end].to_vec()).map_err(|_| bad("light texture name"))?,
        use_ambient: b[0x12] & 1 != 0,
        ambient: b[0x13],
        ambient_scale: f32_at(b, 0x3c),
        mode: b[0x34],
        weights: weights
            .as_chunks::<8>()
            .0
            .iter()
            .map(|w| LightWeight {
                scale: f32_at(w, 0),
                gradient: w[4],
                enabled: w[5] & 1 != 0,
            })
            .collect(),
    };
    Ok((texture, rest))
}

fn fog(data: &[u8]) -> Result<(Fog, &[u8]), Error> {
    let (b, rest) = block(data, b"FOGD", 0, FOG_SIZE)?;
    if b.len() != FOG_SIZE {
        return Err(bad("fog size"));
    }
    let fog = Fog {
        start: f32_at(b, 0x10),
        end: f32_at(b, 0x14),
        unk_18: f32_at(b, 0x18),
        unk_1c: f32_at(b, 0x1c),
        color: array(b, 0x20),
        kind: b[0x24],
        enabled: b[0x25] & 1 != 0,
        range_adjust: b[0x25] & 2 != 0,
    };
    Ok((fog, rest))
}

pub fn parse(data: &[u8]) -> Result<EnvFile, Error> {
    let done = |left: &[u8]| {
        if left.is_empty() {
            Ok(())
        } else {
            Err(bad("bytes left over"))
        }
    };
    let (content, rest) = match data.get(..4) {
        Some(b"LMAP") => {
            let (b, rest) = block(data, b"LMAP", 0, 0x20)?;
            let (textures, left) = blocks(&b[0x20..], be16(b, 0x10), light_texture)?;
            done(left)?;
            (Content::LightMap(textures), rest)
        }
        Some(b"LGHT") => {
            let (b, rest) = block(data, b"LGHT", 2, 0x28)?;
            let (lights, left) = blocks(&b[0x28..], be16(b, 0x10), light)?;
            if left.len() != usize::from(be16(b, 0x12)) * 8 {
                return Err(bad("ambient colours do not fit"));
            }
            let ambient = left
                .as_chunks::<8>()
                .0
                .iter()
                .map(|c| array(c, 0))
                .collect();
            (
                Content::LightSet(LightSet {
                    lights,
                    ambient,
                    unk_14: array(b, 0x14),
                }),
                rest,
            )
        }
        Some(b"FOGM") => {
            let (b, rest) = block(data, b"FOGM", 0, 0x14)?;
            let (fogs, left) = blocks(&b[0x14..], be16(b, 0x10), fog)?;
            done(left)?;
            (Content::Fog(fogs), rest)
        }
        Some(b"PDOF") => {
            let (b, rest) = block(data, b"PDOF", 0, DOF_SIZE)?;
            done(&b[DOF_SIZE..])?;
            let dof = DepthOfField {
                flags: be16(b, 0x10),
                unk_12: b[0x12],
                alpha: b[0x13],
                mode: b[0x14],
                unk_15: b[0x15],
                unk_16: b[0x16],
                focus_center: f32_at(b, 0x18),
                focus_range: f32_at(b, 0x1c),
                unk_20: f32_at(b, 0x20),
                unk_24: f32_at(b, 0x24),
                shimmer_speed: floats(b, 0x28),
                shimmer_strength: floats(b, 0x30),
                shimmer_repeat: floats(b, 0x38),
            };
            (Content::DepthOfField(dof), rest)
        }
        _ => return Err(bad("unknown magic")),
    };
    Ok(EnvFile {
        content,
        rest: rest.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block of zeroes with a header, and `set` written into it.
    fn make(magic: &[u8; 4], version: u8, size: usize, set: &[(usize, &[u8])]) -> Vec<u8> {
        let mut b = vec![0; size];
        b[..4].copy_from_slice(magic);
        b[8] = version;
        for (at, bytes) in set {
            b[*at..at + bytes.len()].copy_from_slice(bytes);
        }
        sized(b)
    }

    fn sized(mut b: Vec<u8>) -> Vec<u8> {
        let n = b.len() as u32;
        b[4..8].copy_from_slice(&n.to_be_bytes());
        b
    }

    fn f(value: f32) -> [u8; 4] {
        value.to_be_bytes()
    }

    fn lights() -> Vec<u8> {
        let one = make(
            b"LOBJ",
            2,
            LIGHT_SIZE,
            &[
                (0x12, &[4, 2, 0, 7, 6, 0x21]),
                (0x18, &f(1.5)),
                (0x2c, &f(-2.0)),
                (0x30, &f(0.5)),
                (0x34, &[200, 100, 51, 255]),
                (0x3c, &f(90.0)),
                (0x4c, &[0, 5]),
            ],
        );
        let mut b = make(
            b"LGHT",
            2,
            0x28,
            &[(0x11, &[1, 0, 2]), (0x14, &[0, 0, 0, 255])],
        );
        b.extend(one);
        b.extend([1, 2, 3, 4, 9, 9, 9, 9, 5, 6, 7, 8, 9, 9, 9, 9]);
        sized(b)
    }

    fn light_map() -> Vec<u8> {
        let mut texture = make(
            b"LTEX",
            2,
            LIGHT_TEXTURE_SIZE,
            &[
                (0x11, &[2, 1, 3]),
                (0x14, b"lm_0"),
                (0x34, &[2]),
                (0x3c, &f(0.8)),
            ],
        );
        texture.extend([&f(1.0)[..], &[6, 1, 0, 0], &f(0.25), &[0, 0xfe, 6, 0x21]].concat());
        let mut b = make(b"LMAP", 0, 0x20, &[(0x11, &[1])]);
        b.extend(sized(texture));
        sized(b)
    }

    fn fogs() -> Vec<u8> {
        let one = make(
            b"FOGD",
            0,
            FOG_SIZE,
            &[
                (0x10, &f(100.0)),
                (0x14, &f(20000.0)),
                (0x20, &[1, 2, 3, 255, 10, 1]),
            ],
        );
        let mut b = make(b"FOGM", 0, 0x14, &[(0x11, &[1])]);
        b.extend(one);
        sized(b)
    }

    fn dof() -> Vec<u8> {
        make(
            b"PDOF",
            0,
            DOF_SIZE,
            &[
                (0x10, &[0, 7, 0, 180, 2, 0, 2]),
                (0x18, &f(15250.0)),
                (0x2c, &f(-0.25)),
                (0x38, &f(1.5)),
            ],
        )
    }

    #[test]
    fn light_set() {
        let Content::LightSet(set) = parse(&lights()).unwrap().content else {
            panic!()
        };
        assert_eq!(set.ambient, [[1, 2, 3, 4], [5, 6, 7, 8]]);
        assert_eq!(set.unk_14, [0, 0, 0, 255]);
        let [light] = set.lights[..] else { panic!() };
        assert_eq!(
            (light.space, light.kind, light.index),
            (4, LightKind::Spot, 7)
        );
        assert_eq!(
            light.flags,
            0x0600 | Light::FLAG_ENABLED | Light::FLAG_LIGHT_TEXTURE
        );
        assert_eq!(
            (light.position, light.target),
            ([1.5, 0.0, 0.0], [0.0, 0.0, -2.0])
        );
        assert_eq!(light.final_color(), [100, 50, 25, 255]);
        assert_eq!((light.spot_angle, light.unk_4c), (90.0, 5));
    }

    #[test]
    fn light_textures() {
        let Content::LightMap(textures) = parse(&light_map()).unwrap().content else {
            panic!()
        };
        let weight = |scale, gradient, enabled| LightWeight {
            scale,
            gradient,
            enabled,
        };
        assert_eq!(
            textures,
            [LightTexture {
                name: "lm_0".into(),
                use_ambient: true,
                ambient: 3,
                ambient_scale: 0.8,
                mode: 2,
                weights: vec![weight(1.0, 6, true), weight(0.25, 0, false)],
            }]
        );
    }

    #[test]
    fn fog_and_depth_of_field() {
        let Content::Fog(fogs) = parse(&fogs()).unwrap().content else {
            panic!()
        };
        assert_eq!(
            (fogs.len(), fogs[0].start, fogs[0].end),
            (1, 100.0, 20000.0)
        );
        assert_eq!((fogs[0].color, fogs[0].kind), ([1, 2, 3, 255], 10));
        assert!(fogs[0].enabled && !fogs[0].range_adjust);
        let Content::DepthOfField(dof) = parse(&dof()).unwrap().content else {
            panic!()
        };
        assert_eq!((dof.flags, dof.alpha, dof.mode, dof.unk_16), (7, 180, 2, 2));
        assert_eq!(
            (dof.focus_center, dof.shimmer_speed),
            (15250.0, [0.0, -0.25])
        );
        assert_eq!(dof.shimmer_repeat, [1.5, 0.0]);
    }

    #[test]
    fn keeps_what_follows_and_rejects_bad_files() {
        for data in [lights(), light_map(), fogs(), dof()] {
            assert_eq!(parse(&[&data[..], &[1, 2]].concat()).unwrap().rest, [1, 2]);
            for end in 0..data.len() {
                assert!(parse(&data[..end]).is_err(), "cut at {end}");
                let mut short = data[..end].to_vec();
                if end >= 8 {
                    short = sized(short);
                }
                assert!(parse(&short).is_err(), "shortened to {end}");
            }
            for (at, byte) in [(0, b'X'), (8, 1)] {
                let mut data = data.clone();
                data[at] = byte;
                assert!(parse(&data).is_err(), "byte {at}");
            }
        }
        // Counts, and a light's magic, version and kind.
        for (at, byte) in [(0x11, 2), (0x13, 1), (0x28, b'X'), (0x30, 0), (0x3b, 3)] {
            let mut data = lights();
            data[at] = byte;
            assert!(parse(&data).is_err(), "byte {at}");
        }
    }

    #[test]
    #[ignore = "needs an extracted game in NSMBW_EXTRACT"]
    fn reads_every_environment_file_of_the_game() {
        let root = std::env::var_os("NSMBW_EXTRACT").expect("NSMBW_EXTRACT");
        let folder = std::path::Path::new(&root).join("DATA/files/Env");
        // Files, then textures, lights, ambient colours and fogs.
        let (mut files, mut counts) = ([0; 4], [0; 4]);
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            for (name, data) in crate::archive_files(std::fs::read(&path).unwrap()).unwrap() {
                let kind = ["blmap", "blight", "bfog", "bdof"]
                    .iter()
                    .position(|e| name.ends_with(e));
                let Some(kind) = kind else { continue };
                files[kind] += 1;
                let mut data = data;
                while !data.is_empty() {
                    let file = parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
                    match file.content {
                        Content::LightMap(textures) => {
                            counts[0] += textures.len();
                            for t in &textures {
                                assert!(t.name.starts_with("lm_") && t.mode <= 2, "{name}: {t:?}");
                                assert!(t.weights.iter().all(|w| (0.0..=1.0).contains(&w.scale)));
                            }
                        }
                        Content::LightSet(set) => {
                            counts[1] += set.lights.len();
                            counts[2] += set.ambient.len();
                            for (i, light) in set.lights.iter().enumerate() {
                                assert_eq!(usize::from(light.index), i, "{name}");
                                let mut values = light.position.iter().chain(&light.target);
                                assert!(
                                    values.all(|v| v.is_finite()) && light.space <= 4,
                                    "{name}"
                                );
                            }
                        }
                        Content::Fog(fogs) => {
                            counts[3] += fogs.len();
                            assert!(fogs
                                .iter()
                                .all(|f| f.start.is_finite() && f.end.is_finite()));
                        }
                        Content::DepthOfField(dof) => assert!(dof.focus_range > 0.0, "{name}"),
                    }
                    data = file.rest;
                }
            }
        }
        println!("blmap/blight/bfog/bdof files {files:?}; light textures, lights, ambient colours, fogs {counts:?}");
        assert!(files.iter().all(|&n| n > 0));
    }
}
