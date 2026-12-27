//! 2D screen layouts (`*.brlyt`, `RLYT`) in the archives of `Layout/`: the
//! canvas, texture and font lists, materials, the pane tree and pane groups.
//! Versions 8 and 10, the two the game ships. [`crate::brlan`] reads the
//! animations that go with them.
//!
//! The layout follows this repository's own loading code: `Layout::Build`
//! (`0x8017FAB0`, `src/subsystems/r80140_80180.rs`) and the constructors
//! `pane_ct`, `picture_ct`, `text_box_ct`, `window_ct` and `material_ct`
//! (`src/ui/lyt.rs`). Those are the HOME menu's copy of the library; `usd1`,
//! which it does not read, and the names of small fields follow zeldaret/ss,
//! `include/nw4r/lyt/lyt_{resources,types}.h` (CC0-1.0, no code copied).

use crate::brsar::Bytes;
use crate::Error;

/// The blocks of an `RLYT` or `RLAN` file: each one's tag and all its bytes,
/// header included.
pub(crate) fn blocks<'a>(
    data: &'a [u8],
    magic: &[u8; 4],
) -> Result<Vec<([u8; 4], Bytes<'a>)>, Error> {
    let file = Bytes(data);
    if file.slice(0, 4)? != magic || file.u16(4)? != 0xfeff {
        return Err(Error(format!(
            "not an {} file",
            String::from_utf8_lossy(magic)
        )));
    }
    let version = file.u16(6)?;
    if version != 8 && version != 10 {
        return Err(Error(format!("version {version}")));
    }
    let file = Bytes(file.slice(0, file.at(8)?)?);
    let mut at = usize::from(file.u16(12)?);
    (0..file.u16(14)?)
        .map(|_| {
            let size = file.at(at + 4)?;
            if size < 8 {
                return Err(Error(format!("block of {size} bytes at {at:#x}")));
            }
            let block = Bytes(file.slice(at, size)?);
            at += size;
            Ok((crate::array(block.0, 0), block))
        })
        .collect()
}

/// A name in a field of fixed length: up to its first zero byte.
pub(crate) fn fixed_name(b: Bytes, at: usize, len: usize) -> Result<String, Error> {
    let field = b.slice(at, len)?;
    let end = field.iter().position(|&c| c == 0).unwrap_or(len);
    Ok(String::from_utf8_lossy(&field[..end]).into_owned())
}

pub(crate) fn floats<const N: usize>(b: Bytes, at: usize) -> Result<[f32; N], Error> {
    let bytes = b.slice(at, 4 * N)?;
    Ok(std::array::from_fn(|i| {
        f32::from_bits(crate::be32(bytes, 4 * i))
    }))
}

fn bytes<const N: usize>(b: Bytes, at: usize) -> Result<[u8; N], Error> {
    Ok(crate::array(b.slice(at, N)?, 0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureSrt {
    pub translate: [f32; 2],
    /// Degrees.
    pub rotate: f32,
    pub scale: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureMap {
    /// Index into [`Layout::textures`].
    pub texture: u16,
    /// GX wrap modes: 0 clamp, 1 repeat, 2 mirror.
    pub wrap_s: u8,
    pub wrap_t: u8,
}

/// How one texture coordinate is made, in GX numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TexCoordGen {
    pub kind: u8,
    pub source: u8,
    /// `30 + 3 * n` for texture matrix `n`, 60 for none.
    pub matrix: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndirectStage {
    pub tex_coord: u8,
    pub texture_map: u8,
    pub scale_s: u8,
    pub scale_t: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlphaCompare {
    /// The two GX comparisons, each with its reference value.
    pub compare: [u8; 2],
    pub reference: [u8; 2],
    /// GX alpha operation joining them.
    pub operation: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlendMode {
    pub kind: u8,
    pub source: u8,
    pub destination: u8,
    pub logic: u8,
}

/// The optional parts are `None` where the file leaves the library's default.
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: String,
    /// TEV registers C0 to C2.
    pub colors: [[i16; 4]; 3],
    pub konst_colors: [[u8; 4]; 4],
    pub texture_maps: Vec<TextureMap>,
    pub texture_srts: Vec<TextureSrt>,
    pub tex_coord_gens: Vec<TexCoordGen>,
    /// Where colour and alpha come from: 0 [`Self::material_color`], 1 the vertices.
    pub channel_source: Option<[u8; 2]>,
    pub material_color: Option<[u8; 4]>,
    /// Four swap tables, two bits per channel, red lowest.
    pub swap_tables: Option<[u8; 4]>,
    pub indirect_srts: Vec<TextureSrt>,
    pub indirect_stages: Vec<IndirectStage>,
    /// The TEV stages, still packed.
    pub tev_stages: Vec<[u8; 16]>,
    pub alpha_compare: Option<AlphaCompare>,
    pub blend: Option<BlendMode>,
}

/// What a picture or the middle of a window shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    /// RGBA: left top, right top, left bottom, right bottom.
    pub corner_colors: [[u8; 4]; 4],
    /// Index into [`Layout::materials`].
    pub material: u16,
    /// Per texture coordinate set, the corners in the same order.
    pub tex_coords: Vec<[[f32; 2]; 4]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    /// Size of the text buffer in UTF-16 units, the end mark included.
    pub capacity: u16,
    /// UTF-16 units, without the end mark; may hold the game's text tags.
    pub text: Vec<u16>,
    pub material: u16,
    /// Index into [`Layout::fonts`].
    pub font: u16,
    /// Where the text block sits in the pane, counted like [`Pane::origin`].
    pub position: u8,
    /// Line alignment: 0 as `position`, 1 left, 2 centre, 3 right.
    pub alignment: u8,
    /// Top and bottom, RGBA.
    pub colors: [[u8; 4]; 2],
    pub font_size: [f32; 2],
    pub char_space: f32,
    pub line_space: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowFrame {
    pub material: u16,
    pub texture_flip: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    /// How far the content reaches over the frame: left, right, top, bottom.
    pub inflation: [f32; 4],
    pub content: Surface,
    /// One frame for all corners, or four.
    pub frames: Vec<WindowFrame>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// `pan1`: only moves its children.
    Null,
    /// `bnd1`: an area, not drawn.
    Bounding,
    Picture(Surface),
    Text(Text),
    Window(Window),
}

#[derive(Clone, Debug, PartialEq)]
pub enum UserValue {
    String(String),
    Ints(Vec<i32>),
    Floats(Vec<f32>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pane {
    pub name: String,
    /// Index of the parent in [`Layout::panes`]; always a smaller one.
    pub parent: Option<usize>,
    /// Bit 0 visible, bit 1 passes its alpha on, bit 2 adjusts for wide screens.
    pub flags: u8,
    /// Which point of the pane its position means: `column + 3 * row`, from
    /// the left top.
    pub origin: u8,
    pub alpha: u8,
    pub translate: [f32; 3],
    /// Degrees.
    pub rotate: [f32; 3],
    pub scale: [f32; 2],
    pub size: [f32; 2],
    pub kind: Kind,
    /// Named values for the game's own code (`usd1`).
    pub user_data: Vec<(String, UserValue)>,
}

impl Pane {
    pub fn visible(&self) -> bool {
        self.flags & 1 != 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    /// Index of the enclosing group in [`Layout::groups`].
    pub parent: Option<usize>,
    pub panes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// The canvas origin is its centre, not its left top corner.
    pub centered: bool,
    pub size: [f32; 2],
    /// File names in the archive's `timg` folder.
    pub textures: Vec<String>,
    pub fonts: Vec<String>,
    pub materials: Vec<Material>,
    /// In file order, which is drawing order: parents before children.
    pub panes: Vec<Pane>,
    pub groups: Vec<Group>,
}

/// `txl1` and `fnl1`: offsets count from the first entry.
fn names(b: Bytes) -> Result<Vec<String>, Error> {
    (0..usize::from(b.u16(8)?))
        .map(|i| b.string(12 + b.at(12 + 8 * i)?))
        .collect()
}

/// Reads arrays that follow one another.
struct Cursor<'a> {
    b: Bytes<'a>,
    at: usize,
}

impl Cursor<'_> {
    fn next<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let record = bytes(self.b, self.at)?;
        self.at += N;
        Ok(record)
    }
    fn optional(&mut self, present: bool) -> Result<Option<[u8; 4]>, Error> {
        present.then(|| self.next()).transpose()
    }
    fn srts(&mut self, count: u32) -> Result<Vec<TextureSrt>, Error> {
        (0..count)
            .map(|_| {
                let [x, y, rotate, sx, sy] = floats(self.b, self.at)?;
                self.at += 20;
                Ok(TextureSrt {
                    translate: [x, y],
                    rotate,
                    scale: [sx, sy],
                })
            })
            .collect()
    }
}

fn material(b: Bytes, at: usize) -> Result<Material, Error> {
    let counts = b.u32(at + 0x3c)?;
    let bits = |shift: u32, width: u32| (counts >> shift) & ((1 << width) - 1);
    let colors: [u8; 24] = bytes(b, at + 0x14)?;
    let konst: [u8; 16] = bytes(b, at + 0x2c)?;
    let mut c = Cursor { b, at: at + 0x40 };
    // A struct literal evaluates its fields in the order written, which here
    // is the order of the arrays in the file.
    Ok(Material {
        name: fixed_name(b, at, 0x14)?,
        colors: std::array::from_fn(|i| {
            std::array::from_fn(|j| crate::be16(&colors, 8 * i + 2 * j) as i16)
        }),
        konst_colors: std::array::from_fn(|i| crate::array(&konst, 4 * i)),
        texture_maps: (0..bits(0, 4))
            .map(|_| {
                c.next().map(|[a, b, wrap_s, wrap_t]| TextureMap {
                    texture: u16::from_be_bytes([a, b]),
                    wrap_s,
                    wrap_t,
                })
            })
            .collect::<Result<_, _>>()?,
        texture_srts: c.srts(bits(4, 4))?,
        tex_coord_gens: (0..bits(8, 4))
            .map(|_| {
                c.next().map(|[kind, source, matrix, _]| TexCoordGen {
                    kind,
                    source,
                    matrix,
                })
            })
            .collect::<Result<_, _>>()?,
        channel_source: c
            .optional(bits(25, 1) != 0)?
            .map(|[color, alpha, ..]| [color, alpha]),
        material_color: c.optional(bits(27, 1) != 0)?,
        swap_tables: c.optional(bits(12, 1) != 0)?,
        indirect_srts: c.srts(bits(13, 2))?,
        indirect_stages: (0..bits(15, 3))
            .map(|_| {
                c.next()
                    .map(|[tex_coord, texture_map, scale_s, scale_t]| IndirectStage {
                        tex_coord,
                        texture_map,
                        scale_s,
                        scale_t,
                    })
            })
            .collect::<Result<_, _>>()?,
        tev_stages: (0..bits(18, 5))
            .map(|_| c.next())
            .collect::<Result<_, _>>()?,
        alpha_compare: c
            .optional(bits(23, 1) != 0)?
            .map(|[compare, operation, a, b]| AlphaCompare {
                compare: [compare & 7, compare >> 4 & 7],
                reference: [a, b],
                operation,
            }),
        blend: c
            .optional(bits(24, 1) != 0)?
            .map(|[kind, source, destination, logic]| BlendMode {
                kind,
                source,
                destination,
                logic,
            }),
    })
}

fn surface(b: Bytes, at: usize) -> Result<Surface, Error> {
    let colors: [u8; 16] = bytes(b, at)?;
    let tex_coords = (0..usize::from(b.u8(at + 0x12)?))
        .map(|i| {
            let v: [f32; 8] = floats(b, at + 0x14 + 32 * i)?;
            Ok(std::array::from_fn(|corner| {
                [v[2 * corner], v[2 * corner + 1]]
            }))
        })
        .collect::<Result<_, Error>>()?;
    Ok(Surface {
        corner_colors: std::array::from_fn(|i| crate::array(&colors, 4 * i)),
        material: b.u16(at + 0x10)?,
        tex_coords,
    })
}

fn text(b: Bytes) -> Result<Text, Error> {
    let (capacity, stored) = (b.u16(0x4c)?, usize::from(b.u16(0x4e)?));
    let mut text: Vec<u16> = b
        .slice(b.at(0x58)?, stored)?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect();
    // The game copies one unit less than is stored and ends the text itself.
    text.pop();
    Ok(Text {
        capacity: capacity / 2,
        text,
        material: b.u16(0x50)?,
        font: b.u16(0x52)?,
        position: b.u8(0x54)?,
        alignment: b.u8(0x55)?,
        colors: [bytes(b, 0x5c)?, bytes(b, 0x60)?],
        font_size: floats(b, 0x64)?,
        char_space: b.f32(0x6c)?,
        line_space: b.f32(0x70)?,
    })
}

fn window(b: Bytes) -> Result<Window, Error> {
    let table = b.at(0x64)?;
    let frames = (0..usize::from(b.u8(0x5c)?))
        .map(|i| {
            let at = b.at(table + 4 * i)?;
            Ok(WindowFrame {
                material: b.u16(at)?,
                texture_flip: b.u8(at + 2)?,
            })
        })
        .collect::<Result<_, Error>>()?;
    Ok(Window {
        inflation: floats(b, 0x4c)?,
        content: surface(b, b.at(0x60)?)?,
        frames,
    })
}

fn pane(b: Bytes, parent: Option<usize>, kind: Kind) -> Result<Pane, Error> {
    Ok(Pane {
        name: fixed_name(b, 0x0c, 0x10)?,
        parent,
        flags: b.u8(8)?,
        origin: b.u8(9)?,
        alpha: b.u8(10)?,
        translate: floats(b, 0x24)?,
        rotate: floats(b, 0x30)?,
        scale: floats(b, 0x3c)?,
        size: floats(b, 0x44)?,
        kind,
        user_data: Vec::new(),
    })
}

/// `usd1`: each entry's offsets count from the entry itself.
fn user_data(b: Bytes) -> Result<Vec<(String, UserValue)>, Error> {
    (0..usize::from(b.u16(8)?))
        .map(|i| {
            let at = 12 + 12 * i;
            let (name, data) = (b.at(at)?, at + b.at(at + 4)?);
            let count = usize::from(b.u16(at + 8)?);
            let words = || -> Result<Vec<u32>, Error> {
                Ok(b.slice(data, 4 * count)?
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|w| crate::be32(w, 0))
                    .collect())
            };
            let value = match b.u8(at + 10)? {
                0 => UserValue::String(b.string(data)?),
                1 => UserValue::Ints(words()?.into_iter().map(|w| w as i32).collect()),
                2 => UserValue::Floats(words()?.into_iter().map(f32::from_bits).collect()),
                kind => return Err(Error(format!("user data of kind {kind}"))),
            };
            let name = if name == 0 {
                String::new()
            } else {
                b.string(at + name)?
            };
            Ok((name, value))
        })
        .collect()
}

pub fn parse(data: &[u8]) -> Result<Layout, Error> {
    let mut canvas = None;
    let mut layout = Layout {
        centered: false,
        size: [0.0; 2],
        textures: Vec::new(),
        fonts: Vec::new(),
        materials: Vec::new(),
        panes: Vec::new(),
        groups: Vec::new(),
    };
    let unbalanced = || Error("unbalanced pane or group nesting".into());
    let (mut pane_parents, mut group_parents) = (Vec::new(), Vec::new());
    for (tag, b) in blocks(data, b"RLYT")? {
        let parent = pane_parents.last().copied();
        let mut add = |kind| pane(b, parent, kind).map(|pane| layout.panes.push(pane));
        match &tag {
            b"lyt1" => canvas = Some((b.u8(8)? != 0, floats(b, 12)?)),
            b"txl1" => layout.textures = names(b)?,
            b"fnl1" => layout.fonts = names(b)?,
            b"mat1" => {
                layout.materials = (0..usize::from(b.u16(8)?))
                    .map(|i| material(b, b.at(12 + 4 * i)?))
                    .collect::<Result<_, _>>()?;
            }
            b"pan1" => add(Kind::Null)?,
            b"bnd1" => add(Kind::Bounding)?,
            b"pic1" => add(Kind::Picture(surface(b, 0x4c)?))?,
            b"txt1" => add(Kind::Text(text(b)?))?,
            b"wnd1" => add(Kind::Window(window(b)?))?,
            b"usd1" => layout.panes.last_mut().ok_or_else(unbalanced)?.user_data = user_data(b)?,
            b"pas1" => pane_parents.push(layout.panes.len().checked_sub(1).ok_or_else(unbalanced)?),
            b"pae1" => drop(pane_parents.pop().ok_or_else(unbalanced)?),
            b"grp1" => layout.groups.push(Group {
                name: fixed_name(b, 8, 0x10)?,
                parent: group_parents.last().copied(),
                panes: (0..usize::from(b.u16(0x18)?))
                    .map(|i| fixed_name(b, 0x1c + 16 * i, 16))
                    .collect::<Result<_, _>>()?,
            }),
            b"grs1" => {
                group_parents.push(layout.groups.len().checked_sub(1).ok_or_else(unbalanced)?)
            }
            b"gre1" => drop(group_parents.pop().ok_or_else(unbalanced)?),
            _ => {
                return Err(Error(format!(
                    "unknown block {}",
                    String::from_utf8_lossy(&tag)
                )))
            }
        }
    }
    if !pane_parents.is_empty() || !group_parents.is_empty() {
        return Err(unbalanced());
    }
    (layout.centered, layout.size) = canvas.ok_or_else(|| Error("no lyt1 block".into()))?;
    layout.check()?;
    Ok(layout)
}

impl Layout {
    /// Every index a material or pane holds must be inside its list.
    fn check(&self) -> Result<(), Error> {
        let inside = |what, index: u16, len| match usize::from(index) < len {
            true => Ok(()),
            false => Err(Error(format!("{what} {index} of {len}"))),
        };
        for map in self.materials.iter().flat_map(|m| &m.texture_maps) {
            inside("texture", map.texture, self.textures.len())?;
        }
        for pane in &self.panes {
            let material = |index| inside("material", index, self.materials.len());
            match &pane.kind {
                Kind::Null | Kind::Bounding => {}
                Kind::Picture(surface) => material(surface.material)?,
                Kind::Text(text) => {
                    material(text.material)?;
                    inside("font", text.font, self.fonts.len())?;
                }
                Kind::Window(window) => {
                    material(window.content.material)?;
                    window
                        .frames
                        .iter()
                        .try_for_each(|f| material(f.material))?;
                }
            }
        }
        Ok(())
    }

    pub fn pane(&self, name: &str) -> Option<&Pane> {
        self.panes.iter().find(|p| p.name == name)
    }

    pub fn group(&self, name: &str) -> Option<&Group> {
        self.groups.iter().find(|g| g.name == name)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A file of `blocks`, each given without its eight-byte header.
    pub(crate) fn file(magic: &[u8; 4], version: u16, blocks: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
        let size = 16 + blocks.iter().map(|b| 8 + b.1.len()).sum::<usize>();
        let mut out = [
            &magic[..],
            &[0xfe, 0xff],
            &version.to_be_bytes(),
            &(size as u32).to_be_bytes(),
            &[0, 16],
        ]
        .concat();
        out.extend((blocks.len() as u16).to_be_bytes());
        for (tag, body) in blocks {
            out.extend(*tag);
            out.extend((8 + body.len() as u32).to_be_bytes());
            out.extend(body);
        }
        out
    }

    pub(crate) fn padded(name: &str, len: usize) -> Vec<u8> {
        let mut out = name.as_bytes().to_vec();
        out.resize(len, 0);
        out
    }

    fn be(values: &[f32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    fn pane_body(name: &str) -> Vec<u8> {
        let numbers = be(&[1.0, 2.0, 3.0, 0.0, 0.0, 90.0, 1.0, 0.5, 64.0, 32.0]);
        [vec![1, 4, 200, 0], padded(name, 24), numbers].concat()
    }

    fn sample() -> Vec<u8> {
        // One of each optional part, so that a wrong order or size shows.
        let counts: u32 = 1
            | 1 << 4
            | 1 << 8
            | 1 << 12
            | 1 << 13
            | 1 << 15
            | 1 << 18
            | 1 << 23
            | 1 << 24
            | 1 << 25
            | 1 << 27;
        let material = [
            padded("mat", 20),
            [1i16, 2, 3, 4, -5, 6, 7, 8, 9, 10, 11, 12]
                .iter()
                .flat_map(|v| v.to_be_bytes())
                .collect(),
            (0..16).collect(),
            counts.to_be_bytes().to_vec(),
            vec![0, 0, 1, 2],
            be(&[0.25, 0.5, 45.0, 1.0, 2.0]),
            vec![1, 4, 30, 0],
            vec![0, 1, 0, 0],
            vec![10, 20, 30, 40],
            vec![0xe4; 4],
            be(&[0.0, 0.0, 0.0, 3.0, 4.0]),
            vec![5, 6, 7, 8],
            vec![0xab; 16],
            vec![0x74, 1, 9, 8],
            vec![1, 4, 5, 15],
        ]
        .concat();
        let uv = be(&[0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
        let surface = |uv: &[u8]| [&[1, 2, 3, 4].repeat(4)[..], &[0, 0, 1, 0], uv].concat();
        let text = [
            pane_body("text"),
            vec![0, 12, 0, 6, 0, 0, 0, 0, 4, 2, 0, 0, 0, 0, 0, 0x74],
            vec![1, 1, 1, 1, 2, 2, 2, 2],
            be(&[16.0, 20.0, -1.0, 3.0]),
            vec![0, b'h', 0, b'i', 0, 0],
        ]
        .concat();
        let window = [
            pane_body("window"),
            be(&[1.0, 2.0, 3.0, 4.0]),
            vec![1, 0, 0, 0, 0, 0, 0, 0x68, 0, 0, 0, 0x9c],
            surface(&uv),
            // The table of one frame, then that frame.
            vec![0, 0, 0, 0xa0, 0, 0, 3, 0],
        ]
        .concat();
        let user = [
            &[
                0, 1, 0, 0, 0, 0, 0, 16, 0, 0, 0, 12, 0, 1, 1, 0, 0xff, 0xff, 0xff, 0xfe,
            ][..],
            b"key\0",
        ]
        .concat();
        let one_name =
            |name: &str| [&[0, 1, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0][..], &padded(name, 8)].concat();
        file(
            b"RLYT",
            10,
            &[
                (b"lyt1", [vec![1, 0, 0, 0], be(&[608.0, 456.0])].concat()),
                (b"txl1", one_name("a.tpl")),
                (b"fnl1", one_name("b.brfnt")),
                (b"mat1", [vec![0, 1, 0, 0, 0, 0, 0, 16], material].concat()),
                (b"pan1", pane_body("RootPane")),
                (b"pas1", vec![]),
                (
                    b"pic1",
                    [pane_body("a_name_of_16_byt"), surface(&uv)].concat(),
                ),
                (b"txt1", text),
                (b"usd1", user),
                (b"pas1", vec![]),
                (b"wnd1", window),
                (b"pae1", vec![]),
                (b"bnd1", pane_body("area")),
                (b"pae1", vec![]),
                (b"grp1", [padded("RootGroup", 16), vec![0; 4]].concat()),
                (b"grs1", vec![]),
                (
                    b"grp1",
                    [padded("group", 16), vec![0, 1, 0, 0], padded("text", 16)].concat(),
                ),
                (b"gre1", vec![]),
            ],
        )
    }

    #[test]
    fn every_block_kind() {
        let data = sample();
        let layout = parse(&data).unwrap();
        assert!(layout.centered);
        assert_eq!(
            (layout.size, &layout.textures[0][..], &layout.fonts[0][..]),
            ([608.0, 456.0], "a.tpl", "b.brfnt")
        );
        let m = &layout.materials[0];
        assert_eq!(
            (&m.name[..], m.colors[1], m.konst_colors[3]),
            ("mat", [-5, 6, 7, 8], [12, 13, 14, 15])
        );
        assert_eq!(
            m.texture_maps,
            [TextureMap {
                texture: 0,
                wrap_s: 1,
                wrap_t: 2
            }]
        );
        assert_eq!(m.texture_srts[0].rotate, 45.0);
        assert_eq!(
            m.tex_coord_gens,
            [TexCoordGen {
                kind: 1,
                source: 4,
                matrix: 30
            }]
        );
        assert_eq!(
            (m.channel_source, m.material_color, m.swap_tables),
            (Some([0, 1]), Some([10, 20, 30, 40]), Some([0xe4; 4]))
        );
        assert_eq!(m.indirect_srts[0].scale, [3.0, 4.0]);
        assert_eq!(m.indirect_stages[0].scale_t, 8);
        assert_eq!(m.tev_stages, [[0xab; 16]]);
        assert_eq!(
            m.alpha_compare,
            Some(AlphaCompare {
                compare: [4, 7],
                reference: [9, 8],
                operation: 1
            })
        );
        assert_eq!(
            m.blend,
            Some(BlendMode {
                kind: 1,
                source: 4,
                destination: 5,
                logic: 15
            })
        );

        let tree: Vec<_> = layout
            .panes
            .iter()
            .map(|p| (&p.name[..], p.parent))
            .collect();
        let expect = [
            ("RootPane", None),
            ("a_name_of_16_byt", Some(0)),
            ("text", Some(0)),
            ("window", Some(2)),
            ("area", Some(0)),
        ];
        assert_eq!(tree, expect);
        let root = &layout.panes[0];
        assert!(root.visible());
        assert_eq!(
            (
                root.origin,
                root.alpha,
                root.rotate[2],
                root.scale,
                root.size
            ),
            (4, 200, 90.0, [1.0, 0.5], [64.0, 32.0])
        );
        let Kind::Picture(picture) = &layout.panes[1].kind else {
            panic!()
        };
        assert_eq!(
            picture.tex_coords,
            [[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]]
        );
        let Kind::Text(text) = &layout.panes[2].kind else {
            panic!()
        };
        assert_eq!(
            (&text.text[..], text.capacity, text.position, text.alignment),
            (&[104, 105][..], 6, 4, 2)
        );
        assert_eq!(
            (
                text.colors[1],
                text.font_size,
                text.char_space,
                text.line_space
            ),
            ([2; 4], [16.0, 20.0], -1.0, 3.0)
        );
        assert_eq!(
            layout.panes[2].user_data,
            [("key".to_string(), UserValue::Ints(vec![-2]))]
        );
        let Kind::Window(window) = &layout.panes[3].kind else {
            panic!()
        };
        assert_eq!(window.inflation, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(
            window.frames,
            [WindowFrame {
                material: 0,
                texture_flip: 3
            }]
        );
        assert_eq!(window.content.tex_coords.len(), 1);
        assert_eq!(
            layout.group("group").unwrap(),
            &Group {
                name: "group".into(),
                parent: Some(0),
                panes: vec!["text".into()]
            }
        );
    }

    #[test]
    fn damaged_files_are_errors() {
        let data = sample();
        for end in 0..data.len() {
            assert!(parse(&data[..end]).is_err(), "cut at {end}");
        }
        // Any answer will do, as long as it is not a panic.
        for at in 0..data.len() {
            for value in [0, 0x7f, 0xff] {
                let mut data = data.clone();
                data[at] = value;
                let _ = parse(&data);
            }
        }
    }
}
