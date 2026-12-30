//! GX command processor (docs/PORT_PLAN.md, section 2.5): decodes the FIFO
//! stream into CP/XF/BP state and turns draws into batches the renderer can
//! execute: transformed vertices, the packed TEV/PE state for the fragment
//! ubershader, raster state, textures, and EFB copies. No Vulkan types here.
//!
//! Vertex transform and lighting run on the CPU (`xf`); each draw also keeps
//! what frame interpolation needs to place its vertices again with
//! interpolated matrices (`interp`).

pub mod affine;
mod back;
pub mod brres;
pub mod host_draw;
pub mod host_layout;
pub mod host_mdl;
pub mod host_mesh;
pub mod host_rlyt;
pub mod nintendo_lz;
mod nw4r_math;
pub mod u8_archive;
pub mod capture;
pub mod pull;
pub mod dff;
pub mod backdrop;
pub mod interp;
pub mod replace;
pub mod texture;
pub mod thread;
pub mod vertex;
pub mod xf;

use guest_mem::Ram;
#[cfg(test)]
use guest_mem::Mem;
use back::{Batch, DrawOp, Op, Sink};
use texture::TexKey;

/// A texture map's registers, the cache epoch, and the lookup's (id,
/// sampler, size).
type TexMemo = ([u32; 7], u64, (u32, u32, u32));
use vertex::{Cp, Layout};
pub use xf::{EFB_HEIGHT, EFB_WIDTH};

/// One vertex for the renderer: Vulkan clip-space position, the two lit
/// colours (0..1), and eight texture coordinates (s, t, q).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 4],
    pub color: [[f32; 4]; 2],
    pub tex: [[f32; 3]; 8],
}

/// Ops per batch the first half sends the transform thread.
const BACK_BATCH: usize = 1024;

/// Words in a [`Shading`] block; the WGSL side reads it as `array<vec4<u32>, 40>`.
pub const SHADING_WORDS: usize = 160;

/// Word offsets inside a [`Shading`] block (mirrored in `shader.wgsl`).
pub mod sh {
    /// BP 0x00 GENMODE.
    pub const GENMODE: usize = 0;
    /// BP 0x28..0x2F TREF (TEV order), one per two stages.
    pub const TREF: usize = 1;
    /// BP 0xC0..0xDF: colour then alpha combiner for each of the 16 stages.
    pub const ENV: usize = 9;
    /// BP 0xF6..0xFD KSEL: swap tables and konst selectors.
    pub const KSEL: usize = 41;
    /// TEV registers PREV, C0, C1, C2 as (R|A<<12, B|G<<12) 11-bit pairs.
    pub const TEV_COLOR: usize = 49;
    /// Konst colours K0..K3 in the same layout.
    pub const TEV_KONST: usize = 57;
    /// BP 0xF3 alpha compare.
    pub const ALPHA_TEST: usize = 65;
    /// BP 0x43 PE control (EFB pixel format).
    pub const PE_CONTROL: usize = 66;
    /// BP 0x42 constant (destination) alpha.
    pub const CONST_ALPHA: usize = 67;
    /// BP 0x41 blend mode.
    pub const BLEND: usize = 68;
    /// Texture id per texture map (`NO_TEXTURE` if unused); the renderer
    /// replaces it with a descriptor slot.
    pub const TEX: usize = 72;
    /// Sampler key per texture map; the renderer replaces it with a slot.
    pub const SAMPLER: usize = 80;
    /// BP 0x10..0x1F indirect command per TEV stage.
    pub const IND_CMD: usize = 88;
    /// BP 0x27 IREF.
    pub const IREF: usize = 104;
    /// BP 0x25, 0x26 indirect texcoord scales.
    pub const IND_SCALE: usize = 105;
    /// BP 0x06..0x0E indirect matrices.
    pub const IND_MTX: usize = 107;
    /// Texture size per map: width | height << 16.
    pub const TEX_SIZE: usize = 116;
    /// Texcoord scale per texcoord (BP 0x30..0x3F): s size | t size << 16.
    pub const SU_SIZE: usize = 124;
    /// BP 0xEE..0xF2: fog A, B magnitude, B shift, C/projection/function, colour.
    pub const FOG: usize = 132;
    /// BP 0xE8..0xED: fog range adjustment (centre, then the K table).
    pub const FOG_RANGE: usize = 137;
    /// Viewport half width in pixels (f32), for fog range adjustment.
    pub const FOG_WIDTH: usize = 143;
    /// BP 0xF4, 0xF5: Z texture bias and mode.
    pub const ZTEX: usize = 144;
    /// [`FLAG_CLEAR`], [`FLAG_ZFREEZE`].
    pub const FLAGS: usize = 146;
    /// Colour of a masked clear (R | G << 8 | B << 16 | A << 24).
    pub const CLEAR_COLOR: usize = 147;
    /// Z-freeze plane (f32): z24 = a * x + b * y + c in EFB pixels.
    pub const ZPLANE: usize = 148;
    /// EFB scale across (f32), filled in by the renderer.
    pub const SCALE: usize = 151;
    /// EFB scale down (f32), filled in by the renderer.
    pub const SCALE_Y: usize = 152;
}

/// The draw is a masked EFB clear: output `CLEAR_COLOR` as is.
pub const FLAG_CLEAR: u32 = 1;
/// Depth comes from the z-freeze plane.
pub const FLAG_ZFREEZE: u32 = 2;

pub(crate) const BOTH_FIELDS: u8 = 3;

pub const NO_TEXTURE: u32 = u32::MAX;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Shading(pub [u32; SHADING_WORDS]);

/// Fixed-function state the renderer turns into pipeline and dynamic state.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Raster {
    /// BP 0x41 bits 0..15: blend, logic op, colour/alpha update, factors.
    pub blend: u32,
    /// BP 0x40: depth test enable, function, update.
    pub zmode: u32,
    /// GENMODE cull mode: 0 none, 1 back, 2 front, 3 all.
    pub cull: u32,
    /// The EFB keeps alpha (pixel format RGBA6_Z24).
    pub efb_alpha: bool,
}

/// Inclusive-exclusive EFB rectangle.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Copy)]
pub struct Draw {
    /// Index range in [`Output::indices`] (triangle list).
    pub first: u32,
    pub count: u32,
    pub shading: u32,
    pub raster: Raster,
    pub scissor: Rect,
    /// The renderer decodes and transforms the vertices (vertex pulling,
    /// [`pull`]): the indices are a [`Output::pull_draws`] entry (bits
    /// 16-31) and a vertex of it (0-15). Otherwise they are into
    /// [`Output::vertices`]. Only for a renderer that asked for them
    /// ([`Gpu::gpu_vertices`]).
    pub pulled: bool,
    /// A single native scanline from field masking. It can round to zero
    /// host rows when the renderer shrinks the EFB.
    pub field_row: bool,
}

impl Draw {
    pub fn scissor_empty_at_scale(self, scale_y: f32) -> bool {
        let rect = self.scissor;
        rect.w == 0 || rect.h == 0
            || self.field_row
                && (rect.y as f32 * scale_y).round()
                    == (rect.y.saturating_add(rect.h) as f32 * scale_y).round()
    }
}

impl std::fmt::Debug for Draw {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut draw = f.debug_struct("Draw");
        draw.field("first", &self.first)
            .field("count", &self.count)
            .field("shading", &self.shading)
            .field("raster", &self.raster)
            .field("scissor", &self.scissor)
            .field("pulled", &self.pulled);
        // Output::digest uses this representation. Keep ordinary draw hashes.
        if self.field_row {
            draw.field("field_row", &self.field_row);
        }
        draw.finish()
    }
}

/// EFB clear (after a copy, or a CPU poke of one pixel).
#[derive(Clone, Copy, Debug)]
pub struct Clear {
    pub rect: Rect,
    pub color: [u8; 4],
    /// 24-bit depth.
    pub z: u32,
    pub color_update: bool,
    pub alpha_update: bool,
    pub z_update: bool,
}

/// An EFB-to-texture copy.
#[derive(Clone, Copy)]
pub struct CopyTex {
    pub src: Rect,
    /// Texture id the renderer keeps the copy as.
    pub id: u32,
    /// Size after the optional 2x2 box filter.
    pub w: u32,
    pub h: u32,
    pub half: bool,
    /// Copy format (0 R4 .. 12 GB8, see `texture::copy_texture_format`).
    pub format: u32,
    /// BP intensity enable, used for luma and YUVA8 conversion.
    pub intensity: bool,
    /// The source is the depth buffer (pixel format Z24).
    pub depth: bool,
    pub efb_alpha: bool,
    /// Where the texels go in RAM, and in which texture format.
    pub addr: u32,
    pub tex_format: u32,
    /// [`texture::hash`] of those RAM bytes when the copy was made. The
    /// texels reach RAM a frame or two later; if the game has written there
    /// in the meantime (the buffer was reused), they must not be written.
    pub ram_hash: u64,
    /// Bytes from one row of blocks to the next in RAM when wider than the
    /// copy's own (BP 0x4D), else 0: the copy patches part of a wider
    /// texture ([`texture::copy_rows`]).
    pub stride: u32,
    /// Native RGB8 or Z24 copy filtering, gamma, or integer color conversion.
    pub filter: Option<CopyFilter>,
}

/// Combined row weights for the copy filter, in units of 1/64, and copy gamma.
#[derive(Clone, Copy)]
pub struct CopyFilter {
    pub above: u8,
    pub center: u8,
    pub below: u8,
    /// BP 0x52 bits 0 and 1, which clamp at the source rectangle's top
    /// and bottom respectively.
    pub clamp: u8,
    /// Normalized BP 0x52 gamma mode: 0 = 1.0, 1 = 1.7, 2 = 2.2.
    pub gamma: u8,
}

impl std::fmt::Debug for CopyFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut filter = f.debug_struct("CopyFilter");
        filter
            .field("above", &self.above)
            .field("below", &self.below)
            .field("clamp", &self.clamp);
        // Existing command digests imply the center weight for normalized filters.
        if u16::from(self.above) + u16::from(self.center) + u16::from(self.below) != 64 {
            filter.field("center", &self.center);
        }
        if self.gamma != 0 {
            filter.field("gamma", &self.gamma);
        }
        filter.finish()
    }
}

impl std::fmt::Debug for CopyTex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut copy = f.debug_struct("CopyTex");
        copy.field("src", &self.src)
            .field("id", &self.id)
            .field("w", &self.w)
            .field("h", &self.h)
            .field("half", &self.half)
            .field("format", &self.format)
            .field("intensity", &self.intensity)
            .field("depth", &self.depth)
            .field("efb_alpha", &self.efb_alpha)
            .field("addr", &self.addr)
            .field("tex_format", &self.tex_format)
            .field("ram_hash", &self.ram_hash)
            .field("stride", &self.stride);
        // Output::digest uses this representation. Preserve ordinary copies.
        if let Some(filter) = self.filter {
            copy.field("filter", &filter);
        }
        copy.finish()
    }
}

/// An EFB copy (texture `copy`) drawn into part of texture `target` at
/// (`x`, `y`), `w` x `h` texels: NSMBW animates coins, ? blocks and other
/// tiles by copying each frame into its tile atlas.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub copy: u32,
    pub target: u32,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Draw(Draw),
    /// EFB rect to the XFB at `addr`, scaled to `height` lines.
    CopyXfb { src: Rect, addr: u32, height: u32 },
    CopyTex(CopyTex),
    /// Follows the [`Cmd::CopyTex`] it draws from.
    Patch(Patch),
    Clear(Clear),
}

/// Everything about one draw that frame interpolation needs to place its
/// vertices again with interpolated matrices.
#[derive(Clone, Debug)]
pub struct DrawRecord {
    /// Vertex range in [`Output::vertices`].
    pub first: u32,
    pub count: u32,
    /// Stable across frames for the same mesh and material: primitive,
    /// vertex count, combiner state, raster state and the matrix slots its
    /// vertices use. Textures and TEV colours are left out (they animate).
    pub identity: u64,
    pub projection: [f32; 6],
    pub ortho: bool,
    pub viewport: [f32; 6],
    pub screen: xf::Screen,
    /// The position matrices the vertices use, by slot: this range of
    /// [`Output::matrices`] ([`Output::record_matrices`]). One list per field
    /// instead of one per record: the world map has over 10,000 records.
    pub matrices: std::ops::Range<u32>,
    /// Lines and points: expanded in screen space, not re-placeable.
    pub fixed: bool,
}

/// The game camera at the end of the game's camera update, for the draws
/// after it ([`Gpu::set_world`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldCamera {
    /// Width and height (world units): the world projection is
    /// `2 / width`, `2 / height`.
    pub size: [f32; 2],
    /// Its centre in the world (y up).
    pub centre: [f32; 2],
    /// It is the game's own camera (no box around far-apart players), so
    /// background layers are drawn at their normal size and place
    /// ([`backdrop::Backdrop`] learns them from such fields).
    pub normal: bool,
    /// The game camera's size without a box: what players' windows show.
    pub normal_size: [f32; 2],
}

/// View-space depth behind which a world draw is a background layer. In
/// 1-1 the course (tiles, actors) is drawn from about -5500 to -10000 and
/// the background (sun rays at -10050, layers from -13500 to -18500)
/// behind it.
pub const LAYER_Z: f32 = -10020.0;

/// A world draw of a background layer: its vertices and its position
/// matrix's scale and translation (view space, world units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Layer {
    pub first: u32,
    pub count: u32,
    /// The matrix's z translation, rounded: the same for every frame of a
    /// layer, so it names it.
    pub z: i32,
    pub scale: f32,
    pub t: [f32; 2],
}

/// The world draws of a field, so a player's window can be applied to them
/// after the transform ([`World::apply`]).
#[derive(Clone, Debug, Default)]
pub struct World {
    /// Ranges of [`Output::vertices`] (first, count) drawn through the game
    /// camera's projection.
    pub ranges: Vec<(u32, u32)>,
    /// Those of them that are background layers, in draw order.
    pub layers: Vec<Layer>,
    pub camera: WorldCamera,
    /// How projected coordinates map to clip space (x scale, x offset,
    /// y scale, y offset, per unit of w), from their viewport.
    pub map: [f32; 4],
}

impl World {
    /// The clip-space affine (per axis: X' = a X + b W) that moves a
    /// world draw from the game camera to `view`.
    pub(crate) fn world_affine(&self, view: &xf::View) -> [(f32, f32); 2] {
        std::array::from_fn(|i| {
            let k = self.camera.size[i] / view.size[i];
            let d = 2.0 * view.offset[i] / view.size[i];
            let (s, o) = (self.map[2 * i], self.map[2 * i + 1]);
            (k, o * (1.0 - k) - s * d)
        })
    }

    /// Moves the world vertices in `vertices` (laid out as the field's
    /// output) from the game camera to `view`. Background layers that
    /// `backdrop` knows are drawn at their normal size and shifted by their
    /// parallax instead ([`backdrop::Backdrop::layer_affine`]); ones it does
    /// not know yet move like the rest of the world.
    pub fn apply(&self, vertices: &mut [Vertex], view: &xf::View, backdrop: Option<&backdrop::Backdrop>) {
        self.spans(vertices.len(), view, backdrop, |a, b, affine| {
            for v in &mut vertices[a..b] {
                moved(v, affine);
            }
        });
    }

    /// `src` into `dst` (the same length) with the world draws moved to
    /// `view`: the same as copying and then [`World::apply`], but `dst` is
    /// only written, never read. It is the renderer's mapped GPU memory,
    /// where every CPU read is uncached: applying in place there took
    /// 30-40 ms a window a field.
    pub fn apply_into(&self, src: &[Vertex], dst: &mut [Vertex], view: &xf::View, backdrop: Option<&backdrop::Backdrop>) {
        let mut done = 0;
        self.spans(src.len(), view, backdrop, |a, b, affine| {
            dst[done..a].copy_from_slice(&src[done..a]);
            for (d, s) in dst[a..b].iter_mut().zip(&src[a..b]) {
                let mut v = *s;
                moved(&mut v, affine);
                *d = v;
            }
            done = b;
        });
        dst[done..].copy_from_slice(&src[done..]);
    }

    /// Each world span of a field with `len` vertices, in vertex order
    /// (`first..end`, the affine that moves it to `view`).
    fn spans(&self, len: usize, view: &xf::View, backdrop: Option<&backdrop::Backdrop>, mut each: impl FnMut(usize, usize, [(f32, f32); 2])) {
        if self.ranges.is_empty() || view.size[0] <= 0.0 || view.size[1] <= 0.0 {
            return;
        }
        let world = self.world_affine(view);
        let mut layer = self.layers.iter().peekable();
        for &(first, count) in &self.ranges {
            let (mut at, end) = (first, first + count);
            while at < end {
                // Skip layers already behind us, then take the next one in this range.
                while layer.peek().is_some_and(|l| l.first + l.count <= at) {
                    layer.next();
                }
                let (upto, affine) = match layer.peek() {
                    Some(l) if l.first <= at => {
                        let a = match backdrop {
                            Some(b) => b.layer_affine(self, l, view),
                            None => None,
                        };
                        ((l.first + l.count).min(end), a.unwrap_or(world))
                    }
                    Some(l) if l.first < end => (l.first, world),
                    _ => (end, world),
                };
                if at < upto && upto as usize <= len {
                    each(at as usize, upto as usize, affine);
                }
                at = upto.max(at + 1);
            }
        }
    }
}

/// One world vertex moved by a clip-space affine (per axis, X' = a X + b W).
fn moved(v: &mut Vertex, affine: [(f32, f32); 2]) {
    let w = v.pos[3];
    v.pos[0] = affine[0].0 * v.pos[0] + affine[0].1 * w;
    v.pos[1] = affine[1].0 * v.pos[1] + affine[1].1 * w;
}

#[derive(Default)]
pub struct Output {
    /// Each draw's vertices once, in order; [`Output::indices`] makes them
    /// triangle lists.
    pub vertices: Vec<Vertex>,
    /// Triangle-list indices into `vertices`, or for a pulled draw
    /// ([`Draw::pulled`]) a `pull_draws` entry and vertex. `model` and
    /// `records` (for frame interpolation) are left empty when the frontend
    /// does not interpolate.
    pub indices: Vec<u32>,
    /// Pulled draws ([`pull`]): their vertex bytes and the arrays they
    /// index, as the game has them; the vertex formats; per GX draw where
    /// its bytes and arrays are, its format and its XF state
    /// ([`pull::DRAW_WORDS`]).
    pub pull: Vec<u8>,
    pub pull_formats: Vec<pull::Format>,
    pub pull_draws: Vec<[u32; pull::DRAW_WORDS]>,
    /// The XF state pulled draws are transformed with, as blocks of words
    /// ([`xf::block`]), and per state: its setup block's offset, its matrix
    /// block's, a spare word and flags ([`xf::block::FULL`]).
    /// [`pull::transform_pulled`] does on the CPU what the renderer does.
    pub xf_blocks: Vec<u32>,
    pub states: Vec<[u32; 4]>,
    /// Per vertex: model-space position and position-matrix slot.
    pub model: Vec<([f32; 3], u8)>,
    pub records: Vec<DrawRecord>,
    /// The records' position matrices, by slot (see [`DrawRecord::matrices`]).
    pub matrices: Vec<(u8, [[f32; 4]; 3])>,
    pub shadings: Vec<Shading>,
    pub cmds: Vec<Cmd>,
    pub new_textures: Vec<texture::NewTexture>,
    pub evicted: Vec<u32>,
    /// Live host uploads referenced by this field.
    #[doc(hidden)]
    pub host_texture_uses: Vec<texture::HostTextureUse>,
    /// The world draws, while a game camera is set ([`Gpu::set_world`]).
    pub world: World,
    /// Each player's window, as last set ([`Gpu::set_views`]).
    pub views: [Option<xf::View>; 4],
    /// Time the GX threads spent on this field: decoding (the GX thread,
    /// not counting its waits for the transform thread), transforming (its
    /// transform thread), and the GX thread's waits for room in the
    /// transform thread's queue (decoding was ahead). Zero for work done
    /// inline.
    pub busy: [std::time::Duration; 3],
    /// Draws the game made this field (before merging into `cmds`), and
    /// texture bytes hashed to look textures up (for `--perf`).
    pub draw_ops: u32,
    pub hashed: u64,
}

impl Output {
    /// Record `r`'s position matrices, by slot.
    pub fn record_matrices(&self, r: &DrawRecord) -> &[(u8, [[f32; 4]; 3])] {
        &self.matrices[r.matrices.start as usize..r.matrices.end as usize]
    }

    /// A hash of everything the renderer gets from this field (vertices,
    /// indices, shading blocks, commands, new textures, evictions), to check
    /// that a change to decoding leaves its output alone (`--hash-gx`).
    /// Interpolation data (`model`, `records`) is left out.
    pub fn digest(&self) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for v in &self.vertices {
            for values in [&v.pos[..], v.color.as_flattened(), v.tex.as_flattened()] {
                for value in values {
                    hash_word(&mut h, value.to_bits());
                }
            }
        }
        hash_words(&mut h, &self.indices);
        for c in self.pull.chunks(4) {
            let mut b = [0u8; 4];
            b[..c.len()].copy_from_slice(c);
            hash_words(&mut h, &[u32::from_le_bytes(b)]);
        }
        hash_words(&mut h, self.pull_formats.as_flattened());
        hash_words(&mut h, self.pull_draws.as_flattened());
        hash_words(&mut h, &self.xf_blocks);
        hash_words(&mut h, self.states.as_flattened());
        for s in &self.shadings {
            hash_words(&mut h, &s.0);
        }
        for c in &self.cmds {
            for byte in format!("{c:?}").bytes() {
                hash_word(&mut h, u32::from(byte));
            }
        }
        for t in &self.new_textures {
            hash_words(&mut h, &[t.id, t.width, t.height, t.levels.len() as u32]);
            if let Some(r) = &t.replacement {
                hash_words(&mut h, &[r.width, r.height, r.levels.len() as u32]);
            }
            // Its own hash, so a change to `texture::hash` does not move it.
            for l in &t.levels {
                for c in l.chunks(8) {
                    let mut b = [0u8; 8];
                    b[..c.len()].copy_from_slice(c);
                    h = (h.rotate_left(5) ^ u64::from_le_bytes(b)).wrapping_mul(0x517C_C1B7_2722_0A95);
                }
            }
        }
        hash_words(&mut h, &self.evicted);
        h
    }
}

/// What the stream asked the PE to signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// BP 0x45: draw done.
    Finish,
    /// BP 0x47: token with interrupt.
    TokenInt(u16),
    /// BP 0x48: token without interrupt.
    Token(u16),
}

/// A complete display-list call observed by the inline decoder or FIFO scanner.
pub struct DisplayListCall<'a> {
    /// Raw FIFO offset immediately after the top-level command's last byte.
    /// For a skipped nested call, this identifies its parent.
    pub fifo_end: u64,
    /// Guest address encoded in the call command.
    pub addr: u32,
    /// Byte length encoded in the call command.
    pub size: u32,
    pub payload: DisplayListPayload<'a>,
}

/// The decoder's disposition of a complete display-list call.
pub enum DisplayListPayload<'a> {
    /// The exact requested RAM span as read by the decoder, including padding.
    Read(&'a [u8]),
    /// The requested span was outside mapped RAM.
    Unavailable,
    /// A call inside a display list is skipped without reading its target.
    NestedSkipped {
        /// Byte offset of the nested call's opcode within its parent's payload.
        list_offset: usize,
    },
}

/// RAM reads resolved synchronously by either FIFO decoder.
pub enum FifoMemoryRead<'a> {
    DisplayList {
        addr: u32,
        size: u32,
        payload: DisplayListPayload<'a>,
    },
    IndexedXfWord {
        op: u8,
        addr: u32,
        xf: u32,
        /// The opcode offset within the enclosing display list, when present.
        list_offset: Option<usize>,
        data: Option<&'a [u8]>,
    },
}

#[derive(Default, Debug, Clone)]
pub struct Stats {
    pub draws: u64,
    pub vertices: u64,
    pub bad_opcodes: u32,
    pub last_bad: u8,
    pub display_lists: u64,
    pub xfb_copies: u64,
    pub tex_copies: u64,
    pub lines: u64,
    pub points: u64,
    pub tmem_preloads: u64,
    pub pokes: u64,
}

pub struct Gpu {
    pending: Vec<u8>,
    bp: [u32; 256],
    bp_mask: u32,
    /// Effective coefficient bits written to BP 0x53 and 0x54.
    copy_filter_written: [u32; 2],
    /// Effective BP 0x44 write enables. Older snapshots rendered both fields.
    field_mask: u8,
    cp: Cp,
    /// Per VAT, its vertex layout, valid until the next CP load.
    layouts: [Option<Layout>; 8],
    xf: xf::Xf,
    tev_color: [[u32; 2]; 4],
    tev_konst: [[u32; 2]; 4],
    tmem: Vec<u8>,
    /// Per texture map: the texture registers and cache epoch of the last
    /// lookup, and its result (id, sampler, size).
    tex_memo: [Option<TexMemo>; 8],
    /// Whether fields from the next one keep what frame interpolation needs
    /// ([`Output::model`], [`Output::records`]).
    pub records_next: bool,
    /// EFB copies into part of a texture patch it ([`Cmd::Patch`]); off,
    /// the animated tiles stand still.
    pub patches: bool,
    /// The renderer decodes and transforms vertices itself (vertex pulling,
    /// [`pull`]): set by the frontend for a renderer that can.
    pub gpu_vertices: bool,
    /// A player's window is set: its draws need transformed vertices on the
    /// CPU ([`World::apply`]).
    views_on: bool,
    /// The field's pull buffer as sent so far ([`pull::Pulling`]).
    pulling: pull::Pulling,
    /// Draws are dropped (switched in the command stream: Depth Blur off).
    drop_draws: bool,
    /// The shading block of the last draw, and whether anything it is built
    /// from has changed since (a BP register or the viewport written with a
    /// new value, the texture cache's epoch): consecutive draws with nothing
    /// set between them, the most common case, reuse it instead of building
    /// and comparing 640 bytes each.
    last_shading: Option<(Shading, u64)>,
    textures: texture::Cache,
    /// Loaded draws and other steps for the transform half, and where they
    /// go (see `back`).
    batch: Batch,
    sink: Sink,
    pub stats: Stats,
}

impl Default for Gpu {
    fn default() -> Self {
        Self {
            pending: Vec::new(),
            bp: [0; 256],
            bp_mask: 0xFF_FFFF,
            copy_filter_written: [0; 2],
            field_mask: BOTH_FIELDS,
            cp: Cp::default(),
            layouts: [None; 8],
            xf: xf::Xf::default(),
            tev_color: [[0; 2]; 4],
            tev_konst: [[0; 2]; 4],
            tmem: vec![0; 1 << 20],
            tex_memo: [None; 8],
            records_next: true,
            patches: true,
            gpu_vertices: false,
            views_on: false,
            pulling: Default::default(),
            drop_draws: false,
            last_shading: None,
            textures: texture::Cache::default(),
            batch: Batch::default(),
            sink: Sink::Local(Box::default()),
            stats: Stats::default(),
        }
    }
}

const COPY_FILTER_COEFFICIENT_MASKS: [u32; 2] = [0xFF_FFFF, 0x03_FFFF];

fn be32(b: &[u8]) -> u32 {
    u32::from_be_bytes(b[..4].try_into().unwrap())
}

#[inline(always)]
fn hash_word(h: &mut u64, word: u32) {
    *h = (*h ^ u64::from(word)).wrapping_mul(0x0000_0100_0000_01B3);
}

/// 64-bit FNV-1a over 32-bit words.
pub(crate) fn hash_words(h: &mut u64, words: &[u32]) {
    for &w in words {
        hash_word(h, w);
    }
}

/// Clip-space position to EFB pixels and 24-bit depth.
pub(crate) fn screen_point(v: &Vertex) -> Option<[f32; 3]> {
    let w = v.pos[3];
    if w.abs() < 1e-12 {
        return None;
    }
    Some([(v.pos[0] / w + 1.0) * EFB_WIDTH / 2.0, (v.pos[1] / w + 1.0) * EFB_HEIGHT / 2.0, v.pos[2] / w * 16_777_216.0])
}

/// The plane z = a * x + b * y + c through three screen points.
pub(crate) fn depth_plane(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> Option<[f32; 3]> {
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    let det = ux * vy - uy * vx;
    if det.abs() < 1e-6 {
        return None;
    }
    let dzdx = (uz * vy - uy * vz) / det;
    let dzdy = (ux * vz - uz * vx) / det;
    Some([dzdx, dzdy, a[2] - dzdx * a[0] - dzdy * a[1]])
}

impl Gpu {
    /// Everything decoded since the last call; also starts a new texture
    /// generation, so textures are re-hashed on next use.
    pub fn take_output(&mut self) -> Output {
        self.flush_back();
        // The next field's pull buffer starts empty.
        self.pulling.reset();
        let mut out = self.sink.take_output(self.records_next);
        self.textures
            .finish_host_textures(&mut out.host_texture_uses);
        out.new_textures = std::mem::take(&mut self.textures.new);
        out.evicted = std::mem::take(&mut self.textures.evicted);
        out.hashed = std::mem::take(&mut self.textures.hashed_bytes);
        self.textures.next_generation();
        out
    }

    /// Hands back an [`Output`] the renderer is done with: its buffers are
    /// reused (with their capacity) for a later field.
    pub fn recycle(&mut self, mut old: Output) {
        old.host_texture_uses.clear();
        self.sink.recycle(old);
    }

    /// Time spent so far waiting for room in the transform thread's queue.
    pub fn waited_for_transform(&self) -> std::time::Duration {
        self.sink.blocked()
    }

    /// Hands what was decoded so far to the transform half.
    pub fn flush_back(&mut self) {
        if !self.batch.is_empty() {
            let spare = self.sink.spare();
            let batch = std::mem::replace(&mut self.batch, spare);
            self.sink.send(batch);
        }
    }

    /// Runs the transform half on its own thread from now on; the thread
    /// runs `on_start` first.
    pub fn start_transform_thread(&mut self, on_start: fn()) {
        self.flush_back();
        self.sink.start_thread(on_start);
    }

    /// Consumes bytes the GP reads from its FIFO; PE events go to `events`.
    pub fn feed(&mut self, bytes: &[u8], mem: &dyn Ram, events: &mut Vec<Event>) {
        self.feed_observed(bytes, mem, events, |_, _| {});
    }

    fn feed_observed(
        &mut self,
        bytes: &[u8],
        mem: &dyn Ram,
        events: &mut Vec<Event>,
        mut observe: impl FnMut(usize, FifoMemoryRead<'_>),
    ) {
        // Without allocating or copying `bytes` (as `Scanner::feed`).
        let mut buf = std::mem::take(&mut self.pending);
        if buf.is_empty() {
            let at = self.run(bytes, mem, events, None, &mut observe);
            buf.extend_from_slice(&bytes[at.min(bytes.len())..]);
        } else {
            buf.extend_from_slice(bytes);
            let at = self.run(&buf, mem, events, None, &mut observe);
            buf.drain(..at.min(buf.len()));
        }
        self.pending = buf;
        // Inline, the transform half runs at once; on its thread, in batches.
        if matches!(self.sink, Sink::Local(_)) || self.batch.ops.len() >= BACK_BATCH {
            self.flush_back();
        }
    }

    /// Saves or loads the registers, field enables, copy filter writes, and any incomplete command.
    /// Loading also resends XF to the transform half and
    /// forgets texture lookups, since RAM changed under them. Textures and
    /// EFB copies are host-side and come back as the game draws.
    pub fn snap_regs(&mut self, s: &mut guest_mem::snap::Snap) {
        let mut version = if self.copy_filter_written != [0; 2] {
            *b"GXR3"
        } else if self.field_mask == BOTH_FIELDS {
            *b"GXR "
        } else {
            *b"GXR2"
        };
        s.bytes(&mut version);
        let (saved_field_mask, saved_filter_writes) = match &version {
            b"GXR " => (false, false),
            b"GXR2" => (true, false),
            b"GXR3" => (true, true),
            _ => {
                s.fail();
                return;
            }
        };
        guest_mem::snap!(s; self.pending, self.bp, self.bp_mask, self.cp, self.xf.mem, self.xf.regs, self.tev_color, self.tev_konst, self.tmem);
        if saved_field_mask {
            guest_mem::snap!(s; self.field_mask);
            if self.field_mask > BOTH_FIELDS {
                s.fail();
                self.field_mask = BOTH_FIELDS;
            }
        } else {
            self.field_mask = BOTH_FIELDS;
        }
        if saved_filter_writes {
            guest_mem::snap!(s; self.copy_filter_written);
            if self.copy_filter_written[0] > COPY_FILTER_COEFFICIENT_MASKS[0]
                || self.copy_filter_written[1] > COPY_FILTER_COEFFICIENT_MASKS[1]
            {
                s.fail();
                self.copy_filter_written = [0; 2];
            }
        } else {
            self.copy_filter_written = [0; 2];
        }
        if s.loading() {
            self.layouts = [None; 8];
            self.xf.setup_gen += 1;
            self.tex_memo = [None; 8];
            self.last_shading = None;
            self.textures.epoch += 1;
            for i in 0..self.xf.mem.len() {
                self.batch.ops.push(Op::Xf { addr: i as u32, v: self.xf.mem[i] });
            }
            for i in 0..self.xf.regs.len() {
                self.batch.ops.push(Op::Xf { addr: 0x1000 + i as u32, v: self.xf.regs[i] });
            }
            self.flush_back();
        }
    }

    /// The game camera for the draws decoded from now on: draws through its
    /// projection are recorded in [`Output::world`]. `None` outside a
    /// course.
    pub fn set_world(&mut self, camera: Option<WorldCamera>) {
        self.batch.ops.push(Op::World(camera));
    }

    /// Each player's window ([`xf::View`]), kept in the output from here on.
    pub fn set_views(&mut self, views: [Option<xf::View>; 4]) {
        self.views_on = views.iter().any(Option::is_some);
        self.batch.ops.push(Op::Views(views));
    }

    /// The draws decoded from now on are dropped (`on`) or drawn.
    pub fn set_drop(&mut self, on: bool) {
        self.drop_draws = on;
    }

    /// The draws decoded from now on widen 16:9 projections to `aspect`
    /// (0: none; see [`xf::Xf::projection`]).
    pub fn set_wide(&mut self, aspect: f32) {
        self.batch.ops.push(Op::Wide(aspect));
    }

    /// An XF write, for both halves.
    fn xf_write(&mut self, addr: u32, v: u32) {
        // The viewport's width is in the shading block (fog range).
        if (0x101A..0x1020).contains(&addr) {
            self.last_shading = None;
        }
        self.xf.write(addr, v);
        self.batch.ops.push(Op::Xf { addr, v });
    }

    /// A CPU write to the EFB window: one pixel of colour (0xAARRGGBB) or
    /// 24-bit depth, in order with the draws decoded so far.
    pub fn poke(&mut self, x: u32, y: u32, value: u32, z: bool) {
        self.stats.pokes += 1;
        let [a, r, g, b] = value.to_be_bytes();
        self.batch.ops.push(Op::Cmd(Cmd::Clear(Clear {
            rect: Rect { x: x.min(EFB_WIDTH as u32 - 1), y: y.min(EFB_HEIGHT as u32 - 1), w: 1, h: 1 },
            color: [r, g, b, a],
            z: value & 0xFF_FFFF,
            color_update: !z,
            alpha_update: !z,
            z_update: z,
        })));
        if matches!(self.sink, Sink::Local(_)) {
            self.flush_back();
        }
    }

    /// Replaces TMEM (FIFO-log replay starts from a TMEM snapshot).
    pub fn load_tmem(&mut self, data: &[u8]) {
        let n = data.len().min(self.tmem.len());
        self.tmem[..n].copy_from_slice(&data[..n]);
        self.textures.epoch += 1;
    }

    /// The renderer wrote an EFB copy back to RAM at `addr` (see
    /// `texture::Cache::note_writeback`).
    pub fn note_writeback(&mut self, addr: u32, ram: &[u8]) {
        self.textures.note_writeback(addr, ram);
    }

    /// Draws textures from `pack` where it has them from now on (`None`:
    /// the game's own); see [`replace`].
    pub fn set_texture_pack(&mut self, pack: Option<replace::Pack>) {
        self.textures.set_pack(pack);
        self.tex_memo = [None; 8];
        self.last_shading = None;
    }

    /// Runs whole commands in `buf`; returns the bytes consumed. When reading
    /// a list, `parent_end` is the end of its call in the enclosing FIFO buffer.
    fn run(
        &mut self,
        buf: &[u8],
        mem: &dyn Ram,
        events: &mut Vec<Event>,
        parent_end: Option<usize>,
        observe: &mut impl FnMut(usize, FifoMemoryRead<'_>),
    ) -> usize {
        let mut at = 0;
        while at < buf.len() {
            let rest = &buf[at..];
            let op = rest[0];
            let need = match op {
                0x00 | 0x44 | 0x48 => 1,
                0x08 => 6,
                0x10 => {
                    if rest.len() < 5 {
                        break;
                    }
                    5 + 4 * (((be32(&rest[1..]) >> 16) & 0xF) as usize + 1)
                }
                0x20 | 0x28 | 0x30 | 0x38 => 5,
                0x40 => 9,
                0x61 => 5,
                0x80..=0xBF => {
                    if rest.len() < 3 {
                        break;
                    }
                    let n = u16::from_be_bytes([rest[1], rest[2]]) as usize;
                    3 + n * self.layout((op & 7) as usize).size
                }
                _ => {
                    self.stats.bad_opcodes += 1;
                    self.stats.last_bad = op;
                    return buf.len();
                }
            };
            if rest.len() < need {
                break;
            }
            match op {
                0x08 => {
                    self.cp.load(rest[1], be32(&rest[2..]));
                    self.layouts = [None; 8];
                }
                0x10 => {
                    let h = be32(&rest[1..]);
                    let addr = h & 0xFFFF;
                    for i in 0..((h >> 16) & 0xF) + 1 {
                        self.xf_write(addr + i, be32(&rest[5 + 4 * i as usize..]));
                    }
                }
                0x20 | 0x28 | 0x30 | 0x38 => {
                    let v = be32(&rest[1..]);
                    let array = 12 + ((op >> 3) & 3) as usize;
                    let (index, size, addr) = (v >> 16, ((v >> 12) & 0xF) + 1, v & 0xFFF);
                    let src = self.cp.array_base[array].wrapping_add(index * self.cp.array_stride[array]);
                    for i in 0..size {
                        let word_addr = src.wrapping_add(4 * i);
                        let xf = addr + i;
                        let data = mem.ram(word_addr, 4);
                        observe(
                            parent_end.unwrap_or(at + need),
                            FifoMemoryRead::IndexedXfWord {
                                op,
                                addr: word_addr,
                                xf,
                                list_offset: parent_end.map(|_| at),
                                data,
                            },
                        );
                        if let Some(w) = data {
                            self.xf_write(xf, be32(w));
                        }
                    }
                }
                0x40 => {
                    let (addr, size) = (be32(&rest[1..]), be32(&rest[5..]));
                    let end = at + need;
                    if let Some(parent_end) = parent_end {
                        observe(
                            parent_end,
                            FifoMemoryRead::DisplayList {
                                addr,
                                size,
                                payload: DisplayListPayload::NestedSkipped { list_offset: at },
                            },
                        );
                    } else if let Some(list) = mem.ram(addr, size as usize) {
                        let list = list.to_vec();
                        observe(
                            end,
                            FifoMemoryRead::DisplayList {
                                addr,
                                size,
                                payload: DisplayListPayload::Read(&list),
                            },
                        );
                        self.stats.display_lists += 1;
                        self.run(&list, mem, events, Some(end), observe);
                    } else {
                        observe(
                            end,
                            FifoMemoryRead::DisplayList {
                                addr,
                                size,
                                payload: DisplayListPayload::Unavailable,
                            },
                        );
                    }
                }
                0x61 => self.bp_write(be32(&rest[1..]), mem, events),
                0x80..=0xBF => {
                    let n = u16::from_be_bytes([rest[1], rest[2]]) as usize;
                    self.draw(op, n, &rest[3..need], mem);
                }
                _ => {}
            }
            at += need;
        }
        at
    }

    fn bp_write(&mut self, v: u32, mem: &dyn Ram, events: &mut Vec<Event>) {
        let reg = (v >> 24) as usize;
        let mut val = v & 0xFF_FFFF;
        let mask = self.bp_mask;
        if reg == 0x44 {
            let written = mask as u8 & BOTH_FIELDS;
            self.field_mask = (self.field_mask & !written) | (val as u8 & written);
        }
        if reg != 0xFE {
            val = (self.bp[reg] & !mask) | (val & mask);
            self.bp_mask = 0xFF_FFFF;
        }
        // A new value in any register: the next draw builds its shading
        // block again (the game's GX library mostly skips writing a value a
        // register already has; most registers are in the block).
        if self.bp[reg] != val {
            self.last_shading = None;
        }
        self.bp[reg] = val;
        match reg {
            0x45 => events.push(Event::Finish),
            0x47 => events.push(Event::TokenInt(val as u16)),
            0x48 => events.push(Event::Token(val as u16)),
            0x52 => self.efb_copy(val, mem),
            0x53 | 0x54 => {
                let i = reg - 0x53;
                self.copy_filter_written[i] |= mask & COPY_FILTER_COEFFICIENT_MASKS[i];
            }
            0x63 if val != 0 => self.tmem_preload(val, mem),
            0x65 => {
                // Load a palette from RAM into TMEM.
                let src = (self.bp[0x64] & 0x1F_FFFF) << 5;
                let dst = ((val & 0x3FF) << 9) as usize;
                let len = (((val >> 10) & 0x7FF) * 32) as usize;
                if let Some(b) = mem.ram(src, len) {
                    let end = (dst + len).min(self.tmem.len());
                    self.tmem[dst..end].copy_from_slice(&b[..end - dst]);
                }
                self.textures.epoch += 1;
            }
            0xE0..=0xE7 => {
                let i = (reg - 0xE0) / 2;
                let half = (reg - 0xE0) % 2;
                if (val >> 23) & 1 != 0 {
                    self.tev_konst[i][half] = val;
                } else {
                    self.tev_color[i][half] = val;
                }
                // The colour and konst registers share BP addresses: an
                // unchanged BP value can still be a change of either.
                self.last_shading = None;
            }
            0xFE => self.bp_mask = val,
            _ => {}
        }
    }

    /// BP 0x63: copy 32-byte lines from RAM (BP 0x60) into TMEM at the even
    /// bank address (BP 0x61); RGBA8 tiles alternate between the even and
    /// odd (BP 0x62) banks.
    fn tmem_preload(&mut self, mode: u32, mem: &dyn Ram) {
        self.stats.tmem_preloads += 1;
        self.textures.epoch += 1;
        let src = (self.bp[0x60] & 0xFF_FFFF) << 5;
        let count = (mode & 0x7FFF) as usize;
        let mut even = (self.bp[0x61] & 0x7FFF) as usize * 32;
        let mut odd = (self.bp[0x62] & 0x7FFF) as usize * 32;
        let tmem = self.tmem.len();
        if (mode >> 15) & 3 != 3 {
            let len = (count * 32).min(tmem.saturating_sub(even));
            if let Some(b) = mem.ram(src, len) {
                self.tmem[even..even + len].copy_from_slice(b);
            }
        } else {
            for i in 0..count as u32 {
                if even + 32 > tmem || odd + 32 > tmem {
                    break;
                }
                if let Some(b) = mem.ram(src + 64 * i, 64) {
                    self.tmem[even..even + 32].copy_from_slice(&b[..32]);
                    self.tmem[odd..odd + 32].copy_from_slice(&b[32..]);
                }
                even += 32;
                odd += 32;
            }
        }
    }

    fn rect(tl: u32, wh: u32) -> Rect {
        Rect { x: tl & 0x3FF, y: (tl >> 10) & 0x3FF, w: (wh & 0x3FF) + 1, h: ((wh >> 10) & 0x3FF) + 1 }
    }

    fn efb_alpha(&self) -> bool {
        self.bp[0x43] & 7 == 1
    }

    fn native_copy_filter(&self, src: Rect, ctl: u32, format: u32) -> Option<CopyFilter> {
        const MULTISAMPLE: u32 = 1 << 9;
        const HALF_SIZE: u32 = 1 << 9;
        const INTENSITY: u32 = 1 << 15;
        const CONVERT: u32 = 1 << 16;
        const CONVERSION_BITS: u32 = INTENSITY | CONVERT;
        let converts_to_y = matches!(format, 0..=3 | 6) && ctl & CONVERSION_BITS == CONVERSION_BITS;
        let supported = match (self.bp[0x43] & 7, format) {
            (0, 0..=3) => converts_to_y, // I4, I8, IA4, IA8
            (0, 6) => ctl & INTENSITY == 0 || converts_to_y, // RGBA8 or YUVA8
            (0, 4) | (3, 6) => ctl & INTENSITY == 0, // RGB565, Z24X8
            (0, 5) => ctl & CONVERSION_BITS == CONVERT, // Opaque RGB5A3
            (0, 8..=12) => ctl & CONVERSION_BITS == CONVERT, // R8, G8, B8, RG8, GB8
            (3, 0 | 9 | 10 | 12) => ctl & CONVERSION_BITS == CONVERT, // Z4, Z8M, Z8L, Z16L
            _ => false,
        };
        if !supported || self.bp[0] & MULTISAMPLE != 0 || ctl & HALF_SIZE != 0 {
            return None;
        }
        let (first, second) = (self.bp[0x53], self.bp[0x54]);
        let tap = |word: u32, field: u32| (word >> (6 * field)) & 63u32;
        let above = tap(first, 0) + tap(first, 1);
        let center = tap(first, 2) + tap(first, 3) + tap(second, 0);
        let below = tap(second, 1) + tap(second, 2);
        let total = above + center + below;
        // The reserved mode 3 behaves like mode 2 (gamma 2.2).
        let gamma = ((ctl >> 7) & 3).min(2) as u8;
        // Default and older checkpoint states may have zero weights with no write history.
        if (total == 0 && self.copy_filter_written != COPY_FILTER_COEFFICIENT_MASKS)
            || (!converts_to_y && gamma == 0 && center == 64 && above == 0 && below == 0)
        {
            return None;
        }
        let clamp = (ctl & 3) as u8;
        let bottom = src.y + src.h;
        if src.x + src.w > EFB_WIDTH as u32
            || bottom > EFB_HEIGHT as u32
            || (above != 0 && src.y == 0 && clamp & 1 == 0)
            || (below != 0 && bottom == EFB_HEIGHT as u32 && clamp & 2 == 0)
        {
            return None;
        }
        Some(CopyFilter {
            above: above as u8,
            center: center as u8,
            below: below as u8,
            clamp,
            gamma,
        })
    }

    fn efb_copy(&mut self, ctl: u32, mem: &dyn Ram) {
        let src = Self::rect(self.bp[0x49], self.bp[0x4A]);
        let addr = (self.bp[0x4B] & 0xFF_FFFF) << 5;
        if ctl & (1 << 14) != 0 {
            // Display copy: the vertical scale is 256 / reg when enabled.
            let scale = if ctl & (1 << 10) != 0 { 256.0 / (self.bp[0x4E] & 0x1FF).max(1) as f32 } else { 1.0 };
            let height = ((src.h as f32 * scale) as u32).clamp(1, 1024);
            self.stats.xfb_copies += 1;
            self.batch.ops.push(Op::Cmd(Cmd::CopyXfb { src, addr, height }));
        } else {
            let half = ctl & (1 << 9) != 0;
            let (w, h) = if half { ((src.w / 2).max(1), (src.h / 2).max(1)) } else { (src.w, src.h) };
            // Bits 3..6 hold the format with its low bit moved to the top.
            let t = (ctl >> 3) & 0xF;
            let format = (t >> 1) | ((t & 1) << 3);
            let tex_format = texture::copy_texture_format(format);
            // A stride wider than the copy's rows: a patch of a wider texture.
            let (bw, _, block_bytes) = texture::block(tex_format);
            let stride = (self.bp[0x4D] & 0x3FF) << 5;
            let stride = if stride as usize > (w as usize).div_ceil(bw) * block_bytes { stride } else { 0 };
            // The destination's bytes now, kept while unchanged (`range_hash`).
            let ram_hash = if stride == 0 {
                let size = texture::level_size(tex_format, w as usize, h as usize);
                let bytes = mem.ram(addr, size).unwrap_or(&[]);
                self.textures.range_hash(addr, size, 0, mem.view(), || (texture::hash(bytes), bytes.len()))
            } else {
                let span = texture::copy_rows(tex_format, w as usize, h as usize, stride as usize).last().map_or(0, |(at, len)| at + len);
                self.textures.range_hash(addr, span, stride as usize, mem.view(), || {
                    let bytes = texture::copy_bytes(mem, addr, tex_format, w as usize, h as usize, stride as usize).unwrap_or_default();
                    (texture::hash(&bytes), bytes.len())
                })
            };
            let id = self.textures.add_efb_copy(addr, w as u16, h as u16, ram_hash);
            self.stats.tex_copies += 1;
            self.batch.ops.push(Op::Cmd(Cmd::CopyTex(CopyTex {
                src,
                id,
                w,
                h,
                half,
                format,
                intensity: ctl & (1 << 15) != 0,
                depth: self.bp[0x43] & 7 == 3,
                efb_alpha: self.efb_alpha(),
                addr,
                tex_format,
                ram_hash,
                stride,
                filter: self.native_copy_filter(src, ctl, format),
            })));
            if stride != 0 && self.patches {
                for (target, x, y) in self.textures.patch_targets(addr, tex_format, w, h, stride) {
                    self.batch.ops.push(Op::Cmd(Cmd::Patch(Patch { copy: id, target, x, y, w, h })));
                }
            }
        }
        if ctl & (1 << 11) != 0 {
            self.clear(src);
        }
    }

    /// The clear after an EFB copy. A clear of colour without alpha (or the
    /// reverse) in an EFB with alpha becomes a masked full-rect draw.
    fn clear(&mut self, rect: Rect) {
        let (ar, gb) = (self.bp[0x4F], self.bp[0x50]);
        let blend = self.bp[0x41];
        let color = [ar as u8, (gb >> 8) as u8, gb as u8, (ar >> 8) as u8];
        let (color_update, mut alpha_update) = (blend & 8 != 0, blend & 0x10 != 0);
        let z = self.bp[0x51] & 0xFF_FFFF;
        let z_update = self.bp[0x40] & 0x10 != 0;
        if !self.efb_alpha() {
            alpha_update = color_update;
        }
        if color_update == alpha_update {
            self.batch.ops.push(Op::Cmd(Cmd::Clear(Clear { rect, color, z, color_update, alpha_update, z_update })));
            return;
        }
        if z_update {
            self.batch.ops.push(Op::Cmd(Cmd::Clear(Clear { rect, color, z, color_update: false, alpha_update: false, z_update })));
        }
        self.batch.ops.push(Op::ClearQuad { rect, color, z, color_update });
    }

    fn scissor(&self) -> Rect {
        let (tl, br) = (self.bp[0x20], self.bp[0x21]);
        let (ox, oy) = self.scissor_offset();
        let x0 = ((tl >> 12) & 0x7FF) as i32 - ox as i32;
        let y0 = (tl & 0x7FF) as i32 - oy as i32;
        let x1 = ((br >> 12) & 0x7FF) as i32 - ox as i32 + 1;
        let y1 = (br & 0x7FF) as i32 - oy as i32 + 1;
        let cx = |v: i32, m: f32| v.clamp(0, m as i32) as u32;
        let (x0, y0, x1, y1) = (cx(x0, EFB_WIDTH), cx(y0, EFB_HEIGHT), cx(x1, EFB_WIDTH), cx(y1, EFB_HEIGHT));
        Rect { x: x0, y: y0, w: x1.saturating_sub(x0), h: y1.saturating_sub(y0) }
    }

    /// BP 0x59, in pixels (the register holds half the offset, biased by 342).
    fn scissor_offset(&self) -> (f32, f32) {
        let o = self.bp[0x59];
        (((o & 0x3FF) * 2) as f32, (((o >> 10) & 0x3FF) * 2) as f32)
    }

    /// Texture id for texture map `map`, decoding it if needed.
    fn texture(&mut self, map: usize, mem: &dyn Ram) -> (u32, u32, u32) {
        let r = |base: usize| self.bp[base + (map & 3) + if map >= 4 { 0x20 } else { 0 }];
        let (mode0, mode1, image0, image1, image2, image3, tlut) = (r(0x80), r(0x84), r(0x88), r(0x8C), r(0x90), r(0x94), r(0x98));
        let regs = [mode0, mode1, image0, image1, image2, image3, tlut];
        if let Some((m, epoch, result)) = self.tex_memo[map] {
            if m == regs && epoch == self.textures.epoch {
                return result;
            }
        }
        let w = (image0 & 0x3FF) + 1;
        let h = ((image0 >> 10) & 0x3FF) + 1;
        let format = (image0 >> 20) & 0xF;
        let mipmapped = (mode0 >> 5) & 3 != 0;
        let max_levels = 32 - w.max(h).leading_zeros();
        let levels = if mipmapped { (((mode1 >> 8) & 0xFF) / 16 + 1).min(max_levels) } else { 1 };
        let mut size = 0;
        let (mut lw, mut lh) = (w as usize, h as usize);
        for _ in 0..levels {
            size += texture::level_size(format, lw, lh);
            lw = (lw / 2).max(1);
            lh = (lh / 2).max(1);
        }
        // Preloaded textures (image1 bit 21) are read from TMEM, not RAM;
        // their key carries the TMEM address with the top bit set.
        let preloaded = image1 & (1 << 21) != 0;
        let (addr, tmem_data) = if preloaded {
            let even = (image1 & 0x7FFF) as usize * 32;
            let odd = (image2 & 0x7FFF) as usize * 32;
            let get = |at: usize, n: usize| &self.tmem[at.min(self.tmem.len())..(at + n).min(self.tmem.len())];
            let data = if format == texture::RGBA8 {
                let mut d = Vec::with_capacity(size);
                for b in 0..size / 64 {
                    d.extend_from_slice(get(even + 32 * b, 32));
                    d.extend_from_slice(get(odd + 32 * b, 32));
                }
                d
            } else {
                get(even, size).to_vec()
            };
            (0x8000_0000 | even as u32, Some(data))
        } else {
            ((image3 & 0xFF_FFFF) << 5, None)
        };
        let key = TexKey {
            addr,
            width: w as u16,
            height: h as u16,
            format,
            levels: levels as u8,
            tlut: if texture::is_paletted(format) { tlut & 0x3FF } else { 0 },
            tlut_format: if texture::is_paletted(format) { (tlut >> 10) & 3 } else { 0 },
        };
        let data = match &tmem_data {
            Some(d) => d.as_slice(),
            None => mem.ram(addr, size).unwrap_or(&[]),
        };
        let tlut_bytes: &[u8] = if texture::is_paletted(format) {
            let start = ((tlut & 0x3FF) << 9) as usize;
            let len = texture::palette_entries(format) * 2;
            &self.tmem[start.min(self.tmem.len())..(start + len).min(self.tmem.len())]
        } else {
            &[]
        };
        // Bytes read from RAM on the GX thread are hashed per chunk written.
        let view = if tmem_data.is_some() { None } else { mem.view() };
        let id = self.textures.lookup(key, data, tlut_bytes, view);
        // Sampler key: wrap s/t, mag, min filter, LOD bias, max LOD (if
        // mipmapped), and bit 24 for a texture pack's image, whose own mip
        // levels are all used.
        let sampler = (mode0 & 0x1_FFFF) | if mipmapped { (levels - 1) << 20 } else { 0 } | if self.textures.is_replaced(id) { 1 << 24 } else { 0 };
        let result = (id, sampler, w | h << 16);
        self.tex_memo[map] = Some((regs, self.textures.epoch, result));
        result
    }

    fn shading(&mut self, mem: &dyn Ram) -> Shading {
        let mut s = [0u32; SHADING_WORDS];
        let bp = &self.bp;
        s[sh::GENMODE] = bp[0x00];
        s[sh::TREF..sh::TREF + 8].copy_from_slice(&bp[0x28..0x30]);
        s[sh::ENV..sh::ENV + 32].copy_from_slice(&bp[0xC0..0xE0]);
        s[sh::KSEL..sh::KSEL + 8].copy_from_slice(&bp[0xF6..0xFE]);
        for i in 0..4 {
            s[sh::TEV_COLOR + 2 * i] = self.tev_color[i][0];
            s[sh::TEV_COLOR + 2 * i + 1] = self.tev_color[i][1];
            s[sh::TEV_KONST + 2 * i] = self.tev_konst[i][0];
            s[sh::TEV_KONST + 2 * i + 1] = self.tev_konst[i][1];
        }
        s[sh::ALPHA_TEST] = bp[0xF3];
        s[sh::PE_CONTROL] = bp[0x43];
        s[sh::CONST_ALPHA] = bp[0x42];
        s[sh::BLEND] = bp[0x41];
        s[sh::IND_CMD..sh::IND_CMD + 16].copy_from_slice(&bp[0x10..0x20]);
        s[sh::IREF] = bp[0x27];
        s[sh::IND_SCALE] = bp[0x25];
        s[sh::IND_SCALE + 1] = bp[0x26];
        s[sh::IND_MTX..sh::IND_MTX + 9].copy_from_slice(&bp[0x06..0x0F]);
        for i in 0..8 {
            s[sh::SU_SIZE + i] = ((bp[0x30 + 2 * i] & 0xFFFF) + 1) | (((bp[0x31 + 2 * i] & 0xFFFF) + 1) << 16);
        }
        s[sh::FOG..sh::FOG + 5].copy_from_slice(&bp[0xEE..0xF3]);
        s[sh::FOG_RANGE..sh::FOG_RANGE + 6].copy_from_slice(&bp[0xE8..0xEE]);
        s[sh::FOG_WIDTH] = self.xf.viewport()[0].abs().to_bits();
        s[sh::ZTEX] = bp[0xF4];
        s[sh::ZTEX + 1] = bp[0xF5];
        if (bp[0x00] >> 19) & 1 != 0 {
            // The plane itself comes from the transform half.
            s[sh::FLAGS] |= FLAG_ZFREEZE;
        }

        // Texture maps used by enabled TEV stages and indirect stages.
        let stages = ((bp[0x00] >> 10) & 0xF) as usize + 1;
        let ind_stages = ((bp[0x00] >> 16) & 7) as usize;
        let mut used = 0u8;
        for st in 0..stages {
            let t = bp[0x28 + st / 2] >> (12 * (st & 1));
            if (t >> 6) & 1 != 0 {
                used |= 1 << (t & 7);
            }
        }
        for i in 0..ind_stages {
            used |= 1 << ((bp[0x27] >> (6 * i)) & 7);
        }
        for m in 0..8 {
            s[sh::TEX + m] = NO_TEXTURE;
            if used & (1 << m) != 0 {
                let (id, sampler, size) = self.texture(m, mem);
                s[sh::TEX + m] = id;
                s[sh::SAMPLER + m] = sampler;
                s[sh::TEX_SIZE + m] = size;
            }
        }
        Shading(s)
    }

    /// VAT `vat`'s vertex layout under the current CP registers.
    fn layout(&mut self, vat: usize) -> Layout {
        let cp = &self.cp;
        *self.layouts[vat].get_or_insert_with(|| Layout::new(cp, vat))
    }

    fn draw(&mut self, op: u8, n: usize, data: &[u8], mem: &dyn Ram) {
        if self.drop_draws {
            return;
        }
        self.stats.draws += 1;
        self.stats.vertices += n as u64;
        if n == 0 {
            return;
        }
        let prim = op & 0xF8;
        match prim {
            0xA8 | 0xB0 => self.stats.lines += 1,
            0xB8 => self.stats.points += 1,
            _ => {}
        }
        // Draws too short for one triangle, line or point draw nothing.
        let draws = match prim {
            0x80 | 0x88 => n >= 4,
            0x90 | 0x98 | 0xA0 => n >= 3,
            0xA8 | 0xB0 => n >= 2,
            _ => true,
        };
        if !draws {
            return;
        }
        let layout = self.layout((op & 7) as usize);
        let (pm, tm) = self.xf.default_matrices();
        let (ox, oy) = self.scissor_offset();
        let screen = xf::Screen { offset_x: ox, offset_y: oy };
        let has_color = [layout.has_color(0), layout.has_color(1)];
        let arrays = vertex::Arrays::new(&self.cp, &layout, mem);
        let chunks = data.chunks_exact(layout.size.max(1)).take(n);
        let n = chunks.len() as u32;
        // Triangles for a renderer that decodes and transforms them are
        // pulled ([`pull`]); the rest are transformed on the CPU, as are all
        // while frame interpolation or players' windows move vertices on the
        // CPU, formats without a plan, and arrays outside RAM.
        let pulled = if self.gpu_vertices && prim < 0xA8 && !self.records_next && !self.views_on { self.pull_draw(&layout, data, n, pm, mem) } else { None };
        let first = match pulled {
            Some(_) => 0,
            None => {
                // Each vertex is read straight into its slot, which starts as
                // the template (defaults); see `Layout::read_into`.
                let first = self.batch.raws.len() as u32;
                self.batch.raws.resize(first as usize + n as usize, vertex::Layout::template(pm, tm));
                for (v, d) in self.batch.raws[first as usize..].iter_mut().zip(chunks) {
                    layout.read_into(v, &self.cp, d, &arrays, mem);
                }
                first
            }
        };
        let shading = match self.last_shading {
            // Nothing changed since the last draw: its block, which is the
            // batch's last unless the batch is new.
            Some((_, epoch)) if epoch == self.textures.epoch && !self.batch.shadings.is_empty() => self.batch.shadings.len() as u32 - 1,
            Some((s, epoch)) if epoch == self.textures.epoch => {
                self.batch.shadings.push(s);
                self.batch.shadings.len() as u32 - 1
            }
            _ => {
                let shading = self.shading(mem);
                self.last_shading = Some((shading, self.textures.epoch));
                match self.batch.shadings.last() {
                    Some(last) if *last == shading => self.batch.shadings.len() as u32 - 1,
                    _ => {
                        self.batch.shadings.push(shading);
                        self.batch.shadings.len() as u32 - 1
                    }
                }
            }
        };
        let raster = Raster {
            blend: self.bp[0x41] & 0xFFFF,
            zmode: self.bp[0x40] & 0x1F,
            cull: (self.bp[0x00] >> 14) & 3,
            efb_alpha: self.efb_alpha(),
        };
        let scissor = self.scissor();
        self.batch.ops.push(Op::Draw(DrawOp { op, first, n, has_color, screen, shading, raster, scissor, field_mask: self.field_mask, line_point: self.bp[0x22], same_matrices: !layout.has_matrix_indices(), pulled }));
    }

    /// A draw of `n` vertices at `data` for the renderer to decode and
    /// transform: its bytes and the array elements it indexes copied to the
    /// field's pull buffer (arrays once a field while unwritten). None if
    /// it cannot be: no plan for the format, no watched RAM to read (inline
    /// decoding), an array outside RAM, or the field's 65,536 pulled draws.
    fn pull_draw(&mut self, layout: &Layout, data: &[u8], n: u32, pm: u8, mem: &dyn Ram) -> Option<back::PullOp> {
        let format = layout.pulled()?;
        let view = mem.view()?;
        if self.pulling.draws > 0xFFFF {
            return None;
        }
        let mut draw = [0u32; pull::DRAW_WORDS];
        for (a, r) in layout.index_ranges(data, n as usize).iter().enumerate() {
            let Some((lo, hi, size)) = *r else { continue };
            let (base, stride) = (self.cp.array_base[a], self.cp.array_stride[a]);
            let start = u64::from(base) + u64::from(lo) * u64::from(stride);
            let end = u64::from(base) + u64::from(hi) * u64::from(stride) + u64::from(size);
            if end > u64::from(u32::MAX) {
                return None;
            }
            draw[pull::DRAW_ARRAYS + a] = self.pulling.array(a, base, start as u32, end as u32, view, &mut self.batch.pull)?;
            draw[pull::DRAW_STRIDES + a / 4] |= stride << (8 * (a % 4));
        }
        draw[0] = self.pulling.append(&data[..n as usize * layout.size], &mut self.batch.pull);
        draw[1] = self.pulling.format(format, &mut self.batch.pull_formats);
        self.pulling.draws += 1;
        let first_pnmtx = if layout.has_pnmtx() { data[0] & 0x3F } else { pm };
        Some(back::PullOp { draw, full: layout.has_matrix_indices(), first_pnmtx })
    }
}

/// Pixels to clip-space units at `w`.
fn px(dx: f32, dy: f32, w: f32) -> (f32, f32) {
    (dx / (EFB_WIDTH / 2.0) * w, dy / (EFB_HEIGHT / 2.0) * w)
}

pub(crate) fn line_quad(out: &mut Vec<Vertex>, a: Vertex, b: Vertex, width: f32) {
    let (ax, ay) = (a.pos[0] / a.pos[3] * EFB_WIDTH / 2.0, a.pos[1] / a.pos[3] * EFB_HEIGHT / 2.0);
    let (bx, by) = (b.pos[0] / b.pos[3] * EFB_WIDTH / 2.0, b.pos[1] / b.pos[3] * EFB_HEIGHT / 2.0);
    let (dx, dy) = (bx - ax, by - ay);
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    let (nx, ny) = (-dy / len * width / 2.0, dx / len * width / 2.0);
    let off = |v: Vertex, s: f32| {
        let mut v = v;
        let (ox, oy) = px(nx * s, ny * s, v.pos[3]);
        v.pos[0] += ox;
        v.pos[1] += oy;
        v
    };
    let (a0, a1, b0, b1) = (off(a, 1.0), off(a, -1.0), off(b, 1.0), off(b, -1.0));
    out.extend([a0, b0, b1, a1]);
}

pub(crate) fn point_quad(out: &mut Vec<Vertex>, p: Vertex, size: f32) {
    let c = |sx: f32, sy: f32| {
        let mut v = p;
        let (ox, oy) = px(sx * size / 2.0, sy * size / 2.0, v.pos[3]);
        v.pos[0] += ox;
        v.pos[1] += oy;
        v
    };
    out.extend([c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_preserves_vertex_bits_and_field_order() {
        let mut output = Output::default();
        for i in 0..2u32 {
            let base = i * 32;
            output.vertices.push(Vertex {
                pos: [0.0, -0.0, f32::from_bits(0x7fc0_0001 + i), i as f32],
                color: std::array::from_fn(|c| {
                    std::array::from_fn(|n| (base + (4 * c + n) as u32 + 1) as f32)
                }),
                tex: std::array::from_fn(|t| {
                    std::array::from_fn(|n| (base + (3 * t + n) as u32 + 9) as f32)
                }),
            });
        }
        output.indices.extend([0, 1, 0]);
        // Two 36-word vertices followed by three indices, as in the buffered digest.
        assert_eq!(output.digest(), 0xaef2_8dd2_c149_3573);
    }

    #[test]
    fn copy_filter_preserves_normalized_command_digest_input() {
        let normalized = CopyFilter {
            above: 16,
            center: 32,
            below: 16,
            clamp: 3,
            gamma: 0,
        };
        assert_eq!(
            format!("{normalized:?}"),
            "CopyFilter { above: 16, below: 16, clamp: 3 }"
        );
        let amplified = CopyFilter {
            center: 64,
            ..normalized
        };
        assert_eq!(
            format!("{amplified:?}"),
            "CopyFilter { above: 16, below: 16, clamp: 3, center: 64 }"
        );
        let corrected = CopyFilter { gamma: 1, ..normalized };
        assert_eq!(
            format!("{corrected:?}"),
            "CopyFilter { above: 16, below: 16, clamp: 3, gamma: 1 }"
        );
    }

    #[test]
    fn world_window_matches_projecting_through_it() {
        // A world point in view space (the camera at the origin), the world
        // viewport, and the game camera's projection.
        let (cam, win, off) = ([2000.0f32, 1100.0], [480.0f32, 264.0], [700.0f32, -200.0]);
        let vp = [320.0, -228.0, 16_777_216.0, 662.0, 570.0, 16_777_216.0];
        let screen = xf::Screen { offset_x: 342.0, offset_y: 342.0 };
        let proj = |w: f32, h: f32, ox: f32, oy: f32| [2.0 / w, -2.0 / w * ox, 2.0 / h, -2.0 / h * oy, -5e-5, -1.0];
        let p = [640.0, -150.0, -10.0];
        let mut v = Vertex { pos: xf::project(p, &proj(cam[0], cam[1], 0.0, 0.0), true, &vp, screen), ..Default::default() };
        let half = (EFB_WIDTH / 2.0, EFB_HEIGHT / 2.0);
        let world = World { ranges: vec![(0, 1)], camera: WorldCamera { size: cam, ..Default::default() }, map: [vp[0] / half.0, (vp[3] - screen.offset_x) / half.0 - 1.0, vp[1] / half.1, (vp[4] - screen.offset_y) / half.1 - 1.0], ..Default::default() };
        world.apply(std::slice::from_mut(&mut v), &xf::View { offset: off, size: win }, None);
        let want = xf::project(p, &proj(win[0], win[1], off[0], off[1]), true, &vp, screen);
        for i in 0..4 {
            assert!((v.pos[i] - want[i]).abs() < 1e-4, "{i}: {:?} vs {:?}", v.pos, want);
        }
    }

    #[test]
    fn applying_into_matches_copying_then_applying() {
        let src: Vec<Vertex> = (0..12).map(|i| Vertex { pos: [i as f32, -(i as f32), 0.5, 1.0 + i as f32 / 8.0], ..Default::default() }).collect();
        let layer = Layer { first: 6, count: 2, z: -3000, scale: 1.0, t: [0.0; 2] };
        let world = World { ranges: vec![(1, 3), (5, 4), (11, 5)], layers: vec![layer], camera: WorldCamera { size: [800.0, 440.0], ..Default::default() }, map: [0.9, -0.1, 0.8, 0.2] };
        let view = xf::View { offset: [120.0, -40.0], size: [416.0, 228.0] };
        let mut want = src.clone();
        world.apply(&mut want, &view, None);
        let mut got = vec![Vertex::default(); src.len()];
        world.apply_into(&src, &mut got, &view, None);
        assert_eq!(got, want);
        assert_ne!(got, src);
    }

    fn bp(v: u32) -> [u8; 5] {
        let b = v.to_be_bytes();
        [0x61, b[0], b[1], b[2], b[3]]
    }

    #[test]
    fn fragmented_fifo_keeps_list_state_and_one_shot_tev_mask() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut list = vec![0x08, 0xac, 0, 0, 0x20, 0, 0x08, 0xbc, 0, 0, 1, 8];
        list.extend([0x20, 0, 2, 0x10, 3]); // XF words 3..5 from array 12, index 2
        list.extend(bp(0xe012_3456));
        list.extend(bp(0xe080_abcd));
        list.extend(bp(0xfe00_00ff));
        mem.ram_mut(0x1000, list.len()).unwrap().copy_from_slice(&list);
        mem.write_u32(0x2010, 0x1234_5678).unwrap();
        mem.write_u32(0x2014, 0x89ab_cdef).unwrap();

        let mut fifo = vec![0x40, 0, 0, 0x10, 0];
        fifo.extend((list.len() as u32).to_be_bytes());
        fifo.extend(bp(0xe000_0011)); // mask leaves the konst selector intact
        fifo.extend(bp(0xe100_2222));
        fifo.extend(bp(0x4700_1234));
        let mut g = Gpu::default();
        let mut events = Vec::new();
        for (i, byte) in fifo.iter().enumerate() {
            assert!(events.is_empty());
            assert_eq!(g.stats.display_lists, if i < 9 { 0 } else { 1 });
            g.feed(std::slice::from_ref(byte), &mem, &mut events);
        }
        assert_eq!(events, [Event::TokenInt(0x1234)]);
        assert_eq!(g.stats.bad_opcodes, 0);
        assert_eq!(&g.xf.mem[3..5], &[0x1234_5678, 0x89ab_cdef]);
        assert_eq!(g.tev_color[0], [0x12_3456, 0x2222]);
        assert_eq!(g.tev_konst[0], [0x80_ab11, 0]);
        assert!(g.pending.is_empty());
    }

    #[test]
    fn decodes_a_quad_and_bp_events() {
        let mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut g = Gpu::default();
        let mut s = Vec::new();
        // VCD: position direct; VAT0: XY f32 (one position element pair).
        s.extend([0x08, 0x50, 0, 0, 0x02, 0x00]);
        s.extend([0x08, 0x70, 0, 0, 0, 0x08]); // pos fmt f32 (4 << 1), XY
        // XF: one colour channel, ortho identity-ish projection and a viewport.
        s.extend([0x10, 0x00, 0x00, 0x10, 0x09, 0, 0, 0, 1]);
        s.extend([0x10, 0x00, 0x00, 0x10, 0x26, 0, 0, 0, 1]);
        s.extend(bp(0x4500_0001));
        s.extend([0x80, 0x00, 0x04]);
        for (x, y) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            s.extend(x.to_be_bytes());
            s.extend(y.to_be_bytes());
        }
        s.extend(bp(0x4700_1234));
        let mut ev = Vec::new();
        let (a, b) = s.split_at(20);
        g.feed(a, &mem, &mut ev);
        g.feed(b, &mem, &mut ev);
        assert_eq!(ev, vec![Event::Finish, Event::TokenInt(0x1234)]);
        assert_eq!(g.stats.bad_opcodes, 0);
        let out = g.take_output();
        // One quad: four vertices, two triangles.
        assert_eq!(out.vertices.len(), 4);
        assert_eq!(out.model.len(), 4);
        assert_eq!(out.indices, vec![0, 1, 2, 0, 2, 3]);
        assert_eq!(out.records.len(), 1);
        assert_eq!((out.records[0].first, out.records[0].count), (0, 4));
        assert_eq!(out.cmds.len(), 1);
        assert!(matches!(out.cmds[0], Cmd::Draw(Draw { first: 0, count: 6, .. })));
    }

    #[test]
    fn bp_mask_limits_the_next_write() {
        let mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut g = Gpu::default();
        let mut ev = Vec::new();
        let mut s = Vec::new();
        s.extend(bp(0xF6_00_00_0F));
        s.extend(bp(0xFE_00_00_F3));
        s.extend(bp(0xF6_00_00_F0));
        g.feed(&s, &mem, &mut ev);
        assert_eq!(g.bp[0xF6], 0xFC);
    }

    #[test]
    fn field_mask_register_snapshots_preserve_legacy_rendering() {
        use guest_mem::snap::Snap;

        let mut legacy = Gpu::default();
        // Legacy checkpoints could contain the raw word without applying it.
        legacy.bp[0x44] = 1;
        let mut save = Snap::saver();
        legacy.snap_regs(&mut save);
        let bytes = save.into_bytes();
        assert_eq!(&bytes[..4], b"GXR ");

        let mut gpu = Gpu::default();
        let mem = Mem::new(Box::new(guest_mem::NullMmio));
        gpu.feed(&bp(0x4400_0000), &mem, &mut Vec::new());
        assert_eq!(gpu.field_mask, 0);
        let mut load = Snap::loader(bytes);
        gpu.snap_regs(&mut load);
        load.finish().unwrap();
        assert_eq!(gpu.field_mask, BOTH_FIELDS);
        assert_eq!(gpu.bp[0x44], 1);

        gpu.feed(&bp(0xfe00_0001), &mem, &mut Vec::new());
        gpu.feed(&bp(0x4400_0000), &mem, &mut Vec::new());
        assert_eq!(gpu.field_mask, 2);
        let mut save = Snap::saver();
        gpu.snap_regs(&mut save);
        let bytes = save.into_bytes();
        assert_eq!(&bytes[..4], b"GXR2");
        let mut load = Snap::loader(bytes);
        legacy.snap_regs(&mut load);
        load.finish().unwrap();
        assert_eq!(legacy.field_mask, 2);
    }

    #[test]
    fn explicit_zero_copy_filter_survives_bp_masks_and_checkpoints() {
        use guest_mem::snap::Snap;

        let mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut gpu = Gpu::default();
        let feed = |gpu: &mut Gpu, words: &[u32]| {
            let fifo: Vec<_> = words.iter().flat_map(|&word| bp(word)).collect();
            gpu.feed(&fifo, &mem, &mut Vec::new());
        };
        let copy = |gpu: &mut Gpu| {
            feed(gpu, &[0x4900_0000, 0x4a00_0c03, 0x4b00_0100, 0x4d00_0002, 0x5200_0063]);
            let out = gpu.take_output();
            let [Cmd::CopyTex(copy)] = out.cmds.as_slice() else {
                panic!("expected one RGBA8 copy");
            };
            copy.filter
        };
        let save = |gpu: &mut Gpu| {
            let mut snap = Snap::saver();
            gpu.snap_regs(&mut snap);
            snap.into_bytes()
        };
        let restore = |gpu: &mut Gpu, bytes| {
            let mut snap = Snap::loader(bytes);
            gpu.snap_regs(&mut snap);
            snap.finish().unwrap();
        };

        let legacy = save(&mut gpu);
        assert!(copy(&mut gpu).is_none());
        feed(&mut gpu, &[0x5300_0000, 0xfefc_0000, 0x54fc_0000]); // Reserved bits only in 0x54.
        assert!(copy(&mut gpu).is_none());
        feed(&mut gpu, &[0xfe03_0000, 0x5400_0000]); // Two of eighteen coefficient bits.
        assert!(copy(&mut gpu).is_none());
        feed(&mut gpu, &[0xfe00_ffff]); // Other coefficient bits and the next write cross restore.
        let partial = save(&mut gpu);
        let mut loaded = Gpu::default();
        restore(&mut loaded, partial.clone());
        feed(&mut loaded, &[0x5400_0000]);
        let zero = copy(&mut loaded).expect("every coefficient bit was explicitly zeroed");
        assert_eq!((zero.above, zero.center, zero.below), (0, 0, 0));
        assert_eq!(&partial[..4], b"GXR3");

        feed(&mut loaded, &[0x4400_0001]);
        let complete = save(&mut loaded);
        assert_eq!(&complete[..4], b"GXR3");
        restore(&mut gpu, complete);
        assert_eq!(gpu.field_mask, 1);
        assert!(copy(&mut gpu).is_some());

        let mut legacy_field = Gpu::default();
        feed(&mut legacy_field, &[0x4400_0002]);
        let legacy_field = save(&mut legacy_field);
        assert_eq!(&legacy_field[..4], b"GXR2");
        restore(&mut gpu, legacy_field);
        assert_eq!(gpu.field_mask, 2);
        assert!(copy(&mut gpu).is_none());

        assert_eq!(&legacy[..4], b"GXR ");
        restore(&mut loaded, legacy);
        assert_eq!(loaded.field_mask, BOTH_FIELDS);
        assert!(copy(&mut loaded).is_none());
    }

    #[test]
    fn copy_format_is_unscrambled() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        mem.write_u32(0x8000_0000, 0).unwrap();
        let mut g = Gpu::default();
        let mut ev = Vec::new();
        let mut s = Vec::new();
        s.extend(bp(0x4900_0000));
        s.extend(bp(0x4A00_0000 | (7 << 10) | 7)); // 8x8
        s.extend(bp(0x4B00_0100));
        // Copy format 8 (R8): bits 3..6 hold 0b0001 (the format's top bit moved to the bottom).
        s.extend(bp(0x5200_0000 | (1 << 3)));
        g.feed(&s, &mem, &mut ev);
        let out = g.take_output();
        let Cmd::CopyTex(c) = out.cmds[0] else { panic!("expected a texture copy") };
        assert_eq!((c.format, c.tex_format, c.addr), (8, texture::I8, 0x2000));
    }

    #[test]
    fn texture_copy_filters_require_rgb8_and_canonical_conversion_bits() {
        let mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut gpu = Gpu::default();
        let mut stream = Vec::new();
        stream.extend(bp(0x4900_0000));
        stream.extend(bp(0x4a00_0c07)); // 8x4
        stream.extend(bp(0x4b00_0100));
        stream.extend(bp(0x4d00_0001));
        stream.extend(bp(0x5300_0010 | (32 << 12)));
        stream.extend(bp(0x5400_0000 | (16 << 6)));
        let mut expected = Vec::new();
        for pixel_format in [0, 1, 2] {
            stream.extend(bp(0x4300_0000 | pixel_format));
            for (format, required) in [(0, 3), (1, 3), (2, 3), (3, 3), (5, 2), (8, 2)] {
                let control = 0x5200_0003 | ((format & 7) << 4) | (format & 8);
                for flags in 0..4 {
                    stream.extend(bp(control | (flags << 15)));
                    expected.push((format, pixel_format == 0 && flags == required));
                }
            }
        }
        gpu.feed(&stream, &mem, &mut Vec::new());
        let out = gpu.take_output();
        let actual: Vec<_> = out.cmds.iter().map(|cmd| {
            let Cmd::CopyTex(copy) = cmd else { panic!("expected a texture copy") };
            (copy.format, copy.filter.is_some())
        }).collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn tmem_preload_feeds_textures() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        for i in 0..32u32 {
            mem.write_u8(0x8000_2000 + i, i as u8 + 1).unwrap();
        }
        let mut g = Gpu::default();
        let mut ev = Vec::new();
        let mut s = Vec::new();
        s.extend(bp(0x6000_0100)); // RAM 0x2000
        s.extend(bp(0x6100_0010)); // TMEM 0x200
        s.extend(bp(0x6300_0001)); // one line
        g.feed(&s, &mem, &mut ev);
        assert_eq!(g.stats.tmem_preloads, 1);
        assert_eq!(&g.tmem[0x200..0x204], &[1, 2, 3, 4]);
    }

    #[test]
    fn masked_clear_becomes_a_draw() {
        let mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut g = Gpu::default();
        let mut ev = Vec::new();
        let mut s = Vec::new();
        s.extend(bp(0x4300_0001)); // RGBA6_Z24: the EFB has alpha
        s.extend(bp(0x4100_0008)); // colour update only
        s.extend(bp(0x4A00_0000 | (15 << 10) | 15));
        s.extend(bp(0x4F00_FF11)); // A=FF R=11
        s.extend(bp(0x5200_0000 | (1 << 11) | (1 << 14)));
        g.feed(&s, &mem, &mut ev);
        let out = g.take_output();
        assert!(matches!(out.cmds[1], Cmd::Draw(Draw { count: 6, raster: Raster { blend: 8, .. }, .. })));
        assert_eq!(out.shadings[0].0[sh::FLAGS], FLAG_CLEAR);
    }
}
