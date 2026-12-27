//! Native, owned reader for the materials of MDL0 v11 models: textures and
//! samplers, texture coordinates, lighting channels, combiner stages, indirect
//! texturing and pixel state.
//!
//! `Archive::load_mdl0_samplers`, `mdl0_tev_program` and their neighbours are
//! separate and narrower: they accept only what the GX path can draw. This
//! reader accepts every material the game ships, and only describes it.
//!
//! A material and its shader keep most state as GX display lists. They are run
//! here into registers and the registers decoded, as the game's own getters in
//! `src/resource/bres.rs` do: `nw4r_g3d_res_tev_gxget_tev_order`,
//! `nw4r_g3d_res_mat_tex_coord_gen_gxget_tex_coord_gen2`,
//! `nw4r_g3d_res_mat_ind_mtx_and_scale_gxget_ind_tex_mtx`,
//! `res_texcoord_get`, `res_color_get` (colour registers) and
//! `res_texcoord_variant_fields` (lighting channels). The sampler records
//! follow `nw4r_g3d_res_tex_pltt_info_bind`, the texture matrices
//! `res_palette_table_copy`. Combiner, swap, depth and blend fields have no
//! getter there and are the GX registers' own layout, the one
//! `Mdl0TevProgram` and `Mdl0PixelState` use.

use super::{float, half, material_display_list, material_sampler_records, relative, word};
use super::{Archive, Error, Member};
use crate::affine::Matrix3x4;

const TEXTURE_SRT: usize = 0x1a8;
const TEXTURE_EFFECT: usize = 0x250;
const CHANNELS: usize = 0x3f0;
/// Parts of the material's display list: pixel, colours, indirect, coordinates.
const PIXEL: std::ops::Range<usize> = 0..0x20;
const COLORS: std::ops::Range<usize> = 0x20..0xa0;
const INDIRECT: std::ops::Range<usize> = 0xa0..0xe0;
const COORDINATES: std::ops::Range<usize> = 0xe0..0x180;
/// The shader's display list: shared state, then a block for two stages each.
const SHADER_SHARED: std::ops::Range<usize> = 0x20..0x80;
const SHADER_PAIR: usize = 0x30;

/// Model material. Its place in the list is the number `SkinDraw::material` has.
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: Box<[u8]>,
    pub translucent: bool,
    /// `GXCullMode`: none, front, back, all.
    pub cull: u8,
    /// Depth is tested before texturing.
    pub depth_before_texture: bool,
    pub light_set: Option<u8>,
    pub fog: Option<u8>,
    pub textures: Vec<MaterialTexture>,
    pub coordinates: Vec<TextureCoordinate>,
    /// How [`TextureSrt`] values make a matrix: Maya, XSI, 3ds Max.
    pub matrix_mode: u32,
    pub channels: Vec<Channel>,
    pub stages: Vec<TevStage>,
    /// Source of red, green, blue and alpha for each swap table.
    pub swap_tables: [[u8; 4]; 4],
    /// Starting values (RGBA) of the combiner's colour registers 0 to 2.
    pub colors: [Option<[i16; 4]>; 3],
    pub constants: [Option<[u8; 4]>; 4],
    pub indirect_stages: Vec<IndirectStage>,
    pub indirect_matrices: [Option<[[f32; 3]; 2]>; 3],
    pub pixel: PixelState,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaterialTexture {
    pub texture: Box<[u8]>,
    pub palette: Option<Box<[u8]>>,
    pub map: u8,
    pub palette_slot: u8,
    /// `GXTexWrapMode` for S and T.
    pub wrap: [u8; 2],
    /// `GXTexFilter`.
    pub min_filter: u8,
    pub mag_filter: u8,
    pub lod_bias: f32,
    /// `GXAnisotropy`.
    pub max_anisotropy: u8,
    pub bias_clamp: bool,
    pub edge_lod: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureCoordinate {
    pub source: CoordinateSource,
    /// Normalized before the second matrix.
    pub normalize: bool,
    /// Row of the second matrix in XF memory, from 0x40.
    pub post_matrix: u8,
    pub srt: TextureSrt,
    /// Camera and light the mapping is made from.
    pub camera: Option<u8>,
    pub light: Option<u8>,
    /// 0 is an ordinary texture coordinate; the others project or reflect.
    pub mapping: u8,
    /// Applied after `srt`, unless the file marks it as identity.
    pub effect: Option<Matrix3x4>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoordinateSource {
    /// A vertex value through a matrix.
    Position { projected: bool },
    Normal { projected: bool },
    Binormal { projected: bool },
    Tangent { projected: bool },
    Texture { index: u8, projected: bool },
    /// Red and green of a lighting channel.
    Channel(u8),
    /// Another coordinate, moved by a light.
    Emboss { coordinate: u8, light: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureSrt {
    /// Bit 0: in use; 1: scale is one; 2: no rotation; 3: no translation.
    pub flags: u8,
    pub scale: [f32; 2],
    /// Degrees.
    pub rotation: f32,
    pub translation: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Channel {
    /// Which of the colours below the game loads.
    pub flags: u32,
    pub material: [u8; 4],
    pub ambient: [u8; 4],
    pub color: ChannelControl,
    pub alpha: ChannelControl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelControl {
    pub lit: bool,
    pub ambient_from_vertex: bool,
    pub material_from_vertex: bool,
    /// Bit per light.
    pub lights: u8,
    /// `GXDiffuseFn`: none, signed, clamped.
    pub diffuse: u8,
    /// `GXAttnFn`: specular, spot, none.
    pub attenuation: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TevStage {
    /// Texture map and coordinate.
    pub texture: Option<(u8, u8)>,
    /// Coordinate the stage names, which an indirect stage uses without a map.
    pub coordinate: u8,
    /// Rasterized colour: 0 and 1 are the channels, 5 and 6 the indirect
    /// alpha, 7 is zero.
    pub channel: u8,
    pub raster_swap: u8,
    pub texture_swap: u8,
    /// `GXTevKColorSel` and `GXTevKAlphaSel`.
    pub constant_color: u8,
    pub constant_alpha: u8,
    /// Inputs a to d as `GXTevColorArg` and `GXTevAlphaArg`.
    pub color: Combiner,
    pub alpha: Combiner,
    pub indirect: IndirectTev,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Combiner {
    pub inputs: [u8; 4],
    pub operation: CombinerOperation,
    pub clamp: bool,
    /// Register written: previous, then 0 to 2.
    pub output: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombinerOperation {
    /// `(d ± lerp(a, b, c) + bias) * scale`; bias 0, +0.5, -0.5; scale 1, 2,
    /// 4, 0.5.
    Blend { subtract: bool, bias: u8, scale: u8 },
    /// `d + (a > b or a == b ? c : 0)`, on R8, GR16, BGR24 or each component.
    Compare { equal: bool, width: u8 },
}

/// What an indirect texture does to a stage's coordinate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndirectTev {
    pub stage: u8,
    pub format: u8,
    /// Bit per component.
    pub bias: u8,
    pub alpha: u8,
    /// `GXIndTexMtxID`; 0 is none.
    pub matrix: u8,
    pub wrap: [u8; 2],
    pub unmodified_lod: bool,
    pub add_previous: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndirectStage {
    pub map: u8,
    pub coordinate: u8,
    /// `GXIndTexScale` for S and T: divides by 2 to that power.
    pub scale: [u8; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelState {
    /// `GXCompare` and reference value, twice, and the `GXAlphaOp` between.
    pub alpha_test: [(u8, u8); 2],
    pub alpha_operation: u8,
    pub depth_test: bool,
    pub depth_function: u8,
    pub depth_write: bool,
    pub blend: bool,
    pub subtract: bool,
    pub logic: bool,
    /// `GXBlendFactor`.
    pub source_factor: u8,
    pub destination_factor: u8,
    pub logic_operation: u8,
    /// Alpha written in place of the drawn one.
    pub constant_alpha: Option<u8>,
}

/// Registers a display list leaves behind. The colour registers share their
/// numbers with the constants; bit 23 tells them apart.
struct Registers {
    bp: [Option<u32>; 256],
    constants: [Option<u32>; 8],
    /// XF 0x1040 to 0x105f.
    coordinates: [Option<u32>; 32],
}

impl Registers {
    fn new() -> Self {
        Self { bp: [None; 256], constants: [None; 8], coordinates: [None; 32] }
    }

    fn run(&mut self, mut list: &[u8]) -> Result<(), Error> {
        let mut mask = 0xff_ffff;
        while let Some(&op) = list.first() {
            let size = match op {
                0 => 1,
                0x61 => 5,
                0x10 => 9,
                _ => return Err(Error::UnsupportedMaterial("MDL0 display list command")),
            };
            let command = list.get(..size).ok_or(Error::Malformed)?;
            list = &list[size..];
            match op {
                0x61 => {
                    let value = word(command, 1);
                    let register = (value >> 24) as usize;
                    let value = value & 0xff_ffff;
                    if register == 0xfe {
                        mask = value;
                        continue;
                    }
                    let slot = match register {
                        0xe0..=0xe7 if value >> 23 != 0 => &mut self.constants[register - 0xe0],
                        _ => &mut self.bp[register],
                    };
                    *slot = Some((slot.unwrap_or(0) & !mask) | (value & mask));
                    mask = 0xff_ffff;
                }
                0x10 => {
                    let register = usize::from(half(command, 3));
                    if half(command, 1) != 0 || !(0x1040..0x1060).contains(&register) {
                        return Err(Error::UnsupportedMaterial("MDL0 XF register"));
                    }
                    self.coordinates[register - 0x1040] = Some(word(command, 5));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn bp(&self, register: usize) -> Result<u32, Error> {
        self.bp[register].ok_or(Error::UnsupportedMaterial("MDL0 register is not set"))
    }
}

fn bits(value: u32, at: u32, count: u32) -> u8 {
    (value >> at & ((1 << count) - 1)) as u8
}

fn bit(value: u32, at: u32) -> bool {
    value >> at & 1 != 0
}

/// The low 11 bits, signed.
fn signed_11(value: u32) -> i16 {
    ((value << 21) as i32 >> 21) as i16
}

fn index(byte: u8) -> Option<u8> {
    (byte < 0x80).then_some(byte)
}

impl<'a> Archive<'a> {
    /// Loads all materials of an MDL0 v11 model, in the order its draw
    /// commands number them. A missing model returns `Ok(None)`.
    pub fn load_materials(&self, model_name: &[u8]) -> Result<Option<Vec<Material>>, Error> {
        let Some(model) = self.mdl0_v11(model_name)? else {
            return Ok(None);
        };
        self.model_records(model, 0x30, 0x40)?
            .iter()
            .map(|material| self.material(model, material))
            .collect::<Result<_, _>>()
            .map(Some)
    }

    fn material(&self, model: &Member<'a>, material: &Member<'a>) -> Result<Material, Error> {
        let bytes = material.bytes;
        let list_at = material_display_list(material)?;
        let [coordinates, channels, stages, indirect] =
            [0x14, 0x15, 0x16, 0x17].map(|at| usize::from(bytes[at]));
        if coordinates > 8 || channels > 2 || !(1..=16).contains(&stages) || indirect > 4 {
            return Err(Error::Malformed);
        }
        let cull = word(bytes, 0x18);
        if cull > 3 {
            return Err(Error::Malformed);
        }
        if word(bytes, 0x34) != 0 || word(bytes, 0x38) != 0 {
            return Err(Error::UnsupportedMaterial("MDL0 material extension data"));
        }

        let link = relative(material.start - model.start, word(bytes, 0x28))
            .filter(|_| word(bytes, 0x28) != 0)
            .ok_or(Error::Malformed)?;
        let shader = self.material_shader(model, material.name, link)?;
        if usize::from(shader[0xc]) != stages {
            return Err(Error::Malformed);
        }

        let list = &bytes[list_at..list_at + COORDINATES.end];
        let mut state = Registers::new();
        for part in [PIXEL, COLORS, INDIRECT, COORDINATES] {
            state.run(&list[part])?;
        }
        state.run(&shader[SHADER_SHARED])?;
        let mut swap_tables = [[0; 4]; 4];
        for (table, channels) in swap_tables.iter_mut().enumerate() {
            let [rg, ba] = [state.bp(0xf6 + table * 2)?, state.bp(0xf7 + table * 2)?];
            *channels = [bits(rg, 0, 2), bits(rg, 2, 2), bits(ba, 0, 2), bits(ba, 2, 2)];
        }
        for pair in 0..stages.div_ceil(2) {
            let at = SHADER_SHARED.end + pair * SHADER_PAIR;
            state.run(&shader[at..at + SHADER_PAIR])?;
        }

        Ok(Material {
            name: material.name.into(),
            translucent: bit(word(bytes, 0x10), 31),
            cull: cull as u8,
            depth_before_texture: bytes[0x1c] != 0,
            light_set: index(bytes[0x1d]),
            fog: index(bytes[0x1e]),
            textures: self.material_textures(material, list_at)?,
            coordinates: (0..coordinates)
                .map(|slot| texture_coordinate(bytes, &state, slot))
                .collect::<Result<_, _>>()?,
            matrix_mode: word(bytes, TEXTURE_SRT + 4),
            channels: (0..channels).map(|slot| channel(bytes, slot)).collect(),
            stages: (0..stages).map(|slot| tev_stage(&state, slot)).collect::<Result<_, _>>()?,
            swap_tables,
            colors: std::array::from_fn(|slot| {
                let [ra, bg] = [state.bp[0xe2 + slot * 2]?, state.bp[0xe3 + slot * 2]?];
                Some([ra, bg >> 12, bg, ra >> 12].map(signed_11))
            }),
            constants: std::array::from_fn(|slot| {
                let [ra, bg] = [state.constants[slot * 2]?, state.constants[slot * 2 + 1]?];
                Some([ra, bg >> 12, bg, ra >> 12].map(|value| value as u8))
            }),
            indirect_stages: (0..indirect)
                .map(|slot| {
                    let shift = slot as u32 * 6;
                    let order = state.bp(0x27)?;
                    let scale = state.bp(0x25 + slot / 2)?;
                    let half = slot as u32 % 2 * 8;
                    Ok(IndirectStage {
                        map: bits(order, shift, 3),
                        coordinate: bits(order, shift + 3, 3),
                        scale: [bits(scale, half, 4), bits(scale, half + 4, 4)],
                    })
                })
                .collect::<Result<_, Error>>()?,
            indirect_matrices: std::array::from_fn(|slot| {
                let at = 6 + slot * 3;
                Some(indirect_matrix([state.bp[at]?, state.bp[at + 1]?, state.bp[at + 2]?]))
            }),
            pixel: pixel_state(&state)?,
        })
    }

    fn material_textures(
        &self,
        material: &Member<'a>,
        list_at: usize,
    ) -> Result<Vec<MaterialTexture>, Error> {
        let count = word(material.bytes, 0x2c) as usize;
        if count == 0 {
            return Ok(Vec::new());
        }
        if count > 8 {
            return Err(Error::Malformed);
        }
        let (at, records) = material_sampler_records(material, count, list_at)?;
        records
            .iter()
            .enumerate()
            .map(|(slot, record)| {
                let base = material.start + at + slot * record.len();
                let small = |at, limit| match word(record, at) {
                    value if value < limit => Ok(value as u8),
                    _ => Err(Error::Malformed),
                };
                let palette = match word(record, 4) {
                    0 => None,
                    delta => Some(self.name_at(base, delta)?.into()),
                };
                Ok(MaterialTexture {
                    texture: self.name_at(base, word(record, 0))?.into(),
                    palette,
                    map: small(0x10, 8)?,
                    palette_slot: small(0x14, 8)?,
                    wrap: [small(0x18, 3)?, small(0x1c, 3)?],
                    min_filter: small(0x20, 6)?,
                    mag_filter: small(0x24, 2)?,
                    lod_bias: float(record, 0x28),
                    max_anisotropy: small(0x2c, 3)?,
                    bias_clamp: record[0x30] != 0,
                    edge_lod: record[0x31] != 0,
                })
            })
            .collect()
    }
}

fn texture_coordinate(
    bytes: &[u8],
    state: &Registers,
    slot: usize,
) -> Result<TextureCoordinate, Error> {
    let unset = Error::UnsupportedMaterial("MDL0 texture coordinate is not set");
    let (Some(control), Some(post)) = (state.coordinates[slot], state.coordinates[slot + 16])
    else {
        return Err(unset);
    };
    let projected = bit(control, 1);
    let row = bits(control, 7, 5);
    let source = match (bits(control, 4, 3), row) {
        (0, 0) => CoordinateSource::Position { projected },
        (0, 1) => CoordinateSource::Normal { projected },
        (0, 3) => CoordinateSource::Binormal { projected },
        (0, 4) => CoordinateSource::Tangent { projected },
        (0, 5..=12) => CoordinateSource::Texture { index: row - 5, projected },
        (2, 2) => CoordinateSource::Channel(0),
        (3, 2) => CoordinateSource::Channel(1),
        (1, _) => CoordinateSource::Emboss {
            coordinate: bits(control, 12, 3),
            light: bits(control, 15, 3),
        },
        _ => return Err(Error::UnsupportedMaterial("MDL0 texture coordinate source")),
    };
    let srt = TEXTURE_SRT + 8 + slot * 0x14;
    let value = |index: usize| float(bytes, srt + index * 4);
    let effect = TEXTURE_EFFECT + slot * 0x34;
    let matrix = std::array::from_fn(|row| {
        std::array::from_fn(|column| float(bytes, effect + 4 + (row * 4 + column) * 4))
    });
    Ok(TextureCoordinate {
        source,
        normalize: bit(post, 8),
        post_matrix: bits(post, 0, 6),
        srt: TextureSrt {
            flags: bits(word(bytes, TEXTURE_SRT), slot as u32 * 4, 4),
            scale: [value(0), value(1)],
            rotation: value(2),
            translation: [value(3), value(4)],
        },
        camera: index(bytes[effect]),
        light: index(bytes[effect + 1]),
        mapping: bytes[effect + 2],
        effect: (bytes[effect + 3] & 1 == 0).then_some(matrix),
    })
}

fn channel(bytes: &[u8], slot: usize) -> Channel {
    let at = CHANNELS + slot * 0x14;
    let color = |at: usize| std::array::from_fn(|index| bytes[at + index]);
    let control = |at| {
        let value = word(bytes, at);
        let (diffuse, attenuation) = match (bit(value, 10), bit(value, 9)) {
            (false, _) => (0, 0),
            (true, false) => (bits(value, 7, 2), 2),
            (true, true) => (bits(value, 7, 2), 1),
        };
        ChannelControl {
            lit: bit(value, 1),
            ambient_from_vertex: bit(value, 6),
            material_from_vertex: bit(value, 0),
            lights: bits(value, 2, 4) | bits(value, 11, 4) << 4,
            diffuse,
            attenuation,
        }
    };
    Channel {
        flags: word(bytes, at),
        material: color(at + 4),
        ambient: color(at + 8),
        color: control(at + 12),
        alpha: control(at + 16),
    }
}

fn tev_stage(state: &Registers, slot: usize) -> Result<TevStage, Error> {
    // Two stages share an order register and a constant register.
    let second = slot as u32 % 2;
    let order = state.bp(0x28 + slot / 2)? >> (second * 12);
    let constant = state.bp(0xf6 + slot / 2)? >> (4 + second * 10);
    let color = state.bp(0xc0 + slot * 2)?;
    let alpha = state.bp(0xc1 + slot * 2)?;
    let indirect = state.bp(0x10 + slot)?;
    let coordinate = bits(order, 3, 3);
    Ok(TevStage {
        texture: bit(order, 6).then_some((bits(order, 0, 3), coordinate)),
        coordinate,
        channel: bits(order, 7, 3),
        raster_swap: bits(alpha, 0, 2),
        texture_swap: bits(alpha, 2, 2),
        constant_color: bits(constant, 0, 5),
        constant_alpha: bits(constant, 5, 5),
        color: combiner(color, [12, 8, 4, 0].map(|at| bits(color, at, 4))),
        alpha: combiner(alpha, [13, 10, 7, 4].map(|at| bits(alpha, at, 3))),
        indirect: IndirectTev {
            stage: bits(indirect, 0, 2),
            format: bits(indirect, 2, 2),
            bias: bits(indirect, 4, 3),
            alpha: bits(indirect, 7, 2),
            matrix: bits(indirect, 9, 4),
            wrap: [bits(indirect, 13, 3), bits(indirect, 16, 3)],
            unmodified_lod: bit(indirect, 19),
            add_previous: bit(indirect, 20),
        },
    })
}

fn combiner(value: u32, inputs: [u8; 4]) -> Combiner {
    let [bias, scale] = [bits(value, 16, 2), bits(value, 20, 2)];
    let operation = match bias {
        3 => CombinerOperation::Compare { equal: bit(value, 18), width: scale },
        _ => CombinerOperation::Blend { subtract: bit(value, 18), bias, scale },
    };
    Combiner { inputs, operation, clamp: bit(value, 19), output: bits(value, 22, 2) }
}

fn indirect_matrix(columns: [u32; 3]) -> [[f32; 3]; 2] {
    let exponent = (0..3).map(|i| i32::from(bits(columns[i], 22, 2)) << (i * 2)).sum::<i32>() - 17;
    let scale = 2f32.powi(exponent) / 1024.0;
    [0, 11].map(|at| columns.map(|column| f32::from(signed_11(column >> at)) * scale))
}

fn pixel_state(state: &Registers) -> Result<PixelState, Error> {
    let [alpha, depth, blend, constant] =
        [state.bp(0xf3)?, state.bp(0x40)?, state.bp(0x41)?, state.bp(0x42)?];
    Ok(PixelState {
        alpha_test: [
            (bits(alpha, 16, 3), bits(alpha, 0, 8)),
            (bits(alpha, 19, 3), bits(alpha, 8, 8)),
        ],
        alpha_operation: bits(alpha, 22, 2),
        depth_test: bit(depth, 0),
        depth_function: bits(depth, 1, 3),
        depth_write: bit(depth, 4),
        blend: bit(blend, 0),
        subtract: bit(blend, 11),
        logic: bit(blend, 1),
        source_factor: bits(blend, 8, 3),
        destination_factor: bits(blend, 5, 3),
        logic_operation: bits(blend, 12, 4),
        constant_alpha: bit(constant, 8).then_some(constant as u8),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: usize = 0x80;
    const MATERIAL: usize = MODEL + 0x100;
    const SHADER: usize = MODEL + 0x700;
    const TEXTURE: usize = MATERIAL + 0x418;
    const LIST: usize = MATERIAL + 0x480;

    fn put(out: &mut [u8], at: usize, bytes: &[u8]) {
        out[at..at + bytes.len()].copy_from_slice(bytes);
    }

    fn set(out: &mut [u8], at: usize, value: u32) {
        put(out, at, &value.to_be_bytes());
    }

    /// BP writes, one after another.
    fn bp(out: &mut [u8], at: usize, values: &[u32]) {
        for (index, value) in values.iter().enumerate() {
            out[at + index * 5] = 0x61;
            set(out, at + index * 5 + 1, *value);
        }
    }

    fn directory(out: &mut [u8], at: usize, name: usize, data: usize) {
        for (offset, value) in [
            (0, 40),
            (4, 1),
            (8, 0xffff_0000),
            (0x20, (name - at) as u32),
            (0x24, (data - at) as u32),
        ] {
            set(out, at + offset, value);
        }
    }

    /// An archive with model `m`, whose material `skin` has one texture, two
    /// coordinates, one channel, two stages and one indirect stage.
    fn archive() -> Vec<u8> {
        let mut out = vec![0; SHADER + 0x200];
        let mut name = |text: &[u8]| {
            let at = out.len() + 4;
            out.extend((text.len() as u32).to_be_bytes());
            out.extend(text);
            out.push(0);
            out.resize(out.len().next_multiple_of(4), 0);
            at
        };
        let [folder, model, skin, image, colors] =
            [&b"3DModels(NW4R)"[..], b"m", b"skin", b"image", b"colors"].map(&mut name);
        let length = out.len() as u32;
        put(&mut out, 0, b"bres\xfe\xff\0\0");
        set(&mut out, 8, length);
        set(&mut out, 12, 0x0010_0002);
        put(&mut out, 0x10, b"root");
        set(&mut out, 0x14, 0x60);
        directory(&mut out, 0x18, folder, 0x40);
        directory(&mut out, 0x40, model, MODEL);

        put(&mut out, MODEL, b"MDL0");
        for (offset, value) in [
            (4, (SHADER + 0x200 - MODEL) as u32),
            (8, 11),
            (12, (MODEL as u32).wrapping_neg()),
            (0x30, 0x90),
            (0x34, 0xb8),
            (0x48, (model - MODEL) as u32),
        ] {
            set(&mut out, MODEL + offset, value);
        }
        directory(&mut out, MODEL + 0x90, skin, MATERIAL);
        directory(&mut out, MODEL + 0xb8, skin, SHADER);

        for (offset, value) in [
            (0, 0x600),
            (4, ((MATERIAL - MODEL) as u32).wrapping_neg()),
            (8, (skin - MATERIAL) as u32),
            (0x10, 0x8000_0000),
            (0x14, 0x0201_0201),
            (0x18, 2),
            (0x1c, 0x0103_ff00),
            (0x28, (SHADER - MATERIAL) as u32),
            (0x2c, 1),
            (0x30, 0x418),
            (0x3c, 0x480),
            (0x1a8, 0x7f),
            (0x1ac, 1),
            (0x1b0, 1f32.to_bits()),
            (0x1b8, 45f32.to_bits()),
            (0x1c0, (-0.5f32).to_bits()),
            (0x250, 0xffff_0001),
            (0x284, 0x02ff_0100),
            (0x288, 0.25f32.to_bits()),
            (0x3f0, 0x3f),
            (0x3f4, 0x0102_0304),
            (0x3f8, 0x0506_0708),
            // Lit by lights 0 and 7 with clamped diffuse and spot falloff.
            (0x3fc, 0x4000 | 0x700 | 0x40 | 4 | 2),
            (0x400, 1),
        ] {
            set(&mut out, MATERIAL + offset, value);
        }
        for (offset, value) in [
            (0, (image - TEXTURE) as u32),
            (4, (colors - TEXTURE) as u32),
            (0x10, 3),
            (0x14, 2),
            (0x18, 1),
            (0x1c, 2),
            (0x20, 5),
            (0x24, 1),
            (0x28, (-1.5f32).to_bits()),
        ] {
            set(&mut out, TEXTURE + offset, value);
        }
        out[TEXTURE + 0x31] = 1;

        // Alpha > 5 and always; depth less-or-equal with writes; alpha blend.
        bp(&mut out, LIST, &[0xf33c_0005, 0x4000_0017, 0xfe00_ffe3, 0x4100_04a1, 0x4200_0180]);
        bp(&mut out, LIST + 0x20, &[0xe27f_f7ff, 0xe300_1002, 0xe300_1002, 0xe300_1002]);
        bp(&mut out, LIST + 0x60, &[0xe080_4001, 0xe180_2003]);
        // Matrix 0: exponent 17 - 17, first column (1, -1/1024).
        bp(&mut out, LIST + 0xa0, &[0x2500_0021, 0x2600_0000, 0x067f_fc00, 0x0700_0000]);
        bp(&mut out, LIST + 0xa0 + 20, &[0x0840_0000]);
        for (index, [register, value]) in
            [[0x1040, 5 << 7], [0x1050, 0x100 | 61], [0x1041, 0x20 | 2 << 7], [0x1051, 3]]
                .into_iter()
                .enumerate()
        {
            let at = LIST + 0xe0 + index * 9;
            out[at] = 0x10;
            set(&mut out, at + 1, register);
            set(&mut out, at + 5, value);
        }

        set(&mut out, SHADER, 0x200);
        set(&mut out, SHADER + 4, ((SHADER - MODEL) as u32).wrapping_neg());
        out[SHADER + 0xc] = 2;
        for (index, value) in [4, 14, 0, 12, 5, 12, 10, 12].into_iter().enumerate() {
            let register = (0xf6 + index as u32) << 24;
            bp(&mut out, SHADER + 0x20 + index * 10, &[0xfe00_000f, register | value]);
        }
        bp(&mut out, SHADER + 0x70, &[0x2700_000b]);
        bp(
            &mut out,
            SHADER + 0x80,
            &[
                0xfeff_fff0,
                // Constants 12 and 28, then 1 and 2; its low bits are masked.
                0xf600_000f | 12 << 4 | 28 << 9 | 1 << 14 | 2 << 19,
                // Map 3 by coordinate 1 with channel 0; no map, channel zero.
                0x2800_0000 | 0x4b | (7 << 7) << 12,
                0xc008_f8af,
                0xc2c7_1234,
                0xc108_ff84,
                0xc300_0000,
                0x1010_0a13,
                0x1100_0000,
            ],
        );
        out
    }

    fn load(bytes: &[u8]) -> Result<Vec<Material>, Error> {
        Ok(Archive::parse(bytes)?.load_materials(b"m")?.unwrap())
    }

    #[test]
    fn reads_textures_coordinates_and_channels() {
        let bytes = archive();
        assert!(Archive::parse(&bytes).unwrap().load_materials(b"n").unwrap().is_none());
        let materials = load(&bytes).unwrap();
        let [material] = &materials[..] else { panic!() };
        assert_eq!(*material.name, *b"skin");
        assert!(material.translucent && material.depth_before_texture);
        assert_eq!((material.cull, material.light_set, material.fog), (2, Some(3), None));
        assert_eq!(
            material.textures,
            [MaterialTexture {
                texture: b"image"[..].into(),
                palette: Some(b"colors"[..].into()),
                map: 3,
                palette_slot: 2,
                wrap: [1, 2],
                min_filter: 5,
                mag_filter: 1,
                lod_bias: -1.5,
                max_anisotropy: 0,
                bias_clamp: false,
                edge_lod: true,
            }]
        );
        let [first, second] = &material.coordinates[..] else { panic!() };
        assert_eq!(first.source, CoordinateSource::Texture { index: 0, projected: false });
        assert_eq!((first.normalize, first.post_matrix), (true, 61));
        assert_eq!((first.srt.flags, first.srt.scale, first.srt.rotation), (15, [1.0, 0.0], 45.0));
        assert_eq!((first.srt.translation, material.matrix_mode), ([0.0, -0.5], 1));
        assert_eq!((first.camera, first.light, first.mapping), (None, None, 0));
        assert!(first.effect.is_none());
        assert_eq!((second.source, second.srt.flags), (CoordinateSource::Channel(0), 7));
        assert_eq!((second.camera, second.light, second.mapping), (Some(2), None, 1));
        assert_eq!(second.effect.unwrap()[0], [0.25, 0.0, 0.0, 0.0]);

        let [channel] = material.channels[..] else { panic!() };
        assert_eq!((channel.material, channel.ambient), ([1, 2, 3, 4], [5, 6, 7, 8]));
        assert_eq!(
            channel.color,
            ChannelControl {
                lit: true,
                ambient_from_vertex: true,
                material_from_vertex: false,
                lights: 0x81,
                diffuse: 2,
                attenuation: 1,
            }
        );
        assert!(channel.alpha.material_from_vertex && !channel.alpha.lit);
    }

    #[test]
    fn reads_combiner_indirect_and_pixel_state() {
        let material = load(&archive()).unwrap().remove(0);
        assert_eq!(material.swap_tables, [[0, 1, 2, 3], [0, 0, 0, 3], [1, 1, 0, 3], [2, 2, 0, 3]]);
        assert_eq!(material.colors, [Some([-1, 1, 2, -1]), None, None]);
        assert_eq!(material.constants, [Some([1, 2, 3, 4]), None, None, None]);
        let [first, second] = &material.stages[..] else { panic!() };
        assert_eq!((first.texture, first.channel), (Some((3, 1)), 0));
        assert_eq!((second.texture, second.channel), (None, 7));
        assert_eq!((first.constant_color, first.constant_alpha), (12, 28));
        assert_eq!((second.constant_color, second.constant_alpha), (1, 2));
        assert_eq!((first.raster_swap, first.texture_swap), (0, 1));
        let plain = CombinerOperation::Blend { subtract: false, bias: 0, scale: 0 };
        let combiner = Combiner { inputs: [15, 8, 10, 15], operation: plain, clamp: true, output: 0 };
        assert_eq!(first.color, combiner);
        assert_eq!(first.alpha, Combiner { inputs: [7, 7, 7, 0], ..combiner });
        assert_eq!(second.color.inputs, [1, 2, 3, 4]);
        assert_eq!(second.color.operation, CombinerOperation::Compare { equal: true, width: 0 });
        assert_eq!((second.color.clamp, second.color.output), (false, 3));
        assert_eq!(
            first.indirect,
            IndirectTev {
                stage: 3,
                format: 0,
                bias: 1,
                alpha: 0,
                matrix: 5,
                wrap: [0, 0],
                unmodified_lod: false,
                add_previous: true,
            }
        );
        let stage = IndirectStage { map: 3, coordinate: 1, scale: [1, 2] };
        assert_eq!(material.indirect_stages, [stage]);
        let step = 1.0 / 1024.0;
        assert_eq!(
            material.indirect_matrices,
            [Some([[-1.0, 0.0, 0.0], [-step, 0.0, 0.0]]), None, None]
        );
        assert_eq!(
            material.pixel,
            PixelState {
                alpha_test: [(4, 5), (7, 0)],
                alpha_operation: 0,
                depth_test: true,
                depth_function: 3,
                depth_write: true,
                blend: true,
                subtract: false,
                logic: false,
                source_factor: 4,
                destination_factor: 5,
                logic_operation: 0,
                constant_alpha: Some(0x80),
            }
        );
    }

    #[test]
    fn refuses_bad_materials() {
        for (at, byte) in [
            (MATERIAL + 0x14, 9),       // coordinates
            (MATERIAL + 0x14, 3),       // one that no command sets up
            (MATERIAL + 0x16, 3),       // stages the shader does not have
            (MATERIAL + 0x1b, 4),       // cull mode
            (MATERIAL + 0x37, 1),       // extension data
            (MATERIAL + 0x3e, 0xff),    // display list
            (TEXTURE + 1, 0xff),        // name
            (TEXTURE + 0x13, 8),        // map
            (LIST, 0x62),               // command
            (LIST + 0xe0 + 3, 0x20),    // XF register
            (SHADER + 0x80 + 21, 0xc4), // a combiner register left unset
        ] {
            let mut bytes = archive();
            bytes[at] = byte;
            assert!(load(&bytes).is_err(), "byte {at:#x}");
        }
    }
}
