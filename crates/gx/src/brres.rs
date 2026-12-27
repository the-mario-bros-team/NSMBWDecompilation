//! Checked model and texture lookup in big-endian BRRES archives.

mod anim;
mod chr0;
mod clr0;
mod mat;
mod pat0;
mod scn0;
mod skin;
mod srt0;

#[cfg(test)]
mod compare;
#[cfg(test)]
mod corpus;

pub use anim::{
    BoolCurve, Clr0, Clr0Material, Clr0Target, ColorCurve, Curve, Pat0, Pat0Key, Pat0Material,
    Pat0Slot, Srt0, Srt0Material, Srt0Matrix, TextureSrtValue, Vis0, Vis0Node, CLR0_TARGETS,
    PAT0_SLOTS, SRT0_INDIRECT, SRT0_TEXTURES,
};
pub use chr0::{Chr0, Chr0Channel, Chr0Node};
pub use clr0::{Mdl0ChannelColors, Mdl0MaterialColors};
pub use mat::{
    Channel, ChannelControl, Combiner, CombinerOperation, CoordinateSource, IndirectStage,
    IndirectTev, Material, MaterialTexture, PixelState, TevStage, TextureCoordinate, TextureSrt,
};
pub use scn0::{
    CameraAim, LightKind, Scn0, Scn0Ambient, Scn0Camera, Scn0Light, Scn0LightSet, Scn0Specular,
};
pub use skin::{
    Bone, BonePose, MatrixBinding, SkinDraw, SkinShape, SkinVertex, SkinnedModel,
};
pub use srt0::Mdl0TextureSrt;

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::affine::{self, Matrix3x4};
use crate::host_draw::{DisplayListSequence, HostDrawError, HostInsertError};
use crate::host_mdl::{self, AuthoredPrimitives, RigidMesh, RigidModel, RigidXfMesh};
use crate::host_mesh::{MeshDrawError, Transform};
use crate::{sh, texture, Gpu, Output, Raster, Rect, Shading};

const MODEL_FOLDER: &[u8] = b"3DModels(NW4R)";
const MDL0_V11_NAME: usize = 0x48;
const MDL0_V11_HEADER_BYTES: usize = 0x8c;
const MDL0_V11_MATERIAL_PREFIX: usize = 0x418;
const MDL0_SAMPLER_BYTES: usize = 0x34;
const MDL0_PIXEL_BLEND_MASK: u32 = 0xffe3;
const TEXTURE_FOLDER: &[u8] = b"Textures(NW4R)";
const TEX0_HEADER_BYTES: usize = 0x40;
const PALETTE_FOLDER: &[u8] = b"Palettes(NW4R)";
const PLT0_HEADER_BYTES: usize = 0x40;
const VISIBILITY_FOLDER: &[u8] = b"AnmVis(NW4R)";
const VIS0_V4_HEADER_BYTES: usize = 0x28;
const TRANSFORM_ANIMATION_FOLDER: &[u8] = b"AnmChr(NW4R)";
const CHR0_V5_HEADER_BYTES: usize = 0x2c;
const TEXTURE_PATTERN_FOLDER: &[u8] = b"AnmTexPat(NW4R)";
const TEXTURE_SRT_FOLDER: &[u8] = b"AnmTexSrt(NW4R)";
const COLOR_ANIMATION_FOLDER: &[u8] = b"AnmClr(NW4R)";
const SCENE_FOLDER: &[u8] = b"AnmScn(NW4R)";
const SCALING_STANDARD: u32 = 0;
const SCALING_MAYA: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Malformed,
    UnsupportedContainerVersion(u16),
    DuplicateName,
    OverlappingMembers,
    ModelNameMismatch,
    TextureNameMismatch,
    MaterialNameMismatch,
    UnsupportedMaterial(&'static str),
    MissingTexture,
    UnsupportedDrawCommand(u8),
    UnsupportedDraw(&'static str),
    DrawIndexOutOfBounds { field: &'static str, index: u16 },
    UnsupportedTextureVersion(u32),
    UnsupportedTexture(&'static str),
    MissingPalette,
    PaletteNameMismatch,
    UnsupportedPaletteVersion(u32),
    UnsupportedPalette(&'static str),
    PaletteIndexOutOfBounds,
    UnsupportedVisibilityVersion(u32),
    UnsupportedVisibility(&'static str),
    UnsupportedTransformAnimationVersion(u32),
    UnsupportedTransformAnimation(&'static str),
    UnsupportedTexturePatternVersion(u32),
    UnsupportedTexturePattern(&'static str),
    UnsupportedTextureSrtVersion(u32),
    UnsupportedTextureSrt(&'static str),
    UnsupportedColorAnimationVersion(u32),
    UnsupportedColorAnimation(&'static str),
    UnsupportedSceneVersion(u32),
    UnsupportedScene(&'static str),
    TextureIdsExhausted,
    Geometry(host_mdl::Error),
}

/// MDL0 bytecode passes supported in authored order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelDrawPass {
    Opaque,
    /// Select only when the guest draw mode leaves translucent Z sorting off.
    Translucent,
}

/// One authored draw command. Visibility uses the named bone's state;
/// the shape's rigid bind matrix selects its pose independently.
#[derive(Clone, Copy)]
pub struct ModelDraw<'a> {
    pub material_id: u16,
    pub material_name: &'a [u8],
    pub shape_id: u16,
    pub visibility_bone_id: u16,
    /// Priority stored by the writer, retained as metadata.
    pub priority: u8,
}

/// Validated draw commands and the reusable meshes they reference.
pub struct ModelDrawPlan<'a> {
    draws: Vec<ModelDraw<'a>>,
    meshes: Vec<Option<ModelShape>>,
}

/// A validated draw pass whose commands, raw material names and meshes can
/// outlive the archive. The caller supplies pose, visibility and materials.
pub struct OwnedModelDrawPlan {
    draws: Vec<OwnedDrawCommand>,
    meshes: Vec<Option<ModelShape>>,
    material_names: HashMap<u16, Box<[u8]>>,
}

struct OwnedDrawCommand {
    material_id: u16,
    shape_id: u16,
    visibility_bone_id: u16,
    priority: u8,
}

pub use ModelDraw as OpaqueDraw;
pub use ModelDrawPlan as OpaqueDrawPlan;

/// An authored rigid shape and the bone that supplies its position transform.
pub struct ModelShape {
    mesh: RigidMesh,
    bind_bone: usize,
}

impl ModelShape {
    fn decode(
        geometry: &RigidModel<'_>,
        shape_id: usize,
        bone_count: usize,
    ) -> Result<Self, Error> {
        let mesh = geometry.mesh(shape_id).map_err(Error::Geometry)?;
        let bind_bone = geometry
            .bone_for_matrix(mesh.bind_matrix())
            .filter(|&id| id < bone_count)
            .ok_or(Error::Malformed)?;
        Ok(Self { mesh, bind_bone })
    }

    pub fn mesh(&self) -> &RigidMesh {
        &self.mesh
    }

    /// ID in the model's bone directory. The mesh retains its matrix slot.
    pub fn bind_bone(&self) -> usize {
        self.bind_bone
    }
}

/// Geometry and bind bones of an owned MDL0 v11 rigid model.
/// Shapes are kept in authored directory order and can be reused after
/// releasing the archive. Scene pose, materials and draw order are caller-owned.
pub struct LoadedRigidModel {
    name: Box<[u8]>,
    shapes: Vec<ModelShape>,
}

impl LoadedRigidModel {
    /// The exact model name as stored in the archive.
    pub fn name(&self) -> &[u8] {
        &self.name
    }

    /// Directory slots are also the model's shape IDs.
    pub fn shapes(&self) -> &[ModelShape] {
        &self.shapes
    }
}

/// Caller-resolved visibility and poses for the model's bones in ID order.
#[derive(Clone, Copy)]
pub struct ModelDrawPose<'a> {
    pub visible_bones: &'a [bool],
    /// Model-to-view transforms indexed by bone ID.
    pub model_to_view: &'a [Matrix3x4],
    /// Row-major view-to-clip projection, shared by the visible draws.
    pub view_to_clip: [[f32; 4]; 4],
}

/// Resolved transforms and authored visibility of a conventional MDL0 node tree.
pub struct Mdl0NodePose {
    visible_bones: Vec<bool>,
    model_to_view: Vec<Matrix3x4>,
}

pub use Mdl0NodePose as Mdl0StaticPose;

impl Mdl0NodePose {
    /// Supplies the resolved node pose to the existing model draw plan.
    pub fn draw_pose(&self, view_to_clip: [[f32; 4]; 4]) -> ModelDrawPose<'_> {
        ModelDrawPose {
            visible_bones: &self.visible_bones,
            model_to_view: &self.model_to_view,
            view_to_clip,
        }
    }
}

/// A CHR0 v5 transform clip bound to a conventional MDL0 v11 node tree.
pub struct Mdl0TransformAnimation<'a> {
    frame_count: u16,
    nodes: Vec<NodeCalc>,
    tracks: Vec<Option<ChrTrack<'a>>>,
}

pub use Mdl0TransformAnimation as Mdl0TranslationAnimation;

impl Mdl0TransformAnimation<'_> {
    pub fn frame_count(&self) -> u16 {
        self.frame_count
    }

    /// Samples the caller-resolved frame in `[0, frame_count)`. Curves hold
    /// their endpoint values outside their keyed interval. Bound tracks
    /// replace the local scale, rotation and translation before parent composition.
    pub fn pose_at(&self, frame: f32, root_to_view: Matrix3x4) -> Result<Mdl0NodePose, Error> {
        if !(0.0..f32::from(self.frame_count)).contains(&frame) {
            return Err(Error::UnsupportedTransformAnimation("CHR0 frame range"));
        }
        resolve_node_tree(&self.nodes, root_to_view, |node| {
            self.tracks[node].map(|track| LocalTransform {
                scale: track.scale.map(|axis| axis.sample(frame)),
                rotation: track
                    .rotation
                    .map(|axes| axes.map(|axis| axis.sample(frame))),
                translation: track.translation.map(|axis| axis.sample(frame)),
                segment_scale_compensated: track.segment_scale_compensated,
            })
        })
    }
}

/// Named VIS0 tracks bound to a model's node IDs for repeated frame sampling.
pub struct ModelVisibility<'a> {
    frame_count: u16,
    node_count: usize,
    tracks: Vec<(usize, VisibilityTrack<'a>)>,
}

enum VisibilityTrack<'a> {
    Constant(bool),
    Frames(&'a [u8]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisibilitySampleError {
    FrameOutOfBounds { frame: u16, frame_count: u16 },
    WrongNodeCount { actual: usize, expected: usize },
}

impl ModelVisibility<'_> {
    /// Number of stored frames available to this sampler.
    pub fn frame_count(&self) -> u16 {
        self.frame_count
    }

    /// Applies one resolved frame to visibility flags in model node-ID order.
    /// Unbound nodes retain the caller's value. Frame policy and playback
    /// state belong to the caller. Out-of-range frames and mismatched node
    /// counts leave the entire visibility slice intact.
    pub fn apply(
        &self,
        frame: u16,
        visible_bones: &mut [bool],
    ) -> Result<(), VisibilitySampleError> {
        if frame >= self.frame_count {
            return Err(VisibilitySampleError::FrameOutOfBounds {
                frame,
                frame_count: self.frame_count,
            });
        }
        if visible_bones.len() != self.node_count {
            return Err(VisibilitySampleError::WrongNodeCount {
                actual: visible_bones.len(),
                expected: self.node_count,
            });
        }
        let frame = usize::from(frame);
        for (node, track) in &self.tracks {
            visible_bones[*node] = match track {
                VisibilityTrack::Constant(value) => *value,
                VisibilityTrack::Frames(bits) => bits[frame / 8] & (0x80 >> (frame % 8)) != 0,
            };
        }
        Ok(())
    }
}

/// Live authored sampler and caller-owned GX state for one material slot.
#[derive(Clone, Copy)]
pub struct ModelDrawMaterial<'a> {
    pub sampler: &'a MaterialSampler,
    pub shading: Shading,
    pub raster: Raster,
}

pub use ModelDrawMaterial as OpaqueMaterial;
pub use ModelDrawPose as OpaquePose;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelSubmitError {
    MissingVisibility(u16),
    MissingPose(usize),
    MissingMaterial(u16),
    WrongGpu,
    Mesh {
        command: usize,
        source: MeshDrawError,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelInjectError {
    IncompleteFifo,
    Submit(ModelSubmitError),
    Output(HostDrawError),
}

pub use ModelInjectError as OpaqueInjectError;
pub use ModelSubmitError as OpaqueSubmitError;

impl From<HostInsertError> for ModelInjectError {
    fn from(error: HostInsertError) -> Self {
        match error {
            HostInsertError::IncompleteFifo => Self::IncompleteFifo,
            HostInsertError::Output(error) => Self::Output(error),
        }
    }
}

impl Gpu {
    /// Enqueues visible opaque draws at the current FIFO command boundary.
    pub fn submit_opaque_draws(
        &mut self,
        plan: &OpaqueDrawPlan<'_>,
        pose: &OpaquePose<'_>,
        materials: &[Option<OpaqueMaterial<'_>>],
        scissor: Rect,
    ) -> Result<(), OpaqueInjectError> {
        self.submit_model_draws(plan, pose, materials, scissor)
    }

    /// Enqueues a visible model draw pass at the current FIFO command boundary.
    /// Register samplers on this GPU. Port-owned samplers stay live across
    /// outputs, while standalone samplers follow their caller-managed lifetime.
    /// Earlier FIFO draws and copies keep their order.
    /// Later copies see the injected draws. FIFO register and interpolation
    /// state remain guest-owned, and the frame's texture generation advances
    /// only when the caller takes its output.
    pub fn submit_model_draws(
        &mut self,
        plan: &ModelDrawPlan<'_>,
        pose: &ModelDrawPose<'_>,
        materials: &[Option<ModelDrawMaterial<'_>>],
        scissor: Rect,
    ) -> Result<(), ModelInjectError> {
        if !self.pending.is_empty() {
            return Err(ModelInjectError::IncompleteFifo);
        }
        let mut draws = Output::default();
        plan.append_to(&mut draws, pose, materials, scissor)
            .map_err(ModelInjectError::Submit)?;
        self.submit_model_packet(draws)
    }

    pub(crate) fn submit_model_packet(&mut self, draws: Output) -> Result<(), ModelInjectError> {
        if draws
            .host_texture_uses
            .iter()
            .any(|lease| !self.textures.owns_host_textures(lease))
        {
            return Err(ModelInjectError::Submit(ModelSubmitError::WrongGpu));
        }
        self.submit_host_draws(draws).map_err(Into::into)
    }

    pub(crate) fn replace_model_packet<'a>(
        &mut self,
        spans: impl IntoIterator<Item = &'a [u8]>,
        draws: Output,
    ) -> Result<bool, ModelInjectError> {
        let mut spans = spans.into_iter().peekable();
        if draws.cmds.is_empty()
            || spans.peek().is_none()
            || !spans.all(|span| self.accepts_triangle_replacement(span))
        {
            return Ok(false);
        }
        self.submit_model_packet(draws)?;
        Ok(true)
    }

    pub(crate) fn replace_model_sequence(
        &mut self,
        mem: &dyn guest_mem::Ram,
        sequence: &DisplayListSequence,
        spans: &[&[u8]],
        authored: &[AuthoredPrimitives],
        draws: Output,
    ) -> Result<Option<Vec<u8>>, ModelInjectError> {
        if draws.cmds.is_empty() || !self.permits_model_replacement() {
            return Ok(None);
        }
        let Some(setup) =
            sequence.replacement_setup(&self.cp, spans, authored, draws.indices.len())
        else {
            return Ok(None);
        };
        self.submit_model_packet(draws)?;
        // Clip-space host draws carry their own shading and raster state.
        // State-only FIFO writes can follow them and still take effect before
        // the next original command. There are no copies, events or RAM reads.
        let mut events = Vec::new();
        self.feed(&setup, mem, &mut events);
        debug_assert!(events.is_empty() && self.pending.is_empty());
        Ok(Some(setup))
    }
}

impl<'a> ModelDrawPlan<'a> {
    pub fn draws(&self) -> &[ModelDraw<'a>] {
        &self.draws
    }

    pub fn mesh(&self, shape_id: u16) -> Option<&RigidMesh> {
        Some(&self.meshes.get(usize::from(shape_id))?.as_ref()?.mesh)
    }

    /// Moves out the decoded meshes and copies each used material's raw name
    /// once, retaining command order and the original directory IDs.
    pub fn into_owned(self) -> OwnedModelDrawPlan {
        let mut material_names = HashMap::new();
        let draws = self
            .draws
            .into_iter()
            .map(|draw| {
                material_names
                    .entry(draw.material_id)
                    .or_insert_with(|| draw.material_name.into());
                OwnedDrawCommand {
                    material_id: draw.material_id,
                    shape_id: draw.shape_id,
                    visibility_bone_id: draw.visibility_bone_id,
                    priority: draw.priority,
                }
            })
            .collect();
        OwnedModelDrawPlan {
            draws,
            meshes: self.meshes,
            material_names,
        }
    }

    /// Checked after `append_to` validates the visibility and draw references.
    pub(crate) fn supports_staged_primitives(
        &self,
        pose: &ModelDrawPose<'_>,
        can_match_authored: bool,
    ) -> bool {
        self.draws.iter().all(|draw| {
            if !pose.visible_bones[usize::from(draw.visibility_bone_id)] {
                return true;
            }
            let mesh = self
                .mesh(draw.shape_id)
                .expect("validated model draw shape");
            mesh.staging_compatible && (can_match_authored || !mesh.primitives.has_color1())
        })
    }

    /// Appends the visible draws in bytecode order to a GX frame.
    /// `materials` is indexed by the authored material ID. Register the
    /// samplers on the same GX instance and submit their uploads with or
    /// before this frame. Port-owned samplers stay live until dependent
    /// outputs are recycled or dropped. Release standalone samplers after
    /// using their last output.
    /// Submit before any framebuffer copy that should include these draws.
    /// Hidden commands only require the visibility entry. An error leaves
    /// the frame's commands, geometry and uploads intact.
    pub fn append_to(
        &self,
        output: &mut Output,
        pose: &ModelDrawPose<'_>,
        materials: &[Option<ModelDrawMaterial<'_>>],
        scissor: Rect,
    ) -> Result<(), ModelSubmitError> {
        Self::append_draws(
            self.draws.iter().copied(),
            &self.meshes,
            output,
            pose,
            materials,
            scissor,
        )
    }

    fn append_draws(
        draws: impl Iterator<Item = ModelDraw<'a>>,
        meshes: &[Option<ModelShape>],
        output: &mut Output,
        pose: &ModelDrawPose<'_>,
        materials: &[Option<ModelDrawMaterial<'_>>],
        scissor: Rect,
    ) -> Result<(), ModelSubmitError> {
        let mut visible = Vec::new();
        for (command, draw) in draws.enumerate() {
            let bone = draw.visibility_bone_id;
            let visible_bone = pose
                .visible_bones
                .get(usize::from(bone))
                .ok_or(ModelSubmitError::MissingVisibility(bone))?;
            if !visible_bone {
                continue;
            }
            let shape = meshes[usize::from(draw.shape_id)]
                .as_ref()
                .expect("validated model draw shape");
            let model_to_view = pose
                .model_to_view
                .get(shape.bind_bone)
                .ok_or(ModelSubmitError::MissingPose(shape.bind_bone))?;
            let material = materials
                .get(usize::from(draw.material_id))
                .and_then(Option::as_ref)
                .ok_or(ModelSubmitError::MissingMaterial(draw.material_id))?;
            visible.push((command, &shape.mesh, model_to_view, material));
        }

        // Mesh projection and the final frame bounds can still fail after
        // resolving every caller input. Only the host draw lists grow here.
        let vertices = output.vertices.len();
        let indices = output.indices.len();
        let shadings = output.shadings.len();
        let cmds = output.cmds.len();
        let draw_ops = output.draw_ops;
        let texture_uses = output.host_texture_uses.len();
        let result =
            visible
                .into_iter()
                .try_for_each(|(command, mesh, model_to_view, material)| {
                    let transform = Transform {
                        model_to_view: *model_to_view,
                        view_to_clip: pose.view_to_clip,
                    };
                    let mut shading = material.shading;
                    material.sampler.bind(&mut shading);
                    let previous_draw_ops = output.draw_ops;
                    mesh.append_to(output, &transform, shading, material.raster, scissor)
                        .map_err(|source| ModelSubmitError::Mesh { command, source })?;
                    if output.draw_ops != previous_draw_ops {
                        if let Some(lease) = &material.sampler.lease {
                            lease.retain_in(&mut output.host_texture_uses);
                        }
                    }
                    Ok(())
                });
        if result.is_err() {
            output.vertices.truncate(vertices);
            output.indices.truncate(indices);
            output.shadings.truncate(shadings);
            output.cmds.truncate(cmds);
            output.draw_ops = draw_ops;
            output.host_texture_uses.truncate(texture_uses);
        }
        result
    }
}

impl OwnedModelDrawPlan {
    /// Iterates over the selected pass in authored bytecode order.
    pub fn draws(&self) -> impl ExactSizeIterator<Item = ModelDraw<'_>> + '_ {
        self.draws.iter().map(|draw| ModelDraw {
            material_id: draw.material_id,
            material_name: &self.material_names[&draw.material_id],
            shape_id: draw.shape_id,
            visibility_bone_id: draw.visibility_bone_id,
            priority: draw.priority,
        })
    }

    pub fn mesh(&self, shape_id: u16) -> Option<&RigidMesh> {
        Some(&self.meshes.get(usize::from(shape_id))?.as_ref()?.mesh)
    }

    /// Appends one pass with the same material slots, visibility and rollback
    /// behavior as [`ModelDrawPlan::append_to`].
    pub fn append_to(
        &self,
        output: &mut Output,
        pose: &ModelDrawPose<'_>,
        materials: &[Option<ModelDrawMaterial<'_>>],
        scissor: Rect,
    ) -> Result<(), ModelSubmitError> {
        ModelDrawPlan::append_draws(self.draws(), &self.meshes, output, pose, materials, scissor)
    }
}

/// An authored material's TEXMAP0 and optional TEXMAP1 uploads.
pub struct MaterialSampler {
    maps: Vec<BoundSampler>,
    lease: Option<texture::HostTextureUse>,
}

struct BoundSampler {
    texture: texture::TextureBinding,
    sampler_key: u32,
}

/// The decoded textures and authored settings of one static MDL0 material.
/// The texture ID space belongs to the GPU that eventually uploads them.
pub struct LoadedMdl0Samplers {
    maps: Vec<Mdl0SamplerData>,
}

/// An authored sampler and its decoded image, independent of a GPU cache.
pub struct Mdl0SamplerData {
    size: [u16; 2],
    sampler_key: u32,
    levels: Vec<Vec<u8>>,
}

impl Mdl0SamplerData {
    /// Width and height in pixels at the largest level.
    pub fn size(&self) -> [u16; 2] {
        self.size
    }

    /// The packed sampler settings consumed by the renderer's shading state.
    pub fn sampler_key(&self) -> u32 {
        self.sampler_key
    }

    /// Row-major RGBA8 mip data, largest level first.
    pub fn levels(&self) -> &[Vec<u8>] {
        &self.levels
    }
}

impl LoadedMdl0Samplers {
    /// TEXMAP0 and optional TEXMAP1 in authored slot order.
    pub fn maps(&self) -> &[Mdl0SamplerData] {
        &self.maps
    }

    /// Moves the prepared levels into the GPU's next output. Keep the returned
    /// sampler through its last draw and release it on this GPU afterwards.
    pub fn upload(self, gpu: &mut Gpu) -> Result<MaterialSampler, Error> {
        let ids = gpu
            .textures
            .reserve_ids(self.maps.len())
            .ok_or(Error::TextureIdsExhausted)?;
        let maps = ids
            .zip(self.maps)
            .map(|(id, map)| BoundSampler {
                texture: gpu
                    .textures
                    .queue_decoded_host_levels(id, map.size, map.levels),
                sampler_key: map.sampler_key,
            })
            .collect();
        Ok(MaterialSampler { maps, lease: None })
    }
}

/// A checked authored material pixel display list, ready to apply to draw state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mdl0PixelState {
    alpha_compare: u32,
    zmode: u32,
    blend: u32,
    dst_alpha: u32,
}

impl Mdl0PixelState {
    /// Applies the authored pixel commands to caller-owned draw state.
    /// Supply the pending 24-bit BP mask at entry to the pixel display list,
    /// and the previous alpha compare in `shading`. The blend command
    /// preserves write enables and dither from `raster.blend`.
    pub fn apply(self, incoming_bp_mask: u32, shading: &mut Shading, raster: &mut Raster) {
        let mask = incoming_bp_mask & 0xff_ffff;
        let words = &mut shading.0;
        words[sh::ALPHA_TEST] = (words[sh::ALPHA_TEST] & !mask) | (self.alpha_compare & mask);
        words[sh::CONST_ALPHA] = self.dst_alpha;
        raster.zmode = self.zmode;
        raster.blend = (raster.blend & !MDL0_PIXEL_BLEND_MASK) | self.blend;
        words[sh::BLEND] = (words[sh::BLEND] & !0xffff) | (raster.blend & 0xffff);
    }

    fn parse(bytes: &[u8; 0x20]) -> Result<Self, Error> {
        let [alpha, zmode, mask, blend, dst_alpha] = [1, 6, 11, 16, 21].map(|at| word(bytes, at));
        if bytes[..25].iter().step_by(5).any(|&op| op != 0x61)
            || bytes[25..] != [0; 7]
            || alpha >> 24 != 0xf3
            || zmode >> 5 != 0x4000_0000 >> 5
            || mask != (0xfe00_0000 | MDL0_PIXEL_BLEND_MASK)
            || blend >> 16 != 0x4100
            || blend & 2 != 0 // Logic operations depend on renderer device support.
            || dst_alpha >> 9 != 0x4200_0000 >> 9
        {
            return Err(Error::UnsupportedMaterial("MDL0 pixel display list"));
        }
        Ok(Self {
            alpha_compare: alpha & 0xff_ffff,
            zmode: zmode & 0x1f,
            blend: blend & MDL0_PIXEL_BLEND_MASK,
            dst_alpha: dst_alpha & 0x1ff,
        })
    }
}

/// Authored initial TEV color and konst registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mdl0TevColors {
    color: [Option<[u32; 2]>; 3],
    konst: [Option<[u32; 2]>; 4],
}

impl Mdl0TevColors {
    /// Applies the authored register groups to caller-owned draw state.
    /// PREV and omitted groups retain their incoming values. The BP mask at
    /// entry must allow a full write. A partial mask merges against the last
    /// raw BP word, which can come from either register bank.
    pub fn apply(self, incoming_bp_mask: u32, shading: &mut Shading) -> Result<(), Error> {
        if incoming_bp_mask != 0xff_ffff {
            return Err(Error::UnsupportedMaterial(
                "MDL0 TEV color incoming BP mask",
            ));
        }
        for (start, writes) in [
            (sh::TEV_COLOR + 2, self.color.as_slice()),
            (sh::TEV_KONST, self.konst.as_slice()),
        ] {
            for (dst, pair) in shading.0[start..]
                .as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip(writes)
            {
                if let Some(pair) = pair {
                    *dst = *pair;
                }
            }
        }
        Ok(())
    }

    fn from_material(material: &Member<'_>) -> Result<Self, Error> {
        let display_list =
            material_state_display_list(material, 2, "MDL0 TEV color display list flags")?;
        let block = display_list[0x20..]
            .first_chunk::<0x80>()
            .ok_or(Error::Malformed)?;
        Self::parse(block)
    }

    fn parse(bytes: &[u8; 0x80]) -> Result<Self, Error> {
        if bytes[60..64] != [0; 4] || bytes[104..] != [0; 24] {
            return Err(Error::UnsupportedMaterial("MDL0 TEV color padding"));
        }
        let mut color = [None; 3];
        for (slot, (dst, group)) in color
            .iter_mut()
            .zip(bytes[..60].as_chunks::<20>().0)
            .enumerate()
        {
            *dst = parse_tev_color_pair(group, 0xe2 + 2 * slot as u8, false)?;
        }
        let mut konst = [None; 4];
        for (slot, (dst, group)) in konst
            .iter_mut()
            .zip(bytes[64..104].as_chunks::<10>().0)
            .enumerate()
        {
            *dst = parse_tev_color_pair(group, 0xe0 + 2 * slot as u8, true)?;
        }
        Ok(Self { color, konst })
    }
}

fn parse_tev_color_pair(
    bytes: &[u8],
    register: u8,
    konst: bool,
) -> Result<Option<[u32; 2]>, Error> {
    if bytes.iter().all(|&n| n == 0) {
        return Ok(None);
    }
    let invalid = Error::UnsupportedMaterial("MDL0 TEV color commands");
    let [lo, hi, repeated @ ..] = bytes.as_chunks::<5>().0 else {
        return Err(invalid);
    };
    if lo[..2] != [0x61, register]
        || hi[..2] != [0x61, register + 1]
        || repeated.iter().any(|cmd| cmd != hi)
    {
        return Err(invalid);
    }
    let pair = [lo, hi].map(|cmd| word(cmd, 1) & 0xff_ffff);
    let (mask, bank) = if konst {
        (0x8f_f0ff, 0x80_0000)
    } else {
        (0x7f_f7ff, 0)
    };
    if pair
        .iter()
        .any(|&word| word & !mask != 0 || word & 0x80_0000 != bank)
    {
        return Err(invalid);
    }
    Ok(Some(pair))
}

/// A checked direct TEV program using normalized ST coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mdl0TevProgram {
    stages: u8,
    maps: u8,
    swap: [u32; 8],
    konst_select: [u32; 8],
    order: [u32; 8],
    indirect_order: u32,
    env: [[u32; 2]; 16],
}

impl Mdl0TevProgram {
    /// Applies the authored program to caller-owned shading. The caller
    /// supplies TEV register contents, normalized ST0 and optional ST1, and
    /// matching TEXMAP0 and optional TEXMAP1 bindings. A COLOR1 raster
    /// input requires caller state and vertices that provide both channels.
    pub fn apply(self, shading: &mut Shading) {
        let words = &mut shading.0;
        // Preserve channel, culling, and every other caller GENMODE field.
        let program_mode = 0x0f | (0xf << 10) | (7 << 16);
        words[sh::GENMODE] = (words[sh::GENMODE] & !program_mode)
            | u32::from(self.maps)
            | (u32::from(self.stages - 1) << 10);
        let stages = usize::from(self.stages);
        let pairs = stages.div_ceil(2);
        for (i, dst) in words[sh::KSEL..sh::KSEL + 8].iter_mut().enumerate() {
            let selectors = if i < pairs {
                self.konst_select[i]
            } else {
                *dst & !0xf
            };
            *dst = self.swap[i] | selectors;
        }
        words[sh::TREF..sh::TREF + pairs].copy_from_slice(&self.order[..pairs]);
        words[sh::IREF] = self.indirect_order;
        words[sh::ENV..sh::ENV + stages * 2].copy_from_slice(self.env[..stages].as_flattened());
        words[sh::IND_CMD..sh::IND_CMD + stages].fill(0);
    }

    fn parse(shader: &[u8; 0x200], stages: u8, maps: u8, channels: u8) -> Option<Self> {
        // Eight 48-byte stage-pair slots follow the swap tables and IREF.
        let (active, unused) =
            shader[0x80..].split_at_checked(48 * usize::from(stages).div_ceil(2))?;
        if shader[0x0c] != stages
            || shader[0x0d..0x10] != [0; 3]
            || shader[0x18..0x20] != [0; 8]
            || shader[0x75..0x80] != [0; 11]
            || unused.iter().any(|&byte| byte != 0)
        {
            return None;
        }
        for (coord, &map) in shader[0x10..0x18].iter().enumerate() {
            let expected = if coord < usize::from(maps) {
                coord as u8
            } else {
                0xff
            };
            if map != expected {
                return None;
            }
        }
        let mut swap = [0; 8];
        for (index, fields) in shader[0x20..0x70].as_chunks::<10>().0.iter().enumerate() {
            if shader_bp(fields, 0, 0xfe)? != 0xf {
                return None;
            }
            let value = shader_bp(fields, 5, 0xf6 + index as u8)?;
            swap[index] = value & 0xf;
        }
        let indirect_order = shader_bp(shader, 0x70, 0x27)?;
        let mut konst_select = [0; 8];
        let mut order = [0; 8];
        let mut env = [[0; 2]; 16];
        for (i, (pair, combiners)) in active
            .as_chunks::<48>()
            .0
            .iter()
            .zip(env.as_chunks_mut::<2>().0)
            .enumerate()
        {
            let pair_index = i as u8;
            if shader_bp(pair, 0, 0xfe)? != 0xff_fff0 || pair[45..] != [0; 3] {
                return None;
            }
            let selectors = shader_bp(pair, 5, 0xf6 + pair_index)? & !0xf;
            let routes = shader_bp(pair, 10, 0x28 + pair_index)?;
            if routes & !0x3f_f3ff != 0 {
                return None;
            }
            konst_select[i] = selectors;
            order[i] = routes;
            for (half, dst) in combiners.iter_mut().enumerate() {
                let stage = 2 * pair_index + half as u8;
                let color = 15 + 5 * half;
                let alpha = 25 + 5 * half;
                let indirect = 35 + 5 * half;
                let route = (routes >> (12 * half)) & 0x3ff;
                if stage >= stages {
                    if ![color, alpha, indirect]
                        .into_iter()
                        .all(|at| pair[at..at + 5] == [0; 5])
                        || route != 0x3bf
                        || selectors >> 14 != 0
                    {
                        return None;
                    }
                    continue;
                }
                let map = route & 7;
                let coord = (route >> 3) & 7;
                let raster = (route >> 7) & 7;
                let color_sel = (selectors >> (4 + 10 * half)) & 0x1f;
                let alpha_sel = (selectors >> (9 + 10 * half)) & 0x1f;
                if (route & 0x40 != 0 && (map != coord || map >= u32::from(maps)))
                    || !(matches!(raster, 0 | 7) || (raster == 1 && channels == 2))
                    || matches!(color_sel, 8..=11)
                    || matches!(alpha_sel, 8..=15)
                    || shader_bp(pair, indirect, 0x10 + stage)? != 0
                {
                    return None;
                }
                *dst = [
                    shader_bp(pair, color, 0xc0 + 2 * stage)?,
                    shader_bp(pair, alpha, 0xc1 + 2 * stage)?,
                ];
            }
        }
        Some(Self {
            stages,
            maps,
            swap,
            konst_select,
            order,
            indirect_order,
            env,
        })
    }
}

fn shader_bp(bytes: &[u8], at: usize, register: u8) -> Option<u32> {
    let packet = bytes.get(at..)?.first_chunk::<5>()?;
    (packet[..2] == [0x61, register]).then(|| word(packet, 1) & 0xff_ffff)
}

impl MaterialSampler {
    /// Binds maps in order and sizes the matching normalized ST coordinates.
    /// The caller selects the combiner stages and supplies ST0 and, for a
    /// two-map material, ST1. Each coordinate uses its matching map's size.
    /// Keep this sampler live through any draws built directly from that shading.
    pub fn bind(&self, shading: &mut Shading) {
        for (slot, map) in self.maps.iter().enumerate() {
            let bound = map.texture;
            let size = u32::from(bound.width) | (u32::from(bound.height) << 16);
            shading.0[sh::TEX + slot] = bound.id;
            shading.0[sh::SAMPLER + slot] = map.sampler_key;
            shading.0[sh::TEX_SIZE + slot] = size;
            shading.0[sh::SU_SIZE + slot] = size;
        }
    }

    /// Releases a standalone upload after its last output on the allocating
    /// GX instance. Port-owned uploads retire when their last output is gone.
    pub fn release(self, gpu: &mut Gpu) {
        if let Some(ids) = self.into_standalone_ids() {
            gpu.textures.release_host_ids(ids);
        }
    }

    pub(crate) fn into_standalone_ids(self) -> Option<Range<u32>> {
        if self.lease.is_some() {
            return None;
        }
        let first = self.maps.first()?.texture.id;
        Some(first..first + self.maps.len() as u32)
    }
}

struct TextureImage<'a> {
    size: [u16; 2],
    format: u32,
    level_count: u8,
    data: &'a [u8],
    palette: (&'a [u8], u32),
}

/// Already validated sampler sources from the same material. The threaded
/// port owns their encoded images and palettes across the worker boundary.
pub(crate) struct SamplerRecipe<Bytes>(Vec<SamplerSource<Bytes>>);

struct SamplerSource<Bytes> {
    size: [u16; 2],
    format: u32,
    level_count: u8,
    data: Bytes,
    palette: Bytes,
    palette_format: u32,
    sampler_key: u32,
}

impl SamplerRecipe<&[u8]> {
    pub(crate) fn into_owned(self) -> SamplerRecipe<Vec<u8>> {
        SamplerRecipe(
            self.0
                .into_iter()
                .map(|source| SamplerSource {
                    size: source.size,
                    format: source.format,
                    level_count: source.level_count,
                    data: source.data.to_vec(),
                    palette: source.palette.to_vec(),
                    palette_format: source.palette_format,
                    sampler_key: source.sampler_key,
                })
                .collect(),
        )
    }
}

impl<Bytes: AsRef<[u8]>> SamplerRecipe<Bytes> {
    pub(crate) fn upload(self, gpu: &mut Gpu, tracked: bool) -> Result<MaterialSampler, Error> {
        let ids = gpu
            .textures
            .reserve_ids(self.0.len())
            .ok_or(Error::TextureIdsExhausted)?;
        let maps = ids
            .clone()
            .zip(self.0)
            .map(|(id, source)| BoundSampler {
                texture: gpu.textures.queue_host_levels(
                    id,
                    source.size,
                    source.format,
                    source.level_count,
                    source.data.as_ref(),
                    (source.palette.as_ref(), source.palette_format),
                ),
                sampler_key: source.sampler_key,
            })
            .collect();
        let lease = tracked.then(|| gpu.textures.track_host_textures(ids));
        Ok(MaterialSampler { maps, lease })
    }
}

struct Member<'a> {
    name: &'a [u8],
    start: usize,
    bytes: &'a [u8],
}

impl<'a> Member<'a> {
    fn payload(&self, tag: &[u8; 4]) -> Result<&'a [u8], Error> {
        let header = self.bytes.first_chunk::<16>().ok_or(Error::Malformed)?;
        if &header[..4] != tag || relative(self.start, word(header, 12)) != Some(0) {
            return Err(Error::Malformed);
        }
        let size = word(header, 4) as usize;
        if size < header.len() {
            return Err(Error::Malformed);
        }
        self.bytes.get(..size).ok_or(Error::OverlappingMembers)
    }
}

/// The supported named resource directories of one borrowed BRRES archive.
pub struct Archive<'a> {
    bytes: &'a [u8],
    pool_start: usize,
    models: Vec<Member<'a>>,
    textures: Vec<Member<'a>>,
    palettes: Vec<Member<'a>>,
    visibility: Vec<Member<'a>>,
    transform_animations: Vec<Member<'a>>,
    texture_patterns: Vec<Member<'a>>,
    texture_srts: Vec<Member<'a>>,
    color_animations: Vec<Member<'a>>,
    scenes: Vec<Member<'a>>,
}

impl<'a> Archive<'a> {
    /// Validates the archive directories. Other resource types contribute
    /// member boundaries, and can remain opaque to the geometry reader.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Error> {
        let file = bytes.get(..16).ok_or(Error::Malformed)?;
        if &file[..6] != b"bres\xfe\xff" || word(file, 8) as usize != bytes.len() {
            return Err(Error::Malformed);
        }
        let version = half(file, 6);
        if version != 0 {
            return Err(Error::UnsupportedContainerVersion(version));
        }
        let root_at = usize::from(half(file, 12));
        let root = bytes
            .get(root_at..)
            .and_then(|tail| tail.get(..8))
            .ok_or(Error::Malformed)?;
        let root_end = root_at
            .checked_add(word(root, 4) as usize)
            .ok_or(Error::Malformed)?;
        if root_at < file.len() || &root[..4] != b"root" || root_end > bytes.len() {
            return Err(Error::Malformed);
        }
        let root = Dictionary::parse(bytes, root_at + root.len()).ok_or(Error::Malformed)?;
        if root.span().end > root_end || !root.has_sentinel() {
            return Err(Error::Malformed);
        }

        let mut pool_start = bytes.len();
        let mut groups = vec![root.span()];
        let mut group_names = HashSet::new();
        let mut member_starts = Vec::new();
        let mut models = Vec::new();
        let mut textures = Vec::new();
        let mut palettes = Vec::new();
        let mut visibility = Vec::new();
        let mut transform_animations = Vec::new();
        let mut texture_patterns = Vec::new();
        let mut texture_srts = Vec::new();
        let mut color_animations = Vec::new();
        let mut scenes = Vec::new();
        let section_count = usize::from(half(file, 14));
        for entry in root.entries() {
            let (folder_name, folder_at, name_at) = root.resolve(bytes, entry, root_end)?;
            if !group_names.insert(folder_name) {
                return Err(Error::DuplicateName);
            }
            pool_start = pool_start.min(name_at);
            let group = Dictionary::parse(bytes, folder_at).ok_or(Error::Malformed)?;
            let span = group.span();
            if span.start < root.span().end || span.end > root_end || !group.has_sentinel() {
                return Err(Error::Malformed);
            }
            groups.push(span);
            if member_starts.len() + group.entries().len() >= section_count {
                return Err(Error::Malformed);
            }
            let mut member_names = HashSet::new();
            for entry in group.entries() {
                let (name, member_at, name_at) = group.resolve(bytes, entry, root_end)?;
                if !member_names.insert(name) {
                    return Err(Error::DuplicateName);
                }
                pool_start = pool_start.min(name_at);
                member_starts.push(member_at);
                if folder_name == MODEL_FOLDER {
                    models.push((name, member_at));
                }
                if folder_name == TEXTURE_FOLDER {
                    textures.push((name, member_at));
                }
                if folder_name == PALETTE_FOLDER {
                    palettes.push((name, member_at));
                }
                if folder_name == VISIBILITY_FOLDER {
                    visibility.push((name, member_at));
                }
                if folder_name == TRANSFORM_ANIMATION_FOLDER {
                    transform_animations.push((name, member_at));
                }
                if folder_name == TEXTURE_PATTERN_FOLDER {
                    texture_patterns.push((name, member_at));
                }
                if folder_name == TEXTURE_SRT_FOLDER {
                    texture_srts.push((name, member_at));
                }
                if folder_name == COLOR_ANIMATION_FOLDER {
                    color_animations.push((name, member_at));
                }
                if folder_name == SCENE_FOLDER {
                    scenes.push((name, member_at));
                }
            }
        }
        groups.sort_unstable_by_key(|span| span.start);
        if groups.windows(2).any(|pair| pair[0].end > pair[1].start) {
            return Err(Error::Malformed);
        }
        if member_starts.len() + 1 != section_count
            || member_starts
                .iter()
                .any(|&at| !(root_end..pool_start).contains(&at))
        {
            return Err(Error::Malformed);
        }
        member_starts.sort_unstable();
        if member_starts.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(Error::OverlappingMembers);
        }
        let bounded = |(name, start)| {
            let index = member_starts.partition_point(|&member| member <= start);
            let end = member_starts.get(index).copied().unwrap_or(pool_start);
            Member {
                name,
                start,
                bytes: &bytes[start..end],
            }
        };
        let models = models
            .into_iter()
            .map(|entry| {
                let member = bounded(entry);
                let bytes = member.payload(b"MDL0")?;
                Ok(Member { bytes, ..member })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            bytes,
            pool_start,
            models,
            textures: textures.into_iter().map(bounded).collect(),
            palettes: palettes.into_iter().map(bounded).collect(),
            visibility: visibility.into_iter().map(bounded).collect(),
            transform_animations: transform_animations.into_iter().map(bounded).collect(),
            texture_patterns: texture_patterns.into_iter().map(bounded).collect(),
            texture_srts: texture_srts.into_iter().map(bounded).collect(),
            color_animations: color_animations.into_iter().map(bounded).collect(),
            scenes: scenes.into_iter().map(bounded).collect(),
        })
    }

    /// Opens the exact raw-named MDL0 v11 member from `3DModels(NW4R)`.
    /// Mesh selection and draw submission use the existing rigid model API.
    pub fn rigid_model(&self, name: &[u8]) -> Result<Option<RigidModel<'a>>, Error> {
        self.mdl0_v11(name)?
            .map(|member| RigidModel::parse(member.bytes).map_err(Error::Geometry))
            .transpose()
    }

    /// Decodes all rigid shapes and their bind bones without allocating GPU
    /// resources. Missing model names return `None`. Every shape must satisfy
    /// the rigid mesh reader and name a valid authored bone before this returns.
    pub fn load_rigid_model(&self, name: &[u8]) -> Result<Option<LoadedRigidModel>, Error> {
        let Some(model) = self.mdl0_v11(name)? else {
            return Ok(None);
        };
        let geometry = RigidModel::parse(model.bytes).map_err(Error::Geometry)?;
        let bones = self.model_records(model, 0x14, 0xd0)?;
        let shapes = (0..geometry.object_count())
            .map(|id| ModelShape::decode(&geometry, id, bones.len()))
            .collect::<Result<_, _>>()?;
        Ok(Some(LoadedRigidModel {
            name: model.name.into(),
            shapes,
        }))
    }

    /// Opens one normal-bearing rigid shape for explicit caller-configured XF.
    pub fn rigid_normal_mesh(
        &self,
        name: &[u8],
        shape: usize,
    ) -> Result<Option<RigidXfMesh>, Error> {
        self.mdl0_v11(name)?
            .map(|member| RigidXfMesh::parse(member.bytes, shape).map_err(Error::Geometry))
            .transpose()
    }

    /// Plans an MDL0 v11 `DrawOpa` stream in its bytecode order.
    pub fn opaque_draw_plan(&self, name: &[u8]) -> Result<Option<OpaqueDrawPlan<'a>>, Error> {
        self.model_draw_plan(name, ModelDrawPass::Opaque)
    }

    /// Plans the selected MDL0 v11 stream in its bytecode order. The caller
    /// evaluates visibility and pose, supplies raster and TEV state, and may
    /// resolve each command's material through [Self::upload_mdl0_sampler].
    /// Use this plan only when the guest does not sort the selected pass by depth.
    /// `NodeTree` pose evaluation is separate from this plan.
    /// `NodeMix` and commands other than DRAW and RET are unsupported.
    /// Returns `None` when the model or selected stream is absent.
    pub fn model_draw_plan(
        &self,
        name: &[u8],
        pass: ModelDrawPass,
    ) -> Result<Option<ModelDrawPlan<'a>>, Error> {
        let Some(model) = self.mdl0_v11(name)? else {
            return Ok(None);
        };
        let pass_name = match pass {
            ModelDrawPass::Opaque => b"DrawOpa",
            ModelDrawPass::Translucent => b"DrawXlu",
        };
        let Some(mut stream) = self.model_definition_stream(model, pass_name)? else {
            return Ok(None);
        };
        let geometry = RigidModel::parse(model.bytes).map_err(Error::Geometry)?;
        let materials = self.model_records(model, 0x30, 0x40)?;
        let bones = self.model_records(model, 0x14, 0xd0)?;
        let mut draws = Vec::new();
        let mut meshes = Vec::new();
        meshes.resize_with(geometry.object_count(), || None);
        loop {
            match stream.first() {
                Some(1) => break,
                Some(4) => {}
                Some(&op) => return Err(Error::UnsupportedDrawCommand(op)),
                None => return Err(Error::Malformed),
            }
            let (packet, rest) = stream.split_first_chunk::<8>().ok_or(Error::Malformed)?;
            let material_id = half(packet, 1);
            let shape_id = half(packet, 3);
            let visibility_bone_id = half(packet, 5);
            let material = draw_index(&materials, material_id, "material")?;
            draw_index(&bones, visibility_bone_id, "visibility bone")?;
            let mesh =
                meshes
                    .get_mut(usize::from(shape_id))
                    .ok_or(Error::DrawIndexOutOfBounds {
                        field: "shape",
                        index: shape_id,
                    })?;
            if mesh.is_none() {
                *mesh = Some(ModelShape::decode(&geometry, usize::from(shape_id), bones.len())?);
            }
            draws.push(ModelDraw {
                material_id,
                material_name: material.name,
                shape_id,
                visibility_bone_id,
                priority: packet[7],
            });
            stream = rest;
        }
        Ok(Some(ModelDrawPlan { draws, meshes }))
    }

    /// Binds an exact raw-named VIS0 v4 clip to the exact raw-named MDL0 v11
    /// model in `models`. The archives may be shared or separate. Constant
    /// and bit-packed tracks bind by exact node name. Unmatched tracks are
    /// ignored after validation. Missing clips or models return `Ok(None)`.
    pub fn bind_mdl0_visibility(
        &self,
        animation_name: &[u8],
        models: &Archive<'_>,
        model_name: &[u8],
    ) -> Result<Option<ModelVisibility<'a>>, Error> {
        let Some(animation) = self
            .visibility
            .iter()
            .find(|member| member.name == animation_name)
        else {
            return Ok(None);
        };
        let Some(model) = models.mdl0_v11(model_name)? else {
            return Ok(None);
        };
        let nodes = models.model_records(model, 0x14, 0xd0)?;
        let node_ids: HashMap<_, _> = nodes
            .iter()
            .enumerate()
            .map(|(id, node)| (node.name, id))
            .collect();
        let bytes = animation.payload(b"VIS0")?;
        let version = word(bytes, 8);
        if version != 4 {
            return Err(Error::UnsupportedVisibilityVersion(version));
        }
        let header = bytes
            .first_chunk::<VIS0_V4_HEADER_BYTES>()
            .ok_or(Error::Malformed)?;
        let (frame_count, dir) = self.animation_dictionary(
            animation,
            bytes,
            header,
            0x24,
            Error::UnsupportedVisibility("VIS0 flags, user data or frame range"),
        )?;

        let track_bytes = usize::from(frame_count).div_ceil(32) * 4;
        let mut spans = Vec::with_capacity(dir.entries().len());
        let mut names = HashSet::new();
        let mut tracks = Vec::new();
        for entry in dir.entries() {
            let (name, at) = self.animation_track(animation, bytes, &dir, entry, &mut names)?;
            let record = bytes.get(at..).ok_or(Error::Malformed)?;
            let header = record.first_chunk::<8>().ok_or(Error::Malformed)?;
            let flags = word(header, 4);
            if flags & !3 != 0 {
                return Err(Error::UnsupportedVisibility("VIS0 track flags"));
            }
            let track = if flags & 2 != 0 {
                spans.push(at..at + 8);
                VisibilityTrack::Constant(flags & 1 != 0)
            } else {
                let bits = record.get(8..8 + track_bytes).ok_or(Error::Malformed)?;
                spans.push(at..at + 8 + track_bytes);
                VisibilityTrack::Frames(bits)
            };
            if let Some(&node) = node_ids.get(name) {
                tracks.push((node, track));
            }
        }
        spans.sort_unstable_by_key(|span| span.start);
        if spans.windows(2).any(|pair| pair[0].end > pair[1].start) {
            return Err(Error::OverlappingMembers);
        }
        Ok(Some(ModelVisibility {
            frame_count,
            node_count: nodes.len(),
            tracks,
        }))
    }

    /// Binds a CHR0 v5 clip to the exact raw-named MDL0 v11 model, which can be
    /// in a different archive. The supported tracks use conventional
    /// translation only, from inline constants or bounded FVS curves
    /// with power-of-two key intervals. Unmatched tracks are
    /// validated and ignored. The caller supplies timeline policy and timing.
    pub fn bind_mdl0_translation_animation(
        &self,
        animation_name: &[u8],
        models: &Archive<'_>,
        model_name: &[u8],
    ) -> Result<Option<Mdl0TranslationAnimation<'a>>, Error> {
        self.bind_mdl0_chr0(animation_name, models, model_name, true)
    }

    /// Binds CHR0 v5 transforms with standard or Maya scaling. Uniform and XYZ
    /// scale, XYZ Euler rotation in degrees, and translation support inline
    /// constants and bounded FVS32, FVS48 and FVS96 curves. Omitted channels of a
    /// bound node use identity values. The track supplies its own segment-scale
    /// compensation flag. Unbound nodes retain their authored pose and flag.
    /// The caller supplies the current frame.
    pub fn bind_mdl0_transform_animation(
        &self,
        animation_name: &[u8],
        models: &Archive<'_>,
        model_name: &[u8],
    ) -> Result<Option<Mdl0TransformAnimation<'a>>, Error> {
        self.bind_mdl0_chr0(animation_name, models, model_name, false)
    }

    fn bind_mdl0_chr0(
        &self,
        animation_name: &[u8],
        models: &Archive<'_>,
        model_name: &[u8],
        translation_only: bool,
    ) -> Result<Option<Mdl0TransformAnimation<'a>>, Error> {
        let Some(animation) = self
            .transform_animations
            .iter()
            .find(|member| member.name == animation_name)
        else {
            return Ok(None);
        };
        let Some(model) = models.mdl0_v11(model_name)? else {
            return Ok(None);
        };
        let Some(stream) = models.model_definition_stream(model, b"NodeTree")? else {
            return Ok(None);
        };
        let bones = models.model_records(model, 0x14, 0xd0)?;
        let node_ids: HashMap<_, _> = bones
            .iter()
            .enumerate()
            .map(|(id, bone)| (bone.name, id))
            .collect();
        let nodes = mdl0_node_tree(model, &bones, stream)?;
        let bytes = animation.payload(b"CHR0")?;
        let version = word(bytes, 8);
        if version != 5 {
            return Err(Error::UnsupportedTransformAnimationVersion(version));
        }
        let header = bytes
            .first_chunk::<CHR0_V5_HEADER_BYTES>()
            .ok_or(Error::Malformed)?;
        if !matches!(word(header, 0x28), SCALING_STANDARD | SCALING_MAYA) {
            return Err(Error::UnsupportedTransformAnimation("CHR0 scaling rule"));
        }
        let (frame_count, dir) = self.animation_dictionary(
            animation,
            bytes,
            header,
            0x24,
            Error::UnsupportedTransformAnimation("CHR0 flags, user data or frame range"),
        )?;
        let mut tracks = vec![None; bones.len()];
        let mut names = HashSet::new();
        let mut spans = Vec::new();
        let mut curves = Vec::new();
        for entry in dir.entries() {
            let (name, at) = self.animation_track(animation, bytes, &dir, entry, &mut names)?;
            let track = chr_track(bytes, at, translation_only, &mut spans, &mut curves)?;
            if let Some(&node) = node_ids.get(name) {
                tracks[node] = Some(track);
            }
        }
        spans.sort_unstable_by_key(|span| span.start);
        if spans.windows(2).any(|pair| pair[0].end > pair[1].start) {
            return Err(Error::OverlappingMembers);
        }
        for curve in curves {
            curve.validate(frame_count)?;
        }
        Ok(Some(Mdl0TransformAnimation {
            frame_count,
            nodes,
            tracks,
        }))
    }

    // VIS0, CHR0, CLR0 and SRT0 share the name and track directory fields.
    fn animation_dictionary(
        &self,
        animation: &Member<'a>,
        bytes: &'a [u8],
        header: &[u8],
        policy_at: usize,
        unsupported: Error,
    ) -> Result<(u16, Dictionary<'a>), Error> {
        if self.name_at(animation.start, word(header, 0x18))? != animation.name {
            return Err(Error::Malformed);
        }
        let frame_count = half(header, 0x20);
        if word(header, 0x14) != 0 || word(header, policy_at) > 1 || frame_count == 0 {
            return Err(unsupported);
        }
        let at = word(header, 0x10) as usize;
        let dir = Dictionary::parse(bytes, at).ok_or(Error::Malformed)?;
        if at < header.len()
            || !at.is_multiple_of(4)
            || !dir.has_sentinel()
            || dir.entries().len() != usize::from(half(header, 0x22))
        {
            return Err(Error::Malformed);
        }
        Ok((frame_count, dir))
    }

    fn animation_track(
        &self,
        animation: &Member<'a>,
        bytes: &[u8],
        dir: &Dictionary<'_>,
        entry: &[u8; 16],
        names: &mut HashSet<&'a [u8]>,
    ) -> Result<(&'a [u8], usize), Error> {
        let span = dir.span();
        let name = self.name_at(animation.start + span.start, word(entry, 8))?;
        if !names.insert(name) {
            return Err(Error::DuplicateName);
        }
        let at = relative(span.start, word(entry, 12))
            .filter(|&at| at >= span.end && at.is_multiple_of(4))
            .ok_or(Error::Malformed)?;
        let name_offset = bytes
            .get(at..)
            .and_then(|tail| tail.first_chunk::<4>())
            .ok_or(Error::Malformed)?;
        if self.name_at(animation.start + at, word(name_offset, 0))? != name {
            return Err(Error::Malformed);
        }
        Ok((name, at))
    }

    /// Evaluates a conventional MDL0 v11 `NodeTree` in model space, then
    /// applies the supplied model-root-to-view transform. The eligible tree
    /// has one root in matrix slot 0, one matrix per node, and an ordered
    /// CALC for each node. Standard and Maya scaling use authored finite
    /// scale, segment-scale compensation, translation, and bounded XYZ
    /// Euler rotation in degrees. Visibility comes from each node's flag.
    /// Select this pose for static draws with authored state. Animation,
    /// callbacks, billboards and instance overrides need caller poses.
    pub fn mdl0_static_pose(
        &self,
        name: &[u8],
        root_to_view: Matrix3x4,
    ) -> Result<Option<Mdl0StaticPose>, Error> {
        let Some(model) = self.mdl0_v11(name)? else {
            return Ok(None);
        };
        let Some(stream) = self.model_definition_stream(model, b"NodeTree")? else {
            return Ok(None);
        };
        let bones = self.model_records(model, 0x14, 0xd0)?;
        let nodes = mdl0_node_tree(model, &bones, stream)?;
        resolve_node_tree(&nodes, root_to_view, |_| None).map(Some)
    }

    fn mdl0_v11(&self, name: &[u8]) -> Result<Option<&Member<'a>>, Error> {
        let Some(member) = self.models.iter().find(|model| model.name == name) else {
            return Ok(None);
        };
        let version = word(member.bytes, 8);
        if version != 11 {
            return Err(Error::Geometry(host_mdl::Error::UnsupportedVersion(
                version,
            )));
        }
        let model_header = member
            .bytes
            .get(..MDL0_V11_NAME + 4)
            .ok_or(Error::Malformed)?;
        if self.name_at(member.start, word(model_header, MDL0_V11_NAME))? != member.name {
            return Err(Error::ModelNameMismatch);
        }
        Ok(Some(member))
    }

    /// Reads the complete conventional pixel display list of an exact
    /// raw-named MDL0 v11 material. The caller supplies the remaining state,
    /// including EFB format, depth-test location, culling and TEV.
    /// Missing models or materials return `Ok(None)`. Unsupported display
    /// lists, material extensions or suppression flags return an error.
    pub fn mdl0_pixel_state(
        &self,
        model_name: &[u8],
        material_name: &[u8],
    ) -> Result<Option<Mdl0PixelState>, Error> {
        let Some(material) = self.mdl0_material(model_name, material_name)? else {
            return Ok(None);
        };
        let display_list =
            material_state_display_list(&material, 1, "MDL0 pixel display list flags")?;
        let block = display_list.first_chunk::<0x20>().ok_or(Error::Malformed)?;
        Mdl0PixelState::parse(block).map(Some)
    }

    /// Reads the authored C0–C2 and K0–K3 register writes of an exact raw-named
    /// MDL0 v11 material. The combiner and remaining draw state are caller-owned.
    /// Missing models or materials return `Ok(None)`; unsupported commands,
    /// material extensions or suppression flags return an error.
    pub fn mdl0_tev_colors(
        &self,
        model_name: &[u8],
        material_name: &[u8],
    ) -> Result<Option<Mdl0TevColors>, Error> {
        let Some(material) = self.mdl0_material(model_name, material_name)? else {
            return Ok(None);
        };
        Mdl0TevColors::from_material(&material).map(Some)
    }

    /// Reads the exact raw-named MDL0 v11 material's authored TEV program.
    /// Supports one through sixteen direct stages, normalized coordinates paired by
    /// slot with one or two texture maps, and COLOR0 or zero raster inputs.
    /// COLOR1 is supported when the material declares two raster channels.
    /// Preserves arithmetic and compare combiners. Packed R8, GR16, and
    /// BGR24 alpha compares use the same stage's color A and B inputs. A8
    /// compares use its alpha A and B inputs.
    /// The caller supplies transforms, bindings and the rest of the material.
    /// Missing models or materials return `Ok(None)`.
    pub fn mdl0_tev_program(
        &self,
        model_name: &[u8],
        material_name: &[u8],
    ) -> Result<Option<Mdl0TevProgram>, Error> {
        let Some(model) = self.mdl0_v11(model_name)? else {
            return Ok(None);
        };
        let Some(material) = self.named_model_material(model, material_name)? else {
            return Ok(None);
        };
        let header = material.bytes;
        let maps = header[0x14];
        let stages = header[0x16];
        if !(1..=16).contains(&stages)
            || !matches!(maps, 1 | 2)
            || word(header, 0x2c) != u32::from(maps)
            || header[0x17] != 0
            || word(header, 0x34) != 0
            || word(header, 0x38) != 0
        {
            return Err(Error::UnsupportedMaterial(
                "MDL0 direct TEV stage or texture count",
            ));
        }
        let material_at = material.start - model.start;
        let slot = word(header, 0x28);
        let link = relative(material_at, slot)
            .filter(|_| slot != 0)
            .ok_or(Error::Malformed)?;
        let shader = self.material_shader(model, material_name, link)?;
        if link < material_at + material.bytes.len() && material_at < link + shader.len() {
            return Err(Error::OverlappingMembers);
        }
        Mdl0TevProgram::parse(shader, stages, maps, header[0x15])
            .map(Some)
            .ok_or(Error::UnsupportedMaterial("MDL0 direct TEV program"))
    }

    fn material_shader(
        &self,
        model: &Member<'a>,
        material_name: &[u8],
        link: usize,
    ) -> Result<&'a [u8; 0x200], Error> {
        let dir_at = word(model.bytes, 0x34) as usize;
        let dir = Dictionary::parse(model.bytes, dir_at).ok_or(Error::Malformed)?;
        if dir_at < MDL0_V11_HEADER_BYTES || !dir_at.is_multiple_of(4) || !dir.has_sentinel() {
            return Err(Error::Malformed);
        }
        let mut found = false;
        let mut names = HashSet::new();
        for entry in dir.entries() {
            let name = self.name_at(model.start + dir_at, word(entry, 8))?;
            if !names.insert(name) {
                return Err(Error::DuplicateName);
            }
            if name == material_name {
                if relative(dir_at, word(entry, 12)) != Some(link) {
                    return Err(Error::Malformed);
                }
                found = true;
            }
        }
        let shader = model
            .bytes
            .get(link..)
            .and_then(|tail| tail.first_chunk::<0x200>())
            .ok_or(Error::Malformed)?;
        if !found
            || link < dir.span().end
            || !(model.start + link).is_multiple_of(32)
            || word(shader, 0) != 0x200
            || relative(link, word(shader, 4)) != Some(0)
            || word(shader, 8) as usize >= dir.entries().len()
        {
            return Err(Error::Malformed);
        }
        Ok(shader)
    }

    /// Decodes an exact raw-named v11 material's TEXMAP0 and optional TEXMAP1
    /// into owned mip data. The result can outlive this archive. A missing
    /// model or material returns `None`; invalid resources fail before decoding.
    pub fn load_mdl0_samplers(
        &self,
        model_name: &[u8],
        material_name: &[u8],
    ) -> Result<Option<LoadedMdl0Samplers>, Error> {
        Ok(self
            .sampler_recipe(model_name, material_name)?
            .map(|SamplerRecipe(maps)| LoadedMdl0Samplers {
                maps: maps
                    .into_iter()
                    .map(|source| Mdl0SamplerData {
                        size: source.size,
                        sampler_key: source.sampler_key,
                        levels: texture::decode_host_levels(
                            source.size,
                            source.format,
                            source.level_count,
                            source.data,
                            (source.palette, source.palette_format),
                        ),
                    })
                    .collect(),
            }))
    }

    /// Registers an exact raw-named v11 material's TEXMAP0 and optional
    /// TEXMAP1 sampler in record order. This path accepts matching map and
    /// TLUT slots, including GX mip filters on sources with multiple levels.
    /// The caller supplies pose, combiner, raster and normalized coordinates
    /// with the map and coordinate sizes paired as in [MaterialSampler::bind].
    /// A missing model or material returns `Ok(None)`. Invalid sampler or
    /// texture references fail before allocating an upload.
    pub fn upload_mdl0_sampler(
        &self,
        model_name: &[u8],
        material_name: &[u8],
        gpu: &mut Gpu,
    ) -> Result<Option<MaterialSampler>, Error> {
        self.sampler_recipe(model_name, material_name)?
            .map(|recipe| recipe.upload(gpu, false))
            .transpose()
    }

    pub(crate) fn sampler_recipe(
        &self,
        model_name: &[u8],
        material_name: &[u8],
    ) -> Result<Option<SamplerRecipe<&'a [u8]>>, Error> {
        self.sampler_recipe_with_pattern(model_name, material_name, [None; 2])
    }

    pub(crate) fn pat0_sampler_recipe(
        &self,
        model_name: &[u8],
        material_name: &[u8],
        animations: &Archive<'_>,
        animation_name: &[u8],
        frame: f32,
    ) -> Result<Option<SamplerRecipe<&'a [u8]>>, Error> {
        let Some(pattern) = animations.sample_pat0(animation_name, material_name, frame, self)?
        else {
            return Ok(None);
        };
        self.sampler_recipe_with_pattern(model_name, material_name, pattern)
    }

    fn sampler_recipe_with_pattern(
        &self,
        model_name: &[u8],
        material_name: &[u8],
        pattern: pat0::PatternSample<'_>,
    ) -> Result<Option<SamplerRecipe<&'a [u8]>>, Error> {
        let Some(material) = self.mdl0_material(model_name, material_name)? else {
            return Ok(None);
        };
        let header = material.bytes;
        let count = word(header, 0x2c) as usize;
        if !matches!(count, 1 | 2) || word(header, 0x34) != 0 || word(header, 0x38) != 0 {
            return Err(Error::UnsupportedMaterial(
                "MDL0 sampler count or extension data",
            ));
        }
        if pattern[count..].iter().any(Option::is_some) {
            return Err(Error::UnsupportedTexturePattern(
                "PAT0 texture slot is absent from the material",
            ));
        }
        let display_list = material_display_list(&material)?;
        let (sampler_at, samplers) = material_sampler_records(&material, count, display_list)?;
        let maps = samplers
            .iter()
            .enumerate()
            .map(|(slot, sampler)| {
                let at = material.start + sampler_at + slot * MDL0_SAMPLER_BYTES;
                self.sampler_source(sampler, at, slot as u32, pattern[slot])
            })
            .collect::<Result<_, _>>()?;
        Ok(Some(SamplerRecipe(maps)))
    }

    fn mdl0_material(
        &self,
        model_name: &[u8],
        material_name: &[u8],
    ) -> Result<Option<Member<'a>>, Error> {
        let Some(model) = self.mdl0_v11(model_name)? else {
            return Ok(None);
        };
        self.named_model_material(model, material_name)
    }

    fn named_model_material(
        &self,
        model: &Member<'a>,
        material_name: &[u8],
    ) -> Result<Option<Member<'a>>, Error> {
        Ok(self
            .model_records(model, 0x30, 0x40)?
            .into_iter()
            .find(|material| material.name == material_name))
    }

    fn sampler_source(
        &self,
        sampler: &[u8; MDL0_SAMPLER_BYTES],
        sampler_base: usize,
        slot: u32,
        pattern: Option<pat0::PatternNames<'_>>,
    ) -> Result<SamplerSource<&'a [u8]>, Error> {
        let mode0 = material_mode0(sampler, slot)?;
        let tex_name = self.name_at(sampler_base, word(sampler, 0))?;
        let palette_offset = word(sampler, 4);
        // GX indexed textures may select a mip level, but cannot blend levels.
        if palette_offset != 0 && (mode0 >> 5) & 3 == 2 {
            return Err(Error::UnsupportedMaterial(
                "MDL0 indexed mip-level interpolation",
            ));
        }
        let palette_name = (palette_offset != 0)
            .then(|| self.name_at(sampler_base, palette_offset))
            .transpose()?;
        let mut image = self.sampler_image(tex_name, palette_name)?;
        let mipmapped = (mode0 >> 5) & 3 != 0;
        if mipmapped && image.level_count == 1 {
            return Err(Error::UnsupportedMaterial(
                "MDL0 mip filter without mip levels",
            ));
        }
        if let Some(pattern) = pattern {
            // A palette may replace an existing TLUT; other format
            // transitions require distinct texture-object state.
            if pattern.palette.is_some() && palette_name.is_none() {
                return Err(Error::UnsupportedTexturePattern(
                    "PAT0 palette on direct sampler",
                ));
            }
            image = self.sampler_image(
                pattern.texture.unwrap_or(tex_name),
                pattern.palette.or(palette_name),
            )?;
            if mipmapped && image.level_count == 1 {
                return Err(Error::UnsupportedTexturePattern(
                    "PAT0 mip filter without sampled mip levels",
                ));
            }
        }
        // PAT0 takes the LOD range from the selected image on a TEX0 swap.
        let sampler_key = if mipmapped {
            mode0 | (u32::from(image.level_count - 1) << 20)
        } else {
            mode0
        };
        Ok(SamplerSource {
            size: image.size,
            format: image.format,
            level_count: image.level_count,
            data: image.data,
            palette: image.palette.0,
            palette_format: image.palette.1,
            sampler_key,
        })
    }

    fn sampler_image(
        &self,
        texture: &[u8],
        palette: Option<&[u8]>,
    ) -> Result<TextureImage<'a>, Error> {
        if let Some(palette) = palette {
            self.indexed_image(texture, palette)
        } else {
            self.texture_image(texture, false)
        }?
        .ok_or(Error::MissingTexture)
    }

    /// Registers an exact raw-named TEX0 v1/v3 from `Textures(NW4R)`.
    /// Supports direct-color chains with consecutive block-padded levels,
    /// LOD bounds zero through the last supplied level, and no user data.
    /// The original source path is informational. The caller supplies sampler
    /// and material state and releases the texture after its last draw.
    /// Uploads appear in the next [Gpu::take_output].
    pub fn upload_tex0(
        &self,
        name: &[u8],
        gpu: &mut Gpu,
    ) -> Result<Option<texture::HostTexture>, Error> {
        let Some(image) = self.texture_image(name, false)? else {
            return Ok(None);
        };
        gpu.textures
            .register_host_levels(
                image.size,
                image.format,
                image.level_count,
                image.data,
                image.palette,
            )
            .map(Some)
            .ok_or(Error::TextureIdsExhausted)
    }

    /// Registers C4, C8, and C14X2 TEX0 v1/v3 mip chains with the caller's
    /// exact PLT0 v1/v3 name from `Palettes(NW4R)`. Each visible texel must
    /// address a declared IA8, RGB565, or RGB5A3 palette entry. PLT0 storage
    /// may be padded to a 32-byte block. Returns `Ok(None)` for a missing
    /// texture and [Error::MissingPalette] for a missing selected palette.
    /// Sampling and texture lifetime follow [Self::upload_tex0].
    pub fn upload_indexed_tex0(
        &self,
        texture_name: &[u8],
        palette_name: &[u8],
        gpu: &mut Gpu,
    ) -> Result<Option<texture::HostTexture>, Error> {
        let Some(image) = self.indexed_image(texture_name, palette_name)? else {
            return Ok(None);
        };
        gpu.textures
            .register_host_levels(
                image.size,
                image.format,
                image.level_count,
                image.data,
                image.palette,
            )
            .map(Some)
            .ok_or(Error::TextureIdsExhausted)
    }

    fn indexed_image(
        &self,
        texture_name: &[u8],
        palette_name: &[u8],
    ) -> Result<Option<TextureImage<'a>>, Error> {
        let Some(mut image) = self.texture_image(texture_name, true)? else {
            return Ok(None);
        };
        let palette = self.palette(palette_name, texture::palette_entries(image.format))?;
        if !texture::palette_chain_fits(
            image.format,
            image.size,
            image.level_count,
            image.data,
            palette.0.len() / 2,
        ) {
            return Err(Error::PaletteIndexOutOfBounds);
        }
        image.palette = palette;
        Ok(Some(image))
    }

    fn texture_image(&self, name: &[u8], indexed: bool) -> Result<Option<TextureImage<'a>>, Error> {
        let Some(member) = self.textures.iter().find(|member| member.name == name) else {
            return Ok(None);
        };
        let bytes = member.payload(b"TEX0")?;
        let version = word(bytes, 8);
        if !matches!(version, 1 | 3) {
            return Err(Error::UnsupportedTextureVersion(version));
        }
        // V1 and v3 use the same image fields. V3 assigns the first word after
        // the source path to user data, which this upload path excludes.
        let header = bytes.get(..TEX0_HEADER_BYTES).ok_or(Error::Malformed)?;
        if self.name_at(member.start, word(header, 0x14))? != member.name {
            return Err(Error::TextureNameMismatch);
        }
        let format = word(header, 0x20);
        let supported = if indexed {
            texture::is_paletted(format)
        } else {
            texture::is_direct(format)
        };
        if word(header, 0x18) != u32::from(indexed) || !supported {
            return Err(Error::UnsupportedTexture("TEX0 palette or format"));
        }
        if header[0x34..].iter().any(|&byte| byte != 0) {
            return Err(Error::UnsupportedTexture(
                "TEX0 user data or reserved fields",
            ));
        }
        let [width, height] = [half(header, 0x1c), half(header, 0x1e)];
        let offset = word(header, 0x10) as usize;
        if !(1..=1024).contains(&width)
            || !(1..=1024).contains(&height)
            || offset < TEX0_HEADER_BYTES
            || !offset.is_multiple_of(32)
        {
            return Err(Error::Malformed);
        }
        let level_count = word(header, 0x24);
        let max_levels = u16::BITS - width.max(height).leading_zeros();
        if !(1..=max_levels).contains(&level_count)
            || f32::from_bits(word(header, 0x28)) != 0.0
            || f32::from_bits(word(header, 0x2c)) != (level_count - 1) as f32
        {
            return Err(Error::UnsupportedTexture("TEX0 mip count or LOD"));
        }
        if format == texture::C14X2
            && level_count > 1
            && !(width.is_power_of_two() && height.is_power_of_two())
        {
            return Err(Error::UnsupportedTexture("TEX0 C14X2 mip dimensions"));
        }
        let level_count = level_count as u8;
        let data = bytes.get(offset..).ok_or(Error::Malformed)?;
        let encoded_bytes = texture::mip_dimensions([width, height], level_count)
            .map(|[w, h]| texture::level_size(format, w, h))
            .sum::<usize>();
        if data.len() != encoded_bytes {
            return Err(Error::Malformed);
        }
        Ok(Some(TextureImage {
            size: [width, height],
            format,
            level_count,
            data,
            palette: (&[], 0),
        }))
    }

    fn palette(&self, name: &[u8], max_entries: usize) -> Result<(&'a [u8], u32), Error> {
        let member = self
            .palettes
            .iter()
            .find(|member| member.name == name)
            .ok_or(Error::MissingPalette)?;
        let bytes = member.payload(b"PLT0")?;
        let version = word(bytes, 8);
        if !matches!(version, 1 | 3) {
            return Err(Error::UnsupportedPaletteVersion(version));
        }
        let header = bytes.get(..PLT0_HEADER_BYTES).ok_or(Error::Malformed)?;
        if self.name_at(member.start, word(header, 0x14))? != member.name {
            return Err(Error::PaletteNameMismatch);
        }
        if version == 3 && word(header, 0x24) != 0 {
            return Err(Error::UnsupportedPalette("PLT0 user data"));
        }
        let format = word(header, 0x18);
        if format > 2 {
            return Err(Error::UnsupportedPalette("PLT0 format"));
        }
        let count = usize::from(half(header, 0x1c));
        if !(1..=max_entries).contains(&count) {
            return Err(Error::UnsupportedPalette("PLT0 entry count"));
        }
        // The declared offset includes padding after the versioned fields.
        let offset = word(header, 0x10) as usize;
        if offset < PLT0_HEADER_BYTES || !offset.is_multiple_of(2) {
            return Err(Error::Malformed);
        }
        let palette = bytes.get(offset..).ok_or(Error::Malformed)?;
        let used_bytes = 2 * count;
        if palette.len() != used_bytes && palette.len() != used_bytes.next_multiple_of(32) {
            return Err(Error::Malformed);
        }
        Ok((&palette[..used_bytes], format))
    }

    fn name_at(&self, base: usize, delta: u32) -> Result<&'a [u8], Error> {
        let at = relative(base, delta).ok_or(Error::Malformed)?;
        pooled_name(self.bytes, at, self.pool_start).map(|(name, _)| name)
    }

    fn model_records(
        &self,
        model: &Member<'a>,
        slot: usize,
        min_size: usize,
    ) -> Result<Vec<Member<'a>>, Error> {
        let dir_at = word(model.bytes, slot) as usize;
        if dir_at == 0 {
            return Ok(Vec::new());
        }
        let directory = Dictionary::parse(model.bytes, dir_at).ok_or(Error::Malformed)?;
        if dir_at < MDL0_V11_HEADER_BYTES || !dir_at.is_multiple_of(4) || !directory.has_sentinel()
        {
            return Err(Error::Malformed);
        }
        let mut names = HashSet::new();
        let mut spans = Vec::with_capacity(directory.entries().len());
        let mut records = Vec::with_capacity(directory.entries().len());
        for (index, entry) in directory.entries().iter().enumerate() {
            let name = self.name_at(model.start + dir_at, word(entry, 8))?;
            if !names.insert(name) {
                return Err(Error::DuplicateName);
            }
            let at = relative(dir_at, word(entry, 12))
                .filter(|&at| at >= directory.span().end && at.is_multiple_of(4))
                .ok_or(Error::Malformed)?;
            let tail = model.bytes.get(at..).ok_or(Error::Malformed)?;
            let header = tail.first_chunk::<0x40>().ok_or(Error::Malformed)?;
            if relative(at, word(header, 4)) != Some(0) || word(header, 0xc) as usize != index {
                return Err(Error::Malformed);
            }
            let bytes = tail
                .get(..word(header, 0) as usize)
                .filter(|record| record.len() >= min_size)
                .ok_or(Error::Malformed)?;
            let start = model.start + at;
            if self.name_at(start, word(header, 8))? != name {
                return Err(Error::MaterialNameMismatch);
            }
            spans.push(at..at + bytes.len());
            records.push(Member { name, start, bytes });
        }
        spans.sort_unstable_by_key(|span| span.start);
        if spans.windows(2).any(|pair| pair[0].end > pair[1].start) {
            return Err(Error::OverlappingMembers);
        }
        Ok(records)
    }

    fn model_definition_stream(
        &self,
        model: &Member<'a>,
        selected: &[u8],
    ) -> Result<Option<&'a [u8]>, Error> {
        let bytes = model.bytes;
        if word(bytes, 0x10) == 0 {
            return Ok(None);
        }
        let matrices = bytes
            .get(MDL0_V11_HEADER_BYTES..)
            .and_then(|tail| tail.first_chunk::<4>())
            .ok_or(Error::Malformed)?;
        let floor = (word(matrices, 0) as usize)
            .checked_mul(4)
            .and_then(|size| size.checked_add(MDL0_V11_HEADER_BYTES + 4))
            .ok_or(Error::Malformed)?;
        let mut spans = Vec::new();
        let mut starts = vec![bytes.len()];
        let mut names = HashSet::new();
        let mut stream = None;
        // V11 directory offsets end at the palette table. User data has a
        // separate offset and can also follow the unlengthened bytecode.
        for slot in (0x10..0x44).step_by(4) {
            let at = word(bytes, slot) as usize;
            if at == 0 {
                continue;
            }
            let directory = Dictionary::parse(bytes, at).ok_or(Error::Malformed)?;
            if at < floor || !at.is_multiple_of(4) || !directory.has_sentinel() {
                return Err(Error::Malformed);
            }
            spans.push(directory.span());
            starts.push(at);
            for entry in directory.entries() {
                let target = relative(at, word(entry, 12))
                    .filter(|target| (floor..bytes.len()).contains(target))
                    .ok_or(Error::Malformed)?;
                starts.push(target);
                if slot != 0x10 {
                    continue;
                }
                let name = self.name_at(model.start + at, word(entry, 8))?;
                if !names.insert(name) {
                    return Err(Error::DuplicateName);
                }
                match name {
                    b"DrawOpa" | b"DrawXlu" | b"NodeTree" if name == selected => {
                        stream = Some(target)
                    }
                    b"DrawOpa" | b"DrawXlu" | b"NodeTree" => {}
                    b"NodeMix" => return Err(Error::UnsupportedDraw("NodeMix")),
                    _ => return Err(Error::UnsupportedDraw("MDL0 definition")),
                }
            }
        }
        let Some(begin) = stream else { return Ok(None) };
        let user_data = word(bytes, 0x44) as usize;
        if user_data != 0 {
            if !(floor..bytes.len()).contains(&user_data) {
                return Err(Error::Malformed);
            }
            starts.push(user_data);
        }
        spans.sort_unstable_by_key(|span| span.start);
        if spans.iter().any(|span| span.contains(&begin))
            || spans.windows(2).any(|pair| pair[0].end > pair[1].start)
            || starts.iter().filter(|&&at| at == begin).count() != 1
        {
            return Err(Error::OverlappingMembers);
        }
        let end = starts
            .into_iter()
            .filter(|&at| at > begin)
            .min()
            .ok_or(Error::Malformed)?;
        Ok(Some(&bytes[begin..end]))
    }
}

#[derive(Clone, Copy)]
struct StaticNodePose {
    transform: LocalTransform,
    visible: bool,
}

struct NodeCalc {
    node: usize,
    parent: Option<usize>,
    local: StaticNodePose,
}

fn mdl0_node_tree(
    model: &Member<'_>,
    bones: &[Member<'_>],
    mut stream: &[u8],
) -> Result<Vec<NodeCalc>, Error> {
    let matrices = host_mdl::matrix_table(model.bytes)
        .map_err(Error::Geometry)?
        .as_chunks::<4>()
        .0;
    if !matches!(word(model.bytes, 0x54), SCALING_STANDARD | SCALING_MAYA)
        || matrices.len() != bones.len()
        || bones.is_empty()
    {
        return Err(Error::UnsupportedDraw("MDL0 static NodeTree matrix layout"));
    }
    let mut visited = vec![false; bones.len()];
    let mut order = Vec::with_capacity(bones.len());
    for command in 0..bones.len() {
        let (packet, rest) = stream.split_first_chunk::<5>().ok_or(Error::Malformed)?;
        if packet[0] != 2 {
            return Err(Error::UnsupportedDrawCommand(packet[0]));
        }
        let node = usize::from(half(packet, 1));
        let parent_slot = usize::from(half(packet, 3));
        let bone = bones.get(node).ok_or(Error::Malformed)?;
        let target = word(bone.bytes, 0x10) as usize;
        if matrices
            .get(target)
            .map(|bytes| u32::from_be_bytes(*bytes) as usize)
            != Some(node)
            || visited[node]
        {
            return Err(Error::Malformed);
        }
        let parent_offset = word(bone.bytes, 0x5c);
        let parent = if command == 0 {
            if parent_offset != 0 || target != 0 || parent_slot != 0 {
                return Err(Error::UnsupportedDraw("MDL0 static NodeTree root"));
            }
            None
        } else {
            let parent_id = matrices
                .get(parent_slot)
                .map(|bytes| u32::from_be_bytes(*bytes) as usize)
                .ok_or(Error::Malformed)?;
            let expected_parent = bones.get(parent_id).ok_or(Error::Malformed)?;
            if parent_offset == 0
                || relative(bone.start, parent_offset) != Some(expected_parent.start)
                || !visited[parent_id]
            {
                return Err(Error::Malformed);
            }
            Some(parent_id)
        };
        order.push(NodeCalc {
            node,
            parent,
            local: read_static_node(bone.bytes)?,
        });
        visited[node] = true;
        stream = rest;
    }
    let Some((1, padding)) = stream.split_first() else {
        return Err(Error::Malformed);
    };
    if padding.iter().any(|&byte| byte != 0) {
        return Err(Error::Malformed);
    }
    Ok(order)
}

fn resolve_node_tree(
    nodes: &[NodeCalc],
    root_to_view: Matrix3x4,
    transform_at: impl Fn(usize) -> Option<LocalTransform>,
) -> Result<Mdl0NodePose, Error> {
    const IDENTITY: Matrix3x4 = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];
    // Each matrix includes inherited scale. Its own scale remains separate
    // until a child needs the parent basis or the matrix is used to draw.
    let mut evaluated = vec![(IDENTITY, [1.0; 3]); nodes.len()];
    let mut pose = Mdl0NodePose {
        visible_bones: vec![false; nodes.len()],
        model_to_view: vec![root_to_view; nodes.len()],
    };
    for node in nodes {
        let (parent, parent_scale) = node.parent.map_or((IDENTITY, [1.0; 3]), |id| evaluated[id]);
        let sampled = transform_at(node.node);
        let local = sampled.unwrap_or(node.local.transform);
        let offset = std::array::from_fn(|axis| parent_scale[axis] * local.translation[axis]);
        let mut matrix = if local.segment_scale_compensated {
            parent
        } else {
            scale_columns(parent, parent_scale)
        };
        if let Some(axes) = local.rotation {
            // Compensation retains the inherited basis. Only the parent's
            // deferred scale acts separately on the child's local offset.
            let translation = if local.segment_scale_compensated {
                offset
            } else {
                local.translation
            };
            let rotation_translation =
                chr_rotation_translation(axes, translation).map_err(|error| {
                    if sampled.is_some() {
                        error
                    } else {
                        Error::UnsupportedDraw("MDL0 NodeTree rotation angle range")
                    }
                })?;
            matrix = matrix.map(|row| {
                let mut result = std::array::from_fn(|axis| {
                    let column = rotation_translation.map(|component| component[axis]);
                    chr_product(row, column)
                });
                result[3] += row[3];
                result
            });
        } else {
            for (row, unscaled) in matrix.iter_mut().zip(parent) {
                row[3] = if local.segment_scale_compensated {
                    // The translate-only compensated path sums the X/Z and
                    // Y/translation lanes separately before summing the pair.
                    let xz = unscaled[2].mul_add(offset[2], unscaled[0] * offset[0]);
                    let yt = unscaled[1] * offset[1] + unscaled[3];
                    xz + yt
                } else {
                    chr_product(unscaled, offset) + unscaled[3]
                };
            }
        }
        let model_to_view = affine::compose(&root_to_view, &scale_columns(matrix, local.scale));
        if !model_to_view
            .iter()
            .flatten()
            .all(|value| value.is_finite())
        {
            return Err(Error::UnsupportedDraw(
                "MDL0 NodeTree accumulated transform",
            ));
        }
        evaluated[node.node] = (matrix, local.scale);
        pose.model_to_view[node.node] = model_to_view;
        pose.visible_bones[node.node] = node.local.visible;
    }
    Ok(pose)
}

#[derive(Clone, Copy)]
struct LocalTransform {
    scale: [f32; 3],
    rotation: Option<[f32; 3]>,
    translation: [f32; 3],
    segment_scale_compensated: bool,
}

fn scale_columns(mut matrix: Matrix3x4, scale: [f32; 3]) -> Matrix3x4 {
    for row in &mut matrix {
        for (column, scale) in row[..3].iter_mut().zip(scale) {
            *column *= scale;
        }
    }
    matrix
}

fn chr_product(row: [f32; 4], column: [f32; 3]) -> f32 {
    column[2].mul_add(row[2], column[1].mul_add(row[1], column[0] * row[0]))
}

fn chr_rotation_translation(
    [x, y, z]: [f32; 3],
    [tx, ty, tz]: [f32; 3],
) -> Result<Matrix3x4, Error> {
    let (sx, cx) = chr_sin_cos(x)?;
    let (sy, cy) = chr_sin_cos(y)?;
    let (sz, cz) = chr_sin_cos(z)?;
    // XYZ rotation of a column vector is Rz * Ry * Rx.
    Ok([
        [
            cz * cy,
            (cz * sx).mul_add(sy, -(sz * cx)),
            (cz * cx).mul_add(sy, sz * sx),
            tx,
        ],
        [
            sz * cy,
            (sz * sx).mul_add(sy, cz * cx),
            (sz * cx).mul_add(sy, -(cz * sx)),
            ty,
        ],
        [-sy, cy * sx, cy * cx, tz],
    ])
}

fn chr_sin_cos(degrees: f32) -> Result<(f32, f32), Error> {
    crate::nw4r_math::sin_cos_degrees(degrees).ok_or(Error::UnsupportedTransformAnimation(
        "CHR0 rotation angle range",
    ))
}

#[derive(Clone, Copy)]
struct ChrTrack<'a> {
    scale: [ChrAxis<'a>; 3],
    rotation: Option<[ChrAxis<'a>; 3]>,
    translation: [ChrAxis<'a>; 3],
    segment_scale_compensated: bool,
}

#[derive(Clone, Copy)]
enum ChrAxis<'a> {
    Constant(f32),
    Curve(ChrCurve<'a>),
}

impl ChrAxis<'_> {
    fn sample(self, frame: f32) -> f32 {
        match self {
            Self::Constant(value) => value,
            Self::Curve(curve) => curve.sample(frame),
        }
    }
}

#[derive(Clone, Copy)]
enum ChrKeyFormat {
    Fvs32,
    Fvs48,
    Fvs96,
}

impl ChrKeyFormat {
    fn width(self) -> usize {
        match self {
            Self::Fvs32 => 4,
            Self::Fvs48 => 6,
            Self::Fvs96 => 12,
        }
    }
}

#[derive(Clone, Copy)]
struct ChrCurve<'a> {
    format: ChrKeyFormat,
    bytes: &'a [u8],
    search_hint: f32,
    scale: f32,
    bias: f32,
}

impl<'a> ChrCurve<'a> {
    fn parse(bytes: &'a [u8], format: u32) -> Result<(Self, usize), Error> {
        let (format, header_size) = match format {
            1 => (ChrKeyFormat::Fvs32, 16),
            2 => (ChrKeyFormat::Fvs48, 16),
            3 => (ChrKeyFormat::Fvs96, 8),
            _ => return Err(Error::Malformed),
        };
        let header = bytes.get(..header_size).ok_or(Error::Malformed)?;
        let count = usize::from(half(header, 0));
        if count < 2 || half(header, 2) != 0 {
            return Err(Error::Malformed);
        }
        let end = header_size + count * format.width();
        let (scale, bias) = if header_size == 16 {
            (float(header, 8), float(header, 12))
        } else {
            (1.0, 0.0)
        };
        if !scale.is_finite() || !bias.is_finite() {
            return Err(Error::UnsupportedTransformAnimation(
                "CHR0 nonfinite value decode",
            ));
        }
        let curve = Self {
            format,
            bytes: bytes.get(header_size..end).ok_or(Error::Malformed)?,
            search_hint: float(header, 4),
            scale,
            bias,
        };
        Ok((curve, end))
    }

    fn len(self) -> usize {
        self.bytes.len() / self.format.width()
    }

    fn key(self, index: usize) -> [f32; 3] {
        let bytes = &self.bytes[index * self.format.width()..];
        match self.format {
            ChrKeyFormat::Fvs32 => {
                let packed = word(bytes, 0);
                let value = (packed >> 12) & 0xfff;
                let slope = ((packed << 20) as i32) >> 20;
                [
                    f32::from(bytes[0]),
                    self.scale.mul_add(value as f32, self.bias),
                    slope as f32 / 32.0,
                ]
            }
            ChrKeyFormat::Fvs48 => [
                fvs48_frame(bytes),
                self.scale.mul_add(f32::from(half(bytes, 2)), self.bias),
                f32::from(half(bytes, 4) as i16) / 256.0,
            ],
            ChrKeyFormat::Fvs96 => [float(bytes, 0), float(bytes, 4), float(bytes, 8)],
        }
    }

    fn sample(self, frame: f32) -> f32 {
        // A nonnegative packed key lies on the grid used to truncate the
        // guest search frame. Comparing the decoded times selects the same
        // bracket and keeps the full sample time for the Hermite evaluation.
        let right = match self.format {
            ChrKeyFormat::Fvs32 => self
                .bytes
                .as_chunks::<4>()
                .0
                .partition_point(|key| f32::from(key[0]) < frame),
            ChrKeyFormat::Fvs48 => self
                .bytes
                .as_chunks::<6>()
                .0
                .partition_point(|key| fvs48_frame(key) < frame),
            ChrKeyFormat::Fvs96 => self
                .bytes
                .as_chunks::<12>()
                .0
                .partition_point(|key| float(key, 0) < frame),
        };
        if right == self.len() {
            return self.key(right - 1)[1];
        }
        let [end, end_value, end_slope] = self.key(right);
        if right == 0 || frame == end {
            return end_value;
        }
        let [start, start_value, start_slope] = self.key(right - 1);
        let elapsed = frame - start;
        let inv_interval = (end - start).recip();
        let t = elapsed * inv_interval;
        let t_minus_one = elapsed.mul_add(inv_interval, -1.0);
        let slopes = t_minus_one.mul_add(start_slope, t * end_slope);
        let values = t * (t.mul_add(2.0, -3.0) * (start_value - end_value));
        (elapsed * t_minus_one).mul_add(slopes, t.mul_add(values, start_value))
    }

    fn validate(self, frame_count: u16) -> Result<(), Error> {
        let mut previous = None;
        for index in 0..self.len() {
            let [frame, value, slope] = self.key(index);
            let ticks = if matches!(self.format, ChrKeyFormat::Fvs48) {
                frame * 32.0
            } else {
                frame
            };
            if !(0.0..=f32::from(frame_count)).contains(&frame)
                || ticks.fract() != 0.0
                || !value.is_finite()
                || !slope.is_finite()
            {
                return Err(Error::UnsupportedTransformAnimation(
                    "CHR0 key time or value",
                ));
            }
            let ticks = ticks as u32;
            if let Some(last) = previous {
                if ticks <= last || !(ticks - last).is_power_of_two() {
                    return Err(Error::UnsupportedTransformAnimation("CHR0 key interval"));
                }
            }
            previous = Some(ticks);
        }
        let range = self.key(self.len() - 1)[0] - self.key(0)[0];
        if !self.search_hint.is_finite()
            || self.search_hint <= 0.0
            || self.search_hint > range.recip()
        {
            return Err(Error::UnsupportedTransformAnimation("CHR0 key search hint"));
        }
        Ok(())
    }
}

fn float(bytes: &[u8], at: usize) -> f32 {
    f32::from_bits(word(bytes, at))
}

fn fvs48_frame(key: &[u8]) -> f32 {
    f32::from(half(key, 0) as i16) / 32.0
}

fn chr_track<'a>(
    bytes: &'a [u8],
    at: usize,
    translation_only: bool,
    spans: &mut Vec<Range<usize>>,
    curves: &mut Vec<ChrCurve<'a>>,
) -> Result<ChrTrack<'a>, Error> {
    const ANIMATION_EXISTS: u32 = 1;
    const ROTATION_TRANSLATION_ZERO: u32 = 1 << 2;
    const SCALE_ONE: u32 = 1 << 3;
    const SCALE_UNIFORM: u32 = 1 << 4;
    const ROTATION_ZERO: u32 = 1 << 5;
    const TRANSLATION_ZERO: u32 = 1 << 6;
    const SSC_APPLY: u32 = 1 << 10;
    const SSC_PARENT: u32 = 1 << 11;
    const HAS_SCALE: u32 = 1 << 22;
    const HAS_ROTATION: u32 = 1 << 23;
    const HAS_TRANSLATION: u32 = 1 << 24;
    const ALLOWED: u32 = ANIMATION_EXISTS
        | ROTATION_TRANSLATION_ZERO
        | SCALE_ONE
        | SCALE_UNIFORM
        | ROTATION_ZERO
        | TRANSLATION_ZERO
        | SSC_APPLY
        | SSC_PARENT
        | (0x1ff << 13)
        | HAS_SCALE
        | HAS_ROTATION
        | HAS_TRANSLATION
        | (3 << 25)
        | (7 << 27)
        | (3 << 30);
    let record = bytes.get(at..).ok_or(Error::Malformed)?;
    let flags = word(record.first_chunk::<8>().ok_or(Error::Malformed)?, 4);
    let has_scale = flags & HAS_SCALE != 0;
    let has_rotation = flags & HAS_ROTATION != 0;
    let has_translation = flags & HAS_TRANSLATION != 0;
    let scale_format = (flags >> 25) & 3;
    let rotation_format = (flags >> 27) & 7;
    let translation_format = flags >> 30;
    if flags & ANIMATION_EXISTS == 0
        || flags & !ALLOWED != 0
        || (flags & ROTATION_TRANSLATION_ZERO != 0) != (!has_rotation && !has_translation)
        || has_rotation == (flags & ROTATION_ZERO != 0)
        || has_translation == (flags & TRANSLATION_ZERO != 0)
        || has_scale == (flags & SCALE_ONE != 0)
        || !(has_scale || has_rotation || has_translation)
        || (translation_only
            && (has_scale || has_rotation || flags & (SSC_APPLY | SSC_PARENT) != 0))
        || rotation_format > 3
        || (!has_scale && scale_format != 0)
        || (!has_rotation && rotation_format != 0)
        || (!has_translation && translation_format != 0)
    {
        return Err(Error::UnsupportedTransformAnimation(
            "CHR0 transform track flags",
        ));
    }
    let scale_words = match (has_scale, flags & SCALE_UNIFORM != 0) {
        (true, true) => 1,
        (true, false) => 3,
        (false, _) => 0,
    };
    let rotation_words = if has_rotation { 3 } else { 0 };
    let translation_words = if has_translation { 3 } else { 0 };
    let rotation_at = 8 + scale_words * 4;
    let translation_at = rotation_at + rotation_words * 4;
    let record = record
        .get(..translation_at + translation_words * 4)
        .ok_or(Error::Malformed)?;
    let record_end = at + record.len();
    spans.push(at..record_end);
    let mut track = ChrTrack {
        scale: [ChrAxis::Constant(1.0); 3],
        rotation: None,
        translation: [ChrAxis::Constant(0.0); 3],
        segment_scale_compensated: flags & SSC_APPLY != 0,
    };
    let mut rotation = [ChrAxis::Constant(0.0); 3];
    for (axes, start, format, const_bit) in [
        (&mut track.scale[..scale_words], 8, scale_format, 13),
        (
            &mut rotation[..rotation_words],
            rotation_at,
            rotation_format,
            16,
        ),
        (
            &mut track.translation[..translation_words],
            translation_at,
            translation_format,
            19,
        ),
    ] {
        for (axis, value) in axes.iter_mut().enumerate() {
            let field = word(record, start + axis * 4);
            *value = if format == 0 || flags & (1 << (const_bit + axis)) != 0 {
                let constant = f32::from_bits(field);
                if !constant.is_finite() {
                    return Err(Error::UnsupportedTransformAnimation(
                        "CHR0 nonfinite constant",
                    ));
                }
                ChrAxis::Constant(constant)
            } else {
                let start = relative(at, field)
                    .filter(|&start| start >= record_end && start.is_multiple_of(4))
                    .ok_or(Error::Malformed)?;
                let tail = bytes.get(start..).ok_or(Error::Malformed)?;
                let (curve, size) = ChrCurve::parse(tail, format)?;
                spans.push(start..start + size);
                curves.push(curve);
                ChrAxis::Curve(curve)
            };
        }
    }
    if scale_words == 1 {
        track.scale = [track.scale[0]; 3];
    }
    track.rotation = has_rotation.then_some(rotation);
    Ok(track)
}

fn read_static_node(bytes: &[u8]) -> Result<StaticNodePose, Error> {
    let vector = |start| {
        std::array::from_fn::<_, 3, _>(|axis| f32::from_bits(word(bytes, start + axis * 4)))
    };
    let flags = word(bytes, 0x14);
    let scale = vector(0x20);
    let rotation = vector(0x2c);
    let translation = vector(0x38);
    let rotation_zero = flags & 4 != 0;
    if flags & !0x37f != 0
        || word(bytes, 0x18) != 0
        || word(bytes, 0x6c) != 0
        || !rotation.iter().all(|value| value.is_finite())
        || ((rotation_zero || flags & 1 != 0) && rotation != [0.0; 3])
        || !scale.iter().all(|value| value.is_finite())
        || (flags & 9 != 0 && scale != [1.0; 3])
        || (flags & 0x10 != 0 && scale != [scale[0]; 3])
        || !translation.iter().all(|value| value.is_finite())
        || (flags & 3 != 0 && translation != [0.0; 3])
    {
        return Err(Error::UnsupportedDraw(
            "MDL0 static NodeTree node transform",
        ));
    }
    Ok(StaticNodePose {
        transform: LocalTransform {
            scale,
            rotation: (!rotation_zero).then_some(rotation),
            translation,
            segment_scale_compensated: flags & 0x20 != 0,
        },
        visible: flags & 0x100 != 0,
    })
}

fn draw_index<'a, T>(records: &'a [T], id: u16, field: &'static str) -> Result<&'a T, Error> {
    records
        .get(usize::from(id))
        .ok_or(Error::DrawIndexOutOfBounds { field, index: id })
}

fn material_display_list(material: &Member<'_>) -> Result<usize, Error> {
    let at = word(material.bytes, 0x3c) as usize;
    if at < MDL0_V11_MATERIAL_PREFIX
        || !at.is_multiple_of(4)
        || material
            .bytes
            .get(at..)
            .and_then(|tail| tail.first_chunk::<0x180>())
            .is_none()
    {
        return Err(Error::Malformed);
    }
    Ok(at)
}

fn material_state_display_list<'a>(
    material: &Member<'a>,
    suppressed: u32,
    invalid_flags: &'static str,
) -> Result<&'a [u8; 0x180], Error> {
    let header = material.bytes;
    let count = word(header, 0x2c) as usize;
    if word(header, 0x10) & suppressed != 0
        || word(header, 0x34) != 0
        || word(header, 0x38) != 0
        || count > 8
    {
        return Err(Error::UnsupportedMaterial(invalid_flags));
    }
    let display_list = material_display_list(material)?;
    if count == 0 {
        if word(header, 0x30) != 0 {
            return Err(Error::Malformed);
        }
    } else {
        material_sampler_records(material, count, display_list)?;
    }
    header[display_list..].first_chunk().ok_or(Error::Malformed)
}

fn material_sampler_records<'a>(
    material: &Member<'a>,
    count: usize,
    display_list: usize,
) -> Result<(usize, &'a [[u8; MDL0_SAMPLER_BYTES]]), Error> {
    // V11's reference table follows the fixed texture matrix and light data.
    let at = word(material.bytes, 0x30) as usize;
    let end = at
        .checked_add(count * MDL0_SAMPLER_BYTES)
        .ok_or(Error::Malformed)?;
    if at < MDL0_V11_MATERIAL_PREFIX || !at.is_multiple_of(4) || end > display_list {
        return Err(Error::Malformed);
    }
    Ok((at, material.bytes[at..end].as_chunks().0))
}

fn material_mode0(sampler: &[u8; MDL0_SAMPLER_BYTES], slot: u32) -> Result<u32, Error> {
    let wrap_s = word(sampler, 0x18);
    let wrap_t = word(sampler, 0x1c);
    let min = word(sampler, 0x20);
    let mag = word(sampler, 0x24);
    let min_filter =
        texture::gx_min_filter(min).ok_or(Error::UnsupportedMaterial("MDL0 sampler mode"))?;
    let bias = f32::from_bits(word(sampler, 0x28));
    let bias_steps = bias * 32.0;
    if sampler[0x8..0x10] != [0; 8]
        || word(sampler, 0x10) != slot
        || word(sampler, 0x14) != slot
        || wrap_s > 2
        || wrap_t > 2
        || mag > 1
        // BP MODE0 stores signed 2.5 fixed point. Vulkan core guarantees
        // sampler biases through magnitude 2.0.
        || !(-2.0..=2.0).contains(&bias)
        || bias_steps.fract() != 0.0
        || (bias != 0.0 && min_filter & 3 == 0)
        || word(sampler, 0x2c) != 0
        || sampler[0x30] != 0
        || sampler[0x31] > 1
        || half(sampler, 0x32) != 0
    {
        return Err(Error::UnsupportedMaterial("MDL0 sampler mode"));
    }
    Ok(wrap_s
        | (wrap_t << 2)
        | (mag << 4)
        | (min_filter << 5)
        | (u32::from(sampler[0x31] == 0) << 8)
        | (u32::from(bias_steps as i8 as u8) << 9))
}

/// Resource dictionary framing shared with the raw MDL0 reader. The first
/// entry is the tree sentinel. The caller bounds the dictionary's targets.
pub(crate) struct Dictionary<'a> {
    start: usize,
    bytes: &'a [u8],
}

impl<'a> Dictionary<'a> {
    pub(crate) fn parse(data: &'a [u8], start: usize) -> Option<Self> {
        let tail = data.get(start..)?;
        let header = tail.first_chunk::<8>()?;
        let size = word(header, 0) as usize;
        let count = word(header, 4) as usize;
        if count.checked_mul(16)?.checked_add(24)? != size {
            return None;
        }
        Some(Self {
            start,
            bytes: tail.get(..size)?,
        })
    }

    pub(crate) fn span(&self) -> Range<usize> {
        self.start..self.start + self.bytes.len()
    }

    pub(crate) fn entries(&self) -> &'a [[u8; 16]] {
        self.bytes[24..].as_chunks::<16>().0
    }

    fn has_sentinel(&self) -> bool {
        half(self.bytes, 8) == u16::MAX && self.bytes[16..24] == [0; 8]
    }

    fn resolve(
        &self,
        bytes: &'a [u8],
        entry: &[u8; 16],
        min_pool: usize,
    ) -> Result<(&'a [u8], usize, usize), Error> {
        let name_at = relative(self.start, word(entry, 8)).ok_or(Error::Malformed)?;
        let data_at = relative(self.start, word(entry, 12)).ok_or(Error::Malformed)?;
        let (name, prefix_at) = pooled_name(bytes, name_at, min_pool)?;
        Ok((name, data_at, prefix_at))
    }
}

// Dictionary offsets and the MDL0 backpointer are signed and relative to
// their respective record starts.
fn relative(base: usize, delta: u32) -> Option<usize> {
    base.checked_add_signed(delta as i32 as isize)
}

fn pooled_name(bytes: &[u8], at: usize, min: usize) -> Result<(&[u8], usize), Error> {
    let prefix_at = at
        .checked_sub(4)
        .filter(|&prefix| prefix >= min)
        .ok_or(Error::Malformed)?;
    let length = bytes
        .get(prefix_at..at)
        .map(|prefix| word(prefix, 0))
        .ok_or(Error::Malformed)? as usize;
    let end = at.checked_add(length).ok_or(Error::Malformed)?;
    let text = bytes.get(at..end).ok_or(Error::Malformed)?;
    if text.is_empty() || text.contains(&0) || bytes.get(end) != Some(&0) {
        return Err(Error::Malformed);
    }
    Ok((text, prefix_at))
}

fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes(bytes[at..at + 2].try_into().unwrap())
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: usize = 0xc0;
    const SECOND: usize = 0x140;
    const POOL: usize = 0x1a0;

    fn set(bytes: &mut [u8], at: usize, value: u32) {
        bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
    }

    fn dictionary(bytes: &mut [u8], at: usize, entries: &[(usize, usize)]) {
        set(bytes, at, (24 + 16 * entries.len()) as u32);
        set(bytes, at + 4, entries.len() as u32);
        set(bytes, at + 8, 0xffff_0000);
        set(bytes, at + 12, 0x0001_0000);
        for (index, &(name, target)) in entries.iter().enumerate() {
            let entry = at + 24 + 16 * index;
            set(bytes, entry + 8, (name - at) as u32);
            set(bytes, entry + 12, (target - at) as u32);
        }
    }

    fn member_archive() -> Vec<u8> {
        let mut bytes = vec![0; POOL];
        let mut name = |raw: &[u8]| {
            let at = bytes.len() + 4;
            bytes.extend((raw.len() as u32).to_be_bytes());
            bytes.extend(raw);
            bytes.push(0);
            bytes.resize(bytes.len().next_multiple_of(4), 0);
            at
        };
        let group = name(b"3DModels(NW4R)");
        let first = name(b"point");
        let second = name(b"point-\xfe");
        let other = name(b"Other");
        let opaque = name(b"opaque");
        bytes[..8].copy_from_slice(b"bres\xfe\xff\0\0");
        let size = bytes.len() as u32;
        set(&mut bytes, 8, size);
        set(&mut bytes, 12, 0x0010_0004);
        bytes[16..20].copy_from_slice(b"root");
        set(&mut bytes, 20, 0xa0);
        dictionary(&mut bytes, 0x18, &[(group, 0x50), (other, 0x88)]);
        dictionary(&mut bytes, 0x50, &[(first, FIRST), (second, SECOND)]);
        dictionary(&mut bytes, 0x88, &[(opaque, 0x120)]);
        for (at, name) in [(FIRST, first), (SECOND, second)] {
            bytes[at..at + 4].copy_from_slice(b"MDL0");
            set(&mut bytes, at + 4, 0x4c);
            set(&mut bytes, at + 8, 11);
            set(&mut bytes, at + 12, (-(at as i32)) as u32);
            set(&mut bytes, at + MDL0_V11_NAME, (name - at) as u32);
        }
        bytes
    }

    const TEX: usize = 0x80;
    const TEX_POOL: usize = 0xe0;

    fn texture_archive() -> Vec<u8> {
        let mut data = [0; 32];
        data[0] = 0x4f;
        direct_texture_archive([1, 1], texture::RGB5A3, 1, &data)
    }

    fn direct_texture_archive(
        [width, height]: [u16; 2],
        format: u32,
        count: u32,
        data: &[u8],
    ) -> Vec<u8> {
        let mut bytes = vec![0; TEX + 0x40];
        bytes.extend(data);
        let pool = bytes.len();
        bytes.extend(14u32.to_be_bytes());
        bytes.extend(b"Textures(NW4R)\0");
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        let name = bytes.len() + 4;
        bytes.extend(4u32.to_be_bytes());
        bytes.extend(b"ink-\0");
        bytes[..8].copy_from_slice(b"bres\xfe\xff\0\0");
        let length = bytes.len() as u32;
        set(&mut bytes, 8, length);
        set(&mut bytes, 12, 0x0010_0002);
        bytes[16..20].copy_from_slice(b"root");
        set(&mut bytes, 20, 0x58);
        dictionary(&mut bytes, 0x18, &[(pool + 4, 0x40)]);
        dictionary(&mut bytes, 0x40, &[(name, TEX)]);
        bytes[TEX..TEX + 4].copy_from_slice(b"TEX0");
        for (offset, value) in [
            (4, (pool - TEX) as u32),
            (8, 3),
            (12, (-(TEX as i32)) as u32),
            (0x10, 0x40),
            (0x14, (name - TEX) as u32),
            (0x1c, (u32::from(width) << 16) | u32::from(height)),
            (0x20, format),
            (0x24, count),
            (0x2c, ((count - 1) as f32).to_bits()),
        ] {
            set(&mut bytes, TEX + offset, value);
        }
        bytes
    }

    const INDEXED_TEX: usize = 0xa0;
    const PALETTE: usize = 0x100;

    fn indexed_archive(
        texture_format: u32,
        pixels: &[u8],
        version: u32,
        palette_format: u32,
        colors: &[u8; 4],
    ) -> Vec<u8> {
        let data_at = if version == 3 { 0x44 } else { 0x40 };
        let mut bytes = vec![0; PALETTE + data_at];
        bytes.extend(colors);
        if version == 1 {
            // Some producers pad PLT0 storage to complete 32-byte blocks.
            bytes.resize(PALETTE + data_at + 32, 0xff);
        }
        let palette_size = (bytes.len() - PALETTE) as u32;
        let mut name = |raw: &[u8]| {
            let at = bytes.len() + 4;
            bytes.extend((raw.len() as u32).to_be_bytes());
            bytes.extend(raw);
            bytes.push(0);
            bytes.resize(bytes.len().next_multiple_of(4), 0);
            at
        };
        let tex_group = name(b"Textures(NW4R)");
        let palette_group = name(b"Palettes(NW4R)");
        let tex_name = name(b"ink-\xfe");
        let palette_name = name(b"dye-\xff");

        bytes[..8].copy_from_slice(b"bres\xfe\xff\0\0");
        let size = bytes.len() as u32;
        set(&mut bytes, 8, size);
        set(&mut bytes, 12, 0x0010_0003);
        bytes[16..20].copy_from_slice(b"root");
        set(&mut bytes, 20, 0x90);
        dictionary(
            &mut bytes,
            0x18,
            &[(tex_group, 0x50), (palette_group, 0x78)],
        );
        dictionary(&mut bytes, 0x50, &[(tex_name, INDEXED_TEX)]);
        dictionary(&mut bytes, 0x78, &[(palette_name, PALETTE)]);

        bytes[INDEXED_TEX..INDEXED_TEX + 4].copy_from_slice(b"TEX0");
        for (at, value) in [
            (4, 0x60),
            (8, version),
            (12, (-(INDEXED_TEX as i32)) as u32),
            (0x10, 0x40),
            (0x14, (tex_name - INDEXED_TEX) as u32),
            (0x18, 1),
            (0x1c, 0x0002_0001),
            (0x20, texture_format),
            (0x24, 1),
        ] {
            set(&mut bytes, INDEXED_TEX + at, value);
        }
        bytes[INDEXED_TEX + 0x40..INDEXED_TEX + 0x60].fill(0xff);
        bytes[INDEXED_TEX + 0x40..INDEXED_TEX + 0x40 + pixels.len()].copy_from_slice(pixels);

        bytes[PALETTE..PALETTE + 4].copy_from_slice(b"PLT0");
        for (at, value) in [
            (4, palette_size),
            (8, version),
            (12, (-(PALETTE as i32)) as u32),
            (0x10, data_at as u32),
            (0x14, (palette_name - PALETTE) as u32),
            (0x18, palette_format),
            (0x1c, 0x0002_0000),
        ] {
            set(&mut bytes, PALETTE + at, value);
        }
        bytes
    }

    #[test]
    fn named_plt0_uploads_all_index_widths_and_palette_formats() {
        for (bytes, expected) in [
            (
                indexed_archive(texture::C4, &[0x10], 1, 0, &[0x40, 0x20, 0xc0, 0x80]),
                [0x80, 0x80, 0x80, 0xc0, 0x20, 0x20, 0x20, 0x40],
            ),
            (
                indexed_archive(texture::C8, &[1, 0], 3, 1, &[0xf8, 0, 0x07, 0xe0]),
                [0, 255, 0, 255, 255, 0, 0, 255],
            ),
            (
                indexed_archive(
                    texture::C14X2,
                    &[0xc0, 1, 0x80, 0],
                    3,
                    2,
                    &[0x80, 0x1f, 0x4f, 0],
                ),
                [255, 0, 0, 146, 0, 0, 255, 255],
            ),
        ] {
            let archive = Archive::parse(&bytes).unwrap();
            let mut gpu = Gpu::default();
            assert_eq!(
                archive.upload_tex0(b"ink-\xfe", &mut gpu).err(),
                Some(Error::UnsupportedTexture("TEX0 palette or format"))
            );
            let bound = archive
                .upload_indexed_tex0(b"ink-\xfe", b"dye-\xff", &mut gpu)
                .unwrap()
                .unwrap();
            let output = gpu.take_output();
            let [upload] = output.new_textures.as_slice() else {
                panic!("expected one indexed TEX0 upload");
            };
            assert_eq!(upload.levels, [expected.to_vec()]);
            assert_eq!(bound.binding().id, upload.id);
            bound.release(&mut gpu);
            assert_eq!(gpu.take_output().evicted, [upload.id]);
        }
    }

    #[test]
    fn bad_plt0_or_indices_preserve_pending_uploads_and_ids() {
        let valid = indexed_archive(texture::C4, &[0x10], 3, 2, &[0x80, 0x1f, 0x4f, 0]);
        let archive = Archive::parse(&valid).unwrap();
        let mut gpu = Gpu::default();
        let registered = archive
            .upload_indexed_tex0(b"ink-\xfe", b"dye-\xff", &mut gpu)
            .unwrap()
            .unwrap();
        let pending_id = registered.binding().id;
        assert_eq!(
            archive
                .upload_indexed_tex0(b"ink-\xfe", b"dye-\xef\xbf\xbd", &mut gpu)
                .err(),
            Some(Error::MissingPalette)
        );
        let texture_name = INDEXED_TEX + word(&valid, INDEXED_TEX + 0x14) as usize;
        for (at, value, error) in [
            (PALETTE, 0, Error::Malformed),
            (PALETTE + 4, 0x46, Error::Malformed),
            (PALETTE + 8, 2, Error::UnsupportedPaletteVersion(2)),
            (PALETTE + 12, 0, Error::Malformed),
            (PALETTE + 0x10, 0x3c, Error::Malformed),
            (PALETTE + 0x10, 0x45, Error::Malformed),
            (
                PALETTE + 0x14,
                (texture_name - PALETTE) as u32,
                Error::PaletteNameMismatch,
            ),
            (PALETTE + 0x18, 3, Error::UnsupportedPalette("PLT0 format")),
            (
                PALETTE + 0x1c,
                0,
                Error::UnsupportedPalette("PLT0 entry count"),
            ),
            (
                PALETTE + 0x1c,
                17 << 16,
                Error::UnsupportedPalette("PLT0 entry count"),
            ),
            (
                PALETTE + 0x24,
                1,
                Error::UnsupportedPalette("PLT0 user data"),
            ),
            (
                INDEXED_TEX + 0x40,
                0x20ff_ffff,
                Error::PaletteIndexOutOfBounds,
            ),
        ] {
            let mut bytes = valid.clone();
            set(&mut bytes, at, value);
            let archive = Archive::parse(&bytes).unwrap();
            assert_eq!(
                archive
                    .upload_indexed_tex0(b"ink-\xfe", b"dye-\xff", &mut gpu)
                    .err(),
                Some(error),
                "field {at:#x}"
            );
        }
        let mut padded = indexed_archive(texture::C4, &[0x20], 1, 2, &[0x80, 0x1f, 0x4f, 0]);
        for (size, error) in [
            (0x60, Error::PaletteIndexOutOfBounds),
            (0x46, Error::Malformed),
        ] {
            set(&mut padded, PALETTE + 4, size);
            assert_eq!(
                Archive::parse(&padded)
                    .unwrap()
                    .upload_indexed_tex0(b"ink-\xfe", b"dye-\xff", &mut gpu)
                    .err(),
                Some(error)
            );
        }
        let output = gpu.take_output();
        assert_eq!(output.new_textures.len(), 1);
        assert_eq!(output.new_textures[0].id, pending_id);
        assert!(output.evicted.is_empty());
        assert_eq!(gpu.textures.alloc_id(), pending_id + 1);
        registered.release(&mut gpu);
        assert_eq!(gpu.take_output().evicted, [pending_id]);
    }

    #[test]
    fn tex0_base_levels_upload_and_release() {
        for version in [1, 3] {
            let mut bytes = texture_archive();
            set(&mut bytes, TEX + 8, version);
            let archive = Archive::parse(&bytes).unwrap();
            let mut gpu = Gpu::default();
            assert!(archive.upload_tex0(b"ink", &mut gpu).unwrap().is_none());
            assert!(archive
                .upload_indexed_tex0(b"ink", b"dye", &mut gpu)
                .unwrap()
                .is_none());
            assert_eq!(
                archive.upload_indexed_tex0(b"ink-", b"dye", &mut gpu).err(),
                Some(Error::UnsupportedTexture("TEX0 palette or format"))
            );
            let registered = archive.upload_tex0(b"ink-", &mut gpu).unwrap().unwrap();
            let binding = registered.binding();
            assert_eq!((binding.id, binding.width, binding.height), (1, 1, 1));
            let output = gpu.take_output();
            let [level] = output.new_textures.as_slice() else {
                panic!("expected one TEX0 upload");
            };
            assert_eq!(level.id, binding.id);
            assert_eq!(level.levels, [vec![255, 0, 0, 146]]);
            registered.release(&mut gpu);
            assert_eq!(gpu.take_output().evicted, [binding.id]);
        }
    }

    #[test]
    fn tex0_mips_keep_odd_dimensions_and_validate_every_padded_level() {
        // I8 tiles are 8x4. The authored chain is 11x5, 5x2, 2x1, 1x1.
        let data = [vec![17; 128], vec![37; 32], vec![83; 32], vec![150; 32]].concat();
        let bytes = direct_texture_archive([11, 5], texture::I8, 4, &data);
        for (offset, value, error) in [
            (4, 0x40 + data.len() as u32 - 1, Error::Malformed),
            (0x24, 0, Error::UnsupportedTexture("TEX0 mip count or LOD")),
            (0x24, 5, Error::UnsupportedTexture("TEX0 mip count or LOD")),
            (
                0x28,
                1.0f32.to_bits(),
                Error::UnsupportedTexture("TEX0 mip count or LOD"),
            ),
            (
                0x2c,
                2.5f32.to_bits(),
                Error::UnsupportedTexture("TEX0 mip count or LOD"),
            ),
            (
                0x2c,
                f32::NAN.to_bits(),
                Error::UnsupportedTexture("TEX0 mip count or LOD"),
            ),
        ] {
            let mut invalid = bytes.clone();
            set(&mut invalid, TEX + offset, value);
            let mut gpu = Gpu::default();
            assert_eq!(
                Archive::parse(&invalid)
                    .unwrap()
                    .upload_tex0(b"ink-", &mut gpu)
                    .err(),
                Some(error)
            );
            assert!(gpu.take_output().new_textures.is_empty());
            assert_eq!(gpu.textures.alloc_id(), 1);
        }
        for version in [1, 3] {
            let mut valid = bytes.clone();
            set(&mut valid, TEX + 8, version);
            let mut gpu = Gpu::default();
            let texture = Archive::parse(&valid)
                .unwrap()
                .upload_tex0(b"ink-", &mut gpu)
                .unwrap()
                .unwrap();
            assert_eq!(texture.binding().id, 1);
            let uploaded = gpu.take_output();
            let [image] = uploaded.new_textures.as_slice() else {
                panic!("expected one TEX0 upload");
            };
            assert_eq!((image.width, image.height), (11, 5));
            assert_eq!(
                image.levels,
                [
                    vec![17; 11 * 5 * 4],
                    vec![37; 5 * 2 * 4],
                    vec![83; 2 * 4],
                    vec![150; 4]
                ]
            );
            texture.release(&mut gpu);
            assert_eq!(gpu.take_output().evicted, [1]);
        }
    }

    #[test]
    fn unsupported_or_invalid_tex0_leaves_gpu_untouched() {
        let valid = texture_archive();
        let mut gpu = Gpu::default();
        for (at, value, error) in [
            (4, 0x58, Error::Malformed),
            (4, 0x61, Error::OverlappingMembers),
            (8, 2, Error::UnsupportedTextureVersion(2)),
            (12, 0, Error::Malformed),
            (0x10, 0x20, Error::Malformed),
            (0x10, 0x41, Error::Malformed),
            (
                0x14,
                (TEX_POOL + 4 - TEX) as u32,
                Error::TextureNameMismatch,
            ),
            (0x18, 1, Error::UnsupportedTexture("TEX0 palette or format")),
            (0x1c, 0x0001_0401, Error::Malformed),
            (
                0x20,
                texture::C4,
                Error::UnsupportedTexture("TEX0 palette or format"),
            ),
            (0x24, 2, Error::UnsupportedTexture("TEX0 mip count or LOD")),
            (
                0x2c,
                1.0f32.to_bits(),
                Error::UnsupportedTexture("TEX0 mip count or LOD"),
            ),
            (
                0x34,
                0x40,
                Error::UnsupportedTexture("TEX0 user data or reserved fields"),
            ),
        ] {
            let mut bytes = valid.clone();
            set(&mut bytes, TEX + at, value);
            let archive = Archive::parse(&bytes).unwrap();
            assert_eq!(
                archive.upload_tex0(b"ink-", &mut gpu).err(),
                Some(error),
                "field {at:#x}"
            );
        }
        let out = gpu.take_output();
        assert!(out.new_textures.is_empty() && out.evicted.is_empty());
        assert_eq!(gpu.textures.alloc_id(), 1);
    }

    #[test]
    fn validates_container_and_member_ranges() {
        let valid = member_archive();
        let archive = Archive::parse(&valid).unwrap();
        assert!(archive.rigid_model(b"Point").unwrap().is_none());
        assert!(archive
            .rigid_model(b"point-\xef\xbf\xbd")
            .unwrap()
            .is_none());
        assert_eq!(
            archive.rigid_model(b"point-\xfe").err(),
            Some(Error::Geometry(host_mdl::Error::Malformed)) // Geometry is absent.
        );
        for (at, value, error) in [
            (4, 0xfeff_0001, Error::UnsupportedContainerVersion(1)),
            (8, u32::MAX, Error::Malformed),
            (12, 0x0010_0003, Error::Malformed),
            (20, 16, Error::Malformed),
            (0x50, 55, Error::Malformed),
            (POOL, u32::MAX, Error::Malformed),
            (FIRST + 4, 0x61, Error::OverlappingMembers), // crosses opaque member
            (FIRST + 12, 0, Error::Malformed),
            (SECOND + 4, 0x61, Error::OverlappingMembers), // crosses string pool
        ] {
            let mut bytes = valid.clone();
            set(&mut bytes, at, value);
            assert_eq!(Archive::parse(&bytes).err(), Some(error), "field {at:#x}");
        }
    }

    #[test]
    fn rejects_name_and_member_ambiguity() {
        let valid = member_archive();
        let name_offset = word(&valid, 0x70);
        let target = word(&valid, 0x74);
        let mut bytes = valid.clone();
        set(&mut bytes, 0x80, name_offset);
        assert_eq!(Archive::parse(&bytes).err(), Some(Error::DuplicateName));
        let mut bytes = valid.clone();
        set(&mut bytes, 0x84, target);
        assert_eq!(
            Archive::parse(&bytes).err(),
            Some(Error::OverlappingMembers)
        );
        let mut bytes = valid.clone();
        set(
            &mut bytes,
            SECOND + MDL0_V11_NAME,
            (0x50 + name_offset as usize - SECOND) as u32,
        );
        let archive = Archive::parse(&bytes).unwrap();
        assert_eq!(
            archive.rigid_model(b"point-\xfe").err(),
            Some(Error::ModelNameMismatch)
        );
        let mut bytes = valid;
        set(&mut bytes, SECOND + 8, 10);
        let archive = Archive::parse(&bytes).unwrap();
        assert_eq!(
            archive.rigid_model(b"point-\xfe").err(),
            Some(Error::Geometry(host_mdl::Error::UnsupportedVersion(10)))
        );
    }

    #[test]
    fn material_sampler_encodes_distinct_min_and_mag_filters() {
        let mut reference = [0; 0x34];
        set(&mut reference, 0x18, 2);
        set(&mut reference, 0x1c, 1);
        set(&mut reference, 0x20, 1);
        assert_eq!(material_mode0(&reference, 0), Ok(0x186));

        set(&mut reference, 0x20, 0);
        set(&mut reference, 0x24, 1);
        reference[0x31] = 1;
        assert_eq!(material_mode0(&reference, 0), Ok(0x16));

        set(&mut reference, 0x28, 0x7fc0_0000);
        assert_eq!(
            material_mode0(&reference, 0),
            Err(Error::UnsupportedMaterial("MDL0 sampler mode"))
        );
        set(&mut reference, 0x28, 0);
        for (filter, hw_filter) in [(2, 1), (3, 5), (4, 2), (5, 6)] {
            set(&mut reference, 0x20, filter);
            assert_eq!(material_mode0(&reference, 0), Ok(0x16 | (hw_filter << 5)));
        }
        set(&mut reference, 0x20, 2);
        for (bias, bits) in [
            (-2.0f32, 0x18000),
            (-0.03125, 0x1fe00),
            (0.03125, 0x200),
            (2.0, 0x8000),
        ] {
            set(&mut reference, 0x28, bias.to_bits());
            assert_eq!(material_mode0(&reference, 0), Ok(0x36 | bits));
        }
        set(&mut reference, 0x20, 1);
        assert_eq!(
            material_mode0(&reference, 0),
            Err(Error::UnsupportedMaterial("MDL0 sampler mode"))
        );
    }

    const STATIC_MODEL_NAME: &[u8] = b"shape-\xfe";
    const STATIC_MATERIAL_NAME: &[u8] = b"trim-\xff";
    const STATIC_INDEXED: usize = 0x8a0;

    fn static_sampler_archive() -> Vec<u8> {
        const MODEL: usize = 0x100;
        const MATERIAL_DIR: usize = MODEL + 0xa0;
        const MATERIAL: usize = MODEL + 0xd0;
        const DIRECT: usize = 0x800;
        const DECOY: usize = 0x940;
        const PALETTE: usize = 0x9a0;
        let mut bytes = vec![0; 0xa00];
        let mut name = |raw: &[u8]| {
            let at = bytes.len() + 4;
            bytes.extend((raw.len() as u32).to_be_bytes());
            bytes.extend(raw);
            bytes.push(0);
            bytes.resize(bytes.len().next_multiple_of(4), 0);
            at
        };
        let groups = [
            name(MODEL_FOLDER),
            name(TEXTURE_FOLDER),
            name(PALETTE_FOLDER),
        ];
        let model_name = name(STATIC_MODEL_NAME);
        let material_name = name(STATIC_MATERIAL_NAME);
        let direct_name = name(b"plain");
        let indexed_name = name(b"indexed");
        let decoy_name = name(b"dye-\xfe");
        let palette_name = name(b"dye-\xff");
        let length = bytes.len() as u32;
        bytes[..8].copy_from_slice(b"bres\xfe\xff\0\0");
        set(&mut bytes, 8, length);
        set(&mut bytes, 12, 0x0010_0006);
        bytes[16..20].copy_from_slice(b"root");
        set(&mut bytes, 20, 0xe8);
        dictionary(
            &mut bytes,
            0x18,
            &[(groups[0], 0x60), (groups[1], 0x88), (groups[2], 0xc0)],
        );
        dictionary(&mut bytes, 0x60, &[(model_name, MODEL)]);
        dictionary(
            &mut bytes,
            0x88,
            &[(direct_name, DIRECT), (indexed_name, STATIC_INDEXED)],
        );
        dictionary(
            &mut bytes,
            0xc0,
            &[(decoy_name, DECOY), (palette_name, PALETTE)],
        );
        dictionary(&mut bytes, MATERIAL_DIR, &[(material_name, MATERIAL)]);

        for (start, tag, size) in [
            (MODEL, b"MDL0", 0x6d0),
            (DIRECT, b"TEX0", 0xa0),
            (STATIC_INDEXED, b"TEX0", 0xa0),
            (DECOY, b"PLT0", 0x60),
            (PALETTE, b"PLT0", 0x60),
        ] {
            bytes[start..start + 4].copy_from_slice(tag);
            set(&mut bytes, start + 4, size);
            set(&mut bytes, start + 12, (-(start as i32)) as u32);
        }
        set(&mut bytes, MODEL + 8, 11);
        set(&mut bytes, MODEL + 0x48, (model_name - MODEL) as u32);
        set(&mut bytes, MODEL + 0x30, (MATERIAL_DIR - MODEL) as u32);
        for (offset, value) in [
            (0, 0x600),
            (4, (-(MATERIAL as i32 - MODEL as i32)) as u32),
            (8, (material_name - MATERIAL) as u32),
            (0x2c, 2),
            (0x30, 0x418),
            (0x3c, 0x480),
        ] {
            set(&mut bytes, MATERIAL + offset, value);
        }
        for (slot, (image, palette, wrap, min, mag, bias, edge)) in [
            (direct_name, 0, [2, 1], 3, 1, 0.5f32, 0),
            (indexed_name, palette_name, [1, 2], 2, 0, -0.25, 1),
        ]
        .into_iter()
        .enumerate()
        {
            let at = MATERIAL + 0x418 + slot * 0x34;
            set(&mut bytes, at, (image - at) as u32);
            if palette != 0 {
                set(&mut bytes, at + 4, (palette - at) as u32);
            }
            for (offset, value) in [
                (0x10, slot as u32),
                (0x14, slot as u32),
                (0x18, wrap[0]),
                (0x1c, wrap[1]),
                (0x20, min),
                (0x24, mag),
                (0x28, bias.to_bits()),
            ] {
                set(&mut bytes, at + offset, value);
            }
            bytes[at + 0x31] = edge;
        }
        for (at, image, indexed, size, format, count) in [
            (DIRECT, direct_name, 0, 0x0008_0004, texture::RGB565, 2),
            (STATIC_INDEXED, indexed_name, 1, 0x0008_0008, texture::C4, 3),
        ] {
            for (offset, value) in [
                (8, 3),
                (0x10, 0x40),
                (0x14, (image - at) as u32),
                (0x18, indexed),
                (0x1c, size),
                (0x20, format),
                (0x24, count),
                (0x2c, ((count - 1) as f32).to_bits()),
            ] {
                set(&mut bytes, at + offset, value);
            }
        }
        for (at, palette, color) in [
            (DECOY, decoy_name, [0x07, 0xe0, 0xf8, 0]),
            (PALETTE, palette_name, [0, 0x1f, 0xff, 0xe0]),
        ] {
            for (offset, value) in [
                (8, 1),
                (0x10, 0x40),
                (0x14, (palette - at) as u32),
                (0x18, 1),
                (0x1c, 0x0002_0000),
            ] {
                set(&mut bytes, at + offset, value);
            }
            bytes[at + 0x40..at + 0x44].copy_from_slice(&color);
        }
        bytes[DIRECT + 0x40..DIRECT + 0x80].copy_from_slice(&[0xf8, 0].repeat(32));
        bytes[DIRECT + 0x80..DIRECT + 0xa0].copy_from_slice(&[0x07, 0xe0].repeat(16));
        bytes[STATIC_INDEXED + 0x60..STATIC_INDEXED + 0x80].fill(0x11);
        bytes[STATIC_INDEXED + 0x80..STATIC_INDEXED + 0xa0].fill(0x01);
        bytes
    }

    #[test]
    fn static_sampler_data_uploads_mips_after_archive_drop() {
        let mut reference_gpu = Gpu::default();
        let (loaded, reference_sampler) = {
            let bytes = static_sampler_archive();
            let archive = Archive::parse(&bytes).unwrap();
            assert!(archive
                .load_mdl0_samplers(STATIC_MODEL_NAME, b"trim")
                .unwrap()
                .is_none());
            let reference = archive
                .upload_mdl0_sampler(STATIC_MODEL_NAME, STATIC_MATERIAL_NAME, &mut reference_gpu)
                .unwrap()
                .unwrap();
            let native = archive
                .load_mdl0_samplers(STATIC_MODEL_NAME, STATIC_MATERIAL_NAME)
                .unwrap()
                .unwrap();
            (native, reference)
        };
        let [direct, indexed] = loaded.maps() else {
            panic!("expected both authored maps");
        };
        assert_eq!([direct.size(), indexed.size()], [[8, 4], [8, 8]]);
        assert_eq!(
            [direct.sampler_key(), indexed.sampler_key()],
            [0x10_21b6, 0x21_f029]
        );
        let red = [255, 0, 0, 255];
        let green = [0, 255, 0, 255];
        let blue = [0, 0, 255, 255];
        let yellow = [255, 255, 0, 255];
        assert_eq!(direct.levels(), [red.repeat(32), green.repeat(8)]);
        assert_eq!(
            indexed.levels(),
            [
                blue.repeat(64),
                yellow.repeat(16),
                [blue, yellow].as_flattened().repeat(2)
            ]
        );

        let mut gpu = Gpu::default();
        let mut bad = static_sampler_archive();
        bad[STATIC_INDEXED + 0x80] = 0x20; // Entry 2 is visible only in the final mip.
        let archive = Archive::parse(&bad).unwrap();
        assert_eq!(
            archive
                .load_mdl0_samplers(STATIC_MODEL_NAME, STATIC_MATERIAL_NAME)
                .err(),
            Some(Error::PaletteIndexOutOfBounds)
        );
        assert_eq!(
            archive
                .upload_mdl0_sampler(STATIC_MODEL_NAME, STATIC_MATERIAL_NAME, &mut gpu)
                .err(),
            Some(Error::PaletteIndexOutOfBounds)
        );
        assert!(gpu.take_output().new_textures.is_empty());

        let sampler = loaded.upload(&mut gpu).unwrap();
        let mut shading = Shading([0; crate::SHADING_WORDS]);
        let mut expected_shading = shading;
        sampler.bind(&mut shading);
        reference_sampler.bind(&mut expected_shading);
        assert_eq!(shading.0, expected_shading.0);
        assert_eq!(shading.0[sh::TEX..sh::TEX + 2], [1, 2]);
        assert_eq!(shading.0[sh::SU_SIZE..sh::SU_SIZE + 2], [0x40008, 0x80008]);
        let expected = reference_gpu.take_output();
        let actual = gpu.take_output();
        assert_eq!(actual.new_textures.len(), 2);
        for (actual, expected) in actual.new_textures.iter().zip(&expected.new_textures) {
            assert_eq!(
                (actual.id, actual.width, actual.height),
                (expected.id, expected.width, expected.height)
            );
            assert_eq!(actual.levels, expected.levels);
            assert!(actual.replacement.is_none());
        }
        sampler.release(&mut gpu);
        assert_eq!(gpu.take_output().evicted, [1, 2]);
    }


}
