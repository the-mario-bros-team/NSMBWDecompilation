//! The second half of GX decoding: transform, lighting and building the
//! field's [`Output`]. It needs no guest RAM: the first half ([`Gpu`]) loads
//! vertices and resolves textures and sends [`Op`]s in batches, so this half
//! can run on its own thread.
//!
//! [`Gpu`]: crate::Gpu

use crate::host_draw::HostDrawError;
use crate::vertex::RawVertex;
use crate::xf::{self, Xf};
use crate::{depth_plane, hash_words, line_quad, point_quad, screen_point, sh, Cmd, Draw, DrawRecord, Output, Raster, Rect, Shading, Vertex, BOTH_FIELDS, EFB_HEIGHT, EFB_WIDTH, FLAG_CLEAR, FLAG_ZFREEZE, NO_TEXTURE, SHADING_WORDS};

pub(crate) fn triangle_strip_indices(vertex_count: u32) -> impl Iterator<Item = [u32; 3]> {
    (2..vertex_count).map(|i| {
        if i % 2 == 0 {
            [i - 2, i - 1, i]
        } else {
            [i - 1, i - 2, i]
        }
    })
}

/// One step for [`Back`], in stream order.
pub(crate) enum Op {
    /// An XF register or memory write (matrices, lights, setup).
    Xf { addr: u32, v: u32 },
    Draw(DrawOp),
    /// A command that goes to the output as it is (copies, clears, pokes).
    Cmd(Cmd),
    /// A clear of colour or alpha only, as a masked full-rectangle draw.
    ClearQuad { rect: Rect, color: [u8; 4], z: u32, color_update: bool },
    /// The aspect 16:9 projections are widened to from here (0: none).
    Wide(f32),
    /// The game camera for the draws after it (`Gpu::set_world`).
    World(Option<crate::WorldCamera>),
    /// Each player's window (`Gpu::set_views`).
    Views([Option<xf::View>; 4]),
}

/// A draw as the first half loaded it.
pub(crate) struct DrawOp {
    pub op: u8,
    /// Where its vertices start in [`Batch::raws`], and how many.
    pub first: u32,
    pub n: u32,
    /// The renderer decodes and transforms this draw's vertices (they are
    /// not in `raws`).
    pub pulled: Option<PullOp>,
    pub has_color: [bool; 2],
    pub screen: xf::Screen,
    /// Index in [`Batch::shadings`]; the z-freeze plane is filled in here.
    pub shading: u32,
    pub raster: Raster,
    pub scissor: Rect,
    pub field_mask: u8,
    /// Lines and points: their width and point size (BP 0x22).
    pub line_point: u32,
    /// The vertex format carries no matrix indices: every vertex uses the
    /// default matrices.
    pub same_matrices: bool,
}

/// A pulled draw ([`crate::pull`]) as the decode thread sent it: its
/// [`Output::pull_draws`] entry but the state (filled in here), whether its
/// vertices carry matrix indices, and its first vertex's position matrix.
pub(crate) struct PullOp {
    pub draw: [u32; crate::pull::DRAW_WORDS],
    pub full: bool,
    pub first_pnmtx: u8,
}

/// Ops with the vertices and shading blocks they refer to.
#[derive(Default)]
pub(crate) struct Batch {
    pub ops: Vec<Op>,
    pub raws: Vec<RawVertex>,
    /// What pulled draws added to the field's [`Output::pull`] and
    /// [`Output::pull_formats`] (appended in order, so the decode thread's
    /// offsets hold).
    pub pull: Vec<u8>,
    pub pull_formats: Vec<crate::pull::Format>,
    pub shadings: Vec<Shading>,
}

impl Batch {
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }

    /// Empty, keeping the capacity.
    fn clear(&mut self) {
        self.ops.clear();
        self.raws.clear();
        self.pull.clear();
        self.pull_formats.clear();
        self.shadings.clear();
    }
}

pub(crate) struct Back {
    /// The XF state, kept in step with the first half's by [`Op::Xf`].
    xf: Xf,
    /// Whether this field keeps what frame interpolation needs
    /// ([`Output::model`], [`Output::records`]); changes only between fields,
    /// so `model` stays aligned with `vertices`.
    records: bool,
    /// The last [`xf::DrawSetup`] and the XF generation it was built for.
    setup: Option<(u64, xf::DrawSetup)>,
    /// A finished field's buffers, for the next [`Back::take_output`].
    spare: Option<Output>,
    scratch_verts: Vec<Vertex>,
    scratch_model: Vec<([f32; 3], u8)>,
    /// Depth plane of the last triangle drawn without z-freeze.
    zplane: [f32; 3],
    /// The game camera while in a course (`Op::World`).
    world_camera: Option<crate::WorldCamera>,
    /// Time spent applying batches on the transform thread this field.
    busy: std::time::Duration,
    /// The last draw's shading block: its index in the batch being applied
    /// and in the output (when it had no z-freeze plane), so the next draw
    /// with the same block neither copies nor compares it.
    last_shading: Option<(u32, u32)>,
    /// Pulled draws (the renderer transforms them): the setup block written
    /// last (the XF generation it is for, its offset in
    /// [`Output::xf_blocks`]), whether matrix memory was written since the
    /// last state, and that state (its index, whether its matrix block holds
    /// all of matrix memory, scissor offset).
    setup_block: Option<(u64, u32)>,
    matrices_changed: bool,
    pulled_state: Option<(u32, bool, xf::Screen)>,
    /// A pulled draw whose first triangle sets the z-freeze plane: the
    /// triangle's indices. Worked out only when a frozen draw needs it
    /// ([`Back::resolve_plane`]).
    plane_src: Option<[u32; 3]>,
    out: Output,
}

impl Default for Back {
    fn default() -> Self {
        Self { xf: Xf::default(), records: true, setup: None, spare: None, scratch_verts: Vec::new(), scratch_model: Vec::new(), zplane: [0.0; 3], world_camera: None, busy: Default::default(), last_shading: None, setup_block: None, matrices_changed: true, pulled_state: None, plane_src: None, out: Output::default() }
    }
}

impl Back {
    pub fn apply(&mut self, batch: &Batch) {
        self.out.pull.extend_from_slice(&batch.pull);
        self.out.pull_formats.extend_from_slice(&batch.pull_formats);
        // Shading indices are the batch's own.
        self.last_shading = None;
        for op in &batch.ops {
            match op {
                Op::Xf { addr, v } => {
                    // Position, texture and normal matrices go in the
                    // matrix block; the rest bumps the setup's generation.
                    if *addr < 0x500 {
                        self.matrices_changed = true;
                    }
                    self.xf.write(*addr, *v);
                }
                Op::Draw(d) => self.draw(d, batch),
                Op::Cmd(c) => self.out.cmds.push(*c),
                Op::ClearQuad { rect, color, z, color_update } => self.clear_quad(*rect, *color, *z, *color_update),
                Op::Wide(a) => self.xf.set_wide(*a),
                Op::World(c) => {
                    self.world_camera = *c;
                    self.out.world.camera = c.unwrap_or_default();
                }
                Op::Views(v) => self.out.views = *v,
            }
        }
    }

    /// Appends a staged host draw packet. The packet owns only
    /// clip-space vertices, indices, shading and draw commands.
    fn append_host_draws(&mut self, mut draws: Output) -> Result<(), HostDrawError> {
        let out = &mut self.out;
        let overflow = HostDrawError::FrameTooLarge;
        let offset = |existing: usize, added: usize| {
            existing
                .checked_add(added)
                .and_then(|count| u32::try_from(count).ok())
                .map(|_| existing as u32)
                .ok_or(overflow)
        };
        let vertex_base = offset(out.vertices.len(), draws.vertices.len())?;
        let index_base = offset(out.indices.len(), draws.indices.len())?;
        let shading_base = offset(out.shadings.len(), draws.shadings.len())?;
        let draw_ops = out.draw_ops.checked_add(draws.draw_ops).ok_or(overflow)?;

        for index in &mut draws.indices {
            *index += vertex_base;
        }
        for command in &mut draws.cmds {
            let Cmd::Draw(draw) = command else {
                unreachable!("host draw packet contains a non-draw command")
            };
            draw.first += index_base;
            draw.shading += shading_base;
        }
        out.vertices.append(&mut draws.vertices);
        out.indices.append(&mut draws.indices);
        out.shadings.append(&mut draws.shadings);
        out.cmds.append(&mut draws.cmds);
        out.host_texture_uses.append(&mut draws.host_texture_uses);
        out.draw_ops = draw_ops;
        if self.records {
            // Host vertices have no records, but later guest records index
            // `model` by the same offset as `vertices`.
            out.model.resize(out.vertices.len(), ([0.0; 3], 0xff));
        }
        Ok(())
    }

    /// The field so far; fields from the next one carry interpolation
    /// records if `records_next`.
    pub fn take_output(&mut self, records_next: bool) -> Output {
        let mut fresh = self.spare.take().unwrap_or_default();
        // The camera and the windows hold until they are set again.
        fresh.world.camera = self.out.world.camera;
        fresh.views = self.out.views;
        self.records = records_next;
        // Pulled draws' states and blocks are the field's own.
        self.resolve_plane();
        (self.setup_block, self.pulled_state) = (None, None);
        let mut out = std::mem::replace(&mut self.out, fresh);
        out.busy[1] = std::mem::take(&mut self.busy);
        self.last_shading = None;
        out
    }

    pub fn recycle(&mut self, mut old: Output) {
        old.vertices.clear();
        old.pull.clear();
        old.pull_formats.clear();
        old.pull_draws.clear();
        old.xf_blocks.clear();
        old.states.clear();
        old.indices.clear();
        old.model.clear();
        old.records.clear();
        old.matrices.clear();
        old.shadings.clear();
        old.cmds.clear();
        old.new_textures = Vec::new();
        old.evicted = Vec::new();
        old.world.ranges.clear();
        old.world.layers.clear();
        old.draw_ops = 0;
        self.spare = Some(old);
    }

    fn clear_quad(&mut self, rect: Rect, color: [u8; 4], z: u32, color_update: bool) {
        let mut s = [0u32; SHADING_WORDS];
        s[sh::FLAGS] = FLAG_CLEAR;
        s[sh::CLEAR_COLOR] = u32::from_le_bytes(color);
        for m in 0..8 {
            s[sh::TEX + m] = NO_TEXTURE;
        }
        let px = |x: u32, y: u32| Vertex {
            pos: [x as f32 / (EFB_WIDTH / 2.0) - 1.0, y as f32 / (EFB_HEIGHT / 2.0) - 1.0, z as f32 / 16_777_216.0, 1.0],
            ..Default::default()
        };
        let (x0, y0, x1, y1) = (rect.x, rect.y, rect.x + rect.w, rect.y + rect.h);
        let base = self.out.vertices.len() as u32;
        self.out.vertices.extend([px(x0, y0), px(x1, y0), px(x1, y1), px(x0, y1)]);
        if self.records {
            self.out.model.extend([([0.0; 3], 0); 4]);
        }
        let first = self.out.indices.len() as u32;
        self.out.indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
        self.out.shadings.push(Shading(s));
        self.last_shading = None;
        let raster = Raster { blend: if color_update { 8 } else { 0x10 }, zmode: 0, cull: 0, efb_alpha: true };
        let shading = self.out.shadings.len() as u32 - 1;
        self.out.cmds.push(Cmd::Draw(Draw { first, count: 6, shading, raster, scissor: rect, pulled: false, field_row: false }));
    }

    fn draw(&mut self, d: &DrawOp, batch: &Batch) {
        if let Some(p) = &d.pulled {
            return self.draw_pulled(d, p, batch);
        }
        let raw = &batch.raws[d.first as usize..(d.first + d.n) as usize];
        let gen = self.xf.setup_gen;
        if self.setup.as_ref().is_none_or(|(g, _)| *g != gen) {
            self.setup = Some((gen, self.xf.setup(d.screen, d.has_color)));
        }
        let setup = &mut self.setup.as_mut().unwrap().1;
        setup.screen = d.screen;
        setup.has_color = d.has_color;
        let setup = &self.setup.as_ref().unwrap().1;
        let mut verts = std::mem::take(&mut self.scratch_verts);
        let mut model = std::mem::take(&mut self.scratch_model);
        let prim = d.op & 0xF8;
        let fixed = prim >= 0xA8;
        let base = self.out.vertices.len() as u32;
        verts.clear();
        if fixed {
            self.xf.transform_into(raw, setup, &mut verts, d.same_matrices);
        } else {
            // Triangles keep their vertices as they are: straight to the output.
            self.xf.transform_into(raw, setup, &mut self.out.vertices, d.same_matrices);
        }
        model.clear();
        if self.records {
            model.extend(raw.iter().map(|r| (r.pos, r.pnmtx)));
        }

        // Each vertex once; triangle lists as indices, in the order the
        // hardware rasterises them.
        let first = self.out.indices.len() as u32;
        if fixed {
            // Lines and points become screen-space quads (four vertices each).
            let v = &mut self.out.vertices;
            if prim == 0xA8 || prim == 0xB0 {
                let width = (d.line_point & 0xFF) as f32 / 6.0;
                let step = if prim == 0xA8 { 2 } else { 1 };
                let mut i = 0;
                while i + 1 < verts.len() {
                    line_quad(v, verts[i], verts[i + 1], width.max(1.0));
                    i += step;
                }
            } else {
                let size = ((d.line_point >> 8) & 0xFF) as f32 / 6.0;
                for p in &verts {
                    point_quad(v, *p, size.max(1.0));
                }
            }
            let quads = (self.out.vertices.len() as u32 - base) / 4;
            self.out.indices.extend((0..quads).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|i| base + 4 * q + i)));
            if self.records {
                self.out.model.resize(self.out.vertices.len(), ([0.0; 3], 0xFF));
            }
        } else {
            self.out.model.extend_from_slice(&model);
            let idx = &mut self.out.indices;
            let len = raw.len() as u32;
            match prim {
                0x80 | 0x88 => idx.extend((0..len / 4).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|i| base + 4 * q + i))),
                0x90 => idx.extend(base..base + len / 3 * 3),
                0x98 => idx.extend(triangle_strip_indices(len).flat_map(|tri| tri.map(|k| base + k))),
                _ => idx.extend((2..len).flat_map(|i| [0, i - 1, i].map(|k| base + k))),
            }
        }
        let count = self.out.indices.len() as u32 - first;
        let vcount = self.out.vertices.len() as u32 - base;
        self.note_world(d, base, vcount, raw.first().map_or(0, |r| r.pnmtx), true);
        self.scratch_verts = verts;
        if count == 0 {
            self.scratch_model = model;
            return;
        }
        self.out.draw_ops += 1;
        // The same block as the last draw, which had no z-freeze plane: its
        // output index (nothing to copy or compare).
        let same = self.last_shading.filter(|l| l.0 == d.shading && !self.records).map(|l| l.1);
        let frozen = batch.shadings[d.shading as usize].0[sh::FLAGS] & FLAG_ZFREEZE != 0;
        // Without z-freeze, this draw's first triangle sets the plane a later
        // frozen draw takes its depth from.
        if !frozen && !fixed && count >= 3 {
            let i = &self.out.indices[first as usize..first as usize + 3];
            let t = [self.out.vertices[i[0] as usize], self.out.vertices[i[1] as usize], self.out.vertices[i[2] as usize]];
            if let (Some(a), Some(b), Some(c)) = (screen_point(&t[0]), screen_point(&t[1]), screen_point(&t[2])) {
                if let Some(p) = depth_plane(a, b, c) {
                    self.zplane = p;
                    self.plane_src = None;
                }
            }
        }
        if let Some(o) = same {
            self.scratch_model = model;
            return self.push_draw(first, count, o, d, false);
        }
        let mut shading = batch.shadings[d.shading as usize];
        if frozen {
            self.resolve_plane();
            for i in 0..3 {
                shading.0[sh::ZPLANE + i] = self.zplane[i].to_bits();
            }
        }
        if self.records {
            self.record(d.op, d.n as usize, base, vcount, &shading, &d.raster, &model, d.screen, fixed);
        }
        self.scratch_model = model;
        let shading = match self.out.shadings.last() {
            Some(last) if *last == shading => self.out.shadings.len() as u32 - 1,
            _ => {
                self.out.shadings.push(shading);
                self.out.shadings.len() as u32 - 1
            }
        };
        self.last_shading = (!frozen).then_some((d.shading, shading));
        self.push_draw(first, count, shading, d, false);
    }

    /// The world draws' ranges and background layers (`Op::World`): `base`
    /// and `count` in vertices, or for pulled draws their index range (`ranges` false:
    /// players' windows, the only users of the ranges, take the CPU path).
    fn note_world(&mut self, d: &DrawOp, base: u32, vcount: u32, pnmtx: u8, ranges: bool) {
        if let Some(camera) = self.world_camera {
            // Recognised by the game's own projection: a wider picture
            // widens it on the host (`Xf::projection`).
            let (pr, ortho) = self.xf.game_projection();
            if ortho && vcount != 0 && xf::is_camera_projection(&pr, camera.size) {
                let vp = self.xf.viewport();
                let (half_w, half_h) = (crate::EFB_WIDTH / 2.0, crate::EFB_HEIGHT / 2.0);
                // As `xf::project` maps projected coordinates to clip space,
                // with the widening folded into the x scale.
                let widen = self.xf.projection().0[0] / pr[0];
                self.out.world.map = [widen * vp[0] / half_w, (vp[3] - d.screen.offset_x) / half_w - 1.0, vp[1] / half_h, (vp[4] - d.screen.offset_y) / half_h - 1.0];
                if ranges {
                    match self.out.world.ranges.last_mut() {
                        Some(r) if r.0 + r.1 == base => r.1 += vcount,
                        _ => self.out.world.ranges.push((base, vcount)),
                    }
                }
                let m = self.xf.position_matrix(pnmtx);
                if m[2][3] < crate::LAYER_Z {
                    let layer = crate::Layer { first: base, count: vcount, z: m[2][3].round() as i32, scale: m[0][0].hypot(m[1][0]), t: [m[0][3], m[1][3]] };
                    match self.out.world.layers.last_mut() {
                        Some(l) if l.first + l.count == base && (l.z, l.scale, l.t) == (layer.z, layer.scale, layer.t) => l.count += vcount,
                        _ => self.out.world.layers.push(layer),
                    }
                }
            }
        }
    }

    /// A draw whose vertices the renderer decodes and transforms: its
    /// [`Output::pull_draws`] entry, with the XF state as blocks
    /// ([`xf::block`]) written only when it changed since the last such draw,
    /// and indices naming the entry and vertex.
    fn draw_pulled(&mut self, d: &DrawOp, p: &PullOp, batch: &Batch) {
        let gen = self.xf.setup_gen;
        if self.setup.as_ref().is_none_or(|(g, _)| *g != gen) {
            self.setup = Some((gen, self.xf.setup(d.screen, d.has_color)));
        }
        let state = match self.pulled_state {
            Some((s, full, screen)) if !self.matrices_changed && full == p.full && screen == d.screen && self.setup_block.is_some_and(|(g, _)| g == gen) => s,
            _ => {
                let setup_off = match self.setup_block {
                    Some((g, off)) if g == gen => off,
                    _ => {
                        let off = self.out.xf_blocks.len() as u32;
                        let setup = &self.setup.as_ref().expect("set up above").1;
                        self.xf.write_setup_block(setup, &mut self.out.xf_blocks);
                        self.setup_block = Some((gen, off));
                        off
                    }
                };
                let matrix_off = self.out.xf_blocks.len() as u32;
                self.xf.write_matrix_block(d.screen, p.full, &mut self.out.xf_blocks);
                self.out.states.push([setup_off, matrix_off, 0, if p.full { xf::block::FULL } else { 0 }]);
                self.matrices_changed = false;
                let s = self.out.states.len() as u32 - 1;
                self.pulled_state = Some((s, p.full, d.screen));
                s
            }
        };
        debug_assert!((p.draw[0] as usize) < self.out.pull.len() || d.n == 0, "pull buffer out of step with the decode thread");
        let mut entry = p.draw;
        entry[2] = state;
        let r = self.out.pull_draws.len() as u32;
        self.out.pull_draws.push(entry);
        let at = move |k: u32| r << 16 | k;
        let first = self.out.indices.len() as u32;
        let len = d.n;
        let idx = &mut self.out.indices;
        match d.op & 0xF8 {
            0x80 | 0x88 => idx.extend((0..len / 4).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|i| at(4 * q + i)))),
            0x90 => idx.extend((0..len / 3 * 3).map(at)),
            0x98 => idx.extend(triangle_strip_indices(len).flat_map(|tri| tri.map(at))),
            _ => idx.extend((2..len).flat_map(|i| [0, i - 1, i].map(at))),
        }
        let count = self.out.indices.len() as u32 - first;
        self.note_world(d, r << 16, len, p.first_pnmtx, false);
        if count == 0 {
            return;
        }
        self.out.draw_ops += 1;
        let frozen = batch.shadings[d.shading as usize].0[sh::FLAGS] & FLAG_ZFREEZE != 0;
        // Without z-freeze, this draw's first triangle sets the plane a later
        // frozen draw takes its depth from (worked out then).
        if !frozen && count >= 3 {
            let i = &self.out.indices[first as usize..first as usize + 3];
            self.plane_src = Some([i[0], i[1], i[2]]);
        }
        if let Some(o) = self.last_shading.filter(|l| l.0 == d.shading && !self.records).map(|l| l.1) {
            return self.push_draw(first, count, o, d, true);
        }
        let mut shading = batch.shadings[d.shading as usize];
        if frozen {
            self.resolve_plane();
            for i in 0..3 {
                shading.0[sh::ZPLANE + i] = self.zplane[i].to_bits();
            }
        }
        let shading = match self.out.shadings.last() {
            Some(last) if *last == shading => self.out.shadings.len() as u32 - 1,
            _ => {
                self.out.shadings.push(shading);
                self.out.shadings.len() as u32 - 1
            }
        };
        self.last_shading = (!frozen).then_some((d.shading, shading));
        self.push_draw(first, count, shading, d, true);
    }

    /// The z-freeze plane from the pulled draw that set it last, if it was
    /// not worked out yet: its first triangle transformed as the renderer
    /// will.
    fn resolve_plane(&mut self) {
        let Some(at) = self.plane_src.take() else { return };
        let t = at.map(|i| crate::pull::transform_pulled(&self.out, i >> 16, i & 0xFFFF));
        if let (Some(a), Some(b), Some(c)) = (screen_point(&t[0]), screen_point(&t[1]), screen_point(&t[2])) {
            if let Some(p) = depth_plane(a, b, c) {
                self.zplane = p;
            }
        }
    }

    /// The draw's command: merged into the last one when that has the same
    /// state and its indices end where these begin.
    fn push_draw(&mut self, first: u32, count: u32, shading: u32, d: &DrawOp, pulled: bool) {
        let draw = Draw { first, count, shading, raster: d.raster, scissor: d.scissor, pulled, field_row: false };
        if d.field_mask != BOTH_FIELDS {
            self.out.cmds.extend(field_draws(draw, d.field_mask));
            return;
        }
        if let Some(Cmd::Draw(prev)) = self.out.cmds.last_mut() {
            if prev.shading == draw.shading && prev.raster == draw.raster && prev.scissor == draw.scissor && prev.pulled == draw.pulled && prev.first + prev.count == first {
                prev.count += count;
                return;
            }
        }
        self.out.cmds.push(Cmd::Draw(draw));
    }

    #[allow(clippy::too_many_arguments)]
    fn record(&mut self, op: u8, n: usize, first: u32, count: u32, s: &Shading, raster: &Raster, model: &[([f32; 3], u8)], screen: xf::Screen, fixed: bool) {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        hash_words(&mut h, &[u32::from(op), n as u32, raster.blend, raster.zmode, raster.cull, u32::from(raster.efb_alpha)]);
        hash_words(&mut h, &s.0[sh::GENMODE..sh::TEV_COLOR]);
        hash_words(&mut h, &s.0[sh::ALPHA_TEST..sh::TEX]);
        let mut slots = 0u64;
        for (_, slot) in model {
            slots |= 1 << (slot & 63);
            h = (h ^ u64::from(*slot)).wrapping_mul(0x0000_0100_0000_01B3);
        }
        let start = self.out.matrices.len() as u32;
        let xf = &self.xf;
        self.out.matrices.extend((0..64u8).filter(|i| slots & (1 << i) != 0).map(|i| (i, xf.position_matrix(i))));
        let matrices = start..self.out.matrices.len() as u32;
        let (projection, ortho) = self.xf.projection();
        self.out.records.push(DrawRecord { first, count, identity: h, projection, ortho, viewport: self.xf.viewport(), screen, matrices, fixed });
    }
}

/// Restrict raster writes with native EFB scissors, including early depth.
pub(crate) fn field_draws(draw: Draw, field_mask: u8) -> impl Iterator<Item = Cmd> {
    let scissor = draw.scissor;
    let last = scissor.y.saturating_add(scissor.h).min(EFB_HEIGHT as u32);
    let parity = u32::from(field_mask & 1);
    let first = scissor.y.saturating_add((scissor.y & 1) ^ parity);
    let rows = if matches!(field_mask, 1 | 2) && scissor.w != 0 {
        first..last
    } else {
        0..0
    };
    rows.step_by(2).map(move |y| {
        Cmd::Draw(Draw {
            scissor: Rect { y, h: 1, ..scissor },
            field_row: true,
            ..draw
        })
    })
}

/// Where the first half's batches go: applied at once, or to the
/// transform thread.
pub(crate) enum Sink {
    Local(Box<Back>),
    Thread(BackThread),
}

enum Msg {
    Batch(Batch),
    HostDraws(
        Box<Output>,
        std::sync::mpsc::SyncSender<Result<(), HostDrawError>>,
    ),
    Recycle(Box<Output>),
    /// Reply with the field's output; the flag is `records_next`.
    TakeOutput(bool),
}

/// Messages queued for the transform thread before the first half waits:
/// it decodes faster than the transform keeps up on slow CPUs, and with no
/// limit a field's raw vertices (about 12 MB in World 1-1) piled up and
/// left the caches before the transform read them (on the Switch, two
/// fifths of the transform's time went to its first load of each vertex).
const BACK_QUEUE: usize = 4;

/// [`Back`] on its own thread.
pub(crate) struct BackThread {
    to: Option<std::sync::mpsc::SyncSender<Msg>>,
    from: std::sync::mpsc::Receiver<Box<Output>>,
    /// Batches applied and emptied, sent back for the first half to fill
    /// again: a fresh batch grew its vectors (a vertex is 150 bytes) from
    /// nothing, and the page faults and heap calls for that took about a
    /// third of the decode thread on the world map.
    spares: std::sync::mpsc::Receiver<Batch>,
    /// Time spent in sends so far: waiting for room in the queue.
    blocked: std::cell::Cell<std::time::Duration>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl BackThread {
    pub fn spawn(mut back: Back, on_start: fn()) -> Self {
        let (to, msgs) = std::sync::mpsc::sync_channel::<Msg>(BACK_QUEUE);
        let (replies, from) = std::sync::mpsc::channel();
        let (spare, spares) = std::sync::mpsc::channel();
        let handle = std::thread::Builder::new()
            .name("gx-transform".into())
            .spawn(move || {
                on_start();
                for msg in msgs {
                    match msg {
                        Msg::Batch(mut b) => {
                            let t = std::time::Instant::now();
                            back.apply(&b);
                            back.busy += t.elapsed();
                            b.clear();
                            let _ = spare.send(b);
                        }
                        Msg::Recycle(out) => back.recycle(*out),
                        Msg::HostDraws(draws, reply) => {
                            let _ = reply.send(back.append_host_draws(*draws));
                        }
                        Msg::TakeOutput(records_next) => {
                            if replies.send(Box::new(back.take_output(records_next))).is_err() {
                                return;
                            }
                        }
                    }
                }
            })
            .expect("GX transform thread");
        Self { to: Some(to), from, spares, blocked: Default::default(), handle: Some(handle) }
    }

    fn send(&self, msg: Msg) {
        let t = std::time::Instant::now();
        self.to.as_ref().expect("GX transform thread").send(msg).expect("the GX transform thread stopped");
        self.blocked.set(self.blocked.get() + t.elapsed());
    }
}

impl Drop for BackThread {
    fn drop(&mut self) {
        drop(self.to.take());
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Sink {
    /// Time spent so far waiting for room in the transform thread's queue.
    pub fn blocked(&self) -> std::time::Duration {
        match self {
            Self::Local(_) => Default::default(),
            Self::Thread(t) => t.blocked.get(),
        }
    }

    /// An empty batch to fill, with the capacity of one already applied
    /// when there is one.
    pub fn spare(&mut self) -> Batch {
        match self {
            Self::Local(_) => Batch::default(),
            Self::Thread(t) => t.spares.try_recv().unwrap_or_default(),
        }
    }

    pub fn send(&mut self, batch: Batch) {
        match self {
            Self::Local(back) => back.apply(&batch),
            Self::Thread(t) => t.send(Msg::Batch(batch)),
        }
    }

    pub fn append_host_draws(&mut self, draws: Output) -> Result<(), HostDrawError> {
        match self {
            Self::Local(back) => back.append_host_draws(draws),
            Self::Thread(t) => {
                let (reply, result) = std::sync::mpsc::sync_channel(1);
                t.send(Msg::HostDraws(Box::new(draws), reply));
                result.recv().expect("the GX transform thread stopped")
            }
        }
    }

    pub fn take_output(&mut self, records_next: bool) -> Output {
        match self {
            Self::Local(back) => back.take_output(records_next),
            Self::Thread(t) => {
                t.send(Msg::TakeOutput(records_next));
                *t.from.recv().expect("the GX transform thread stopped")
            }
        }
    }

    pub fn recycle(&mut self, out: Output) {
        match self {
            Self::Local(back) => back.recycle(out),
            Self::Thread(t) => t.send(Msg::Recycle(Box::new(out))),
        }
    }

    /// Moves the transform to its own thread (no-op if it already is),
    /// which runs `on_start` first.
    pub fn start_thread(&mut self, on_start: fn()) {
        if let Self::Local(back) = std::mem::replace(self, Self::Local(Box::default())) {
            *self = Self::Thread(BackThread::spawn(*back, on_start));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflowing_host_packet_preserves_the_pending_copy() {
        let mut back = Back::default();
        let rect = Rect {
            x: 0,
            y: 0,
            w: 8,
            h: 8,
        };
        let batch = Batch {
            ops: vec![Op::Cmd(Cmd::CopyXfb {
                src: rect,
                addr: 0x1000,
                height: 8,
            })],
            ..Default::default()
        };
        back.apply(&batch);
        back.out.draw_ops = u32::MAX;
        let before = back.out.digest();
        let mut draws = Output::default();
        draws
            .append_host_triangles(
                &[Vertex::default(); 3],
                &[[0, 1, 2]],
                Shading([0; SHADING_WORDS]),
                Raster {
                    blend: 8,
                    zmode: 0,
                    cull: 0,
                    efb_alpha: false,
                },
                rect,
            )
            .unwrap();
        assert_eq!(
            back.append_host_draws(draws),
            Err(HostDrawError::FrameTooLarge)
        );
        let out = back.take_output(true);
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, u32::MAX);
        assert!(matches!(
            out.cmds.as_slice(),
            [Cmd::CopyXfb { addr: 0x1000, .. }]
        ));
    }
}
