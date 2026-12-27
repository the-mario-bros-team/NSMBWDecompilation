use std::hash::{Hash, Hasher};

use game_files::brlyt::{Kind, Layout, Pane, Surface};

use crate::animator::{AnimationSample, TrackTarget};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn intersection(self, other: Self) -> Option<Self> {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        (right > left && bottom > top).then_some(Self {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        })
    }
}

pub type Color = [u8; 4];

#[derive(Clone, Debug, PartialEq)]
pub struct UiQuad {
    pub pane: String,
    /// Top-left, top-right, bottom-left, bottom-right after all transforms.
    pub points: [Point; 4],
    pub colors: [Color; 4],
    pub material: Option<u16>,
    pub alpha: u8,
    pub clip: Option<Rect>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UiText {
    pub pane: String,
    pub text: String,
    pub bounds: Rect,
    pub colors: [Color; 2],
    pub font: u16,
    pub font_size: [f32; 2],
    pub alignment: u8,
    pub alpha: u8,
    pub clip: Option<Rect>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiFrame {
    pub quads: Vec<UiQuad>,
    pub texts: Vec<UiText>,
}

impl UiFrame {
    /// Stable FNV-1a hash of draw commands, independent of process hash seeds.
    pub fn stable_hash(&self) -> u64 {
        let mut hash = StableHasher(0xcbf29ce484222325);
        for quad in &self.quads {
            0u8.hash(&mut hash);
            quad.pane.hash(&mut hash);
            for point in quad.points {
                point.x.to_bits().hash(&mut hash);
                point.y.to_bits().hash(&mut hash);
            }
            quad.colors.hash(&mut hash);
            quad.material.hash(&mut hash);
            quad.alpha.hash(&mut hash);
            hash_rect(&mut hash, quad.clip);
        }
        for text in &self.texts {
            1u8.hash(&mut hash);
            text.pane.hash(&mut hash);
            text.text.hash(&mut hash);
            hash_rect(&mut hash, Some(text.bounds));
            text.colors.hash(&mut hash);
            text.font.hash(&mut hash);
            text.font_size[0].to_bits().hash(&mut hash);
            text.font_size[1].to_bits().hash(&mut hash);
            text.alignment.hash(&mut hash);
            text.alpha.hash(&mut hash);
            hash_rect(&mut hash, text.clip);
        }
        hash.finish()
    }
}

#[derive(Default)]
struct StableHasher(u64);

impl Hasher for StableHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}

fn hash_rect(hash: &mut impl Hasher, rect: Option<Rect>) {
    match rect {
        Some(rect) => {
            1u8.hash(hash);
            rect.x.to_bits().hash(hash);
            rect.y.to_bits().hash(hash);
            rect.width.to_bits().hash(hash);
            rect.height.to_bits().hash(hash);
        }
        None => 0u8.hash(hash),
    }
}

#[derive(Clone, Copy, Debug)]
struct Matrix {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    x: f32,
    y: f32,
}

impl Matrix {
    const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        x: 0.0,
        y: 0.0,
    };

    fn then(self, other: Self) -> Self {
        Self {
            a: self.a * other.a + self.c * other.b,
            b: self.b * other.a + self.d * other.b,
            c: self.a * other.c + self.c * other.d,
            d: self.b * other.c + self.d * other.d,
            x: self.a * other.x + self.c * other.y + self.x,
            y: self.b * other.x + self.d * other.y + self.y,
        }
    }

    fn point(self, point: Point) -> Point {
        Point {
            x: self.a * point.x + self.c * point.y + self.x,
            y: self.b * point.x + self.d * point.y + self.y,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct PaneValues {
    translate: [f32; 3],
    rotate: [f32; 3],
    scale: [f32; 2],
    size: [f32; 2],
    alpha: Option<u8>,
    visible: Option<bool>,
    colors: Option<[Color; 4]>,
}

fn values(pane: &Pane, sample: Option<&AnimationSample>) -> PaneValues {
    let mut output = PaneValues {
        translate: pane.translate,
        rotate: pane.rotate,
        scale: pane.scale,
        size: pane.size,
        alpha: None,
        visible: None,
        colors: None,
    };
    let Some(tracks) = sample.and_then(|sample| sample.panes.get(&pane.name)) else {
        return output;
    };
    for (target, value) in tracks {
        match target {
            TrackTarget::Pane(index) => match *index {
                0..=2 => output.translate[usize::from(*index)] = *value,
                3..=5 => output.rotate[usize::from(*index - 3)] = *value,
                6..=7 => output.scale[usize::from(*index - 6)] = *value,
                8..=9 => output.size[usize::from(*index - 8)] = *value,
                _ => {}
            },
            TrackTarget::Visibility => output.visible = Some(*value != 0.0),
            TrackTarget::PaneColor(index) if *index == 16 => {
                output.alpha = Some(value.clamp(0.0, 255.0).round() as u8)
            }
            TrackTarget::PaneColor(index @ 0..=15) => {
                let colors = output.colors.get_or_insert(match &pane.kind {
                    Kind::Picture(surface) => surface.corner_colors,
                    Kind::Window(window) => window.content.corner_colors,
                    _ => [[255; 4]; 4],
                });
                let slot = usize::from(*index);
                colors[slot / 4][slot % 4] = value.clamp(0.0, 255.0).round() as u8;
            }
            _ => {}
        }
    }
    output
}

fn pane_matrix(parent: Matrix, values: PaneValues) -> Matrix {
    let radians = values.rotate[2].to_radians();
    let (sin, cos) = radians.sin_cos();
    let local = Matrix {
        a: cos * values.scale[0],
        b: sin * values.scale[0],
        c: -sin * values.scale[1],
        d: cos * values.scale[1],
        x: values.translate[0],
        y: values.translate[1],
    };
    parent.then(local)
}

fn corners(matrix: Matrix, origin: u8, size: [f32; 2]) -> [Point; 4] {
    let column = f32::from(origin % 3) * 0.5;
    let row = f32::from(origin / 3) * 0.5;
    let left = -size[0] * column;
    let top = -size[1] * row;
    [
        matrix.point(Point { x: left, y: top }),
        matrix.point(Point {
            x: left + size[0],
            y: top,
        }),
        matrix.point(Point {
            x: left,
            y: top + size[1],
        }),
        matrix.point(Point {
            x: left + size[0],
            y: top + size[1],
        }),
    ]
}

fn bounds(points: [Point; 4]) -> Rect {
    let (mut left, mut top, mut right, mut bottom) = (
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    );
    for point in points {
        left = left.min(point.x);
        top = top.min(point.y);
        right = right.max(point.x);
        bottom = bottom.max(point.y);
    }
    Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

fn with_alpha(mut color: Color, alpha: u8) -> Color {
    color[3] = ((u16::from(color[3]) * u16::from(alpha) + 127) / 255) as u8;
    color
}

struct SurfaceDraw {
    points: [Point; 4],
    material: Option<u16>,
    alpha: u8,
    clip: Option<Rect>,
    colors: Option<[Color; 4]>,
}

fn emit_surface(frame: &mut UiFrame, pane: &Pane, surface: &Surface, draw: SurfaceDraw) {
    let source = draw.colors.unwrap_or(surface.corner_colors);
    frame.quads.push(UiQuad {
        pane: pane.name.clone(),
        points: draw.points,
        colors: source.map(|color| with_alpha(color, draw.alpha)),
        material: draw.material,
        alpha: draw.alpha,
        clip: draw.clip,
    });
}

/// Evaluate a BRLYT pane tree into stable, renderer-neutral commands.
/// Canvas coordinates use the layout's top-left as `(0, 0)`; pane transforms
/// compose parent first, then translation, Z rotation, and scale.
pub fn evaluate(layout: &Layout, animation: Option<&AnimationSample>) -> UiFrame {
    let mut frame = UiFrame::default();
    let mut matrices = Vec::with_capacity(layout.panes.len());
    let mut alphas = Vec::with_capacity(layout.panes.len());
    let mut visible = Vec::with_capacity(layout.panes.len());
    let mut clips: Vec<Option<Rect>> = Vec::with_capacity(layout.panes.len());

    let root = if layout.centered {
        Matrix {
            x: layout.size[0] * 0.5,
            y: layout.size[1] * 0.5,
            ..Matrix::IDENTITY
        }
    } else {
        Matrix::IDENTITY
    };
    for pane in &layout.panes {
        let values = values(pane, animation);
        let parent = pane
            .parent
            .and_then(|parent| matrices.get(parent).copied())
            .unwrap_or(root);
        let matrix = pane_matrix(parent, values);
        let parent_alpha = pane.parent.map_or(255, |parent| {
            if layout.panes[parent].flags & 2 != 0 {
                alphas[parent]
            } else {
                255
            }
        });
        let alpha = values.alpha.unwrap_or(pane.alpha);
        let effective_alpha = ((u16::from(parent_alpha) * u16::from(alpha) + 127) / 255) as u8;
        let parent_visible = pane.parent.is_none_or(|parent| visible[parent]);
        let is_visible = parent_visible && pane.visible() && values.visible.unwrap_or(true);
        let parent_clip = pane.parent.and_then(|parent| clips[parent]);
        let points = corners(matrix, pane.origin, values.size);
        let own_bounds = bounds(points);
        let clip = if matches!(pane.kind, Kind::Bounding) && is_visible {
            match parent_clip {
                Some(parent) => Some(parent.intersection(own_bounds).unwrap_or(Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 0.0,
                    height: 0.0,
                })),
                None => Some(own_bounds),
            }
        } else {
            parent_clip
        };

        matrices.push(matrix);
        alphas.push(effective_alpha);
        visible.push(is_visible);
        clips.push(clip);

        if !is_visible
            || clip.is_some_and(|rect| {
                rect.width <= 0.0 || rect.height <= 0.0 || rect.intersection(own_bounds).is_none()
            })
        {
            continue;
        }
        match &pane.kind {
            Kind::Picture(surface) => emit_surface(
                &mut frame,
                pane,
                surface,
                SurfaceDraw {
                    points,
                    material: Some(surface.material),
                    alpha: effective_alpha,
                    clip,
                    colors: values.colors,
                },
            ),
            Kind::Window(window) => {
                emit_surface(
                    &mut frame,
                    pane,
                    &window.content,
                    SurfaceDraw {
                        points,
                        material: Some(window.content.material),
                        alpha: effective_alpha,
                        clip,
                        colors: values.colors,
                    },
                );
                for frame_part in &window.frames {
                    emit_surface(
                        &mut frame,
                        pane,
                        &window.content,
                        SurfaceDraw {
                            points,
                            material: Some(frame_part.material),
                            alpha: effective_alpha,
                            clip,
                            colors: None,
                        },
                    );
                }
            }
            Kind::Text(text) => {
                let text_value = String::from_utf16_lossy(&text.text);
                frame.texts.push(UiText {
                    pane: pane.name.clone(),
                    text: text_value,
                    bounds: own_bounds,
                    colors: text.colors.map(|color| with_alpha(color, effective_alpha)),
                    font: text.font,
                    font_size: text.font_size,
                    alignment: text.alignment,
                    alpha: effective_alpha,
                    clip,
                });
            }
            Kind::Null | Kind::Bounding => {}
        }
    }
    frame
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animator::TrackTarget;
    use game_files::brlyt::{Group, Layout, Pane};

    fn pane(name: &str, parent: Option<usize>, kind: Kind) -> Pane {
        Pane {
            name: name.into(),
            parent,
            flags: 1 | 2,
            origin: 0,
            alpha: 255,
            translate: [0.0; 3],
            rotate: [0.0; 3],
            scale: [1.0; 2],
            size: [10.0; 2],
            kind,
            user_data: Vec::new(),
        }
    }

    fn surface() -> Surface {
        Surface {
            corner_colors: [[255, 255, 255, 255]; 4],
            material: 2,
            tex_coords: Vec::new(),
        }
    }

    fn layout(panes: Vec<Pane>) -> Layout {
        Layout {
            centered: false,
            size: [640.0, 480.0],
            textures: Vec::new(),
            fonts: Vec::new(),
            materials: Vec::new(),
            panes,
            groups: Vec::<Group>::new(),
        }
    }

    fn sample(name: &str, tracks: &[(TrackTarget, f32)]) -> AnimationSample {
        AnimationSample {
            panes: [(name.to_string(), tracks.iter().copied().collect())]
                .into_iter()
                .collect(),
            materials: Default::default(),
        }
    }

    #[test]
    fn evaluates_parent_child_transforms() {
        let mut root = pane("root", None, Kind::Null);
        root.translate = [10.0, 20.0, 0.0];
        let mut child = pane("child", Some(0), Kind::Picture(surface()));
        child.translate = [4.0, 5.0, 0.0];
        let frame = evaluate(&layout(vec![root, child]), None);
        assert_eq!(frame.quads[0].points[0], Point { x: 14.0, y: 25.0 });
    }

    #[test]
    fn origin_alignment_anchors_center_and_right() {
        let mut center = pane("center", None, Kind::Picture(surface()));
        center.origin = 4;
        let mut right = pane("right", None, Kind::Picture(surface()));
        right.origin = 2;
        let frame = evaluate(&layout(vec![center, right]), None);
        assert_eq!(frame.quads[0].points[0], Point { x: -5.0, y: -5.0 });
        assert_eq!(frame.quads[1].points[0].x, -10.0);
    }

    #[test]
    fn applies_scale_and_rotation_to_quad_points() {
        let mut pane = pane("shape", None, Kind::Picture(surface()));
        pane.scale = [2.0, 1.0];
        pane.rotate[2] = 90.0;
        let frame = evaluate(&layout(vec![pane]), None);
        assert!((frame.quads[0].points[1].y - 20.0).abs() < 0.001);
        assert!((frame.quads[0].points[2].x + 10.0).abs() < 0.001);
    }

    #[test]
    fn parent_alpha_is_multiplied_when_passed() {
        let mut root = pane("root", None, Kind::Null);
        root.alpha = 128;
        let mut child = pane("child", Some(0), Kind::Picture(surface()));
        child.alpha = 128;
        let frame = evaluate(&layout(vec![root, child]), None);
        assert_eq!(frame.quads[0].alpha, 64);
    }

    #[test]
    fn parent_alpha_resets_when_not_passed() {
        let mut root = pane("root", None, Kind::Null);
        root.flags = 1;
        root.alpha = 32;
        let frame = evaluate(
            &layout(vec![root, pane("child", Some(0), Kind::Picture(surface()))]),
            None,
        );
        assert_eq!(frame.quads[0].alpha, 255);
    }

    #[test]
    fn hidden_parent_hides_descendants() {
        let mut root = pane("root", None, Kind::Null);
        root.flags = 0;
        let frame = evaluate(
            &layout(vec![root, pane("child", Some(0), Kind::Picture(surface()))]),
            None,
        );
        assert!(frame.quads.is_empty());
    }

    #[test]
    fn bounding_pane_clips_child_bounds() {
        let mut clipper = pane("clip", None, Kind::Bounding);
        clipper.size = [5.0, 5.0];
        let mut child = pane("child", Some(0), Kind::Picture(surface()));
        child.translate = [3.0, 3.0, 0.0];
        let frame = evaluate(&layout(vec![clipper, child]), None);
        assert_eq!(
            frame.quads[0].clip,
            Some(Rect {
                x: 0.0,
                y: 0.0,
                width: 5.0,
                height: 5.0
            })
        );
    }

    #[test]
    fn disjoint_parent_clip_hides_child_instead_of_removing_clip() {
        let mut clipper = pane("clip", None, Kind::Bounding);
        clipper.size = [5.0, 5.0];
        let mut child = pane("child", Some(0), Kind::Picture(surface()));
        child.translate = [20.0, 20.0, 0.0];
        let frame = evaluate(&layout(vec![clipper, child]), None);
        assert!(frame.quads.is_empty());
    }

    #[test]
    fn centered_canvas_converts_center_origin_to_top_left_coordinates() {
        let mut screen = layout(vec![pane("screen", None, Kind::Picture(surface()))]);
        screen.centered = true;
        screen.size = [640.0, 480.0];
        let frame = evaluate(&screen, None);
        assert_eq!(frame.quads[0].points[0], Point { x: 320.0, y: 240.0 });
    }

    #[test]
    fn pane_animation_overrides_translation_and_size() {
        let values = sample(
            "animated",
            &[(TrackTarget::Pane(0), 20.0), (TrackTarget::Pane(8), 30.0)],
        );
        let frame = evaluate(
            &layout(vec![pane("animated", None, Kind::Picture(surface()))]),
            Some(&values),
        );
        assert_eq!(frame.quads[0].points[0].x, 20.0);
        assert_eq!(frame.quads[0].points[1].x, 50.0);
    }

    #[test]
    fn animation_can_hide_a_pane() {
        let values = sample("animated", &[(TrackTarget::Visibility, 0.0)]);
        let frame = evaluate(
            &layout(vec![pane("animated", None, Kind::Picture(surface()))]),
            Some(&values),
        );
        assert!(frame.quads.is_empty());
    }

    #[test]
    fn animation_can_override_pane_alpha() {
        let values = sample("animated", &[(TrackTarget::PaneColor(16), 64.0)]);
        let frame = evaluate(
            &layout(vec![pane("animated", None, Kind::Picture(surface()))]),
            Some(&values),
        );
        assert_eq!(frame.quads[0].alpha, 64);
    }

    #[test]
    fn multiple_animated_corner_channels_are_preserved() {
        let values = sample(
            "animated",
            &[
                (TrackTarget::PaneColor(0), 32.0),
                (TrackTarget::PaneColor(1), 64.0),
            ],
        );
        let frame = evaluate(
            &layout(vec![pane("animated", None, Kind::Picture(surface()))]),
            Some(&values),
        );
        assert_eq!(&frame.quads[0].colors[0][..2], &[32, 64]);
    }

    #[test]
    fn picture_surface_emits_color_and_material() {
        let frame = evaluate(
            &layout(vec![pane("picture", None, Kind::Picture(surface()))]),
            None,
        );
        assert_eq!(frame.quads[0].material, Some(2));
        assert_eq!(frame.quads[0].colors[0], [255; 4]);
    }

    #[test]
    fn window_emits_content_and_each_frame() {
        let window = game_files::brlyt::Window {
            inflation: [0.0; 4],
            content: surface(),
            frames: vec![
                game_files::brlyt::WindowFrame {
                    material: 3,
                    texture_flip: 0,
                },
                game_files::brlyt::WindowFrame {
                    material: 4,
                    texture_flip: 0,
                },
            ],
        };
        let frame = evaluate(
            &layout(vec![pane("window", None, Kind::Window(window))]),
            None,
        );
        assert_eq!(
            frame
                .quads
                .iter()
                .map(|quad| quad.material)
                .collect::<Vec<_>>(),
            vec![Some(2), Some(3), Some(4)]
        );
    }

    #[test]
    fn text_pane_emits_utf16_text_font_and_alignment() {
        let text = game_files::brlyt::Text {
            capacity: 8,
            text: "READY".encode_utf16().collect(),
            material: 0,
            font: 2,
            position: 4,
            alignment: 2,
            colors: [[255, 255, 255, 255]; 2],
            font_size: [24.0, 18.0],
            char_space: 0.0,
            line_space: 0.0,
        };
        let frame = evaluate(&layout(vec![pane("label", None, Kind::Text(text))]), None);
        assert_eq!(frame.texts[0].text, "READY");
        assert_eq!(frame.texts[0].font, 2);
        assert_eq!(frame.texts[0].alignment, 2);
    }

    #[test]
    fn ui_frame_hash_is_stable_and_sensitive_to_changes() {
        let a = evaluate(
            &layout(vec![pane("one", None, Kind::Picture(surface()))]),
            None,
        );
        let b = evaluate(
            &layout(vec![pane("one", None, Kind::Picture(surface()))]),
            None,
        );
        let c = evaluate(
            &layout(vec![pane("two", None, Kind::Picture(surface()))]),
            None,
        );
        assert_eq!(a.stable_hash(), b.stable_hash());
        assert_ne!(a.stable_hash(), c.stable_hash());
    }
}
