//! Submission of host-authored indexed meshes.

use crate::affine::{self, Matrix3x4};
use crate::host_draw::HostDrawError;
use crate::{Output, Raster, Rect, Shading, Vertex, EFB_HEIGHT, EFB_WIDTH};

/// Model-space position and the attributes passed directly to the renderer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshVertex {
    pub position: [f32; 3],
    /// Two RGBA color channels.
    pub color: [[f32; 4]; 2],
    /// Eight texture coordinates in `(s, t, q)` form.
    pub tex: [[f32; 3]; 8],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// Model and view transforms can be combined with [`affine::compose`].
    pub model_to_view: Matrix3x4,
    /// Row-major matrix mapping view-space `[x, y, z, 1]` to renderer clip space.
    pub view_to_clip: [[f32; 4]; 4],
}

/// Per-vertex model-to-view transforms followed by a shared clip projection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionPalette<'a> {
    pub model_to_view: &'a [Matrix3x4],
    /// One zero-based palette index per source vertex, in vertex order.
    pub matrix_indices: &'a [usize],
    /// Row-major matrix mapping view-space `[x, y, z, 1]` to renderer clip space.
    pub view_to_clip: [[f32; 4]; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshDrawError {
    NonFiniteTransform,
    NonFiniteVertex { index: usize },
    NonFiniteClipPosition { index: usize },
    MatrixIndexCount { expected: usize, actual: usize },
    MatrixIndexOutOfBounds { vertex: usize, matrix: usize },
    NonFinitePaletteMatrix { matrix: usize },
    HostDraw(HostDrawError),
}

enum MeshTransform<'a> {
    Single(&'a Transform),
    Palette(&'a PositionPalette<'a>),
}

impl MeshTransform<'_> {
    fn projection(&self, vertex_count: usize) -> Result<&[[f32; 4]; 4], MeshDrawError> {
        let view_to_clip = match self {
            Self::Single(transform) => {
                if !transform
                    .model_to_view
                    .iter()
                    .flatten()
                    .all(|v| v.is_finite())
                {
                    return Err(MeshDrawError::NonFiniteTransform);
                }
                &transform.view_to_clip
            }
            Self::Palette(palette) => {
                if palette.matrix_indices.len() != vertex_count {
                    return Err(MeshDrawError::MatrixIndexCount {
                        expected: vertex_count,
                        actual: palette.matrix_indices.len(),
                    });
                }
                &palette.view_to_clip
            }
        };
        if !view_to_clip.iter().flatten().all(|v| v.is_finite()) {
            return Err(MeshDrawError::NonFiniteTransform);
        }
        Ok(view_to_clip)
    }

    fn position_matrix(&self, vertex: usize) -> Result<&Matrix3x4, MeshDrawError> {
        match self {
            Self::Single(transform) => Ok(&transform.model_to_view),
            Self::Palette(palette) => {
                let matrix = palette.matrix_indices[vertex];
                let rows = palette
                    .model_to_view
                    .get(matrix)
                    .ok_or(MeshDrawError::MatrixIndexOutOfBounds { vertex, matrix })?;
                if !rows.iter().flatten().all(|v| v.is_finite()) {
                    return Err(MeshDrawError::NonFinitePaletteMatrix { matrix });
                }
                Ok(rows)
            }
        }
    }
}

impl Output {
    /// Transforms model-space vertices and appends one indexed triangle draw.
    /// Colors, texture coordinates, and triangle order are preserved. The
    /// renderer handles homogeneous clipping and perspective division.
    /// The caller provides material state with texture IDs available to the
    /// renderer. The indices are relative to `vertices`. Submit before any
    /// framebuffer copy that should include the mesh.
    ///
    /// No draw is appended if the triangle list or the intersection of the
    /// scissor and the EFB is empty. An error leaves the frame untouched.
    pub fn append_host_mesh(
        &mut self,
        vertices: &[MeshVertex],
        triangles: &[[u32; 3]],
        transform: &Transform,
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), MeshDrawError> {
        self.append_projected_mesh(
            vertices,
            triangles,
            MeshTransform::Single(transform),
            shading,
            raster,
            scissor,
        )
    }

    /// Appends one indexed triangle draw with a position matrix per vertex.
    /// Palette indices correspond to the source vertex slice and apply only to
    /// positions. Colors, texture coordinates, and triangle order are preserved.
    /// A non-finite palette matrix is rejected only if a vertex selects it.
    /// Empty draws and errors follow the rules of [`Self::append_host_mesh`].
    pub fn append_host_mesh_with_palette(
        &mut self,
        vertices: &[MeshVertex],
        triangles: &[[u32; 3]],
        palette: &PositionPalette<'_>,
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), MeshDrawError> {
        self.append_projected_mesh(
            vertices,
            triangles,
            MeshTransform::Palette(palette),
            shading,
            raster,
            scissor,
        )
    }

    fn append_projected_mesh(
        &mut self,
        vertices: &[MeshVertex],
        triangles: &[[u32; 3]],
        transform: MeshTransform<'_>,
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), MeshDrawError> {
        let scissor = Rect {
            w: scissor.w.min((EFB_WIDTH as u32).saturating_sub(scissor.x)),
            h: scissor.h.min((EFB_HEIGHT as u32).saturating_sub(scissor.y)),
            ..scissor
        };
        if triangles.is_empty() || scissor.w == 0 || scissor.h == 0 {
            return Ok(());
        }
        let view_to_clip = transform.projection(vertices.len())?;

        let too_large = MeshDrawError::HostDraw(HostDrawError::FrameTooLarge);
        u32::try_from(vertices.len()).map_err(|_| too_large)?;
        let mut projected = Vec::new();
        projected
            .try_reserve_exact(vertices.len())
            .map_err(|_| too_large)?;
        for (index, vertex) in vertices.iter().enumerate() {
            if !vertex
                .position
                .iter()
                .chain(vertex.color.iter().flatten())
                .chain(vertex.tex.iter().flatten())
                .all(|v| v.is_finite())
            {
                return Err(MeshDrawError::NonFiniteVertex { index });
            }
            let [x, y, z] =
                affine::transform_point(transform.position_matrix(index)?, vertex.position);
            let pos = view_to_clip.map(|[a, b, c, d]| a * x + b * y + c * z + d);
            if !pos.iter().all(|v| v.is_finite()) {
                return Err(MeshDrawError::NonFiniteClipPosition { index });
            }
            projected.push(Vertex {
                pos,
                color: vertex.color,
                tex: vertex.tex,
            });
        }
        self.append_host_triangles(&projected, triangles, shading, raster, scissor)
            .map_err(MeshDrawError::HostDraw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sh, Cmd, Draw, NO_TEXTURE, SHADING_WORDS};

    const RASTER: Raster = Raster {
        blend: 8,
        zmode: 0,
        cull: 0,
        efb_alpha: false,
    };
    const SCISSOR: Rect = Rect {
        x: 16,
        y: 32,
        w: 160,
        h: 128,
    };
    const TRIANGLES: [[u32; 3]; 2] = [[2, 0, 1], [0, 2, 3]];
    const TRANSFORM: Transform = Transform {
        model_to_view: [
            [0.0, -1.0, 0.0, 3.0],
            [2.0, 0.0, 0.0, -1.0],
            [0.0, 0.0, 0.5, 4.0],
        ],
        view_to_clip: [
            [0.5, 0.0, 0.0, -1.0],
            [0.0, 0.25, 0.0, 0.5],
            [0.0, 0.0, 1.0, -3.0],
            [0.0, 0.0, 0.5, 0.0],
        ],
    };

    fn shading() -> Shading {
        let mut words = [0; SHADING_WORDS];
        words[sh::TEX..sh::TEX + 8].fill(NO_TEXTURE);
        words[sh::ENV] = (15 << 12) | (15 << 8) | (15 << 4) | 10 | (1 << 19);
        words[sh::ENV + 1] = (7 << 13) | (7 << 10) | (7 << 7) | (5 << 4) | (1 << 19);
        words[sh::ALPHA_TEST] = (7 << 16) | (7 << 19);
        words[sh::BLEND] = RASTER.blend;
        Shading(words)
    }

    fn mesh() -> [MeshVertex; 4] {
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 2.0],
            [1.0, 1.0, 2.0],
        ];
        std::array::from_fn(|index| MeshVertex {
            position: positions[index],
            color: [
                [0.25 * index as f32, 0.5, 0.75, 1.0],
                [0.5, 0.25, 0.75, 0.5],
            ],
            tex: std::array::from_fn(|coord| [0.125 * coord as f32, 0.25 * index as f32, 0.5]),
        })
    }

    fn prior_frame() -> Output {
        Output {
            vertices: vec![Vertex::default()],
            indices: vec![0, 0, 0],
            cmds: vec![Cmd::Draw(Draw {
                first: 0,
                count: 3,
                shading: 0,
                raster: RASTER,
                scissor: SCISSOR,
                pulled: false,
                field_row: false,
            })],
            shadings: vec![shading()],
            draw_ops: 1,
            ..Default::default()
        }
    }

    #[test]
    fn projected_mesh_matches_renderer_input() {
        let input = mesh();
        let mut actual = prior_frame();
        actual
            .append_host_mesh(&input, &TRIANGLES, &TRANSFORM, shading(), RASTER, SCISSOR)
            .unwrap();

        let positions = [
            [0.5, 0.25, 1.0, 2.0],
            [0.5, 0.75, 1.0, 2.0],
            [0.0, 0.25, 2.0, 2.5],
            [0.0, 0.75, 2.0, 2.5],
        ];
        let mut expected = prior_frame();
        expected
            .vertices
            .extend(positions.into_iter().zip(input).map(|(pos, v)| Vertex {
                pos,
                color: v.color,
                tex: v.tex,
            }));
        expected.indices.extend([3, 1, 2, 1, 3, 4]);
        expected.shadings.push(shading());
        expected.cmds.push(Cmd::Draw(Draw {
            first: 3,
            count: 6,
            shading: 1,
            raster: RASTER,
            scissor: SCISSOR,
            pulled: false,
            field_row: false,
        }));
        assert_eq!(actual.vertices, expected.vertices);
        assert_eq!(actual.indices, expected.indices);
        assert_eq!(actual.digest(), expected.digest());
        assert_eq!(actual.draw_ops, 2);
        assert!(actual.records.is_empty());
    }

    #[test]
    fn composed_affine_transform_precedes_homogeneous_projection() {
        let model = [
            [2.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 2.0],
            [0.0, 0.0, 1.0, 3.0],
        ];
        let view = [
            [0.0, -1.0, 0.0, 4.0],
            [1.0, 0.0, 0.0, -2.0],
            [0.0, 0.0, 3.0, -1.0],
        ];
        let transform = Transform {
            model_to_view: affine::compose(&view, &model),
            ..TRANSFORM
        };
        let mut out = Output::default();
        let scissor = Rect {
            x: 320,
            y: 264,
            w: u32::MAX,
            h: u32::MAX,
        };
        out.append_host_mesh(
            &mesh()[..3],
            &[[0, 1, 2]],
            &transform,
            shading(),
            RASTER,
            scissor,
        )
        .unwrap();
        assert_eq!(out.vertices[0].pos, [0.0, 0.25, 5.0, 4.0]);
        assert_eq!(out.vertices[1].pos, [0.0, 0.75, 5.0, 4.0]);
        assert_eq!(out.vertices[2].pos, [-0.5, 0.25, 11.0, 7.0]);
        let [Cmd::Draw(draw)] = out.cmds.as_slice() else {
            panic!("expected a draw")
        };
        assert_eq!(
            draw.scissor,
            Rect {
                x: 320,
                y: 264,
                w: 320,
                h: 264
            }
        );
    }

    #[test]
    fn palette_projects_each_vertex_and_preserves_attributes() {
        let input = mesh();
        let mut unused = TRANSFORM.model_to_view;
        unused[0][0] = f32::NAN;
        let palette = PositionPalette {
            model_to_view: &[
                TRANSFORM.model_to_view,
                [
                    [1.0, 0.0, 0.0, 8.0],
                    [0.0, 2.0, 0.0, 4.0],
                    [0.0, 0.0, 1.0, 6.0],
                ],
                unused,
            ],
            matrix_indices: &[0, 1, 0, 1],
            view_to_clip: TRANSFORM.view_to_clip,
        };
        let mut out = prior_frame();
        out.append_host_mesh_with_palette(&input, &TRIANGLES, &palette, shading(), RASTER, SCISSOR)
            .unwrap();

        let positions = [
            [0.5, 0.25, 1.0, 2.0],
            [3.5, 1.5, 3.0, 3.0],
            [0.0, 0.25, 2.0, 2.5],
            [3.5, 2.0, 5.0, 4.0],
        ];
        for ((actual, input), pos) in out.vertices[1..].iter().zip(input).zip(positions) {
            assert_eq!(
                *actual,
                Vertex {
                    pos,
                    color: input.color,
                    tex: input.tex
                }
            );
        }
        assert_eq!(out.indices, [0, 0, 0, 3, 1, 2, 1, 3, 4]);
        assert_eq!(out.draw_ops, 2);
    }

    #[test]
    fn bad_palette_leaves_the_existing_frame_untouched() {
        let input = mesh();
        let mut bad_matrix = TRANSFORM.model_to_view;
        bad_matrix[2][3] = f32::INFINITY;
        let palette = PositionPalette {
            model_to_view: &[TRANSFORM.model_to_view, bad_matrix],
            matrix_indices: &[0, 0, 0, 2],
            view_to_clip: TRANSFORM.view_to_clip,
        };
        let mut out = prior_frame();
        let before = out.digest();
        let mut submit = |palette: &PositionPalette<'_>| {
            out.append_host_mesh_with_palette(
                &input,
                &TRIANGLES,
                palette,
                shading(),
                RASTER,
                SCISSOR,
            )
        };
        assert_eq!(
            submit(&palette),
            Err(MeshDrawError::MatrixIndexOutOfBounds {
                vertex: 3,
                matrix: 2
            })
        );
        assert_eq!(
            submit(&PositionPalette {
                matrix_indices: &[0; 3],
                ..palette
            }),
            Err(MeshDrawError::MatrixIndexCount {
                expected: 4,
                actual: 3
            })
        );
        assert_eq!(
            submit(&PositionPalette {
                matrix_indices: &[0; 5],
                ..palette
            }),
            Err(MeshDrawError::MatrixIndexCount {
                expected: 4,
                actual: 5
            })
        );
        assert_eq!(
            submit(&PositionPalette {
                model_to_view: &[],
                ..palette
            }),
            Err(MeshDrawError::MatrixIndexOutOfBounds {
                vertex: 0,
                matrix: 0
            })
        );
        assert_eq!(
            submit(&PositionPalette {
                matrix_indices: &[0, 0, 0, 1],
                ..palette
            }),
            Err(MeshDrawError::NonFinitePaletteMatrix { matrix: 1 })
        );
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, 1);
    }

    #[test]
    fn mesh_errors_and_empty_draws_leave_frame_unchanged() {
        let mut out = prior_frame();
        let before = out.digest();
        let input = mesh();
        assert_eq!(
            out.append_host_mesh(&input, &[[3, 2, 4]], &TRANSFORM, shading(), RASTER, SCISSOR),
            Err(MeshDrawError::HostDraw(
                HostDrawError::VertexIndexOutOfBounds
            ))
        );
        let mut bad = input;
        bad[1].tex[7][1] = f32::NAN;
        assert_eq!(
            out.append_host_mesh(&bad, &TRIANGLES, &TRANSFORM, shading(), RASTER, SCISSOR),
            Err(MeshDrawError::NonFiniteVertex { index: 1 })
        );
        let mut transform = TRANSFORM;
        transform.view_to_clip[0][0] = f32::INFINITY;
        assert_eq!(
            out.append_host_mesh(&input, &TRIANGLES, &transform, shading(), RASTER, SCISSOR),
            Err(MeshDrawError::NonFiniteTransform)
        );
        transform.view_to_clip[0][0] = f32::MAX;
        assert_eq!(
            out.append_host_mesh(&input, &TRIANGLES, &transform, shading(), RASTER, SCISSOR),
            Err(MeshDrawError::NonFiniteClipPosition { index: 0 })
        );
        transform = TRANSFORM;
        transform.model_to_view[0] = [f32::MAX, 0.0, 0.0, f32::MAX];
        assert_eq!(
            out.append_host_mesh(&input, &TRIANGLES, &transform, shading(), RASTER, SCISSOR),
            Err(MeshDrawError::NonFiniteClipPosition { index: 1 })
        );
        out.append_host_mesh(&bad, &[], &transform, shading(), RASTER, SCISSOR)
            .unwrap();
        out.append_host_mesh(
            &bad,
            &TRIANGLES,
            &transform,
            shading(),
            RASTER,
            Rect::default(),
        )
        .unwrap();
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, 1);

        out.draw_ops = u32::MAX;
        assert_eq!(
            out.append_host_mesh(&input, &TRIANGLES, &TRANSFORM, shading(), RASTER, SCISSOR),
            Err(MeshDrawError::HostDraw(HostDrawError::FrameTooLarge))
        );
        assert_eq!(out.digest(), before);
        assert_eq!(out.draw_ops, u32::MAX);
    }
}
