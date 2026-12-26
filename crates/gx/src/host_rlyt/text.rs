//! Checked standalone text metadata from a big-endian RLYT v8 or v10 layout.

use super::{
    animation, float_at, material_index, parse_canvas, read_materials, read_name_offsets,
    read_sections, u16_at, u32_at, Error, PaneName,
};

const TEXT_HEADER_BYTES: usize = 0x74;

#[derive(Debug, PartialEq)]
pub struct TextPaneMetadata<'a> {
    pub name: PaneName,
    /// Original FNL1 bytes up to the name terminator.
    pub font_name: &'a [u8],
    pub font_index: u16,
    pub material_index: u16,
    /// Authored big-endian code units, excluding the terminal zero.
    pub text: Vec<u16>,
    /// Number of code units the authored buffer holds before its terminator.
    pub capacity: u16,
    pub position: u8,
    pub alignment: u8,
    pub colors: [[u8; 4]; 2],
    pub font_size: [f32; 2],
    pub character_spacing: f32,
    pub line_spacing: f32,
}

/// Inventories text panes in resource order. Text spans must fit the authored
/// capacity and end in a zero unit. Font names borrow the layout bytes.
/// Interprets the canvas, font/material directories, and text payloads
/// independently of glyph resources and rendering.
pub fn parse_text_panes(bytes: &[u8]) -> Result<Vec<TextPaneMetadata<'_>>, Error> {
    let mut panes = Vec::new();
    let mut canvas = false;
    let mut fonts = None;
    let mut materials = None;
    read_sections(bytes, |tag, section, offset| {
        let malformed = Error::MalformedSection { offset };
        match &tag {
            b"lyt1" if offset == 16 => {
                parse_canvas(&section[8..], offset)?;
                canvas = true;
            }
            _ if !canvas => return Err(Error::InvalidHierarchy),
            b"fnl1" if fonts.is_none() => {
                let offsets = read_name_offsets(section).ok_or(malformed)?;
                fonts = Some(
                    offsets
                        .into_iter()
                        .map(|start| {
                            section[start..]
                                .split(|&byte| byte == 0)
                                .next()
                                .filter(|name| !name.is_empty())
                                .ok_or(malformed)
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                );
            }
            b"mat1" if materials.is_none() => {
                materials = Some(
                    read_materials(section, offset, false)
                        .ok_or(malformed)?
                        .len(),
                );
            }
            b"txt1" => panes.push(read_text(
                section,
                offset,
                fonts.as_deref().unwrap_or_default(),
                materials.unwrap_or(0),
            )?),
            b"lyt1" | b"fnl1" | b"mat1" => return Err(malformed),
            _ => {}
        }
        Ok(())
    })?;
    if !canvas {
        return Err(Error::InvalidHierarchy);
    }
    Ok(panes)
}

fn read_text<'a>(
    section: &[u8],
    offset: usize,
    fonts: &[&'a [u8]],
    materials: usize,
) -> Result<TextPaneMetadata<'a>, Error> {
    let malformed = Error::MalformedSection { offset };
    let header = section
        .first_chunk::<TEXT_HEADER_BYTES>()
        .ok_or(malformed)?;
    let buffer_bytes = u16_at(header, 0x4c);
    let text_bytes = u16_at(header, 0x4e);
    if !buffer_bytes.is_multiple_of(2) || !text_bytes.is_multiple_of(2) || text_bytes > buffer_bytes
    {
        return Err(malformed);
    }
    let text = if text_bytes == 0 {
        Vec::new()
    } else {
        let start = u32_at(header, 0x58) as usize;
        let end = start
            .checked_add(usize::from(text_bytes))
            .ok_or(malformed)?;
        if start < TEXT_HEADER_BYTES || !start.is_multiple_of(2) {
            return Err(malformed);
        }
        let raw = section.get(start..end).ok_or(malformed)?;
        let (units, terminator) = raw.split_last_chunk::<2>().ok_or(malformed)?;
        // The final unit is a terminator; preceding units remain exactly authored.
        if terminator != &[0, 0] {
            return Err(malformed);
        }
        units
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_be_bytes)
            .collect()
    };
    let material_index = material_index(header, 0x50, offset, materials)?;
    let font_index = u16_at(header, 0x52);
    let font_name = fonts
        .get(usize::from(font_index))
        .copied()
        .ok_or(Error::InvalidFontIndex {
            offset,
            index: font_index,
        })?;
    let style: [f32; 4] = std::array::from_fn(|i| float_at(header, 0x64 + i * 4));
    if !style.iter().all(|value| value.is_finite()) {
        return Err(malformed);
    }
    let [width, height, character_spacing, line_spacing] = style;
    Ok(TextPaneMetadata {
        name: animation::pane_name(&header[0x0c..]),
        font_name,
        font_index,
        material_index,
        text,
        capacity: (buffer_bytes / 2).saturating_sub(1),
        position: header[0x54],
        alignment: header[0x55],
        colors: [
            header[0x5c..0x60].try_into().unwrap(),
            header[0x60..0x64].try_into().unwrap(),
        ],
        font_size: [width, height],
        character_spacing,
        line_spacing,
    })
}
