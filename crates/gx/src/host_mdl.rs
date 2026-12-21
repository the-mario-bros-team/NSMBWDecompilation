//! Geometry reader for a rigid subset of raw MDL0 v11 resources.
//!
//! Reads objects with a single bind matrix each, indexed XYZ and optional
//! indexed TEX0–TEX7 ST in float or 8-/16-bit fixed-point, and
//! optional indexed RGB8, RGBX8, RGBA4 or RGBA8 COLOR0 and COLOR1.
//! It accepts indexed VAT0 triangle lists, strips, fans and quads. Callers select the
//! resource, resolve the bind pose and material, and register its textures.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use crate::back::triangle_strip_indices;
use crate::brres::Dictionary;
use crate::host_draw::HostDrawError;
use crate::host_mesh::{MeshDrawError, MeshVertex, Transform};
use crate::vertex::{color, color_size, comps, texture_vat_fields, RawVertex};
use crate::xf::{Screen, Xf};
use crate::{sh, Output, Raster, Rect, Shading, NO_TEXTURE};

const HEADER_SIZE: usize = 0x8c;
const OBJECT_HEADER_SIZE: usize = 0x68;
pub(crate) const VAT_BYTE_DEQUANT: u32 = 1 << 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Malformed,
    UnsupportedVersion(u32),
    Unsupported(&'static str),
    IndexOutOfBounds {
        attribute: &'static str,
        index: usize,
    },
}

pub struct RigidMesh {
    bind_matrix: u32,
    vertices: Vec<MeshVertex>,
    triangles: Vec<[u32; 3]>,
    pub(crate) staging_compatible: bool,
    pub(crate) primitives: AuthoredPrimitives,
}

/// An explicitly selected rigid shape with one indexed XYZ normal per facepoint.
pub struct RigidXfMesh {
    mesh: RigidMesh,
    normals: Vec<[f32; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigidXfDrawError {
    UnsupportedXfState,
    NonFiniteVertex { index: usize },
    HostDraw(HostDrawError),
}

#[derive(Clone)]
pub(crate) struct AuthoredPrimitives {
    pub(crate) bytes: Arc<[u8]>,
    pub(crate) vcd_lo: u32,
    pub(crate) vcd_hi: u32,
    pub(crate) vat: [u32; 3],
    pub(crate) requires_byte_dequant: bool,
}

impl AuthoredPrimitives {
    pub(crate) fn has_color1(&self) -> bool {
        self.vcd_lo & (3 << 15) != 0
    }
}

/// A view of a model's geometry directories and shared vertex arrays.
pub struct RigidModel<'a> {
    matrices: &'a [u8],
    objects: Vec<&'a [u8]>,
    positions: Vec<AttributeArray<'a, 3>>,
    colors: Vec<&'a [u8]>,
    coords: Vec<AttributeArray<'a, 2>>,
}

impl<'a> RigidModel<'a> {
    /// Opens the raw v11 model. Geometry record IDs must agree with their
    /// zero-based directory slots. The shared arrays are validated once.
    /// Object commands and array references are checked when selecting a mesh.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Error> {
        Self::parse_with_arrays(bytes, false).map(|(model, _)| model)
    }

    fn parse_with_arrays(
        bytes: &'a [u8],
        read_normals: bool,
    ) -> Result<(Self, Vec<&'a [u8]>), Error> {
        check_header(bytes)?;
        let matrices = matrix_table(bytes)?;
        let mut occupied = Vec::new();
        occupied.push(0..HEADER_SIZE + 4 + matrices.len());
        let objects = indexed_records(bytes, 0x38, OBJECT_HEADER_SIZE, 0x3c, &mut occupied)?;
        let positions = indexed_records(bytes, 0x18, 0x40, 0x10, &mut occupied)?;
        let normals = if read_normals && be32(bytes, 0x1c)? != 0 {
            indexed_records(bytes, 0x1c, 0x20, 0x10, &mut occupied)?
        } else {
            Vec::new()
        };
        let colors = if be32(bytes, 0x20)? == 0 {
            Vec::new()
        } else {
            indexed_records(bytes, 0x20, 0x20, 0x10, &mut occupied)?
        };
        let coords = if be32(bytes, 0x24)? == 0 {
            Vec::new()
        } else {
            indexed_records(bytes, 0x24, 0x40, 0x10, &mut occupied)?
        };
        occupied.sort_unstable_by_key(|range| range.start);
        if occupied.windows(2).any(|pair| pair[0].end > pair[1].start) {
            return Err(Error::Malformed);
        }
        let positions = positions
            .into_iter()
            .map(AttributeArray::parse)
            .collect::<Result<_, _>>()?;
        let coords = coords
            .into_iter()
            .map(AttributeArray::parse)
            .collect::<Result<_, _>>()?;
        Ok((
            Self {
                matrices,
                objects,
                positions,
                colors,
                coords,
            },
            normals,
        ))
    }

    pub fn object_count(&self) -> usize {
        self.objects.len()
    }

    pub(crate) fn bone_for_matrix(&self, matrix: u32) -> Option<usize> {
        let entry = self.matrices.as_chunks::<4>().0.get(matrix as usize)?;
        usize::try_from(i32::from_be_bytes(*entry)).ok()
    }

    /// Decodes the object at this directory slot. Reuse the resulting mesh for
    /// instances by supplying a resolved transform and material per submission.
    pub fn mesh(&self, index: usize) -> Result<RigidMesh, Error> {
        self.mesh_from_arrays(index, None).map(|(mesh, _)| mesh)
    }

    fn mesh_from_arrays(
        &self,
        index: usize,
        normals: Option<&[&'a [u8]]>,
    ) -> Result<(RigidMesh, Vec<[f32; 3]>), Error> {
        let object = self.objects.get(index).ok_or(Error::IndexOutOfBounds {
            attribute: "object",
            index,
        })?;
        let positions = |id| array_at(&self.positions, id, "XYZ array");
        let colors = |id, attribute| ColorArray::parse(array_at(&self.colors, id, attribute)?);
        let coords = |id| array_at(&self.coords, id, "ST array");
        RigidMesh::parse_mesh(self.matrices, object, positions, normals, colors, coords)
    }
}

impl RigidMesh {
    /// Reads the bounded MDL0 resource, starting with its magic.
    /// The BRRES container, material definitions, and scene draw lists are
    /// resolved by the caller. The geometry object is selected by its directory.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        check_header(bytes)?;
        let object = single_record(bytes, 0x38, OBJECT_HEADER_SIZE)?;
        if be32(object, 0x10)? & 0xc != 0 || be32(object, 0x0c)? & (3 << 15) != 0 {
            // Multiple UV or color bindings can select separate directory records.
            return RigidModel::parse(bytes)?.mesh(0);
        }
        Self::parse_mesh(
            matrix_table(bytes)?,
            object,
            |id| AttributeArray::parse(single_array_record(bytes, 0x18, 0x40, id)?),
            None,
            |id, _| ColorArray::parse(single_array_record(bytes, 0x20, 0x20, id)?),
            |id| AttributeArray::parse(single_array_record(bytes, 0x24, 0x40, id)?),
        )
        .map(|(mesh, _)| mesh)
    }

    fn parse_mesh<'a>(
        matrices: &[u8],
        object: &[u8],
        positions: impl FnOnce(u16) -> Result<AttributeArray<'a, 3>, Error>,
        normal_arrays: Option<&[&'a [u8]]>,
        mut colors: impl FnMut(u16, &'static str) -> Result<ColorArray<'a>, Error>,
        mut coords: impl FnMut(u16) -> Result<AttributeArray<'a, 2>, Error>,
    ) -> Result<(Self, Vec<[f32; 3]>), Error> {
        let bind_matrix = be32(object, 0x08)?;
        let vcd_lo = be32(object, 0x0c)?;
        let vcd_hi = be32(object, 0x10)?;
        if (bind_matrix as i32) < 0 || be32(object, 0x34)? != 0 {
            return Err(Error::Unsupported("object matrix binding or flags"));
        }
        let color_desc = [(vcd_lo >> 13) & 3, (vcd_lo >> 15) & 3];
        let normal_desc = (vcd_lo >> 11) & 3;
        let normal_id = be16(object, 0x4a)?;
        let uv_desc: [u32; 8] = std::array::from_fn(|i| (vcd_hi >> (2 * i)) & 3);
        let uv_count = uv_desc.iter().take_while(|&&desc| desc != 0).count();
        if !matches!(vcd_lo & !((3 << 11) | (0xf << 13)), 0x400 | 0x600)
            || color_desc.contains(&1)
            || (color_desc[0] == 0 && color_desc[1] != 0)
            || (normal_desc == 0 && normal_id != u16::MAX)
            || (normal_desc != 0 && (normal_desc == 1 || normal_arrays.is_none()))
            || vcd_hi & !0xffff != 0
            || uv_desc.contains(&1)
            || uv_desc[uv_count..].iter().any(|&desc| desc != 0)
            || object[0x60..0x64].iter().any(|byte| *byte != 0xff)
        {
            return Err(Error::Unsupported("vertex descriptors"));
        }
        if bind_matrix as usize >= matrices.len() / 4 {
            return Err(Error::Malformed);
        }
        if (be32(matrices, bind_matrix as usize * 4)? as i32) < 0 {
            return Err(Error::Unsupported("weighted bind matrix"));
        }
        let weight_offset = be32(object, 0x64)? as usize;
        if weight_offset < OBJECT_HEADER_SIZE || be32(object, weight_offset)? != 0 {
            return Err(Error::Unsupported("object weight table"));
        }
        let color_count = color_desc.iter().take_while(|&&desc| desc != 0).count() as u32;
        let has_normal = u32::from(normal_desc != 0);
        let arrays = (1 << 9)
            | (has_normal << 10)
            | (((1 << color_count) - 1) << 11)
            | (((1 << uv_count) - 1) << 13);
        if be32(object, 0x30)? != arrays {
            return Err(Error::Unsupported("object array flags"));
        }
        let specs = be32(object, 0x14)?;
        if specs != color_count | (has_normal << 2) | ((uv_count as u32) << 4) {
            return Err(Error::Unsupported("XF vertex specs"));
        }
        let (definitions, defs_end) = display_list(object, 0x18)?;
        let (primitives, _) = display_list(object, 0x24)?;
        let weight_end = weight_offset.checked_add(4).ok_or(Error::Malformed)?;
        if definitions.start < weight_end || primitives.start < defs_end {
            return Err(Error::Malformed);
        }
        let vat = check_definitions(&object[definitions], vcd_lo, vcd_hi, specs)?;
        let vat_a = vat[0];

        let positions = positions(be16(object, 0x48)?)?;
        let normals = if has_normal != 0 {
            let record = array_at(normal_arrays.unwrap(), normal_id, "NRM array")?;
            let array = AttributeArray::<3>::parse_normal(record)?;
            // XYZ has one index per normal and no NBT or index-3 modes.
            if (vat_a >> 9) & 0xf != array.format << 1 || vat_a >> 31 != 0 {
                return Err(Error::Unsupported("VCD/VAT normal format"));
            }
            Some(array)
        } else {
            None
        };
        let mut color_arrays = [None, None];
        for (channel, desc) in color_desc.into_iter().enumerate() {
            let id = be16(object, 0x4c + 2 * channel)?;
            if desc == 0 {
                if id != u16::MAX {
                    return Err(Error::Unsupported("unused color binding"));
                }
                continue;
            }
            let array = colors(id, ["COLOR0 array", "COLOR1 array"][channel])?;
            if (vat_a >> (13 + 4 * channel)) & 0xf != array.vat_field {
                return Err(Error::Unsupported("VCD/VAT format"));
            }
            color_arrays[channel] = Some(array);
        }
        let mut uv_arrays = [None; 8];
        for (set, (desc, field)) in uv_desc.into_iter().zip(texture_vat_fields(vat)).enumerate() {
            let id = be16(object, 0x50 + set * 2)?;
            if desc == 0 {
                if id != u16::MAX {
                    return Err(Error::Unsupported("unused texture coordinate binding"));
                }
                continue;
            }
            let array = coords(id)?;
            if field != array.vat_field() {
                return Err(Error::Unsupported("VCD/VAT format"));
            }
            uv_arrays[set] = Some(array);
        }
        let requires_byte_dequant = positions.requires_byte_dequant()
            || uv_arrays
                .iter()
                .flatten()
                .any(AttributeArray::requires_byte_dequant);
        if vat_a & 0x1ff != positions.vat_field()
            || (requires_byte_dequant && vat_a & VAT_BYTE_DEQUANT == 0)
        {
            return Err(Error::Unsupported("VCD/VAT format"));
        }
        let pos_width = ((vcd_lo >> 9) & 3) as usize - 1;
        let normal_width = (normal_desc as usize).saturating_sub(1);
        let color_widths = color_desc.map(|desc| (desc as usize).saturating_sub(1));
        let uv_widths = uv_desc.map(|desc| (desc as usize).saturating_sub(1));
        let stride = pos_width
            + normal_width
            + color_widths.iter().sum::<usize>()
            + uv_widths.iter().sum::<usize>();
        let primitive_bytes = &object[primitives];
        let mut stream = primitive_bytes;
        let mut remaining_points = be32(object, 0x40)? as usize;
        let mut remaining_triangles = be32(object, 0x44)? as usize;
        let mut lookup = HashMap::new();
        let mut vertices = Vec::new();
        let mut vertex_normals = Vec::new();
        let mut triangles = Vec::new();
        let mut indices = Vec::new();
        let mut staging_compatible = true;
        while let Some((&opcode, rest)) = stream.split_first() {
            if opcode == 0 {
                stream = rest;
                continue;
            }
            if !matches!(opcode, 0x80 | 0x90 | 0x98 | 0xa0) {
                return Err(Error::Unsupported("primitive command"));
            }
            staging_compatible &= matches!(opcode, 0x90 | 0x98);
            let count = usize::from(be16(rest, 0)?);
            let triangle_count = match opcode {
                0x80 if count >= 4 && count.is_multiple_of(4) => count / 2,
                0x90 if count >= 3 && count.is_multiple_of(3) => count / 3,
                0x98 | 0xa0 if count >= 3 => count - 2,
                _ => return Err(Error::Malformed),
            };
            remaining_points = remaining_points
                .checked_sub(count)
                .ok_or(Error::Malformed)?;
            remaining_triangles = remaining_triangles
                .checked_sub(triangle_count)
                .ok_or(Error::Malformed)?;
            let (facepoints, tail) = rest[2..]
                .split_at_checked(count * stride)
                .ok_or(Error::Malformed)?;
            stream = tail;
            indices.clear();
            for facepoint in facepoints.chunks_exact(stride) {
                let (pos, rest) = facepoint.split_at(pos_width);
                let (normal, mut attributes) = rest.split_at(normal_width);
                let pos = read_index(pos);
                let normal_index = if normal_width != 0 {
                    read_index(normal)
                } else {
                    0
                };
                let position = positions.get(pos).ok_or(Error::IndexOutOfBounds {
                    attribute: "XYZ",
                    index: pos,
                })?;
                let mut rgba = [[1.0; 4], [0.0; 4]];
                let mut color_indices = [0u16; 2];
                for (channel, (array, width)) in color_arrays.iter().zip(color_widths).enumerate() {
                    let Some(array) = array else { continue };
                    let (index_bytes, rest) = attributes.split_at(width);
                    attributes = rest;
                    let index = read_index(index_bytes);
                    rgba[channel] = array.get(index).ok_or(Error::IndexOutOfBounds {
                        attribute: ["COLOR0", "COLOR1"][channel],
                        index,
                    })?;
                    color_indices[channel] = index as u16;
                }
                let normal = normals
                    .map(|array| {
                        array.get(normal_index).ok_or(Error::IndexOutOfBounds {
                            attribute: "NRM",
                            index: normal_index,
                        })
                    })
                    .transpose()?;
                let mut tex = [[0.0; 3]; 8];
                let mut uv_indices = [0u16; 8];
                for (set, (array, width)) in uv_arrays.iter().zip(uv_widths).enumerate() {
                    let Some(array) = array else { continue };
                    let (index_bytes, rest) = attributes.split_at(width);
                    attributes = rest;
                    let index = read_index(index_bytes);
                    let [u, v] = array.get(index).ok_or(Error::IndexOutOfBounds {
                        attribute: [
                            "ST", "TEX1 ST", "TEX2 ST", "TEX3 ST", "TEX4 ST", "TEX5 ST", "TEX6 ST",
                            "TEX7 ST",
                        ][set],
                        index,
                    })?;
                    uv_indices[set] = index as u16;
                    tex[set] = [u, v, 1.0];
                }
                let index = *lookup
                    .entry((pos, normal_index, color_indices, uv_indices))
                    .or_insert_with(|| {
                        let index = vertices.len() as u32;
                        if let Some(normal) = normal {
                            vertex_normals.push(normal);
                        }
                        vertices.push(MeshVertex {
                            position,
                            color: rgba,
                            tex,
                        });
                        index
                    });
                indices.push(index);
            }
            match opcode {
                0x80 => {
                    for &[a, b, c, d] in indices.as_chunks::<4>().0 {
                        triangles.extend([[a, b, c], [a, c, d]]);
                    }
                }
                0x90 => triangles.extend_from_slice(indices.as_chunks::<3>().0),
                0x98 => triangles.extend(
                    triangle_strip_indices(count as u32)
                        .map(|tri| tri.map(|index| indices[index as usize])),
                ),
                0xa0 => triangles.extend(
                    indices[1..]
                        .windows(2)
                        .map(|edge| [indices[0], edge[0], edge[1]]),
                ),
                _ => unreachable!("validated primitive command"),
            }
        }
        if triangles.is_empty() || remaining_points != 0 || remaining_triangles != 0 {
            return Err(Error::Malformed);
        }
        Ok((
            Self {
                bind_matrix,
                vertices,
                triangles,
                staging_compatible,
                primitives: AuthoredPrimitives {
                    bytes: Arc::from(primitive_bytes),
                    vcd_lo,
                    vcd_hi,
                    vat,
                    requires_byte_dequant,
                },
            },
            vertex_normals,
        ))
    }

    /// Resource matrix slot used for every position in the mesh.
    pub fn bind_matrix(&self) -> u32 {
        self.bind_matrix
    }

    /// Decoded model-space vertices, with separate entries for attribute seams.
    pub fn vertices(&self) -> &[MeshVertex] {
        &self.vertices
    }

    /// Triangle indices in draw order, indexing [`Self::vertices`].
    pub fn triangles(&self) -> &[[u32; 3]] {
        &self.triangles
    }

    /// Submits this mesh with the caller's resolved model-to-view transform and
    /// clip projection. Select shading that uses the supplied geometry
    /// attributes. Missing COLOR0 is opaque white. Authored ST has Q=1.
    pub fn append_to(
        &self,
        output: &mut Output,
        transform: &Transform,
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), MeshDrawError> {
        output.append_host_mesh(
            &self.vertices,
            &self.triangles,
            transform,
            shading,
            raster,
            scissor,
        )
    }
}

impl RigidXfMesh {
    /// Selects one XYZ-normal shape from a bounded MDL0 v11 resource.
    pub fn parse(bytes: &[u8], index: usize) -> Result<Self, Error> {
        let (model, arrays) = RigidModel::parse_with_arrays(bytes, true)?;
        let (mesh, normals) = model.mesh_from_arrays(index, Some(&arrays))?;
        if normals.is_empty() {
            return Err(Error::Unsupported("missing normals"));
        }
        Ok(Self { mesh, normals })
    }

    pub fn bind_matrix(&self) -> u32 {
        self.mesh.bind_matrix()
    }

    /// Transforms this shape with the caller's position and normal matrices,
    /// projection, lights, and color channels in XF. Supports untextured
    /// draws and one direct TEV stage using TEXMAP0. TEXCOORD0 can use the raw
    /// XYZ normal with dual transforms disabled. One or two authored ST
    /// sets may use identity pre-matrices and matching dual post-matrix
    /// slots with one direct TEV stage per corresponding texture map.
    /// The caller supplies the texture bindings. An error leaves `output`
    /// unchanged.
    pub fn append_to(
        &self,
        output: &mut Output,
        xf: &Xf,
        screen: Screen,
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), RigidXfDrawError> {
        let generators = (xf.regs[0x3f] & 15) as usize;
        let words = &shading.0;
        let genmode = words[sh::GENMODE];
        let vcd_hi = self.mesh.primitives.vcd_hi;
        // GX_TG_MTX2x4 with GX_TG_NRM uses the ABC1 input and source row 1.
        let supported = match (generators, genmode & 15) {
            (0, 0) => true,
            (1, 1) => {
                ((xf.regs[0x40] == (1 << 7) | (1 << 2) && xf.regs[0x12] & 1 == 0)
                    || (vcd_hi & 3 != 0 && xf.tex_dual_st(1)))
                    && genmode & ((15 << 10) | (7 << 16)) == 0
                    && words[sh::IND_CMD] == 0
                    && words[sh::TREF] & 0x7f == 1 << 6
                    && words[sh::TEX] != NO_TEXTURE
            }
            (2, 2) => {
                vcd_hi & 3 != 0
                    && vcd_hi & (3 << 2) != 0
                    && xf.tex_dual_st(2)
                    && genmode & ((15 << 10) | (7 << 16)) == 1 << 10
                    && words[sh::IND_CMD..sh::IND_CMD + 2] == [0; 2]
                    && words[sh::TREF] & 0x7f == 0x40
                    && words[sh::TREF] >> 12 & 0x7f == 0x49
                    && words[sh::TEX..sh::TEX + 2]
                        .iter()
                        .all(|&map| map != NO_TEXTURE)
            }
            _ => false,
        };
        if xf.mem.len() != 0x800 || !supported {
            return Err(RigidXfDrawError::UnsupportedXfState);
        }
        let (pnmtx, texmtx) = xf.default_matrices();
        let vcd_lo = self.mesh.primitives.vcd_lo;
        let setup = xf.setup(screen, [vcd_lo & (3 << 13) != 0, vcd_lo & (3 << 15) != 0]);
        let raw: Vec<_> = self
            .mesh
            .vertices
            .iter()
            .zip(&self.normals)
            .map(|(vertex, &normal)| RawVertex {
                pnmtx,
                texmtx,
                pos: vertex.position,
                nbt: [normal, [0.0; 3], [0.0; 3]],
                color: vertex.color,
                tex: vertex.tex.map(|[s, t, _]| [s, t]),
            })
            .collect();
        let mut vertices = Vec::with_capacity(raw.len());
        xf.transform_into(&raw, &setup, &mut vertices, true);
        for (index, vertex) in vertices.iter().enumerate() {
            if !vertex
                .pos
                .iter()
                .chain(vertex.color.as_flattened())
                .chain(vertex.tex[..generators].as_flattened())
                .all(|value| value.is_finite())
            {
                return Err(RigidXfDrawError::NonFiniteVertex { index });
            }
        }
        output
            .append_host_triangles(&vertices, &self.mesh.triangles, shading, raster, scissor)
            .map_err(RigidXfDrawError::HostDraw)
    }
}

fn check_header(bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() < 12 || &bytes[..4] != b"MDL0" || be32(bytes, 4)? as usize != bytes.len() {
        return Err(Error::Malformed);
    }
    let version = be32(bytes, 8)?;
    if version != 11 {
        return Err(Error::UnsupportedVersion(version));
    }
    Ok(())
}

pub(crate) fn matrix_table(bytes: &[u8]) -> Result<&[u8], Error> {
    let count = be32(bytes, HEADER_SIZE)?;
    if be32(bytes, 0x4c)? != 0x40 || be32(bytes, 0x70)? != 0x40 || count != be32(bytes, 0x68)? {
        return Err(Error::Malformed);
    }
    let size = (count as usize).checked_mul(4).ok_or(Error::Malformed)?;
    bytes
        .get(HEADER_SIZE + 4..)
        .and_then(|tail| tail.get(..size))
        .ok_or(Error::Malformed)
}

fn directory(bytes: &[u8], slot: usize) -> Result<Dictionary<'_>, Error> {
    let start = be32(bytes, slot)? as usize;
    if start < HEADER_SIZE {
        return Err(Error::Malformed);
    }
    Dictionary::parse(bytes, start).ok_or(Error::Malformed)
}

fn single_record(bytes: &[u8], slot: usize, min_size: usize) -> Result<&[u8], Error> {
    let directory = directory(bytes, slot)?;
    let [entry] = directory.entries() else {
        return Err(Error::Unsupported("directory requires one record"));
    };
    let span = directory.span();
    let relative = be32(entry, 12)? as usize;
    if relative < span.len() {
        return Err(Error::Malformed);
    }
    let record_at = span.start.checked_add(relative).ok_or(Error::Malformed)?;
    data_record(bytes, record_at, min_size)
}

fn indexed_records<'a>(
    bytes: &'a [u8],
    slot: usize,
    min_size: usize,
    id_offset: usize,
    occupied: &mut Vec<Range<usize>>,
) -> Result<Vec<&'a [u8]>, Error> {
    let directory = directory(bytes, slot)?;
    let entries = directory.entries();
    if entries.is_empty() {
        return Err(Error::Malformed);
    }
    let span = directory.span();
    let start = span.start;
    occupied.push(span);
    let mut records = Vec::with_capacity(entries.len());
    for (id, entry) in entries.iter().enumerate() {
        let relative = be32(entry, 12)? as i32;
        let record_at = start
            .checked_add_signed(relative as isize)
            .ok_or(Error::Malformed)?;
        let record = data_record(bytes, record_at, min_size)?;
        if be32(record, id_offset)? as usize != id {
            return Err(Error::Malformed);
        }
        occupied.push(record_at..record_at + record.len());
        records.push(record);
    }
    Ok(records)
}

fn data_record(bytes: &[u8], record_at: usize, min_size: usize) -> Result<&[u8], Error> {
    let record = bytes.get(record_at..).ok_or(Error::Malformed)?;
    let size = be32(record, 0)? as usize;
    if size < min_size || i64::from(be32(record, 4)? as i32) != -(record_at as i64) {
        return Err(Error::Malformed);
    }
    record.get(..size).ok_or(Error::Malformed)
}

fn single_array_record(
    bytes: &[u8],
    slot: usize,
    header_size: usize,
    id: u16,
) -> Result<&[u8], Error> {
    let record = single_record(bytes, slot, header_size)?;
    if (id as i16) < 0 || be32(record, 0x10)? != u32::from(id) {
        return Err(Error::Malformed);
    }
    Ok(record)
}

fn array_at<T: Copy>(arrays: &[T], id: u16, attribute: &'static str) -> Result<T, Error> {
    let index = usize::from(id);
    if (id as i16) < 0 {
        return Err(Error::Malformed);
    }
    arrays
        .get(index)
        .copied()
        .ok_or(Error::IndexOutOfBounds { attribute, index })
}

struct ColorArray<'a> {
    data: &'a [u8],
    vat_field: u32,
    stride: usize,
}

impl<'a> ColorArray<'a> {
    fn parse(record: &'a [u8]) -> Result<Self, Error> {
        let components = be32(record, 0x14)?;
        let format = be32(record, 0x18)?;
        let stride = color_size(format);
        // The count flag is RGB for RGB8/RGBX8 and RGBA for RGBA4/RGBA8.
        if !matches!((components, format), (0, 1 | 2) | (1, 3 | 5))
            || record[0x1c..0x1e] != [stride as u8, 0]
        {
            return Err(Error::Unsupported("color array format"));
        }
        let start = be32(record, 8)? as usize;
        let count = usize::from(be16(record, 0x1e)?);
        if start < 0x20 || count == 0 {
            return Err(Error::Malformed);
        }
        let data = record
            .get(start..)
            .and_then(|tail| tail.get(..count * stride))
            .ok_or(Error::Malformed)?;
        Ok(Self {
            data,
            vat_field: components | (format << 1),
            stride,
        })
    }

    fn get(&self, index: usize) -> Option<[f32; 4]> {
        let start = index * self.stride;
        Some(color(
            self.data.get(start..start + self.stride)?,
            self.vat_field >> 1,
        ))
    }
}

#[derive(Clone, Copy)]
struct AttributeArray<'a, const N: usize> {
    data: &'a [u8],
    format: u32,
    fraction: u8,
    stride: usize,
}

impl<'a, const N: usize> AttributeArray<'a, N> {
    fn parse(record: &'a [u8]) -> Result<Self, Error> {
        Self::parse_array(record, 0x40, 1)
    }

    fn parse_normal(record: &'a [u8]) -> Result<Self, Error> {
        if !matches!(
            (be32(record, 0x18)?, record[0x1c]),
            (1, 6) | (3, 14) | (4, 0)
        ) {
            return Err(Error::Unsupported("normal array format"));
        }
        Self::parse_array(record, 0x20, 0)
    }

    fn parse_array(record: &'a [u8], header_size: usize, components: u32) -> Result<Self, Error> {
        let stride = usize::from(record[0x1d]);
        let format = be32(record, 0x18)?;
        let fraction = record[0x1c];
        let width = match (format, fraction) {
            (0 | 1, 0..=31) => 1,
            (2 | 3, 0..=31) => 2,
            (4, 0) => 4,
            _ => return Err(Error::Unsupported("vertex array format")),
        };
        if be32(record, 0x14)? != components || stride != width * N {
            return Err(Error::Unsupported("vertex array format"));
        }
        let start = be32(record, 8)? as usize;
        let count = usize::from(be16(record, 0x1e)?);
        if start < header_size || count == 0 {
            return Err(Error::Malformed);
        }
        let data = record
            .get(start..)
            .and_then(|tail| tail.get(..count * stride))
            .ok_or(Error::Malformed)?;
        if format == 4
            && !data
                .as_chunks::<4>()
                .0
                .iter()
                .all(|word| f32::from_be_bytes(*word).is_finite())
        {
            return Err(Error::Malformed);
        }
        Ok(Self {
            data,
            format,
            fraction,
            stride,
        })
    }

    fn vat_field(&self) -> u32 {
        1 | (self.format << 1) | (u32::from(self.fraction) << 4)
    }

    fn requires_byte_dequant(&self) -> bool {
        self.format <= 1 && self.fraction != 0
    }

    fn get(&self, index: usize) -> Option<[f32; N]> {
        let start = index * self.stride;
        let entry = self.data.get(start..start + self.stride)?;
        let mut values = [0.0; N];
        comps(
            entry,
            self.format,
            1.0 / (1u32 << self.fraction) as f32,
            &mut values,
        );
        Some(values)
    }
}

fn display_list(object: &[u8], group: usize) -> Result<(Range<usize>, usize), Error> {
    let capacity = be32(object, group)? as usize;
    let used = be32(object, group + 4)? as usize;
    let start = group
        .checked_add(be32(object, group + 8)? as usize)
        .ok_or(Error::Malformed)?;
    let end = start.checked_add(capacity).ok_or(Error::Malformed)?;
    if used > capacity || end > object.len() {
        return Err(Error::Malformed);
    }
    Ok((start..start + used, end))
}

fn check_definitions(mut bytes: &[u8], lo: u32, hi: u32, specs: u32) -> Result<[u32; 3], Error> {
    let mut registers = [None; 5];
    let mut xf = None;
    while let [opcode, rest @ ..] = bytes {
        bytes = match opcode {
            0 => rest,
            0x08 => {
                let register = match rest.first() {
                    Some(0x50) => 0,
                    Some(0x60) => 1,
                    Some(0x70) => 2,
                    Some(0x80) => 3,
                    Some(0x90) => 4,
                    _ => return Err(Error::Unsupported("CP setup command")),
                };
                if registers[register].replace(be32(rest, 1)?).is_some() {
                    return Err(Error::Unsupported("repeated CP setup command"));
                }
                &rest[5..]
            }
            0x10 if be32(rest, 0)? == 0x1008 && xf.is_none() => {
                xf = Some(be32(rest, 4)?);
                &rest[8..]
            }
            _ => return Err(Error::Unsupported("object definition command")),
        };
    }
    let vat = registers[2].ok_or(Error::Malformed)?;
    if registers[0] != Some(lo) || registers[1] != Some(hi) || xf != Some(specs) {
        return Err(Error::Unsupported("VCD/VAT format"));
    }
    Ok([
        vat,
        registers[3].unwrap_or_default(),
        registers[4].unwrap_or_default(),
    ])
}

fn read_index(bytes: &[u8]) -> usize {
    if let [index] = bytes {
        usize::from(*index)
    } else {
        u16::from_be_bytes(bytes.try_into().unwrap()) as usize
    }
}

fn be16(bytes: &[u8], at: usize) -> Result<u16, Error> {
    let bytes = bytes
        .get(at..)
        .and_then(|tail| tail.first_chunk())
        .ok_or(Error::Malformed)?;
    Ok(u16::from_be_bytes(*bytes))
}

fn be32(bytes: &[u8], at: usize) -> Result<u32, Error> {
    let bytes = bytes
        .get(at..)
        .and_then(|tail| tail.first_chunk())
        .ok_or(Error::Malformed)?;
    Ok(u32::from_be_bytes(*bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sh, Cmd, SHADING_WORDS};

    const POS: usize = 0x120;
    const TEX: usize = 0x1a0;
    const OBJ: usize = 0x220;
    const DEFINITIONS: usize = OBJ + 0x80;
    const TRIANGLES: usize = OBJ + 0x100;
    const OTHER_OBJECT: usize = 0x340;
    const SPARE_POSITIONS: usize = 0x460;
    const POS_DIRECTORY: usize = 0x500;
    const OBJ_DIRECTORY: usize = 0x538;

    fn word(out: &mut [u8], at: usize, value: u32) {
        out[at..at + 4].copy_from_slice(&value.to_be_bytes());
    }

    fn half(out: &mut [u8], at: usize, value: u16) {
        out[at..at + 2].copy_from_slice(&value.to_be_bytes());
    }

    fn directory(out: &mut [u8], ptr: usize, start: usize, record: usize) {
        word(out, ptr, start as u32);
        word(out, start, 40);
        word(out, start + 4, 1);
        half(out, start + 8, u16::MAX);
        half(out, start + 12, 1);
        word(out, start + 36, (record - start) as u32);
    }

    fn array<const N: usize>(out: &mut [u8], at: usize, id: u32, values: [[f32; N]; 4]) {
        word(out, at, (64 + N * 16) as u32);
        word(out, at + 4, (-(at as i32)) as u32);
        word(out, at + 8, 64);
        word(out, at + 16, id);
        word(out, at + 20, 1);
        word(out, at + 24, 4);
        out[at + 29] = (4 * N) as u8;
        half(out, at + 30, 4);
        for (i, v) in values.as_flattened().iter().enumerate() {
            word(out, at + 64 + 4 * i, v.to_bits());
        }
    }

    fn model() -> Vec<u8> {
        let mut out = vec![0; 0x340];
        out[..4].copy_from_slice(b"MDL0");
        word(&mut out, 4, 0x340);
        word(&mut out, 8, 11);
        word(&mut out, 0x4c, 0x40);
        word(&mut out, 0x50, (-0x4ci32) as u32);
        word(&mut out, 0x5c, 6);
        word(&mut out, 0x60, 2);
        word(&mut out, 0x68, 1);
        word(&mut out, 0x70, 0x40);
        word(&mut out, 0x8c, 1);
        directory(&mut out, 0x18, 0xa0, POS);
        directory(&mut out, 0x24, 0xc8, TEX);
        directory(&mut out, 0x38, 0xf0, OBJ);
        array(
            &mut out,
            POS,
            2,
            [
                [-0.5, -0.5, 0.125],
                [0.5, -0.5, 0.25],
                [0.5, 0.5, 0.5],
                [-0.5, 0.5, 0.75],
            ],
        );
        array(
            &mut out,
            TEX,
            5,
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        );

        for (offset, value) in [
            (0x00, 0x120),
            (0x04, (-(OBJ as i32)) as u32),
            (0x0c, 2 << 9),
            (0x10, 3),
            (0x14, 1 << 4),
            (0x18, 0x80),
            (0x1c, 0x80),
            (0x20, 0x68),
            (0x24, 0x20),
            (0x28, 21),
            (0x2c, 0xdc),
            (0x30, (1 << 9) | (1 << 13)),
            (0x40, 6),
            (0x44, 2),
            (0x64, 0x68),
        ] {
            word(&mut out, OBJ + offset, value);
        }
        out[OBJ + 0x48..OBJ + 0x64].fill(0xff);
        half(&mut out, OBJ + 0x48, 2);
        half(&mut out, OBJ + 0x50, 5);

        let mut defs = vec![0; 10];
        defs.extend([0x08, 0x50]);
        defs.extend((2u32 << 9).to_be_bytes());
        defs.extend([0x08, 0x60]);
        defs.extend(3u32.to_be_bytes());
        defs.extend([0x10, 0, 0, 0x10, 0x08, 0, 0, 0, 0x10]);
        defs.extend([0, 0x08, 0x70]);
        defs.extend((9u32 | (9 << 21)).to_be_bytes());
        defs.extend([0x08, 0x80, 0, 0, 0, 0, 0x08, 0x90, 0, 0, 0, 0]);
        out[DEFINITIONS..DEFINITIONS + defs.len()].copy_from_slice(&defs);

        // Six indexed facepoints with 8-bit positions and 16-bit UV indices.
        out[TRIANGLES..TRIANGLES + 21].copy_from_slice(&[
            0x90, 0, 6, 2, 0, 0, 0, 0, 1, 1, 0, 2, 0, 0, 1, 2, 0, 0, 3, 0, 3,
        ]);
        out
    }

    fn two_object_model() -> Vec<u8> {
        let mut out = model();
        out.resize(0x570, 0);
        word(&mut out, 4, 0x570);
        word(&mut out, 0x68, 2);
        word(&mut out, 0x8c, 2);
        word(&mut out, 0x94, 1);
        out.copy_within(OBJ..OTHER_OBJECT, OTHER_OBJECT);
        word(&mut out, OTHER_OBJECT + 4, (-(OTHER_OBJECT as i32)) as u32);
        word(&mut out, OTHER_OBJECT + 8, 1);
        word(&mut out, OTHER_OBJECT + 0x3c, 1);
        word(&mut out, OTHER_OBJECT + 0x28, 12);
        word(&mut out, OTHER_OBJECT + 0x40, 3);
        word(&mut out, OTHER_OBJECT + 0x44, 1);
        out[OTHER_OBJECT + 0x100..OTHER_OBJECT + 0x10c]
            .copy_from_slice(&[0x90, 0, 3, 3, 0, 3, 0, 0, 0, 2, 0, 2]);
        for object in [OBJ, OTHER_OBJECT] {
            half(&mut out, object + 0x48, 1);
            half(&mut out, object + 0x50, 0);
        }
        word(&mut out, POS + 0x10, 1);
        word(&mut out, TEX + 0x10, 0);
        array(&mut out, SPARE_POSITIONS, 0, [[4.0f32; 3]; 4]);
        for (header, dir, first, second) in [
            (0x18, POS_DIRECTORY, SPARE_POSITIONS, POS),
            (0x38, OBJ_DIRECTORY, OBJ, OTHER_OBJECT),
        ] {
            word(&mut out, header, dir as u32);
            word(&mut out, dir, 56);
            word(&mut out, dir + 4, 2);
            half(&mut out, dir + 8, u16::MAX);
            half(&mut out, dir + 12, 1);
            for (entry, record) in [(dir + 24, first), (dir + 40, second)] {
                word(&mut out, entry + 12, ((record as i32) - dir as i32) as u32);
            }
        }
        out
    }

    const ARCHIVE_MODEL: usize = 0x80;
    const ARCHIVE_NAME: &[u8] = b"cast-\xfe";

    fn rigid_model_archive() -> Vec<u8> {
        const BONE_DIRECTORY: usize = 0x570;
        const BONES: [usize; 2] = [0x5b0, 0x680];
        const MEMBER_END: usize = 0x750;
        let mut bytes = vec![0; ARCHIVE_MODEL];
        bytes.extend(two_object_model());
        bytes.resize(ARCHIVE_MODEL + MEMBER_END, 0);
        let mut name = |value: &[u8]| {
            let at = bytes.len() + 4;
            bytes.extend((value.len() as u32).to_be_bytes());
            bytes.extend(value);
            bytes.push(0);
            bytes.resize(bytes.len().next_multiple_of(4), 0);
            at
        };
        let folder = name(b"3DModels(NW4R)");
        let model_name = name(ARCHIVE_NAME);
        let bone_names = [name(b"east"), name(b"west")];
        let length = bytes.len() as u32;
        bytes[..8].copy_from_slice(b"bres\xfe\xff\0\0");
        word(&mut bytes, 8, length);
        word(&mut bytes, 12, 0x0010_0002);
        bytes[16..20].copy_from_slice(b"root");
        word(&mut bytes, 20, 0x58);
        for (at, entries) in [
            (0x18, &[(folder, 0x40)][..]),
            (0x40, &[(model_name, ARCHIVE_MODEL)][..]),
            (
                ARCHIVE_MODEL + BONE_DIRECTORY,
                &[
                    (bone_names[0], ARCHIVE_MODEL + BONES[0]),
                    (bone_names[1], ARCHIVE_MODEL + BONES[1]),
                ][..],
            ),
        ] {
            word(&mut bytes, at, (24 + 16 * entries.len()) as u32);
            word(&mut bytes, at + 4, entries.len() as u32);
            word(&mut bytes, at + 8, 0xffff_0000);
            word(&mut bytes, at + 12, 0x0001_0000);
            for (index, &(name, target)) in entries.iter().enumerate() {
                let entry = at + 24 + 16 * index;
                word(&mut bytes, entry + 8, (name - at) as u32);
                word(&mut bytes, entry + 12, (target - at) as u32);
            }
        }
        for (at, value) in [
            (4, MEMBER_END as u32),
            (12, (-(ARCHIVE_MODEL as i32)) as u32),
            (0x14, BONE_DIRECTORY as u32),
            (0x48, (model_name - ARCHIVE_MODEL) as u32),
            (0x90, 1),
            (0x94, 0),
        ] {
            word(&mut bytes, ARCHIVE_MODEL + at, value);
        }
        for (id, (at, name)) in BONES.into_iter().zip(bone_names).enumerate() {
            let record = ARCHIVE_MODEL + at;
            word(&mut bytes, record, 0xd0);
            word(&mut bytes, record + 4, (-(at as i32)) as u32);
            word(&mut bytes, record + 8, (name - record) as u32);
            word(&mut bytes, record + 12, id as u32);
            word(&mut bytes, record + 16, (1 - id) as u32);
        }
        bytes
    }

    #[test]
    fn named_brres_rigid_data_keeps_shapes_after_source_is_dropped() {
        let loaded = {
            let bytes = rigid_model_archive();
            let archive = crate::brres::Archive::parse(&bytes).unwrap();
            assert!(archive.load_rigid_model(b"cast").unwrap().is_none());
            archive.load_rigid_model(ARCHIVE_NAME).unwrap().unwrap()
        };
        assert_eq!(loaded.name(), ARCHIVE_NAME);
        let [first, second] = loaded.shapes() else {
            panic!("expected the two authored shapes in directory order");
        };
        assert_eq!([first.bind_bone(), second.bind_bone()], [1, 0]);
        assert_eq!(
            [first.mesh().bind_matrix(), second.mesh().bind_matrix()],
            [0, 1]
        );
        assert_eq!(first.mesh().triangles(), [[0, 1, 2], [1, 0, 3]]);
        assert_eq!(second.mesh().triangles(), [[0, 1, 2]]);
        assert_eq!(first.mesh().vertices()[0].position, [0.5, 0.5, 0.5]);
        assert_eq!(second.mesh().vertices()[0].position, [-0.5, 0.5, 0.75]);
        assert_eq!(second.mesh().vertices()[0].tex[0], [0.0, 1.0, 1.0]);

        let mut output = Output::default();
        let raster = Raster {
            cull: 0,
            blend: 0x18,
            zmode: 0x1f,
            efb_alpha: true,
        };
        for shape in loaded.shapes() {
            let mut transform = TRANSFORM;
            transform.model_to_view[2][3] = shape.bind_bone() as f32 * 0.125;
            shape
                .mesh()
                .append_to(
                    &mut output,
                    &transform,
                    Shading([0; SHADING_WORDS]),
                    raster,
                    SCISSOR,
                )
                .unwrap();
        }
        assert_eq!(output.indices, [0, 1, 2, 1, 0, 3, 4, 5, 6]);
        assert_eq!(output.vertices[0].pos, [0.5, 0.5, 0.375, 1.0]);
        assert_eq!(output.vertices[4].pos, [-0.5, 0.5, 0.375, 1.0]);
        assert_eq!(output.draw_ops, 2);
    }

    #[test]
    fn named_brres_rigid_data_rejects_bad_late_shape_and_binding() {
        use crate::brres::{Archive, Error as ArchiveError};

        let mut bytes = rigid_model_archive();
        bytes[ARCHIVE_MODEL + OTHER_OBJECT + 0x103] = 0xff;
        let archive = Archive::parse(&bytes).unwrap();
        assert!(archive
            .rigid_model(ARCHIVE_NAME)
            .unwrap()
            .unwrap()
            .mesh(0)
            .is_ok());
        assert_eq!(
            archive.load_rigid_model(ARCHIVE_NAME).err(),
            Some(ArchiveError::Geometry(Error::IndexOutOfBounds {
                attribute: "XYZ",
                index: 255
            })),
        );

        let mut bytes = rigid_model_archive();
        word(&mut bytes, ARCHIVE_MODEL + 0x94, 2);
        let archive = Archive::parse(&bytes).unwrap();
        assert_eq!(
            archive.load_rigid_model(ARCHIVE_NAME).err(),
            Some(ArchiveError::Malformed)
        );
    }

    const TRANSFORM: Transform = Transform {
        model_to_view: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 0.5, 0.125],
        ],
        view_to_clip: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    const SCISSOR: Rect = Rect {
        x: 8,
        y: 12,
        w: 320,
        h: 240,
    };

    #[test]
    fn rigid_model_preserves_z_and_independent_uv_indices() {
        let mesh = RigidMesh::parse(&model()).unwrap();
        assert_eq!(mesh.bind_matrix(), 0);
        let mut material = [0; SHADING_WORDS];
        material[sh::TEX] = 9;
        let raster = Raster {
            cull: 0,
            blend: 0x18,
            zmode: 0x1f,
            efb_alpha: true,
        };
        let mut output = Output::default();
        mesh.append_to(&mut output, &TRANSFORM, Shading(material), raster, SCISSOR)
            .unwrap();
        assert_eq!(output.indices, [0, 1, 2, 1, 0, 3]);
        assert_eq!(output.vertices.len(), 4);
        for (vertex, (position, tex)) in output.vertices.iter().zip([
            ([0.5, 0.5, 0.375, 1.0], [0.0, 0.0, 1.0]),
            ([-0.5, -0.5, 0.1875, 1.0], [1.0, 0.0, 1.0]),
            ([0.5, -0.5, 0.25, 1.0], [1.0, 1.0, 1.0]),
            ([-0.5, 0.5, 0.5, 1.0], [0.0, 1.0, 1.0]),
        ]) {
            assert_eq!(vertex.pos, position);
            assert_eq!(vertex.tex[0], tex);
        }
        let [Cmd::Draw(draw)] = output.cmds.as_slice() else {
            panic!("expected one rigid draw")
        };
        assert_eq!(draw.scissor, SCISSOR);
        assert_eq!(draw.raster, raster);
        assert_eq!(output.shadings[draw.shading as usize].0, material);
    }

    #[test]
    fn a_uv_seam_keeps_both_vertices_for_one_position_index() {
        let mut bytes = model();
        bytes[TRIANGLES + 14] = 3;
        let mesh = RigidMesh::parse(&bytes).unwrap();
        assert_eq!(mesh.triangles, [[0, 1, 2], [3, 0, 4]]);
        assert_eq!(mesh.vertices[1].position, mesh.vertices[3].position);
        assert_eq!(mesh.vertices[1].tex[0], [1.0, 0.0, 1.0]);
        assert_eq!(mesh.vertices[3].tex[0], [0.0, 1.0, 1.0]);
    }

    #[test]
    fn position_only_model_accepts_16_bit_indices() {
        let mut bytes = model();
        word(&mut bytes, OBJ + 0x0c, 3 << 9);
        word(&mut bytes, OBJ + 0x10, 0);
        word(&mut bytes, OBJ + 0x14, 0);
        word(&mut bytes, OBJ + 0x28, 15);
        word(&mut bytes, OBJ + 0x30, 1 << 9);
        half(&mut bytes, OBJ + 0x50, u16::MAX);
        word(&mut bytes, DEFINITIONS + 12, 3 << 9);
        word(&mut bytes, DEFINITIONS + 18, 0);
        word(&mut bytes, DEFINITIONS + 27, 0);
        bytes[TRIANGLES..TRIANGLES + 15]
            .copy_from_slice(&[0x90, 0, 6, 0, 2, 0, 0, 0, 1, 0, 0, 0, 2, 0, 3]);
        let mesh = RigidMesh::parse(&bytes).unwrap();
        assert_eq!(mesh.triangles, [[0, 1, 2], [1, 0, 3]]);
        assert_eq!(mesh.vertices[0].position, [0.5, 0.5, 0.5]);
        assert_eq!(mesh.vertices[0].tex[0], [0.0; 3]);
    }

    #[test]
    fn indexed_signed_arrays_use_their_authored_fractional_bits() {
        let mut bytes = model();
        word(&mut bytes, POS + 0x18, 3);
        bytes[POS + 0x1c..POS + 0x1e].copy_from_slice(&[4, 6]);
        word(&mut bytes, TEX + 0x18, 3);
        bytes[TEX + 0x1c..TEX + 0x1e].copy_from_slice(&[3, 4]);
        for (base, values) in [
            (
                POS + 0x40,
                &[-8_i16, -8, 2, 8, -8, 4, 8, 8, 8, -8, 8, 12][..],
            ),
            (TEX + 0x40, &[-1_i16, 0, 8, 0, 8, 8, 0, 8][..]),
        ] {
            for (i, value) in values.iter().enumerate() {
                half(&mut bytes, base + 2 * i, *value as u16);
            }
        }
        let vat = 0x47 | (0x37 << 21);
        word(&mut bytes, DEFINITIONS + 34, vat);
        let mesh = RigidMesh::parse(&bytes).unwrap();
        assert_eq!(mesh.vertices[0].position, [0.5, 0.5, 0.5]);
        assert_eq!(mesh.vertices[0].tex[0], [-0.125, 0.0, 1.0]);
        assert_eq!(mesh.vertices[1].position, [-0.5, -0.5, 0.125]);

        let mut malformed = bytes.clone();
        malformed[POS + 0x1c] = 32;
        assert!(matches!(
            RigidMesh::parse(&malformed),
            Err(Error::Unsupported(_))
        ));
        let mut malformed = bytes.clone();
        malformed[POS + 0x1d] = 5;
        assert!(matches!(
            RigidMesh::parse(&malformed),
            Err(Error::Unsupported(_))
        ));
        let mut malformed = bytes.clone();
        half(&mut malformed, TEX + 0x1e, 64);
        assert!(matches!(
            RigidMesh::parse(&malformed),
            Err(Error::Malformed)
        ));
        word(&mut bytes, DEFINITIONS + 34, vat ^ (1 << 25));
        assert!(matches!(
            RigidMesh::parse(&bytes),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn two_indexed_texcoords_preserve_independent_seams_and_vat_b() {
        const UV_DIRECTORY: usize = 0x360;
        const TEX1: usize = 0x3a0;
        let mut bytes = model();
        bytes.resize(0x400, 0);
        word(&mut bytes, 4, 0x400);
        word(&mut bytes, POS + 0x10, 0);
        word(&mut bytes, TEX + 0x10, 0);
        array(&mut bytes, TEX1, 1, [[0.0; 2]; 4]);
        word(&mut bytes, TEX1 + 0x18, 3);
        word(&mut bytes, TEX1 + 0x1c, 0x0304_0002);
        for (i, value) in [1i16, 7, -1, 2].into_iter().enumerate() {
            half(&mut bytes, TEX1 + 0x40 + 2 * i, value as u16);
        }
        word(&mut bytes, 0x24, UV_DIRECTORY as u32);
        word(&mut bytes, UV_DIRECTORY, 56);
        word(&mut bytes, UV_DIRECTORY + 4, 2);
        half(&mut bytes, UV_DIRECTORY + 8, u16::MAX);
        half(&mut bytes, UV_DIRECTORY + 12, 1);
        word(
            &mut bytes,
            UV_DIRECTORY + 36,
            (TEX as i32 - UV_DIRECTORY as i32) as u32,
        );
        word(&mut bytes, UV_DIRECTORY + 52, (TEX1 - UV_DIRECTORY) as u32);

        word(&mut bytes, OBJ, 0x140);
        word(&mut bytes, OBJ + 0x10, 15); // Both ST indices are 16-bit.
        word(&mut bytes, OBJ + 0x14, 0x20);
        word(&mut bytes, OBJ + 0x24, 0x40);
        word(&mut bytes, OBJ + 0x28, 33);
        word(&mut bytes, OBJ + 0x30, 0x6200);
        half(&mut bytes, OBJ + 0x48, 0);
        half(&mut bytes, OBJ + 0x50, 0);
        half(&mut bytes, OBJ + 0x52, 1);
        word(&mut bytes, DEFINITIONS + 18, 15);
        word(&mut bytes, DEFINITIONS + 27, 0x20);
        word(&mut bytes, DEFINITIONS + 40, 0x37); // VAT B, TEX1 S16.3 and two elements.
        bytes[TRIANGLES..TRIANGLES + 33].copy_from_slice(&[
            0x90, 0, 6, 2, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 2, 0, 0, 0, 0, 1, 0, 1, 2, 0, 0, 0, 0,
            3, 0, 3, 0, 1,
        ]);
        let check = |mesh: RigidMesh| {
            assert_eq!(mesh.triangles, [[0, 1, 2], [3, 0, 4]]);
            assert_eq!(mesh.vertices[1].position, mesh.vertices[3].position);
            assert_eq!(mesh.vertices[1].tex[0], mesh.vertices[3].tex[0]);
            assert_eq!(mesh.vertices[1].tex[1], [0.125, 0.875, 1.0]);
            assert_eq!(mesh.vertices[3].tex[1], [-0.125, 0.25, 1.0]);
        };
        check(RigidModel::parse(&bytes).unwrap().mesh(0).unwrap());
        check(RigidMesh::parse(&bytes).unwrap());

        let mut bad = bytes.clone();
        bad[TRIANGLES + 3 + 3 * 5 + 4] = 2;
        assert!(matches!(
            RigidMesh::parse(&bad),
            Err(Error::IndexOutOfBounds { index: 2, .. })
        ));
        word(&mut bytes, DEFINITIONS + 40, 0x27); // Same index width, different fraction.
        assert!(matches!(
            RigidMesh::parse(&bytes),
            Err(Error::Unsupported("VCD/VAT format"))
        ));
    }

    #[test]
    fn indexed_rgba8_preserves_color_seams_and_checks_bounds() {
        const COLORS: usize = 0x390;
        let mut bytes = model();
        bytes.resize(0x3d0, 0);
        word(&mut bytes, 4, 0x3d0);
        directory(&mut bytes, 0x20, 0x360, COLORS);
        word(&mut bytes, OBJ, 0x140);
        word(&mut bytes, OBJ + 0x24, 0x40);
        for (offset, value) in [
            (0, 0x40),
            (4, (-(COLORS as i32)) as u32),
            (8, 0x20),
            (0x14, 1),
            (0x18, 5),
            (0x1c, 0x0400_0002),
        ] {
            word(&mut bytes, COLORS + offset, value);
        }
        let rgba = [[255, 0, 0, 128], [0, 255, 64, 32]];
        bytes[COLORS + 0x20..COLORS + 0x28].copy_from_slice(rgba.as_flattened());
        for (attribute, id_at) in [(POS, 0x48), (TEX, 0x50)] {
            word(&mut bytes, attribute + 0x10, 0);
            half(&mut bytes, OBJ + id_at, 0);
        }
        let vcd = 0x400 | (2 << 13);
        let vat = 9 | (11 << 13) | (9 << 21);
        word(&mut bytes, OBJ + 0x0c, vcd);
        word(&mut bytes, OBJ + 0x14, 0x11);
        word(&mut bytes, OBJ + 0x28, 27);
        word(&mut bytes, OBJ + 0x30, 0x2a00);
        half(&mut bytes, OBJ + 0x4c, 0);
        word(&mut bytes, DEFINITIONS + 12, vcd);
        word(&mut bytes, DEFINITIONS + 27, 0x11);
        word(&mut bytes, DEFINITIONS + 34, vat);
        bytes[TRIANGLES..TRIANGLES + 27].copy_from_slice(&[
            // XYZ, COLOR0, and the two-byte TEX0 index.
            0x90, 0, 6, 2, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 2, 0, 1, 0, 1, 2, 0, 0, 0, 3, 0, 0, 3,
        ]);
        let check = |mesh: RigidMesh| {
            assert_eq!(mesh.triangles, [[0, 1, 2], [3, 0, 4]]);
            assert_eq!(mesh.vertices[1].position, mesh.vertices[3].position);
            assert_eq!(mesh.vertices[1].tex, mesh.vertices[3].tex);
            assert_eq!(mesh.vertices[1].color[0], [1.0, 0.0, 0.0, 128.0 / 255.0]);
            assert_eq!(
                mesh.vertices[3].color[0],
                [0.0, 1.0, 64.0 / 255.0, 32.0 / 255.0]
            );
        };
        check(RigidMesh::parse(&bytes).unwrap());
        check(RigidModel::parse(&bytes).unwrap().mesh(0).unwrap());

        let mut wrong = bytes.clone();
        wrong[TRIANGLES + 16] = 2;
        assert!(matches!(
            RigidMesh::parse(&wrong),
            Err(Error::IndexOutOfBounds {
                attribute: "COLOR0",
                index: 2
            })
        ));
        word(&mut wrong, DEFINITIONS + 34, vat ^ (7 << 14));
        assert!(matches!(
            RigidMesh::parse(&wrong),
            Err(Error::Unsupported(_))
        ));
        let mut wrong = bytes.clone();
        wrong[COLORS + 0x1c] = 3;
        assert!(matches!(
            RigidMesh::parse(&wrong),
            Err(Error::Unsupported(_))
        ));

        // The same model can use 16-bit indices for COLOR0 alone.
        let vcd = 0x400 | (3 << 13);
        word(&mut bytes, OBJ + 0x0c, vcd);
        word(&mut bytes, DEFINITIONS + 12, vcd);
        word(&mut bytes, OBJ + 0x28, 33);
        let mut packet = vec![0x90, 0, 6];
        for [pos, clr, hi, lo] in bytes[TRIANGLES + 3..TRIANGLES + 27].as_chunks::<4>().0 {
            packet.extend([*pos, 0, *clr, *hi, *lo]);
        }
        bytes[TRIANGLES..TRIANGLES + packet.len()].copy_from_slice(&packet);
        check(RigidModel::parse(&bytes).unwrap().mesh(0).unwrap());
    }

    #[test]
    fn rigid_packets_reset_strip_winding_and_retain_uv_seams() {
        let mut bytes = model();
        let stream = [
            0, 0x98, 0, 4, 0, 0, 0, 1, 0, 1, 2, 0, 2, 3, 0, 3, 0, 0x90, 0, 3, 0, 0, 3, 2, 0, 2, 3,
            0, 3, 0,
        ];
        bytes[TRIANGLES..TRIANGLES + stream.len()].copy_from_slice(&stream);
        word(&mut bytes, OBJ + 0x28, stream.len() as u32);
        word(&mut bytes, OBJ + 0x40, 7);
        word(&mut bytes, OBJ + 0x44, 3);

        let mesh = RigidMesh::parse(&bytes).unwrap();
        assert_eq!(mesh.triangles, [[0, 1, 2], [2, 1, 3], [4, 2, 3]]);
        assert_eq!(mesh.vertices[0].position, mesh.vertices[4].position);
        assert_eq!(mesh.vertices[0].tex[0], [0.0, 0.0, 1.0]);
        assert_eq!(mesh.vertices[4].tex[0], [0.0, 1.0, 1.0]);

        let mut bad_count = bytes.clone();
        word(&mut bad_count, OBJ + 0x44, 2);
        assert!(matches!(
            RigidMesh::parse(&bad_count),
            Err(Error::Malformed)
        ));
        let mut truncated = bytes.clone();
        word(&mut truncated, OBJ + 0x28, stream.len() as u32 - 2);
        assert!(matches!(
            RigidMesh::parse(&truncated),
            Err(Error::Malformed)
        ));
        bytes[TRIANGLES + 20] = 4;
        assert!(matches!(
            RigidMesh::parse(&bytes),
            Err(Error::IndexOutOfBounds {
                attribute: "XYZ",
                index: 4
            })
        ));
    }

    #[test]
    fn rejects_unverified_layouts_and_bad_bounds() {
        let bytes = model();
        for len in 0..bytes.len() {
            assert!(RigidMesh::parse(&bytes[..len]).is_err());
        }
        let mut bad = bytes.clone();
        word(&mut bad, 8, 10);
        assert!(matches!(
            RigidMesh::parse(&bad),
            Err(Error::UnsupportedVersion(10))
        ));
        let mut bad = bytes.clone();
        word(&mut bad, OBJ + 0x08, u32::MAX);
        assert!(matches!(RigidMesh::parse(&bad), Err(Error::Unsupported(_))));
        let mut bad = bytes.clone();
        word(&mut bad, OBJ + 0x0c, (2 << 9) | 1);
        assert!(matches!(RigidMesh::parse(&bad), Err(Error::Unsupported(_))));
        let mut bad = bytes.clone();
        word(&mut bad, OBJ + 0x30, (1 << 9) | (1 << 13) | (1 << 14));
        assert!(matches!(RigidMesh::parse(&bad), Err(Error::Unsupported(_))));
        let mut bad = bytes.clone();
        word(&mut bad, OBJ + 0x28, 33);
        assert!(matches!(RigidMesh::parse(&bad), Err(Error::Malformed)));
        let mut bad = bytes.clone();
        bad[TRIANGLES] = 0x99;
        assert!(matches!(RigidMesh::parse(&bad), Err(Error::Unsupported(_))));
        let mut bad = bytes.clone();
        bad[TRIANGLES + 3] = 4;
        assert!(matches!(
            RigidMesh::parse(&bad),
            Err(Error::IndexOutOfBounds { .. })
        ));
        let mut bad = bytes.clone();
        word(&mut bad, DEFINITIONS + 34, 7 | (9 << 21));
        assert!(matches!(RigidMesh::parse(&bad), Err(Error::Unsupported(_))));
        let mut bad = bytes.clone();
        word(&mut bad, POS + 0x40, f32::NAN.to_bits());
        assert!(matches!(RigidMesh::parse(&bad), Err(Error::Malformed)));
    }

    #[test]
    fn two_objects_share_arrays_and_reuse_geometry_at_distinct_poses() {
        let bytes = two_object_model();
        let model = RigidModel::parse(&bytes).unwrap();
        assert_eq!(model.object_count(), 2);
        let first = model.mesh(0).unwrap();
        let second = model.mesh(1).unwrap();
        assert_eq!((first.bind_matrix(), second.bind_matrix()), (0, 1));

        let mut output = Output::default();
        let mut poses = [TRANSFORM; 2];
        poses[1].model_to_view[2][3] = 0.0;
        let mut repeated_pose = poses[0];
        repeated_pose.model_to_view[2][3] = 0.25;
        let shading = Shading([0; SHADING_WORDS]);
        let raster = Raster {
            cull: 0,
            blend: 0x18,
            zmode: 0x1f,
            efb_alpha: true,
        };
        for (mesh, pose) in [
            (&first, &poses[first.bind_matrix() as usize]),
            (&second, &poses[second.bind_matrix() as usize]),
            (&first, &repeated_pose),
        ] {
            mesh.append_to(&mut output, pose, shading, raster, SCISSOR)
                .unwrap();
        }
        assert_eq!(
            output.indices,
            [0, 1, 2, 1, 0, 3, 4, 5, 6, 7, 8, 9, 8, 7, 10]
        );
        let positions: Vec<_> = output.vertices.iter().map(|v| v.pos).collect();
        assert_eq!(
            &positions[..4],
            &[
                [0.5, 0.5, 0.375, 1.0],
                [-0.5, -0.5, 0.1875, 1.0],
                [0.5, -0.5, 0.25, 1.0],
                [-0.5, 0.5, 0.5, 1.0],
            ]
        );
        assert_eq!(
            &positions[4..7],
            &[
                [-0.5, 0.5, 0.375, 1.0],
                [-0.5, -0.5, 0.0625, 1.0],
                [0.5, 0.5, 0.25, 1.0],
            ]
        );
        assert_eq!(positions[7], [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(output.vertices[4].tex[0], [0.0, 1.0, 1.0]);
        let [Cmd::Draw(a), Cmd::Draw(b), Cmd::Draw(c)] = output.cmds.as_slice() else {
            panic!("expected three rigid mesh instances");
        };
        assert_eq!(
            [a, b, c].map(|draw| (draw.first, draw.count, draw.raster, draw.scissor)),
            [
                (0, 6, raster, SCISSOR),
                (6, 3, raster, SCISSOR),
                (9, 6, raster, SCISSOR)
            ]
        );
        assert_eq!(output.draw_ops, 3);
        assert!(matches!(
            RigidMesh::parse(&bytes),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn multi_object_lookup_rejects_conflicting_ids_and_bindings() {
        let bytes = two_object_model();
        let mut bad = bytes.clone();
        word(&mut bad, OTHER_OBJECT + 0x3c, 0);
        assert!(matches!(RigidModel::parse(&bad), Err(Error::Malformed)));
        let mut bad = bytes.clone();
        word(&mut bad, POS + 0x10, 0);
        assert!(matches!(RigidModel::parse(&bad), Err(Error::Malformed)));
        let mut bad = bytes.clone();
        word(
            &mut bad,
            OBJ_DIRECTORY + 52,
            ((OBJ as i32) - OBJ_DIRECTORY as i32) as u32,
        );
        assert!(matches!(RigidModel::parse(&bad), Err(Error::Malformed)));
        let mut bad = bytes.clone();
        word(&mut bad, OBJ, 0x140);
        assert!(matches!(RigidModel::parse(&bad), Err(Error::Malformed)));
        let mut bad = bytes.clone();
        half(&mut bad, OTHER_OBJECT + 0x48, 2);
        let model = RigidModel::parse(&bad).unwrap();
        assert!(matches!(model.mesh(1), Err(Error::IndexOutOfBounds { .. })));
    }
}
