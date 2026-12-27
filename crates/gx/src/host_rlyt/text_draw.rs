//! Text pane drawing with a caller-supplied font.
//!
//! Measuring, line breaking, alignment, colors and combiner stages follow the
//! library's text box and wide text writer, addresses of the P1 executable:
//!
//! * `TextBox::DrawSelf` 0x802AE430, `GetTextDrawRect` 0x802AF240, the line and
//!   string measure 0x802AE9C0 and 0x802AF4F0, and `SetString` 0x802AEEC0.
//! * `CharWriter::SetFontSize` 0x8022D2F0, `Print` 0x8022D5F0, `PrintGlyph`
//!   0x8022D720, `SetupGX` 0x8022C9C0 and its color mapping 0x8022DAF0.
//! * `TextWriterBase::PrintImpl` 0x802323E0 and `GetLineHeight` 0x802308D0.
//! * `TagProcessorBase::Process` 0x80229860 and `CalcRect` 0x80229990.
//!
//! The library negates the matrix's Y column for text, so its writer already
//! counts Y downwards as this adapter's panes do.
//!
//! Limits: fonts must be UTF-16 with direct-color sheets, and the tags (0x1A)
//! which the game's own tag processor replaces are refused.

use super::{Error, Material, ModulateMaterial, Raster};
use crate::host_layout::CornerQuad;
use crate::texture::{self, TextureBinding};
use crate::{sh, Gpu, NO_TEXTURE};
use std::collections::BTreeMap;
use std::ops::Range;

/// Tab stops are this many font widths apart, as the writer's constructor sets.
const TAB_WIDTH: f32 = 4.0;
const TAB: u16 = 9;
const LINE_FEED: u16 = 10;
/// Starts a tag for the game's own tag processor.
const TAG: u16 = 0x1a;

/// The font values the text writer reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontMetrics {
    pub width: u8,
    pub height: u8,
    pub ascent: u8,
    pub baseline: i8,
    pub line_feed: i8,
    pub cell_height: u8,
}

/// Where a glyph is on its sheet, in texels, and its widths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    pub sheet: u16,
    pub left: u16,
    pub top: u16,
    /// Space before the glyph's ink.
    pub bearing: i8,
    pub width: u8,
    /// How far the pen moves.
    pub advance: i8,
}

/// A decoded UTF-16 font: its GX sheets and the glyph of each character.
pub struct FontData<'a> {
    pub metrics: FontMetrics,
    /// GX texture format of the sheets.
    pub sheet_format: u32,
    pub sheet_size: [u16; 2],
    pub sheets: Vec<&'a [u8]>,
    pub glyphs: BTreeMap<u16, Glyph>,
    /// Stands in for a character the font lacks.
    pub alternate: Option<Glyph>,
}

/// A font whose sheets are uploaded to one GX renderer.
pub struct TextFont {
    metrics: FontMetrics,
    sheet_format: u32,
    sheets: Vec<TextureBinding>,
    glyphs: BTreeMap<u16, Glyph>,
    alternate: Option<Glyph>,
    ids: Range<u32>,
}

impl FontData<'_> {
    /// Uploads the sheets. They appear in the GPU's next [Gpu::take_output].
    /// None if the metrics, a sheet or a glyph cannot be drawn, or no texture
    /// IDs are left. That leaves the GPU untouched.
    pub fn upload(self, gpu: &mut Gpu) -> Option<TextFont> {
        let size = self.sheet_size;
        let [width, height] = size;
        let fits = |glyph: &Glyph| {
            let right = u32::from(glyph.left) + u32::from(glyph.width);
            let bottom = u32::from(glyph.top) + u32::from(self.metrics.cell_height);
            usize::from(glyph.sheet) < self.sheets.len()
                && right <= width.into()
                && bottom <= height.into()
        };
        if self.metrics.width == 0
            || self.metrics.height == 0
            || !(1..=1024).contains(&width)
            || !(1..=1024).contains(&height)
            || !texture::is_direct(self.sheet_format)
            || !self.glyphs.values().chain(&self.alternate).all(fits)
        {
            return None;
        }
        let bytes = texture::level_size(self.sheet_format, width.into(), height.into());
        let sheets = self
            .sheets
            .iter()
            .map(|sheet| sheet.get(..bytes))
            .collect::<Option<Vec<_>>>()?;
        let ids = gpu.textures.reserve_ids(sheets.len())?;
        let sheets = ids
            .clone()
            .zip(sheets)
            .map(|(id, data)| {
                gpu.textures
                    .queue_host_levels(id, size, self.sheet_format, 1, data, (&[], 0))
            })
            .collect();
        Some(TextFont {
            metrics: self.metrics,
            sheet_format: self.sheet_format,
            sheets,
            glyphs: self.glyphs,
            alternate: self.alternate,
            ids,
        })
    }
}

impl TextFont {
    /// Releases the sheets through the same GPU that loaded them, after the
    /// last output that uses them.
    pub fn release(self, gpu: &mut Gpu) {
        gpu.textures.release_host_ids(self.ids);
    }

    #[cfg(test)]
    pub(super) fn without_alternate(mut self) -> Self {
        self.alternate = None;
        self
    }

    fn glyph(&self, code: u16) -> Option<&Glyph> {
        self.glyphs.get(&code).or(self.alternate.as_ref())
    }

    /// One material per sheet. `raster` is that of any resolved material: text
    /// keeps what the caller chose in it and sets its own blending. `registers`
    /// are C0 and C1 of the pane's material, the only part of it text uses.
    pub(super) fn materials(&self, registers: [[i16; 4]; 2], raster: Raster) -> Vec<Material> {
        let [c0, c1] = registers.map(|rgba| rgba.map(|channel| channel.clamp(0, 255) as u32));
        // Always pass the alpha test, blend by source alpha.
        let mut base = ModulateMaterial::undrawn().bind(&[], raster);
        let words = &mut base.shading.0;
        words[sh::GENMODE] |= 1;
        words[sh::TREF] = 1 << 6;
        if c0 == [0; 4] && c1 == [255; 4] {
            // Both lanes texture times vertex color. Intensity sheets give
            // coverage only: their color is the vertex color.
            words[sh::ENV] = if matches!(self.sheet_format, texture::I4 | texture::I8) {
                0x8_fffa
            } else {
                0x8_f8af
            };
            words[sh::ENV + 1] = 0x8_f2f0;
        } else {
            // C0 to C1 by the texture, then times vertex color.
            words[sh::GENMODE] |= 1 << 10;
            words[sh::TREF] |= 7 << 7;
            words[sh::ENV..sh::ENV + 4].copy_from_slice(&[0x8_248f, 0x8_2a70, 0x8_f0af, 0x8_e2f0]);
            for (index, [r, g, b, a]) in [c0, c1].into_iter().enumerate() {
                let at = sh::TEV_COLOR + 2 + index * 2;
                words[at..at + 2].copy_from_slice(&[r | a << 12, b | g << 12]);
            }
        }
        // Clamped and linear both ways, without mip levels.
        words[sh::SAMPLER] = 1 << 4 | texture::gx_min_filter(1).unwrap() << 5;
        debug_assert_eq!(words[sh::TEX], NO_TEXTURE);
        self.sheets
            .iter()
            .map(|&sheet| {
                let mut material = base;
                let words = &mut material.shading.0;
                words[sh::TEX] = sheet.id;
                words[sh::TEX_SIZE] = super::size_word(sheet);
                words[sh::SU_SIZE] = words[sh::TEX_SIZE];
                material
            })
            .collect()
    }
}

/// What a text pane says and how, with everything it needs from the resource.
#[derive(Clone)]
pub(super) struct TextRun {
    pub offset: usize,
    pub font: u16,
    pub material: u16,
    pub units: Vec<u16>,
    pub capacity: u16,
    pub position: u8,
    pub alignment: u8,
    pub colors: [[u8; 4]; 2],
    pub font_size: [f32; 2],
    pub character_spacing: f32,
    pub line_spacing: f32,
}

/// A pane's state at the frame drawn.
pub(super) struct TextPlacement {
    pub base_position: u8,
    pub size: [f32; 2],
    pub colors: [[u8; 4]; 2],
    pub alpha: u8,
    pub depth: f32,
}

/// Left, top, right and bottom.
type Bounds = [f32; 4];

fn merge(bounds: &mut Bounds, other: Bounds) {
    for side in 0..2 {
        bounds[side] = bounds[side].min(other[side]);
        bounds[side + 2] = bounds[side + 2].max(other[side + 2]);
    }
}

/// What a control character does to the line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Default,
    NoCharSpace,
    NextLine,
}

struct Line {
    bounds: Bounds,
    used: usize,
    /// The next character did not fit.
    over: bool,
}

/// Character spacing, scales and cursor of the library's text writer.
struct Writer<'a> {
    font: &'a TextFont,
    scale: [f32; 2],
    cursor: [f32; 2],
    char_space: f32,
    line_space: f32,
    offset: usize,
}

impl Writer<'_> {
    fn glyph(&self, code: u16) -> Result<Glyph, Error> {
        self.font
            .glyph(code)
            .copied()
            .ok_or(Error::UnsupportedFeature {
                offset: self.offset,
                feature: "character the font lacks",
            })
    }

    fn line_height(&self) -> f32 {
        self.line_space + f32::from(self.font.metrics.line_feed) * self.scale[1]
    }

    fn process(&mut self, code: u16, origin: f32) -> Operation {
        match code {
            LINE_FEED => {
                let height = self.line_height();
                self.cursor = [origin, self.cursor[1] + height];
                Operation::NextLine
            }
            TAB => {
                let width = TAB_WIDTH * (self.scale[0] * f32::from(self.font.metrics.width));
                let stops = ((self.cursor[0] - origin) / width) as i32;
                self.cursor[0] = origin + width * stops.wrapping_add(1) as f32;
                Operation::NoCharSpace
            }
            _ => Operation::Default,
        }
    }

    /// The area a control character takes, and its effect on the cursor.
    fn process_bounds(&mut self, code: u16) -> (Bounds, Operation) {
        let [x, y] = self.cursor;
        let operation = self.process(code, 0.0);
        let font_height = self.scale[1] * f32::from(self.font.metrics.height);
        let bottom = match operation {
            Operation::Default => return ([x, 0.0, 0.0, 0.0], operation),
            Operation::NextLine => self.cursor[1] + font_height,
            Operation::NoCharSpace => y + font_height,
        };
        let end = self.cursor[0];
        let bounds = [x.min(end), y.min(bottom), x.max(end), y.max(bottom)];
        (bounds, operation)
    }

    /// Measures up to the first line feed, or to the character that would make
    /// the line wider than `limit`. Counts the terminator when it reaches it.
    fn measure_line(&mut self, units: &[u16], limit: f32) -> Result<Line, Error> {
        let height = self.line_height();
        let mut line = Line {
            bounds: [0.0, height.min(0.0), 0.0, height.max(0.0)],
            used: 0,
            over: false,
        };
        let mut pen = 0.0f32;
        let mut spaced = false;
        for (index, code) in units.iter().copied().chain([0]).enumerate() {
            let before = line.bounds;
            line.used = index + 1;
            let mut operation = Operation::Default;
            if code < 0x20 {
                self.cursor[0] = pen;
                let bounds;
                (bounds, operation) = self.process_bounds(code);
                merge(&mut line.bounds, bounds);
                pen = self.cursor[0];
            } else {
                if spaced {
                    pen += self.char_space;
                }
                spaced = true;
                pen += f32::from(self.glyph(code)?.advance) * self.scale[0];
                line.bounds[0] = line.bounds[0].min(pen);
                line.bounds[2] = line.bounds[2].max(pen);
            }
            if line.bounds[2] - line.bounds[0] > limit {
                line.over = true;
                // The first character stays, however wide.
                if index != 0 {
                    line.bounds = before;
                    line.used = index;
                }
                break;
            }
            match operation {
                Operation::NextLine => break,
                Operation::NoCharSpace => spaced = false,
                Operation::Default => {}
            }
        }
        Ok(line)
    }

    /// Prints one measured line and leaves the cursor at the next one's top if
    /// the line ends in a line feed.
    fn print(
        &mut self,
        units: &[u16],
        mut draw: impl FnMut(&Glyph, [f32; 2]),
    ) -> Result<(), Error> {
        let origin = self.cursor[0];
        let ascent = self.scale[1] * f32::from(self.font.metrics.ascent);
        let baseline = -f32::from(self.font.metrics.baseline) * self.scale[1];
        self.cursor[1] += ascent;
        let mut spaced = false;
        for &code in units {
            if code < 0x20 {
                if self.process(code, origin) != Operation::Default {
                    spaced = false;
                }
                continue;
            }
            if spaced {
                self.cursor[0] += self.char_space;
            }
            spaced = true;
            let glyph = self.glyph(code)?;
            let x = self.cursor[0] + f32::from(glyph.bearing) * self.scale[0];
            draw(&glyph, [x, self.cursor[1] + baseline]);
            self.cursor[0] += f32::from(glyph.advance) * self.scale[0];
        }
        self.cursor[1] -= ascent;
        Ok(())
    }
}

/// 0, 1 and 2 as nothing, half and all of the free space.
fn magnitude(position: u8) -> f32 {
    match position {
        1 => 0.5,
        2 => 1.0,
        _ => 0.0,
    }
}

impl TextRun {
    /// Replaces the string as the library's `SetString` does: up to a zero
    /// unit, and up to what the authored buffer holds. Returns the units kept.
    pub fn set(&mut self, units: &[u16]) -> usize {
        self.units.clear();
        let text = units.iter().copied().take_while(|&unit| unit != 0);
        self.units.extend(text.take(usize::from(self.capacity)));
        self.units.len()
    }

    /// Glyph quads in print order, each with its sheet.
    pub fn quads(
        &self,
        font: &TextFont,
        place: &TextPlacement,
    ) -> Result<Vec<(usize, CornerQuad)>, Error> {
        if self.units.contains(&TAG) {
            return Err(Error::UnsupportedFeature {
                offset: self.offset,
                feature: "text tag",
            });
        }
        let metrics = &font.metrics;
        let scale = [
            self.font_size[0] / f32::from(metrics.width),
            self.font_size[1] / f32::from(metrics.height),
        ];
        let writer = || Writer {
            font,
            scale,
            cursor: [0.0; 2],
            char_space: self.character_spacing,
            line_space: self.line_spacing,
            offset: self.offset,
        };
        let [width, height] = place.size;

        let mut measure = writer();
        let mut bounds = [0.0; 4];
        let mut rest = self.units.as_slice();
        while !rest.is_empty() {
            let line = measure.measure_line(rest, width)?;
            merge(&mut bounds, line.bounds);
            if line.over {
                merge(
                    &mut bounds,
                    measure.measure_line(&[LINE_FEED], width)?.bounds,
                );
            }
            rest = &rest[line.used.min(rest.len())..];
        }
        let text_size = [bounds[2] - bounds[0], bounds[3] - bounds[1]];
        let [origin_x, origin_y] = super::picture_bounds(place.base_position, place.size)[0];
        let left = origin_x + (width - text_size[0]) * magnitude(self.position % 3);
        let top = origin_y + (height - text_size[1]) * magnitude(self.position / 3);
        let text_width = (left + text_size[0]) - left;
        // Lines go by the authored alignment, or else as the whole text does.
        let alignment = match self.alignment & 3 {
            0 => magnitude(self.position % 3),
            authored => magnitude(authored - 1),
        };

        let colors = place.colors.map(|mut color| {
            color[3] = (u16::from(color[3]) * u16::from(place.alpha) / 255) as u8;
            color.map(|channel| f32::from(channel) / 255.0)
        });
        let [upper, lower] = colors;
        let cell_height = u32::from(metrics.cell_height);
        let mut quads = Vec::with_capacity(self.units.len());
        let mut draw = |glyph: &Glyph, [x, y]: [f32; 2]| {
            let sheet = usize::from(glyph.sheet);
            let size = font.sheets[sheet];
            // GX takes these coordinates as 16-bit fractions of 1 << 15.
            let uv =
                |texel: u32, size: u16| ((texel << 15) / u32::from(size)) as u16 as f32 / 32768.0;
            let (texel_x, texel_y) = (u32::from(glyph.left), u32::from(glyph.top));
            let [s0, s1] = [0, u32::from(glyph.width)].map(|at| uv(texel_x + at, size.width));
            let [t0, t1] = [0, cell_height].map(|at| uv(texel_y + at, size.height));
            quads.push((
                sheet,
                CornerQuad {
                    bounds: [
                        [x, y],
                        [
                            x + f32::from(glyph.width) * scale[0],
                            y + cell_height as f32 * scale[1],
                        ],
                    ],
                    uv: [[s0, t0], [s1, t0], [s1, t1], [s0, t1]],
                    more_uv: Vec::new(),
                    color: [upper, upper, lower, lower],
                    depth: place.depth,
                },
            ));
        };
        let mut printer = writer();
        printer.cursor = [left, top];
        let mut rest = self.units.as_slice();
        while !rest.is_empty() {
            let line = writer().measure_line(rest, width)?;
            let line_width = line.bounds[2] - line.bounds[0];
            let (head, tail) = rest.split_at(line.used.min(rest.len()));
            printer.cursor[0] = left + alignment * (text_width - line_width);
            printer.print(head, &mut draw)?;
            if line.over {
                printer.print(&[LINE_FEED], &mut draw)?;
            }
            rest = tail;
        }
        Ok(quads)
    }
}
