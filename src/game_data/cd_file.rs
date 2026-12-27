//! `dCdFile_c`: one area's course file, `course/courseN.bin` (14 functions,
//! `0x8008DFF0..0x8008EBE0`).
//!
//! A course file starts with 14 `(offset, size)` pairs, one per block. Loading
//! records each block's address, size and entry count, and groups the objects
//! by the area they are in. Start at [`parse_course_file`]
//! (`loadCourseData`). There are four of these objects, one per course file
//! ([`super::cd`]). Layout: `layouts/ui/dCdFile_c.json`.
//!
//! "Area" is the game's word for a zone of the course. Several Rust names here
//! still say `section4b` for the area block and `section5b` for the scroll
//! area block.

#![allow(unused_imports)]

use crate::game::layouts::{CdFileCountsArray, CdFileFirstsArray, CdFileStartsArray};
use crate::game::layouts::DCdFile;
use crate::game::stage::*;
use crate::game::stage::SECTION_DIVISORS as BLOCK_ENTRY_SIZES;
use crate::game::layouts::{CourseBlockHeader};
use crate::game::layouts::{CdRangePoint};
use crate::game::layouts::{CdRangeRect};

/// Blocks in a course file.
const BLOCKS: usize = 14;
/// Bytes in the file header per block: offset and size.
const BLOCK_HEADER: usize = 8;
/// The object block: one entry per enemy or object placed in the course.
const BLOCK_OBJECTS: usize = 7;
/// Block of camera scroll settings, `0x14` bytes an entry.
const BLOCK_SCROLL_AREAS: usize = 11;
const SCROLL_AREA_SIZE: usize = 0x14;
/// Areas the object buckets cover.
const AREA_IDS: usize = 64;
/// Bytes in a course object entry.
const OBJECT_SIZE: usize = 0x10;
/// The area an object belongs to.
const OBJECT_AREA_ID: usize = 0x0C;

// Fields of an area entry (`0x18` bytes), from `getAreaDataP`.
const AREA_SIZE_X: usize = 0x04;
const AREA_COLOR_OBJ: usize = 0x08;
const AREA_ZOOM_TYPE: usize = 0x0E;
const AREA_ZOOM_ID: usize = 0x0F;
const AREA_ZOOM_CHANGE: usize = 0x10;
const AREA_MASK_NO: usize = 0x11;
const AREA_DIRECTION: usize = 0x14;
const AREA_BGM: usize = 0x16;
const AREA_BGM_MODE: usize = 0x17;

/// How far outside a rectangle the range checks still count as inside.
const RANGE_MARGIN: i32 = 0x80;

/// The area entry with id `area`, or 0.
unsafe fn area(course: usize, area: u32) -> usize {
    platform::call3(0x8008_E410, course as u32, area, 0) as usize
}

/// Loads `course<course+1>.bin` and indexes it
/// (`dCdFile_c::loadCourseData`).
///
/// A missing file leaves every block empty. Object counts per area come from
/// the object block; ids of 64 and up are skipped.
///
/// # Original
/// - `0x8008DFF0` (796 bytes).
///
/// # Arguments
/// - `this`: the `0x3B0`-byte object.
/// - `course`: 0-based course file number.
///
/// # Safety
/// `this` must be a live object and the archive manager ready.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn parse_course_file(this: usize, course: i32) {
    let file_obj = DCdFile::at(this);
    file_obj.set_course_no(course as u32);
    let mut path = crate::platform::GuestLocal::new([0u8; 52]);
    sprintf_u32(&mut path, COURSE_FMT, (course + 1) as u32);
    let file = platform::call3(
        ARC_LOAD_PATH,
        read_u32(G_ARC_MANAGER) + 4,
        ARC_FILE_OBJECT as u32,
        path.as_mut_ptr() as u32,
    ) as usize;
    let block_ptr = this + DCdFile::OFFSET_BLOCKS;
    let block_size = this + DCdFile::OFFSET_BLOCK_SIZES;
    let block_count = this + DCdFile::OFFSET_BLOCK_COUNTS;
    // Blocks are handled in pairs, as the original does.
    for pair in 0..BLOCKS / 2 {
        let a = pair * 2;
        let b = a + 1;
        if file == 0 {
            write_u32(block_ptr + a * 4, 0);
            write_u32(block_size + a * 4, 0);
            write_u32(block_count + a * 4, 0);
            write_u32(block_ptr + b * 4, 0);
            write_u32(block_size + b * 4, 0);
            write_u32(block_count + b * 4, 0);
        } else {
            let header = file + a * BLOCK_HEADER;
            let header_view = CourseBlockHeader::at(header);
            let offset_a = header_view.unk_0() as usize;
            let size_a = header_view.unk_4();
            let offset_b = header_view.unk_8() as usize;
            let size_b = header_view.unk_c();
            // The bytes per entry of each block (a non-zero table).
            let entry_a = read_u32(BLOCK_ENTRY_SIZES + a * 4);
            let entry_b = read_u32(BLOCK_ENTRY_SIZES + b * 4);
            write_u32(block_ptr + a * 4, (file + offset_a) as u32);
            write_u32(block_size + a * 4, size_a);
            write_u32(block_count + a * 4, size_a / entry_a);
            write_u32(block_ptr + b * 4, (file + offset_b) as u32);
            write_u32(block_size + b * 4, size_b);
            write_u32(block_count + b * 4, size_b / entry_b);
        }
    }
    // The three bucket tables, cleared in the original's order.
    let starts = this + DCdFile::OFFSET_AREA_OBJECTS;
    let counts = this + DCdFile::OFFSET_AREA_OBJECT_COUNT;
    let firsts = this + DCdFile::OFFSET_AREA_OBJECT_FIRST;
    for group in 0..4usize {
        for index in 0..16usize {
            let offset = group * 0x40 + index * 4;
            write_u32(starts + offset, 0);
            write_u32(counts + offset, 0);
            write_u32(firsts + offset, 0);
        }
    }
    let object_count = read_u32(block_count + BLOCK_OBJECTS * 4);
    if object_count != 0 {
        let mut object = read_u32(block_ptr + BLOCK_OBJECTS * 4) as usize;
        let mut remaining = object_count;
        while remaining != 0 {
            let id = read_u8(object + OBJECT_AREA_ID) as usize;
            if id < AREA_IDS {
                let count = counts + id * 4;
                write_u32(count, read_u32(count).wrapping_add(1));
            }
            object += OBJECT_SIZE;
            remaining -= 1;
        }
        // Each area's first object, as an address and as an index.
        let mut cursor = read_u32(block_ptr + BLOCK_OBJECTS * 4) as usize;
        let mut index = 0u32;
        for id in 0..AREA_IDS {
            CdFileStartsArray::at(starts).set_unk_0(id as usize, cursor as u32);
            CdFileFirstsArray::at(firsts).set_unk_0(id as usize, index);
            let count = CdFileCountsArray::at(counts).unk_0(id as usize);
            cursor += count as usize * OBJECT_SIZE;
            index = index.wrapping_add(count);
        }
    }
}

/// `dCdFile_c::getAreaZoomType`.
///
/// # Original
/// - `0x8008E530` (40 bytes). The area must exist: a missing one reads
///   address `0xE`, as the original does; the same holds for the other area
///   getters.
pub unsafe fn section4b_byte_e(stage: usize, id: u32) -> u8 {
    read_u8(area(stage, id) + AREA_ZOOM_TYPE)
}

/// `dCdFile_c::getAreaZoomID`.
///
/// # Original
/// - `0x8008E560` (40 bytes).
pub unsafe fn section4b_byte_f(stage: usize, id: u32) -> u8 {
    read_u8(area(stage, id) + AREA_ZOOM_ID)
}

/// `dCdFile_c::getAreaZoomChange`.
///
/// # Original
/// - `0x8008E590` (40 bytes).
pub unsafe fn section4b_byte_10(stage: usize, id: u32) -> u8 {
    read_u8(area(stage, id) + AREA_ZOOM_CHANGE)
}

/// `dCdFile_c::getAreaBgm`.
///
/// # Original
/// - `0x8008E5C0` (40 bytes).
pub unsafe fn section4b_byte_16(stage: usize, id: u32) -> u8 {
    read_u8(area(stage, id) + AREA_BGM)
}

/// `dCdFile_c::getAreaBgmMode`.
///
/// # Original
/// - `0x8008E5F0` (40 bytes).
pub unsafe fn section4b_byte_17(stage: usize, id: u32) -> u8 {
    read_u8(area(stage, id) + AREA_BGM_MODE)
}

/// `dCdFile_c::getAreaMaskNo`.
///
/// # Original
/// - `0x8008E620` (40 bytes).
pub unsafe fn section4b_byte_11(stage: usize, id: u32) -> u8 {
    read_u8(area(stage, id) + AREA_MASK_NO)
}

/// `dCdFile_c::getAreaColorOBJ`.
///
/// # Original
/// - `0x8008E6B0` (40 bytes).
pub unsafe fn section4b_u16_8(stage: usize, id: u32) -> u16 {
    read_u16(area(stage, id) + AREA_COLOR_OBJ)
}

/// `dCdFile_c::getAreaDirection`.
///
/// # Original
/// - `0x8008E710` (40 bytes).
pub unsafe fn section4b_byte_14(stage: usize, id: u32) -> u8 {
    read_u8(area(stage, id) + AREA_DIRECTION)
}

/// `dCdFile_c::getAreaSizeX`.
///
/// # Original
/// - `0x8008E740` (40 bytes).
pub unsafe fn section4b_u16_4(stage: usize, id: u32) -> u16 {
    read_u16(area(stage, id) + AREA_SIZE_X)
}

/// Is `point` within [`RANGE_MARGIN`] of the rectangle
/// (`dCdFile_c::checkRange(mVec3_c*, sRangeData*)`)?
///
/// The rectangle is `u16 x, y, width, height` with `y` growing downwards, and
/// the point's x is wrapped to the camera's loop first.
///
/// # Original
/// - `0x8008E950` (200 bytes).
///
/// # Safety
/// `point` and `rect` must be readable.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn rect_contains_point(_this: u32, point: usize, rect: usize) -> u32 {
    let rect_view = CdRangeRect::at(rect);
    let point_view = CdRangePoint::at(point);
    let wrapped = call1_f64(CAMERA_X_WRAP, point_view.unk_0() as f64);
    let x = if wrapped.is_nan() { i32::MIN } else { wrapped as i32 };
    let rect_x = rect_view.unk_0() as i32;
    let rect_y = rect_view.unk_2() as i32;
    if x < rect_x - RANGE_MARGIN {
        return 0;
    }
    // fctiwz produces the indefinite integer for an unordered input.
    let neg_y = -point_view.unk_4();
    let y = if neg_y.is_nan() { i32::MIN } else { neg_y as i32 };
    if y < rect_y - RANGE_MARGIN {
        return 0;
    }
    let right = (rect_view.unk_0() as u32 + rect_view.unk_4() as u32 + 0x80) as i32;
    if x < right {
        let bottom = rect_view.unk_2() as u32 + rect_view.unk_6() as u32 + 0x80;
        // The compiler's branch-free `y < bottom`, kept bit for bit.
        let mixed = bottom ^ (y as u32);
        let above = ((mixed as i32) >> 1) as u32;
        return above.wrapping_sub(mixed & bottom) >> 31;
    }
    0
}

/// Do the two rectangles come within [`RANGE_MARGIN`] of each other
/// (`dCdFile_c::checkRange(sRangePosSize*, sRangePosSize*)`)?
///
/// Each is `s16 x, y; u16 width, height`. Centres and half sizes are cut to
/// 16 bits, as the original stores them.
///
/// # Original
/// - `0x8008EA20` (200 bytes).
///
/// # Safety
/// `a` and `b` must be readable.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn rect_overlaps(_this: u32, a: usize, b: usize) -> u32 {
    let b_view = CdRangeRect::at(b);
    let a_view = CdRangeRect::at(a);
    let dx = (a_view.unk_0() as i16 as i32 + (a_view.unk_4() as u32 >> 1) as i32)
        - (b_view.unk_0() as i16 as i32 + (b_view.unk_4() as u32 >> 1) as i32);
    // `neg` then `extsh`: -32768 stays negative.
    let dx = (dx as i16).wrapping_abs() as i32;
    let dy = (a_view.unk_2() as i16 as i32 + (a_view.unk_6() as u32 >> 1) as i32)
        - (b_view.unk_2() as i16 as i32 + (b_view.unk_6() as u32 >> 1) as i32);
    let dy = (dy as i16).wrapping_abs() as i32;
    let width_limit =
        (((a_view.unk_4() as u32 + b_view.unk_4() as u32) >> 1) as i16 as i32) + RANGE_MARGIN;
    let height_limit =
        (((a_view.unk_6() as u32 + b_view.unk_6() as u32) >> 1) as i16 as i32) + RANGE_MARGIN;
    (dx - width_limit < 0 && dy - height_limit < 0) as u32
}

/// The `index`th scroll area entry, or 0
/// (`dCdFile_c::getScrlAreaDataP`).
///
/// # Original
/// - `0x8008EAF0` (36 bytes).
///
/// # Safety
/// `stage` must be a loaded course file object.
pub unsafe fn section5b_entry_by_index(stage: usize, index: u32) -> usize {
    let block_count = stage + DCdFile::OFFSET_BLOCK_COUNTS + BLOCK_SCROLL_AREAS * 4;
    if index < read_u32(block_count) {
        let block = read_u32(stage + DCdFile::OFFSET_BLOCKS + BLOCK_SCROLL_AREAS * 4);
        block as usize + index as usize * SCROLL_AREA_SIZE
    } else {
        0
    }
}

/// `dCdFile_c::~dCdFile_c`: frees the object when `size` is positive.
///
/// # Original
/// - `0x8008EBA0` (64 bytes).
///
/// # Returns
/// `ptr`.
///
/// # Safety
/// `ptr` must be null or a live object.
pub unsafe fn stage_object_delete(ptr: usize, size: i32) -> usize {
    if ptr != 0 && size > 0 {
        platform::call2(DELETE_ONE, ptr as u32, size as u32);
    }
    ptr
}
