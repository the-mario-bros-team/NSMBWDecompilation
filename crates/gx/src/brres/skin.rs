//! Native, owned reader for MDL0 v11 models with rigid or weighted vertices.
//!
//! Loads bones, the matrix table, `NodeTree`/`NodeMix` definitions and every
//! shape's vertices with the matrix each one follows. Nothing here draws; the
//! caller poses the bones and transforms the vertices.
//!
//! Layout facts: the NW4R g3d structures and bytecode as documented by
//! zeldaret/ss (CC0-1.0), `include/nw4r/g3d/res/g3d_resnode.h`,
//! `g3d_resmdl.h`, `g3d_rescommon.h` and `src/nw4r/g3d/g3d_calcworld.cpp` at
//! commit 9c3c480b245295475919a8192e9cafd37f5d84f2. Matrix loads in shape
//! display lists are the GX indexed XF loads.

use super::{
    float, half, relative, resolve_node_tree, word, Archive, Dictionary, Error, LocalTransform,
    Member, NodeCalc, StaticNodePose, SCALING_MAYA, SCALING_STANDARD,
};
use crate::affine::{self, Matrix3x4};
use crate::back::triangle_strip_indices;
use crate::vertex::{color, color_size, comps};

const HEADER_BYTES: usize = 0x8c;
const NODE_BYTES: usize = 0xd0;
const SHAPE_BYTES: usize = 0x68;
const WEIGHTED: u32 = u32::MAX;
const IDENTITY: Matrix3x4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
];

/// A named bytecode stream of a model.
type Stream<'a> = (&'a [u8], &'a [u8]);

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: Box<[u8]>,
    pub parent: Option<usize>,
    pub flags: u32,
    pub scale: [f32; 3],
    /// XYZ Euler angles in degrees.
    pub rotation: [f32; 3],
    pub translation: [f32; 3],
    /// Stored bind-pose model matrix.
    pub bind: Matrix3x4,
    /// Stored inverse of [`Self::bind`].
    pub inverse_bind: Matrix3x4,
}

/// What one matrix ID of the model stands for.
#[derive(Clone, Debug, PartialEq)]
pub enum MatrixBinding {
    /// Follows one bone. Its vertices are stored in that bone's space.
    Bone(usize),
    /// Blend of `(bone, weight)`. Its vertices are stored in model space.
    Weighted(Vec<(usize, f32)>),
    /// Never defined by the model; no vertex uses it.
    Unused,
}

#[derive(Clone, Copy, Debug)]
pub struct SkinVertex {
    pub position: [f32; 3],
    pub normal: Option<[f32; 3]>,
    pub colors: [Option<[f32; 4]>; 2],
    pub tex: [Option<[f32; 2]>; 8],
    /// Index into [`SkinnedModel::matrices`].
    pub matrix: u16,
}

#[derive(Debug)]
pub struct SkinShape {
    pub name: Box<[u8]>,
    pub vertices: Vec<SkinVertex>,
    pub triangles: Vec<[u32; 3]>,
}

/// One `DRAW` command of the opaque or translucent stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkinDraw {
    pub material: u16,
    pub shape: u16,
    pub visibility_bone: u16,
    pub priority: u8,
    pub translucent: bool,
}

#[derive(Debug)]
pub struct SkinnedModel {
    pub name: Box<[u8]>,
    pub scaling_rule: u32,
    pub bones: Vec<Bone>,
    pub matrices: Vec<MatrixBinding>,
    pub shapes: Vec<SkinShape>,
    pub draws: Vec<SkinDraw>,
    /// Bone IDs in `NodeTree` order, so a parent comes before its children.
    pub order: Vec<usize>,
}

/// Replacement local transform for one bone, as sampled from an animation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BonePose {
    pub scale: [f32; 3],
    pub rotation: [f32; 3],
    pub translation: [f32; 3],
    pub segment_scale_compensated: bool,
}

impl SkinnedModel {
    /// Model-space matrix of every bone. `local` returns the animated
    /// transform of a bone, or `None` to keep its bind values.
    pub fn bone_matrices(
        &self,
        local: impl Fn(usize) -> Option<BonePose>,
    ) -> Result<Vec<Matrix3x4>, Error> {
        if !matches!(self.scaling_rule, SCALING_STANDARD | SCALING_MAYA) {
            return Err(Error::UnsupportedDraw("MDL0 scaling rule"));
        }
        let nodes: Vec<_> = self
            .order
            .iter()
            .map(|&id| {
                let bone = &self.bones[id];
                NodeCalc {
                    node: id,
                    parent: bone.parent,
                    local: StaticNodePose {
                        transform: LocalTransform {
                            scale: bone.scale,
                            rotation: (bone.flags & 4 == 0).then_some(bone.rotation),
                            translation: bone.translation,
                            segment_scale_compensated: bone.flags & 0x20 != 0,
                        },
                        visible: bone.flags & 0x100 != 0,
                    },
                }
            })
            .collect();
        let pose = resolve_node_tree(&nodes, IDENTITY, |id| {
            local(id).map(|pose| LocalTransform {
                scale: pose.scale,
                rotation: Some(pose.rotation),
                translation: pose.translation,
                segment_scale_compensated: pose.segment_scale_compensated,
            })
        })?;
        Ok(pose.model_to_view)
    }

    /// One vertex transform per matrix ID. A bone binding uses the bone's
    /// matrix; a weighted one blends `bone * inverse bind`.
    pub fn skin_matrices(&self, bones: &[Matrix3x4]) -> Result<Vec<Matrix3x4>, Error> {
        if bones.len() != self.bones.len() {
            return Err(Error::Malformed);
        }
        Ok(self
            .matrices
            .iter()
            .map(|binding| match binding {
                MatrixBinding::Bone(bone) => bones[*bone],
                MatrixBinding::Unused => IDENTITY,
                MatrixBinding::Weighted(parts) => {
                    let mut sum = [[0.0; 4]; 3];
                    for &(bone, weight) in parts {
                        let skin = affine::compose(&bones[bone], &self.bones[bone].inverse_bind);
                        for (out, row) in sum.iter_mut().zip(skin) {
                            for (out, value) in out.iter_mut().zip(row) {
                                *out += weight * value;
                            }
                        }
                    }
                    sum
                }
            })
            .collect())
    }
}

impl SkinShape {
    /// Model-space positions under the matrices of [`SkinnedModel::skin_matrices`].
    pub fn positions(&self, matrices: &[Matrix3x4]) -> Result<Vec<[f32; 3]>, Error> {
        self.vertices
            .iter()
            .map(|vertex| {
                let m = matrices
                    .get(usize::from(vertex.matrix))
                    .ok_or(Error::Malformed)?;
                let [x, y, z] = vertex.position;
                Ok(m.map(|row| row[0] * x + row[1] * y + row[2] * z + row[3]))
            })
            .collect()
    }
}

impl<'a> Archive<'a> {
    /// Names of the archive's models in directory order.
    pub fn model_names(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.models.iter().map(|model| model.name)
    }

    /// Loads an MDL0 v11 model, rigid or skinned, into owned structures.
    pub fn load_skinned_model(&self, name: &[u8]) -> Result<Option<SkinnedModel>, Error> {
        let Some(model) = self.mdl0_v11(name)? else {
            return Ok(None);
        };
        self.skinned(model).map(Some)
    }

    fn skinned(&self, model: &Member<'a>) -> Result<SkinnedModel, Error> {
        let bytes = model.bytes;
        if bytes.len() < HEADER_BYTES + 4 {
            return Err(Error::Malformed);
        }
        let count = word(bytes, HEADER_BYTES) as usize;
        let table: Vec<u32> = count
            .checked_mul(4)
            .and_then(|size| bytes.get(HEADER_BYTES + 4..)?.get(..size))
            .ok_or(Error::Malformed)?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|entry| word(entry, 0))
            .collect();

        let records = self.model_records(model, 0x14, NODE_BYTES)?;
        let mut bones = Vec::with_capacity(records.len());
        for record in &records {
            let at = record.bytes;
            let vector = |start| std::array::from_fn(|axis| float(at, start + axis * 4));
            let matrix = |start| {
                std::array::from_fn(|row| {
                    std::array::from_fn(|column| float(at, start + (row * 4 + column) * 4))
                })
            };
            let parent = match word(at, 0x5c) {
                0 => None,
                delta => Some(
                    relative(record.start, delta)
                        .and_then(|start| records.iter().position(|other| other.start == start))
                        .ok_or(Error::Malformed)?,
                ),
            };
            bones.push(Bone {
                name: record.name.into(),
                parent,
                flags: word(at, 0x14),
                scale: vector(0x20),
                rotation: vector(0x2c),
                translation: vector(0x38),
                bind: matrix(0x70),
                inverse_bind: matrix(0xa0),
            });
        }

        let mut matrices: Vec<_> = table
            .iter()
            .map(|&node| match node as usize {
                _ if node == WEIGHTED => Ok(MatrixBinding::Unused),
                node if node < bones.len() => Ok(MatrixBinding::Bone(node)),
                _ => Err(Error::Malformed),
            })
            .collect::<Result<_, _>>()?;

        let (mut order, mut draws) = (Vec::new(), Vec::new());
        for (name, stream) in self.definition_streams(model)? {
            let mut at = 0;
            loop {
                let rest = stream.get(at..).ok_or(Error::Malformed)?;
                let op = *rest.first().ok_or(Error::Malformed)?;
                let size = match op {
                    0 => 1,
                    1 => break,
                    2 | 5 | 6 => 5,
                    3 => 4 + 6 * usize::from(*rest.get(3).ok_or(Error::Malformed)?),
                    4 => 8,
                    op => return Err(Error::UnsupportedDrawCommand(op)),
                };
                let packet = rest.get(..size).ok_or(Error::Malformed)?;
                at += size;
                match op {
                    2 => {
                        let node = usize::from(half(packet, 1));
                        if node >= bones.len() || order.contains(&node) {
                            return Err(Error::Malformed);
                        }
                        order.push(node);
                    }
                    3 => {
                        let target = usize::from(half(packet, 1));
                        let mut parts: Vec<(usize, f32)> = Vec::new();
                        for entry in packet[4..].as_chunks::<6>().0 {
                            let weight = float(entry, 2);
                            if !weight.is_finite() {
                                return Err(Error::Malformed);
                            }
                            match matrices.get(usize::from(half(entry, 0))) {
                                Some(MatrixBinding::Bone(bone)) => parts.push((*bone, weight)),
                                Some(MatrixBinding::Weighted(inner)) => parts.extend(
                                    inner.iter().map(|&(bone, part)| (bone, part * weight)),
                                ),
                                _ => return Err(Error::Malformed),
                            }
                        }
                        *matrices.get_mut(target).ok_or(Error::Malformed)? =
                            MatrixBinding::Weighted(parts);
                    }
                    4 => draws.push(SkinDraw {
                        material: half(packet, 1),
                        shape: half(packet, 3),
                        visibility_bone: half(packet, 5),
                        priority: packet[7],
                        translucent: name == b"DrawXlu",
                    }),
                    6 => {
                        let from = usize::from(half(packet, 3));
                        let copy = matrices.get(from).ok_or(Error::Malformed)?.clone();
                        *matrices
                            .get_mut(usize::from(half(packet, 1)))
                            .ok_or(Error::Malformed)? = copy;
                    }
                    // EVPMTX only says which node's inverse bind a matrix uses,
                    // and the matrix table already gives that node.
                    _ => {}
                }
            }
        }
        if order.len() != bones.len() {
            return Err(Error::UnsupportedDraw("MDL0 NodeTree does not cover every bone"));
        }

        let mut shapes = shapes(model, &matrices)?;
        let at = word(bytes, 0x38) as usize;
        if at != 0 {
            let directory = Dictionary::parse(bytes, at).ok_or(Error::Malformed)?;
            for (shape, entry) in shapes.iter_mut().zip(directory.entries()) {
                shape.name = self.name_at(model.start + at, word(entry, 8))?.into();
            }
        }
        if draws.iter().any(|draw| usize::from(draw.shape) >= shapes.len()) {
            return Err(Error::Malformed);
        }
        Ok(SkinnedModel {
            name: model.name.into(),
            scaling_rule: word(bytes, 0x54),
            bones,
            matrices,
            shapes,
            draws,
            order,
        })
    }

    /// The bytecode streams, `NodeTree` and `NodeMix` before the draw lists.
    fn definition_streams(&self, model: &Member<'a>) -> Result<Vec<Stream<'a>>, Error> {
        let bytes = model.bytes;
        let at = word(bytes, 0x10) as usize;
        if at == 0 {
            return Ok(Vec::new());
        }
        let directory = Dictionary::parse(bytes, at).ok_or(Error::Malformed)?;
        let mut streams = Vec::new();
        for entry in directory.entries() {
            let name = self.name_at(model.start + at, word(entry, 8))?;
            let stream = relative(at, word(entry, 12))
                .and_then(|start| bytes.get(start..))
                .ok_or(Error::Malformed)?;
            streams.push((name, stream));
        }
        streams.sort_by_key(|(name, _)| match *name {
            b"NodeTree" => 0,
            b"NodeMix" => 1,
            _ => 2,
        });
        Ok(streams)
    }
}

/// `(name, record)` of a geometry directory, indexed by record ID.
fn geometry_records(bytes: &[u8], slot: usize, min: usize) -> Result<Vec<&[u8]>, Error> {
    let at = word(bytes, slot) as usize;
    if at == 0 {
        return Ok(Vec::new());
    }
    let directory = Dictionary::parse(bytes, at).ok_or(Error::Malformed)?;
    directory
        .entries()
        .iter()
        .map(|entry| {
            let tail = relative(at, word(entry, 12))
                .and_then(|start| bytes.get(start..))
                .filter(|tail| tail.len() >= min)
                .ok_or(Error::Malformed)?;
            tail.get(..word(tail, 0) as usize)
                .filter(|record| record.len() >= min)
                .ok_or(Error::Malformed)
        })
        .collect()
}

/// A position, normal or texture coordinate array.
struct Array<'a> {
    data: &'a [u8],
    format: u32,
    scale: f32,
    stride: usize,
    components: usize,
}

impl<'a> Array<'a> {
    fn parse(record: &'a [u8], components: usize) -> Result<Self, Error> {
        let format = word(record, 0x18);
        let width = match format {
            0 | 1 => 1,
            2 | 3 => 2,
            4 => 4,
            _ => return Err(Error::UnsupportedDraw("MDL0 vertex array format")),
        };
        let fraction = record[0x1c];
        let stride = usize::from(record[0x1d]);
        if fraction > 31 || stride < width * components {
            return Err(Error::UnsupportedDraw("MDL0 vertex array layout"));
        }
        Ok(Self {
            data: array_data(record, stride)?,
            format,
            scale: 1.0 / (1u32 << fraction) as f32,
            stride,
            components,
        })
    }

    fn get<const N: usize>(&self, index: usize) -> Result<[f32; N], Error> {
        let width = self.stride.min(
            self.components
                * match self.format {
                    0 | 1 => 1,
                    2 | 3 => 2,
                    _ => 4,
                },
        );
        let entry = self
            .data
            .get(index * self.stride..)
            .and_then(|tail| tail.get(..width))
            .ok_or(Error::Malformed)?;
        let mut values = [0.0; N];
        comps(entry, self.format, self.scale, &mut values[..self.components]);
        Ok(values)
    }
}

fn array_data(record: &[u8], stride: usize) -> Result<&[u8], Error> {
    let start = word(record, 8) as usize;
    let count = usize::from(half(record, 0x1e));
    record
        .get(start..)
        .and_then(|tail| tail.get(..count * stride))
        .ok_or(Error::Malformed)
}

fn shapes(model: &Member<'_>, matrices: &[MatrixBinding]) -> Result<Vec<SkinShape>, Error> {
    let bytes = model.bytes;
    let positions = geometry_records(bytes, 0x18, 0x40)?;
    let normals = geometry_records(bytes, 0x1c, 0x20)?;
    let colors = geometry_records(bytes, 0x20, 0x20)?;
    let coords = geometry_records(bytes, 0x24, 0x40)?;
    let arrays = Arrays {
        positions,
        normals,
        colors,
        coords,
    };
    geometry_records(bytes, 0x38, SHAPE_BYTES)?
        .into_iter()
        .map(|record| shape(record, &arrays, matrices))
        .collect()
}

struct Arrays<'a> {
    positions: Vec<&'a [u8]>,
    normals: Vec<&'a [u8]>,
    colors: Vec<&'a [u8]>,
    coords: Vec<&'a [u8]>,
}

fn record_at<'a>(records: &[&'a [u8]], id: u16) -> Result<&'a [u8], Error> {
    records.get(usize::from(id)).copied().ok_or(Error::Malformed)
}

fn shape(
    record: &[u8],
    arrays: &Arrays<'_>,
    matrices: &[MatrixBinding],
) -> Result<SkinShape, Error> {
    let bind = word(record, 0x08) as i32;
    let vcd_lo = word(record, 0x0c);
    let vcd_hi = word(record, 0x10);

    // Each descriptor is 0 absent, 1 direct, 2 index8 or 3 index16.
    let width = |desc: u32| match desc {
        0 => Ok(0),
        2 => Ok(1),
        3 => Ok(2),
        _ => Err(Error::UnsupportedDraw("MDL0 direct vertex data")),
    };
    let matrix_bytes = (vcd_lo & 0x1ff).count_ones() as usize;
    let position_width = width((vcd_lo >> 9) & 3)?;
    let normal_width = width((vcd_lo >> 11) & 3)?;
    let color_widths = [width((vcd_lo >> 13) & 3)?, width((vcd_lo >> 15) & 3)?];
    let mut uv_widths = [0; 8];
    for (set, slot) in uv_widths.iter_mut().enumerate() {
        *slot = width((vcd_hi >> (set * 2)) & 3)?;
    }
    if position_width == 0 {
        return Err(Error::UnsupportedDraw("MDL0 shape without positions"));
    }

    let position_record = record_at(&arrays.positions, half(record, 0x48))?;
    let position_components = if word(position_record, 0x14) == 0 { 2 } else { 3 };
    let positions = Array::parse(position_record, position_components)?;
    // Normal arrays hold N, NBT (9 components) or three indexed vectors.
    let mut normal_indices = 1;
    let normals = if normal_width != 0 {
        let record = record_at(&arrays.normals, half(record, 0x4a))?;
        let kind = word(record, 0x14);
        if kind == 2 {
            normal_indices = 3;
        }
        Some(Array::parse(record, 3)?)
    } else {
        None
    };
    let mut color_arrays = [None, None];
    for (channel, array) in color_arrays.iter_mut().enumerate() {
        if color_widths[channel] == 0 {
            continue;
        }
        let record = record_at(&arrays.colors, half(record, 0x4c + channel * 2))?;
        let format = word(record, 0x18);
        let stride = usize::from(record[0x1c]);
        if format > 5 || stride != color_size(format) {
            return Err(Error::UnsupportedDraw("MDL0 color array format"));
        }
        *array = Some((array_data(record, stride)?, format, stride));
    }
    let mut uv_arrays: [Option<Array<'_>>; 8] = Default::default();
    for (set, array) in uv_arrays.iter_mut().enumerate() {
        if uv_widths[set] == 0 {
            continue;
        }
        let record = record_at(&arrays.coords, half(record, 0x50 + set * 2))?;
        let components = if word(record, 0x14) == 0 { 1 } else { 2 };
        *array = Some(Array::parse(record, components)?);
    }

    let stride = matrix_bytes
        + position_width
        + normal_width * normal_indices
        + color_widths.iter().sum::<usize>()
        + uv_widths.iter().sum::<usize>();

    // The third display-list group: capacity, used size, offset.
    let used = word(record, 0x28) as usize;
    let mut stream = 0x24usize
        .checked_add(word(record, 0x2c) as usize)
        .and_then(|start| record.get(start..)?.get(..used))
        .ok_or(Error::Malformed)?;

    let fixed = u16::try_from(bind).ok();
    let mut slots = [None::<u16>; 21];
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    while let Some((&op, rest)) = stream.split_first() {
        match op {
            0 => stream = rest,
            // Indexed XF loads: position, normal, texture and light matrices.
            0x20 | 0x28 | 0x30 | 0x38 => {
                let load = rest.get(..4).ok_or(Error::Malformed)?;
                if op == 0x20 {
                    let address = usize::from(half(load, 2) & 0xfff);
                    *slots.get_mut(address / 12).ok_or(Error::Malformed)? = Some(half(load, 0));
                }
                stream = &rest[4..];
            }
            0x80..=0xbf => {
                let count = usize::from(half(rest.get(..2).ok_or(Error::Malformed)?, 0));
                let (points, tail) = rest[2..]
                    .split_at_checked(count * stride)
                    .ok_or(Error::Malformed)?;
                stream = tail;
                let first = vertices.len() as u32;
                for point in points.chunks_exact(stride.max(1)) {
                    let matrix = if vcd_lo & 1 != 0 {
                        // The index is a position-matrix row: three per slot.
                        slots
                            .get(usize::from(point[0]) / 3)
                            .copied()
                            .flatten()
                            .ok_or(Error::Malformed)?
                    } else {
                        fixed.ok_or(Error::Malformed)?
                    };
                    if matches!(
                        matrices.get(usize::from(matrix)),
                        None | Some(MatrixBinding::Unused)
                    ) {
                        return Err(Error::Malformed);
                    }
                    let mut at = matrix_bytes;
                    let mut index = |width: usize| {
                        let value = match width {
                            1 => usize::from(point[at]),
                            _ => usize::from(half(point, at)),
                        };
                        at += width;
                        value
                    };
                    let position = positions.get(index(position_width))?;
                    let mut normal = None;
                    if let Some(array) = &normals {
                        normal = Some(array.get(index(normal_width))?);
                        for _ in 1..normal_indices {
                            index(normal_width);
                        }
                    }
                    let mut colors = [None; 2];
                    for (channel, array) in color_arrays.iter().enumerate() {
                        let Some((data, format, size)) = *array else {
                            continue;
                        };
                        let entry = data
                            .get(index(color_widths[channel]) * size..)
                            .and_then(|tail| tail.get(..size))
                            .ok_or(Error::Malformed)?;
                        colors[channel] = Some(color(entry, format));
                    }
                    let mut tex = [None; 8];
                    for (set, array) in uv_arrays.iter().enumerate() {
                        if let Some(array) = array {
                            tex[set] = Some(array.get(index(uv_widths[set]))?);
                        }
                    }
                    vertices.push(SkinVertex {
                        position,
                        normal,
                        colors,
                        tex,
                        matrix,
                    });
                }
                let count = count as u32;
                match op & 0xf8 {
                    0x80 => {
                        for quad in (0..count / 4).map(|quad| first + quad * 4) {
                            triangles.push([quad, quad + 1, quad + 2]);
                            triangles.push([quad, quad + 2, quad + 3]);
                        }
                    }
                    0x90 => triangles.extend(
                        (0..count / 3).map(|tri| [0, 1, 2].map(|corner| first + tri * 3 + corner)),
                    ),
                    0x98 if count >= 3 => triangles.extend(
                        triangle_strip_indices(count).map(|tri| tri.map(|i| first + i)),
                    ),
                    0xa0 => triangles.extend(
                        (2..count).map(|i| [first, first + i - 1, first + i]),
                    ),
                    _ => return Err(Error::UnsupportedDraw("MDL0 line or point primitive")),
                }
            }
            op => return Err(Error::UnsupportedDrawCommand(op)),
        }
    }
    Ok(SkinShape {
        name: Box::default(),
        vertices,
        triangles,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: usize = 0x800;

    fn set(out: &mut [u8], at: usize, value: u32) {
        out[at..at + 4].copy_from_slice(&value.to_be_bytes());
    }
    fn put(out: &mut [u8], at: usize, bytes: &[u8]) {
        out[at..at + bytes.len()].copy_from_slice(bytes);
    }
    /// A pooled name; returns where its text starts.
    fn name(out: &mut Vec<u8>, text: &str) -> usize {
        out.extend((text.len() as u32).to_be_bytes());
        let at = out.len();
        out.extend(text.bytes());
        out.push(0);
        at
    }
    fn directory(out: &mut [u8], at: usize, entries: &[(usize, usize)]) {
        set(out, at, 24 + 16 * entries.len() as u32);
        set(out, at + 4, entries.len() as u32);
        put(out, at + 8, &[0xff, 0xff]);
        for (index, &(name, data)) in entries.iter().enumerate() {
            set(out, at + 24 + index * 16 + 8, (name - at) as u32);
            set(out, at + 24 + index * 16 + 12, (data - at) as u32);
        }
    }
    fn translate_y(out: &mut [u8], at: usize, y: f32) {
        for axis in 0..3 {
            set(out, at + axis * 20, 1.0f32.to_bits());
        }
        set(out, at + 28, y.to_bits());
    }

    /// Two bones (the child 2 above the root), matrix IDs root, child and a
    /// 1:3 blend of the two, and one triangle using the child and the blend.
    fn model() -> Vec<u8> {
        let mut out = vec![0; NAMES];
        let [root, child, shape, tree, mix, opa] =
            ["root", "child", "body", "NodeTree", "NodeMix", "DrawOpa"].map(|n| name(&mut out, n));
        set(&mut out, 0x8c, 3);
        set(&mut out, 0x94, 1);
        set(&mut out, 0x98, u32::MAX);

        set(&mut out, 0x14, 0xa0);
        directory(&mut out, 0xa0, &[(root, 0x100), (child, 0x200)]);
        for (index, (at, text, y)) in [(0x100, root, 0.0f32), (0x200, child, 2.0)]
            .into_iter()
            .enumerate()
        {
            set(&mut out, at, 0xd0);
            set(&mut out, at + 4, -(at as i32) as u32);
            set(&mut out, at + 8, (text - at) as u32);
            set(&mut out, at + 0xc, index as u32);
            set(&mut out, at + 0x10, index as u32);
            set(&mut out, at + 0x14, 0x100);
            for axis in 0..3 {
                set(&mut out, at + 0x20 + axis * 4, 1.0f32.to_bits());
            }
            set(&mut out, at + 0x3c, y.to_bits());
            translate_y(&mut out, at + 0x70, y);
            translate_y(&mut out, at + 0xa0, -y);
        }
        set(&mut out, 0x200 + 0x5c, -0x100i32 as u32);

        set(&mut out, 0x10, 0x300);
        directory(&mut out, 0x300, &[(opa, 0x3a0), (mix, 0x380), (tree, 0x360)]);
        put(&mut out, 0x360, &[2, 0, 0, 0, 0, 2, 0, 1, 0, 0, 1]);
        put(&mut out, 0x380, &[3, 0, 2, 2]);
        for (at, id, weight) in [(0x384, 0u8, 0.25f32), (0x38a, 1, 0.75)] {
            put(&mut out, at, &[0, id]);
            set(&mut out, at + 2, weight.to_bits());
        }
        out[0x390] = 1;
        put(&mut out, 0x3a0, &[4, 0, 0, 0, 0, 0, 0, 0, 1]);

        set(&mut out, 0x18, 0x400);
        directory(&mut out, 0x400, &[(shape, 0x440)]);
        set(&mut out, 0x440, 0x58);
        set(&mut out, 0x440 + 8, 0x40);
        set(&mut out, 0x440 + 0x14, 1);
        set(&mut out, 0x440 + 0x18, 4);
        out[0x440 + 0x1d] = 12;
        out[0x440 + 0x1f] = 2;
        set(&mut out, 0x440 + 0x40 + 12, 1.0f32.to_bits());

        set(&mut out, 0x38, 0x500);
        directory(&mut out, 0x500, &[(shape, 0x540)]);
        set(&mut out, 0x540, 0x100);
        set(&mut out, 0x540 + 8, u32::MAX);
        set(&mut out, 0x540 + 0xc, 1 | (2 << 9));
        set(&mut out, 0x540 + 0x28, 19);
        set(&mut out, 0x540 + 0x2c, 0x80 - 0x24);
        put(
            &mut out,
            0x540 + 0x80,
            // Load matrix 1 into slot 0 and matrix 2 into slot 1, then draw.
            &[0x20, 0, 1, 0xb0, 0, 0x20, 0, 2, 0xb0, 12, 0x90, 0, 3, 0, 0, 3, 0, 3, 1],
        );
        out
    }

    fn load(bytes: &[u8]) -> Result<SkinnedModel, Error> {
        let archive = Archive {
            bytes,
            pool_start: NAMES,
            models: Vec::new(),
            textures: Vec::new(),
            palettes: Vec::new(),
            visibility: Vec::new(),
            transform_animations: Vec::new(),
            texture_patterns: Vec::new(),
            texture_srts: Vec::new(),
            color_animations: Vec::new(),
            scenes: Vec::new(),
        };
        archive.skinned(&Member {
            name: b"model",
            start: 0,
            bytes,
        })
    }

    #[test]
    fn weighted_vertices_follow_their_bones() {
        let model = load(&model()).unwrap();
        assert_eq!(model.bones[1].parent, Some(0));
        assert_eq!(
            model.matrices,
            [
                MatrixBinding::Bone(0),
                MatrixBinding::Bone(1),
                MatrixBinding::Weighted(vec![(0, 0.25), (1, 0.75)]),
            ]
        );
        let shape = &model.shapes[0];
        assert_eq!(&*shape.name, b"body");
        assert_eq!(shape.triangles, [[0, 1, 2]]);
        assert_eq!(
            shape.vertices.iter().map(|v| v.matrix).collect::<Vec<_>>(),
            [1, 2, 2]
        );
        assert_eq!(model.draws.len(), 1);

        // At rest the blend is the identity and the child's vertex sits at 2.
        let rest = model.bone_matrices(|_| None).unwrap();
        assert_eq!(rest[1], model.bones[1].bind);
        let at_rest = shape.positions(&model.skin_matrices(&rest).unwrap()).unwrap();
        assert_eq!(at_rest, [[0.0, 2.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);

        // Raise the child by 2: its own vertex moves 2, the blend 0.75 * 2.
        let posed = model
            .bone_matrices(|id| {
                (id == 1).then_some(BonePose {
                    scale: [1.0; 3],
                    rotation: [0.0; 3],
                    translation: [0.0, 4.0, 0.0],
                    segment_scale_compensated: false,
                })
            })
            .unwrap();
        let moved = shape.positions(&model.skin_matrices(&posed).unwrap()).unwrap();
        assert_eq!(moved, [[0.0, 4.0, 0.0], [0.0, 1.5, 0.0], [1.0, 1.5, 0.0]]);
    }

    #[test]
    fn bad_matrix_references_are_refused() {
        let good = model();
        // A vertex naming a matrix slot that was never loaded.
        let mut bytes = good.clone();
        bytes[0x540 + 0x80 + 13] = 6;
        assert_eq!(load(&bytes).err(), Some(Error::Malformed));
        // A weight entry pointing outside the matrix table.
        let mut bytes = good.clone();
        bytes[0x385] = 9;
        assert_eq!(load(&bytes).err(), Some(Error::Malformed));
        // A truncated NodeTree that leaves a bone out.
        let mut bytes = good;
        bytes[0x365] = 1;
        assert!(load(&bytes).is_err());
    }

    #[test]
    fn a_clip_loads_by_name_and_moves_the_bone_it_names() {
        let mut clip = vec![0; 0xc0];
        let [title, child] = ["walk", "child"].map(|n| name(&mut clip, n));
        clip[..4].copy_from_slice(b"CHR0");
        let size = clip.len() as u32;
        set(&mut clip, 4, size);
        set(&mut clip, 8, 5);
        set(&mut clip, 0x10, 0x30);
        set(&mut clip, 0x18, title as u32);
        set(&mut clip, 0x20, (4 << 16) | 1);
        directory(&mut clip, 0x30, &[(child, 0x60)]);
        set(&mut clip, 0x60, (child - 0x60) as u32);
        // Only translation, all three axes constant.
        set(&mut clip, 0x64, 1 | (1 << 24) | (7 << 19));
        set(&mut clip, 0x6c, 4.0f32.to_bits());
        let archive = Archive {
            bytes: &clip,
            pool_start: 0xc0,
            models: Vec::new(),
            textures: Vec::new(),
            palettes: Vec::new(),
            visibility: Vec::new(),
            transform_animations: vec![Member {
                name: b"walk",
                start: 0,
                bytes: &clip,
            }],
            texture_patterns: Vec::new(),
            texture_srts: Vec::new(),
            color_animations: Vec::new(),
            scenes: Vec::new(),
        };
        assert_eq!(archive.chr0_names().collect::<Vec<_>>(), [b"walk"]);
        let loaded = archive.load_chr0(b"walk").unwrap().unwrap();
        assert_eq!((loaded.frame_count, loaded.looped), (4, false));
        let model = load(&model()).unwrap();
        let bones = loaded.bone_matrices(&model, 1.0).unwrap();
        assert_eq!(bones[1][1][3], 4.0);
        assert_eq!(bones[0], model.bones[0].bind);
    }
}
