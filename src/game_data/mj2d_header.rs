//! `dMj2dHeader_c`: the save data shared by all files, `0x6A0` bytes (5
//! functions, `0x800CE570..0x800CE700`).
//!
//! `dSaveMng_c` keeps one ([`super::save_mng`]). Start at [`mj2d_header_initialize`]
//! (`initialize`). Layout: `layouts/ui/dMj2dHeader_c.json`. Every function
//! takes the header's address.

#![allow(unused_imports)]

use crate::game::layouts::{MagicData};
use crate::game::layouts::DMj2dHeader;
use crate::game::stage::*;
// The header's magic bytes, `"SMNE"`.
use crate::game::stage::W48_RECORD_HEADER as MAGIC;

/// `version` of an initialised header.
const HEADER_VERSION: u8 = 0x0E;
/// Bits in `multi_world_open_flag`.
const WORLD_FLAG_BITS: u32 = 16;

/// Resets the header: zeroes it, writes the magic and version
/// (`dMj2dHeader_c::initialize`).
///
/// # Original
/// - `0x800CE580` (104 bytes).
///
/// # Safety
/// `this` must point to `0x6A0` writable bytes.
pub unsafe fn mj2d_header_initialize(this: usize) {
    platform::call3(MEMSET_WRAPPER, this as u32, 0, DMj2dHeader::SIZE as u32);
    for byte in 0..4 {
        write_u8(this + DMj2dHeader::OFFSET_MAGIC + byte, MagicData::at(MAGIC).unk_0(byte as usize));
    }
    let header = DMj2dHeader::at(this);
    header.set_version(HEADER_VERSION);
    header.set_unk_05(0);
}

/// Unlocks `world` for multiplayer (`dMj2dHeader_c::onMultiWorldOpenFlag`).
///
/// # Original
/// - `0x800CE680` (28 bytes).
///
/// # Safety
/// `this` must point to a header.
pub unsafe fn mj2d_header_on_multi_world_open_flag(this: usize, world: u32) {
    // slw reads the low six bits of r4 before truncation to a halfword.
    let world = world & 63;
    let mask = if world < WORLD_FLAG_BITS {
        1u16 << world
    } else {
        0
    };
    let header = DMj2dHeader::at(this);
    header.set_multi_world_open_flag(header.multi_world_open_flag() | mask);
}

/// Initialises a header of another version, then stamps the current one
/// (`dMj2dHeader_c::versionUpdate`).
///
/// # Original
/// - `0x800CE6C0` (64 bytes).
///
/// # Safety
/// `this` must point to a header.
pub unsafe fn mj2d_header_version_update(this: usize) {
    let header = DMj2dHeader::at(this);
    if header.version() != HEADER_VERSION {
        crate::platform::in_frame(0x800C_E580, || mj2d_header_initialize(this));
    }
    header.set_version(HEADER_VERSION);
}

/// `dMj2dHeader_c::dMj2dHeader_c`: does nothing.
///
/// # Original
/// - `0x800CE570` (4 bytes).
pub unsafe fn mj2d_header_construct() {}

/// Sets the file the menus are using (`dMj2dHeader_c::setSelectFileNo`).
///
/// # Original
/// - `0x800CE5F0` (8 bytes).
///
/// # Safety
/// `this` must point to a header.
pub unsafe fn mj2d_header_set_select_file_no(this: usize, file_no: u8) {
    DMj2dHeader::at(this).set_select_file_no(file_no as i8);
}
