//! `dCdFile_c`: 14 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8008DFF0
// ---------------------------------------------------------------------------

/// Parses `course/course<N>.bin` into a stage object.
///
/// The file starts with seven 16-byte records `(offset_a, count_a, offset_b,
/// count_b)`. For each record the parser stores two pointers (file base +
/// offset) and the two counts, plus `count / divisor` for each of the pair in
/// the private `SECTION_DIVISORS` table. It then zeroes the 64 per-object-id
/// counters, counts the object list entries by their id byte (`entry+0xC`, ids
/// < 0x40), and finally lays out 64 bucket start pointers/indices into the
/// object array.
///
/// # Original
/// - Ghidra: `FUN_8008dff0` at `0x8008DFF0` (796 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008dff0_FUN_8008dff0.c`
/// - observed: `FUN_802e17dc(auStack_38, "course/course%d.bin", param_2 + 1)`
///   then `FUN_800df3c0(*(r13-0x5648) + 4, &DAT_80373d7c, auStack_38)`.
///
/// # Arguments
/// - `stage`: stage object base (one of the four 0x3B0-byte slots).
/// - `course`: 0-based course index; the file name uses `course + 1`.
///
/// # Side effects
/// * `+0x04` = course index.
/// * `+0x08/+0x0C` ... seven sections: data pointers, counts and row counts at
///   `+0x08/+0x40/+0x78` and `+0x0C/+0x44/+0x7C`.
/// * `+0xB0..+0x3B0`: bucket tables (see the module header).
/// * Reads the whole course file (no copy is made; the pointers alias it).
///
/// # Safety
/// `stage` must be a writable 0x3B0-byte stage object; `+0x24` must point to
/// the 0x10-byte object entries and `+0x94` must hold their count (both are
/// filled by the caller before this runs). The divisor table entries must be
/// non-zero - the original divides without checking.
///
/// # Confidence
/// medium - the record layout and bucket construction are observed; the
/// meaning of the two counts per section and of the divisors is unknown.
pub unsafe fn parse_course_file(stage: usize, course: i32) {
    write_u32(stage + 4, course as u32);
    // 52 bytes: `undefined1 auStack_38[52]` in the evidence.
    let mut path = crate::platform::GuestLocal::new( [0u8;
 52]);
    sprintf_u32(&mut path, COURSE_FMT, (course + 1) as u32);
    let file = platform::call3(
        ARC_LOAD_PATH,
        read_u32(G_ARC_MANAGER) + 4,
        ARC_FILE_OBJECT as u32,
        path.as_mut_ptr() as u32,
    ) as usize;
    for section in 0..7usize {
        if file == 0 {
            // observed: six zero stores per section when the file is missing.
            write_u32(stage + 0x08 + section * 8, 0);
            write_u32(stage + 0x40 + section * 8, 0);
            write_u32(stage + 0x78 + section * 8, 0);
            write_u32(stage + 0x0c + section * 8, 0);
            write_u32(stage + 0x44 + section * 8, 0);
            write_u32(stage + 0x7c + section * 8, 0);
        } else {
            let record = file + section * 16;
 // 7 records of 4 × u32
            let offset_a = read_u32(record) as usize;
            let count_a = read_u32(record + 4);
            let offset_b = read_u32(record + 8) as usize;
            let count_b = read_u32(record + 0xc);
            // unknown: why entry counts are divided by these constants.
            let divisor_a = read_u32(SECTION_DIVISORS + section * 8);
            let divisor_b = read_u32(SECTION_DIVISORS + section * 8 + 4);
            write_u32(stage + 0x08 + section * 8, (file + offset_a) as u32);
            write_u32(stage + 0x40 + section * 8, count_a);
            write_u32(stage + 0x78 + section * 8, count_a / divisor_a);
            write_u32(stage + 0x0c + section * 8, (file + offset_b) as u32);
            write_u32(stage + 0x44 + section * 8, count_b);
            write_u32(stage + 0x7c + section * 8, count_b / divisor_b);
        }
    }
    // observed: three parallel 64-dword tables at +0xB0, +0x1B0, +0x2B0 are
    // cleared by a 4 × 16 unrolled nest (0x40-byte outer step).
    for group in 0..4usize {
        for index in 0..16usize {
            let offset = group * 0x40 + index * 4;
            write_u32(stage + 0xb0 + offset, 0);
            write_u32(stage + 0x1b0 + offset, 0);
            write_u32(stage + 0x2b0 + offset, 0);
        }
    }
    let object_count = read_u32(stage + 0x94);
    if object_count != 0 {
        // Pass 1: count objects per id byte, ids 0..0x3F only.
        let mut entry = read_u32(stage + 0x24) as usize;
        let mut remaining = object_count;
        while remaining != 0 {
            let object_id = read_u8(entry + 0x0c) as usize;
            if object_id < 0x40 {
                let counter = stage + 0x1b0 + object_id * 4;
                write_u32(counter, read_u32(counter).wrapping_add(1));
            }
            entry += 0x10;
 // object entries are 0x10 bytes
            remaining -= 1;
        }
        // Pass 2: bucket starts - 64 (pointer, index) pairs.
        // observed: emitted as 8 × 8 unrolled steps advancing the base by 0x20.
        let mut cursor = read_u32(stage + 0x24) as usize;
        let mut index = 0u32;
        for object_id in 0..0x40usize {
            write_u32(stage + 0xb0 + object_id * 4, cursor as u32);
            write_u32(stage + 0x2b0 + object_id * 4, index);
            let count = read_u32(stage + 0x1b0 + object_id * 4);
            cursor += (count as usize) * 0x10;
            index = index.wrapping_add(count);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8008E530 / 0x8008E560 / 0x8008E590 / 0x8008E5C0 / 0x8008E5F0 
/// 0x8008E620 / 0x8008E6B0 / 0x8008E710 / 0x8008E740

// ---------------------------------------------------------------------------

/// Returns byte `+0xE` of the section-4B entry with byte id `id`.
///
/// # Original
/// - Ghidra: `FUN_8008e530` at `0x8008E530` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e530_FUN_8008e530.c`
/// - observed: `iVar1 = FUN_8008e410(stage,id,0); return *(u8*)(iVar1+0xE);`
///
/// # Arguments
/// - `stage`: stage object.
/// - `id`: section-4B byte id.
///
/// # Returns
/// The byte at `+0xE` of the matching entry.
///
/// # Safety
/// An entry with `id` must exist; the original does not check for `0`.
///
/// # Confidence
/// high - direct call and load.
pub unsafe fn section4b_byte_e(stage: usize, id: u32) -> u8 {
    let entry = crate::resource::course::section4b_entry_by_id(stage, id, 0);
    read_u8(entry + 0xe)
}

/// Returns byte `+0xF` of the section-4B entry with byte id `id`.
///
/// # Original
/// - Ghidra: `FUN_8008e560` at `0x8008E560` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e560_FUN_8008e560.c`
/// - observed: `iVar1 = FUN_8008e410(stage,id,0); return *(u8*)(iVar1+0xF);`
///
/// # Arguments
/// - `stage`: stage object.
/// - `id`: section-4B byte id.
///
/// # Returns
/// The byte at `+0xF` of the matching entry.
///
/// # Safety
/// An entry with `id` must exist.
///
/// # Confidence
/// high - direct call and load.
pub unsafe fn section4b_byte_f(stage: usize, id: u32) -> u8 {
    let entry = crate::resource::course::section4b_entry_by_id(stage, id, 0);
    read_u8(entry + 0xf)
}

/// Returns byte `+0x10` of the section-4B entry with byte id `id`.
///
/// # Original
/// - Ghidra: `FUN_8008e590` at `0x8008E590` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e590_FUN_8008e590.c`
/// - observed: `iVar1 = FUN_8008e410(stage,id,0); return *(u8*)(iVar1+0x10);`
///
/// # Arguments
/// - `stage`: stage object.
/// - `id`: section-4B byte id.
///
/// # Returns
/// The byte at `+0x10` of the matching entry.
///
/// # Safety
/// An entry with `id` must exist.
///
/// # Confidence
/// high - direct call and load.
pub unsafe fn section4b_byte_10(stage: usize, id: u32) -> u8 {
    let entry = crate::resource::course::section4b_entry_by_id(stage, id, 0);
    read_u8(entry + 0x10)
}

/// Returns byte `+0x16` of the section-4B entry with byte id `id`.
///
/// # Original
/// - Ghidra: `FUN_8008e5c0` at `0x8008E5C0` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e5c0_FUN_8008e5c0.c`
/// - observed: `iVar1 = FUN_8008e410(stage,id,0); return *(u8*)(iVar1+0x16);`
///
/// # Arguments
/// - `stage`: stage object.
/// - `id`: section-4B byte id.
///
/// # Returns
/// The byte at `+0x16` of the matching entry.
///
/// # Safety
/// An entry with `id` must exist.
///
/// # Confidence
/// high - direct call and load.
pub unsafe fn section4b_byte_16(stage: usize, id: u32) -> u8 {
    let entry = crate::resource::course::section4b_entry_by_id(stage, id, 0);
    read_u8(entry + 0x16)
}

/// Returns byte `+0x17` of the section-4B entry with byte id `id`.
///
/// # Original
/// - Ghidra: `FUN_8008e5f0` at `0x8008E5F0` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e5f0_FUN_8008e5f0.c`
/// - observed: `iVar1 = FUN_8008e410(stage,id,0); return *(u8*)(iVar1+0x17);`
///
/// # Arguments
/// - `stage`: stage object.
/// - `id`: section-4B byte id.
///
/// # Returns
/// The byte at `+0x17` of the matching entry.
///
/// # Safety
/// An entry with `id` must exist.
///
/// # Confidence
/// high - direct call and load.
pub unsafe fn section4b_byte_17(stage: usize, id: u32) -> u8 {
    let entry = crate::resource::course::section4b_entry_by_id(stage, id, 0);
    read_u8(entry + 0x17)
}

/// Returns byte `+0x11` of the section-4B entry with byte id `id`.
///
/// # Original
/// - Ghidra: `FUN_8008e620` at `0x8008E620` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e620_FUN_8008e620.c`
/// - observed: `iVar1 = FUN_8008e410(stage,id,0); return *(u8*)(iVar1+0x11);`
///
/// # Arguments
/// - `stage`: stage object.
/// - `id`: section-4B byte id.
///
/// # Returns
/// The byte at `+0x11` of the matching entry.
///
/// # Safety
/// An entry with `id` must exist.
///
/// # Confidence
/// high - direct call and load.
pub unsafe fn section4b_byte_11(stage: usize, id: u32) -> u8 {
    let entry = crate::resource::course::section4b_entry_by_id(stage, id, 0);
    read_u8(entry + 0x11)
}

/// Returns the `u16` at `+8` of the section-4B entry with byte id `id`.
///
/// # Original
/// - Ghidra: `FUN_8008e6b0` at `0x8008E6B0` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e6b0_FUN_8008e6b0.c`
/// - observed: `iVar1 = FUN_8008e410(stage,id,0); return *(u16*)(iVar1+8);`
///
/// # Arguments
/// - `stage`: stage object.
/// - `id`: section-4B byte id.
///
/// # Returns
/// The halfword at `+8` of the matching entry.
///
/// # Safety
/// An entry with `id` must exist.
///
/// # Confidence
/// high - direct call and load.
pub unsafe fn section4b_u16_8(stage: usize, id: u32) -> u16 {
    let entry = crate::resource::course::section4b_entry_by_id(stage, id, 0);
    read_u16(entry + 8)
}

/// Returns byte `+0x14` of the section-4B entry with byte id `id`.
///
/// # Original
/// - Ghidra: `FUN_8008e710` at `0x8008E710` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e710_FUN_8008e710.c`
/// - observed: `iVar1 = FUN_8008e410(stage,id,0); return *(u8*)(iVar1+0x14);`
///
/// # Arguments
/// - `stage`: stage object.
/// - `id`: section-4B byte id.
///
/// # Returns
/// The byte at `+0x14` of the matching entry.
///
/// # Safety
/// An entry with `id` must exist.
///
/// # Confidence
/// high - direct call and load.
pub unsafe fn section4b_byte_14(stage: usize, id: u32) -> u8 {
    let entry = crate::resource::course::section4b_entry_by_id(stage, id, 0);
    read_u8(entry + 0x14)
}

/// Returns the `u16` at `+4` of the section-4B entry with byte id `id`.
///
/// # Original
/// - Ghidra: `FUN_8008e740` at `0x8008E740` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e740_FUN_8008e740.c`
/// - observed: `iVar1 = FUN_8008e410(stage,id,0); return *(u16*)(iVar1+4);`
///
/// # Arguments
/// - `stage`: stage object.
/// - `id`: section-4B byte id.
///
/// # Returns
/// The halfword at `+4` of the matching entry.
///
/// # Safety
/// An entry with `id` must exist.
///
/// # Confidence
/// high - direct call and load.
pub unsafe fn section4b_u16_4(stage: usize, id: u32) -> u16 {
    let entry = crate::resource::course::section4b_entry_by_id(stage, id, 0);
    read_u16(entry + 4)
}

// ---------------------------------------------------------------------------
// 0x8008E950
// ---------------------------------------------------------------------------

/// Tests whether a point lies inside a section-4B rectangle.
///
/// The point's x is first wrapped across the camera bounds by
/// [`CAMERA_X_WRAP`] and truncated to an integer. The rectangle fields are
/// `[x, y, width, height]` as `u16`; the test allows an `0x80` margin on the
/// left/top and on the right/bottom. The vertical test is written as a
/// sign-bit expression, reproduced literally.
///
/// # Original
/// - Ghidra: `FUN_8008e950` at `0x8008E950` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008e950_FUN_8008e950.c`
/// - observed: `dVar3 = FUN_80101aa0((double)*param_2)`; three range checks
///   against `rect[0]-0x80`, `rect[1]-0x80` and
///   `rect[0]+rect[2]+0x80`; the final expression is
///   `(uVar2 ^ (int)-point[1]); ((int)u >> 1) - (u & uVar2) >> 31`.
///
/// # Arguments
/// - `_unused`: the original's first argument (the stage in the callers) is
///   never read.
/// - `point`: address of three `f32` values (`x`, `y`, `z`).
/// - `rect`: address of four `u16` values (`x`, `y`, `width`, `height`).
///
/// # Returns
/// `1` when the point is inside the rectangle, `0` otherwise.
///
/// # Safety
/// `point` must be readable for 12 bytes and `rect` for 8 bytes; the camera
/// owner read by [`CAMERA_X_WRAP`] must be valid.
///
/// # Confidence
/// medium - all field reads and the arithmetic are observed; the rectangle
/// layout and the `0x80` margin are inferred from the four callers of
/// `0x8008EA20`/`0x8008E950`.
pub unsafe fn rect_contains_point(_unused: u32, point: usize, rect: usize) -> u32 {
    let x = call1_f64(CAMERA_X_WRAP, read_f32(point) as f64) as i32;
    let rect_x = read_u16(rect) as i32;
    let rect_y = read_u16(rect + 2) as i32;
    if x < rect_x - 0x80 {
        return 0;
    }
    // observed: (int)-point[1] is a truncation of the negated float.
    let neg_y = (-read_f32(point + 4)) as i32;
    if neg_y < rect_y - 0x80 {
        return 0;
    }
    let right = (read_u16(rect) as u32 + read_u16(rect + 4) as u32 + 0x80) as i32;
    if x < right {
        let bottom = read_u16(rect + 2) as u32 + read_u16(rect + 6) as u32 + 0x80;
        let mixed = bottom ^ (neg_y as u32);
        // observed sign-bit expression, including the arithmetic shift of the
        // signed half and the logical shift of the unsigned result.
        let above = ((mixed as i32) >> 1) as u32;
        return above.wrapping_sub(mixed & bottom) >> 31;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8008EA20
// ---------------------------------------------------------------------------

/// Tests whether a query box overlaps a section-4B rectangle.
///
/// `a` is the caller's short box and `b` the section-4B entry rectangle; both
/// are `[x, y, width, height]`, with signed `short` x/y fields and unsigned
/// width/height. The test compares the absolute centre distance on each axis
/// with half the summed extents plus the `0x80` margin. All intermediate
/// sums/differences go through `short` in the original and are truncated the
/// same way here.
///
/// # Original
/// - Ghidra: `FUN_8008ea20` at `0x8008EA20` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008ea20_FUN_8008ea20.c`
/// - observed: the first argument (`stage` in the callers) is never read;
///   `sVar1 = (a[0] + (u16)a[2]/2) - (b[0] + (u16)b[2]/2);` the absolute
///   value is compared with `(short)((a[2]+b[2]) >> 1) + 0x80`; the same test
///   is repeated on y.
///
/// # Arguments
/// - `_unused`: the original's first argument (`stage`) is never read.
/// - `a`: address of the query box (`short` x/y, `u16` width/height).
/// - `b`: address of the section-4B entry rectangle, same layout.
///
/// # Returns
/// `1` when the rectangles overlap (with margin), `0` otherwise.
///
/// # Safety
/// Both addresses must be readable for eight bytes.
///
/// # Confidence
/// high - every expression is observed; the shape "centre distance vs half
/// extents" is a direct reading of the arithmetic.
pub unsafe fn rect_overlaps(_unused: u32, a: usize, b: usize) -> u32 {
    // observed: each sum/difference is stored through a `short`, so truncate.
    // The rectangle signature is `short *`, so x/y sign-extend while
    // width/height are read as `ushort`.
    let dx = (read_u16(a) as i16 as i32 + (read_u16(a + 4) as u32 >> 1) as i32)
        - (read_u16(b) as i16 as i32 + (read_u16(b + 4) as u32 >> 1) as i32);
    // `neg` then `extsh` in the original: -32768 stays negative.
    let dx = (dx as i16).wrapping_abs() as i32;
    let dy = (read_u16(a + 2) as i16 as i32 + (read_u16(a + 6) as u32 >> 1) as i32)
        - (read_u16(b + 2) as i16 as i32 + (read_u16(b + 6) as u32 >> 1) as i32);
    let dy = (dy as i16).wrapping_abs() as i32;
    let width_limit =
        (((read_u16(a + 4) as u32 + read_u16(b + 4) as u32) >> 1) as i16 as i32) + 0x80;
    let height_limit =
        (((read_u16(a + 6) as u32 + read_u16(b + 6) as u32) >> 1) as i16 as i32) + 0x80;
    if dx - width_limit < 0 && dy - height_limit < 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8008EAF0
// ---------------------------------------------------------------------------

/// Returns a section-5B entry by index.
///
/// Section 5B is the second pointer/count pair of pair index 5: base at
/// `+0x34`, row count at `+0xA4`, stride `0x14`. Out-of-range indices return
/// `0`. This accessor takes a plain index, not an id.
///
/// # Original
/// - Ghidra: `FUN_8008eaf0` at `0x8008EAF0` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008eaf0_FUN_8008eaf0.c`
/// - observed: `if (index < *(u32*)(stage+0xA4)) return
///   *(int*)(stage+0x34) + index*0x14; return 0;`
///
/// # Arguments
/// - `stage`: stage object.
/// - `index`: zero-based row index.
///
/// # Returns
/// The entry address, or `0` when `index >= count`.
///
/// # Safety
/// The section pointer must be valid when `index` is in range.
///
/// # Confidence
/// medium - the field offsets and stride are observed; the label "5B" follows
/// the section numbering used in `resource/course.rs` and is not a Nintendo
/// name.
pub unsafe fn section5b_entry_by_index(stage: usize, index: u32) -> usize {
    if index < read_u32(stage + 0xa4) {
        read_u32(stage + 0x34) as usize + index as usize * 0x14
    } else {
        0
    }
}

/// Per-element deleting destructor for the four 0x3B0-byte stage objects.
///
/// # Original
/// - Ghidra: `FUN_8008eba0` at `0x8008EBA0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008eba0_FUN_8008eba0.c`
/// - observed: if `ptr != 0 && size > 0`, call `FUN_802b9280(ptr, size)`;
///   return `ptr`. The call keeps both registers, so the deleting operator is
///   the same one used elsewhere.
///
/// # Arguments
/// - `ptr`: element address.
/// - `size`: element size; `0` leaves the storage alone.
///
/// # Returns
/// `ptr`, as the Metrowerks array-destructor ABI requires.
///
/// # Safety
/// A non-null `ptr` must be the start of an allocation when `size > 0`.
///
/// # Confidence
/// high - the null/size tests and the unchanged return are observed.
pub unsafe fn stage_object_delete(ptr: usize, size: i32) -> usize {
    if ptr != 0 && size > 0 {
        platform::call2(DELETE_ONE, ptr as u32, size as u32);
    }
    ptr
}
