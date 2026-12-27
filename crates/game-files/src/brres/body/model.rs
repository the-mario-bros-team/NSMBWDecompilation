use super::{bad, be16, be32, slice, word, Error, Section};

mod render;
pub use render::*;

#[derive(Debug)]
pub struct Named<'a, T> {
    pub name: &'a [u8],
    pub value: T,
}

#[derive(Debug)]
pub struct Attribute<'a> {
    pub components: u32,
    pub format: u32,
    pub shift: u8,
    pub stride: u8,
    pub count: u16,
    pub data: &'a [u8],
}

impl<'a> Attribute<'a> {
    fn parse(r: &'a [u8], color: bool) -> Result<Self, Error> {
        slice(r, 0, 32)?;
        let start = word(r, 8)?;
        let count = be16(r, 30);
        let stride = r[if color { 28 } else { 29 }];
        if start < 32 || stride == 0 {
            return Err(bad());
        }
        Ok(Self {
            components: be32(r, 20),
            format: be32(r, 24),
            shift: if color { 0 } else { r[28] },
            stride,
            count,
            data: slice(r, start, usize::from(count) * usize::from(stride))?,
        })
    }
}

/// Raw GX commands are kept separate from the geometry counts.
#[derive(Debug)]
pub struct Shape<'a> {
    /// Negative for geometry using multiple matrix indices.
    pub matrix: i32,
    pub arrays: VertexArrays,
    pub vertices: u32,
    pub triangles: u32,
    pub setup: &'a [u8],
    pub primitives: &'a [u8],
}

impl<'a> Shape<'a> {
    fn parse(r: &'a [u8]) -> Result<Self, Error> {
        slice(r, 0, 96)?;
        let list = |at: usize| {
            let size = word(r, at + 4)?;
            if size > word(r, at)? {
                return Err(bad());
            }
            let offset = at.checked_add(word(r, at + 8)?).ok_or_else(bad)?;
            slice(r, offset, size)
        };
        Ok(Self {
            matrix: be32(r, 8) as i32,
            arrays: VertexArrays::read(r),
            vertices: be32(r, 64),
            triangles: be32(r, 68),
            setup: list(24)?,
            primitives: list(36)?,
        })
    }
}

#[derive(Debug)]
pub struct Model<'a> {
    pub draws: Vec<Draw>,
    pub joints: Vec<Joint>,
    pub surfaces: Vec<Material<'a>>,
    pub vertices: u32,
    pub triangles: u32,
    pub bones: Vec<Named<'a, &'a [u8]>>,
    pub positions: Vec<Named<'a, Attribute<'a>>>,
    pub normals: Vec<Named<'a, Attribute<'a>>>,
    pub colors: Vec<Named<'a, Attribute<'a>>>,
    pub texcoords: Vec<Named<'a, Attribute<'a>>>,
    pub materials: Vec<Named<'a, &'a [u8]>>,
    pub shaders: Vec<Named<'a, &'a [u8]>>,
    pub shapes: Vec<Named<'a, Shape<'a>>>,
    /// Named bytecode entry points, relative to MDL0.
    pub definitions: Vec<Named<'a, usize>>,
    /// Pairs of relative material and sampler references.
    pub textures: Vec<Named<'a, &'a [[u8; 8]]>>,
    pub palettes: Vec<Named<'a, &'a [[u8; 8]]>>,
}

impl<'a> Model<'a> {
    pub(super) fn parse(s: &mut Section<'a>) -> Result<Self, Error> {
        let b = s.data;
        slice(b, 0, 140)?;
        let mut model = Self {
            draws: vec![],
            joints: vec![],
            surfaces: vec![],
            vertices: be32(b, 92),
            triangles: be32(b, 96),
            bones: vec![],
            positions: vec![],
            normals: vec![],
            colors: vec![],
            texcoords: vec![],
            materials: vec![],
            shaders: vec![],
            shapes: vec![],
            definitions: vec![],
            textures: vec![],
            palettes: vec![],
        };
        for i in 0..14 {
            let table = word(b, 16 + 4 * i)?;
            if table == 0 {
                continue;
            }
            for (name, at) in s.entries(table)? {
                match i {
                    0 => model.definitions.push(Named { name, value: at }),
                    1 | 8 | 9 => {
                        let record = s.record(at)?;
                        let records = match i {
                            1 => {
                                model.joints.push(Joint::read(b, at, record)?);
                                &mut model.bones
                            }
                            8 => {
                                model.surfaces.push(Material::read(s, at, record)?);
                                &mut model.materials
                            }
                            _ => &mut model.shaders,
                        };
                        records.push(Named {
                            name,
                            value: record,
                        });
                    }
                    2..=5 => {
                        let arrays = match i {
                            2 => &mut model.positions,
                            3 => &mut model.normals,
                            4 => &mut model.colors,
                            _ => &mut model.texcoords,
                        };
                        arrays.push(Named {
                            name,
                            value: Attribute::parse(s.record(at)?, i == 4)?,
                        });
                    }
                    10 => model.shapes.push(Named {
                        name,
                        value: Shape::parse(s.record(at)?)?,
                    }),
                    11 | 12 => {
                        let count = word(b, at)?;
                        let data = slice(b, at + 4, count.checked_mul(8).ok_or_else(bad)?)?;
                        let refs = if i == 11 {
                            &mut model.textures
                        } else {
                            &mut model.palettes
                        };
                        refs.push(Named {
                            name,
                            value: data.as_chunks::<8>().0,
                        });
                    }
                    _ => return Err(Error(format!("unsupported MDL0 dictionary {i}"))),
                }
            }
        }
        let totals = model.shapes.iter().fold((0u64, 0u64), |(v, t), r| {
            (
                v + u64::from(r.value.vertices),
                t + u64::from(r.value.triangles),
            )
        });
        if totals != (u64::from(model.vertices), u64::from(model.triangles)) {
            return Err(Error("MDL0 shape totals disagree".into()));
        }
        model.read_draws(b)?;
        Ok(model)
    }
}

#[derive(Debug)]
pub struct Scene<'a> {
    pub frames: u16,
    pub groups: Vec<Named<'a, Vec<Named<'a, &'a [u8]>>>>,
}

impl<'a> Scene<'a> {
    pub(super) fn parse(s: &mut Section<'a>) -> Result<Self, Error> {
        let b = s.data;
        slice(b, 0, 72)?;
        let mut groups = Vec::new();
        for (name, table) in s.entries(word(b, 16)?)? {
            let mut records = Vec::new();
            for (key, at) in s.entries(table)? {
                records.push(Named {
                    name: key,
                    value: s.record(at)?,
                });
            }
            groups.push(Named {
                name,
                value: records,
            });
        }
        Ok(Self {
            frames: be16(b, 52),
            groups,
        })
    }
}
