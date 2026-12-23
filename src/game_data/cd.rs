//! `dCd_c`: the holder of the four `dCdFile_c` course files (2 functions).
//!
//! Start at [`cd_get_file_p`], which hands out one of them; the files
//! themselves are in [`super::cd_file`].

#![allow(unused_imports)]

use crate::game::layouts::DCdFile;
use crate::game::player::W18_STAGE_TABLE_80429E98 as G_COURSE_FILES;
use crate::game::stage::{DELETE_ONE, DESTROY_ARRAY, G_STAGE_OBJECTS, STAGE_OBJECT_DTOR};
use crate::platform;

/// Course files held.
const COURSE_FILES: u32 = 4;
/// The area block (index 9) of a loaded course file.
const BLOCK_AREAS: usize = 9;

/// Destroys the four course files and frees the holder.
///
/// # Original
/// - `0x8008EBE0` (92 bytes).
///
/// # Safety
/// [`G_STAGE_OBJECTS`] must be null or the live array.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn stage_objects_release() {
    let files = platform::read_u32(G_STAGE_OBJECTS) as usize;
    if files != 0 {
        platform::write_u32(G_STAGE_OBJECTS, 0);
        platform::call4(
            DESTROY_ARRAY,
            files as u32,
            STAGE_OBJECT_DTOR as u32,
            DCdFile::SIZE as u32,
            COURSE_FILES,
        );
        platform::call1(DELETE_ONE, files as u32);
    }
}

/// Returns course file `index` if it has an area block, else 0.
///
/// # Original
/// - `0x8005EE70` (32 bytes).
///
/// # Safety
/// The holder must exist and `index` be below 4.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn cd_get_file_p(index: usize) -> usize {
    let files = platform::read_u32(G_COURSE_FILES) as usize;
    let file = files + index * DCdFile::SIZE;
    if platform::read_u32(file + DCdFile::OFFSET_BLOCKS + BLOCK_AREAS * 4) != 0 {
        file
    } else {
        0
    }
}
