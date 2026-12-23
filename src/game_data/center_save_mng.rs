//! `dCenterSaveMng_c`: remembers a 16-bit value for a point in the level (2
//! functions, `0x8008DCF0..0x8008DE90`).
//!
//! The entries are `0x1C`-byte linked-list nodes, found again by their x, y and
//! a one-byte key. Start at [`spatial_entry_store`] (`center_entry`).

#![allow(unused_imports)]

use crate::game::stage::*;
use crate::game::layouts::{CenterSavePosition};

// Entry layout.
const ENTRY_PREV: usize = 0x00;
const ENTRY_NEXT: usize = 0x04;
/// Points to the entry itself.
const ENTRY_SELF: usize = 0x08;
/// `mVec3_c`.
const ENTRY_POSITION: usize = 0x0C;
/// `s16`: the remembered value.
const ENTRY_VALUE: usize = 0x18;
const ENTRY_KEY: usize = 0x1A;
const ENTRY_SIZE: u32 = 0x1C;

/// Empties the list and frees every entry (`dCenterSaveMng_c::allDoDelete`).
///
/// # Original
/// - `0x8008DCF0` (96 bytes).
///
/// # Safety
/// The list at [`G_SPATIAL_LIST`] must be well formed.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn spatial_list_release() {
    let mut node = read_u32(G_SPATIAL_LIST) as usize;
    while node != 0 {
        let entry = read_u32(node + ENTRY_SELF) as usize;
        node = read_u32(node + ENTRY_NEXT) as usize;
        if entry != 0 {
            platform::call2(LIST_REMOVE, G_SPATIAL_LIST as u32, entry as u32);
            platform::call1(DELETE_ONE, entry as u32);
        }
    }
}

/// Sets the value for (`position.x`, `position.y`, `key`), adding an entry when
/// there is none (`dCenterSaveMng_c::center_entry`). `z` is stored but not
/// compared.
///
/// # Original
/// - `0x8008DDB0` (256 bytes).
///
/// # Arguments
/// - `_manager`: unused (`r3`).
/// - `position`: an `mVec3_c`.
/// - `key`: the low byte is stored; the whole word is compared.
/// - `value`: the value to keep.
///
/// # Safety
/// `position` must be readable and the list well formed.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn spatial_entry_store(_manager: u32, position: usize, key: u32, value: u16) {
    let position_view = CenterSavePosition::at(position);
    let mut found = false;
    let mut node = read_u32(G_SPATIAL_LIST) as usize;
    while node != 0 {
        let entry = read_u32(node + ENTRY_SELF) as usize;
        node = read_u32(node + ENTRY_NEXT) as usize;
        if position_view.unk_0() == read_f32(entry + ENTRY_POSITION)
            && position_view.unk_4() == read_f32(entry + ENTRY_POSITION + 4)
            && key == read_u8(entry + ENTRY_KEY) as u32
        {
            write_u16(entry + ENTRY_VALUE, value);
            found = true;
            break;
        }
    }
    if found {
        return;
    }
    let entry = platform::call1(NEW_DEFAULT, ENTRY_SIZE) as usize;
    if entry == 0 {
        return;
    }
    write_u32(entry + ENTRY_PREV, 0);
    write_u32(entry + ENTRY_NEXT, 0);
    write_u32(entry + ENTRY_SELF, entry as u32);
    platform::call2(LIST_APPEND, G_SPATIAL_LIST as u32, entry as u32);
    write_u32(entry + ENTRY_POSITION, position_view.unk_0().to_bits());
    write_u32(entry + ENTRY_POSITION + 4, position_view.unk_4().to_bits());
    write_u32(entry + ENTRY_POSITION + 8, position_view.unk_8());
    write_u8(entry + ENTRY_KEY, key as u8);
    write_u16(entry + ENTRY_VALUE, value);
}
