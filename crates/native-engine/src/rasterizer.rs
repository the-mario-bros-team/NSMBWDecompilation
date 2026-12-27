//! Deterministic, asset-free software rendering of the native draw commands.

mod font;
mod png;

use crate::EngineFrame;
use native_runtime::{render_list::Marker, EffectCue, Quad, RenderFrame, Spotlight, Sprite, Vec3};
use native_ui::{
    layout_tree::{Point, Rect, UiQuad, UiText},
    screens::Screen,
};
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    R640x360,
    R854x480,
    R1280x720,
    R1920x1080,
}

impl Resolution {
    pub const fn dimensions(self) -> (u32, u32) {
        match self {
            Self::R640x360 => (640, 360),
            Self::R854x480 => (854, 480),
            Self::R1280x720 => (1280, 720),
            Self::R1920x1080 => (1920, 1080),
        }
    }
}

/// Reserved material IDs for the procedural tile and placement markers.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileVisual {
    Solid = 0x2_0000,
    SlopeRight,
    SlopeLeft,
    CeilingRight,
    CeilingLeft,
    Breakable,
    Question,
    Coin,
    Hazard,
    Scenery,
    Foreground,
    Conduit,
    Ice,
    Water,
}

#[derive(Clone, Debug)]
pub struct Framebuffer {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    logical: Option<Box<Self>>,
    seed: u64,
    sprite_order: Vec<usize>,
    lights: Vec<(Point, f32)>,
}

impl PartialEq for Framebuffer {
    fn eq(&self, other: &Self) -> bool {
        self.dimensions() == other.dimensions() && self.rgba == other.rgba
    }
}

impl Eq for Framebuffer {}

type Color = [u8; 4];

impl Framebuffer {
    pub fn new(resolution: Resolution) -> Self {
        let (width, height) = resolution.dimensions();
        Self {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
            logical: (width >= 1280).then(|| Box::new(Self::new(Resolution::R640x360))),
            seed: 0,
            sprite_order: Vec::new(),
            lights: Vec::new(),
        }
    }

    /// Select the deterministic procedural background and particle variation.
    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
        if let Some(logical) = &mut self.logical {
            logical.set_seed(seed);
        }
    }

    /// Retained sprite and spotlight capacity. Repeated renders within these
    /// capacities use the same pixel buffer and perform no heap allocation.
    pub fn scene_capacity(&self) -> (usize, usize) {
        self.logical.as_ref().map_or_else(
            || (self.sprite_order.capacity(), self.lights.capacity()),
            |frame| frame.scene_capacity(),
        )
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    pub fn pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let offset = ((self.width * y + x) * 4) as usize;
        self.rgba[offset..offset + 4].try_into().ok()
    }

    /// FNV-1a over tightly packed RGBA bytes, top row first.
    pub fn pixel_digest(&self) -> u64 {
        self.rgba.iter().fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        })
    }

    pub fn write_png(&self, output: impl Write) -> io::Result<()> {
        png::write(output, self.width, self.height, &self.rgba)
    }

    pub fn write_ppm(&self, mut output: impl Write) -> io::Result<()> {
        write!(output, "P6\n{} {}\n255\n", self.width, self.height)?;
        let mut row = Vec::with_capacity(self.width as usize * 3);
        for source in self.rgba.chunks_exact(self.width as usize * 4) {
            row.clear();
            for pixel in source.as_chunks::<4>().0 {
                row.extend_from_slice(&pixel[..3]);
            }
            output.write_all(&row)?;
        }
        Ok(())
    }

    pub fn render(&mut self, frame: &EngineFrame) {
        if let Some(logical) = &mut self.logical {
            logical.render(frame);
            let factor = (self.width / logical.width) as usize;
            let row_bytes = self.width as usize * 4;
            for (source, rows) in logical
                .rgba
                .chunks_exact(logical.width as usize * 4)
                .zip(self.rgba.chunks_exact_mut(row_bytes * factor))
            {
                let (row, repeats) = rows.split_at_mut(row_bytes);
                for (pixel, dest) in source
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(row.chunks_exact_mut(factor * 4))
                {
                    for out in dest.as_chunks_mut::<4>().0 {
                        *out = *pixel;
                    }
                }
                for repeat in repeats.chunks_exact_mut(row_bytes) {
                    repeat.copy_from_slice(row);
                }
            }
            return;
        }
        self.background(frame.screen, frame.world.is_some());
        if let Some(world) = &frame.world {
            self.parallax(world.camera.x, frame.scenery);
            self.world(world, &frame.spotlights);
        }
        let ui = Scale {
            x: self.width as f32 / 640.0,
            y: self.height as f32 / 480.0,
        };
        for quad in &frame.ui.quads {
            self.ui_quad(ui, quad);
        }
        for text in &frame.ui.texts {
            self.ui_text(ui, text);
        }
    }

    fn background(&mut self, screen: Screen, world: bool) {
        let (top, bottom) = if world {
            ([27, 76, 109], [144, 203, 204])
        } else if screen == Screen::WorldMap {
            ([23, 50, 45], [62, 120, 96])
        } else {
            ([18, 23, 42], [60, 77, 113])
        };
        for (y, row) in self
            .rgba
            .chunks_exact_mut(self.width as usize * 4)
            .enumerate()
        {
            let color = std::array::from_fn::<_, 3, _>(|i| {
                let delta = bottom[i] - top[i];
                (top[i] + delta * y as u32 / self.height) as u8
            });
            for pixel in row.as_chunks_mut::<4>().0 {
                pixel.copy_from_slice(&[color[0], color[1], color[2], 255]);
            }
        }
    }

    fn parallax(&mut self, camera_x: f32, scenery: Option<native_runtime::stage::ZoneScenery>) {
        for (layer, (rate, period, baseline, height, mut color)) in [
            (0.23, 212_i32, 0.57, 0.13, [113_u8, 171, 173, 255]),
            (0.51, 144_i32, 0.76, 0.11, [67, 134, 131, 255]),
        ]
        .into_iter()
        .enumerate()
        {
            let detail = scenery
                .and_then(|scenery| scenery.layers[layer])
                .unwrap_or(0);
            if let Some(zone) = scenery {
                for (channel, value) in color[..3].iter_mut().enumerate() {
                    let tone = ((u32::from(zone.color).rotate_left(channel as u32 * 2)
                        ^ (u32::from(detail) * 19))
                        % 45) as u8;
                    *value = value.saturating_add(tone).saturating_sub(22);
                }
            }
            let phase = ((camera_x * rate) as i32).rem_euclid(period);
            let seeded = ((self
                .seed
                .rotate_left(period as u32)
                .wrapping_add(u64::from(detail)))
                % period as u64) as i32;
            let h = self.height as f32;
            for x in (0..self.width).step_by(8) {
                let logical = (640 * x / self.width) as i32;
                let part = (logical + phase + seeded).rem_euclid(period);
                let ridge = 2.0 * part.min(period - part) as f32 / period as f32;
                let y = h * (baseline - height * ridge);
                self.rect(
                    Rect {
                        x: x as f32,
                        y,
                        width: 8.0,
                        height: h - y,
                    },
                    color,
                );
            }
        }
    }

    fn world(&mut self, frame: &RenderFrame, lights: &[Spotlight]) {
        if !frame.viewport.width.is_finite()
            || frame.viewport.width <= 0.0
            || !frame.viewport.height.is_finite()
            || frame.viewport.height <= 0.0
        {
            return;
        }
        let scale = Scale {
            x: self.width as f32 / frame.viewport.width,
            y: self.height as f32 / frame.viewport.height,
        };
        let project = |p: Vec3| Point {
            x: ((p.x - frame.camera.x) + frame.viewport.width * 0.5 + frame.viewport.x) * scale.x,
            y: (-(p.y - frame.camera.y) + frame.viewport.height * 0.5 + frame.viewport.y) * scale.y,
        };
        for tile in frame
            .tiles
            .iter()
            .filter(|q| q.material != TileVisual::Foreground as u32)
        {
            self.tile(project, tile, frame.tick);
        }
        self.sprite_order.clear();
        self.sprite_order.extend(0..frame.sprites.len());
        self.sprite_order.sort_unstable_by_key(|&index| {
            let sprite = &frame.sprites[index];
            (sprite.layer, sprite.actor, index)
        });
        for order in 0..self.sprite_order.len() {
            self.sprite(
                project,
                scale,
                &frame.sprites[self.sprite_order[order]],
                frame.tick,
            );
        }
        for tile in frame
            .tiles
            .iter()
            .filter(|q| q.material == TileVisual::Foreground as u32)
        {
            self.tile(project, tile, frame.tick);
        }
        let center = self
            .sprite_order
            .iter()
            .map(|&index| &frame.sprites[index])
            .find(|sprite| {
                sprite.resource == Marker::Player as u32 || avatar(sprite.resource).is_some()
            })
            .map_or_else(|| project(frame.camera), |sprite| project(sprite.position));
        for effect in &frame.effects {
            self.effect(center, frame.tick, *effect);
        }
        self.light(project, scale, lights);
    }

    fn tile(&mut self, project: impl Fn(Vec3) -> Point, tile: &Quad, tick: u64) {
        let left = project(tile.position);
        let right = project(Vec3 {
            x: tile.position.x + tile.size.x,
            y: tile.position.y + tile.size.y,
            z: tile.position.z,
        });
        let rect = Rect {
            x: left.x,
            y: right.y,
            width: right.x - left.x,
            height: left.y - right.y,
        };
        let slope = match tile.material {
            n if n == TileVisual::SlopeRight as u32 => Some([1, 2, 3]),
            n if n == TileVisual::SlopeLeft as u32 => Some([0, 2, 3]),
            n if n == TileVisual::CeilingRight as u32 => Some([0, 1, 2]),
            n if n == TileVisual::CeilingLeft as u32 => Some([0, 1, 3]),
            _ => None,
        };
        if let Some(corners) = slope {
            let points = corners.map(|i| rect_points(rect)[i]);
            let colors = corners.map(|corner| {
                if corner < 2 {
                    [113, 186, 131, 255]
                } else {
                    [56, 113, 88, 255]
                }
            });
            self.polygon(&points, &colors, 255, None);
            return;
        }
        let (fill, mut accent) = match tile.material {
            n if n == TileVisual::Breakable as u32 => ([155, 81, 55, 255], [211, 129, 82, 255]),
            n if n == TileVisual::Question as u32 => ([202, 142, 47, 255], [255, 218, 125, 255]),
            n if n == TileVisual::Coin as u32 => ([242, 187, 56, 255], [255, 231, 148, 255]),
            n if n == TileVisual::Hazard as u32 => ([154, 48, 68, 255], [227, 96, 89, 255]),
            n if n == TileVisual::Scenery as u32 => ([76, 128, 132, 255], [99, 159, 155, 255]),
            n if n == TileVisual::Foreground as u32 => ([34, 83, 69, 202], [54, 114, 86, 202]),
            n if n == TileVisual::Conduit as u32 => ([109, 92, 126, 255], [151, 131, 168, 255]),
            n if n == TileVisual::Ice as u32 => ([122, 186, 211, 255], [186, 235, 245, 255]),
            n if n == TileVisual::Water as u32 => ([56, 147, 193, 174], [115, 200, 221, 190]),
            _ => ([60, 109, 83, 255], [96, 158, 114, 255]),
        };
        let rect = if tile.material == TileVisual::Coin as u32 {
            let phase = ((tick / 4 + u64::from(tile.position.x.to_bits() >> 20)) % 8) as usize;
            let span = [0.50, 0.42, 0.32, 0.20, 0.14, 0.20, 0.32, 0.42][phase];
            Rect {
                x: rect.x + rect.width * (1.0 - span) * 0.5,
                y: rect.y + rect.height * 0.2,
                width: rect.width * span,
                height: rect.height * 0.6,
            }
        } else {
            rect
        };
        self.rect(rect, fill);
        let mut top = rect.y;
        if tile.material == TileVisual::Water as u32 {
            let phase = ((tick / 3) % 12) as f32;
            top += rect.height * (phase * 0.04 + 0.1);
        } else if tile.material == TileVisual::Question as u32 && (tick / 8).is_multiple_of(4) {
            accent = [255, 240, 175, 255];
        }
        self.rect(
            Rect {
                y: top,
                height: (rect.height * 0.15).min(3.0),
                ..rect
            },
            accent,
        );
    }

    fn sprite(
        &mut self,
        project: impl Fn(Vec3) -> Point,
        scale: Scale,
        sprite: &Sprite,
        tick: u64,
    ) {
        let mut center = project(sprite.position);
        if sprite.resource == Marker::Bubble as u32 || sprite.resource == Marker::Item as u32 {
            let phase = ((tick / 4).wrapping_add(sprite.actor.0) % 8) as usize;
            center.y += [0.0, -0.5, -1.0, -1.5, -2.0, -1.5, -1.0, -0.5][phase] * scale.y;
        }
        let (width, height, color) = match sprite.resource {
            n if n == Marker::Player as u32 || avatar(n).is_some() => {
                let colors = [
                    [238, 103, 106, 255],
                    [104, 209, 167, 255],
                    [248, 202, 93, 255],
                    [139, 180, 249, 255],
                ];
                (
                    14.0,
                    24.0,
                    colors[avatar(n).unwrap_or(((u64::MAX - sprite.actor.0) % 4) as usize)],
                )
            }
            crate::ghost::GHOST_RESOURCE => (20.0, 30.0, [149, 224, 255, 140]),
            n if n == Marker::Enemy as u32 => (20.0, 13.0, [202, 125, 95, 255]),
            n if n == Marker::Object as u32 => (14.0, 14.0, [124, 159, 193, 255]),
            n if n == Marker::Item as u32 => (11.0, 11.0, [248, 199, 66, 255]),
            n if n == Marker::Companion as u32 => (19.0, 23.0, [124, 219, 137, 255]),
            n if n == Marker::Boss as u32 => (35.0, 33.0, [186, 95, 169, 255]),
            n if n == Marker::Particle as u32 => (7.0, 7.0, [255, 220, 140, 224]),
            n if n == Marker::Bubble as u32 => (22.0, 22.0, [114, 215, 252, 192]),
            n if n == Marker::Checkpoint as u32 => (11.0, 26.0, [181, 186, 196, 255]),
            n if n == Marker::CheckpointActive as u32 => (11.0, 26.0, [255, 182, 66, 255]),
            n if n == Marker::Glider as u32 => (23.0, 15.0, [230, 159, 86, 255]),
            n if n == Marker::Assist as u32 => (16.0, 16.0, [114, 222, 131, 255]),
            id => (16.0, 16.0, [110 + (id % 80) as u8, 128, 205, 255]),
        };
        let (w, h) = (width * scale.x, height * scale.y);
        let points = [
            Point {
                x: center.x,
                y: center.y - h * 0.5,
            },
            Point {
                x: center.x + w * 0.5,
                y: center.y - h * 0.23,
            },
            Point {
                x: center.x - w * 0.5,
                y: center.y + h * 0.42,
            },
            Point {
                x: center.x + w * 0.5,
                y: center.y + h * 0.42,
            },
        ];
        self.polygon(&points, &[color; 4], 255, None);
        self.rect(
            Rect {
                x: center.x - w * 0.15,
                y: center.y - h * 0.15,
                width: w * 0.3,
                height: h * 0.15,
            },
            [252, 245, 233, color[3]],
        );
    }

    fn effect(&mut self, center: Point, tick: u64, cue: EffectCue) {
        let (color, rays, size, height) = match cue {
            EffectCue::Dust => ([208, 206, 193, 185], 4, 4.0, 0.3),
            EffectCue::BlockBump => ([255, 154, 85, 215], 4, 4.0, 0.8),
            EffectCue::PowerUp => ([152, 237, 194, 220], 6, 3.0, 1.0),
            EffectCue::Goal => ([255, 217, 114, 240], 8, 4.0, 1.5),
            EffectCue::BrickShatter => ([216, 111, 77, 232], 8, 4.0, 0.85),
            EffectCue::CoinSparkle => ([255, 237, 148, 235], 6, 2.5, 1.5),
            EffectCue::StompPuff => ([219, 229, 216, 180], 6, 4.0, 0.28),
            EffectCue::IceShatter => ([174, 236, 254, 235], 8, 3.0, 1.1),
        };
        let directions = [
            (1.0, 0.0),
            (0.7, -0.7),
            (0.0, -1.0),
            (-0.7, -0.7),
            (-1.0, 0.0),
            (-0.7, 0.7),
            (0.0, 1.0),
            (0.7, 0.7),
        ];
        let phase = (self.seed.wrapping_add(tick / 2) % 8) as usize;
        let radius = 11.0 + (tick % 8) as f32;
        for ray in 0..rays {
            let (x, y) = directions[(phase + ray) % directions.len()];
            self.rect(
                Rect {
                    x: center.x + x * radius,
                    y: center.y + y * radius * height,
                    width: size,
                    height: size,
                },
                color,
            );
        }
    }

    fn light(&mut self, project: impl Fn(Vec3) -> Point, scale: Scale, lights: &[Spotlight]) {
        self.lights.clear();
        self.lights.extend(
            lights
                .iter()
                .filter(|light| light.radius.is_finite() && light.radius > 0.0)
                .map(|light| (project(light.center), light.radius)),
        );
        if self.lights.is_empty() {
            return;
        }
        for (i, pixel) in self.rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = (i % self.width as usize) as f32 + 0.5;
            let y = (i / self.width as usize) as f32 + 0.5;
            let lit = self.lights.iter().any(|(center, radius)| {
                let dx = (x - center.x) / scale.x;
                let dy = (y - center.y) / scale.y;
                dx * dx + dy * dy <= radius * radius
            });
            if !lit {
                for channel in &mut pixel[..3] {
                    *channel /= 4;
                }
            }
        }
    }

    fn ui_quad(&mut self, scale: Scale, quad: &UiQuad) {
        self.polygon(
            &quad.points.map(|p| scale.point(p)),
            &quad.colors,
            quad.alpha,
            quad.clip.map(|r| scale.rect(r)),
        );
    }

    fn ui_text(&mut self, scale: Scale, text: &UiText) {
        let bounds = scale.rect(text.bounds);
        let clip = match text.clip {
            Some(clip) => match bounds.intersection(scale.rect(clip)) {
                Some(clip) => clip,
                None => return,
            },
            None => bounds,
        };
        let glyphs = text.text.chars().count();
        if glyphs == 0 {
            return;
        }
        let available = bounds.width.min(self.width as f32 - bounds.x);
        let step_x = (text.font_size[0] * scale.x / 6.0).min(available / (glyphs as f32 * 6.0));
        let step_y = text.font_size[1] * scale.y / 8.0;
        if !step_x.is_finite() || !step_y.is_finite() || step_x <= 0.0 || step_y <= 0.0 {
            return;
        }
        let width = glyphs as f32 * step_x * 6.0;
        let offset = (available - width).max(0.0);
        let mut x = bounds.x
            + match text.alignment % 3 {
                1 => offset * 0.5,
                2 => offset,
                _ => 0.0,
            };
        for ch in text.text.chars() {
            if x >= clip.x + clip.width {
                break;
            }
            for (row, bits) in font::glyph(ch).into_iter().enumerate() {
                let mut color = blend_color(text.colors[0], text.colors[1], row as u32, 6);
                color[3] = mul_alpha(color[3], text.alpha);
                for col in 0..5 {
                    if bits & (1 << (4 - col)) != 0 {
                        let cell = Rect {
                            x: x + col as f32 * step_x,
                            y: bounds.y + row as f32 * step_y,
                            width: step_x,
                            height: step_y,
                        };
                        if let Some(rect) = clip.intersection(cell) {
                            self.rect(rect, color);
                        }
                    }
                }
            }
            x += step_x * 6.0;
        }
    }

    fn rect(&mut self, rect: Rect, color: Color) {
        let Some((x0, y0, x1, y1)) = self.bounds(rect) else {
            return;
        };
        if color[3] == 255 {
            for y in y0..y1 {
                let row = y as usize * self.width as usize;
                let span = &mut self.rgba[(row + x0 as usize) * 4..(row + x1 as usize) * 4];
                for pixel in span.as_chunks_mut::<4>().0 {
                    *pixel = color;
                }
            }
        } else {
            for y in y0..y1 {
                for x in x0..x1 {
                    self.blend(x, y, color);
                }
            }
        }
    }

    fn bounds(&self, rect: Rect) -> Option<(u32, u32, u32, u32)> {
        if ![rect.x, rect.y, rect.width, rect.height]
            .into_iter()
            .all(f32::is_finite)
            || rect.width <= 0.0
            || rect.height <= 0.0
        {
            return None;
        }
        let bound = |n: f32, limit| (n - 0.5).ceil().clamp(0.0, limit as f32) as u32;
        let x0 = bound(rect.x, self.width);
        let x1 = bound(rect.x + rect.width, self.width);
        let y0 = bound(rect.y, self.height);
        let y1 = bound(rect.y + rect.height, self.height);
        (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
    }

    fn polygon(&mut self, points: &[Point], colors: &[Color], opacity: u8, clip: Option<Rect>) {
        if points.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
            return;
        }
        let rect = point_bounds(points);
        let rect = match clip {
            Some(clip) => match rect.intersection(clip) {
                Some(rect) => rect,
                None => return,
            },
            None => rect,
        };
        let Some((x0, y0, x1, y1)) = self.bounds(rect) else {
            return;
        };
        let triangles = [[0, 1, 2], [2, 1, 3]];
        let count = points.len() - 2;
        for y in y0..y1 {
            for x in x0..x1 {
                let p = Point {
                    x: x as f32 + 0.5,
                    y: y as f32 + 0.5,
                };
                for indices in &triangles[..count] {
                    if let Some(weights) = weights(indices.map(|i| points[i]), p) {
                        let mut color = std::array::from_fn(|c| {
                            let sample = (0..3)
                                .map(|i| f64::from(colors[indices[i]][c]) * weights[i])
                                .sum::<f64>();
                            sample.round() as u8
                        });
                        color[3] = mul_alpha(color[3], opacity);
                        self.blend(x, y, color);
                        break;
                    }
                }
            }
        }
    }

    fn blend(&mut self, x: u32, y: u32, color: Color) {
        let offset = ((y * self.width + x) * 4) as usize;
        let pixel = &mut self.rgba[offset..offset + 4];
        let alpha = u32::from(color[3]);
        for i in 0..3 {
            pixel[i] = ((u32::from(color[i]) * alpha + u32::from(pixel[i]) * (255 - alpha) + 127)
                / 255) as u8;
        }
        pixel[3] = 255;
    }
}

#[derive(Clone, Copy)]
struct Scale {
    x: f32,
    y: f32,
}

impl Scale {
    fn point(self, point: Point) -> Point {
        Point {
            x: point.x * self.x,
            y: point.y * self.y,
        }
    }

    fn rect(self, rect: Rect) -> Rect {
        Rect {
            x: rect.x * self.x,
            y: rect.y * self.y,
            width: rect.width * self.x,
            height: rect.height * self.y,
        }
    }
}

fn rect_points(rect: Rect) -> [Point; 4] {
    let (x, y) = (rect.x, rect.y);
    let (right, bottom) = (x + rect.width, y + rect.height);
    [
        Point { x, y },
        Point { x: right, y },
        Point { x, y: bottom },
        Point {
            x: right,
            y: bottom,
        },
    ]
}

fn point_bounds(points: &[Point]) -> Rect {
    let (mut x, mut y, mut right, mut bottom) = (
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    );
    for p in points {
        x = x.min(p.x);
        y = y.min(p.y);
        right = right.max(p.x);
        bottom = bottom.max(p.y);
    }
    Rect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    }
}

fn weights([a, b, c]: [Point; 3], p: Point) -> Option<[f64; 3]> {
    let edge = |a: Point, b: Point, p: Point| {
        (f64::from(b.x) - f64::from(a.x)) * (f64::from(p.y) - f64::from(a.y))
            - (f64::from(b.y) - f64::from(a.y)) * (f64::from(p.x) - f64::from(a.x))
    };
    let area = edge(a, b, c);
    if area == 0.0 {
        return None;
    }
    let weights = [
        edge(b, c, p) / area,
        edge(c, a, p) / area,
        edge(a, b, p) / area,
    ];
    weights
        .iter()
        .all(|weight| *weight >= 0.0)
        .then_some(weights)
}

fn mul_alpha(a: u8, b: u8) -> u8 {
    ((u16::from(a) * u16::from(b) + 127) / 255) as u8
}

fn blend_color(a: Color, b: Color, position: u32, length: u32) -> Color {
    std::array::from_fn(|i| {
        ((u32::from(a[i]) * (length - position) + u32::from(b[i]) * position) / length) as u8
    })
}

fn avatar(resource: u32) -> Option<usize> {
    (crate::AVATAR_RESOURCE..crate::AVATAR_RESOURCE + 4)
        .contains(&resource)
        .then(|| (resource - crate::AVATAR_RESOURCE) as usize)
}
