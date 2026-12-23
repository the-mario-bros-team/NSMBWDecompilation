//! `dSimpleCapture_c`: 1 function.
//!
//! Moved from `src/game/actor.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecDSimpleCaptureConstructThis};
use crate::game::layouts::DSimpleCapture;
use crate::game::actor::*;


/// Constructs an object of the class whose vtable is `0x802FF690`.
///
/// The body is the standard CodeWarrior constructor sequence: run the base
/// constructor, overwrite the vtable, clear one trailing word. The class name
/// is not recovered, and the layout is *not* proven to be the intrusive-list
/// header used by the preceding functions.
///
/// # Original
/// - Ghidra: `FUN_80014970` at `0x80014970` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014970_FUN_80014970.c`
///
/// # Arguments
/// * `this` - object to construct.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8016A010(this)`, then stores the vtable `0x802FF690` at `+0x00`
/// and clears the word at `+0x08`. (The base constructor already clears
/// `+0x04`.)
///
/// # Safety
/// `this` must be writable through `+0x08`.
///
/// # Confidence
/// high for the stores; low for the class identity (no RTTI name and no
/// caller in main.dol).
pub unsafe fn d_simple_capture_construct(this: usize) -> usize {
    // observed 0x80014984: Ghidra prints no argument, but r3 is still `this`.
    let _ = call1(FN_8016A010, this as u32);
    RecDSimpleCaptureConstructThis::at(this).set_unk_0_by_1(DSimpleCapture::OFFSET_VPTR, VTABLE_802FF690);
    DSimpleCapture::at(this).set_unk_08(0);
    this
}
