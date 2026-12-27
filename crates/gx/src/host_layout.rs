//! Submission of host-authored 2D layout geometry.

use crate::host_draw::HostDrawError;
use crate::{Output, Raster, Rect, Shading, Vertex, EFB_HEIGHT, EFB_WIDTH};

const QUAD_TRIANGLES: [[u32; 3]; 2] = [[0, 1, 2], [0, 2, 3]];
const QUAD_CORNERS: [[usize; 2]; 4] = [[0, 0], [1, 0], [1, 1], [0, 1]];

/// Maps top-left-origin logical coordinates onto a rectangle in EFB pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// Logical width and height, both positive and finite.
    pub logical_size: [f32; 2],
    pub pixels: Rect,
}

impl Viewport {
    fn valid(self) -> bool {
        self.logical_size
            .into_iter()
            .all(|size| size > 0.0 && size.is_finite())
    }

    fn to_pixel(self, axis: usize, coord: f64) -> f64 {
        let origin = [self.pixels.x, self.pixels.y];
        let extent = [self.pixels.w, self.pixels.h];
        f64::from(origin[axis])
            + coord / f64::from(self.logical_size[axis]) * f64::from(extent[axis])
    }
}

/// An axis-aligned textured rectangle in logical viewport coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    /// Top-left and bottom-right positions, with y increasing down.
    pub bounds: [[f32; 2]; 2],
    /// Texture coordinates at those corners. Either axis can run in reverse.
    pub uv: [[f32; 2]; 2],
    /// Uniform RGBA in `0..=1` for color channel 0.
    pub color: [f32; 4],
    /// Clip-space depth in `0..=1`.
    pub depth: f32,
}

impl Quad {
    fn valid(self) -> bool {
        valid_bounds(self.bounds)
            && self.uv.iter().flatten().all(|v| v.is_finite())
            && self
                .color
                .iter()
                .chain([&self.depth])
                .all(|v| (0.0..=1.0).contains(v))
    }

    fn vertex(self, pos: [f32; 2], uv: [f32; 2]) -> Vertex {
        layout_vertex(pos, uv, self.color, self.depth)
    }
}

fn layout_vertex([x, y]: [f32; 2], [u, v]: [f32; 2], color: [f32; 4], depth: f32) -> Vertex {
    let mut vertex = Vertex {
        pos: [x, y, depth, 1.0],
        color: [color, [0.0; 4]],
        ..Vertex::default()
    };
    vertex.tex[0] = [u, v, 1.0];
    vertex
}

/// A rectangle in local coordinates with an affine placement in the viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformedQuad {
    pub quad: Quad,
    /// Two rows multiplying a local point `[x, y, 1]`.
    pub local_to_viewport: [[f32; 3]; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutDrawError {
    InvalidViewport,
    InvalidQuad,
    HostDraw(HostDrawError),
}

/// An entry in a pre-order layout tree. A pane can group children without drawing.
#[derive(Clone, Copy)]
pub struct Pane<'a> {
    /// Index of the parent in the pane list, or `None` for a root.
    pub parent: Option<usize>,
    /// Origin relative to the parent pane, in logical units.
    pub offset: [f32; 2],
    /// Optional local top-left and bottom-right clip bounds for this subtree.
    pub clip: Option<[[f32; 2]; 2]>,
    /// Whether this pane and its subtree can draw.
    pub visible: bool,
    pub content: Option<PaneQuad<'a>>,
}

/// An entry in a pre-order layout tree with a local affine pose.
#[derive(Clone, Copy)]
pub struct AffinePane<'a> {
    /// Index of the parent in the pane list, or `None` for a root.
    pub parent: Option<usize>,
    /// Two rows multiplying `[x, y, 1]` to give coordinates in the parent pane.
    pub local_to_parent: [[f32; 3]; 2],
    /// Optional axis-aligned scissor in absolute EFB pixels, shared by the subtree.
    pub scissor: Option<Rect>,
    /// Whether this pane and its subtree can draw.
    pub visible: bool,
    /// Local opacity in `0..=1`, multiplied by any inherited opacity.
    pub opacity: f32,
    /// If true, children receive this pane's effective opacity. Otherwise they
    /// receive an opacity factor of one.
    pub children_inherit_opacity: bool,
    pub content: Option<PaneQuad<'a>>,
}

/// A quad and its material, with bounds relative to its pane's origin.
#[derive(Clone, Copy)]
pub struct PaneQuad<'a> {
    pub quad: Quad,
    pub shading: &'a Shading,
    pub raster: Raster,
}

/// A local rectangle with attributes in GX quad winding (LT, RT, RB, LB).
pub(crate) struct CornerQuad {
    pub bounds: [[f32; 2]; 2],
    pub uv: [[f32; 2]; 4],
    /// Texture coordinates 1 and up, if the material generates several.
    pub more_uv: Vec<[[f32; 2]; 4]>,
    pub color: [[f32; 4]; 4],
    pub depth: f32,
}

pub(crate) struct CornerPaneQuad<'a> {
    pub quad: CornerQuad,
    pub shading: &'a Shading,
    pub raster: Raster,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneDrawError {
    InvalidViewport,
    InvalidParent {
        index: usize,
    },
    InvalidPane {
        index: usize,
    },
    Draw {
        index: usize,
        error: LayoutDrawError,
    },
}

#[derive(Clone, Copy)]
struct Placement {
    origin: [f64; 2],
    clip: [[f64; 2]; 2],
}

impl Placement {
    fn root(viewport: Viewport) -> Self {
        Self {
            origin: [0.0; 2],
            clip: [[0.0; 2], viewport.logical_size.map(f64::from)],
        }
    }

    fn place(mut self, pane: &Pane<'_>, index: usize) -> Result<Option<Self>, PaneDrawError> {
        if !pane.offset.iter().all(|v| v.is_finite()) {
            return Err(PaneDrawError::InvalidPane { index });
        }
        for (origin, offset) in self.origin.iter_mut().zip(pane.offset) {
            *origin += f64::from(offset);
        }
        if let Some(clip) = pane.clip {
            if !valid_bounds(clip) {
                return Err(PaneDrawError::InvalidPane { index });
            }
            for (axis, origin) in self.origin.into_iter().enumerate() {
                self.clip[0][axis] = self.clip[0][axis].max(origin + f64::from(clip[0][axis]));
                self.clip[1][axis] = self.clip[1][axis].min(origin + f64::from(clip[1][axis]));
            }
            if (0..2).any(|axis| self.clip[0][axis] >= self.clip[1][axis]) {
                return Ok(None);
            }
        }
        Ok(Some(self))
    }
}

#[derive(Clone, Copy)]
struct AffinePlacement {
    local_to_viewport: [[f32; 3]; 2],
    scissor: Rect,
    effective_opacity: f32,
    children_inherit_opacity: bool,
}

impl AffinePlacement {
    fn place(self, pane: &AffinePane<'_>, index: usize) -> Result<Option<Self>, PaneDrawError> {
        if !(0.0..=1.0).contains(&pane.opacity)
            || !pane.local_to_parent.iter().flatten().all(|v| v.is_finite())
        {
            return Err(PaneDrawError::InvalidPane { index });
        }
        let [[a, b, tx], [c, d, ty]] = pane.local_to_parent;
        let local_to_viewport = self
            .local_to_viewport
            .map(|[p, q, t]| [p * a + q * c, p * b + q * d, p * tx + q * ty + t]);
        if !local_to_viewport.iter().flatten().all(|v| v.is_finite()) {
            return Err(PaneDrawError::InvalidPane { index });
        }
        let scissor = pane
            .scissor
            .map_or(self.scissor, |clip| layout_scissor(self.scissor, clip));
        let inherited = if self.children_inherit_opacity {
            self.effective_opacity
        } else {
            1.0
        };
        Ok((scissor.w != 0 && scissor.h != 0).then_some(Self {
            local_to_viewport,
            scissor,
            effective_opacity: pane.opacity * inherited,
            children_inherit_opacity: pane.children_inherit_opacity,
        }))
    }
}

fn valid_bounds(bounds: [[f32; 2]; 2]) -> bool {
    bounds.iter().flatten().all(|v| v.is_finite())
        && (0..2).all(|axis| bounds[0][axis] <= bounds[1][axis])
}

fn layout_scissor(target: Rect, scissor: Rect) -> Rect {
    let x = target.x.max(scissor.x);
    let y = target.y.max(scissor.y);
    let right = target
        .x
        .saturating_add(target.w)
        .min(scissor.x.saturating_add(scissor.w))
        .min(EFB_WIDTH as u32);
    let bottom = target
        .y
        .saturating_add(target.h)
        .min(scissor.y.saturating_add(scissor.h))
        .min(EFB_HEIGHT as u32);
    Rect {
        x,
        y,
        w: right.saturating_sub(x),
        h: bottom.saturating_sub(y),
    }
}

fn pixel_to_clip(pixel: f64, efb_size: f32) -> f32 {
    (pixel / (f64::from(efb_size) / 2.0) - 1.0) as f32
}

impl Output {
    /// Clips a quad to the viewport, scissor, and EFB and appends its triangles.
    /// Texture coordinates are interpolated at clipped edges and supplied as
    /// texcoord 0 with `q = 1`. The caller supplies shading that uses the texture
    /// IDs already available to the renderer. Submit the quad before any
    /// framebuffer copy that should include it. Empty draws append nothing.
    pub fn append_layout_quad(
        &mut self,
        viewport: Viewport,
        quad: Quad,
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), LayoutDrawError> {
        if !viewport.valid() {
            return Err(LayoutDrawError::InvalidViewport);
        }
        self.append_placed_quad(
            viewport,
            Placement::root(viewport),
            quad,
            shading,
            raster,
            layout_scissor(viewport.pixels, scissor),
        )
    }

    /// Appends the four transformed corners with their original UVs.
    /// The renderer clips to the intersection of the viewport, scissor and EFB.
    /// An empty effective scissor, zero-area source quad, or singular transform
    /// produces no draw. Reflections reverse the winding.
    /// Invalid inputs, including non-finite clip positions, leave output intact.
    pub fn append_transformed_layout_quad(
        &mut self,
        viewport: Viewport,
        placement: TransformedQuad,
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), LayoutDrawError> {
        let TransformedQuad {
            quad,
            local_to_viewport,
        } = placement;
        self.append_transformed_corner_quad(
            viewport,
            CornerQuad {
                bounds: quad.bounds,
                uv: QUAD_CORNERS.map(|[x, y]| [quad.uv[x][0], quad.uv[y][1]]),
                more_uv: Vec::new(),
                color: [quad.color; 4],
                depth: quad.depth,
            },
            local_to_viewport,
            shading,
            raster,
            scissor,
        )
    }

    fn append_transformed_corner_quad(
        &mut self,
        viewport: Viewport,
        quad: CornerQuad,
        local_to_viewport: [[f32; 3]; 2],
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), LayoutDrawError> {
        if !viewport.valid() {
            return Err(LayoutDrawError::InvalidViewport);
        }
        if !valid_bounds(quad.bounds)
            || !quad.uv.iter().flatten().all(|v| v.is_finite())
            || !quad
                .more_uv
                .as_flattened()
                .iter()
                .flatten()
                .all(|v| v.is_finite())
            || !quad.color.iter().flatten().all(|v| (0.0..=1.0).contains(v))
            || !(0.0..=1.0).contains(&quad.depth)
            || !local_to_viewport.iter().flatten().all(|v| v.is_finite())
        {
            return Err(LayoutDrawError::InvalidQuad);
        }
        let scissor = layout_scissor(viewport.pixels, scissor);
        let [[a, b, tx], [c, d, ty]] = local_to_viewport.map(|row| row.map(f64::from));
        if scissor.w == 0
            || scissor.h == 0
            || quad.bounds[0][0] == quad.bounds[1][0]
            || quad.bounds[0][1] == quad.bounds[1][1]
            || a * d == b * c
        {
            return Ok(());
        }
        let vertices: [Vertex; 4] = std::array::from_fn(|i| {
            let [x, y] = QUAD_CORNERS[i];
            let local_x = f64::from(quad.bounds[x][0]);
            let local_y = f64::from(quad.bounds[y][1]);
            let mut vertex = layout_vertex(
                [
                    pixel_to_clip(
                        viewport.to_pixel(0, a * local_x + b * local_y + tx),
                        EFB_WIDTH,
                    ),
                    pixel_to_clip(
                        viewport.to_pixel(1, c * local_x + d * local_y + ty),
                        EFB_HEIGHT,
                    ),
                ],
                quad.uv[i],
                quad.color[i],
                quad.depth,
            );
            for (tex, uv) in vertex.tex[1..].iter_mut().zip(&quad.more_uv) {
                *tex = [uv[i][0], uv[i][1], 1.0];
            }
            vertex
        });
        if !vertices
            .iter()
            .all(|vertex| vertex.pos.iter().all(|v| v.is_finite()))
        {
            return Err(LayoutDrawError::InvalidQuad);
        }
        self.append_host_triangles(&vertices, &QUAD_TRIANGLES, shading, raster, scissor)
            .map_err(LayoutDrawError::HostDraw)
    }

    /// Appends one draw for already-positioned atlas quads sharing material state.
    /// Visible quads keep their input order. Their UVs are adjusted at clipped
    /// edges, and fully clipped or zero-area quads contribute no geometry.
    /// An empty batch appends nothing. An error leaves the frame unchanged.
    pub fn append_layout_quads(
        &mut self,
        viewport: Viewport,
        quads: &[Quad],
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), LayoutDrawError> {
        if !viewport.valid() {
            return Err(LayoutDrawError::InvalidViewport);
        }
        let placement = Placement::root(viewport);
        let scissor = layout_scissor(viewport.pixels, scissor);
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        let overflow = LayoutDrawError::HostDraw(HostDrawError::FrameTooLarge);
        for &quad in quads {
            let Some(projected) = project_quad(viewport, placement, quad, scissor)? else {
                continue;
            };
            let base = u32::try_from(vertices.len()).map_err(|_| overflow)?;
            base.checked_add(projected.len() as u32).ok_or(overflow)?;
            vertices.extend(projected);
            triangles.extend(QUAD_TRIANGLES.map(|triangle| triangle.map(|index| base + index)));
        }
        self.append_host_triangles(&vertices, &triangles, shading, raster, scissor)
            .map_err(LayoutDrawError::HostDraw)
    }

    /// Draws panes in list order. Each parent precedes its contiguous subtree.
    /// A hidden pane or empty clip skips its subtree's drawing and geometry
    /// validation. Parent references are always checked. An error leaves the
    /// frame unchanged.
    pub fn append_layout_panes(
        &mut self,
        viewport: Viewport,
        panes: &[Pane<'_>],
        scissor: Rect,
    ) -> Result<(), PaneDrawError> {
        let scissor = layout_scissor(viewport.pixels, scissor);
        self.append_pane_tree(
            viewport,
            panes.iter().map(|pane| (pane.parent, pane.visible, pane)),
            Placement::root(viewport),
            |out, parent, pane, index| {
                let placement = parent.place(pane, index)?;
                if let (Some(placement), Some(content)) = (placement, pane.content) {
                    out.append_placed_quad(
                        viewport,
                        placement,
                        content.quad,
                        *content.shading,
                        content.raster,
                        scissor,
                    )
                    .map_err(|error| PaneDrawError::Draw { index, error })?;
                }
                Ok(placement)
            },
        )
    }

    /// Appends panes in preorder with each parent pose applied to its children.
    /// Each optional pane scissor intersects the viewport, caller, and ancestor
    /// scissors in EFB pixel space. Effective opacity multiplies vertex alpha.
    /// Hidden panes and empty scissors skip their subtrees. Parent references
    /// are always checked, and an error leaves the frame unchanged.
    pub fn append_affine_layout_panes(
        &mut self,
        viewport: Viewport,
        panes: &[AffinePane<'_>],
        scissor: Rect,
    ) -> Result<(), PaneDrawError> {
        self.append_affine_layout_corners(viewport, panes.iter().map(|pane| (*pane, None)), scissor)
    }

    /// Corner colors already include the resource format's opacity.
    pub(crate) fn append_affine_layout_corners<'a>(
        &mut self,
        viewport: Viewport,
        panes: impl Iterator<Item = (AffinePane<'a>, impl IntoIterator<Item = CornerPaneQuad<'a>>)>,
        scissor: Rect,
    ) -> Result<(), PaneDrawError> {
        self.append_pane_tree(
            viewport,
            panes.map(|(pane, corners)| (pane.parent, pane.visible, (pane, corners))),
            AffinePlacement {
                local_to_viewport: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                scissor: layout_scissor(viewport.pixels, scissor),
                effective_opacity: 1.0,
                children_inherit_opacity: true,
            },
            |out, parent, (pane, corners), index| {
                let placement = parent.place(&pane, index)?;
                if let Some(placement) = placement {
                    for content in corners {
                        out.append_transformed_corner_quad(
                            viewport,
                            content.quad,
                            placement.local_to_viewport,
                            *content.shading,
                            content.raster,
                            placement.scissor,
                        )
                        .map_err(|error| PaneDrawError::Draw { index, error })?;
                    }
                }
                if let (Some(placement), Some(content)) = (placement, pane.content) {
                    let mut quad = content.quad;
                    // Validate source alpha before the modulation can bring it into range.
                    if !(0.0..=1.0).contains(&quad.color[3]) {
                        return Err(PaneDrawError::Draw {
                            index,
                            error: LayoutDrawError::InvalidQuad,
                        });
                    }
                    quad.color[3] *= placement.effective_opacity;
                    out.append_transformed_layout_quad(
                        viewport,
                        TransformedQuad {
                            quad,
                            local_to_viewport: placement.local_to_viewport,
                        },
                        *content.shading,
                        content.raster,
                        placement.scissor,
                    )
                    .map_err(|error| PaneDrawError::Draw { index, error })?;
                }
                Ok(placement)
            },
        )
    }

    fn append_pane_tree<Parent: Copy, Node>(
        &mut self,
        viewport: Viewport,
        nodes: impl Iterator<Item = (Option<usize>, bool, Node)>,
        root: Parent,
        mut visit: impl FnMut(&mut Self, Parent, Node, usize) -> Result<Option<Parent>, PaneDrawError>,
    ) -> Result<(), PaneDrawError> {
        if !viewport.valid() {
            return Err(PaneDrawError::InvalidViewport);
        }
        let vertices = self.vertices.len();
        let indices = self.indices.len();
        let shadings = self.shadings.len();
        let cmds = self.cmds.len();
        let draw_ops = self.draw_ops;
        let result = (|| {
            let mut ancestors: Vec<(usize, Option<Parent>)> = Vec::new();
            for (index, (parent, visible, node)) in nodes.enumerate() {
                let parent = if let Some(parent) = parent {
                    while ancestors.last().is_some_and(|(index, _)| *index != parent) {
                        ancestors.pop();
                    }
                    ancestors
                        .last()
                        .ok_or(PaneDrawError::InvalidParent { index })?
                        .1
                } else {
                    ancestors.clear();
                    Some(root)
                };
                let placement = match parent.filter(|_| visible) {
                    Some(parent) => visit(self, parent, node, index)?,
                    None => None,
                };
                ancestors.push((index, placement));
            }
            Ok(())
        })();
        if result.is_err() {
            self.vertices.truncate(vertices);
            self.indices.truncate(indices);
            self.shadings.truncate(shadings);
            self.cmds.truncate(cmds);
            self.draw_ops = draw_ops;
        }
        result
    }

    fn append_placed_quad(
        &mut self,
        viewport: Viewport,
        placement: Placement,
        quad: Quad,
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), LayoutDrawError> {
        let Some(vertices) = project_quad(viewport, placement, quad, scissor)? else {
            return Ok(());
        };
        self.append_host_triangles(&vertices, &QUAD_TRIANGLES, shading, raster, scissor)
            .map_err(LayoutDrawError::HostDraw)
    }
}

fn project_quad(
    viewport: Viewport,
    placement: Placement,
    quad: Quad,
    scissor: Rect,
) -> Result<Option<[Vertex; 4]>, LayoutDrawError> {
    if !quad.valid() {
        return Err(LayoutDrawError::InvalidQuad);
    }

    let clip_min = [scissor.x, scissor.y];
    let clip_max = [scissor.x + scissor.w, scissor.y + scissor.h];
    let mut axes = [[(0.0, 0.0); 2]; 2];
    for (axis, efb_size) in [EFB_WIDTH, EFB_HEIGHT].into_iter().enumerate() {
        let to_pixel = |coord| viewport.to_pixel(axis, coord);
        let start = to_pixel(placement.origin[axis] + f64::from(quad.bounds[0][axis]));
        let end = to_pixel(placement.origin[axis] + f64::from(quad.bounds[1][axis]));
        let visible_start = start
            .max(f64::from(clip_min[axis]))
            .max(to_pixel(placement.clip[0][axis]));
        let visible_end = end
            .min(f64::from(clip_max[axis]))
            .min(to_pixel(placement.clip[1][axis]));
        if visible_start >= visible_end {
            return Ok(None);
        }
        let uv_start = f64::from(quad.uv[0][axis]);
        let uv_end = f64::from(quad.uv[1][axis]);
        axes[axis] = [visible_start, visible_end].map(|pixel| {
            let t = (pixel - start) / (end - start);
            let uv = (1.0 - t) * uv_start + t * uv_end;
            (pixel_to_clip(pixel, efb_size), uv as f32)
        });
    }
    let vertices = QUAD_CORNERS.map(|[x, y]| {
        let (x, u) = axes[0][x];
        let (y, v) = axes[1][y];
        quad.vertex([x, y], [u, v])
    });
    Ok(Some(vertices))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texture::NewTexture;
    use crate::{sh, Cmd, Draw, NO_TEXTURE, SHADING_WORDS};

    const RASTER: Raster = Raster {
        blend: 0x18,
        zmode: 0,
        cull: 0,
        efb_alpha: true,
    };
    const VIEWPORT: Viewport = Viewport {
        logical_size: [10.0, 10.0],
        pixels: Rect {
            x: 80,
            y: 66,
            w: 320,
            h: 264,
        },
    };
    const QUAD: Quad = Quad {
        bounds: [[-5.0, 0.0], [15.0, 20.0]],
        uv: [[1.0, 0.25], [0.0, 1.25]],
        color: [0.25, 0.5, 1.0, 0.75],
        depth: 0.125,
    };
    const SCISSOR: Rect = Rect {
        x: 160,
        y: 132,
        w: 160,
        h: 132,
    };

    fn shading() -> Shading {
        let mut words = [0; SHADING_WORDS];
        words[sh::TEX..sh::TEX + 8].fill(NO_TEXTURE);
        words[sh::TEX] = 17;
        words[sh::TREF] = 1 << 6;
        words[sh::ENV] = (15 << 12) | (8 << 8) | (10 << 4) | 15 | (1 << 19);
        words[sh::ENV + 1] = (7 << 13) | (4 << 10) | (5 << 7) | (7 << 4) | (1 << 19);
        words[sh::KSEL] = 4;
        words[sh::KSEL + 1] = 14;
        words[sh::ALPHA_TEST] = (7 << 16) | (7 << 19);
        words[sh::PE_CONTROL] = 1;
        words[sh::BLEND] = RASTER.blend;
        words[sh::TEX_SIZE] = 2 | (2 << 16);
        words[sh::SU_SIZE] = words[sh::TEX_SIZE];
        Shading(words)
    }

    #[test]
    fn transformed_quad_keeps_corners_uvs_and_intersected_scissor() {
        let mut out = Output::default();
        out.append_transformed_layout_quad(
            VIEWPORT,
            TransformedQuad {
                quad: Quad {
                    bounds: [[0.0, 0.0], [4.0, 2.0]],
                    ..QUAD
                },
                local_to_viewport: [[1.0, 1.0, 2.0], [0.5, -1.0, 1.0]],
            },
            shading(),
            RASTER,
            Rect {
                x: 32,
                y: 110,
                w: 240,
                h: 200,
            },
        )
        .unwrap();

        let positions = [
            [-0.55, -0.65],
            [-0.15, -0.45],
            [0.05, -0.65],
            [-0.35, -0.85],
        ];
        let texcoords = [
            [1.0, 0.25, 1.0],
            [0.0, 0.25, 1.0],
            [0.0, 1.25, 1.0],
            [1.0, 1.25, 1.0],
        ];
        assert_eq!(out.vertices.len(), 4);
        for (vertex, ([x, y], tex)) in out
            .vertices
            .iter()
            .zip(positions.into_iter().zip(texcoords))
        {
            assert_eq!(vertex.pos, [x, y, 0.125, 1.0]);
            assert_eq!(vertex.tex[0], tex);
            assert_eq!(vertex.color[0], QUAD.color);
        }
        assert_eq!(out.indices, [0, 1, 2, 0, 2, 3]);
        let [Cmd::Draw(draw)] = out.cmds.as_slice() else {
            panic!("expected one transformed quad");
        };
        assert_eq!(
            draw.scissor,
            Rect {
                x: 80,
                y: 110,
                w: 192,
                h: 200
            }
        );
    }

    #[test]
    fn invalid_and_empty_transformed_quads_leave_output_untouched() {
        let mut out = Output::default();
        out.append_layout_quad(VIEWPORT, QUAD, shading(), RASTER, SCISSOR)
            .unwrap();
        let before = out.digest();
        let valid = TransformedQuad {
            quad: QUAD,
            local_to_viewport: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        };
        let mut draw = |viewport, quad, scissor| {
            out.append_transformed_layout_quad(viewport, quad, shading(), RASTER, scissor)
        };
        assert_eq!(
            draw(
                VIEWPORT,
                TransformedQuad {
                    local_to_viewport: [[1.0, 0.0, f32::NAN], [0.0, 1.0, 0.0]],
                    ..valid
                },
                SCISSOR
            ),
            Err(LayoutDrawError::InvalidQuad)
        );
        assert_eq!(
            draw(
                Viewport {
                    logical_size: [f32::MIN_POSITIVE, 10.0],
                    ..VIEWPORT
                },
                TransformedQuad {
                    local_to_viewport: [[f32::MAX, 0.0, 0.0], [0.0, 1.0, 0.0]],
                    ..valid
                },
                SCISSOR
            ),
            Err(LayoutDrawError::InvalidQuad)
        );
        assert_eq!(
            draw(
                Viewport {
                    logical_size: [0.0, 10.0],
                    ..VIEWPORT
                },
                valid,
                SCISSOR
            ),
            Err(LayoutDrawError::InvalidViewport)
        );
        draw(
            VIEWPORT,
            TransformedQuad {
                local_to_viewport: [[1.0, 1.0, 0.0], [-1.0, -1.0, 0.0]],
                ..valid
            },
            SCISSOR,
        )
        .unwrap();
        draw(VIEWPORT, valid, Rect::default()).unwrap();
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, 1);
    }

    #[test]
    fn clipped_textured_quad_matches_renderer_input() {
        let texture = NewTexture {
            id: 17,
            width: 2,
            height: 2,
            levels: vec![vec![
                255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
            ]],
            replacement: None,
        };
        let mut actual = Output {
            new_textures: vec![texture.clone()],
            ..Default::default()
        };
        actual
            .append_layout_quad(VIEWPORT, QUAD, shading(), RASTER, SCISSOR)
            .unwrap();

        let vertices = [
            ([-0.5, -0.5, 0.125, 1.0], [0.625, 0.375, 1.0]),
            ([0.0, -0.5, 0.125, 1.0], [0.375, 0.375, 1.0]),
            ([0.0, 0.0, 0.125, 1.0], [0.375, 0.625, 1.0]),
            ([-0.5, 0.0, 0.125, 1.0], [0.625, 0.625, 1.0]),
        ]
        .map(|(pos, uv)| {
            let mut tex = [[0.0; 3]; 8];
            tex[0] = uv;
            Vertex {
                pos,
                color: [[0.25, 0.5, 1.0, 0.75], [0.0; 4]],
                tex,
            }
        });
        let expected = Output {
            vertices: vertices.to_vec(),
            indices: vec![0, 1, 2, 0, 2, 3],
            shadings: vec![shading()],
            cmds: vec![Cmd::Draw(Draw {
                first: 0,
                count: 6,
                shading: 0,
                raster: RASTER,
                scissor: SCISSOR,
                pulled: false,
                field_row: false,
            })],
            new_textures: vec![texture],
            ..Default::default()
        };
        assert_eq!(actual.vertices, expected.vertices);
        assert_eq!(actual.digest(), expected.digest());
        assert_eq!(actual.draw_ops, 1);
        assert!(actual.records.is_empty());
    }

    #[test]
    fn layout_clip_intersects_viewport_and_efb() {
        let viewport = Viewport {
            pixels: Rect {
                x: 480,
                y: 396,
                ..VIEWPORT.pixels
            },
            ..VIEWPORT
        };
        let quad = Quad {
            bounds: [[-5.0, -5.0], [15.0, 15.0]],
            uv: [[0.0, 0.0], [1.0, 1.0]],
            ..QUAD
        };
        let scissor = Rect {
            x: 100,
            y: 0,
            w: u32::MAX,
            h: u32::MAX,
        };
        let mut out = Output::default();
        out.append_layout_quad(viewport, quad, shading(), RASTER, scissor)
            .unwrap();
        let [Cmd::Draw(draw)] = out.cmds.as_slice() else {
            panic!("expected one draw")
        };
        assert_eq!(
            draw.scissor,
            Rect {
                x: 480,
                y: 396,
                w: 160,
                h: 132
            }
        );
        assert_eq!(out.vertices[0].pos, [0.5, 0.5, 0.125, 1.0]);
        assert_eq!(out.vertices[2].pos, [1.0, 1.0, 0.125, 1.0]);
        assert_eq!(out.vertices[0].tex[0], [0.25, 0.25, 1.0]);
        assert_eq!(out.vertices[2].tex[0], [0.5, 0.5, 1.0]);
    }

    #[test]
    fn empty_and_invalid_layout_draws_leave_frame_unchanged() {
        let mut out = Output::default();
        out.append_layout_quad(VIEWPORT, QUAD, shading(), RASTER, SCISSOR)
            .unwrap();
        let before = out.digest();
        for (quad, scissor) in [
            (QUAD, Rect::default()),
            (
                Quad {
                    bounds: [[-30.0; 2], [-20.0; 2]],
                    ..QUAD
                },
                SCISSOR,
            ),
            (
                Quad {
                    bounds: [[1.0; 2], [1.0; 2]],
                    ..QUAD
                },
                SCISSOR,
            ),
        ] {
            out.append_layout_quad(VIEWPORT, quad, shading(), RASTER, scissor)
                .unwrap();
        }
        let bad_viewport = Viewport {
            logical_size: [0.0, 10.0],
            ..VIEWPORT
        };
        assert_eq!(
            out.append_layout_quad(bad_viewport, QUAD, shading(), RASTER, SCISSOR),
            Err(LayoutDrawError::InvalidViewport)
        );
        for quad in [
            Quad {
                uv: [[f32::NAN, 0.0], [1.0, 1.0]],
                ..QUAD
            },
            Quad {
                depth: -1.0,
                ..QUAD
            },
            Quad {
                color: [2.0; 4],
                ..QUAD
            },
            Quad {
                bounds: [[1.0; 2], [0.0; 2]],
                ..QUAD
            },
        ] {
            assert_eq!(
                out.append_layout_quad(VIEWPORT, quad, shading(), RASTER, SCISSOR),
                Err(LayoutDrawError::InvalidQuad)
            );
        }
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, 1);
    }

    #[test]
    fn atlas_quads_preserve_clipped_uvs_and_order_in_one_draw() {
        let second = Quad {
            bounds: [[5.0; 2], [10.0; 2]],
            uv: [[0.375, 0.25], [0.875, 0.75]],
            color: [1.0, 0.0, 0.0, 0.5],
            depth: 0.25,
        };
        let clipped_out = Quad {
            bounds: [[30.0; 2], [40.0; 2]],
            ..QUAD
        };
        let material = shading();
        let mut actual = Output::default();
        actual
            .append_layout_quads(
                VIEWPORT,
                &[QUAD, clipped_out, second],
                material,
                RASTER,
                SCISSOR,
            )
            .unwrap();

        let expected_vertex = |(pos, uv, color): ([f32; 4], [f32; 2], [f32; 4])| {
            let mut tex = [[0.0; 3]; 8];
            tex[0] = [uv[0], uv[1], 1.0];
            Vertex {
                pos,
                color: [color, [0.0; 4]],
                tex,
            }
        };
        let first_tint = [0.25, 0.5, 1.0, 0.75];
        let second_tint = [1.0, 0.0, 0.0, 0.5];
        let expected = Output {
            vertices: [
                ([-0.5, -0.5, 0.125, 1.0], [0.625, 0.375], first_tint),
                ([0.0, -0.5, 0.125, 1.0], [0.375, 0.375], first_tint),
                ([0.0, 0.0, 0.125, 1.0], [0.375, 0.625], first_tint),
                ([-0.5, 0.0, 0.125, 1.0], [0.625, 0.625], first_tint),
                ([-0.25, -0.25, 0.25, 1.0], [0.375, 0.25], second_tint),
                ([0.0, -0.25, 0.25, 1.0], [0.625, 0.25], second_tint),
                ([0.0, 0.0, 0.25, 1.0], [0.625, 0.5], second_tint),
                ([-0.25, 0.0, 0.25, 1.0], [0.375, 0.5], second_tint),
            ]
            .map(expected_vertex)
            .to_vec(),
            indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
            shadings: vec![material],
            cmds: vec![Cmd::Draw(Draw {
                first: 0,
                count: 12,
                shading: 0,
                raster: RASTER,
                scissor: SCISSOR,
                pulled: false,
                field_row: false,
            })],
            ..Default::default()
        };
        assert_eq!(actual.vertices, expected.vertices);
        assert_eq!(actual.indices, expected.indices);
        assert_eq!(actual.digest(), expected.digest());
        assert_eq!(actual.draw_ops, 1);
    }

    #[test]
    fn atlas_quad_batch_is_atomic_and_skips_empty_draws() {
        let material = shading();
        let mut out = Output::default();
        out.append_layout_quad(VIEWPORT, QUAD, material, RASTER, SCISSOR)
            .unwrap();
        let before = out.digest();
        let clipped_out = Quad {
            bounds: [[30.0; 2], [40.0; 2]],
            ..QUAD
        };
        let zero_area = Quad {
            bounds: [[1.0; 2]; 2],
            ..QUAD
        };
        for (quads, scissor) in [
            (&[][..], SCISSOR),
            (&[clipped_out, zero_area][..], SCISSOR),
            (&[QUAD][..], Rect::default()),
        ] {
            out.append_layout_quads(VIEWPORT, quads, material, RASTER, scissor)
                .unwrap();
        }
        let invalid = Quad {
            uv: [[f32::NAN; 2]; 2],
            ..clipped_out
        };
        assert_eq!(
            out.append_layout_quads(VIEWPORT, &[QUAD, invalid], material, RASTER, SCISSOR),
            Err(LayoutDrawError::InvalidQuad)
        );
        let invalid_viewport = Viewport {
            logical_size: [0.0; 2],
            ..VIEWPORT
        };
        assert_eq!(
            out.append_layout_quads(invalid_viewport, &[QUAD], material, RASTER, SCISSOR),
            Err(LayoutDrawError::InvalidViewport)
        );
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, 1);

        out.draw_ops = u32::MAX;
        assert_eq!(
            out.append_layout_quads(VIEWPORT, &[QUAD, QUAD], material, RASTER, SCISSOR),
            Err(LayoutDrawError::HostDraw(HostDrawError::FrameTooLarge))
        );
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, u32::MAX);
    }

    #[test]
    fn affine_pane_opacity_resets_at_a_nonpropagating_parent() {
        let material = shading();
        let root = AffinePane {
            parent: None,
            local_to_parent: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            scissor: None,
            visible: true,
            opacity: 0.5,
            children_inherit_opacity: true,
            content: Some(PaneQuad {
                quad: QUAD,
                shading: &material,
                raster: RASTER,
            }),
        };
        let panes = [
            root,
            AffinePane {
                parent: Some(0),
                children_inherit_opacity: false,
                ..root
            },
            AffinePane {
                parent: Some(1),
                ..root
            },
            AffinePane {
                parent: Some(2),
                opacity: 0.0,
                ..root
            },
        ];
        let mut out = Output::default();
        out.append_affine_layout_panes(VIEWPORT, &panes, SCISSOR)
            .unwrap();
        assert_eq!(out.draw_ops, 4);
        for (vertices, alpha) in out
            .vertices
            .as_chunks::<4>().0.iter()
            .zip([0.375, 0.1875, 0.375, 0.0])
        {
            for vertex in vertices {
                assert_eq!(vertex.color[0], [0.25, 0.5, 1.0, alpha]);
            }
        }
        for vertices in out.vertices[4..].as_chunks::<4>().0 {
            for (base, actual) in out.vertices[..4].iter().zip(vertices) {
                assert_eq!(actual.pos, base.pos);
                assert_eq!(actual.tex, base.tex);
            }
        }
    }

    #[test]
    fn invalid_opacity_or_source_alpha_rolls_back_affine_panes() {
        let material = shading();
        let content = PaneQuad {
            quad: QUAD,
            shading: &material,
            raster: RASTER,
        };
        let root = AffinePane {
            parent: None,
            local_to_parent: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            scissor: None,
            visible: true,
            opacity: 0.5,
            children_inherit_opacity: true,
            content: Some(content),
        };
        let mut out = Output::default();
        out.append_layout_quad(VIEWPORT, QUAD, material, RASTER, SCISSOR)
            .unwrap();
        let before = out.digest();
        for opacity in [f32::NAN, f32::INFINITY, -0.25, 1.25] {
            let invalid = AffinePane {
                parent: Some(0),
                opacity,
                ..root
            };
            assert_eq!(
                out.append_affine_layout_panes(VIEWPORT, &[root, invalid], SCISSOR),
                Err(PaneDrawError::InvalidPane { index: 1 })
            );
            assert_eq!(out.digest(), before);
        }
        let mut invalid_content = content;
        invalid_content.quad.color[3] = 2.0;
        let invalid = AffinePane {
            parent: Some(0),
            content: Some(invalid_content),
            ..root
        };
        assert_eq!(
            out.append_affine_layout_panes(VIEWPORT, &[root, invalid], SCISSOR),
            Err(PaneDrawError::Draw {
                index: 1,
                error: LayoutDrawError::InvalidQuad
            })
        );
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, 1);
    }

    #[test]
    fn affine_panes_compose_poses_and_screen_scissors() {
        let root = AffinePane {
            parent: None,
            local_to_parent: [[1.0, -1.0, 4.0], [1.0, 1.0, 2.0]],
            scissor: Some(Rect {
                x: 100,
                y: 100,
                w: 230,
                h: 200,
            }),
            visible: true,
            opacity: 1.0,
            children_inherit_opacity: true,
            content: None,
        };
        let material = shading();
        let child = AffinePane {
            parent: Some(0),
            local_to_parent: [[-1.0, 0.0, 2.0], [0.0, 1.0, 1.0]],
            scissor: Some(Rect {
                x: 90,
                y: 130,
                w: 200,
                h: 180,
            }),
            content: Some(PaneQuad {
                quad: Quad {
                    bounds: [[0.0; 2], [2.0, 1.0]],
                    ..QUAD
                },
                shading: &material,
                raster: RASTER,
            }),
            ..root
        };
        let mut out = Output::default();
        out.append_affine_layout_panes(VIEWPORT, &[root, child], SCISSOR)
            .unwrap();
        let [Cmd::Draw(draw)] = out.cmds.as_slice() else {
            panic!("expected one reflected child");
        };
        assert_eq!(
            draw.scissor,
            Rect {
                x: 160,
                y: 132,
                w: 130,
                h: 132
            }
        );
        assert_eq!(
            out.vertices.iter().map(|v| v.pos).collect::<Vec<_>>(),
            [
                [-0.25, -0.25, 0.125, 1.0],
                [-0.45, -0.45, 0.125, 1.0],
                [-0.55, -0.35, 0.125, 1.0],
                [-0.35, -0.15, 0.125, 1.0],
            ]
        );
    }

    #[test]
    fn invalid_affine_pane_rolls_back_earlier_draws() {
        let material = shading();
        let root = AffinePane {
            parent: None,
            local_to_parent: [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            scissor: None,
            visible: true,
            opacity: 1.0,
            children_inherit_opacity: true,
            content: Some(PaneQuad {
                quad: QUAD,
                shading: &material,
                raster: RASTER,
            }),
        };
        let bad = AffinePane {
            parent: Some(0),
            local_to_parent: [[f32::MAX, 0.0, 0.0], [0.0, 1.0, 0.0]],
            ..root
        };
        let mut out = Output::default();
        out.append_layout_quad(VIEWPORT, QUAD, material, RASTER, SCISSOR)
            .unwrap();
        let before = out.digest();
        assert_eq!(
            out.append_affine_layout_panes(VIEWPORT, &[root, bad], SCISSOR),
            Err(PaneDrawError::InvalidPane { index: 1 })
        );
        assert_eq!(
            out.append_affine_layout_panes(
                VIEWPORT,
                &[
                    root,
                    AffinePane {
                        parent: Some(1),
                        visible: false,
                        ..bad
                    }
                ],
                SCISSOR
            ),
            Err(PaneDrawError::InvalidParent { index: 1 })
        );
        let clipped = AffinePane {
            scissor: Some(Rect::default()),
            ..root
        };
        out.append_affine_layout_panes(VIEWPORT, &[clipped, bad], SCISSOR)
            .unwrap();
        out.append_affine_layout_panes(
            VIEWPORT,
            &[
                AffinePane {
                    visible: false,
                    ..root
                },
                bad,
            ],
            SCISSOR,
        )
        .unwrap();
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, 1);
    }

    #[test]
    fn panes_paint_in_preorder_with_relative_offsets_and_ancestor_clips() {
        let viewport = Viewport {
            logical_size: [64.0; 2],
            pixels: Rect {
                x: 0,
                y: 0,
                w: 640,
                h: 528,
            },
        };
        let material = shading();
        let red = [1.0, 0.0, 0.0, 1.0];
        let green = [0.0, 1.0, 0.0, 1.0];
        let blue = [0.0, 0.0, 1.0, 1.0];
        let draw = |color, size| PaneQuad {
            quad: Quad {
                bounds: [[0.0; 2], [size; 2]],
                uv: [[0.0; 2], [1.0; 2]],
                color,
                depth: 0.25,
            },
            shading: &material,
            raster: RASTER,
        };
        let root = Pane {
            parent: None,
            offset: [8.0, 4.0],
            clip: Some([[0.0; 2], [40.0, 36.0]]),
            visible: true,
            content: Some(draw(red, 8.0)),
        };
        let panes = [
            root,
            Pane {
                parent: Some(0),
                offset: [16.0, 8.0],
                clip: Some([[0.5, 0.25], [32.0; 2]]),
                content: None,
                ..root
            },
            Pane {
                parent: Some(1),
                offset: [-8.0, -4.0],
                clip: None,
                content: Some(draw(green, 40.0)),
                ..root
            },
            Pane {
                parent: Some(0),
                offset: [24.0, 16.0],
                clip: None,
                content: Some(draw(blue, 8.0)),
                ..root
            },
        ];
        let mut actual = Output::default();
        actual
            .append_layout_panes(viewport, &panes, viewport.pixels)
            .unwrap();

        let vertex = |positions: [[f32; 2]; 2], uv: [[f32; 2]; 2], color| {
            let [[x0, y0], [x1, y1]] = positions;
            let [[s0, t0], [s1, t1]] = uv;
            [
                (x0, y0, s0, t0),
                (x1, y0, s1, t0),
                (x1, y1, s1, t1),
                (x0, y1, s0, t1),
            ]
            .map(|(x, y, s, t)| {
                let mut tex = [[0.0; 3]; 8];
                tex[0] = [s, t, 1.0];
                Vertex {
                    pos: [x, y, 0.25, 1.0],
                    color: [color, [0.0; 4]],
                    tex,
                }
            })
        };
        let expected = Output {
            vertices: [
                vertex([[-0.75, -0.875], [-0.5, -0.625]], [[0.0; 2], [1.0; 2]], red),
                vertex(
                    [[-0.234375, -0.6171875], [0.5, 0.25]],
                    [[0.2125, 0.10625], [0.8; 2]],
                    green,
                ),
                vertex([[0.0, -0.375], [0.25, -0.125]], [[0.0; 2], [1.0; 2]], blue),
            ]
            .concat(),
            indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11],
            shadings: vec![material; 3],
            cmds: [0, 1, 2]
                .map(|i| {
                    Cmd::Draw(Draw {
                        first: 6 * i,
                        count: 6,
                        shading: i,
                        raster: RASTER,
                        scissor: viewport.pixels,
                        pulled: false,
                        field_row: false,
                    })
                })
                .to_vec(),
            ..Default::default()
        };
        assert_eq!(actual.vertices, expected.vertices);
        assert_eq!(actual.digest(), expected.digest());
        assert_eq!(actual.draw_ops, 3);
    }

    #[test]
    fn hidden_and_empty_panes_skip_their_subtrees() {
        let material = shading();
        let visible = Pane {
            parent: None,
            offset: [0.0; 2],
            clip: None,
            visible: true,
            content: Some(PaneQuad {
                quad: QUAD,
                shading: &material,
                raster: RASTER,
            }),
        };
        let panes = [
            Pane {
                visible: false,
                offset: [f32::NAN; 2],
                ..visible
            },
            Pane {
                parent: Some(0),
                offset: [f32::NAN; 2],
                ..visible
            },
            Pane {
                clip: Some([[0.0; 2], [0.0, 1.0]]),
                ..visible
            },
            Pane {
                parent: Some(2),
                offset: [f32::NAN; 2],
                ..visible
            },
            visible,
        ];
        let mut actual = Output::default();
        actual
            .append_layout_panes(VIEWPORT, &panes, SCISSOR)
            .unwrap();
        let mut expected = Output::default();
        expected
            .append_layout_quad(VIEWPORT, QUAD, material, RASTER, SCISSOR)
            .unwrap();
        assert_eq!(actual.digest(), expected.digest());
        assert_eq!(actual.draw_ops, 1);
    }

    #[test]
    fn invalid_layout_panes_leave_the_frame_unchanged() {
        let material = shading();
        let pane = Pane {
            parent: None,
            offset: [0.0; 2],
            clip: None,
            visible: true,
            content: Some(PaneQuad {
                quad: QUAD,
                shading: &material,
                raster: RASTER,
            }),
        };
        let mut out = Output::default();
        out.append_layout_quad(VIEWPORT, QUAD, material, RASTER, SCISSOR)
            .unwrap();
        let before = out.digest();
        for (panes, error) in [
            (
                vec![
                    pane,
                    Pane {
                        offset: [f32::NAN; 2],
                        ..pane
                    },
                ],
                PaneDrawError::InvalidPane { index: 1 },
            ),
            (
                vec![
                    pane,
                    Pane {
                        clip: Some([[2.0; 2], [1.0; 2]]),
                        ..pane
                    },
                ],
                PaneDrawError::InvalidPane { index: 1 },
            ),
            (
                vec![
                    pane,
                    pane,
                    Pane {
                        parent: Some(0),
                        ..pane
                    },
                ],
                PaneDrawError::InvalidParent { index: 2 },
            ),
            (
                vec![
                    pane,
                    Pane {
                        parent: Some(1),
                        ..pane
                    },
                ],
                PaneDrawError::InvalidParent { index: 1 },
            ),
            (
                vec![
                    pane,
                    Pane {
                        content: Some(PaneQuad {
                            quad: Quad {
                                depth: -1.0,
                                ..QUAD
                            },
                            shading: &material,
                            raster: RASTER,
                        }),
                        ..pane
                    },
                ],
                PaneDrawError::Draw {
                    index: 1,
                    error: LayoutDrawError::InvalidQuad,
                },
            ),
        ] {
            assert_eq!(
                out.append_layout_panes(VIEWPORT, &panes, SCISSOR),
                Err(error)
            );
            assert_eq!(out.digest(), before);
            assert_eq!(out.draw_ops, 1);
        }

        out.draw_ops = u32::MAX - 1;
        assert_eq!(
            out.append_layout_panes(VIEWPORT, &[pane, pane], SCISSOR),
            Err(PaneDrawError::Draw {
                index: 1,
                error: LayoutDrawError::HostDraw(HostDrawError::FrameTooLarge),
            })
        );
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, u32::MAX - 1);
    }
}
