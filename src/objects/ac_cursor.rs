//! `dAcCursor_c`: 2 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::{DAcCursor};
use crate::game::layouts::{DAcCursorPosition};


/// Stores the address of one `0x98`-byte slot into `+0x604`.
///
/// # Original
/// - Ghidra: `FUN_8010F7A0` at `0x8010F7A0` (20 bytes)
/// - Symbol: `dAcCursor_c::setLyt( dAcCursor_c::Lyt_e )`
/// - Evidence: `work/ghidra/main-gb/export/8010f7a0_FUN_8010f7a0.c`
///
/// # Arguments
/// * `object` - record whose `+0x604` receives the slot address.
/// * `index` - slot index; the slot base is `object + 0x144` and the stride is
///   `0x98`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one word at `+0x604`.
///
/// # Safety
/// `object` must be live for the computed slot address to be meaningful.
///
/// # Confidence
/// high - one multiply, one add and one store, all literal.
pub unsafe fn set_lyt(object: usize, index: u32) {
    DAcCursor::at(object).set_unk_604((object + index as usize * 0x98 + 0x144) as u32);
}

/// Tracks whether the pad position stays inside the warning window.
///
/// The byte at `r13-0x5394` is the current warning level: it holds `0xFF`
/// while the pad is inside the limits, and decays by ten (or resets to zero)
/// when the pad leaves them. A change of level refreshes the two sub-objects
/// at `+0x144` and `+0x1DC` through `0x80006870`.
///
/// # Original
/// - Ghidra: `FUN_8010F600` at `0x8010F600` (300 bytes)
/// - Symbol: `dAcCursor_c::execute( void )`
/// - Evidence: `work/ghidra/main-gb/export/8010f600_FUN_8010f600.c`
///
/// # Arguments
/// * `object` - warning overlay with the two refreshed sub-objects.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Writes `r13-0x5394`, `r13-0x5390`, `r13-0x538C` and optionally refreshes
/// two sub-objects.
///
/// # Safety
/// `object` must be live; the SDA pointers and `0x802BC8F0` must be readable.
///
/// # Confidence
/// medium - the branch ladder and every store are literal; the SDA roles are
/// inferred from the surrounding warning code.
pub unsafe fn execute_8010f600(object: usize) -> u32 {
    let previous = platform::read_u8(W103_SDA_5394) as i8;
    let pads = platform::call1(
        W103_FUN_802BC8F0,
        platform::read_u32(W103_SDA_5218),
    ) as i32;
    let mut outside = pads < 1;
    if !outside {
        let position = platform::read_u32(W103_SDA_7A08) as usize;
        let width = DAcCursorPosition::at(position).unk_8();
        let height = DAcCursorPosition::at(position).unk_c();
        outside = read_f32(W103_R2_5D24) < height
            || height < read_f32(W103_R2_5D28)
            || read_f32(W103_R2_5D2C) < width
            || width < read_f32(W103_R2_5D30);
        write_f32(W103_SDA_5390, width);
        write_f32(W103_SDA_538C, height);
    }
    if outside {
        let level = platform::read_u8(W103_SDA_5394);
        if level != 0 {
            if level < 0xB {
                platform::write_u8(W103_SDA_5394, 0);
            } else {
                platform::write_u8(W103_SDA_5394, level - 10);
            }
        }
    } else {
        platform::write_u8(W103_SDA_5394, 0xFF);
    }
    if previous != platform::read_u8(W103_SDA_5394) as i8 {
        platform::call2(W103_FUN_80006870, (object + 0x144) as u32, platform::read_u8(W103_SDA_5394) as u32);
        platform::call2(
            W103_FUN_80006870,
            (object + 0x1DC) as u32,
            platform::read_u8(W103_SDA_5394) as u32,
        );
    }
    1
}
