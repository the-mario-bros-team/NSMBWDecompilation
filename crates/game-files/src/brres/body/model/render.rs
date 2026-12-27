//! MDL0 v11 bind pose, draw order, vertex streams and texture bindings.
use super::super::{string, Body, Entry};
use super::{bad, be16, be32, slice, word, Attribute, Error, Model, Section};

#[cfg(test)]
mod tests;

#[derive(Debug)]
pub struct Joint {
    pub id: u32,
    pub matrix: u32,
    pub flags: u32,
    pub parent: Option<u32>,
    pub scale: [f32; 3],
    pub rotation_degrees: [f32; 3],
    pub translation: [f32; 3],
    /// Row-major affine matrices in model space.
    pub bind: [[f32; 4]; 3],
    pub inverse_bind: [[f32; 4]; 3],
}

impl Joint {
    pub(super) fn read(model: &[u8], at: usize, r: &[u8]) -> Result<Self, Error> {
        slice(r, 0, 208)?;
        let relative = be32(r, 92) as i32;
        let parent = if relative == 0 {
            None
        } else {
            let p = at.checked_add_signed(relative as isize).ok_or_else(bad)?;
            let record = slice(model, p, 208)?;
            if be32(record, 4).wrapping_add(p as u32) != 0 {
                return Err(bad());
            }
            Some(be32(record, 12))
        };
        let float = |i| f32::from_bits(be32(r, i));
        let vector = |start| std::array::from_fn(|j| float(start + j * 4));
        let matrix =
            |start| std::array::from_fn(|i| std::array::from_fn(|j| float(start + i * 16 + j * 4)));
        Ok(Self {
            id: be32(r, 12),
            matrix: be32(r, 16),
            flags: be32(r, 20),
            parent,
            scale: vector(32),
            rotation_degrees: vector(44),
            translation: vector(56),
            bind: matrix(112),
            inverse_bind: matrix(160),
        })
    }

    pub fn position(&self) -> [f32; 3] {
        self.bind.map(|row| row[3])
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sampler<'a> {
    pub texture: &'a [u8],
    pub palette: Option<&'a [u8]>,
    pub map: u32,
    pub tlut: u32,
    pub wrap: [u32; 2],
    pub min_filter: u32,
    pub mag_filter: u32,
    pub lod_bias: f32,
}

impl Sampler<'_> {
    /// Resolve TEX0 and PLT0 independently. The palette name may differ.
    pub fn rgba(&self, entries: &[Entry<'_>], level: usize) -> Option<Vec<u8>> {
        let texture = entries.iter().find_map(|e| match &e.body {
            Body::Texture(t) if e.resource.name == self.texture => Some(t),
            _ => None,
        })?;
        let palette = self.palette.and_then(|name| {
            entries.iter().find_map(|e| match &e.body {
                Body::Palette(p) if e.resource.name == name => Some(p),
                _ => None,
            })
        });
        texture.rgba(level, palette)
    }
}

#[derive(Debug)]
pub struct Material<'a> {
    pub id: u32,
    pub flags: u32,
    pub texgens: u8,
    pub channels: u8,
    pub tev_stages: u8,
    pub indirect_stages: u8,
    pub cull_mode: u32,
    pub samplers: Vec<Sampler<'a>>,
}

impl<'a> Material<'a> {
    pub(super) fn read(s: &Section<'a>, at: usize, r: &'a [u8]) -> Result<Self, Error> {
        slice(r, 0, 52)?;
        let n = word(r, 44)?;
        let start = word(r, 48)?;
        if n > 8 || (n != 0 && start < 52) {
            return Err(bad());
        }
        let mut samplers = Vec::with_capacity(n);
        for i in 0..n {
            let pos = start.checked_add(i * 52).ok_or_else(bad)?;
            let row = slice(r, pos, 52)?;
            let name = |offset| {
                let p = (s.base + at + pos)
                    .checked_add(word(row, offset)?)
                    .ok_or_else(bad)?;
                string(s.archive, p)
            };
            samplers.push(Sampler {
                texture: name(0)?,
                palette: (be32(row, 4) != 0).then(|| name(4)).transpose()?,
                map: be32(row, 16),
                tlut: be32(row, 20),
                wrap: [be32(row, 24), be32(row, 28)],
                min_filter: be32(row, 32),
                mag_filter: be32(row, 36),
                lod_bias: f32::from_bits(be32(row, 40)),
            });
        }
        Ok(Self {
            id: be32(r, 12),
            flags: be32(r, 16),
            texgens: r[20],
            channels: r[21],
            tev_stages: r[22],
            indirect_stages: r[23],
            cull_mode: be32(r, 24),
            samplers,
        })
    }
}

#[derive(Debug)]
pub struct Draw {
    pub translucent: bool,
    pub material: u16,
    pub shape: u16,
    pub bone: u16,
    pub priority: u8,
}

impl Model<'_> {
    pub(super) fn read_draws(&mut self, data: &[u8]) -> Result<(), Error> {
        for def in &self.definitions {
            let translucent = match def.name {
                b"DrawOpa" => false,
                b"DrawXlu" => true,
                _ => continue,
            };
            let mut p = def.value;
            while data.get(p) != Some(&1) {
                let row = slice(data, p, 8)?;
                let material = be16(row, 1);
                let shape = be16(row, 3);
                let bone = be16(row, 5);
                if row[0] != 4
                    || usize::from(material) >= self.materials.len()
                    || usize::from(shape) >= self.shapes.len()
                    || usize::from(bone) >= self.bones.len()
                    || self.draws.len() >= data.len() / 8
                {
                    return Err(bad());
                }
                self.draws.push(Draw {
                    translucent,
                    material,
                    shape,
                    bone,
                    priority: row[7],
                });
                p += 8;
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct VertexArrays {
    pub position: Option<u16>,
    pub normal: Option<u16>,
    pub colors: [Option<u16>; 2],
    pub texcoords: [Option<u16>; 8],
}

impl VertexArrays {
    pub(super) fn read(r: &[u8]) -> Self {
        let index = |n| {
            let id = be16(r, 72 + 2 * n);
            (id != u16::MAX).then_some(id)
        };
        Self {
            position: index(0),
            normal: index(1),
            colors: std::array::from_fn(|i| index(2 + i)),
            texcoords: std::array::from_fn(|i| index(4 + i)),
        }
    }
}

impl Attribute<'_> {
    fn row(&self, index: usize) -> Option<&[u8]> {
        let stride = usize::from(self.stride);
        if index >= usize::from(self.count) {
            return None;
        }
        self.data.get(index * stride..(index + 1) * stride)
    }

    /// Decode an XY/XYZ position, normal or ST coordinate. Missing Z is zero.
    pub fn vector(&self, index: usize) -> Option<[f32; 3]> {
        let row = self.row(index)?;
        let width = match self.format {
            0 | 1 => 1,
            2 | 3 => 2,
            4 => 4,
            _ => return None,
        };
        if row.is_empty() || row.len() % width != 0 || row.len() / width > 3 {
            return None;
        }
        let mut v = [0.0; 3];
        for (value, bytes) in v.iter_mut().zip(row.chunks_exact(width)) {
            let raw = match self.format {
                0 => f32::from(bytes[0]),
                1 => f32::from(bytes[0] as i8),
                2 => f32::from(be16(bytes, 0)),
                3 => f32::from(be16(bytes, 0) as i16),
                _ => {
                    *value = f32::from_bits(be32(bytes, 0));
                    continue;
                }
            };
            *value = raw * 2.0f32.powi(-i32::from(self.shift));
        }
        Some(v)
    }

    /// RGB565, RGBA6 and RGBA8 are the color encodings on the retail disc.
    pub fn color(&self, index: usize) -> Option<[u8; 4]> {
        let five = |v: u8| (v << 3) | (v >> 2);
        let six = |v: u8| (v << 2) | (v >> 4);
        match (self.format, self.row(index)?) {
            (0, [r, g]) => Some([
                five(r >> 3),
                six(((r & 7) << 3) | (g >> 5)),
                five(g & 31),
                255,
            ]),
            (4, [a, b, c]) => Some([
                six(a >> 2),
                six(((a & 3) << 4) | (b >> 4)),
                six(((b & 15) << 2) | (c >> 6)),
                six(c & 63),
            ]),
            (5, rgba) => rgba.try_into().ok(),
            _ => None,
        }
    }
}
