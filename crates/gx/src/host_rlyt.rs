//! Reader and GX adapter for a subset of big-endian RLYT version 8 and 10
//! layouts, the two versions the game ships.
//!
//! Supports canvas placement, 2D panes, pictures and window content with
//! four RGBA colors and up to one authored UV set, single- and four-frame windows,
//! child scopes, and pane groups. Bounding panes contribute their pose and visibility to
//! their children without drawing or clipping. Callers may supply GX
//! materials or resolve explicit texture-modulate and textureless raster-color
//! materials. TPL images use caller-provided resource lookup.
//!
//! Version 10 adds these to what version 8 accepts:
//!
//! * `usd1` blocks (named values for game code) and `fnl1` are skipped.
//! * Text panes draw with fonts the caller supplies: see
//!   [PictureLayout::append_with_text]. The other draws refuse a visible text
//!   pane unless [PictureLayout::omit_text] was called.
//! * Pane flag bit 2 (wide-screen location adjustment) scales a pane by
//!   [PictureLayout::set_location_adjust], off by default.
//! * Null and bounding panes may have a negative size, which nothing here uses.
//! * Materials may have several texture maps and coordinates, any texture
//!   rotation, any direct TEV stages, and the library's default combiners when
//!   they author none (see `program.rs`).
//! * Clips may animate several materials, each in several ways, including
//!   texture rotation, every TEV register, and the materials of windows.

use crate::host_layout::{
    AffinePane, CornerPaneQuad, CornerQuad, PaneDrawError, PaneQuad, Quad, Viewport,
};
pub use crate::texture::TextureBinding;
use crate::u8_archive;
use crate::{sh, texture, Gpu, Output, Raster, Rect, Shading, NO_TEXTURE, SHADING_WORDS};
use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};
use std::ops::Range;

mod animation;
mod program;
mod text;
mod text_draw;
pub use animation::{AnimationFrame, GroupClip, PictureAnimation};
use program::Program;
pub use text::{parse_text_panes, TextPaneMetadata};
pub use text_draw::{FontData, FontMetrics, Glyph, TextFont};
use text_draw::{TextPlacement, TextRun};

const MATERIAL_HEADER_BYTES: usize = 64;
const PANE_BYTES: usize = 68;
const SURFACE_HEADER_BYTES: usize = 20;
const UV_BYTES: usize = 32;
const WINDOW_HEADER_BYTES: usize = 0x68;
type PaneName = [u8; animation::PANE_NAME_BYTES];
// Resource order is LT, RT, LB, RB. GX quads emit winding order.
const RESOURCE_QUAD_CORNERS: [usize; 4] = [0, 1, 3, 2];

// Paired BP TEV color words store R/A, then B/G.
const TEV_COLOR_COMPONENTS: [(usize, u32); 4] = [(0, 0), (1, 12), (1, 0), (0, 12)];

type TextureTransform = [[f32; 3]; 2];

/// Texture coordinates GX can generate, and a [crate::Vertex] can hold.
const MAX_TEXGENS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidHeader,
    UnsupportedVersion(u16),
    MalformedSection {
        offset: usize,
    },
    UnsupportedSection {
        tag: [u8; 4],
        offset: usize,
    },
    UnsupportedFeature {
        offset: usize,
        feature: &'static str,
    },
    InvalidHierarchy,
    InvalidMaterialIndex {
        offset: usize,
        index: u16,
    },
    InvalidTextureIndex {
        offset: usize,
        index: u16,
    },
    InvalidFontIndex {
        offset: usize,
        index: u16,
    },
    MissingMaterial(u16),
    MissingPictureUv(u16),
    MissingTexture(u16),
    /// No font was given for this index of the layout's font names.
    MissingFont(u16),
    InvalidTextureBinding(u16),
    InvalidWindowFrameTexture(u16),
    MalformedTpl(u16),
    UnsupportedTpl(u16),
    Archive(u8_archive::Error),
    MissingArchiveLayout,
    MissingArchiveAnimation,
    InvalidAnimationHeader,
    MalformedAnimation {
        offset: usize,
    },
    UnsupportedAnimation {
        offset: usize,
    },
    MissingPaneGroup([u8; animation::PANE_NAME_BYTES]),
    MissingAnimationPane([u8; animation::PANE_NAME_BYTES]),
    AmbiguousAnimationPane([u8; animation::PANE_NAME_BYTES]),
    UnsupportedAnimationPane([u8; animation::PANE_NAME_BYTES]),
    MissingAnimationMaterial([u8; animation::MATERIAL_NAME_BYTES]),
    AmbiguousAnimationMaterial([u8; animation::MATERIAL_NAME_BYTES]),
    UnsupportedAnimationMaterial([u8; animation::MATERIAL_NAME_BYTES]),
    MissingPatternTexture(u16),
    UnsupportedPatternTexture(u16),
    UnboundAnimationPattern,
    InvalidAnimationFrame,
    UnsupportedAnimationRotation([u8; animation::PANE_NAME_BYTES]),
    TextureIdsExhausted,
    WrongGpu,
    InvalidDepth,
    Draw(PaneDrawError),
}

/// Renderer state for one resource material index.
#[derive(Clone, Copy)]
pub struct Material {
    pub shading: Shading,
    pub raster: Raster,
}

/// Resolved materials and their owned uploads in the allocating GX renderer's
/// texture ID space.
pub struct TplMaterials {
    materials: Vec<Material>,
    ids: Range<u32>,
}

/// An archive picture layout paired with the matching uploads on one GX port.
/// Dropping the handle retires its textures once dependent outputs are gone.
pub struct LoadedPictureLayout {
    pub(crate) layout: PictureLayout,
    pub(crate) materials: Vec<Material>,
    pub(crate) textures: texture::HostTextureUse,
}

/// An archive layout bound to one named pattern clip and all of its TPL uploads.
/// The base and replacement images share the layout's output-aware lease.
pub struct LoadedPicturePattern {
    pub(crate) layout: LoadedPictureLayout,
    pub(crate) animation: PictureAnimation,
    pub(crate) pattern: BoundTexturePattern,
}

/// The uploaded images of a pattern clip, in the order of its name table.
pub(crate) struct BoundTexturePattern {
    images: Vec<TextureBinding>,
}

#[derive(Clone, Copy)]
pub(crate) struct PictureFrame<'a> {
    pub(crate) sample: AnimationFrame<'a>,
    /// The pane group `sample` plays on, or none for the whole layout.
    pub(crate) group: Option<&'a [u8]>,
    /// Clips playing at the same time, applied after `sample` in this order.
    pub(crate) more: &'a [GroupClip<'a>],
    pub(crate) pattern: Option<&'a BoundTexturePattern>,
}

impl LoadedPictureLayout {
    /// See [PictureLayout::omit_text].
    pub fn omit_text(&mut self) {
        self.layout.omit_text();
    }

    /// See [PictureLayout::set_location_adjust].
    pub fn set_location_adjust(&mut self, scale: [f32; 2]) {
        self.layout.set_location_adjust(scale);
    }

    /// See [PictureLayout::set_live_pane].
    pub fn set_live_pane(&mut self, pane: &[u8], live: LivePane) -> bool {
        self.layout.set_live_pane(pane, live)
    }
}

impl<'a> PictureFrame<'a> {
    fn clips(&self) -> impl Iterator<Item = GroupClip<'a>> {
        let first = GroupClip {
            clip: self.sample,
            group: self.group,
        };
        std::iter::once(first).chain(self.more.iter().copied())
    }
}

impl TplMaterials {
    fn lease(self, gpu: &mut Gpu, layout: PictureLayout) -> LoadedPictureLayout {
        LoadedPictureLayout {
            layout,
            materials: self.materials,
            textures: gpu.textures.track_host_textures(self.ids),
        }
    }

    pub fn materials(&self) -> &[Material] {
        &self.materials
    }

    /// Releases the textures through the same GPU that loaded them, after the
    /// last output that uses them. The next [Gpu::take_output] sends the evictions.
    pub fn release(self, gpu: &mut Gpu) {
        gpu.textures.release_host_ids(self.ids);
    }
}

#[derive(Clone, Copy)]
struct ModulateMaterial {
    name: [u8; animation::MATERIAL_NAME_BYTES],
    offset: usize,
    source: MaterialSource,
    c1: Option<[u32; 2]>,
    konst: Option<KonstModulation>,
    two_stage: bool,
    /// The whole texture and combiner state of a version 10 material, in place
    /// of `c1`, `konst`, `two_stage` and `swap_selectors`.
    program: Option<Program>,
    authored_register_color: bool,
    register_color: Option<RegisterColor>,
    swap_tables: [u8; 4],
    swap_selectors: u8,
    alpha_compare: u32,
    blend: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RegisterColor {
    Rgb([u8; 3]),
    Alpha(u8),
    Rgba([u8; 4]),
}

impl RegisterColor {
    fn channel_mut(&mut self, index: usize) -> Option<&mut u8> {
        match self {
            Self::Rgb(rgb) => rgb.get_mut(index),
            Self::Rgba(rgba) => rgba.get_mut(index),
            Self::Alpha(alpha) if index == 3 => Some(alpha),
            Self::Alpha(_) => None,
        }
    }
}

#[derive(Clone, Copy)]
struct KonstModulation {
    rgb: Option<u8>,
    alpha: Option<u8>,
    registers: [u32; 8],
}

impl KonstModulation {
    fn set_animated_channel(&mut self, channel: u8, value: u8) -> bool {
        let register = channel / 4;
        let component = channel % 4;
        let replicated = 16 + component * 4 + register;
        let reads_rgb =
            self.rgb == Some(replicated) || (component < 3 && self.rgb == Some(12 + register));
        if !reads_rgb && self.alpha != Some(replicated) {
            return false;
        }
        set_konst_channel(&mut self.registers, channel, value);
        true
    }
}

fn set_konst_channel(registers: &mut [u32; 8], channel: u8, value: u8) {
    let (word, shift) = TEV_COLOR_COMPONENTS[usize::from(channel % 4)];
    let packed = &mut registers[usize::from(channel / 4) * 2 + word];
    *packed = (*packed & !(0xff << shift)) | (u32::from(value) << shift);
}

#[derive(Clone, Copy)]
enum MaterialSource {
    Texture(MaterialTexture),
    VertexOffset,
}

impl MaterialSource {
    fn texture(self) -> Option<MaterialTexture> {
        match self {
            Self::Texture(texture) => Some(texture),
            Self::VertexOffset => None,
        }
    }
}

#[derive(Clone, Copy)]
struct MaterialTexture {
    slot: u16,
    sampler: u32,
    srt: Option<TextureSrt>,
}

#[derive(Clone, Copy)]
struct TextureSrt {
    elements: [f32; 5],
    rows: TextureTransform,
}

/// The texture coordinates a material generates from the authored set. None
/// passes the authored coordinates on.
#[derive(Clone, Copy)]
struct TexGens {
    count: usize,
    rows: [Option<TextureTransform>; MAX_TEXGENS],
}

impl TexGens {
    fn single(rows: Option<TextureTransform>) -> Self {
        let mut texgens = Self {
            count: 1,
            rows: [None; MAX_TEXGENS],
        };
        texgens.rows[0] = rows;
        texgens
    }

    /// Whether the material takes the authored coordinates as they are.
    fn passes_through(&self) -> bool {
        self.count <= 1 && self.rows[0].is_none()
    }

    fn apply(&self, uv: [[f32; 2]; 4]) -> ([[f32; 2]; 4], Vec<[[f32; 2]; 4]>) {
        let further = self.rows[..self.count].iter().skip(1);
        (
            transform_texture_coords(uv, self.rows[0]),
            further
                .map(|&rows| transform_texture_coords(uv, rows))
                .collect(),
        )
    }
}

#[derive(Default)]
struct TextureDirectory {
    section: Box<[u8]>,
    offsets: Vec<usize>,
}

impl TextureDirectory {
    fn name(&self, index: u16) -> Option<&[u8]> {
        let start = *self.offsets.get(usize::from(index))?;
        let tail = &self.section[start..];
        Some(&tail[..tail.iter().position(|&byte| byte == 0)?])
    }
}

struct Pane {
    name: [u8; animation::PANE_NAME_BYTES],
    parent: Option<usize>,
    local_to_parent: [[f32; 3]; 2],
    angle: f32,
    scale: [f32; 2],
    authored_size: [f32; 2],
    base_position: u8,
    flags: u8,
    alpha: u8,
    picture: Option<Picture>,
    text: Option<TextPane>,
}

struct TextPane {
    /// Resource offset.
    offset: usize,
    /// The words, or why they cannot be drawn.
    words: Result<TextRun, Error>,
}

impl Pane {
    fn sampled_transform(&self, sample: &animation::PaneSample) -> Result<[[f32; 3]; 2], Error> {
        let [x, y, angle, scale_x, scale_y] = sample.pose;
        let [[a, b, authored_x], [c, d, authored_y]] = self.local_to_parent;
        let tx = x.unwrap_or(authored_x);
        let ty = y.map_or(authored_y, |value| -value);
        if angle.is_none() && scale_x.is_none() && scale_y.is_none() {
            return Ok([[a, b, tx], [c, d, ty]]);
        }
        let angle = angle.unwrap_or(self.angle);
        let sx = scale_x.unwrap_or(self.scale[0]);
        let sy = scale_y.unwrap_or(self.scale[1]);
        if angle == 0.0 {
            return Ok([[sx, 0.0, tx], [0.0, sy, ty]]);
        }
        let (sin, cos) = crate::nw4r_math::sin_cos_degrees(angle)
            .ok_or(Error::UnsupportedAnimationRotation(self.name))?;
        // NW4R scales in pane space before rotating. Conjugating by the
        // Y reflection gives the same pose in the GX layout viewport.
        Ok([[cos * sx, sin * sy, tx], [(-sin) * sx, cos * sy, ty]])
    }
}

struct Picture {
    material: u16,
    bounds: [[f32; 2]; 2],
    uv: Option<[[f32; 2]; 4]>,
    color: [[u8; 4]; 4],
    window: Option<Window>,
}

struct Window {
    offset: usize,
    inflation: [f32; 4],
    // Always stored in clockwise paint order starting at the top left.
    frames: Vec<WindowFrame>,
    /// Frames in the resource, each with a material instance of its own.
    authored_frames: usize,
}

#[derive(Clone, Copy)]
struct WindowFrame {
    material: u16,
    orientation: FrameOrientation,
}

#[derive(Clone, Copy)]
enum FrameOrientation {
    Identity,
    FlipS,
    FlipT,
    Rotate90,
    Rotate180,
    Rotate270,
}

impl FrameOrientation {
    fn from_byte(value: u8) -> Option<Self> {
        use FrameOrientation::*;
        [Identity, FlipS, FlipT, Rotate90, Rotate180, Rotate270]
            .get(usize::from(value))
            .copied()
    }

    fn corner(self, [x, y]: [u8; 2]) -> [u8; 2] {
        match self {
            Self::Identity => [x, y],
            Self::FlipS => [1 - x, y],
            Self::FlipT => [x, 1 - y],
            Self::Rotate90 => [y, 1 - x],
            Self::Rotate180 => [1 - x, 1 - y],
            Self::Rotate270 => [1 - y, x],
        }
    }

    fn texcoords(
        self,
        anchor: usize,
        [width, height]: [f32; 2],
        texture_size: [f32; 2],
    ) -> [[f32; 2]; 4] {
        const CORNERS: [[u8; 2]; 4] = [[0, 0], [1, 0], [1, 1], [0, 1]];
        let anchor = self.corner(CORNERS[anchor]).map(f32::from);
        let span = match self {
            Self::Rotate90 | Self::Rotate270 => [height, width],
            _ => [width, height],
        };
        CORNERS.map(|corner| {
            let mapped = self.corner(corner).map(f32::from);
            std::array::from_fn(|i| {
                anchor[i] + (mapped[i] - anchor[i]) * (span[i] / texture_size[i])
            })
        })
    }
}

struct BoundFrame<'a> {
    material: &'a Material,
    register_color: Option<RegisterColor>,
    size: [f32; 2],
    orientation: FrameOrientation,
    texgens: TexGens,
}

impl WindowFrame {
    fn bind<'a>(
        self,
        layout: &PictureLayout,
        materials: &'a [Material],
        animated: &'a BTreeMap<u16, AnimatedMaterial>,
    ) -> Result<BoundFrame<'a>, Error> {
        let index = self.material;
        let (material, recipe) = layout.material_for_draw(materials, index)?;
        let state = animated.get(&index);
        let material = state.map_or(material, |state| &state.material);
        let size = material.shading.0[sh::TEX_SIZE];
        let (width, height) = (size & 0xffff, size >> 16);
        if material.shading.0[sh::TEX] == NO_TEXTURE
            || !(1..=1024).contains(&width)
            || !(1..=1024).contains(&height)
        {
            return Err(Error::InvalidWindowFrameTexture(index));
        }
        Ok(BoundFrame {
            material,
            register_color: match state {
                Some(state) => state.register_color,
                None => recipe.and_then(|recipe| recipe.register_color),
            },
            size: [width as f32, height as f32],
            orientation: self.orientation,
            texgens: match state {
                Some(state) => state.texgens,
                None => material_texgens(recipe),
            },
        })
    }
}

/// A pane's state as the game's `nw4r::lyt::Pane` object holds it while the
/// layout runs: after its clips and its own code have changed it. Set with
/// [PictureLayout::set_live_pane]; it takes the place of what the layout's
/// clips say about the pane's pose, size, alpha and visibility (the clips
/// still drive materials and corner colors).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LivePane {
    pub visible: bool,
    pub alpha: u8,
    /// X and Y, as `mTranslate` holds them (Y up).
    pub translate: [f32; 2],
    /// Z rotation in degrees.
    pub rotate_z: f32,
    pub scale: [f32; 2],
    pub size: [f32; 2],
}

impl LivePane {
    fn sample(&self) -> animation::PaneSample {
        animation::PaneSample {
            pose: [
                Some(self.translate[0]),
                Some(self.translate[1]),
                Some(self.rotate_z),
                Some(self.scale[0]),
                Some(self.scale[1]),
            ],
            size: self.size.map(Some),
            alpha: Some(self.alpha),
            corner_colors: None,
            visible: Some(self.visible),
        }
    }
}

pub struct PictureLayout {
    logical_size: [f32; 2],
    origin: [f32; 2],
    panes: Vec<Pane>,
    groups: BTreeMap<PaneName, Vec<PaneName>>,
    materials: Vec<Result<ModulateMaterial, Error>>,
    textures: TextureDirectory,
    omit_text: bool,
    location_adjust: [f32; 2],
    v10: bool,
    /// Materials that only text panes use.
    text_materials: BTreeSet<u16>,
    /// C0 and C1 of each version 10 material as authored.
    text_registers: Vec<[[i16; 4]; 2]>,
    /// What the game's own pane objects hold, by pane index; see [LivePane].
    live: Vec<Option<LivePane>>,
}

/// One material at a clip's frame.
struct AnimatedMaterial {
    material: Material,
    register_color: Option<RegisterColor>,
    texgens: TexGens,
}

fn material_texgens(recipe: Option<&ModulateMaterial>) -> TexGens {
    recipe.map_or(TexGens::single(None), ModulateMaterial::texgens)
}

/// The two layout and animation versions the game ships.
const SUPPORTED_VERSIONS: [u16; 2] = [8, 10];

fn read_sections<'a>(
    bytes: &'a [u8],
    mut visit: impl FnMut([u8; 4], &'a [u8], usize) -> Result<(), Error>,
) -> Result<(), Error> {
    if bytes.len() < 16
        || &bytes[..6] != b"RLYT\xfe\xff"
        || u32_at(bytes, 8) as usize != bytes.len()
        || u16_at(bytes, 12) != 16
    {
        return Err(Error::InvalidHeader);
    }
    let version = u16_at(bytes, 6);
    if !SUPPORTED_VERSIONS.contains(&version) {
        return Err(Error::UnsupportedVersion(version));
    }
    let mut offset = 16;
    for _ in 0..u16_at(bytes, 14) {
        let malformed = Error::MalformedSection { offset };
        let tail = &bytes[offset..];
        let header = tail.first_chunk::<8>().ok_or(malformed)?;
        let tag = header[..4].try_into().unwrap();
        let size = u32_at(header, 4) as usize;
        let section = tail.get(..size).filter(|s| s.len() >= 8).ok_or(malformed)?;
        visit(tag, section, offset)?;
        offset += size;
    }
    if offset != bytes.len() {
        return Err(Error::InvalidHierarchy);
    }
    Ok(())
}

impl PictureLayout {
    /// Reads a complete resource, validating section framing and child scopes.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        let mut canvas = None;
        let mut materials = None;
        let mut textures = None;
        let mut panes = Vec::new();
        let mut parents = Vec::new();
        let mut last = None;
        let mut groups: BTreeMap<PaneName, Vec<PaneName>> = BTreeMap::new();
        let mut group_root = false;
        let mut group_depth = 0usize;
        let mut group_can_open = false;
        let mut text_materials = BTreeSet::new();
        let mut text_registers = Vec::new();
        let mut fonts = Vec::new();
        // [read_sections] checks the header before it visits a section.
        let v10 = bytes.get(6..8) == Some(&[0, 10]);
        read_sections(bytes, |tag, section, offset| {
            let malformed = Error::MalformedSection { offset };
            let body = &section[8..];
            match &tag {
                b"lyt1" if offset == 16 => canvas = Some(parse_canvas(body, offset)?),
                b"mat1" if canvas.is_some() && materials.is_none() && panes.is_empty() => {
                    materials = Some(read_materials(section, offset, v10).ok_or(malformed)?);
                    if v10 {
                        text_registers = read_text_registers(section);
                    }
                }
                b"txl1" if canvas.is_some() && textures.is_none() && panes.is_empty() => {
                    textures = Some(read_texture_directory(section).ok_or(malformed)?);
                }
                b"pan1" | b"bnd1" | b"pic1" | b"wnd1" if canvas.is_some() && !group_root => {
                    let recipes = materials.as_deref().unwrap_or_default();
                    let mut pane = parse_pane(section, &tag, offset, recipes, v10)?;
                    pane.parent = parents.last().copied();
                    if pane.parent.is_none() && !panes.is_empty() {
                        return Err(Error::InvalidHierarchy);
                    }
                    last = Some(panes.len());
                    panes.push(pane);
                }
                b"txt1" if v10 && canvas.is_some() && !group_root => {
                    let recipes = materials.as_deref().unwrap_or_default();
                    let mut pane = parse_pane(section, &tag, offset, recipes, v10)?;
                    if section.len() < 0x52 {
                        return Err(malformed);
                    }
                    let material = material_index(section, 0x50, offset, recipes.len())?;
                    text_materials.insert(material);
                    let words = text::read_text(section, offset, &fonts, recipes.len());
                    let words = words.map(|words| TextRun {
                        offset,
                        font: words.font_index,
                        material,
                        units: words.text,
                        capacity: words.capacity,
                        position: words.position,
                        alignment: words.alignment,
                        colors: words.colors,
                        font_size: words.font_size,
                        character_spacing: words.character_spacing,
                        line_spacing: words.line_spacing,
                    });
                    pane.text = Some(TextPane { offset, words });
                    pane.parent = parents.last().copied();
                    if pane.parent.is_none() && !panes.is_empty() {
                        return Err(Error::InvalidHierarchy);
                    }
                    last = Some(panes.len());
                    panes.push(pane);
                }
                // Font names matter only where text is drawn: a bad table
                // leaves the text panes without a font.
                b"fnl1" if v10 && canvas.is_some() && panes.is_empty() => {
                    fonts = text::read_font_names(section).unwrap_or_default();
                }
                // Named values of the pane just read; the game's code uses them.
                b"usd1" if v10 && last.is_some() && !group_root => {}
                b"pas1" if body.is_empty() && !group_root => {
                    parents.push(last.take().ok_or(Error::InvalidHierarchy)?);
                }
                b"pae1" if body.is_empty() && !group_root => {
                    parents.pop().ok_or(Error::InvalidHierarchy)?;
                    last = None;
                }
                b"grp1" if !panes.is_empty() && parents.is_empty() => {
                    let (name, members) = read_group(body, offset)?;
                    // The root group introduces the container. The SDK
                    // exposes only the groups immediately beneath it.
                    match (group_root, group_depth) {
                        (false, 0) => group_root = true,
                        (true, 0) => return Err(Error::InvalidHierarchy),
                        (_, 1) => {
                            groups.entry(name).or_insert_with(|| {
                                members
                                    .iter()
                                    .map(|name| animation::pane_name(name))
                                    .collect()
                            });
                        }
                        _ => {}
                    }
                    group_can_open = true;
                }
                b"grs1" if body.is_empty() => {
                    if !group_can_open {
                        return Err(Error::InvalidHierarchy);
                    }
                    group_depth += 1;
                    group_can_open = false;
                }
                b"gre1" if body.is_empty() => {
                    group_depth = group_depth.checked_sub(1).ok_or(Error::InvalidHierarchy)?;
                    group_can_open = false;
                }
                b"lyt1" | b"mat1" | b"txl1" | b"pan1" | b"bnd1" | b"pic1" | b"wnd1" | b"pas1"
                | b"pae1" | b"grp1" | b"grs1" | b"gre1" => {
                    return Err(malformed);
                }
                _ => return Err(Error::UnsupportedSection { tag, offset }),
            }
            Ok(())
        })?;
        if !parents.is_empty() || group_depth != 0 || panes.is_empty() {
            return Err(Error::InvalidHierarchy);
        }
        let (logical_size, origin) = canvas.ok_or(Error::InvalidHierarchy)?;
        if !groups.is_empty() {
            let pane_names: BTreeSet<_> = panes.iter().map(|pane| pane.name).collect();
            for members in groups.values_mut() {
                members.retain(|member| pane_names.contains(member));
            }
        }
        let mut materials = materials.unwrap_or_default();
        // Text takes nothing but C0 and C1 from its material, so the recipe of
        // one that only text uses must not stop the pictures from resolving.
        for pane in &panes {
            let Some(picture) = &pane.picture else {
                continue;
            };
            text_materials.remove(&picture.material);
            for frame in picture.window.iter().flat_map(|window| &window.frames) {
                text_materials.remove(&frame.material);
            }
        }
        for &index in &text_materials {
            let recipe = &mut materials[usize::from(index)];
            if recipe.is_err() {
                *recipe = Ok(ModulateMaterial::undrawn());
            }
        }
        Ok(Self {
            logical_size,
            origin,
            panes,
            groups,
            materials,
            textures: textures.unwrap_or_default(),
            omit_text: false,
            location_adjust: [1.0; 2],
            v10,
            text_materials,
            text_registers,
            live: Vec::new(),
        })
    }

    /// Lets this layout draw without its text. Until then, drawing a layout
    /// with a visible text pane fails, so that text is never lost silently.
    pub fn omit_text(&mut self) {
        self.omit_text = true;
    }

    /// Replaces a text pane's string as the library does: up to a zero unit, and
    /// up to what the authored buffer holds. Returns how many units it kept, or
    /// None if no text pane that can be drawn has this name.
    pub fn set_text(&mut self, pane: &[u8], units: &[u16]) -> Option<usize> {
        let name = animation::pane_name(pane);
        let pane = self.panes.iter_mut().find(|pane| pane.name == name)?;
        Some(pane.text.as_mut()?.words.as_mut().ok()?.set(units))
    }

    /// Gives the pane with this name the state the game's own pane object has.
    /// Returns false if the layout has no such pane.
    pub fn set_live_pane(&mut self, pane: &[u8], live: LivePane) -> bool {
        let name = animation::pane_name(pane);
        let Some(index) = self.panes.iter().position(|pane| pane.name == name) else {
            return false;
        };
        self.live.resize(self.panes.len(), None);
        self.live[index] = Some(live);
        true
    }

    /// How many material instances the layout makes of one resource material.
    fn material_users(&self, index: u16) -> usize {
        let pane_users = |pane: &Pane| {
            let text = pane.text.iter().flat_map(|text| &text.words);
            let window = pane.picture.iter().flat_map(|picture| &picture.window);
            text.filter(|text| text.material == index).count()
                + pane.picture.iter().filter(|p| p.material == index).count()
                + window
                    .flat_map(|window| window.frames.iter().take(window.authored_frames))
                    .filter(|frame| frame.material == index)
                    .count()
        };
        self.panes.iter().map(pane_users).sum()
    }

    /// Scales every pane with flag bit 2, on top of its own scale and before its
    /// rotation, as `nw4r::lyt::DrawInfo`'s location adjustment does. Its
    /// position stays. On a 16:9 screen the game uses 608/832 across and 1 down,
    /// which undoes the stretch of its 608 units over the wide picture.
    pub fn set_location_adjust(&mut self, scale: [f32; 2]) {
        self.location_adjust = scale;
    }

    /// Returns the resolved member names of a top-level pane group in file order.
    /// Group and pane names use the SDK's 16-byte bounded C-string comparison.
    /// Names without a matching pane are omitted, and repeated members are retained.
    pub fn group_members(&self, name: &[u8]) -> Option<&[PaneName]> {
        self.groups
            .get(&animation::pane_name(name))
            .map(Vec::as_slice)
    }

    /// Resolves every material in resource order for use with [Self::append_to].
    /// The texture callback receives the TXL1 slot and its raw filename bytes.
    /// Supports one explicit TEV stage multiplying a base-level texture
    /// by vertex RGBA with an optional signed C1 RGB offset. A textureless
    /// stage can add signed TEV C1 to vertex RGB and multiply vertex alpha by
    /// A1. Both use authored alpha comparison and source-alpha blending.
    /// UV0 may use one static texture SRT with quarter-turn angles from
    /// -360 to 360 degrees and finite scales and
    /// translations. The supplied raster sets cull, depth, EFB alpha, dither
    /// and color/alpha writes. Fog and destination alpha are disabled.
    pub fn resolve_materials(
        &self,
        raster: Raster,
        mut texture: impl FnMut(u16, &[u8]) -> Option<TextureBinding>,
    ) -> Result<Vec<Material>, Error> {
        self.materials
            .iter()
            .map(|recipe| {
                let recipe = (*recipe)?;
                let mut inputs = Vec::new();
                for input in recipe.textures() {
                    let index = input.slot;
                    let name = self.texture_name(index, recipe.offset)?;
                    if input.uses_mips() {
                        return Err(Error::UnsupportedFeature {
                            offset: recipe.offset,
                            feature: "mip filtering requires TPL metadata",
                        });
                    }
                    let bound = texture(index, name).ok_or(Error::MissingTexture(index))?;
                    if bound.id == NO_TEXTURE
                        || !(1..=1024).contains(&bound.width)
                        || !(1..=1024).contains(&bound.height)
                    {
                        return Err(Error::InvalidTextureBinding(index));
                    }
                    inputs.push((bound, 0));
                }
                Ok(recipe.bind(&inputs, raster))
            })
            .collect()
    }

    /// Resolves the same material subset as [Self::resolve_materials] using
    /// a raw TPL file for each used TXL1 slot. The lookup receives the slot
    /// and its filename bytes. Each TPL must have one packed, aligned GX image
    /// with contiguous levels starting at zero. Direct, C4 and C8 chains
    /// support zero LOD bias with edge LOD disabled. C14X2 supports its base
    /// level. Indexed images use an IA8, RGB565 or RGB5A3 palette. The RLYT
    /// material supplies the wrap modes and filters, and TPL supplies the
    /// last mip level.
    ///
    /// Uploads appear in the allocating GPU's next [Gpu::take_output]. Keep
    /// the returned materials for subsequent draws and call [TplMaterials::release]
    /// when done. An error leaves uploads and texture IDs untouched.
    pub fn resolve_tpl_materials<'a>(
        &self,
        gpu: &mut Gpu,
        raster: Raster,
        mut tpl_bytes: impl FnMut(u16, &[u8]) -> Option<&'a [u8]>,
    ) -> Result<TplMaterials, Error> {
        self.tpl_recipe(|slot, name| Ok(tpl_bytes(slot, name)))?
            .upload(gpu, raster)
    }

    /// Loads one exact archive-relative layout path and resolves its textures
    /// under `resource_root/timg`. Use an empty resource root for the archive
    /// root. Paths and TXL1 names use the archive's original bytes.
    ///
    /// The caller draws with [Self::append_to] after [Gpu::take_output] and
    /// releases the material textures with [TplMaterials::release]. An error
    /// leaves the GPU's pending uploads and IDs untouched.
    pub fn load_from_u8(
        archive: &u8_archive::Archive<'_>,
        layout_path: &[u8],
        resource_root: &[u8],
        gpu: &mut Gpu,
        raster: Raster,
    ) -> Result<(Self, TplMaterials), Error> {
        let (layout, recipe) = Self::prepare_from_u8(archive, layout_path, resource_root)?;
        let materials = recipe.upload(gpu, raster)?;
        Ok((layout, materials))
    }

    pub(crate) fn prepare_from_u8<'a>(
        archive: &u8_archive::Archive<'a>,
        layout_path: &[u8],
        resource_root: &[u8],
    ) -> Result<(Self, TplRecipe<&'a [u8]>), Error> {
        let bytes = archive
            .file(layout_path)
            .map_err(Error::Archive)?
            .ok_or(Error::MissingArchiveLayout)?;
        let layout = Self::parse(bytes)?;
        let timg = texture_resource_directory(resource_root);
        let recipe =
            layout.tpl_recipe(|_, name| archive.file_in(&timg, name).map_err(Error::Archive))?;
        Ok((layout, recipe))
    }

    fn tpl_recipe<'a>(
        &self,
        mut tpl_bytes: impl FnMut(u16, &[u8]) -> Result<Option<&'a [u8]>, Error>,
    ) -> Result<TplRecipe<&'a [u8]>, Error> {
        let mut images = BTreeMap::new();
        let mut recipes = Vec::with_capacity(self.materials.len());
        for recipe in &self.materials {
            let recipe = (*recipe)?;
            for input in recipe.textures() {
                let slot = input.slot;
                let image = match images.entry(slot) {
                    Entry::Occupied(entry) => entry.into_mut(),
                    Entry::Vacant(entry) => {
                        let name = self.texture_name(slot, recipe.offset)?;
                        let bytes = tpl_bytes(slot, name)?.ok_or(Error::MissingTexture(slot))?;
                        entry.insert(TplImage::parse(bytes, slot)?)
                    }
                };
                if input.uses_mips() && image.level_count == 1 {
                    return Err(Error::UnsupportedFeature {
                        offset: recipe.offset,
                        feature: "mip filter without TPL mip levels",
                    });
                }
            }
            recipes.push(recipe);
        }
        Ok(TplRecipe { images, recipes })
    }

    fn texture_name(&self, index: u16, offset: usize) -> Result<&[u8], Error> {
        self.textures
            .name(index)
            .ok_or(Error::InvalidTextureIndex { offset, index })
    }

    fn material_for_draw<'a>(
        &self,
        materials: &'a [Material],
        index: u16,
    ) -> Result<(&'a Material, Option<&ModulateMaterial>), Error> {
        let material = materials
            .get(usize::from(index))
            .ok_or(Error::MissingMaterial(index))?;
        Ok((material, self.materials[usize::from(index)].as_ref().ok()))
    }

    /// Draws in resource order using the resolved material at each resource
    /// index and the caller's clip-space depth. Windows draw inflated content
    /// first, followed by the optional border and child panes.
    /// Frame geometry uses the top-left and bottom-right TEXMAP0 dimensions.
    /// Eight-frame windows draw separate corners and edge strips, with each
    /// strip's UVs scaled by its own TEXMAP0 dimensions.
    /// Supported material texture transforms apply to authored picture UVs
    /// and generated frame UVs before scissoring. Windows and pictures with
    /// independent corner attributes, material-register color, or a texture
    /// transform use NW4R byte opacity. Other uniform rectangles retain float
    /// opacity.
    /// An error leaves the output unchanged.
    pub fn append_to(
        &self,
        output: &mut Output,
        pixels: Rect,
        scissor: Rect,
        materials: &[Material],
        depth: f32,
    ) -> Result<(), Error> {
        self.append_frame(output, pixels, scissor, materials, depth, None, None)
    }

    /// Draws like [Self::append_to], and the text panes with it, in resource
    /// order. `fonts` holds an uploaded font for each index into the layout's
    /// font names that visible text uses; [parse_text_panes] gives both. A clip
    /// without texture patterns may move and recolor everything, text included.
    /// `materials` are the resolved ones, whose raster state text shares.
    #[allow(clippy::too_many_arguments)]
    pub fn append_with_text(
        &self,
        output: &mut Output,
        pixels: Rect,
        scissor: Rect,
        materials: &[Material],
        depth: f32,
        animation: Option<AnimationFrame<'_>>,
        fonts: &BTreeMap<u16, TextFont>,
    ) -> Result<(), Error> {
        let animation = animation.map(|sample| PictureFrame {
            sample,
            group: None,
            more: &[],
            pattern: None,
        });
        self.append_frame(
            output,
            pixels,
            scissor,
            materials,
            depth,
            animation,
            Some(fonts),
        )
    }

    /// The materials of a text pane, one per sheet of its font. Empty if this
    /// pane has nothing to draw or no font.
    fn text_sheets(
        &self,
        pane: &Pane,
        materials: &[Material],
        sample: Option<AnimationFrame<'_>>,
        fonts: &BTreeMap<u16, TextFont>,
    ) -> Result<Vec<Material>, Error> {
        let Some(Ok(text)) = pane.text.as_ref().map(|text| &text.words) else {
            return Ok(Vec::new());
        };
        let Some(font) = fonts.get(&text.font).filter(|_| !text.units.is_empty()) else {
            return Ok(Vec::new());
        };
        let (material, _) = self.material_for_draw(materials, text.material)?;
        let mut registers = self.text_registers[usize::from(text.material)];
        if let Some(AnimationFrame { animation, frame }) = sample {
            animation.sample_text_registers(frame, self, text.material, &mut registers)?;
        }
        Ok(font.materials(registers, material.raster))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn append_frame(
        &self,
        output: &mut Output,
        pixels: Rect,
        scissor: Rect,
        materials: &[Material],
        depth: f32,
        animation: Option<PictureFrame<'_>>,
        fonts: Option<&BTreeMap<u16, TextFont>>,
    ) -> Result<(), Error> {
        if !(0.0..=1.0).contains(&depth) {
            return Err(Error::InvalidDepth);
        }
        let (samples, animated) = match &animation {
            Some(frame) => (
                Some(self.sample_panes(frame)?),
                self.animated_materials(frame, materials)?,
            ),
            None => (None, BTreeMap::new()),
        };
        let sample = animation.as_ref().map(|frame| frame.sample);
        let text_sheets = match fonts {
            Some(fonts) => self
                .panes
                .iter()
                .map(|pane| self.text_sheets(pane, materials, sample, fonts))
                .collect::<Result<Vec<_>, _>>()?,
            None => Vec::new(),
        };
        let mut samples = samples.iter().flatten();
        let mut panes = Vec::with_capacity(self.panes.len());
        let mut descendant_opacity = Vec::<(f32, bool)>::with_capacity(self.panes.len());
        let mut shown = Vec::<bool>::with_capacity(self.panes.len());
        for (index, pane) in self.panes.iter().enumerate() {
            let mut local_to_parent = pane.local_to_parent;
            let mut visible = pane.flags & 1 != 0;
            let mut animated_alpha = None;
            let mut animated_colors = None;
            let mut sampled_size = [None; 2];
            if let Some(sample) = samples.next() {
                local_to_parent = pane.sampled_transform(sample)?;
                visible = sample.visible.unwrap_or(visible);
                animated_alpha = sample.alpha;
                animated_colors = sample.corner_colors;
                sampled_size = sample.size;
            }
            if pane.flags & 4 != 0 {
                for row in &mut local_to_parent {
                    row[0] *= self.location_adjust[0];
                    row[1] *= self.location_adjust[1];
                }
            }
            let on_screen = visible && pane.parent.is_none_or(|parent| shown[parent]);
            shown.push(on_screen);
            if pane.parent.is_none() {
                local_to_parent[0][2] += self.origin[0];
                local_to_parent[1][2] += self.origin[1];
            }
            // Ancestors that influence alpha contribute a factor. Other panes
            // pass the inherited factor through to their children.
            let (inherited, inherited_byte_opacity) = pane
                .parent
                .map_or((1.0, false), |parent| descendant_opacity[parent]);
            let inherits_to_children = pane.flags & 2 != 0;
            let alpha = animated_alpha.unwrap_or(pane.alpha);
            let descendants = if inherits_to_children && alpha != 255 {
                inherited * f32::from(alpha) * (1.0 / 255.0)
            } else {
                inherited
            };
            // A generic affine pane resets opacity when it opts out.
            // RLYT passes the incoming ancestor factor through in that case.
            descendant_opacity.push((
                descendants,
                inherited_byte_opacity
                    || (inherits_to_children && animated_alpha.is_some())
                    || (!inherits_to_children && inherited != 1.0),
            ));
            let mut frame = Vec::new();
            let (content, corners) = if let Some(picture) = &pane.picture {
                // NW4R recomputes the vertex anchor from Size without
                // changing the matrix this pane passes to its children.
                let (bounds, size) = match sampled_size {
                    [None, None] => (picture.bounds, pane.authored_size),
                    [width, height] => {
                        let [w, h] = pane.authored_size;
                        let size = [width.unwrap_or(w), height.unwrap_or(h)];
                        (picture_bounds(pane.base_position, size), size)
                    }
                };
                let (material, recipe) = self.material_for_draw(materials, picture.material)?;
                let state = animated.get(&picture.material);
                let material = state.map_or(material, |state| &state.material);
                let source = recipe.map(|recipe| recipe.source);
                let register_color = match state {
                    Some(state) => state.register_color,
                    None => recipe.and_then(|recipe| recipe.register_color),
                };
                let texgens = match state {
                    Some(state) => state.texgens,
                    None => material_texgens(recipe),
                };
                let words = &material.shading.0;
                if picture.uv.is_none()
                    && (words[sh::GENMODE] & 15 != 0
                        || words[sh::TREF..sh::TREF + 8]
                            .iter()
                            .any(|word| word & 0x4_0040 != 0)
                        || words[sh::TEX..sh::TEX + 8]
                            .iter()
                            .any(|&id| id != NO_TEXTURE))
                {
                    return Err(Error::MissingPictureUv(picture.material));
                }
                let uv = picture.uv.unwrap_or_default();
                let [[u0, v0], [u1, top], [right, bottom], [left, v1]] = uv;
                let untextured = matches!(source, Some(MaterialSource::VertexOffset));
                let mut colors = picture.color;
                if let Some(overrides) = animated_colors {
                    for (corner, values) in colors.iter_mut().zip(overrides) {
                        for (channel, value) in corner.iter_mut().zip(values) {
                            *channel = value.unwrap_or(*channel);
                        }
                    }
                }
                let color = colors[0];
                let rectangular = top == v0 && right == u1 && bottom == v1 && left == u0;
                if picture.window.is_none()
                    && animated_alpha.is_none()
                    && animated_colors.is_none()
                    && !inherited_byte_opacity
                    && !untextured
                    && texgens.passes_through()
                    && register_color.is_none()
                    && rectangular
                    && colors == [color; 4]
                {
                    // Uniform rectangles retain the layout adapter's float opacity.
                    (
                        Some(PaneQuad {
                            quad: Quad {
                                bounds,
                                uv: [[u0, v0], [u1, v1]],
                                color: color.map(|v| f32::from(v) / 255.0),
                                depth,
                            },
                            shading: &material.shading,
                            raster: material.raster,
                        }),
                        None,
                    )
                } else {
                    // NW4R truncates inherited pane opacity to a byte, then
                    // modulates each authored color's alpha in byte space.
                    let global_alpha = (f32::from(alpha) * inherited) as u8;
                    let mut bounds = bounds;
                    if let Some(window) = &picture.window {
                        (bounds, frame) = window.quads(
                            bounds[0],
                            size,
                            self,
                            (materials, &animated),
                            depth,
                            global_alpha,
                        )?;
                    }
                    let color = colors.map(|rgba| scaled_color(rgba, register_color, global_alpha));
                    let (uv, more_uv) = texgens.apply(uv);
                    (
                        None,
                        Some(CornerPaneQuad {
                            quad: CornerQuad {
                                bounds,
                                uv,
                                more_uv,
                                color,
                                depth,
                            },
                            shading: &material.shading,
                            raster: material.raster,
                        }),
                    )
                }
            } else {
                (None, None)
            };
            if let Some(text) = pane.text.as_ref().filter(|_| on_screen) {
                if let Some(fonts) = fonts {
                    let text = text.words.as_ref().map_err(|&error| error)?;
                    let [w, h] = pane.authored_size;
                    let [width, height] = sampled_size;
                    let place = TextPlacement {
                        base_position: pane.base_position,
                        size: [width.unwrap_or(w), height.unwrap_or(h)],
                        colors: text_colors(text.colors, animated_colors)
                            .ok_or(Error::UnsupportedAnimationPane(pane.name))?,
                        alpha: (f32::from(alpha) * inherited) as u8,
                        depth,
                    };
                    if !text.units.is_empty() {
                        let font = fonts.get(&text.font).ok_or(Error::MissingFont(text.font))?;
                        for (sheet, quad) in text.quads(font, &place)? {
                            let material = &text_sheets[index][sheet];
                            frame.push(CornerPaneQuad {
                                quad,
                                shading: &material.shading,
                                raster: material.raster,
                            });
                        }
                    }
                } else if !self.omit_text {
                    return Err(Error::UnsupportedFeature {
                        offset: text.offset,
                        feature: "text pane",
                    });
                }
            }
            panes.push((
                AffinePane {
                    parent: pane.parent,
                    local_to_parent,
                    scissor: None,
                    visible,
                    opacity: f32::from(alpha) / 255.0,
                    children_inherit_opacity: inherits_to_children,
                    content,
                },
                corners,
                frame,
            ));
        }
        output
            .append_affine_layout_corners(
                Viewport {
                    logical_size: self.logical_size,
                    pixels,
                },
                panes
                    .into_iter()
                    .map(|(pane, content, frame)| (pane, content.into_iter().chain(frame))),
                scissor,
            )
            .map_err(Error::Draw)
    }

    /// Whether each pane belongs to `group`. All do without one.
    fn in_group(&self, group: Option<&[u8]>) -> Result<Vec<bool>, Error> {
        let Some(group) = group else {
            return Ok(vec![true; self.panes.len()]);
        };
        let members = self
            .group_members(group)
            .ok_or(Error::MissingPaneGroup(animation::pane_name(group)))?;
        let named = self.panes.iter().map(|pane| members.contains(&pane.name));
        Ok(named.collect())
    }

    /// Samples the pane tracks of all clips, each for the panes of its group.
    fn sample_panes(&self, frame: &PictureFrame<'_>) -> Result<Vec<animation::PaneSample>, Error> {
        let mut samples = Vec::new();
        samples.resize_with(self.panes.len(), animation::PaneSample::default);
        for GroupClip { clip, group } in frame.clips() {
            let later = clip.animation.sample(clip.frame, &self.panes)?;
            let members = self.in_group(group)?;
            for ((sample, later), member) in samples.iter_mut().zip(later).zip(members) {
                if member {
                    sample.apply(later);
                }
            }
        }
        for (sample, live) in samples.iter_mut().zip(&self.live) {
            if let Some(live) = live {
                sample.apply(live.sample());
            }
        }
        Ok(samples)
    }

    /// Applies the clips' material tracks to the materials they name, each for
    /// the pictures and windows of its group. Only the first clip may have
    /// texture patterns.
    fn animated_materials(
        &self,
        frame: &PictureFrame<'_>,
        materials: &[Material],
    ) -> Result<BTreeMap<u16, AnimatedMaterial>, Error> {
        let pattern = frame.pattern;
        let mut samples = Vec::new();
        for (index, GroupClip { clip, group }) in frame.clips().enumerate() {
            let bound = index == 0 && pattern.is_some();
            if !bound && !clip.animation.pattern_names().is_empty() {
                return Err(Error::UnboundAnimationPattern);
            }
            let members = self.in_group(group)?;
            let used = |material: u16| {
                let mut panes = self.panes.iter().zip(&members);
                panes.any(|(pane, &member)| {
                    member
                        && pane.picture.as_ref().is_some_and(|picture| {
                            let frames = picture.window.iter().flat_map(|window| &window.frames);
                            picture.material == material
                                || frames.into_iter().any(|frame| frame.material == material)
                        })
                })
            };
            let found = clip.animation.sample_materials(clip.frame, self)?;
            samples.extend(found.into_iter().filter(|sample| used(sample.material)));
        }
        let mut animated = BTreeMap::new();
        for sample in samples {
            let (material, recipe) = self.material_for_draw(materials, sample.material)?;
            if let Some(recipe) = recipe.filter(|_| animated.contains_key(&sample.material)) {
                return Err(Error::AmbiguousAnimationMaterial(recipe.name));
            }
            let mut material = *material;
            let words = &mut material.shading.0;
            for (index, color) in sample.colors.iter().enumerate() {
                if let Some(color) = color {
                    let at = sh::TEV_COLOR + 2 + index * 2;
                    words[at..at + 2].copy_from_slice(color);
                }
            }
            if let Some(konst) = sample.konst {
                words[sh::TEV_KONST..sh::TEV_KONST + 8].copy_from_slice(&konst);
            }
            if let Some(pattern) = pattern.filter(|_| !sample.images.is_empty()) {
                for &(map, index) in &sample.images {
                    let image = pattern.images[usize::from(index)];
                    words[sh::TEX + usize::from(map)] = image.id;
                    words[sh::TEX_SIZE + usize::from(map)] = size_word(image);
                }
                program::update_coordinate_scales(words);
            }
            let state = AnimatedMaterial {
                material,
                register_color: sample.register_color,
                texgens: sample.texgens.unwrap_or_else(|| material_texgens(recipe)),
            };
            animated.insert(sample.material, state);
        }
        Ok(animated)
    }
}

impl Window {
    fn quads<'a>(
        &self,
        [x, y]: [f32; 2],
        [width, height]: [f32; 2],
        layout: &PictureLayout,
        (materials, animated): (&'a [Material], &'a BTreeMap<u16, AnimatedMaterial>),
        depth: f32,
        alpha: u8,
    ) -> Result<([[f32; 2]; 2], Vec<CornerPaneQuad<'a>>), Error> {
        let frames = self
            .frames
            .iter()
            .map(|frame| frame.bind(layout, materials, animated))
            .collect::<Result<Vec<_>, _>>()?;
        let eight_frames = frames.len() == 8;
        let [[left_w, top_h], [right_w, bottom_h]] = if frames.is_empty() {
            [[0.0; 2]; 2]
        } else {
            let rb = if eight_frames { 4 } else { 2 };
            [frames[0].size, frames[rb].size]
        };
        let [left, right, top, bottom] = self.inflation;
        let content_origin = [x + left_w - left, y + top_h - top];
        let content_size = [
            width - left_w + left - right_w + right,
            height - top_h + top - bottom_h + bottom,
        ];
        if width < left_w + right_w
            || height < top_h + bottom_h
            || !content_size.iter().all(|v| v.is_finite() && *v >= 0.0)
        {
            return Err(Error::UnsupportedFeature {
                offset: self.offset,
                feature: "window dimensions",
            });
        }
        let content_bounds = [
            content_origin,
            [
                content_origin[0] + content_size[0],
                content_origin[1] + content_size[1],
            ],
        ];
        if frames.is_empty() {
            return Ok((content_bounds, Vec::new()));
        }

        let top_end = y + top_h;
        let left_end = x + left_w;
        let right_start = x + width - right_w;
        let bottom_start = y + height - bottom_h;
        let frame_rects: &[([f32; 2], [f32; 2], usize)] = if eight_frames {
            let inner_w = width - left_w - right_w;
            let inner_h = height - top_h - bottom_h;
            // Each edge uses the UV anchor of the corner just painted.
            &[
                ([x, y], [left_w, top_h], 0),
                ([left_end, y], [inner_w, top_h], 0),
                ([right_start, y], [right_w, top_h], 1),
                ([right_start, top_end], [right_w, inner_h], 1),
                ([right_start, bottom_start], [right_w, bottom_h], 2),
                ([left_end, bottom_start], [inner_w, bottom_h], 2),
                ([x, bottom_start], [left_w, bottom_h], 3),
                ([x, top_end], [left_w, inner_h], 3),
            ]
        } else {
            &[
                ([x, y], [width - right_w, top_h], 0),
                ([right_start, y], [right_w, height - bottom_h], 1),
                ([left_end, bottom_start], [width - left_w, bottom_h], 2),
                ([x, top_end], [left_w, height - top_h], 3),
            ]
        };
        let quads = frame_rects
            .iter()
            .zip(frames)
            .map(|(&([x, y], [w, h], anchor), frame)| {
                let uv = frame.orientation.texcoords(anchor, [w, h], frame.size);
                let (uv, more_uv) = frame.texgens.apply(uv);
                CornerPaneQuad {
                    quad: CornerQuad {
                        bounds: [[x, y], [x + w, y + h]],
                        uv,
                        more_uv,
                        color: [scaled_color([255; 4], frame.register_color, alpha); 4],
                        depth,
                    },
                    shading: &frame.material.shading,
                    raster: frame.material.raster,
                }
            })
            .collect();
        Ok((content_bounds, quads))
    }
}

/// Upper and lower text color with a clip's vertex colors. Both upper corners
/// write the one upper color, both lower corners the lower one. None if a clip
/// gives two corners of a pair different values: the last track would win.
fn text_colors(
    mut colors: [[u8; 4]; 2],
    corners: Option<[[Option<u8>; 4]; 4]>,
) -> Option<[[u8; 4]; 2]> {
    let Some([left_top, right_top, right_bottom, left_bottom]) = corners else {
        return Some(colors);
    };
    let pairs = [[left_top, right_top], [left_bottom, right_bottom]];
    for (color, [left, right]) in colors.iter_mut().zip(pairs) {
        for (channel, pair) in color.iter_mut().zip(left.into_iter().zip(right)) {
            match pair {
                (Some(left), Some(right)) if left != right => return None,
                (left, right) => *channel = left.or(right).unwrap_or(*channel),
            }
        }
    }
    Some(colors)
}

fn scaled_color([r, g, b, a]: [u8; 4], register: Option<RegisterColor>, alpha: u8) -> [f32; 4] {
    // GX chooses the unlit RGB and alpha independently. The pane factor
    // scales the selected alpha exactly once in byte space.
    let mut rgba = match register {
        Some(RegisterColor::Rgb([r, g, b])) => [r, g, b, a],
        Some(RegisterColor::Alpha(a)) => [r, g, b, a],
        Some(RegisterColor::Rgba(rgba)) => rgba,
        None => [r, g, b, a],
    };
    rgba[3] = (u16::from(rgba[3]) * u16::from(alpha) / 255) as u8;
    rgba.map(|value| f32::from(value) / 255.0)
}

fn transform_texture_coords(
    uv: [[f32; 2]; 4],
    transform: Option<TextureTransform>,
) -> [[f32; 2]; 4] {
    match transform {
        Some(rows) => uv.map(|[s, t]| rows.map(|[a, b, c]| a * s + b * t + c)),
        None => uv,
    }
}

fn texture_resource_directory(resource_root: &[u8]) -> Vec<u8> {
    let mut timg = resource_root.to_vec();
    if !timg.is_empty() {
        timg.push(b'/');
    }
    timg.extend_from_slice(b"timg");
    timg
}

pub(crate) struct PatternRecipe<Bytes> {
    images: Vec<TplImage<Bytes>>,
}

impl PatternRecipe<&[u8]> {
    pub(crate) fn into_owned(self) -> PatternRecipe<Vec<u8>> {
        PatternRecipe {
            images: self.images.into_iter().map(TplImage::into_owned).collect(),
        }
    }
}

pub(crate) struct TplRecipe<Bytes> {
    images: BTreeMap<u16, TplImage<Bytes>>,
    recipes: Vec<ModulateMaterial>,
}

impl<'a> TplRecipe<&'a [u8]> {
    pub(crate) fn into_owned(self) -> TplRecipe<Vec<u8>> {
        TplRecipe {
            images: self
                .images
                .into_iter()
                .map(|(slot, image)| (slot, image.into_owned()))
                .collect(),
            recipes: self.recipes,
        }
    }

    pub(crate) fn prepare_pattern(
        &self,
        layout: &PictureLayout,
        animation: &PictureAnimation,
        archive: &u8_archive::Archive<'a>,
        resource_root: &[u8],
    ) -> Result<PatternRecipe<&'a [u8]>, Error> {
        // Version 8 swaps between direct images of one size. Version 10 takes
        // the size and format of each image, as the library does.
        let mut size = None;
        for (material, name) in animation.pattern_bindings(layout)? {
            let unsupported = Error::UnsupportedAnimationMaterial(name);
            let recipe = &self.recipes[usize::from(material)];
            for input in recipe.textures() {
                let base = &self.images[&input.slot];
                if input.uses_mips()
                    || base.level_count != 1
                    || (!layout.v10 && !texture::is_direct(base.format))
                {
                    return Err(unsupported);
                }
                size = Some((base.width, base.height));
            }
            if recipe.textures().is_empty() {
                return Err(unsupported);
            }
        }
        let timg = texture_resource_directory(resource_root);
        let images = animation
            .pattern_names()
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let index = index as u16;
                let bytes = archive
                    .file_in(&timg, name)
                    .map_err(Error::Archive)?
                    .ok_or(Error::MissingPatternTexture(index))?;
                let image = TplImage::parse(bytes, index)?;
                if image.level_count != 1
                    || (!layout.v10
                        && (!texture::is_direct(image.format)
                            || size != Some((image.width, image.height))))
                {
                    return Err(Error::UnsupportedPatternTexture(index));
                }
                Ok(image)
            })
            .collect::<Result<_, _>>()?;
        Ok(PatternRecipe { images })
    }
}

impl<Bytes: AsRef<[u8]>> TplRecipe<Bytes> {
    pub(crate) fn upload_layout(
        self,
        gpu: &mut Gpu,
        raster: Raster,
        layout: PictureLayout,
    ) -> Result<LoadedPictureLayout, Error> {
        Ok(self.upload(gpu, raster)?.lease(gpu, layout))
    }

    pub(crate) fn upload_pattern_layout(
        self,
        gpu: &mut Gpu,
        raster: Raster,
        layout: PictureLayout,
        animation: PictureAnimation,
        pattern: PatternRecipe<Bytes>,
    ) -> Result<LoadedPicturePattern, Error> {
        let (materials, images) = self.upload_images(gpu, raster, pattern.images)?;
        Ok(LoadedPicturePattern {
            layout: materials.lease(gpu, layout),
            animation,
            pattern: BoundTexturePattern { images },
        })
    }

    pub(crate) fn upload(self, gpu: &mut Gpu, raster: Raster) -> Result<TplMaterials, Error> {
        Ok(self.upload_images(gpu, raster, Vec::new())?.0)
    }

    fn upload_images(
        self,
        gpu: &mut Gpu,
        raster: Raster,
        pattern_images: Vec<TplImage<Bytes>>,
    ) -> Result<(TplMaterials, Vec<TextureBinding>), Error> {
        let ids = gpu
            .textures
            .reserve_ids(self.images.len() + pattern_images.len())
            .ok_or(Error::TextureIdsExhausted)?;
        let mut pending_ids = ids.clone();
        let bindings: BTreeMap<_, _> = self
            .images
            .into_iter()
            .zip(&mut pending_ids)
            .map(|((slot, image), id)| {
                let binding = image.queue(gpu, id);
                (slot, (binding, image.level_count - 1))
            })
            .collect();
        let patterns = pattern_images
            .into_iter()
            .zip(pending_ids)
            .map(|(image, id)| image.queue(gpu, id))
            .collect();
        let materials = self
            .recipes
            .into_iter()
            .map(|recipe| {
                let bound: Vec<_> = recipe
                    .textures()
                    .iter()
                    .map(|input| bindings[&input.slot])
                    .collect();
                recipe.bind(&bound, raster)
            })
            .collect();
        Ok((TplMaterials { materials, ids }, patterns))
    }
}

struct TplImage<Bytes> {
    width: u16,
    height: u16,
    format: u32,
    level_count: u8,
    data: Bytes,
    palette: Bytes,
    palette_format: u32,
}

impl<Bytes: AsRef<[u8]>> TplImage<Bytes> {
    fn queue(&self, gpu: &mut Gpu, id: u32) -> TextureBinding {
        gpu.textures.queue_host_levels(
            id,
            [self.width, self.height],
            self.format,
            self.level_count,
            self.data.as_ref(),
            (self.palette.as_ref(), self.palette_format),
        )
    }
}

impl<'a> TplImage<&'a [u8]> {
    fn into_owned(self) -> TplImage<Vec<u8>> {
        TplImage {
            width: self.width,
            height: self.height,
            format: self.format,
            level_count: self.level_count,
            data: self.data.to_vec(),
            palette: self.palette.to_vec(),
            palette_format: self.palette_format,
        }
    }

    fn parse(bytes: &'a [u8], slot: u16) -> Result<Self, Error> {
        let malformed = Error::MalformedTpl(slot);
        let unsupported = Error::UnsupportedTpl(slot);
        // The packed TPL image header is 0x24 bytes, with file-relative
        // offsets. See https://github.com/devkitPro/libogc/blob/master/libogc/tpl.c.
        let file = bytes.get(..12).ok_or(malformed)?;
        if u32_at(file, 0) != 0x0020_af30 || u32_at(file, 4) == 0 {
            return Err(malformed);
        }
        if u32_at(file, 4) != 1 || u32_at(file, 8) != 12 {
            return Err(unsupported);
        }
        let entry = bytes.get(12..20).ok_or(malformed)?;
        let palette_at = u32_at(entry, 4) as usize;
        let image = u32_at(entry, 0) as usize;
        let header = bytes
            .get(image..)
            .and_then(|tail| tail.get(..36))
            .ok_or(malformed)?;
        let (height, width) = (u16_at(header, 0), u16_at(header, 2));
        let offset = u32_at(header, 8) as usize;
        if image < 20
            || offset < image + header.len()
            || !offset.is_multiple_of(32)
            || !(1..=1024).contains(&width)
            || !(1..=1024).contains(&height)
        {
            return Err(malformed);
        }
        let format = u32_at(header, 4);
        let indexed = texture::is_paletted(format);
        if !indexed && !texture::is_direct(format) {
            return Err(unsupported);
        }
        let max_lod = header[34];
        if u32_at(header, 12) > 2 // wrap S
            || u32_at(header, 16) > 2 // wrap T
            || texture::gx_min_filter(u32_at(header, 20)).is_none()
            || u32_at(header, 24) > 1 // magnification
            || float_at(header, 28) != 0.0 // LOD bias
            || header[32..34] != [0; 2] // edge LOD, min LOD
            || header[35] != 0 // unpacked
            || u32::from(max_lod) > width.max(height).ilog2()
            || (max_lod != 0 && format == texture::C14X2)
        {
            return Err(unsupported);
        }
        let level_count = max_lod + 1;
        let len = texture::mip_dimensions([width, height], level_count)
            .map(|[w, h]| texture::level_size(format, w, h))
            .sum();
        let data = bytes
            .get(offset..)
            .and_then(|tail| tail.get(..len))
            .ok_or(malformed)?;
        let (palette, palette_format) = if indexed {
            if palette_at < 20 {
                return Err(malformed);
            }
            let clut = bytes
                .get(palette_at..)
                .and_then(|tail| tail.get(..12))
                .ok_or(malformed)?;
            let count = usize::from(u16_at(clut, 0));
            if !(1..=texture::palette_entries(format)).contains(&count) {
                return Err(malformed);
            }
            let palette_format = u32_at(clut, 4);
            if clut[2..4] != [0; 2] || palette_format > 2 {
                return Err(unsupported);
            }
            let start = u32_at(clut, 8) as usize;
            let palette = bytes
                .get(start..)
                .and_then(|tail| tail.get(..2 * count))
                .ok_or(malformed)?;
            let mut ranges = [
                0..20,
                image..image + header.len(),
                offset..offset + data.len(),
                palette_at..palette_at + clut.len(),
                start..start + palette.len(),
            ];
            ranges.sort_unstable_by_key(|range| range.start);
            if !start.is_multiple_of(32)
                || ranges.windows(2).any(|pair| pair[0].end > pair[1].start)
                || !texture::palette_chain_fits(format, [width, height], level_count, data, count)
            {
                return Err(malformed);
            }
            (palette, palette_format)
        } else {
            if palette_at != 0 {
                return Err(unsupported);
            }
            ([].as_slice(), 0)
        };
        Ok(Self {
            width,
            height,
            format,
            level_count,
            data,
            palette,
            palette_format,
        })
    }
}

impl ModulateMaterial {
    /// Stands in for a material that nothing drawn here uses.
    fn undrawn() -> Self {
        Self {
            name: [0; animation::MATERIAL_NAME_BYTES],
            offset: 0,
            source: MaterialSource::VertexOffset,
            c1: Some([0; 2]),
            konst: None,
            two_stage: false,
            program: None,
            authored_register_color: false,
            register_color: None,
            swap_tables: [0xe4, 0xc0, 0xd5, 0xea],
            swap_selectors: 0,
            alpha_compare: 0x3f_0000,
            blend: 1 | (4 << 8) | (5 << 5) | (15 << 12),
        }
    }

    fn textures(&self) -> &[MaterialTexture] {
        match (&self.program, &self.source) {
            (Some(program), _) => program.textures(),
            (None, MaterialSource::Texture(texture)) => std::slice::from_ref(texture),
            (None, MaterialSource::VertexOffset) => &[],
        }
    }

    fn texgens(&self) -> TexGens {
        match &self.program {
            Some(program) => program
                .texgens(&program.srts)
                .expect("authored transforms were checked"),
            None => TexGens::single(
                self.source
                    .texture()
                    .and_then(|texture| texture.srt)
                    .map(|srt| srt.rows),
            ),
        }
    }

    fn parse(record: &[u8], offset: usize) -> Result<Self, Error> {
        let unsupported = |feature| Error::UnsupportedFeature { offset, feature };
        let malformed = Error::MalformedSection { offset };
        const STAGE_COUNT: u32 = 0x1f << 18;
        const TEXTURE_FLAGS: u32 = 1 | (1 << 8);
        const WITH_TEXTURE_SRT: u32 = TEXTURE_FLAGS | (1 << 4);
        const SWAP: u32 = 1 << 12;
        const ALPHA_COMPARE: u32 = 1 << 23;
        const BLEND: u32 = 1 << 24;
        const CHANNEL_CONTROL: u32 = 1 << 25;
        const REGISTER_COLOR: u32 = 1 << 27;
        const OPTIONAL: u32 = SWAP | ALPHA_COMPARE | BLEND | CHANNEL_CONTROL | REGISTER_COLOR;
        let flags = u32_at(record, 60);
        let has_register_color = flags & REGISTER_COLOR != 0;
        let stage_count = (flags & STAGE_COUNT) >> 18;
        let two_stage = stage_count == 2;
        let srt_bytes = match (flags & !(OPTIONAL | STAGE_COUNT), stage_count) {
            (0, 1) => None,
            (TEXTURE_FLAGS, 1 | 2) => Some(0),
            (WITH_TEXTURE_SRT, 1 | 2) => Some(20),
            _ => return Err(unsupported("material structure flags")),
        };
        let payload = &record[MATERIAL_HEADER_BYTES..];
        let texture_bytes = srt_bytes.map_or(0, |bytes| 8 + bytes);
        let (texture, mut state) = payload.split_at_checked(texture_bytes).ok_or(malformed)?;
        let source = if let Some(srt_bytes) = srt_bytes {
            MaterialSource::Texture(MaterialTexture::parse(texture, srt_bytes, offset)?)
        } else {
            MaterialSource::VertexOffset
        };
        let read_optional = |state: &mut &[u8], flag, default| -> Result<[u8; 4], Error> {
            if flags & flag == 0 {
                return Ok(default);
            }
            let (value, rest) = state.split_first_chunk::<4>().ok_or(malformed)?;
            *state = rest;
            Ok(*value)
        };
        let channels = read_optional(&mut state, CHANNEL_CONTROL, [1, 1, 0, 0])?;
        let mat_color = read_optional(&mut state, REGISTER_COLOR, [255; 4])?;
        let [r, g, b, a] = mat_color;
        let register_color = match channels {
            [1, 1, 0, 0] if !has_register_color => None,
            [0, 0, 0, 0] => Some(RegisterColor::Rgba(mat_color)),
            [0, 1, 0, 0] => Some(RegisterColor::Rgb([r, g, b])),
            [1, 0, 0, 0] => Some(RegisterColor::Alpha(a)),
            _ => return Err(unsupported("material raster channel")),
        };
        // GX defaults to identity followed by monochrome R, G, and B swaps.
        let swap_tables = read_optional(&mut state, SWAP, [0xe4, 0xc0, 0xd5, 0xea])?;
        let (authored_stage, rest) = state.split_first_chunk::<16>().ok_or(malformed)?;
        state = rest;
        // First clamp texture RGB plus signed C1, keeping texture alpha.
        // Then modulate PREV with raster RGBA without another texture fetch.
        const TEXTURE_OFFSET_STAGE: [u8; 16] =
            [0, 4, 0, 0, 0x8f, 0x4c, 0, 1, 0x77, 0x47, 0, 1, 0, 0, 0, 0];
        const PREV_MODULATE_STAGE: [u8; 16] = [
            0xff, 4, 0xff, 0, 0x0f, 0xfa, 0, 1, 0x07, 0x75, 0, 1, 0, 0, 0, 0,
        ];
        if two_stage {
            let (next_stage, rest) = state.split_first_chunk::<16>().ok_or(malformed)?;
            if *authored_stage != TEXTURE_OFFSET_STAGE || *next_stage != PREV_MODULATE_STAGE {
                return Err(unsupported("two-stage TEV sequence"));
            }
            state = rest;
        }
        let alpha_test = read_optional(&mut state, ALPHA_COMPARE, [0x77, 0, 0, 0])?;
        let blend = read_optional(&mut state, BLEND, [1, 4, 5, 15])?;
        if state.iter().any(|&byte| byte != 0) {
            return Err(unsupported("material trailing data"));
        }
        // UV0, COLOR0A0, map 0. Both lanes use zero, texture, raster color,
        // then zero or signed C1 (RGB only), add, clamp, write to PREV.
        const MODULATE_STAGE: [u8; 16] =
            [0, 4, 0, 0, 0x8f, 0xfa, 0, 1, 0x47, 0x75, 0, 1, 0, 0, 0, 0];
        const MODULATE_OFFSET_STAGE: [u8; 16] =
            [0, 4, 0, 0, 0x8f, 0x4a, 0, 1, 0x47, 0x75, 0, 1, 0, 0, 0, 0];
        // NULL coord/map, COLOR0A0. RGB = raster + C1; alpha = A1 * raster alpha.
        const COLOR_STAGE: [u8; 16] = [
            0xff, 4, 0xff, 0, 0xaf, 0x4c, 0, 1, 0x27, 0x75, 0, 1, 0, 0, 0, 0,
        ];
        let mut stage = *authored_stage;
        // Packed order stores raster and texture selectors above the map's
        // ninth bit. The alpha environment stores them in its low nibble.
        let swap_selectors = (stage[3] >> 1) & 0xf;
        stage[3] &= !0x1e;
        let rgb = (stage[5] & 15 == 14).then_some(stage[7] >> 3);
        let alpha = (stage[9] & 15 == 6).then_some(stage[11] >> 3);
        let konst = if rgb.is_some() || alpha.is_some() {
            if source.texture().is_none()
                || rgb.is_some_and(|sel| (8..12).contains(&sel))
                || alpha.is_some_and(|sel| (8..16).contains(&sel))
            {
                return Err(unsupported("material TEV konst input"));
            }
            // Match the checked combiner with these two inputs normalized to
            // raster color. The actual selectors are applied when binding it.
            if rgb.is_some() {
                stage[5] = (stage[5] & 0xf0) | 10;
                stage[7] &= 7;
            }
            if alpha.is_some() {
                stage[9] = (stage[9] & 0xf0) | 5;
                stage[11] &= 7;
            }
            Some(KonstModulation {
                rgb,
                alpha,
                registers: parse_tev_konst(record),
            })
        } else {
            None
        };
        let uses_c1 = match (source, stage) {
            (MaterialSource::Texture(_), TEXTURE_OFFSET_STAGE) if two_stage => true,
            (MaterialSource::Texture(_), MODULATE_STAGE) => false,
            (MaterialSource::Texture(_), MODULATE_OFFSET_STAGE)
            | (MaterialSource::VertexOffset, COLOR_STAGE) => true,
            _ => return Err(unsupported("material TEV stage")),
        };
        let c1 = if uses_c1 {
            Some(parse_tev_color(record, 28).ok_or_else(|| unsupported("signed TEV color"))?)
        } else {
            None
        };
        let (alpha_compare, blend) = parse_blend(alpha_test, blend, offset)?;
        Ok(Self {
            name: animation::material_name(record),
            offset,
            source,
            c1,
            konst,
            two_stage,
            program: None,
            authored_register_color: has_register_color,
            register_color,
            swap_tables,
            swap_selectors,
            alpha_compare,
            blend,
        })
    }

    /// `bound` holds the image and last mip level of each of [Self::textures].
    fn bind(self, bound: &[(TextureBinding, u8)], mut raster: Raster) -> Material {
        let mut words = [0; SHADING_WORDS];
        // Keep caller dither, color update and alpha update.
        raster.blend = (raster.blend & 0x1c) | self.blend;
        words[sh::GENMODE] = (1 << 4) | ((raster.cull & 3) << 14);
        for (pair, table) in words[sh::KSEL..sh::KSEL + 8]
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(self.swap_tables)
        {
            // Two channel selectors per BP word, in R/G then B/A order.
            *pair = [u32::from(table & 0xf), u32::from(table >> 4)];
        }
        words[sh::ALPHA_TEST] = self.alpha_compare;
        words[sh::PE_CONTROL] = u32::from(raster.efb_alpha);
        words[sh::BLEND] = raster.blend;
        words[sh::TEX..sh::TEX + 8].fill(NO_TEXTURE);
        if let Some(program) = &self.program {
            program.bind(bound, &mut words);
            return Material {
                shading: Shading(words),
                raster,
            };
        }
        match self.source {
            MaterialSource::Texture(input) => {
                let (bound, max_lod) = bound[0];
                let size = size_word(bound);
                words[sh::GENMODE] |= 1;
                words[sh::TREF] = 1 << 6;
                if self.two_stage {
                    words[sh::GENMODE] |= 1 << 10; // Two TEV stages.
                    words[sh::ENV..sh::ENV + 4]
                        .copy_from_slice(&[0x8_f8c4, 0x8_ffc0, 0x8_f0af, 0x8_e2f0]);
                } else {
                    let mut rgb_factor = 10;
                    let mut alpha_factor = 5;
                    if let Some(konst) = self.konst {
                        if let Some(sel) = konst.rgb {
                            rgb_factor = 14;
                            words[sh::KSEL] |= u32::from(sel) << 4;
                        }
                        if let Some(sel) = konst.alpha {
                            alpha_factor = 6;
                            words[sh::KSEL] |= u32::from(sel) << 9;
                        }
                        words[sh::TEV_KONST..sh::TEV_KONST + 8].copy_from_slice(&konst.registers);
                    }
                    let rgb_d = if self.c1.is_some() { 4 } else { 15 };
                    words[sh::ENV] = (15 << 12) | (8 << 8) | (rgb_factor << 4) | rgb_d | (1 << 19);
                    words[sh::ENV + 1] =
                        (7 << 13) | (4 << 10) | (alpha_factor << 7) | (7 << 4) | (1 << 19);
                }
                words[sh::TEX] = bound.id;
                words[sh::SAMPLER] = input.bound_sampler(max_lod);
                words[sh::TEX_SIZE] = size;
                words[sh::SU_SIZE] = size;
            }
            MaterialSource::VertexOffset => {
                words[sh::ENV] = (15 << 12) | (10 << 8) | (12 << 4) | 4 | (1 << 19);
                words[sh::ENV + 1] = (7 << 13) | (2 << 10) | (5 << 7) | (7 << 4) | (1 << 19);
            }
        }
        words[sh::ENV + 1] |= u32::from(self.swap_selectors);
        if let Some(color) = self.c1 {
            words[sh::TEV_COLOR + 4..sh::TEV_COLOR + 6].copy_from_slice(&color);
        }
        Material {
            shading: Shading(words),
            raster,
        }
    }
}

fn size_word(texture: TextureBinding) -> u32 {
    u32::from(texture.width) | (u32::from(texture.height) << 16)
}

/// BP words of an authored alpha comparison and blend mode.
fn parse_blend(
    [compare, op, ref0, ref1]: [u8; 4],
    [mode, src, dst, logic]: [u8; 4],
    offset: usize,
) -> Result<(u32, u32), Error> {
    let unsupported = |feature| Error::UnsupportedFeature { offset, feature };
    if compare & 0x88 != 0 || op > 3 {
        return Err(unsupported("material alpha compare"));
    }
    // RLYT stores the two compares in nibbles. BP F3 packs them into
    // consecutive three-bit fields after the two reference bytes.
    let alpha_compare = u32::from(ref0)
        | (u32::from(ref1) << 8)
        | (u32::from(compare & 7) << 16)
        | (u32::from(compare >> 4) << 19)
        | (u32::from(op) << 22);
    if src > 7 || dst > 7 || logic > 15 {
        return Err(unsupported("material blend mode"));
    }
    // GXSetBlendMode sets BP 0x41's blend enable and reverse subtract.
    // Logic operations require backend capabilities this path cannot assume.
    let enable = match mode {
        0 => 0,
        1 => 1,
        3 => (1 << 11) | 1,
        _ => return Err(unsupported("material blend mode")),
    };
    let blend = enable | (u32::from(src) << 8) | (u32::from(dst) << 5) | (u32::from(logic) << 12);
    Ok((alpha_compare, blend))
}

fn parse_tev_konst(record: &[u8]) -> [u32; 8] {
    // K0..K3 are packed RGBA8 immediately after the three signed registers.
    // The BP register's high bit selects the konst bank.
    let mut registers = [0; 8];
    for (pair, rgba) in registers
        .as_chunks_mut::<2>()
        .0
        .iter_mut()
        .zip(record[44..60].as_chunks::<4>().0)
    {
        let [r, g, b, a] = rgba.map(u32::from);
        *pair = [(1 << 23) | r | (a << 12), (1 << 23) | b | (g << 12)];
    }
    registers
}

fn parse_tev_color(record: &[u8], at: usize) -> Option<[u32; 2]> {
    // RLYT stores C0, C1, C2 as consecutive big-endian s16 RGBA.
    let rgba: [i16; 4] = std::array::from_fn(|index| u16_at(record, at + index * 2) as i16);
    if rgba.iter().any(|&value| !(-1024..=1023).contains(&value)) {
        return None;
    }
    let [r, g, b, a] = rgba.map(|channel| (channel as u32) & 0x7ff);
    Some([r | (a << 12), b | (g << 12)])
}

impl MaterialTexture {
    fn parse(payload: &[u8], srt_bytes: usize, offset: usize) -> Result<Self, Error> {
        let unsupported = |feature| Error::UnsupportedFeature { offset, feature };
        let sampler = sampler_settings(u16_at(payload, 2))
            .ok_or_else(|| unsupported("texture sampling mode"))?;
        let srt = match (srt_bytes, &payload[4 + srt_bytes..]) {
            (0, [1, 4, 60, 0]) => None, // GX_MTX_2x4, TEX0, GX_IDENTITY
            (20, [1, 4, 30, 0]) => {
                let elements = std::array::from_fn(|i| float_at(payload, 4 + i * 4));
                let rows = texture_srt_transform(elements, false)
                    .ok_or_else(|| unsupported("texture SRT"))?;
                Some(TextureSrt { elements, rows })
            }
            _ => return Err(unsupported("texture coordinate generation")),
        };
        Ok(Self {
            slot: u16_at(payload, 0),
            sampler,
            srt,
        })
    }

    fn uses_mips(self) -> bool {
        (self.sampler >> 5) & 3 != 0
    }

    fn bound_sampler(self, max_lod: u8) -> u32 {
        if self.uses_mips() {
            // GX MODE0 bit 8 encodes disabled edge LOD.
            self.sampler | (1 << 8) | (u32::from(max_lod) << 20)
        } else {
            self.sampler
        }
    }
}

/// Sampler key of a texture map's wrap modes and filters.
fn sampler_settings(settings: u16) -> Option<u32> {
    let (wrap_s, wrap_t) = (settings >> 8 & 3, settings & 3);
    // Texture maps bias the GX filter enums by one, modulo their
    // field width. The material overrides the filters from the TPL.
    let min_filter = (u32::from(settings >> 10) + 1) & 7;
    let min_bits = texture::gx_min_filter(min_filter)?;
    let mag_bits = u32::from((!settings >> 2) & 1);
    if settings & !0x1f07 != 0 || wrap_s == 3 || wrap_t == 3 {
        return None;
    }
    Some(u32::from(wrap_s | (wrap_t << 2)) | (mag_bits << 4) | (min_bits << 5))
}

/// Version 8 takes quarter turns only; `any_angle` takes the rest from the
/// library's sine table.
fn texture_srt_transform(
    [tx, ty, rotation, sx, sy]: [f32; 5],
    any_angle: bool,
) -> Option<TextureTransform> {
    // The SDK angle-to-index conversion lands on exact table samples here.
    let (sin, cos) = match rotation {
        -360.0 | 0.0 | 360.0 => (0.0, 1.0),
        -270.0 | 90.0 => (1.0, 0.0),
        -180.0 | 180.0 => (0.0, -1.0),
        -90.0 | 270.0 => (-1.0, 0.0),
        _ if any_angle => crate::nw4r_math::sin_cos_degrees(rotation)?,
        _ => return None,
    };
    // Scale, then rotate about the normalized center, then translate.
    let center_row = |a, b, t| [a, b, (t + 0.5) + a * -0.5 + b * -0.5];
    let matrix = [
        center_row(cos * sx, -sin * sy, tx),
        center_row(sin * sx, cos * sy, ty),
    ];
    matrix
        .iter()
        .flatten()
        .all(|v| v.is_finite())
        .then_some(matrix)
}

fn parse_canvas(body: &[u8], offset: usize) -> Result<([f32; 2], [f32; 2]), Error> {
    let malformed = Error::MalformedSection { offset };
    let [origin, _, _, _, dimensions @ ..] = body else {
        return Err(malformed);
    };
    if dimensions.len() != 8 {
        return Err(malformed);
    }
    let size = [float_at(dimensions, 0), float_at(dimensions, 4)];
    if !size.iter().all(|v| v.is_finite() && *v > 0.0) {
        return Err(malformed);
    }
    let origin = match origin {
        0 => [0.0; 2],
        1 => size.map(|v| v * 0.5),
        _ => {
            return Err(Error::UnsupportedFeature {
                offset,
                feature: "canvas origin",
            })
        }
    };
    Ok((size, origin))
}

fn read_group(body: &[u8], offset: usize) -> Result<(PaneName, &[PaneName]), Error> {
    const GROUP_HEADER_BYTES: usize = animation::PANE_NAME_BYTES + 4;
    let malformed = Error::MalformedSection { offset };
    let (header, members) = body
        .split_first_chunk::<GROUP_HEADER_BYTES>()
        .ok_or(malformed)?;
    let count = usize::from(u16_at(header, animation::PANE_NAME_BYTES));
    if members.len() != count * animation::PANE_NAME_BYTES {
        return Err(malformed);
    }
    Ok((animation::pane_name(header), members.as_chunks().0))
}

fn parse_pane(
    section: &[u8],
    tag: &[u8; 4],
    offset: usize,
    materials: &[Result<ModulateMaterial, Error>],
    v10: bool,
) -> Result<Pane, Error> {
    let malformed = Error::MalformedSection { offset };
    let unsupported = |feature| Error::UnsupportedFeature { offset, feature };
    let body = section.get(8..).ok_or(malformed)?;
    if body.len() < PANE_BYTES || (matches!(tag, b"pan1" | b"bnd1") && body.len() != PANE_BYTES) {
        return Err(malformed);
    }
    let (flags, base_position, alpha) = (body[0], body[1], body[2]);
    // Bit 2, location adjustment, appears in version 10.
    let known_flags = if v10 { 7 } else { 3 };
    if flags & !known_flags != 0 || base_position > 8 {
        return Err(unsupported("pane flags or origin"));
    }
    let [tx, ty, tz, rx, ry, rz, sx, sy, w, h] =
        std::array::from_fn(|i| float_at(body, 28 + i * 4));
    if ![tx, ty, tz, rx, ry, rz, sx, sy, w, h]
        .iter()
        .all(|v| v.is_finite())
        || (w.min(h) < 0.0 && !(v10 && matches!(tag, b"pan1" | b"bnd1")))
    {
        return Err(malformed);
    }
    if tz != 0.0 || rx != 0.0 || ry != 0.0 {
        return Err(unsupported("3D pane transform"));
    }
    // Conjugate the Y-up pose by a Y reflection for GX's Y-down viewport.
    let (sin, cos) = rz.to_radians().sin_cos();
    let local_to_parent = [[cos * sx, sin * sy, tx], [-sin * sx, cos * sy, -ty]];
    let bounds = picture_bounds(base_position, [w, h]);
    let picture = match tag {
        b"pic1" => Some(parse_surface(
            &body[PANE_BYTES..],
            bounds,
            offset,
            materials,
        )?),
        b"wnd1" => Some(parse_window(section, bounds, offset, materials)?),
        _ => None,
    };
    Ok(Pane {
        name: animation::pane_name(&body[4..]),
        parent: None,
        local_to_parent,
        angle: rz,
        scale: [sx, sy],
        authored_size: [w, h],
        base_position,
        flags,
        alpha,
        picture,
        text: None,
    })
}

fn picture_bounds(base_position: u8, [w, h]: [f32; 2]) -> [[f32; 2]; 2] {
    let x0 = w * (-0.5 * f32::from(base_position % 3));
    let y0 = h * (-0.5 * f32::from(base_position / 3));
    [[x0, y0], [x0 + w, y0 + h]]
}

fn parse_surface(
    bytes: &[u8],
    bounds: [[f32; 2]; 2],
    offset: usize,
    materials: &[Result<ModulateMaterial, Error>],
) -> Result<Picture, Error> {
    let malformed = Error::MalformedSection { offset };
    let header = bytes
        .first_chunk::<SURFACE_HEADER_BYTES>()
        .ok_or(malformed)?;
    let count = usize::from(header[18]);
    if bytes.len() != SURFACE_HEADER_BYTES + UV_BYTES * count {
        return Err(malformed);
    }
    let material = material_index(header, 16, offset, materials.len())?;
    let untextured = materials[usize::from(material)]
        .as_ref()
        .is_ok_and(|recipe| matches!(recipe.source, MaterialSource::VertexOffset));
    let colors = header[..16].as_chunks::<4>().0;
    let uv = match count {
        0 if untextured => None,
        1 => {
            let uv = &bytes[SURFACE_HEADER_BYTES..];
            let corners: [[f32; 2]; 4] =
                std::array::from_fn(|i| [float_at(uv, i * 8), float_at(uv, i * 8 + 4)]);
            if !corners.iter().flatten().all(|x| x.is_finite()) {
                return Err(malformed);
            }
            Some(RESOURCE_QUAD_CORNERS.map(|corner| corners[corner]))
        }
        _ => {
            return Err(Error::UnsupportedFeature {
                offset,
                feature: "picture requires one authored UV set",
            })
        }
    };
    Ok(Picture {
        material,
        bounds,
        uv,
        color: RESOURCE_QUAD_CORNERS.map(|corner| colors[corner]),
        window: None,
    })
}

fn material_index(bytes: &[u8], at: usize, offset: usize, count: usize) -> Result<u16, Error> {
    let index = u16_at(bytes, at);
    if usize::from(index) >= count {
        return Err(Error::InvalidMaterialIndex { offset, index });
    }
    Ok(index)
}

fn parse_window(
    section: &[u8],
    bounds: [[f32; 2]; 2],
    offset: usize,
    materials: &[Result<ModulateMaterial, Error>],
) -> Result<Picture, Error> {
    let malformed = Error::MalformedSection { offset };
    let header = section
        .first_chunk::<WINDOW_HEADER_BYTES>()
        .ok_or(malformed)?;
    let count = usize::from(header[0x5c]);
    if !matches!(count, 0 | 1 | 4 | 8) || header[0x5d..0x60] != [0; 3] {
        return Err(Error::UnsupportedFeature {
            offset,
            feature: "window frame count or flags",
        });
    }
    let inflation = std::array::from_fn(|i| float_at(header, 0x4c + i * 4));
    if !inflation.iter().all(|v| v.is_finite()) {
        return Err(malformed);
    }
    let content_at = u32_at(header, 0x60) as usize;
    let table_at = u32_at(header, 0x64) as usize;
    let range = |start: usize, size: usize| {
        let end = start.checked_add(size).ok_or(malformed)?;
        (start >= WINDOW_HEADER_BYTES && start.is_multiple_of(4) && end <= section.len())
            .then_some(start..end)
            .ok_or(malformed)
    };
    let content_header = range(content_at, SURFACE_HEADER_BYTES)?;
    let uv_count = usize::from(section[content_at + 18]);
    let content = range(content_at, content_header.len() + UV_BYTES * uv_count)?;
    let frames = if count != 0 {
        let table = range(table_at, count * 4)?;
        let record_offsets = section[table.clone()].as_chunks::<4>().0;
        let mut occupied = Vec::with_capacity(count + 2);
        occupied.extend([content.clone(), table]);
        for &bytes in record_offsets {
            occupied.push(range(u32::from_be_bytes(bytes) as usize, 4)?);
        }
        occupied.sort_unstable_by_key(|range| range.start);
        if occupied.windows(2).any(|pair| pair[0].end > pair[1].start) {
            return Err(malformed);
        }
        let read_frame = |i: usize| {
            let at = u32::from_be_bytes(record_offsets[i]) as usize;
            let unsupported = Error::UnsupportedFeature {
                offset,
                feature: "window frame orientation or padding",
            };
            let flip = section[at + 2];
            if section[at + 3] != 0 || (count == 1 && flip != 0) {
                return Err(unsupported);
            }
            let material = material_index(section, at, offset, materials.len())?;
            if materials[usize::from(material)]
                .as_ref()
                .is_ok_and(|recipe| matches!(recipe.source, MaterialSource::VertexOffset))
            {
                return Err(Error::InvalidWindowFrameTexture(material));
            }
            Ok(WindowFrame {
                material,
                orientation: FrameOrientation::from_byte(flip).ok_or(unsupported)?,
            })
        };
        let lt = read_frame(0)?;
        match count {
            1 => {
                // A single frame uses one texture with fixed corner orientations.
                [
                    FrameOrientation::Identity,
                    FrameOrientation::FlipS,
                    FrameOrientation::Rotate180,
                    FrameOrientation::FlipT,
                ]
                .map(|orientation| WindowFrame { orientation, ..lt })
                .to_vec()
            }
            4 => {
                // The file stores LB before RB. GX paints RB before LB.
                vec![lt, read_frame(1)?, read_frame(3)?, read_frame(2)?]
            }
            _ => [0, 6, 1, 5, 3, 7, 2, 4]
                .into_iter()
                .map(read_frame)
                .collect::<Result<Vec<_>, _>>()?,
        }
    } else {
        if table_at != 0 {
            range(table_at, 0)?;
            if content.contains(&table_at) {
                return Err(malformed);
            }
        }
        Vec::new()
    };
    let mut picture = parse_surface(&section[content], bounds, offset, materials)?;
    picture.window = Some(Window {
        offset,
        inflation,
        frames,
        authored_frames: count,
    });
    Ok(picture)
}

// Both resource directories begin with a count and an entry table. Material
// offsets are section-relative. Texture filenames are relative to their table.
fn read_materials(
    section: &[u8],
    offset: usize,
    v10: bool,
) -> Option<Vec<Result<ModulateMaterial, Error>>> {
    let count = usize::from(u16_at(section.get(..12)?, 8));
    let table_end = 12 + count * 4;
    let starts = section
        .get(12..table_end)?
        .as_chunks::<4>()
        .0
        .iter()
        .map(|start| u32::from_be_bytes(*start) as usize);
    starts
        .clone()
        .zip(starts.skip(1).chain(std::iter::once(section.len())))
        .map(|(start, end)| {
            let record = section.get(start..end)?;
            let parse = if v10 {
                Program::parse_material
            } else {
                ModulateMaterial::parse
            };
            (start >= table_end && record.len() >= MATERIAL_HEADER_BYTES)
                .then(|| parse(record, offset + start))
        })
        .collect()
}

/// C0 and C1 of each material in a table [read_materials] accepted.
fn read_text_registers(section: &[u8]) -> Vec<[[i16; 4]; 2]> {
    let count = usize::from(u16_at(section, 8));
    (0..count)
        .map(|index| {
            let record = &section[u32_at(section, 12 + index * 4) as usize..];
            [20, 28].map(|at| std::array::from_fn(|i| u16_at(record, at + i * 2) as i16))
        })
        .collect()
}

fn read_texture_directory(section: &[u8]) -> Option<TextureDirectory> {
    Some(TextureDirectory {
        offsets: read_name_offsets(section)?,
        section: section.into(),
    })
}

// TXL1 and FNL1 use raw byte name offsets relative to the start of the entry table.
fn read_name_offsets(section: &[u8]) -> Option<Vec<usize>> {
    let count = usize::from(u16_at(section.get(..12)?, 8));
    let end = 12 + count * 8;
    let last_nul = section.get(end..)?.iter().rposition(|&byte| byte == 0);
    let mut offsets = Vec::with_capacity(count);
    for entry in section.get(12..end)?.as_chunks::<8>().0 {
        let offset = (u32_at(entry, 0) as usize).checked_add(12)?;
        if offset < end || offset > end + last_nul? {
            return None;
        }
        offsets.push(offset);
    }
    Some(offsets)
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes(bytes[at..at + 2].try_into().unwrap())
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap())
}

fn float_at(bytes: &[u8], at: usize) -> f32 {
    f32::from_bits(u32_at(bytes, at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cmd;

    #[test]
    fn sampled_pose_preserves_sparse_authored_components() {
        let pane = Pane {
            name: [0; animation::PANE_NAME_BYTES],
            parent: None,
            local_to_parent: [[0.0, -2.0, 5.0], [-0.5, -0.0, 7.0]],
            angle: 90.0,
            scale: [0.5, -2.0],
            authored_size: [0.0; 2],
            base_position: 0,
            flags: 1,
            alpha: 255,
            picture: None,
            text: None,
        };
        // The rounded NW4R lookup value scaled by two.
        let scaled_cosine = f32::from_bits(0x3fb5_04f7);
        let cases = [
            (
                [None, None, Some(-45.0), None, None],
                [
                    [0.353_553_5, scaled_cosine, 5.0],
                    [0.353_553_5, -scaled_cosine, 7.0],
                ],
            ),
            (
                [None, None, None, None, Some(-1.5)],
                [[0.0, -1.5, 5.0], [-0.5, -0.0, 7.0]],
            ),
            (
                [Some(6.0), Some(9.0), Some(0.0), None, None],
                [[0.5, 0.0, 6.0], [0.0, -2.0, -9.0]],
            ),
        ];
        for (pose, expected) in cases {
            let actual = pane
                .sampled_transform(&animation::PaneSample {
                    pose,
                    ..Default::default()
                })
                .unwrap();
            assert_eq!(
                actual.map(|row| row.map(f32::to_bits)),
                expected.map(|row| row.map(f32::to_bits))
            );
        }
    }

    #[test]
    fn live_pane_state_replaces_authored_pose() {
        let pane = Pane {
            name: [0; animation::PANE_NAME_BYTES],
            parent: None,
            local_to_parent: [[0.0, -2.0, 5.0], [-0.5, -0.0, 7.0]],
            angle: 90.0,
            scale: [0.5, -2.0],
            authored_size: [0.0; 2],
            base_position: 0,
            flags: 1,
            alpha: 255,
            picture: None,
            text: None,
        };
        let live = LivePane {
            visible: false,
            alpha: 128,
            translate: [6.0, 9.0],
            rotate_z: 0.0,
            scale: [3.0, 4.0],
            size: [10.0, 20.0],
        };
        let sample = live.sample();
        assert_eq!(sample.visible, Some(false));
        assert_eq!(sample.alpha, Some(128));
        assert_eq!(sample.size, [Some(10.0), Some(20.0)]);
        // Y is flipped into the layout viewport, as for a clip's track.
        assert_eq!(
            pane.sampled_transform(&sample).unwrap(),
            [[3.0, 0.0, 6.0], [0.0, 4.0, -9.0]]
        );
    }

    fn block(tag: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut output = tag.to_vec();
        output.extend(((8 + body.len()) as u32).to_be_bytes());
        output.extend(body);
        output
    }

    fn resource(blocks: &[Vec<u8>]) -> Vec<u8> {
        let mut output = b"RLYT\xfe\xff\0\x08".to_vec();
        let size = 16 + blocks.iter().map(Vec::len).sum::<usize>();
        output.extend((size as u32).to_be_bytes());
        output.extend(16u16.to_be_bytes());
        output.extend((blocks.len() as u16).to_be_bytes());
        for block in blocks {
            output.extend(block);
        }
        output
    }

    fn font_block(names: &[&[u8]]) -> Vec<u8> {
        let mut body = vec![0; 4 + names.len() * 8];
        body[..2].copy_from_slice(&(names.len() as u16).to_be_bytes());
        for (index, name) in names.iter().enumerate() {
            let offset = (body.len() - 4) as u32;
            let entry = 4 + index * 8;
            body[entry..entry + 4].copy_from_slice(&offset.to_be_bytes());
            body.extend_from_slice(name);
            body.push(0);
        }
        block(b"fnl1", &body)
    }

    fn text_block(name: &[u8], font: u16, text: &[u16]) -> Vec<u8> {
        let mut body = vec![0; 0x6c];
        body[..3].copy_from_slice(&[3, 4, 211]);
        body[4..4 + name.len()].copy_from_slice(name);
        let len = if text.is_empty() {
            0
        } else {
            2 * (text.len() as u16 + 1)
        };
        body[0x44..0x46].copy_from_slice(&18u16.to_be_bytes());
        body[0x46..0x48].copy_from_slice(&len.to_be_bytes());
        body[0x4a..0x4c].copy_from_slice(&font.to_be_bytes());
        body[0x4c..0x4e].copy_from_slice(&[5, 2]);
        if !text.is_empty() {
            body[0x50..0x54].copy_from_slice(&0x74u32.to_be_bytes());
        }
        body[0x54..0x5c].copy_from_slice(&[1, 2, 3, 4, 101, 102, 103, 104]);
        for (i, value) in [12.0, 26.0, -0.25, 1.5].into_iter().enumerate() {
            put_float(&mut body, 0x5c + 4 * i, value);
        }
        if !text.is_empty() {
            for unit in text.iter().copied().chain(std::iter::once(0)) {
                body.extend_from_slice(&unit.to_be_bytes());
            }
        }
        block(b"txt1", &body)
    }

    fn text_layout_blocks() -> Vec<Vec<u8>> {
        let mut blocks = fixture().to_vec();
        blocks.insert(2, font_block(&[b"plain.brfnt", b"font\x90.brfnt"]));
        blocks.insert(5, text_block(b"First", 1, &[0x0041, 0x001a, 0xd801]));
        blocks.insert(7, text_block(b"Second", 0, &[]));
        blocks
    }

    #[test]
    fn rlyt_text_metadata_keeps_raw_fonts_and_authored_units_in_order() {
        let blocks = text_layout_blocks();
        let bytes = resource(&blocks);
        let panes = parse_text_panes(&bytes).unwrap();
        assert_eq!(panes.len(), 2);
        let first = &panes[0];
        assert_eq!(first.name, *b"First\0\0\0\0\0\0\0\0\0\0\0");
        assert_eq!(first.font_name, b"font\x90.brfnt");
        assert_eq!((first.font_index, first.material_index), (1, 0));
        assert_eq!(first.text, [0x0041, 0x001a, 0xd801]);
        assert_eq!((first.capacity, first.position, first.alignment), (8, 5, 2));
        assert_eq!(first.colors, [[1, 2, 3, 4], [101, 102, 103, 104]]);
        assert_eq!(first.font_size, [12.0, 26.0]);
        assert_eq!((first.character_spacing, first.line_spacing), (-0.25, 1.5));
        assert_eq!(panes[1].name, *b"Second\0\0\0\0\0\0\0\0\0\0");
        assert_eq!(panes[1].font_name, b"plain.brfnt");
        assert!(panes[1].text.is_empty());
        assert!(matches!(
            PictureLayout::parse(&bytes),
            Err(Error::UnsupportedSection { tag, .. }) if tag == *b"fnl1"
        ));
        let mut no_fonts = blocks;
        no_fonts.remove(2);
        assert!(matches!(
            PictureLayout::parse(&resource(&no_fonts)),
            Err(Error::UnsupportedSection { tag, .. }) if tag == *b"txt1"
        ));
        assert!(parse_text_panes(&resource(&fixture())).unwrap().is_empty());
        assert!(PictureLayout::parse(&resource(&fixture())).is_ok());
    }

    #[test]
    fn rlyt_text_metadata_checks_font_and_string_spans() {
        let mut blocks = text_layout_blocks();
        blocks[2][12..16].copy_from_slice(&0u32.to_be_bytes());
        assert!(matches!(
            parse_text_panes(&resource(&blocks)),
            Err(Error::MalformedSection { .. })
        ));
        let mut blocks = text_layout_blocks();
        blocks[2] = font_block(&[b"only font"]);
        assert!(matches!(
            parse_text_panes(&resource(&blocks)),
            Err(Error::InvalidFontIndex { index: 1, .. })
        ));
        let mut blocks = text_layout_blocks();
        blocks[5][0x50..0x52].copy_from_slice(&1u16.to_be_bytes());
        assert!(matches!(
            parse_text_panes(&resource(&blocks)),
            Err(Error::InvalidMaterialIndex { index: 1, .. })
        ));
        let mut blocks = text_layout_blocks();
        blocks[2] = font_block(&[b"unterminated"]);
        *blocks[2].last_mut().unwrap() = b'!';
        assert!(matches!(
            parse_text_panes(&resource(&blocks)),
            Err(Error::MalformedSection { .. })
        ));
        for (offset, value) in [
            (0x4c, 2u16),   // buffer cannot hold the text plus its terminator
            (0x4e, 7),      // incomplete UTF-16 unit
            (0x5a, 0),      // string overlaps the fixed header
            (0x5a, 0x75),   // unaligned text offset
            (0x5a, 0xfffe), // string runs past this section
            (0x7a, 0x1234), // missing terminator
        ] {
            let mut blocks = text_layout_blocks();
            blocks[5][offset..offset + 2].copy_from_slice(&value.to_be_bytes());
            assert!(matches!(
                parse_text_panes(&resource(&blocks)),
                Err(Error::MalformedSection { .. })
            ));
        }
    }

    fn group_block(name: &[u8], members: &[&[u8]]) -> Vec<u8> {
        let mut body = vec![0; 20 + members.len() * 16];
        body[..name.len()].copy_from_slice(name);
        body[16..18].copy_from_slice(&(members.len() as u16).to_be_bytes());
        for (i, member) in members.iter().enumerate() {
            let start = 20 + i * 16;
            body[start..start + member.len()].copy_from_slice(member);
        }
        block(b"grp1", &body)
    }

    #[test]
    fn rlyt_group_blocks_preserve_the_picture_layout() {
        let mut blocks = fixture().to_vec();
        blocks.extend([
            group_block(b"RootGroup", &[]),
            block(b"grs1", &[]),
            group_block(
                b"Group\x90\0ignored",
                &[b"ticket\0hidden", b"missing", b"root", b"ticket"],
            ),
            block(b"grs1", &[]),
            group_block(b"NestedGroup", &[b"ticket"]),
            block(b"gre1", &[]),
            group_block(b"EmptyGroup", &[b"missing"]),
            group_block(b"Group\x90", &[b"root"]),
            block(b"gre1", &[]),
        ]);
        let layout = PictureLayout::parse(&resource(&blocks)).expect("a grouped picture layout");
        assert_eq!(layout.panes.len(), 2);
        assert_eq!(layout.panes[1].parent, Some(0));
        assert!(layout.panes[1].picture.is_some());
        let members = layout.group_members(b"Group\x90").unwrap();
        assert_eq!(
            members,
            &[
                layout.panes[1].name,
                layout.panes[0].name,
                layout.panes[1].name
            ]
        );
        assert_eq!(layout.group_members(b"Group\x90\0extra"), Some(members));
        assert_eq!(layout.group_members(b"EmptyGroup"), Some([].as_slice()));
        assert_eq!(layout.group_members(b"NestedGroup"), None);
        assert_eq!(layout.group_members(b"RootGroup"), None);
    }

    #[test]
    fn rlyt_group_blocks_require_complete_members_and_balanced_scopes() {
        let mut truncated = group_block(b"BadCount", &[b"ticket"]);
        truncated[24..26].copy_from_slice(&2u16.to_be_bytes());
        let mut blocks = fixture().to_vec();
        blocks.extend([
            group_block(b"RootGroup", &[]),
            block(b"grs1", &[]),
            truncated,
            block(b"gre1", &[]),
        ]);
        assert!(matches!(
            PictureLayout::parse(&resource(&blocks)),
            Err(Error::MalformedSection { .. })
        ));
        for invalid in [
            vec![block(b"grs1", &[])],
            vec![block(b"gre1", &[])],
            vec![group_block(b"RootGroup", &[]), block(b"grs1", &[])],
            vec![
                group_block(b"RootGroup", &[]),
                block(b"grs1", &[]),
                block(b"grs1", &[]),
                block(b"gre1", &[]),
                block(b"gre1", &[]),
            ],
            vec![
                group_block(b"RootGroup", &[]),
                group_block(b"SecondRoot", &[]),
            ],
        ] {
            let mut blocks = fixture().to_vec();
            blocks.extend(invalid);
            assert!(matches!(
                PictureLayout::parse(&resource(&blocks)),
                Err(Error::InvalidHierarchy)
            ));
        }
    }

    fn put_float(bytes: &mut [u8], at: usize, value: f32) {
        bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
    }

    fn fixture() -> [Vec<u8>; 6] {
        let mut canvas = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        put_float(&mut canvas, 4, 320.0);
        put_float(&mut canvas, 8, 264.0);

        let mut table = vec![0; 72];
        table[1] = 1;
        table[4..8].copy_from_slice(&16u32.to_be_bytes());
        table[8..13].copy_from_slice(b"paper");

        let mut root = [0u8; 68];
        root[..3].copy_from_slice(&[3, 4, 128]);
        root[4..8].copy_from_slice(b"root");
        for (offset, value) in [(28, -20.0), (32, 10.0), (48, 90.0), (52, 1.0), (56, 1.0)] {
            put_float(&mut root, offset, value);
        }
        let mut pic = vec![0u8; 120];
        pic[..3].copy_from_slice(&[1, 4, 192]);
        pic[4..10].copy_from_slice(b"ticket");
        for (offset, value) in [
            (28, 8.0),
            (32, -6.0),
            (52, 1.0),
            (56, 1.0),
            (60, 12.0),
            (64, 8.0),
        ] {
            put_float(&mut pic, offset, value);
        }
        pic[68..84].copy_from_slice(&[32, 64, 128, 128].repeat(4));
        pic[86] = 1;
        for (i, value) in [1.0, 0.25, 0.0, 0.25, 1.0, 0.75, 0.0, 0.75]
            .into_iter()
            .enumerate()
        {
            put_float(&mut pic, 88 + 4 * i, value);
        }
        [
            block(b"lyt1", &canvas),
            block(b"mat1", &table),
            block(b"pan1", &root),
            block(b"pas1", &[]),
            block(b"pic1", &pic),
            block(b"pae1", &[]),
        ]
    }

    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };

    #[test]
    fn picture_resource_submits_composed_pose_uv_and_alpha() {
        let layout = PictureLayout::parse(&resource(&fixture())).unwrap();
        let mut words = [0; SHADING_WORDS];
        words[sh::TEX] = 17;
        let material = Material {
            shading: Shading(words),
            raster: Raster {
                cull: 0,
                blend: 0x18,
                zmode: 0,
                efb_alpha: true,
            },
        };
        let clip = Rect {
            x: 240,
            y: 210,
            w: 100,
            h: 80,
        };
        let mut out = Output::default();
        layout
            .append_to(&mut out, EFB, clip, &[material], 0.375)
            .unwrap();
        let [Cmd::Draw(draw)] = out.cmds.as_slice() else {
            panic!("expected one drawable picture");
        };
        assert_eq!(draw.scissor, clip);
        assert_eq!(draw.raster, material.raster);
        assert_eq!(out.shadings[draw.shading as usize].0, material.shading.0);
        assert_eq!(out.indices, [0, 1, 2, 0, 2, 3]);

        let positions = [
            [142.0, 120.0],
            [142.0, 108.0],
            [150.0, 108.0],
            [150.0, 120.0],
        ];
        let tex = [
            [1.0, 0.25, 1.0],
            [0.0, 0.25, 1.0],
            [0.0, 0.75, 1.0],
            [1.0, 0.75, 1.0],
        ];
        let alpha = (128.0 * 192.0 * 128.0) / (255.0 * 255.0 * 255.0);
        for ((vertex, [x, y]), uv) in out.vertices.iter().zip(positions).zip(tex) {
            assert!((vertex.pos[0] - (x / 160.0 - 1.0)).abs() < 1.0e-6);
            assert!((vertex.pos[1] - (y / 132.0 - 1.0)).abs() < 1.0e-6);
            assert_eq!(vertex.pos[2..], [0.375, 1.0]);
            assert_eq!(vertex.tex[0], uv);
            assert_eq!(
                vertex.color[0][..3],
                [32.0 / 255.0, 64.0 / 255.0, 128.0 / 255.0]
            );
            assert!((vertex.color[0][3] - alpha).abs() < 1.0e-6);
        }
    }

    #[test]
    fn uniform_rlyt_child_keeps_inherited_opacity_through_a_noninfluencing_pane() {
        let [canvas, table, root, begin, mut child, end] = fixture();
        let mut intermediate = [0u8; 68];
        intermediate[..3].copy_from_slice(&[1, 0, 96]);
        intermediate[4..10].copy_from_slice(b"middle");
        put_float(&mut intermediate, 52, 1.0);
        put_float(&mut intermediate, 56, 1.0);
        child[10] = 201; // Pane alpha, after the eight-byte block header.
        child[76..92].copy_from_slice(&[32, 64, 128, 201].repeat(4));
        let mut sibling = child.clone();
        sibling[12..18].copy_from_slice(b"direct");
        let bytes = resource(&[
            canvas,
            table,
            root,
            begin.clone(),
            block(b"bnd1", &intermediate),
            begin,
            child,
            end.clone(),
            sibling,
            end,
        ]);
        let layout = PictureLayout::parse(&bytes).unwrap();
        let mut output = Output::default();
        layout
            .append_to(
                &mut output,
                EFB,
                EFB,
                &[Material {
                    shading: Shading([0; SHADING_WORDS]),
                    raster: MATERIAL_RASTER,
                }],
                0.25,
            )
            .unwrap();
        assert_eq!(output.draw_ops, 2);
        for vertex in &output.vertices[..4] {
            // Incoming root 128, own alpha 201, source alpha 201.
            // The intermediate alpha 96 does not affect its children.
            assert_eq!(
                vertex.color[0],
                [32.0 / 255.0, 64.0 / 255.0, 128.0 / 255.0, 78.0 / 255.0]
            );
        }
        for vertex in &output.vertices[4..] {
            assert_eq!(
                vertex.color[0][3],
                201.0f32 / 255.0 * (201.0 / 255.0 * (128.0 / 255.0))
            );
        }
    }

    #[test]
    fn bounding_pane_requires_the_base_record_size() {
        let mut sections = fixture();
        sections[2][..4].copy_from_slice(b"bnd1");
        assert!(PictureLayout::parse(&resource(&sections)).is_ok());

        sections[2].push(0);
        let length = sections[2].len() as u32;
        sections[2][4..8].copy_from_slice(&length.to_be_bytes());
        assert!(matches!(
            PictureLayout::parse(&resource(&sections)),
            Err(Error::MalformedSection { .. })
        ));
    }

    #[test]
    fn window_content_only_uses_inflation_and_checks_frame_ranges() {
        let [canvas, table, _, _, picture, _] = fixture();
        let mut window = picture[8..8 + PANE_BYTES].to_vec();
        for value in [2.0f32, 3.0, 1.0, 4.0] {
            window.extend(value.to_be_bytes());
        }
        window.extend([0; 4]); // No frame records.
        window.extend(0x68u32.to_be_bytes());
        window.extend(0u32.to_be_bytes());
        window.extend(&picture[8 + PANE_BYTES..]);
        let resource_bytes =
            |window: &[u8]| resource(&[canvas.clone(), table.clone(), block(b"wnd1", window)]);
        let layout = PictureLayout::parse(&resource_bytes(&window)).unwrap();
        let mut out = Output::default();
        layout
            .append_to(
                &mut out,
                EFB,
                EFB,
                &[Material {
                    shading: Shading([0; SHADING_WORDS]),
                    raster: MATERIAL_RASTER,
                }],
                0.25,
            )
            .unwrap();
        assert_eq!(out.draw_ops, 1);
        for (vertex, [x, y]) in out.vertices.iter().zip([
            [160.0f32, 133.0],
            [177.0, 133.0],
            [177.0, 146.0],
            [160.0, 146.0],
        ]) {
            assert!((vertex.pos[0] - (x / 160.0 - 1.0)).abs() < 1e-6);
            assert!((vertex.pos[1] - (y / 132.0 - 1.0)).abs() < 1e-6);
            assert_eq!(vertex.pos[2..], [0.25, 1.0]);
            assert_eq!(vertex.color[0][3], 96.0 / 255.0);
        }

        window[0x54] = 1;
        window[0x5c..0x60].copy_from_slice(&0x9cu32.to_be_bytes());
        window.extend(0xa0u32.to_be_bytes());
        window.extend([0; 4]);
        assert!(PictureLayout::parse(&resource_bytes(&window)).is_ok());
        for (at, value) in [
            (0x58, 0x40u32),
            (0x5c, 0x80),
            (0x94, 0x9c),
            (0x94, 0xff_ff_ff_ff),
        ] {
            let mut bad = window.clone();
            bad[at..at + 4].copy_from_slice(&value.to_be_bytes());
            assert!(matches!(
                PictureLayout::parse(&resource_bytes(&bad)),
                Err(Error::MalformedSection { .. })
            ));
        }
        let mut bad = window.clone();
        bad[0x99] = 1;
        assert!(matches!(
            PictureLayout::parse(&resource_bytes(&bad)),
            Err(Error::InvalidMaterialIndex { index: 1, .. })
        ));
        let mut bad = window.clone();
        bad[0x9a] = 1;
        assert!(matches!(
            PictureLayout::parse(&resource_bytes(&bad)),
            Err(Error::UnsupportedFeature { .. })
        ));

        window[0x54] = 4;
        window.truncate(0x94);
        for at in [0xacu32, 0xb0, 0xb4, 0xb8] {
            window.extend(at.to_be_bytes());
        }
        for flip in [0, 1, 5, 3] {
            window.extend([0, 0, flip, 0]);
        }
        assert!(PictureLayout::parse(&resource_bytes(&window)).is_ok());
        let mut duplicate = window.clone();
        duplicate[0xa0..0xa4].copy_from_slice(&0xacu32.to_be_bytes());
        assert!(matches!(
            PictureLayout::parse(&resource_bytes(&duplicate)),
            Err(Error::MalformedSection { .. })
        ));
        let mut bad_flip = window;
        bad_flip[0xb2] = 6;
        assert!(matches!(
            PictureLayout::parse(&resource_bytes(&bad_flip)),
            Err(Error::UnsupportedFeature { .. })
        ));
    }

    #[test]
    fn malformed_or_unrepresentable_resources_are_rejected() {
        let whole = resource(&fixture());
        for len in 0..whole.len() {
            assert!(PictureLayout::parse(&whole[..len]).is_err());
        }
        let mut bad = fixture();
        bad[2][0..4].copy_from_slice(b"txt1");
        assert!(
            matches!(PictureLayout::parse(&resource(&bad)), Err(Error::UnsupportedSection { tag, .. }) if tag == *b"txt1")
        );
        let mut bad = fixture();
        put_float(&mut bad[4], 8 + 96, f32::NAN);
        assert!(matches!(
            PictureLayout::parse(&resource(&bad)),
            Err(Error::MalformedSection { .. })
        ));
        let mut bad = fixture();
        let mut picture = bad[4][8..96].to_vec();
        picture[86] = 0;
        bad[4] = block(b"pic1", &picture);
        assert!(matches!(
            PictureLayout::parse(&resource(&bad)),
            Err(Error::UnsupportedFeature { .. })
        ));
        let mut bad = fixture();
        put_float(&mut bad[2], 8 + 40, 20.0);
        assert!(matches!(
            PictureLayout::parse(&resource(&bad)),
            Err(Error::UnsupportedFeature { .. })
        ));
        let mut bad = fixture();
        bad[1][12..16].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(matches!(
            PictureLayout::parse(&resource(&bad)),
            Err(Error::MalformedSection { .. })
        ));
        assert!(matches!(
            PictureLayout::parse(&resource(&fixture()[..5])),
            Err(Error::InvalidHierarchy)
        ));
    }

    #[test]
    fn texture_directory_checks_string_offsets() {
        let mut sections = Vec::from(fixture());
        let mut texture = vec![0; 12];
        texture[1] = 1;
        texture[4..8].copy_from_slice(&8u32.to_be_bytes());
        texture.extend(b"paper.tpl\0");
        sections.insert(1, block(b"txl1", &texture));
        assert!(PictureLayout::parse(&resource(&sections)).is_ok());
        sections[1][12..16].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(matches!(
            PictureLayout::parse(&resource(&sections)),
            Err(Error::MalformedSection { .. })
        ));
    }

    fn explicit_material_fixture() -> Vec<Vec<u8>> {
        let mut sections = Vec::from(fixture());
        sections[1].resize(16 + 64, 0);
        sections[1][76..80].copy_from_slice(&0x0384_1101u32.to_be_bytes());
        sections[1].extend([
            0, 1, 0x1d, 6, // texture slot 1, repeat S, mirror T, nearest min/mag
            1, 4, 60, 0, // pass TEX0 through the identity matrix
            1, 1, 0, 0, // vertex color and alpha
            0xe4, 0, 0, 0, // identity swap table 0
            0, 4, 0, 0, 0x8f, 0xfa, 0, 1, 0x47, 0x75, 0, 1, 0, 0, 0, 0, 0x77, 0, 0,
            0, // always pass alpha test
            1, 4, 5, 15, // source alpha blend, inactive logic function
        ]);
        let size = sections[1].len() as u32;
        sections[1][4..8].copy_from_slice(&size.to_be_bytes());
        let mut textures = b"\0\x02\0\0\0\0\0\x10\0\0\0\0\0\0\0\x19\0\0\0\0".to_vec();
        textures.extend(b"fake.tpl\0paper.tpl\0");
        sections.insert(1, block(b"txl1", &textures));
        sections
    }

    const MATERIAL_RASTER: Raster = Raster {
        blend: 0x18,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };

    fn version_10(mut bytes: Vec<u8>) -> Vec<u8> {
        bytes[7] = 10;
        bytes
    }

    fn picture_positions(layout: &PictureLayout, materials: &[Material]) -> Vec<String> {
        let mut out = Output::default();
        layout
            .append_to(&mut out, EFB, EFB, materials, 0.5)
            .unwrap();
        out.vertices
            .iter()
            .map(|vertex| format!("{:?}", vertex.pos))
            .collect()
    }

    fn paper(_: u16, _: &[u8]) -> Option<TextureBinding> {
        Some(TextureBinding {
            id: 24,
            width: 8,
            height: 8,
        })
    }

    #[test]
    fn version_10_skips_game_data_and_draws_text_layouts_only_on_request() {
        let plain = explicit_material_fixture();
        let plain_layout = PictureLayout::parse(&resource(&plain)).unwrap();
        let plain_materials = plain_layout
            .resolve_materials(MATERIAL_RASTER, paper)
            .unwrap();

        let mut sections = plain.clone();
        // Pane flag bit 2: wide-screen location adjustment.
        sections[5][8] = 5;
        assert!(matches!(
            PictureLayout::parse(&resource(&sections)),
            Err(Error::UnsupportedFeature { .. })
        ));
        // A second material, textureless, which only the text uses.
        let record = sections[2][16..].to_vec();
        let mut table = vec![0, 2, 0, 0];
        table.extend(20u32.to_be_bytes());
        table.extend((20 + record.len() as u32).to_be_bytes());
        table.extend(record);
        table.extend([0; 64]);
        sections[2] = block(b"mat1", &table);
        let mut text = text_block(b"words", 0, &[65]);
        text[0x50..0x52].copy_from_slice(&1u16.to_be_bytes());
        sections.insert(6, block(b"usd1", &[0; 4]));
        sections.insert(7, text);
        sections.insert(2, font_block(&[b"font.brfnt"]));
        assert!(matches!(
            PictureLayout::parse(&resource(&sections)),
            Err(Error::UnsupportedSection { tag, .. }) if tag == *b"fnl1"
        ));

        let bytes = version_10(resource(&sections));
        assert_eq!(parse_text_panes(&bytes).unwrap().len(), 1);
        let mut layout = PictureLayout::parse(&bytes).unwrap();
        let materials = layout.resolve_materials(MATERIAL_RASTER, paper).unwrap();
        let mut out = Output::default();
        assert!(matches!(
            layout.append_to(&mut out, EFB, EFB, &materials, 0.5),
            Err(Error::UnsupportedFeature {
                feature: "text pane",
                ..
            })
        ));
        assert!(out.cmds.is_empty());
        layout.omit_text();
        assert_eq!(
            picture_positions(&layout, &materials),
            picture_positions(&plain_layout, &plain_materials)
        );
    }

    /// A 16 by 32 I4 sheet. A is 4 wide with a bearing of 1 and moves the pen
    /// by 6, B is 8 wide and moves it by 10, the stand-in is blank and moves by 2.
    fn test_font(gpu: &mut Gpu, sheet_format: u32) -> TextFont {
        let glyph = |left, width, bearing, advance| Glyph {
            sheet: 0,
            left,
            top: 1,
            bearing,
            width,
            advance,
        };
        let sheet = vec![0xff; texture::level_size(sheet_format, 16, 32)];
        FontData {
            metrics: FontMetrics {
                width: 10,
                height: 20,
                ascent: 16,
                baseline: 14,
                line_feed: 24,
                cell_height: 18,
            },
            sheet_format,
            sheet_size: [16, 32],
            sheets: vec![&sheet],
            glyphs: BTreeMap::from([(65, glyph(1, 4, 1, 6)), (66, glyph(6, 8, 0, 10))]),
            alternate: Some(glyph(15, 0, 0, 2)),
        }
        .upload(gpu)
        .unwrap()
    }

    fn text_run(text: &str, position: u8, alignment: u8) -> TextRun {
        TextRun {
            offset: 0,
            font: 0,
            material: 0,
            units: text.encode_utf16().collect(),
            capacity: 40,
            position,
            alignment,
            colors: [[10, 20, 30, 200], [40, 50, 60, 100]],
            font_size: [20.0, 20.0],
            character_spacing: 3.0,
            line_spacing: 5.0,
        }
    }

    /// Left and top of each glyph drawn in a pane whose origin is its corner.
    fn glyph_origins(run: &TextRun, size: [f32; 2]) -> Vec<[f32; 2]> {
        let font = test_font(&mut Gpu::default(), texture::I4);
        let place = TextPlacement {
            base_position: 0,
            size,
            colors: run.colors,
            alpha: 255,
            depth: 0.5,
        };
        let quads = run.quads(&font, &place).unwrap();
        quads.iter().map(|(_, quad)| quad.bounds[0]).collect()
    }

    #[test]
    fn text_places_glyphs_by_bearing_advance_and_baseline() {
        // Twice as wide as the font, as high: ascent 16 less baseline 14.
        let run = text_run("ABA", 0, 0);
        let wide = [200.0, 100.0];
        // A: 12 on, B: 20 on, 3 between characters.
        assert_eq!(
            glyph_origins(&run, wide),
            [[2.0, 2.0], [15.0, 2.0], [40.0, 2.0]]
        );
        let font = test_font(&mut Gpu::default(), texture::I4);
        let place = TextPlacement {
            base_position: 4,
            size: wide,
            colors: run.colors,
            alpha: 128,
            depth: 0.5,
        };
        let quads = run.quads(&font, &place).unwrap();
        let (sheet, quad) = &quads[1];
        assert_eq!(*sheet, 0);
        // The pane's origin is its center.
        assert_eq!(quad.bounds, [[-85.0, -48.0], [-69.0, -30.0]]);
        let (left, right) = (6.0 / 16.0, 14.0 / 16.0);
        let (top, bottom) = (1.0 / 32.0, 19.0 / 32.0);
        assert_eq!(
            quad.uv,
            [[left, top], [right, top], [right, bottom], [left, bottom]]
        );
        // Alpha 200 and 100 by 128, cut to a byte.
        let upper = [10.0, 20.0, 30.0, 100.0].map(|v| v / 255.0);
        let lower = [40.0, 50.0, 60.0, 50.0].map(|v| v / 255.0);
        assert_eq!(quad.color, [upper, upper, lower, lower]);
    }

    #[test]
    fn text_position_and_alignment_are_separate() {
        // "AB" is 12 + 3 + 20 = 35 wide and "A" 12. A line is 5 + 24 high, and
        // the line feed's area ends a font height, 20, below the second line.
        let size = [100.0, 89.0];
        let two =
            |position, alignment| glyph_origins(&text_run("AB\nA", position, alignment), size);
        assert_eq!(two(0, 0), [[2.0, 2.0], [15.0, 2.0], [2.0, 31.0]]);
        // Position 4: half of the 65 and 40 left over. Lines align alike.
        assert_eq!(two(4, 0), [[34.5, 22.0], [47.5, 22.0], [46.0, 51.0]]);
        // Authored alignment 1 to 3: left, center, right within the text.
        assert_eq!(two(4, 1)[2], [34.5, 51.0]);
        assert_eq!(two(4, 2)[2], [46.0, 51.0]);
        assert_eq!(two(4, 3)[2], [57.5, 51.0]);
        // Position 8 is right and bottom, 2 right and top.
        assert_eq!(two(8, 0)[2], [90.0, 71.0]);
        assert_eq!(two(2, 1)[2], [67.0, 31.0]);
    }

    #[test]
    fn text_breaks_before_the_character_that_does_not_fit() {
        let break_at = |text, width| {
            let origins = glyph_origins(&text_run(text, 0, 0), [width, 100.0]);
            origins.iter().map(|at| (at[0], at[1])).collect::<Vec<_>>()
        };
        // "AB" is 35 wide: exactly fitting text stays on its line.
        assert_eq!(
            break_at("ABA", 35.0),
            [(2.0, 2.0), (15.0, 2.0), (2.0, 31.0)]
        );
        assert_eq!(
            break_at("ABA", 34.0),
            [(2.0, 2.0), (0.0, 31.0), (2.0, 60.0)]
        );
        // A line keeps its first character even if that is too wide.
        assert_eq!(break_at("AB", 5.0), [(2.0, 2.0), (0.0, 31.0)]);
        // Tab stops are four font widths of 20 apart, without spacing after.
        assert_eq!(break_at("A\tA", 200.0), [(2.0, 2.0), (82.0, 2.0)]);
        // A missing character takes the stand-in's place: 3 + 4 + 3.
        assert_eq!(
            break_at("A?A", 200.0),
            [(2.0, 2.0), (15.0, 2.0), (24.0, 2.0)]
        );
    }

    #[test]
    fn text_refuses_tags_and_characters_without_a_glyph() {
        let mut font = test_font(&mut Gpu::default(), texture::I4);
        let place = TextPlacement {
            base_position: 0,
            size: [100.0; 2],
            colors: [[255; 4]; 2],
            alpha: 255,
            depth: 0.5,
        };
        let refused = |run: TextRun, font: &TextFont| match run.quads(font, &place) {
            Err(Error::UnsupportedFeature { feature, .. }) => feature,
            _ => panic!("drawn"),
        };
        assert_eq!(refused(text_run("A\u{1a}", 0, 0), &font), "text tag");
        font = TextFont::without_alternate(font);
        let feature = refused(text_run("A?", 0, 0), &font);
        assert_eq!(feature, "character the font lacks");
    }

    #[test]
    fn text_material_uses_only_the_first_two_registers() {
        let words = |format, registers| {
            let font = test_font(&mut Gpu::default(), format);
            let materials = font.materials(registers, MATERIAL_RASTER);
            assert_eq!(materials[0].raster.blend, 0xf4b9);
            materials[0].shading.0
        };
        let plain = [[0; 4], [255; 4]];
        let intensity = words(texture::I4, plain);
        assert_eq!(intensity[sh::GENMODE], 0x11);
        assert_eq!(intensity[sh::TREF], 0x40);
        assert_eq!(intensity[sh::ENV..sh::ENV + 2], [0x8_fffa, 0x8_f2f0]);
        assert_eq!(intensity[sh::SAMPLER], 0x90);
        assert_eq!(intensity[sh::TEX_SIZE], 0x20_0010);
        let color = words(texture::RGB5A3, plain);
        assert_eq!(color[sh::ENV..sh::ENV + 2], [0x8_f8af, 0x8_f2f0]);
        // Registers are cut to bytes: these are the plain ones still.
        let wide = words(texture::I4, [[-5, 0, -1, 0], [255, 900, 256, 255]]);
        assert_eq!(wide, intensity);
        let mapped = words(texture::I4, [[1, 2, 3, 4], [5, 6, 7, 8]]);
        assert_eq!(mapped[sh::GENMODE], 0x411);
        assert_eq!(mapped[sh::TREF], 0x3c0);
        assert_eq!(
            mapped[sh::ENV..sh::ENV + 4],
            [0x8_248f, 0x8_2a70, 0x8_f0af, 0x8_e2f0]
        );
        assert_eq!(
            mapped[sh::TEV_COLOR + 2..sh::TEV_COLOR + 6],
            [0x4001, 0x2003, 0x8005, 0x6007]
        );
    }

    #[test]
    fn layouts_draw_their_text_with_the_fonts_given() {
        let mut sections = explicit_material_fixture();
        sections[2][36..44].copy_from_slice(&[0; 8]);
        sections[2][44..52].copy_from_slice(&[0, 255, 0, 255, 0, 255, 0, 255]);
        let mut words = text_block(b"words", 0, &[65, 66]);
        put_float(&mut words, 60, 1.0);
        put_float(&mut words, 64, 1.0);
        sections.insert(6, words);
        sections.insert(2, font_block(&[b"font.brfnt"]));
        let mut layout = PictureLayout::parse(&version_10(resource(&sections))).unwrap();
        let materials = layout.resolve_materials(MATERIAL_RASTER, paper).unwrap();
        let mut gpu = Gpu::default();
        let mut fonts = BTreeMap::new();
        let draw = |layout: &PictureLayout, clip, fonts: &BTreeMap<_, _>| {
            let mut out = Output::default();
            layout
                .append_with_text(&mut out, EFB, EFB, &materials, 0.5, clip, fonts)
                .map(|()| out)
        };
        assert!(matches!(
            draw(&layout, None, &fonts),
            Err(Error::MissingFont(0))
        ));
        fonts.insert(0, test_font(&mut gpu, texture::I4));
        // The text pane of the fixture has no size: every glyph has a line.
        let count = |out: Output| out.vertices.len() / 4;
        assert_eq!(count(draw(&layout, None, &fonts).unwrap()), 3);
        assert!(layout
            .append_to(&mut Output::default(), EFB, EFB, &materials, 0.5)
            .is_err());

        // Strings end at a zero unit and at the authored capacity.
        assert_eq!(layout.set_text(b"words", &[65, 0, 65]), Some(1));
        assert_eq!(count(draw(&layout, None, &fonts).unwrap()), 2);
        assert_eq!(layout.set_text(b"words", &[65; 30]), Some(8));
        assert_eq!(layout.set_text(b"none", &[65]), None);
        assert_eq!(layout.set_text(b"words", &[]), Some(0));
        assert_eq!(count(draw(&layout, None, &BTreeMap::new()).unwrap()), 1);

        // C0's red. The picture and the text would each own an instance of
        // the material, so a clip cannot say which one it changes.
        layout.set_text(b"words", &[65]);
        let clip = PictureAnimation::parse(&material_clip(
            10,
            &[(b"paper", &[(b"RLMC", &[(0, 4, 77.0)])])],
        ))
        .unwrap();
        let clip = AnimationFrame {
            animation: &clip,
            frame: 0.0,
        };
        assert!(matches!(
            draw(&layout, Some(clip), &fonts),
            Err(Error::AmbiguousAnimationMaterial(_))
        ));
        sections.retain(|section| !section.starts_with(b"pic1"));
        let layout = PictureLayout::parse(&version_10(resource(&sections))).unwrap();
        let out = draw(&layout, Some(clip), &fonts).unwrap();
        // One for each of the two letters.
        let [Cmd::Draw(command), Cmd::Draw(_)] = out.cmds.as_slice() else {
            panic!("expected two draws, got {}", out.cmds.len());
        };
        let shading = out.shadings[command.shading as usize];
        assert_eq!(shading.0[sh::TEV_COLOR + 2] & 0x7ff, 77);
    }

    #[test]
    fn clips_recolor_text() {
        let colors = [[1, 2, 3, 4], [5, 6, 7, 8]];
        assert_eq!(text_colors(colors, None), Some(colors));
        let mut corners = [[None; 4]; 4];
        corners[0][0] = Some(9);
        corners[1][0] = Some(9);
        corners[3][2] = Some(10);
        let expected = [[9, 2, 3, 4], [5, 6, 10, 8]];
        assert_eq!(text_colors(colors, Some(corners)), Some(expected));
        corners[1][0] = Some(8);
        assert_eq!(text_colors(colors, Some(corners)), None);
    }

    #[test]
    fn location_adjustment_scales_flagged_panes_and_keeps_their_position() {
        let positions = |flags: u8, scale_x: f32, adjust: Option<[f32; 2]>| {
            let mut sections = explicit_material_fixture();
            // The root pane is turned by 90 degrees and has the picture as a child.
            sections[3][8] = flags;
            put_float(&mut sections[3], 60, scale_x);
            let mut layout = PictureLayout::parse(&version_10(resource(&sections))).unwrap();
            if let Some(scale) = adjust {
                layout.set_location_adjust(scale);
            }
            let materials = layout.resolve_materials(MATERIAL_RASTER, paper).unwrap();
            picture_positions(&layout, &materials)
        };
        let half = Some([0.5, 1.0]);
        assert_eq!(positions(7, 1.0, half), positions(3, 0.5, None));
        assert_eq!(positions(7, 1.0, None), positions(3, 1.0, None));
        assert_eq!(positions(3, 1.0, half), positions(3, 1.0, None));
        assert_ne!(positions(7, 1.0, half), positions(3, 1.0, None));
    }

    #[test]
    fn version_10_material_without_stages_uses_the_default_combiner() {
        let mut sections = explicit_material_fixture();
        let record = &mut sections[2];
        record[36..44].copy_from_slice(&[0, 1, 0, 2, 0, 3, 0, 4]);
        record[44..52].copy_from_slice(&[0, 5, 0, 6, 0, 7, 0, 8]);
        record[76..80].copy_from_slice(&0x0380_1101u32.to_be_bytes());
        record.drain(96..112);
        let size = record.len() as u32;
        record[4..8].copy_from_slice(&size.to_be_bytes());

        let old = PictureLayout::parse(&resource(&sections)).unwrap();
        assert!(matches!(
            old.resolve_materials(MATERIAL_RASTER, paper),
            Err(Error::UnsupportedFeature { .. })
        ));

        let layout = PictureLayout::parse(&version_10(resource(&sections))).unwrap();
        let materials = layout.resolve_materials(MATERIAL_RASTER, paper).unwrap();
        let words = materials[0].shading.0;
        assert_eq!(words[sh::GENMODE], 0x411);
        // The first stage has no raster color: GX channel 7.
        assert_eq!(words[sh::TREF], 0x3c0);
        assert_eq!(
            words[sh::ENV..sh::ENV + 4],
            [0x8_248f, 0x8_2a70, 0x8_f0af, 0x8_e2f0]
        );
        assert_eq!(
            words[sh::TEV_COLOR + 2..sh::TEV_COLOR + 6],
            [0x4001, 0x2003, 0x8005, 0x6007]
        );
    }

    /// The fixture picture with another material record after its header.
    fn with_material(flags: u32, payload: &[&[u8]]) -> Vec<Vec<u8>> {
        let mut sections = explicit_material_fixture();
        let table = &mut sections[2];
        table.truncate(80);
        table[76..80].copy_from_slice(&flags.to_be_bytes());
        table.extend(payload.concat());
        let size = table.len() as u32;
        table[4..8].copy_from_slice(&size.to_be_bytes());
        sections
    }

    fn floats(values: &[f32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    fn drawn(layout: &PictureLayout, materials: &[Material]) -> Output {
        let mut out = Output::default();
        layout
            .append_to(&mut out, EFB, EFB, materials, 0.5)
            .unwrap();
        out
    }

    #[test]
    fn version_10_null_panes_may_have_a_negative_size() {
        let mut sections = Vec::from(fixture());
        put_float(&mut sections[2], 8 + 60, -4.0);
        assert!(PictureLayout::parse(&resource(&sections)).is_err());
        assert!(PictureLayout::parse(&version_10(resource(&sections))).is_ok());
        put_float(&mut sections[4], 8 + 60, -4.0);
        assert!(PictureLayout::parse(&version_10(resource(&sections))).is_err());
    }

    #[test]
    fn version_10_window_content_needs_no_texture() {
        // Raster channels and a register color, no texture and no stage.
        let mut sections =
            with_material(1 << 25 | 1 << 27, &[&[1, 1, 0, 0], &[255, 255, 255, 255]]);
        let picture = sections[5].clone();
        let mut window = picture[8..8 + PANE_BYTES].to_vec();
        window.extend([0; 20]); // No inflation and no frame records.
        window.extend(0x68u32.to_be_bytes());
        window.extend([0; 4]);
        window.extend(&picture[8 + PANE_BYTES..8 + PANE_BYTES + 20]);
        let uv_count = window.len() - 2;
        window[uv_count] = 0;
        sections[5] = block(b"wnd1", &window);
        assert!(PictureLayout::parse(&resource(&sections)).is_err());

        let layout = PictureLayout::parse(&version_10(resource(&sections))).unwrap();
        let materials = layout
            .resolve_materials(MATERIAL_RASTER, |_, _| None)
            .unwrap();
        let words = materials[0].shading.0;
        // One stage, C1 times vertex color in both lanes.
        assert_eq!(words[sh::GENMODE], 0x10);
        assert_eq!(words[sh::TREF], 0);
        assert_eq!(words[sh::ENV..sh::ENV + 2], [0x8_f4af, 0x8_eaf0]);
        assert_eq!(drawn(&layout, &materials).draw_ops, 1);
    }

    fn two_texture_sections() -> Vec<Vec<u8>> {
        let flags = 2 | 2 << 4 | 2 << 8 | 2 << 18 | 1 << 25 | 1 << 27;
        with_material(
            flags,
            &[
                &[0, 1, 0, 0, 0, 0, 0, 0],
                &floats(&[0.0, 0.0, 0.0, 1.0, 1.0]),
                &floats(&[0.25, 0.0, 0.0, 1.0, 1.0]),
                &[1, 4, 30, 0, 1, 4, 33, 0],
                &[1, 1, 0, 0],
                &[255; 4],
                &[
                    0, 4, 0, 0, 0x42, 0xf8, 0, 0x61, 0x77, 0x77, 0, 0xe1, 0, 0, 0, 0,
                ],
                &[
                    1, 4, 1, 0, 0x0f, 0xf8, 0, 0x61, 0x57, 0x74, 0, 1, 0, 0, 0, 0,
                ],
            ],
        )
    }

    fn two_sizes(slot: u16, _: &[u8]) -> Option<TextureBinding> {
        let (width, height) = if slot == 1 { (8, 8) } else { (16, 32) };
        Some(TextureBinding {
            id: 24 + u32::from(slot),
            width,
            height,
        })
    }

    #[test]
    fn version_10_binds_two_textures_with_their_own_coordinates() {
        let bytes = resource(&two_texture_sections());
        assert!(PictureLayout::parse(&bytes)
            .unwrap()
            .resolve_materials(MATERIAL_RASTER, two_sizes)
            .is_err());
        let layout = PictureLayout::parse(&version_10(bytes)).unwrap();
        let materials = layout
            .resolve_materials(MATERIAL_RASTER, two_sizes)
            .unwrap();
        let words = materials[0].shading.0;
        assert_eq!(words[sh::GENMODE], 0x412);
        assert_eq!(words[sh::TREF], 0x4_9040);
        assert_eq!(
            words[sh::ENV..sh::ENV + 4],
            [0x8_248f, 0x8_fff0, 0x8_f08f, 0x8_f670]
        );
        assert_eq!(words[sh::KSEL] >> 4, 0x3_38c0 >> 4);
        assert_eq!(words[sh::TEX..sh::TEX + 3], [25, 24, NO_TEXTURE]);
        assert_eq!(words[sh::SU_SIZE..sh::SU_SIZE + 2], [0x8_0008, 0x20_0010]);

        let out = drawn(&layout, &materials);
        assert_eq!(out.vertices.len(), 4);
        for vertex in &out.vertices {
            assert!((vertex.tex[1][0] - vertex.tex[0][0] - 0.25).abs() < 1e-6);
            assert_eq!(vertex.tex[1][1..], vertex.tex[0][1..]);
        }

        // A stage may not read a map or a coordinate the material lacks, nor
        // use indirect textures.
        let stages = 80 + 8 + 40 + 8 + 8;
        for (at, value) in [(0, 2), (2, 2), (13, 8), (14, 1)] {
            let mut sections = two_texture_sections();
            sections[2][stages + at] = value;
            assert!(matches!(
                PictureLayout::parse(&version_10(resource(&sections)))
                    .unwrap()
                    .resolve_materials(MATERIAL_RASTER, two_sizes),
                Err(Error::UnsupportedFeature {
                    feature: "material TEV stage",
                    ..
                })
            ));
        }
    }

    #[test]
    fn texture_transform_turns_by_any_angle_in_version_10_only() {
        let turned = |angle, any| texture_srt_transform([0.0, 0.0, angle, 1.0, 1.0], any);
        assert!(turned(45.0, false).is_none());
        let [none, eighth, quarter] = [0.0, 45.0, 90.0].map(|angle| turned(angle, true).unwrap());
        for row in 0..2 {
            for column in 0..2 {
                let expected = (none[row][column] + quarter[row][column]) * 0.5f32.sqrt();
                assert!((eighth[row][column] - expected).abs() < 1e-4);
            }
            // The center stays put.
            let [a, b, t] = eighth[row];
            assert!((a * 0.5 + b * 0.5 + t - 0.5).abs() < 1e-6);
        }
    }

    type TestTarget = (u8, u8, f32);
    type TestMaterial<'a> = (&'a [u8], &'a [(&'a [u8; 4], &'a [TestTarget])]);

    /// A clip of one-key material tracks: slot, element, and value.
    fn material_clip(version: u8, contents: &[TestMaterial<'_>]) -> Vec<u8> {
        /// Records behind a table of offsets, which count from `base` bytes
        /// before the table.
        fn table(base: usize, records: &[Vec<u8>]) -> Vec<u8> {
            let mut at = base + records.len() * 4;
            let mut out = Vec::new();
            for record in records {
                out.extend((at as u32).to_be_bytes());
                at += record.len();
            }
            out.extend(records.concat());
            out
        }
        let contents: Vec<_> = contents
            .iter()
            .map(|(name, kinds)| {
                let kinds: Vec<_> = kinds
                    .iter()
                    .map(|(kind, targets)| {
                        let pattern = **kind == *b"RLTP";
                        let targets: Vec<_> = targets
                            .iter()
                            .map(|&(slot, element, value)| {
                                let curve = if pattern { 1 } else { 2 };
                                let mut out = vec![slot, element, curve, 0, 0, 1, 0, 0];
                                out.extend(12u32.to_be_bytes());
                                out.extend(0f32.to_be_bytes());
                                if pattern {
                                    out.extend((value as u16).to_be_bytes());
                                    out.extend([0; 2]);
                                } else {
                                    out.extend(floats(&[value, 0.0]));
                                }
                                out
                            })
                            .collect();
                        let mut out = kind.to_vec();
                        out.extend([targets.len() as u8, 0, 0, 0]);
                        out.extend(table(8, &targets));
                        out
                    })
                    .collect();
                let mut out = name.to_vec();
                out.resize(20, 0);
                out.extend([kinds.len() as u8, 1, 0, 0]);
                out.extend(table(24, &kinds));
                out
            })
            .collect();
        // Two image names, if any track is a pattern.
        let patterns = contents
            .iter()
            .any(|content| content.windows(4).any(|tag| tag == b"RLTP"));
        let names = if patterns {
            [
                &8u32.to_be_bytes()[..],
                &14u32.to_be_bytes(),
                b"a.tpl\0b.tpl\0",
            ]
            .concat()
        } else {
            Vec::new()
        };
        let mut body = vec![0, 10, 0, 0, 0, 2 * u8::from(patterns), 0];
        body.push(contents.len() as u8);
        body.extend((20 + names.len() as u32).to_be_bytes());
        body.extend(&names);
        body.extend(table(20 + names.len(), &contents));
        let body = block(b"pai1", &body);
        let mut file = b"RLAN\xfe\xff\0".to_vec();
        file.push(version);
        file.extend((16 + body.len() as u32).to_be_bytes());
        file.extend([0, 16, 0, 1]);
        file.extend(body);
        file
    }

    #[test]
    fn version_10_clips_animate_several_materials_in_several_ways() {
        let paper: TestMaterial<'_> = (
            b"paper",
            &[
                // Slot 5 and map 3 do not exist: the library skips them.
                (b"RLTS", &[(1, 2, 90.0), (5, 0, 9.0)]),
                (b"RLTP", &[(1, 0, 1.0), (3, 0, 0.0)]),
                (b"RLMC", &[(0, 5, 300.0), (0, 9, 5000.0), (0, 31, 70.0)]),
                (b"RLIM", &[(0, 0, 1.0)]),
            ],
        );
        let other: TestMaterial<'_> =
            (b"other", &[(b"RLMC", &[(0, 12, -5000.0)])]);
        assert!(PictureAnimation::parse(&material_clip(8, &[paper])).is_err());
        assert!(PictureAnimation::parse(&material_clip(8, &[other])).is_err());
        assert!(matches!(
            PictureAnimation::parse(&material_clip(10, &[paper, paper])),
            Err(Error::AmbiguousAnimationMaterial(_))
        ));
        let clip = PictureAnimation::parse(&material_clip(10, &[paper, other])).unwrap();

        // A second picture draws with a second material.
        let mut sections = two_texture_sections();
        let record = sections[2][16..].to_vec();
        let mut table = vec![0, 2, 0, 0];
        table.extend(20u32.to_be_bytes());
        table.extend((20 + record.len() as u32).to_be_bytes());
        table.extend(&record);
        table.extend(b"other\0");
        table.extend(&record[6..]);
        sections[2] = block(b"mat1", &table);
        let mut second = sections[5].clone();
        second[12..18].copy_from_slice(b"second");
        second[8 + 85] = 1;
        sections.insert(6, second);
        sections.extend([
            group_block(b"RootGroup", &[]),
            block(b"grs1", &[]),
            group_block(b"First", &[b"ticket"]),
            group_block(b"Second", &[b"second"]),
            block(b"gre1", &[]),
        ]);
        let layout = PictureLayout::parse(&version_10(resource(&sections))).unwrap();
        let materials = layout
            .resolve_materials(MATERIAL_RASTER, two_sizes)
            .unwrap();
        let images = [(40, 64), (41, 128)].map(|(id, width)| TextureBinding {
            id,
            width,
            height: 8,
        });
        let pattern = BoundTexturePattern {
            images: images.to_vec(),
        };
        let frame = |pattern| PictureFrame {
            sample: AnimationFrame {
                animation: &clip,
                frame: 3.0,
            },
            group: None,
            more: &[],
            pattern,
        };
        assert!(matches!(
            layout.animated_materials(&frame(None), &materials),
            Err(Error::UnboundAnimationPattern)
        ));
        let animated = layout
            .animated_materials(&frame(Some(&pattern)), &materials)
            .unwrap();
        assert_eq!(animated.len(), 2);
        let words = animated[&0].material.shading.0;
        // Only map 1 changes, and with it the scale of its coordinate.
        assert_eq!(words[sh::TEX..sh::TEX + 2], [25, 41]);
        assert_eq!(words[sh::SU_SIZE..sh::SU_SIZE + 2], [0x8_0008, 0x8_0080]);
        assert_eq!(words[sh::TEV_COLOR + 3] >> 12, 300); // C0 green
        assert_eq!(words[sh::TEV_COLOR + 5] >> 12, 1023); // C1 green, clamped
        assert_eq!(words[sh::TEV_KONST + 6] >> 12 & 0xff, 70); // K3 alpha
        assert_eq!(
            animated[&0].texgens.rows[1],
            texture_srt_transform([0.25, 0.0, 90.0, 1.0, 1.0], true)
        );
        let words = animated[&1].material.shading.0;
        assert_eq!(words[sh::TEX..sh::TEX + 2], [25, 24]);
        assert_eq!(words[sh::TEV_COLOR + 6] & 0x7ff, 0x400); // C2 red, clamped

        let mut out = Output::default();
        let frame = frame(Some(&pattern));
        layout
            .append_frame(&mut out, EFB, EFB, &materials, 0.5, Some(frame), None)
            .unwrap();
        assert_eq!(out.vertices.len(), 8);
        assert_ne!(out.vertices[0].tex[1], out.vertices[4].tex[1]);

        // The same tracks in two clips playing together draw the same.
        let [first, second] =
            [paper, other].map(|m| PictureAnimation::parse(&material_clip(10, &[m])).unwrap());
        let playing = |animation, group| GroupClip {
            clip: AnimationFrame {
                animation,
                frame: 3.0,
            },
            group,
        };
        let together = |group, more: &[GroupClip<'_>]| {
            let mut out = Output::default();
            let frame = PictureFrame {
                sample: playing(&first, None).clip,
                group,
                more,
                pattern: Some(&pattern),
            };
            layout
                .append_frame(&mut out, EFB, EFB, &materials, 0.5, Some(frame), None)
                .map(|()| out.digest())
        };
        let later = playing(&second, None);
        assert_eq!(together(None, &[later]), Ok(out.digest()));
        assert_ne!(together(None, &[]), Ok(out.digest()));
        assert!(matches!(
            together(None, &[later, later]),
            Err(Error::AmbiguousAnimationMaterial(_))
        ));
        // On the group of its own picture a clip draws the same, on another
        // group it does nothing.
        let own = playing(&second, Some(b"Second"));
        assert_eq!(together(Some(b"First"), &[own]), Ok(out.digest()));
        let other = playing(&second, Some(b"First"));
        assert_eq!(together(None, &[other]), together(None, &[]));
        assert!(matches!(
            together(Some(b"Third"), &[]),
            Err(Error::MissingPaneGroup(_))
        ));
    }

    #[test]
    fn version_10_clips_animate_window_materials_but_not_shared_ones() {
        let clip = PictureAnimation::parse(&material_clip(
            10,
            &[(b"paper", &[(b"RLMC", &[(0, 8, 12.0)])])],
        ))
        .unwrap();
        let mut sections = two_texture_sections();
        let picture = sections[5].clone();
        let mut window = picture[8..8 + PANE_BYTES].to_vec();
        window.extend([0; 20]);
        window.extend(0x68u32.to_be_bytes());
        window.extend([0; 4]);
        window.extend(&picture[8 + PANE_BYTES..]);
        let frame = PictureFrame {
            sample: AnimationFrame {
                animation: &clip,
                frame: 0.0,
            },
            group: None,
            more: &[],
            pattern: None,
        };
        let animated = |sections: &[Vec<u8>]| {
            let layout = PictureLayout::parse(&version_10(resource(sections))).unwrap();
            let materials = layout
                .resolve_materials(MATERIAL_RASTER, two_sizes)
                .unwrap();
            layout.animated_materials(&frame, &materials)
        };
        sections[5] = block(b"wnd1", &window);
        let words = animated(&sections).unwrap()[&0].material.shading.0;
        assert_eq!(words[sh::TEV_COLOR + 4] & 0x7ff, 12);

        // Content and frame hold an instance each. Which one a clip changes
        // depends on the search order, so this is refused.
        window[0x54] = 1;
        window[0x5c..0x60].copy_from_slice(&0x9cu32.to_be_bytes());
        window.extend(0xa0u32.to_be_bytes());
        window.extend([0; 4]);
        sections[5] = block(b"wnd1", &window);
        assert!(matches!(
            animated(&sections),
            Err(Error::AmbiguousAnimationMaterial(_))
        ));
    }

    #[test]
    #[ignore = "needs an extracted game in NSMBW_EXTRACT"]
    fn version_10_layouts_and_animations_of_the_game_read() {
        fn walk(folder: &std::path::Path, seen: &mut [usize; 7]) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, seen);
                } else if path.extension().is_some_and(|e| e == "arc") {
                    read(std::fs::read(&path).unwrap(), seen);
                }
            }
        }
        fn read(data: Vec<u8>, seen: &mut [usize; 7]) {
            let data = u8_archive::unpack(data, 64 << 20).unwrap();
            let archive = u8_archive::Archive::parse(&data).unwrap();
            let mut drawable = Vec::new();
            let mut clips = Vec::new();
            for (path, start, size) in archive.files() {
                let bytes = &data[start as usize..][..size as usize];
                if bytes.get(6..8) != Some(&[0, 10]) {
                    continue;
                }
                let name = String::from_utf8_lossy(&path).into_owned();
                if name.ends_with(".brlyt") {
                    seen[0] += 1;
                    // Some layouts still need features the reader lacks: count them.
                    let Ok(layout) = PictureLayout::parse(bytes) else {
                        continue;
                    };
                    seen[5] += 1;
                    let timg = name.split_once("blyt/").map_or("", |(root, _)| root);
                    let timg = texture_resource_directory(timg.trim_end_matches('/').as_bytes());
                    let mut gpu = Gpu::default();
                    let resolved =
                        layout.resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, texture| {
                            archive.file_in(&timg, texture).unwrap()
                        });
                    seen[1] += usize::from(resolved.is_ok());
                    let stem = name.rsplit('/').next().unwrap();
                    drawable.push((stem.trim_end_matches(".brlyt").to_owned(), layout));
                } else if name.ends_with(".brlan") {
                    seen[2] += 1;
                    if let Ok(clip) = PictureAnimation::parse(bytes) {
                        seen[3] += 1;
                        clips.push((name.rsplit('/').next().unwrap().to_owned(), clip));
                    }
                }
            }
            seen[4] += 1;
            // A clip is named after its layout.
            for (name, clip) in clips {
                let layout = drawable
                    .iter()
                    .filter(|(stem, _)| name.starts_with(stem.as_str()))
                    .max_by_key(|(stem, _)| stem.len());
                let Some((_, layout)) = layout else {
                    println!("{name}: no layout");
                    continue;
                };
                let frame = f32::from(clip.frame_count()) / 2.0;
                let applied = clip
                    .sample(frame, &layout.panes)
                    .and_then(|_| clip.sample_materials(frame, layout));
                match applied {
                    Ok(_) => seen[6] += 1,
                    Err(error) => println!("{name}: {error:?}"),
                }
            }
        }
        let root = std::env::var_os("NSMBW_EXTRACT").expect("NSMBW_EXTRACT");
        let mut seen = [0; 7];
        walk(&std::path::Path::new(&root).join("DATA/files"), &mut seen);
        let [layouts, resolved, animations, parsed, archives, read, applied] = seen;
        println!("{read} of {layouts} version 10 layouts parse, {resolved} resolve all materials");
        println!("{parsed} of {animations} version 10 animations parse, {archives} archives");
        println!("{applied} of those apply to their layout");
        assert!(resolved > 0 && parsed > 0);
    }

    #[test]
    fn explicit_material_resolves_directory_slot_and_gx_state() {
        let layout = PictureLayout::parse(&resource(&explicit_material_fixture())).unwrap();
        let materials = layout
            .resolve_materials(MATERIAL_RASTER, |slot, name| {
                assert_eq!((slot, name), (1, b"paper.tpl".as_slice()));
                Some(TextureBinding {
                    id: 24,
                    width: 8,
                    height: 16,
                })
            })
            .unwrap();
        let [material] = materials.as_slice() else {
            panic!("expected one material");
        };
        let words = material.shading.0;
        assert_eq!(words[sh::GENMODE], 0x11);
        assert_eq!(words[sh::TREF], 0x40);
        assert_eq!(words[sh::ENV..sh::ENV + 2], [0x8_f8af, 0x8_f2f0]);
        assert_eq!(words[sh::KSEL..sh::KSEL + 2], [4, 14]);
        assert_eq!(
            words[sh::TEX..sh::TEX + 8],
            [
                24, NO_TEXTURE, NO_TEXTURE, NO_TEXTURE, NO_TEXTURE, NO_TEXTURE, NO_TEXTURE,
                NO_TEXTURE
            ]
        );
        assert_eq!(words[sh::SAMPLER], 9);
        assert_eq!(words[sh::TEX_SIZE], 0x10_0008);
        assert_eq!(words[sh::SU_SIZE], 0x10_0008);
        assert_eq!(words[sh::ALPHA_TEST], 0x3f_0000);
        assert_eq!(words[sh::PE_CONTROL], 1);
        assert_eq!(material.raster.blend, 0xf4b9);
        assert_eq!(words[sh::BLEND], material.raster.blend);
        assert_eq!(material.raster.zmode, MATERIAL_RASTER.zmode);
    }

    #[test]
    fn material_register_channels_select_color_before_byte_opacity() {
        let color = Some([17, 131, 249, 190]);
        for (channels, authored, expected) in [
            ([0, 0], color, [17u8, 131, 249, 71]),
            ([0, 0], None, [255, 255, 255, 96]),
            ([0, 1], color, [17, 131, 249, 48]),
            ([0, 1], None, [255, 255, 255, 48]),
            ([1, 0], color, [32, 64, 128, 71]),
            ([1, 0], None, [32, 64, 128, 96]),
        ] {
            let mut sections = explicit_material_fixture();
            let material = &mut sections[2];
            material[88..90].copy_from_slice(&channels);
            if let Some(color) = authored {
                material[76] |= 8; // Material flag bit 27.
                material.splice(92..92, color);
                let len = material.len() as u32;
                material[4..8].copy_from_slice(&len.to_be_bytes());
            }
            let layout = PictureLayout::parse(&resource(&sections)).unwrap();
            let materials = layout
                .resolve_materials(MATERIAL_RASTER, |_, _| {
                    Some(TextureBinding {
                        id: 24,
                        width: 8,
                        height: 8,
                    })
                })
                .unwrap();
            let mut output = Output::default();
            layout
                .append_to(&mut output, EFB, EFB, &materials, 0.25)
                .unwrap();
            let color = expected.map(|u| f32::from(u) / 255.0);
            assert_eq!(output.vertices.len(), 4);
            assert!(output
                .vertices
                .iter()
                .all(|vertex| vertex.color[0] == color));
        }
    }

    #[test]
    fn material_channel_control_rejects_reserved_selectors_and_padding() {
        for channels in [[2, 0, 0, 0], [0, 2, 0, 0], [0, 1, 1, 0], [1, 0, 0, 1]] {
            let mut sections = explicit_material_fixture();
            sections[2][88..92].copy_from_slice(&channels);
            let layout = PictureLayout::parse(&resource(&sections)).unwrap();
            assert!(matches!(
                layout.resolve_materials(MATERIAL_RASTER, |_, _| unreachable!()),
                Err(Error::UnsupportedFeature {
                    feature: "material raster channel",
                    ..
                })
            ));
        }
    }

    #[test]
    fn authored_blend_modes_set_only_pe_equation_fields() {
        for (blend, expected) in [
            ([0, 7, 6, 4], 0x47dc),  // overwrite
            ([1, 6, 4, 15], 0xf69d), // dst alpha and src alpha
            ([3, 0, 0, 5], 0x581d),  // reverse subtract
        ] {
            let mut sections = explicit_material_fixture();
            sections[2][116..120].copy_from_slice(&blend);
            let layout = PictureLayout::parse(&resource(&sections)).unwrap();
            let raster = Raster {
                blend: 0xffff,
                ..MATERIAL_RASTER
            };
            let materials = layout
                .resolve_materials(raster, |_, _| {
                    Some(TextureBinding {
                        id: 24,
                        width: 8,
                        height: 8,
                    })
                })
                .unwrap();
            assert_eq!(materials[0].raster.blend, expected);
            assert_eq!(materials[0].shading.0[sh::BLEND], expected);
        }
    }

    #[test]
    fn two_explicit_stages_preserve_offset_then_raster_modulation() {
        let mut sections = explicit_material_fixture();
        let record = &mut sections[2];
        record[76..80].copy_from_slice(&0x0388_1101u32.to_be_bytes());
        record[44..52].copy_from_slice(&[0, 128, 0xff, 0xa0, 0, 128, 0, 0]);
        record[96..112]
            .copy_from_slice(&[0, 4, 0, 0, 0x8f, 0x4c, 0, 1, 0x77, 0x47, 0, 1, 0, 0, 0, 0]);
        record.splice(
            112..112,
            [
                0xff, 4, 0xff, 0, 0x0f, 0xfa, 0, 1, 0x07, 0x75, 0, 1, 0, 0, 0, 0,
            ],
        );
        let size = record.len() as u32;
        record[4..8].copy_from_slice(&size.to_be_bytes());
        let layout = PictureLayout::parse(&resource(&sections)).unwrap();
        let materials = layout
            .resolve_materials(MATERIAL_RASTER, |_, _| {
                Some(TextureBinding {
                    id: 24,
                    width: 8,
                    height: 8,
                })
            })
            .unwrap();
        let words = materials[0].shading.0;
        assert_eq!(words[sh::GENMODE], 0x411);
        assert_eq!(words[sh::TREF], 0x40);
        assert_eq!(
            words[sh::ENV..sh::ENV + 4],
            [0x8_f8c4, 0x8_ffc0, 0x8_f0af, 0x8_e2f0]
        );
        assert_eq!(
            words[sh::TEV_COLOR + 4..sh::TEV_COLOR + 6],
            [0x80, 0x7a_0080]
        );

        let mut gpu = Gpu::default();
        for (byte, value) in [(101, 0x4a), (112, 0), (119, 3), (124, 1)] {
            let mut bad = sections.clone();
            bad[2][byte] = value;
            let layout = PictureLayout::parse(&resource(&bad)).unwrap();
            assert!(matches!(
                layout.resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| {
                    panic!("unsupported two-stage material reached texture lookup")
                }),
                Err(Error::UnsupportedFeature { .. })
            ));
        }
        assert!(gpu.take_output().new_textures.is_empty());
    }

    #[test]
    fn optional_material_records_supply_sdk_defaults_independently() {
        let original = explicit_material_fixture();
        for present in 0..16 {
            let mut sections = original.clone();
            let record = &mut sections[2];
            let mut flags = 0x0004_0101u32; // One textured stage and texgen.
            let optional = [
                (1 << 25, [0, 0, 0, 0]), // Explicit register channels, default white.
                (1 << 12, [0xe4, 0xc5, 0xd1, 0xe2]),
                (1 << 23, [0x76, 0, 80, 0]),
                (1 << 24, [0, 1, 0, 15]),
            ];
            record.truncate(88);
            for (i, (flag, value)) in optional.into_iter().enumerate() {
                if i == 2 {
                    record.extend_from_slice(&original[2][96..112]);
                }
                if present & (1 << i) != 0 {
                    flags |= flag;
                    record.extend(value);
                }
            }
            record[76..80].copy_from_slice(&flags.to_be_bytes());
            let size = record.len() as u32;
            record[4..8].copy_from_slice(&size.to_be_bytes());
            let layout = PictureLayout::parse(&resource(&sections)).unwrap();
            let materials = layout
                .resolve_materials(MATERIAL_RASTER, |_, _| {
                    Some(TextureBinding {
                        id: 24,
                        width: 8,
                        height: 8,
                    })
                })
                .unwrap();
            assert_eq!(
                layout.materials[0].as_ref().unwrap().register_color,
                (present & 1 != 0).then_some(RegisterColor::Rgba([255; 4]))
            );
            let words = materials[0].shading.0;
            assert_eq!(words[sh::ENV..sh::ENV + 2], [0x8_f8af, 0x8_f2f0]);
            let swaps = if present & 2 != 0 {
                [4, 14, 5, 12, 1, 13, 2, 14]
            } else {
                [4, 14, 0, 12, 5, 13, 10, 14]
            };
            assert_eq!(words[sh::KSEL..sh::KSEL + 8], swaps);
            assert_eq!(
                words[sh::ALPHA_TEST],
                if present & 4 != 0 {
                    0x3e_0050
                } else {
                    0x3f_0000
                }
            );
            assert_eq!(
                words[sh::BLEND],
                if present & 8 != 0 { 0xf118 } else { 0xf4b9 }
            );
        }
    }

    #[test]
    fn authored_konst_modulation_resolves_registers_and_checks_selectors() {
        let mut sections = explicit_material_fixture();
        let record = &mut sections[2];
        record[60..76].copy_from_slice(&[
            11, 22, 33, 44, 55, 66, 77, 88, 99, 110, 121, 132, 143, 154, 165, 176,
        ]);
        record[101] = 0xfe; // Konst color factor, zero offset.
        record[103] = 0x71; // K2 RGB.
        record[105] = 0x76; // Konst alpha factor, zero offset.
        record[107] = 0xb9; // K3 green.
        let layout = PictureLayout::parse(&resource(&sections)).unwrap();
        let materials = layout
            .resolve_materials(MATERIAL_RASTER, |_, _| {
                Some(TextureBinding {
                    id: 24,
                    width: 8,
                    height: 8,
                })
            })
            .unwrap();
        let words = materials[0].shading.0;
        assert_eq!(words[sh::ENV..sh::ENV + 2], [0x8_f8ef, 0x8_f370]);
        assert_eq!(words[sh::KSEL], 0x2ee4);
        assert_eq!(
            words[sh::TEV_KONST..sh::TEV_KONST + 2],
            [0x82_c00b, 0x81_6021]
        );
        assert_eq!(
            words[sh::TEV_KONST + 6..sh::TEV_KONST + 8],
            [0x8b_008f, 0x89_a0a5]
        );

        let mut gpu = Gpu::default();
        for (byte, invalid) in [(103, 0x41), (107, 0x61)] {
            let mut sections = sections.clone();
            sections[2][byte] = invalid; // Reserved RGB 8 or alpha 12.
            let layout = PictureLayout::parse(&resource(&sections)).unwrap();
            assert!(matches!(
                layout.resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| {
                    panic!("reserved konst selector reached texture lookup")
                }),
                Err(Error::UnsupportedFeature { .. })
            ));
        }
        assert!(gpu.take_output().new_textures.is_empty());
    }

    #[test]
    fn animated_konst_selectors_patch_only_consumed_components() {
        for register in 0..4u8 {
            for (component, scalar, word, packed) in [
                (0, 16, 0, 0x80_0029),
                (1, 20, 1, 0x82_9000),
                (2, 24, 1, 0x80_0029),
                (3, 28, 0, 0x82_9000),
            ] {
                let baseline = KonstModulation {
                    rgb: Some(scalar + register),
                    alpha: None,
                    registers: [0x80_0000; 8],
                };
                let channel = 4 * register + component;
                let mut expected = baseline.registers;
                expected[2 * usize::from(register) + word] = packed;
                for (rgb, alpha, accepted) in [
                    (baseline.rgb, None, true),
                    (None, baseline.rgb, true),
                    (Some(12 + register), None, component < 3),
                    (Some(7), Some(0), false),
                ] {
                    let mut konst = KonstModulation {
                        rgb,
                        alpha,
                        ..baseline
                    };
                    assert_eq!(konst.set_animated_channel(channel, 41), accepted);
                    assert_eq!(
                        konst.registers,
                        if accepted {
                            expected
                        } else {
                            baseline.registers
                        }
                    );
                }
            }
        }
    }

    #[test]
    fn authored_tev_swap_tables_and_selectors_resolve_independently() {
        let mut sections = explicit_material_fixture();
        // BGRA lookup for table 3 and GARB for table 1.
        sections[2][92..96].copy_from_slice(&[0xe4, 0x8d, 0x1b, 0xc6]);
        sections[2][99] = 0x1a; // raster 1, texture 3
        let layout = PictureLayout::parse(&resource(&sections)).unwrap();
        let materials = layout
            .resolve_materials(MATERIAL_RASTER, |_, _| {
                Some(TextureBinding {
                    id: 24,
                    width: 8,
                    height: 8,
                })
            })
            .unwrap();
        let words = materials[0].shading.0;
        assert_eq!(words[sh::KSEL..sh::KSEL + 8], [4, 14, 13, 8, 11, 1, 6, 12]);
        assert_eq!(words[sh::ENV + 1], 0x8_f2fd);
    }

    #[test]
    fn static_texture_srt_transforms_picture_uvs_and_rejects_other_generators() {
        let mut sections = explicit_material_fixture();
        let record = &mut sections[2];
        record[79] |= 0x10;
        record[86] = 30;
        let srt = [0.125f32, 0.1875, 90.0, 0.5, 2.0];
        record.splice(84..84, srt.into_iter().flat_map(f32::to_be_bytes));
        let size = record.len() as u32;
        record[4..8].copy_from_slice(&size.to_be_bytes());
        let layout = PictureLayout::parse(&resource(&sections)).unwrap();
        let materials = layout
            .resolve_materials(MATERIAL_RASTER, |_, _| {
                Some(TextureBinding {
                    id: 24,
                    width: 8,
                    height: 8,
                })
            })
            .unwrap();
        let mut output = Output::default();
        layout
            .append_to(&mut output, EFB, EFB, &materials, 0.375)
            .unwrap();
        let expected = [
            [1.125, 0.9375, 1.0],
            [1.125, 0.4375, 1.0],
            [0.125, 0.4375, 1.0],
            [0.125, 0.9375, 1.0],
        ];
        assert_eq!(output.vertices.len(), 4);
        for (vertex, uv) in output.vertices.iter().zip(expected) {
            assert_eq!(vertex.tex[0], uv);
            assert_eq!(vertex.color[0][3], 48.0 / 255.0);
        }

        let mut gpu = Gpu::default();
        for (offset, bytes) in [
            (92, 45.0f32.to_be_bytes()),
            (96, f32::INFINITY.to_be_bytes()),
            (104, [1, 4, 33, 0]),
            (104, [1, 5, 30, 0]),
            (104, [0, 4, 30, 0]),
        ] {
            let mut bad = sections.clone();
            bad[2][offset..offset + bytes.len()].copy_from_slice(&bytes);
            let layout = PictureLayout::parse(&resource(&bad)).unwrap();
            assert!(matches!(
                layout.resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| {
                    panic!("unsupported generator reached the texture lookup")
                }),
                Err(Error::UnsupportedFeature { .. })
            ));
        }
        assert!(gpu.take_output().new_textures.is_empty());
        assert_eq!(gpu.textures.alloc_id(), 1);
    }

    #[test]
    fn textured_color_offset_checks_signed_register_before_upload() {
        let mut sections = explicit_material_fixture();
        sections[2][101] = 0x4a;
        sections[2][44..52].copy_from_slice(&[0xff, 0xe0, 0xff, 0xd0, 1, 0, 0, 47]);
        let binding = |_, _: &[u8]| {
            Some(TextureBinding {
                id: 24,
                width: 8,
                height: 8,
            })
        };
        let layout = PictureLayout::parse(&resource(&sections)).unwrap();
        let materials = layout.resolve_materials(MATERIAL_RASTER, binding).unwrap();
        let words = materials[0].shading.0;
        assert_eq!(words[sh::ENV..sh::ENV + 2], [0x8_f8a4, 0x8_f2f0]);
        assert_eq!(
            &words[sh::TEV_COLOR + 4..sh::TEV_COLOR + 6],
            &[0x2f_7e0, 0x7d_0100]
        );
        assert_eq!(words[sh::TEX], 24);

        let mut gpu = Gpu::default();
        for (offset, bytes) in [(44, &1024i16.to_be_bytes()[..]), (101, &[0x2a][..])] {
            let mut bad = sections.clone();
            bad[2][offset..offset + bytes.len()].copy_from_slice(bytes);
            let layout = PictureLayout::parse(&resource(&bad)).unwrap();
            assert!(matches!(
                layout.resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| {
                    panic!("unsupported TEV stage reached the texture lookup")
                }),
                Err(Error::UnsupportedFeature { .. })
            ));
        }
        assert!(gpu.take_output().new_textures.is_empty());
        assert_eq!(gpu.textures.alloc_id(), 1);

        sections[2][101] = 0xfa; // Ordinary modulation does not consume C1.
        let layout = PictureLayout::parse(&resource(&sections)).unwrap();
        let materials = layout.resolve_materials(MATERIAL_RASTER, binding).unwrap();
        assert_eq!(
            &materials[0].shading.0[sh::TEV_COLOR + 4..sh::TEV_COLOR + 6],
            &[0, 0]
        );
    }

    #[test]
    fn textureless_picture_preserves_resource_contract() {
        let mut sections = explicit_material_fixture();
        let material = &mut sections[2];
        material[76..80].copy_from_slice(&0x0384_1000u32.to_be_bytes());
        material.drain(80..88);
        material[88..104].copy_from_slice(&[
            0xff, 4, 0xff, 0, 0xaf, 0x4c, 0, 1, 0x27, 0x75, 0, 1, 0, 0, 0, 0,
        ]);
        let size = material.len() as u32;
        material[4..8].copy_from_slice(&size.to_be_bytes());
        material[44..52].copy_from_slice(&[0xfc, 0, 3, 0xff, 1, 0, 0, 255]);
        let picture = &mut sections[5];
        picture[94] = 0; // Authored UV count.
        picture.truncate(96);
        picture[4..8].copy_from_slice(&96u32.to_be_bytes());
        let layout = PictureLayout::parse(&resource(&sections)).unwrap();
        let mut gpu = Gpu::default();
        let bound = layout
            .resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| {
                panic!("textureless material requires no TPL")
            })
            .unwrap();
        assert!(gpu.take_output().new_textures.is_empty());
        let material = bound.materials()[0];
        let words = material.shading.0;
        assert_eq!(words[sh::GENMODE], 1 << 4);
        assert_eq!(words[sh::TREF], 0);
        assert_eq!(
            &words[sh::TEV_COLOR + 4..sh::TEV_COLOR + 6],
            &[0x0ff_400, 0x3ff_100]
        );
        assert_eq!(&words[sh::TEX..sh::TEX + 8], &[NO_TEXTURE; 8]);
        let mut override_material = material;
        override_material.shading.0[sh::TEX] = 24;
        let mut output = Output::default();
        assert_eq!(
            layout.append_to(&mut output, EFB, EFB, &[override_material], 0.25),
            Err(Error::MissingPictureUv(0))
        );
        assert!(output.cmds.is_empty());
        bound.release(&mut gpu);
        assert!(gpu.take_output().evicted.is_empty());
        assert_eq!(gpu.textures.alloc_id(), 1);

        sections[2][44..46].copy_from_slice(&(-1025i16).to_be_bytes());
        assert!(matches!(
            PictureLayout::parse(&resource(&sections)),
            Err(Error::UnsupportedFeature { .. })
        ));
    }

    fn rgba_tpl() -> Vec<u8> {
        let mut tpl = vec![0; 128];
        tpl[..12].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c");
        tpl[12..16].copy_from_slice(&20u32.to_be_bytes());
        tpl[20..24].copy_from_slice(&[0, 1, 0, 2]);
        tpl[24..28].copy_from_slice(&6u32.to_be_bytes());
        tpl[28..32].copy_from_slice(&64u32.to_be_bytes());
        tpl[64..68].copy_from_slice(&[44, 11, 88, 55]);
        tpl[96..100].copy_from_slice(&[22, 33, 66, 77]);
        tpl
    }

    fn two_materials(second_texture: u8) -> Vec<Vec<u8>> {
        let mut sections = explicit_material_fixture();
        let recipe = &sections[2][16..];
        let mut table = vec![0, 2, 0, 0];
        table.extend(20u32.to_be_bytes());
        table.extend((20 + recipe.len() as u32).to_be_bytes());
        table.extend(recipe);
        let second = table.len();
        table.extend(recipe);
        table[second + 65] = second_texture;
        sections[2] = block(b"mat1", &table);
        sections
    }

    fn indexed_tpl(format: u8, palette_format: u8, indices: &[u8], palette: &[u8]) -> Vec<u8> {
        let mut tpl = vec![0; 128 + palette.len()];
        tpl[..20].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14\0\0\0\x38");
        tpl[20..32].copy_from_slice(&[0, 1, 0, 2, 0, 0, 0, format, 0, 0, 0, 96]);
        tpl[56..58].copy_from_slice(&((palette.len() / 2) as u16).to_be_bytes());
        tpl[63] = palette_format;
        tpl[67] = 128;
        tpl[96..128].fill(255); // indices in tile padding are outside the image
        tpl[96..96 + indices.len()].copy_from_slice(indices);
        tpl[128..128 + palette.len()].copy_from_slice(palette);
        tpl
    }

    #[test]
    fn indexed_tpl_resolves_visible_indices_and_palette_formats() {
        let layout = PictureLayout::parse(&resource(&explicit_material_fixture())).unwrap();
        for (tpl, expected) in [
            (
                indexed_tpl(8, 0, &[0x10], &[0xb0, 0x60, 0x20, 0x80]),
                [0x80, 0x80, 0x80, 0x20, 0x60, 0x60, 0x60, 0xb0],
            ),
            (
                indexed_tpl(9, 1, &[1, 0], &[0xf8, 0, 0x07, 0xe0]),
                [0, 255, 0, 255, 255, 0, 0, 255],
            ),
            (
                indexed_tpl(10, 2, &[0xc0, 1, 0x80, 0], &[0x80, 0x1f, 0x4f, 0]),
                [255, 0, 0, 146, 0, 0, 255, 255],
            ),
        ] {
            let mut gpu = Gpu::default();
            let loaded = layout
                .resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| Some(&tpl))
                .unwrap();
            let output = gpu.take_output();
            let [upload] = output.new_textures.as_slice() else {
                panic!("expected one indexed TPL upload");
            };
            assert_eq!(upload.levels, [expected.to_vec()]);
            assert_eq!(loaded.materials()[0].shading.0[sh::TEX], upload.id);
            loaded.release(&mut gpu);
        }
    }

    #[test]
    fn indexed_tpl_rejects_bad_palette_ranges_and_visible_indices() {
        let layout = PictureLayout::parse(&resource(&two_materials(0))).unwrap();
        let valid = indexed_tpl(8, 2, &[0x01], &[0x80, 0x1f, 0x4f, 0]);
        let mut gpu = Gpu::default();
        let mut bad = Vec::new();
        bad.push((valid[..131].to_vec(), Error::MalformedTpl(0)));
        for (at, byte) in [
            (19, 0),    // missing palette
            (19, 32),   // header overlap
            (19, 120),  // palette header partly inside the image
            (57, 0),    // zero entries
            (57, 17),   // exceeds C4 index range
            (67, 96),   // palette data overlaps the image
            (67, 129),  // unaligned palette data
            (96, 0x20), // visible high nibble outside the palette
        ] {
            let mut altered = valid.clone();
            altered[at] = byte;
            bad.push((altered, Error::MalformedTpl(0)));
        }
        for (at, byte) in [(58, 1), (63, 3)] {
            let mut altered = valid.clone();
            altered[at] = byte;
            bad.push((altered, Error::UnsupportedTpl(0)));
        }
        for (altered, error) in bad {
            let resolved = layout.resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |slot, _| {
                Some(if slot == 1 { &valid } else { &altered })
            });
            assert_eq!(resolved.err(), Some(error));
        }
        assert!(gpu.take_output().new_textures.is_empty());
        assert_eq!(gpu.textures.alloc_id(), 1);
    }

    #[test]
    fn indexed_tpl_validates_each_mip_before_allocating() {
        let mut sections = explicit_material_fixture();
        sections[2][82] = 4; // GX_NEAR_MIP_NEAR, clamp S
        let layout = PictureLayout::parse(&resource(&sections)).unwrap();
        assert!(matches!(
            layout.resolve_materials(MATERIAL_RASTER, |_, _| panic!("mip metadata is required")),
            Err(Error::UnsupportedFeature { .. })
        ));

        let mut tpl = indexed_tpl(8, 1, &[0], &[0xf8, 0x00, 0x07, 0xe0]);
        tpl.resize(164, 0);
        tpl[20..24].copy_from_slice(&[0, 8, 0, 8]);
        tpl[54] = 1;
        tpl[67] = 160;
        tpl[96..128].fill(0);
        tpl[128..160].fill(0x11);
        tpl[160..164].copy_from_slice(&[0xf8, 0, 0x07, 0xe0]);

        let mut gpu = Gpu::default();
        let mut invalid_index = tpl.clone();
        invalid_index[128] = 0x21;
        let mut overlaps_mip = tpl.clone();
        overlaps_mip[67] = 128;
        let mut truncated_mip = tpl.clone();
        truncated_mip.truncate(159);
        for invalid in [&invalid_index, &overlaps_mip, &truncated_mip] {
            let result =
                layout.resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| Some(invalid));
            assert_eq!(result.err(), Some(Error::MalformedTpl(1)));
        }
        let mut base_only = tpl.clone();
        base_only[54] = 0;
        assert!(matches!(
            layout.resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| Some(&base_only)),
            Err(Error::UnsupportedFeature { .. })
        ));
        assert!(gpu.take_output().new_textures.is_empty());

        let materials = layout
            .resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| Some(&tpl))
            .unwrap();
        let output = gpu.take_output();
        let [upload] = output.new_textures.as_slice() else {
            panic!("expected one indexed mip chain");
        };
        assert_eq!(upload.id, 1);
        assert_eq!(
            upload.levels,
            [[255, 0, 0, 255].repeat(64), [0, 255, 0, 255].repeat(16)]
        );
        assert_eq!(materials.materials()[0].shading.0[sh::SAMPLER], 0x10_0128);
    }

    #[test]
    fn tpl_materials_share_upload_and_release_on_the_same_gpu() {
        let layout = PictureLayout::parse(&resource(&two_materials(1))).unwrap();
        let mut gpu = Gpu::default();
        let fifo_id = gpu.textures.alloc_id();
        let tpl = rgba_tpl();
        let mut calls = 0;
        let loaded = layout
            .resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |slot, name| {
                assert_eq!((slot, name), (1, b"paper.tpl".as_slice()));
                calls += 1;
                Some(&tpl)
            })
            .unwrap();
        assert_eq!(calls, 1);
        let state = gpu.take_output();
        let [upload] = state.new_textures.as_slice() else {
            panic!("expected one registered texture");
        };
        assert_eq!(
            (upload.id, upload.width, upload.height),
            (fifo_id + 1, 2, 1)
        );
        assert_eq!(upload.levels, [vec![11, 22, 33, 44, 55, 66, 77, 88]]);
        assert!(upload.replacement.is_none());
        assert_eq!(loaded.materials().len(), 2);
        for material in loaded.materials() {
            assert_eq!(material.shading.0[sh::TEX], upload.id);
        }
        assert_eq!(gpu.textures.alloc_id(), upload.id + 1);
        assert!(gpu.take_output().new_textures.is_empty());
        loaded.release(&mut gpu);
        assert_eq!(gpu.take_output().evicted, [upload.id]);
        let pending = layout
            .resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| Some(&tpl))
            .unwrap();
        let pending_id = pending.materials()[0].shading.0[sh::TEX];
        pending.release(&mut gpu);
        let cancelled = gpu.take_output();
        assert!(cancelled.new_textures.is_empty());
        assert_eq!(cancelled.evicted, [pending_id]);
    }

    #[test]
    fn malformed_tpl_leaves_registration_unchanged() {
        let layout = PictureLayout::parse(&resource(&two_materials(0))).unwrap();
        let valid = rgba_tpl();
        let mut gpu = Gpu::default();
        for truncated in [0, 11, 19, 55, 127] {
            let rejected = layout.resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |slot, _| {
                Some(if slot == 1 {
                    &valid
                } else {
                    &valid[..truncated]
                })
            });
            assert_eq!(rejected.err(), Some(Error::MalformedTpl(0)));
            assert!(gpu.take_output().new_textures.is_empty());
        }
        for (at, byte) in [(7, 2), (19, 1), (27, 7), (54, 2), (55, 1)] {
            let mut bad = valid.clone();
            bad[at] = byte;
            assert_eq!(
                layout
                    .resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| Some(&bad))
                    .err(),
                Some(Error::UnsupportedTpl(1))
            );
        }
        for (at, byte) in [(15, 12), (31, 32), (31, 65), (20, 0xff)] {
            let mut bad = valid.clone();
            bad[at] = byte;
            assert_eq!(
                layout
                    .resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |_, _| Some(&bad))
                    .err(),
                Some(Error::MalformedTpl(1))
            );
        }
        assert_eq!(
            layout
                .resolve_tpl_materials(&mut gpu, MATERIAL_RASTER, |slot, _| {
                    (slot == 1).then_some(valid.as_slice())
                })
                .err(),
            Some(Error::MissingTexture(0))
        );
        assert!(gpu.take_output().new_textures.is_empty());
        assert_eq!(gpu.textures.alloc_id(), 1);
    }

    #[test]
    fn material_resolution_rejects_unsupported_packet_and_unbound_texture() {
        let resolve_error = |sections: &[Vec<u8>]| {
            PictureLayout::parse(&resource(sections))
                .unwrap()
                .resolve_materials(MATERIAL_RASTER, |_, _| None)
                .err()
                .unwrap()
        };
        let sections = explicit_material_fixture();
        assert_eq!(resolve_error(&sections), Error::MissingTexture(1));
        let layout = PictureLayout::parse(&resource(&sections)).unwrap();
        for (id, width, height) in [(NO_TEXTURE, 8, 8), (24, 0, 8), (24, 8, 1025)] {
            assert!(matches!(
                layout.resolve_materials(MATERIAL_RASTER, |_, _| {
                    Some(TextureBinding { id, width, height })
                }),
                Err(Error::InvalidTextureBinding(1))
            ));
        }
        for (offset, mask) in [
            (79, 1),
            (82, 0x20),
            (83, 1),
            (84, 1),
            (88, 3), // Reserved color source 2.
            (96, 1),
            (99, 1),    // ninth texture map bit
            (99, 0x20), // reserved stage-order bit
            (112, 8),
            (112, 0x80),
            (113, 4),
            (116, 3), // logic mode
            (116, 0x80),
            (117, 8),
            (118, 8),
        ] {
            let mut bad = sections.clone();
            bad[2][offset] ^= mask;
            assert!(
                matches!(resolve_error(&bad), Error::UnsupportedFeature { .. }),
                "changed byte {offset}"
            );
        }
        let mut bad = sections.clone();
        bad[2][119] = 16;
        assert!(matches!(
            resolve_error(&bad),
            Error::UnsupportedFeature { .. }
        ));
        let mut bad = sections.clone();
        bad[2][81] = 2;
        assert!(matches!(
            resolve_error(&bad),
            Error::InvalidTextureIndex { index: 2, .. }
        ));
        let mut bad = sections;
        bad[2].truncate(116);
        bad[2][4..8].copy_from_slice(&116u32.to_be_bytes());
        assert!(matches!(
            resolve_error(&bad),
            Error::MalformedSection { .. }
        ));
        assert!(matches!(
            resolve_error(&fixture()),
            Error::UnsupportedFeature { .. }
        ));
    }

    #[test]
    fn missing_material_leaves_the_output_untouched() {
        let layout = PictureLayout::parse(&resource(&fixture())).unwrap();
        let mut output = Output::default();
        let before = output.digest();
        assert_eq!(
            layout.append_to(&mut output, EFB, EFB, &[], 0.5),
            Err(Error::MissingMaterial(0))
        );
        assert_eq!(output.digest(), before);
        assert_eq!(output.draw_ops, 0);
    }
}
