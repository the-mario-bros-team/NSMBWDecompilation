//! Version 10 materials: any number of texture maps, transforms and coordinate
//! generators, authored combiner stages, and the library's default combiners.
//!
//! The record order, the default stages and the stage bit fields follow the
//! repository's translation of `nw4r::lyt::Material` (its constructor and
//! `SetupGX`, `nw4r_lyt_material_ctor` and
//! `layout_material_bind_gx_state_802b3b00` in `src/resource/archive.rs`).
//! Indirect textures, and the default combiner for two or more textures, are
//! refused: no layout of the game uses them.

use super::{
    animation, float_at, parse_blend, parse_tev_color, parse_tev_konst, sampler_settings,
    size_word, texture_srt_transform, u16_at, u32_at, Error, MaterialSource, MaterialTexture,
    ModulateMaterial, RegisterColor, TexGens, MATERIAL_HEADER_BYTES, MAX_TEXGENS,
};
use crate::sh;
use crate::texture::TextureBinding;
use crate::SHADING_WORDS;

pub(super) const MAX_TEXTURES: usize = 8;
const MAX_SRTS: usize = 10;
const MAX_STAGES: usize = 16;
const STAGE_BYTES: usize = 16;
type Stage = [u8; STAGE_BYTES];

/// No texture and no authored stage: C1 times vertex color, both lanes.
const DEFAULT_COLOR_STAGES: [Stage; 1] = [[
    0xff, 4, 0xff, 0, 0x4f, 0xfa, 0, 1, 0x27, 0x75, 0, 1, 0, 0, 0, 0,
]];
/// One texture and no authored stage: C0 to C1 by the texture, then times
/// vertex color. The library leaves the second stage out when every vertex
/// color and the pane opacity are full, where it changes nothing.
const DEFAULT_TEXTURE_STAGES: [Stage; 2] = [
    [
        0, 0xff, 0, 0, 0x42, 0xf8, 0, 1, 0x21, 0x74, 0, 1, 0, 0, 0, 0,
    ],
    [
        0xff, 4, 0xff, 0, 0x0f, 0xfa, 0, 1, 0x07, 0x75, 0, 1, 0, 0, 0, 0,
    ],
];

#[derive(Clone, Copy)]
pub(super) struct Program {
    pub map_count: u8,
    pub maps: [MaterialTexture; MAX_TEXTURES],
    pub srt_count: u8,
    pub srts: [[f32; 5]; MAX_SRTS],
    texgen_count: u8,
    /// Index of the transform each generated coordinate uses.
    texgens: [Option<u8>; MAX_TEXGENS],
    stage_count: u8,
    order: [u32; 8],
    combiners: [u32; 2 * MAX_STAGES],
    /// Konst selectors, without the swap tables.
    konst_selectors: [u32; 8],
    /// C0, C1 and C2 as pairs of BP words.
    pub colors: [[u32; 2]; 3],
    pub konst: [u32; 8],
}

impl Program {
    /// Reads a material record of a version 10 layout.
    pub fn parse_material(record: &[u8], offset: usize) -> Result<ModulateMaterial, Error> {
        let unsupported = |feature| Error::UnsupportedFeature { offset, feature };
        let malformed = Error::MalformedSection { offset };
        let flags = u32_at(record, 60);
        let field = |shift: u32, bits: u32| (flags >> shift & ((1 << bits) - 1)) as usize;
        let (map_count, srt_count, texgen_count) = (field(0, 4), field(4, 4), field(8, 4));
        let has_swap = field(12, 1) != 0;
        let (indirect_srts, indirect_stages) = (field(13, 2), field(15, 3));
        let stage_count = field(18, 5);
        let has_alpha_compare = field(23, 1) != 0;
        let has_blend = field(24, 1) != 0;
        let has_channels = field(25, 1) != 0;
        let has_color = field(27, 1) != 0;
        if field(26, 1) != 0 || field(28, 4) != 0 {
            return Err(unsupported("material structure flags"));
        }
        if indirect_srts != 0 || indirect_stages != 0 {
            return Err(unsupported("indirect texture"));
        }
        if map_count > MAX_TEXTURES
            || srt_count > MAX_SRTS
            || texgen_count > MAX_TEXGENS
            || stage_count > MAX_STAGES
            || (map_count == 0) != (texgen_count == 0)
        {
            return Err(unsupported("material structure flags"));
        }

        let mut rest = &record[MATERIAL_HEADER_BYTES..];
        let mut take = |bytes: usize| -> Result<&[u8], Error> {
            let (taken, tail) = rest.split_at_checked(bytes).ok_or(malformed)?;
            rest = tail;
            Ok(taken)
        };
        let mut maps = [MaterialTexture {
            slot: 0,
            sampler: 0,
            srt: None,
        }; MAX_TEXTURES];
        for (map, bytes) in maps.iter_mut().zip(take(map_count * 4)?.as_chunks::<4>().0) {
            map.slot = u16_at(bytes, 0);
            map.sampler = sampler_settings(u16_at(bytes, 2))
                .ok_or_else(|| unsupported("texture sampling mode"))?;
        }
        let mut srts = [[0.0; 5]; MAX_SRTS];
        for (srt, bytes) in srts.iter_mut().zip(take(srt_count * 20)?.as_chunks::<20>().0) {
            *srt = std::array::from_fn(|i| float_at(bytes, i * 4));
            texture_srt_transform(*srt, true).ok_or_else(|| unsupported("texture SRT"))?;
        }
        let mut texgens = [None; MAX_TEXGENS];
        for (texgen, bytes) in texgens
            .iter_mut()
            .zip(take(texgen_count * 4)?.as_chunks::<4>().0)
        {
            // GX_TG_MTX2x4 from TEX0, the one coordinate set panes are read with.
            *texgen = match *bytes {
                [1, 4, 60, _] => None,
                [1, 4, matrix, _]
                    if matrix >= 30
                        && (matrix - 30) % 3 == 0
                        && usize::from((matrix - 30) / 3) < srt_count.min(texgen_count) =>
                {
                    Some((matrix - 30) / 3)
                }
                _ => return Err(unsupported("texture coordinate generation")),
            };
        }
        let mut word = |present: bool, default: [u8; 4]| -> Result<[u8; 4], Error> {
            if present {
                Ok(take(4)?.try_into().unwrap())
            } else {
                Ok(default)
            }
        };
        let channels = word(has_channels, [1, 1, 0, 0])?;
        let mat_color = word(has_color, [255; 4])?;
        let swap_tables = word(has_swap, [0xe4, 0xc0, 0xd5, 0xea])?;
        let [r, g, b, a] = mat_color;
        // A register color is authored but unused where the vertex color is
        // selected.
        let register_color = match channels {
            [1, 1, 0, 0] => None,
            [0, 0, 0, 0] => Some(RegisterColor::Rgba(mat_color)),
            [0, 1, 0, 0] => Some(RegisterColor::Rgb([r, g, b])),
            [1, 0, 0, 0] => Some(RegisterColor::Alpha(a)),
            _ => return Err(unsupported("material raster channel")),
        };
        let authored = take(stage_count * STAGE_BYTES)?.as_chunks().0;
        let mut word = |present: bool, default: [u8; 4]| -> Result<[u8; 4], Error> {
            if present {
                Ok(take(4)?.try_into().unwrap())
            } else {
                Ok(default)
            }
        };
        let alpha_compare = word(has_alpha_compare, [0x77, 0, 0, 0])?;
        let blend = word(has_blend, [1, 4, 5, 15])?;
        if rest.iter().any(|&byte| byte != 0) {
            return Err(unsupported("material trailing data"));
        }

        let stages: &[Stage] = match (stage_count, map_count) {
            (0, 0) => &DEFAULT_COLOR_STAGES,
            (0, 1) => &DEFAULT_TEXTURE_STAGES,
            (0, _) => return Err(unsupported("default combiner of several textures")),
            _ => authored,
        };
        let register =
            |at| parse_tev_color(record, at).ok_or_else(|| unsupported("signed TEV color"));
        let mut program = Self {
            map_count: map_count as u8,
            maps,
            srt_count: srt_count as u8,
            srts,
            texgen_count: texgen_count as u8,
            texgens,
            stage_count: stages.len() as u8,
            order: [0; 8],
            combiners: [0; 2 * MAX_STAGES],
            konst_selectors: [0; 8],
            colors: [register(20)?, register(28)?, register(36)?],
            konst: parse_tev_konst(record),
        };
        for (index, stage) in stages.iter().enumerate() {
            program
                .add_stage(index, stage)
                .ok_or_else(|| unsupported("material TEV stage"))?;
        }
        let (alpha_compare, blend) = parse_blend(alpha_compare, blend, offset)?;
        Ok(ModulateMaterial {
            name: animation::material_name(record),
            offset,
            source: if map_count == 0 {
                MaterialSource::VertexOffset
            } else {
                MaterialSource::Texture(maps[0])
            },
            program: Some(program),
            c1: None,
            konst: None,
            two_stage: false,
            authored_register_color: has_color,
            register_color,
            swap_tables,
            swap_selectors: 0,
            alpha_compare,
            blend,
        })
    }

    /// Packs one 16-byte stage into BP words as the GX setters do.
    fn add_stage(&mut self, index: usize, stage: &Stage) -> Option<()> {
        let [coord, channel, map, extra, color @ .., _, warp, wraps, signs] = *stage;
        // The map's ninth bit is GX_TEXMAP_DISABLE.
        let textured = map != 0xff && extra & 1 == 0;
        let coord = match coord {
            0xff if !textured => 0,
            _ if coord < self.texgen_count => u32::from(coord),
            _ => return None,
        };
        let map = match map {
            0xff => 0,
            _ if map < self.map_count => u32::from(map),
            _ => return None,
        };
        let channel = match channel {
            4 => 0,        // GX_COLOR0A0
            6 | 0xff => 7, // GX_COLOR_ZERO, GX_COLOR_NULL
            _ => return None,
        };
        // A stage is direct when it takes no indirect matrix, wrap, previous
        // coordinate, level of detail or bump alpha. The rest is then unused.
        if warp & 0x78 != 0 || wraps & 0x3f != 0 || signs & 0x3c != 0 {
            return None;
        }
        let half = 12 * (index as u32 & 1);
        self.order[index / 2] |=
            (map | coord << 3 | u32::from(textured) << 6 | channel << 7) << half;

        let [ab, cd, op, out, alpha_ab, alpha_cd, alpha_op, alpha_out] = color;
        let nibbles = |[ab, cd]: [u8; 2]| [ab & 15, ab >> 4, cd & 15, cd >> 4].map(u32::from);
        let [a, b, c, d] = nibbles([ab, cd]);
        self.combiners[index * 2] = a << 12 | b << 8 | c << 4 | d | combine_operation(op, out)?;
        let alpha = nibbles([alpha_ab, alpha_cd]);
        if alpha.iter().any(|&input| input > 7) {
            return None;
        }
        let [a, b, c, d] = alpha;
        // Raster and texture swap selectors sit below the inputs.
        self.combiners[index * 2 + 1] = a << 13
            | b << 10
            | c << 7
            | d << 4
            | u32::from(extra >> 1 & 15)
            | combine_operation(alpha_op, alpha_out)?;
        let shift = 4 + 10 * (index as u32 & 1);
        self.konst_selectors[index / 2] |=
            (u32::from(out >> 3) | u32::from(alpha_out >> 3) << 5) << shift;
        Some(())
    }

    pub fn textures(&self) -> &[MaterialTexture] {
        &self.maps[..usize::from(self.map_count)]
    }

    /// Generated coordinates with the given transforms in place of the authored
    /// ones. None if one of them has no finite matrix.
    pub fn texgens(&self, srts: &[[f32; 5]; MAX_SRTS]) -> Option<TexGens> {
        let mut rows = [None; MAX_TEXGENS];
        for (rows, srt) in rows.iter_mut().zip(self.texgens) {
            if let Some(srt) = srt {
                *rows = Some(texture_srt_transform(srts[usize::from(srt)], true)?);
            }
        }
        Some(TexGens {
            count: usize::from(self.texgen_count),
            rows,
        })
    }

    /// Writes the texture and combiner state. `bound` follows [Self::textures].
    pub fn bind(&self, bound: &[(TextureBinding, u8)], words: &mut [u32; SHADING_WORDS]) {
        words[sh::GENMODE] |= u32::from(self.texgen_count) | u32::from(self.stage_count - 1) << 10;
        words[sh::TREF..sh::TREF + 8].copy_from_slice(&self.order);
        words[sh::ENV..sh::ENV + 2 * MAX_STAGES].copy_from_slice(&self.combiners);
        for (word, selectors) in words[sh::KSEL..].iter_mut().zip(self.konst_selectors) {
            *word |= selectors;
        }
        for (index, (input, &(texture, max_lod))) in self.textures().iter().zip(bound).enumerate() {
            words[sh::TEX + index] = texture.id;
            words[sh::SAMPLER + index] = input.bound_sampler(max_lod);
            words[sh::TEX_SIZE + index] = size_word(texture);
        }
        update_coordinate_scales(words);
        words[sh::TEV_COLOR + 2..sh::TEV_COLOR + 8].copy_from_slice(self.colors.as_flattened());
        words[sh::TEV_KONST..sh::TEV_KONST + 8].copy_from_slice(&self.konst);
    }
}

/// GX scales each texture coordinate by the size of the map its stage reads.
pub(super) fn update_coordinate_scales(words: &mut [u32; SHADING_WORDS]) {
    let stages = (words[sh::GENMODE] >> 10 & 15) as usize + 1;
    for stage in 0..stages {
        let order = words[sh::TREF + stage / 2] >> (12 * (stage & 1));
        if order & 1 << 6 != 0 {
            let (map, coord) = ((order & 7) as usize, (order >> 3 & 7) as usize);
            words[sh::SU_SIZE + coord] = words[sh::TEX_SIZE + map];
        }
    }
}

/// `GXSetTevColorOp` and `GXSetTevAlphaOp`: compare operations take over the
/// bias and scale fields.
fn combine_operation(operation: u8, out: u8) -> Option<u32> {
    let op = u32::from(operation & 15);
    let mode = match op {
        0 | 1 => u32::from(operation >> 4 & 3) << 16 | u32::from(operation >> 6) << 20,
        8..=15 => 3 << 16 | (op >> 1 & 3) << 20,
        _ => return None,
    };
    if operation >> 4 & 3 == 3 && op < 2 {
        return None;
    }
    Some((op & 1) << 18 | mode | u32::from(out & 1) << 19 | u32::from(out >> 1 & 3) << 22)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combine_operations_pack_like_the_gx_setters() {
        // Add, clamp, to PREV. Unclamped. Subtract, half bias, times two, to C1.
        assert_eq!(combine_operation(0, 1), Some(1 << 19));
        assert_eq!(combine_operation(0, 0xf8), Some(0));
        assert_eq!(
            combine_operation(0x51, 0x05),
            Some(1 << 18 | 1 << 16 | 1 << 20 | 1 << 19 | 2 << 22)
        );
        // A8 greater-than compare, whatever its bias and scale say.
        assert_eq!(
            combine_operation(0x0e, 1),
            Some(3 << 16 | 3 << 20 | 1 << 19)
        );
        assert_eq!(combine_operation(0x02, 1), None);
        assert_eq!(combine_operation(0x30, 1), None);
    }
}
