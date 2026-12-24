//! Particle effect projects (`Effect/*.breff`, magic `REFF`, version 11): a
//! table of named emitters, each with an emitter description, particle
//! parameters and animation curves.
//!
//! The containers follow this repository's loading code (`nw4r_ef_breff_relocate`
//! and `nw4r_ef_breff_search_name` in `src/render/gx_band.rs`). The names and
//! layout of the fields inside an emitter come from the public format notes in
//! BrawlLib, `SSBB/Types/REFF.cs`, part of BrawlCrate
//! (<https://github.com/soopercool101/BrawlCrate>, LGPL-3.0); no code was
//! copied. Sizes were checked against every effect file of the disc.
//!
//! Not decoded: the key, range, random and info tables of a curve, which are
//! handed out as bytes.

use crate::{array, be16, be32, Error};

const VERSION: u16 = 11;
/// The project block's body, which the table offset counts from.
const BODY: usize = 0x18;
/// Bytes of the emitter description after the two words before it.
const DESC: usize = 0x14C;
/// Bytes of the particle parameters before the texture names.
const PARTICLE: usize = 0x88;
const CURVE_HEADER: usize = 0x20;

/// One entry of a project's name table: the name and its data.
pub(crate) struct Entry<'a> {
    pub name: String,
    /// Offset in the file, and the length the table states.
    pub at: usize,
    pub size: usize,
    pub file: &'a [u8],
}

pub(crate) fn bytes(data: &[u8], at: usize, len: usize) -> Result<&[u8], Error> {
    at.checked_add(len)
        .and_then(|end| data.get(at..end))
        .ok_or_else(|| Error(format!("{len} bytes at {at:#x} are past the end")))
}

/// A `u16` length (counting the terminating zero) and the string.
fn string(data: &[u8], at: &mut usize) -> Result<String, Error> {
    let len = usize::from(be16(bytes(data, *at, 2)?, 0));
    let raw = bytes(data, *at + 2, len)?;
    *at += 2 + len;
    let raw = raw.split(|&c| c == 0).next().unwrap_or_default();
    Ok(String::from_utf8_lossy(raw).into_owned())
}

/// The file header, project header and name table that `REFF` and `REFT` share:
/// the project's name and its entries.
pub(crate) fn project<'a>(data: &'a [u8], magic: &[u8; 4]) -> Result<(String, Vec<Entry<'a>>), Error> {
    let error = |what: &str| Error(what.to_string());
    let head = bytes(data, 0, 0x28)?;
    if &head[..4] != magic || &head[0x10..0x14] != magic || be16(head, 4) != 0xFEFF {
        return Err(Error(format!("not a {} file", String::from_utf8_lossy(magic))));
    }
    if be16(head, 6) != VERSION {
        return Err(Error(format!("version {} is not {VERSION}", be16(head, 6))));
    }
    let size = data.len();
    if be32(head, 8) as usize != size || be32(head, 0x14) as usize != size - BODY {
        return Err(error("stated lengths differ from the file's"));
    }
    if be16(head, 0x0C) != 0x10 || be16(head, 0x0E) != 1 {
        return Err(error("unexpected file header"));
    }
    let name = string_at(data, 0x24)?;
    let table = BODY.saturating_add(be32(head, 0x18) as usize);
    let table_head = bytes(data, table, 8)?;
    let mut at = table + 8;
    let mut entries = Vec::new();
    for _ in 0..be16(table_head, 4) {
        let name = string(data, &mut at)?;
        let place = bytes(data, at, 8)?;
        at += 8;
        entries.push(Entry {
            name,
            at: table.saturating_add(be32(place, 0) as usize),
            size: be32(place, 4) as usize,
            file: data,
        });
    }
    if at - table > be32(table_head, 0) as usize {
        return Err(error("name table longer than it states"));
    }
    Ok((name, entries))
}

/// The project name: its length, two bytes of padding, then the string.
fn string_at(data: &[u8], at: usize) -> Result<String, Error> {
    let len = usize::from(be16(bytes(data, at, 2)?, 0));
    let raw = bytes(data, at + 4, len)?;
    Ok(String::from_utf8_lossy(raw.split(|&c| c == 0).next().unwrap_or_default()).into_owned())
}

fn float(b: &[u8], at: usize) -> f32 {
    f32::from_bits(be32(b, at))
}

fn floats<const N: usize>(b: &[u8], at: usize) -> [f32; N] {
    std::array::from_fn(|i| float(b, at + i * 4))
}

/// One TEV stage as the draw setting states it (GX argument and operation
/// numbers).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TevStage {
    pub texture: u8,
    /// a, b, c, d.
    pub color: [u8; 4],
    /// op, bias, scale, clamp, output register.
    pub color_op: [u8; 5],
    pub alpha: [u8; 4],
    pub alpha_op: [u8; 5],
    pub konst_color: u8,
    pub konst_alpha: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lighting {
    pub mode: u8,
    pub kind: u8,
    pub ambient: [u8; 4],
    pub diffuse: [u8; 4],
    pub radius: f32,
    pub position: [f32; 3],
}

/// How an emitter's particles are drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawSetting {
    pub flags: u16,
    /// comparison 0, comparison 1, operation.
    pub alpha_compare: [u8; 3],
    /// How many of `tev` are used.
    pub tev_count: u8,
    pub unk_clamp: u8,
    pub indirect_stages: u8,
    pub tev: [TevStage; 4],
    /// type, source factor, destination factor, logic op.
    pub blend: [u8; 4],
    /// rasterised colour, 3 TEV registers, 4 constant registers.
    pub color_input: [u8; 8],
    pub alpha_input: [u8; 8],
    pub z_compare: u8,
    pub alpha_flicker_type: u8,
    pub alpha_flicker_cycle: u16,
    pub alpha_flicker_random: u8,
    pub alpha_flicker_amplitude: u8,
    pub lighting: Lighting,
    /// 2 by 3, row by row.
    pub indirect_matrix: [f32; 6],
    pub indirect_scale_exponent: i8,
    pub pivot: [i8; 2],
    /// 0 point, 1 line, 2 free, 3 billboard, 4 directional, 5 stripe,
    /// 6 smooth stripe.
    pub particle_type: u8,
    /// Assist, movement direction, rotation axis, and three bytes whose
    /// meaning depends on `particle_type`.
    pub type_option: u8,
    pub type_direction: u8,
    pub type_axis: u8,
    pub type_options: [u8; 3],
    pub z_offset: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmitterDesc {
    pub common_flags: u32,
    /// The low byte is the emitter's shape: 0 disc, 1 line, 5 cube,
    /// 7 cylinder, 8 sphere, 9 point, 10 torus.
    pub emit_flags: u32,
    pub emitter_life: u16,
    pub particle_life: u16,
    pub particle_life_random: i8,
    pub inherit_child_particle_translate: i8,
    pub emit_interval_random: i8,
    pub emission_random: i8,
    pub emission: f32,
    pub emission_start: u16,
    pub emission_past: u16,
    pub emission_interval: u16,
    pub inherit_particle_translate: i8,
    pub inherit_child_emitter_translate: i8,
    /// Sizes of the shape.
    pub shape: [f32; 6],
    pub divisions: u16,
    pub velocity_random: i8,
    pub momentum_random: i8,
    pub power_radiation: f32,
    pub power_y: f32,
    pub power_random: f32,
    pub power_normal: f32,
    pub diffusion_normal: f32,
    pub power_direction: f32,
    pub diffusion_direction: f32,
    pub direction: [f32; 3],
    pub scale: [f32; 3],
    pub rotate: [f32; 3],
    pub translate: [f32; 3],
    /// near, far, minimum emission, alpha.
    pub lod: [u8; 4],
    pub random_seed: u32,
    pub user_data: [u8; 8],
    pub draw: DrawSetting,
}

impl EmitterDesc {
    /// `b` holds at least [`DESC`] bytes.
    fn parse(b: &[u8]) -> Self {
        let signed = |at: usize| b[at] as i8;
        // The draw setting starts here.
        let d = &b[0x94..DESC];
        let tev = std::array::from_fn(|i| TevStage {
            texture: d[0x08 + i],
            color: array(d, 0x0C + i * 4),
            color_op: array(d, 0x1C + i * 5),
            alpha: array(d, 0x30 + i * 4),
            alpha_op: array(d, 0x40 + i * 5),
            konst_color: d[0x54 + i],
            konst_alpha: d[0x58 + i],
        });
        let draw = DrawSetting {
            flags: be16(d, 0),
            alpha_compare: array(d, 2),
            tev_count: d[5],
            unk_clamp: d[6],
            indirect_stages: d[7],
            tev,
            blend: array(d, 0x5C),
            color_input: array(d, 0x60),
            alpha_input: array(d, 0x68),
            z_compare: d[0x70],
            alpha_flicker_type: d[0x71],
            alpha_flicker_cycle: be16(d, 0x72),
            alpha_flicker_random: d[0x74],
            alpha_flicker_amplitude: d[0x75],
            lighting: Lighting {
                mode: d[0x76],
                kind: d[0x77],
                ambient: array(d, 0x78),
                diffuse: array(d, 0x7C),
                radius: float(d, 0x80),
                position: floats(d, 0x84),
            },
            indirect_matrix: floats(d, 0x90),
            indirect_scale_exponent: d[0xA8] as i8,
            pivot: [d[0xA9] as i8, d[0xAA] as i8],
            particle_type: d[0xAC],
            type_option: d[0xAD],
            type_direction: d[0xAE],
            type_axis: d[0xAF],
            type_options: array(d, 0xB0),
            z_offset: float(d, 0xB4),
        };
        Self {
            common_flags: be32(b, 0),
            emit_flags: be32(b, 4),
            emitter_life: be16(b, 8),
            particle_life: be16(b, 0x0A),
            particle_life_random: signed(0x0C),
            inherit_child_particle_translate: signed(0x0D),
            emit_interval_random: signed(0x0E),
            emission_random: signed(0x0F),
            emission: float(b, 0x10),
            emission_start: be16(b, 0x14),
            emission_past: be16(b, 0x16),
            emission_interval: be16(b, 0x18),
            inherit_particle_translate: signed(0x1A),
            inherit_child_emitter_translate: signed(0x1B),
            shape: floats(b, 0x1C),
            divisions: be16(b, 0x34),
            velocity_random: signed(0x36),
            momentum_random: signed(0x37),
            power_radiation: float(b, 0x38),
            power_y: float(b, 0x3C),
            power_random: float(b, 0x40),
            power_normal: float(b, 0x44),
            diffusion_normal: float(b, 0x48),
            power_direction: float(b, 0x4C),
            diffusion_direction: float(b, 0x50),
            direction: floats(b, 0x54),
            scale: floats(b, 0x60),
            rotate: floats(b, 0x6C),
            translate: floats(b, 0x78),
            lod: array(b, 0x84),
            random_seed: be32(b, 0x88),
            user_data: array(b, 0x8C),
            draw,
        }
    }
}

/// The scale, rotation and translation of one texture layer.
#[derive(Clone, Debug, PartialEq)]
pub struct TextureLayer {
    pub scale: [f32; 2],
    pub rotate: f32,
    pub translate: [f32; 2],
    /// Name of a texture in a `.breft`; empty if the layer has none.
    pub texture: String,
}

/// The values a particle starts with.
#[derive(Clone, Debug, PartialEq)]
pub struct Particle {
    /// RGBA: layer 1 primary and secondary, layer 2 primary and secondary.
    pub colors: [[u8; 4]; 4],
    pub size: [f32; 2],
    pub scale: [f32; 2],
    pub rotate: [f32; 3],
    /// The two textures and the indirect one.
    pub layers: [TextureLayer; 3],
    pub texture_wrap: u16,
    pub texture_reverse: u8,
    pub alpha_refs: [u8; 2],
    pub rotate_offset_random: [u8; 3],
    pub rotate_offset: [f32; 3],
}

impl Particle {
    fn parse(b: &[u8]) -> Result<Self, Error> {
        let fixed = bytes(b, 0, PARTICLE)?;
        let mut at = PARTICLE;
        let mut names: [String; 3] = Default::default();
        for name in &mut names {
            *name = string(b, &mut at)?;
        }
        let mut names = names.into_iter();
        // 0x68..0x74 are the three texture pointers the game fills in.
        let layers = std::array::from_fn(|i| TextureLayer {
            scale: floats(fixed, 0x2C + i * 8),
            rotate: float(fixed, 0x44 + i * 4),
            translate: floats(fixed, 0x50 + i * 8),
            texture: names.next().unwrap_or_default(),
        });
        Ok(Self {
            colors: std::array::from_fn(|i| array(fixed, i * 4)),
            size: floats(fixed, 0x10),
            scale: floats(fixed, 0x18),
            rotate: floats(fixed, 0x20),
            layers,
            texture_wrap: be16(fixed, 0x74),
            texture_reverse: fixed[0x76],
            alpha_refs: [fixed[0x77], fixed[0x78]],
            rotate_offset_random: array(fixed, 0x79),
            rotate_offset: floats(fixed, 0x7C),
        })
    }
}

/// One animated value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Curve {
    /// Magic `0xAB` instead of `0xAC`: the values are baked per frame.
    pub baked: bool,
    /// What is animated; for particle values, an offset into the parameters.
    pub target: u8,
    /// 0 byte, 2 post field, 3 float, 4 texture, 5 child, 6 rotation,
    /// 7 field, 11 emitter float.
    pub kind: u8,
    /// Which components of the target are animated.
    pub enabled: u8,
    pub process_flags: u8,
    pub loop_count: u8,
    pub random_seed: u16,
    pub frames: u16,
    pub keys: Vec<u8>,
    pub ranges: Vec<u8>,
    pub randoms: Vec<u8>,
    /// Textures or child emitters the curve switches between.
    pub names: Vec<String>,
    pub infos: Vec<u8>,
}

impl Curve {
    fn parse(b: &[u8]) -> Result<Self, Error> {
        let head = bytes(b, 0, CURVE_HEADER)?;
        if head[0] != 0xAC && head[0] != 0xAB {
            return Err(Error(format!("curve magic {:#x}", head[0])));
        }
        let mut at = CURVE_HEADER;
        let mut table = |i: usize| -> Result<&[u8], Error> {
            let part = bytes(b, at, be32(head, 0x0C + i * 4) as usize)?;
            at += part.len();
            Ok(part)
        };
        let (keys, ranges, randoms, name_table, infos) = (table(0)?, table(1)?, table(2)?, table(3)?, table(4)?);
        if at != b.len() {
            return Err(Error(format!("curve of {} bytes has tables for {at}", b.len())));
        }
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
            baked: head[0] == 0xAB,
            target: head[1],
            kind: head[2],
            enabled: head[3],
            process_flags: head[4],
            loop_count: head[5],
            random_seed: be16(head, 6),
            frames: be16(head, 8),
            keys: keys.to_vec(),
            ranges: ranges.to_vec(),
            randoms: randoms.to_vec(),
            names,
            infos: infos.to_vec(),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Emitter {
    pub name: String,
    pub desc: EmitterDesc,
    pub particle: Particle,
    pub particle_curves: Vec<Curve>,
    /// How many of `particle_curves` run once, when the particle is made.
    pub particle_initial_curves: u16,
    pub emitter_curves: Vec<Curve>,
    pub emitter_initial_curves: u16,
}

/// A curve list's header: the initial count and the curve lengths. The pointer
/// words between them are filled in by the game.
fn curve_sizes(data: &[u8], at: &mut usize) -> Result<(u16, Vec<usize>), Error> {
    let head = bytes(data, *at, 4)?;
    let (count, initial) = (usize::from(be16(head, 0)), be16(head, 2));
    let sizes = bytes(data, *at + 4 + count * 4, count * 4)?;
    *at += 4 + count * 8;
    Ok((initial, sizes.chunks_exact(4).map(|s| be32(s, 0) as usize).collect()))
}

fn curves(data: &[u8], at: &mut usize, sizes: &[usize]) -> Result<Vec<Curve>, Error> {
    sizes
        .iter()
        .map(|&size| {
            let curve = Curve::parse(bytes(data, *at, size)?)?;
            *at += size;
            Ok(curve)
        })
        .collect()
}

impl Emitter {
    fn parse(entry: &Entry) -> Result<Self, Error> {
        let data = bytes(entry.file, entry.at, entry.size)?;
        let head = bytes(data, 0, 8)?;
        if be32(head, 4) as usize != DESC {
            return Err(Error(format!("emitter description of {} bytes", be32(head, 4))));
        }
        let desc = EmitterDesc::parse(bytes(data, 8, DESC)?);
        let mut at = 8 + DESC;
        let len = be32(bytes(data, at, 4)?, 0) as usize;
        let particle = Particle::parse(bytes(data, at + 4, len)?)?;
        at += 4 + len;
        let (particle_initial_curves, particle_sizes) = curve_sizes(data, &mut at)?;
        let (emitter_initial_curves, emitter_sizes) = curve_sizes(data, &mut at)?;
        let particle_curves = curves(data, &mut at, &particle_sizes)?;
        let emitter_curves = curves(data, &mut at, &emitter_sizes)?;
        if at != data.len() {
            return Err(Error(format!("{} bytes after the last curve", data.len() - at)));
        }
        Ok(Self {
            name: entry.name.clone(),
            desc,
            particle,
            particle_curves,
            particle_initial_curves,
            emitter_curves,
            emitter_initial_curves,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Breff {
    pub name: String,
    pub emitters: Vec<Emitter>,
}

impl Breff {
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let (name, entries) = project(data, b"REFF")?;
        let emitters = entries
            .iter()
            .map(|e| Emitter::parse(e).map_err(|err| Error(format!("emitter {}: {err}", e.name))))
            .collect::<Result<_, _>>()?;
        Ok(Self { name, emitters })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn put16(b: &mut [u8], at: usize, v: u16) {
        b[at..at + 2].copy_from_slice(&v.to_be_bytes());
    }

    fn put32(b: &mut [u8], at: usize, v: u32) {
        b[at..at + 4].copy_from_slice(&v.to_be_bytes());
    }

    fn name_bytes(name: &str) -> Vec<u8> {
        let mut b = (name.len() as u16 + 1).to_be_bytes().to_vec();
        b.extend_from_slice(name.as_bytes());
        b.push(0);
        b
    }

    /// An authored project file: `entries` are name, the size the table
    /// states, and the bytes.
    pub(crate) fn file(magic: &[u8; 4], entries: &[(&str, usize, Vec<u8>)]) -> Vec<u8> {
        let mut b = vec![0u8; 0x30];
        b[..4].copy_from_slice(magic);
        b[0x10..0x14].copy_from_slice(magic);
        put16(&mut b, 4, 0xFEFF);
        put16(&mut b, 6, VERSION);
        put16(&mut b, 0x0C, 0x10);
        put16(&mut b, 0x0E, 1);
        put32(&mut b, 0x18, 0x18);
        put16(&mut b, 0x24, 5);
        b[0x28..0x2C].copy_from_slice(b"test");
        let table = b.len();
        let length = 8 + entries.iter().map(|e| e.0.len() + 11).sum::<usize>();
        b.extend((length as u32).to_be_bytes());
        b.extend((entries.len() as u16).to_be_bytes());
        b.extend([0, 0]);
        let mut offset = length;
        for (name, size, data) in entries {
            b.extend(name_bytes(name));
            b.extend((offset as u32).to_be_bytes());
            b.extend((*size as u32).to_be_bytes());
            offset += data.len();
        }
        assert_eq!(b.len() - table, length);
        entries.iter().for_each(|e| b.extend_from_slice(&e.2));
        let len = b.len();
        put32(&mut b, 8, len as u32);
        put32(&mut b, 0x14, (len - BODY) as u32);
        b
    }

    fn emitter() -> Vec<u8> {
        let mut b = vec![0u8; 8 + DESC];
        put32(&mut b, 4, DESC as u32);
        put32(&mut b, 8 + 4, 9);
        put16(&mut b, 8 + 0x0A, 15);
        put32(&mut b, 8 + 0x10, 1.5f32.to_bits());
        put16(&mut b, 8 + 0x94, 0x6115);
        b[8 + 0x94 + 0x0C] = 2;
        b[8 + 0x94 + 0xAC] = 3;
        put32(&mut b, 8 + 0x94 + 0xB4, 2.0f32.to_bits());

        let mut particle = vec![0u8; PARTICLE];
        particle[..4].copy_from_slice(&[1, 2, 3, 4]);
        put32(&mut particle, 0x10, 23.0f32.to_bits());
        particle[0x77] = 100;
        for name in ["smoke", "", ""] {
            particle.extend(name_bytes(name));
        }
        b.extend((particle.len() as u32).to_be_bytes());
        b.extend(particle);

        let mut names = vec![0, 1, 0, 0];
        names.extend([0; 4]);
        names.extend(name_bytes("child"));
        let mut curve = vec![0u8; CURVE_HEADER];
        curve[..3].copy_from_slice(&[0xAC, 0, 5]);
        put16(&mut curve, 8, 30);
        put32(&mut curve, 0x0C, 4);
        put32(&mut curve, 0x18, names.len() as u32);
        curve.extend([9, 9, 9, 9]);
        curve.extend(names);
        // One particle curve, no emitter curve.
        b.extend([0, 1, 0, 0]);
        b.extend([0; 4]);
        b.extend((curve.len() as u32).to_be_bytes());
        b.extend([0; 4]);
        b.extend(curve);
        b
    }

    #[test]
    fn reads_an_emitter() {
        let e = emitter();
        let breff = Breff::parse(&file(b"REFF", &[("puff", e.len(), e.clone())])).unwrap();
        assert_eq!(breff.name, "test");
        let got = &breff.emitters[0];
        assert_eq!(got.name, "puff");
        assert_eq!((got.desc.emit_flags, got.desc.particle_life, got.desc.emission), (9, 15, 1.5));
        assert_eq!((got.desc.draw.flags, got.desc.draw.tev[0].color[0]), (0x6115, 2));
        assert_eq!((got.desc.draw.particle_type, got.desc.draw.z_offset), (3, 2.0));
        assert_eq!((got.particle.colors[0], got.particle.size[0], got.particle.alpha_refs), ([1, 2, 3, 4], 23.0, [100, 0]));
        assert_eq!(got.particle.layers[0].texture, "smoke");
        let curve = &got.particle_curves[0];
        assert_eq!((curve.kind, curve.frames, curve.keys.len()), (5, 30, 4));
        assert_eq!(curve.names, ["child"]);
        assert!(got.emitter_curves.is_empty());
    }

    #[test]
    fn rejects_bad_files() {
        let e = emitter();
        let good = file(b"REFF", &[("puff", e.len(), e.clone())]);
        assert!(Breff::parse(&good[..good.len() - 1]).is_err());
        assert!(Breff::parse(&file(b"REFT", &[])).is_err());
        assert!(Breff::parse(&file(b"REFF", &[("puff", e.len() - 1, e)])).is_err());
    }
}
