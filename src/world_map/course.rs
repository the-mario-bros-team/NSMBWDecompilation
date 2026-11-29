//! `daWmCourse_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `cobCourse` door object.
///
/// # Original
/// - Ghidra: `FUN_807605C0` at `0x807605C0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807605c0_FUN_807605c0.c`
///
/// # Arguments
/// - `door`: storage for the object; the caller allocates it.
///
/// # Returns
/// `door`.
///
/// # Side effects
/// Runs the base actor constructor (`0x800F5FD0`), installs the class vtable
/// `0x808150A0` at `+0x60`, sets the class id `+0x184` to `-1`, initialises the
/// `0x20`-byte holder at `+0x188`, the animated part at `+0x1A8`, the
/// three-element `0x2C` array at `+0x1B4` (`0x802DC9A0`) and clears `+0x244`.
///
/// # Safety
/// `door` must point to at least `0x248` writable bytes.
///
/// # Confidence
/// high - the vtable, both sizes and every store are literal.
pub unsafe fn fn_807605c0(door: usize) -> usize {
    abi_call1!(0x800F_5FD0, door);
    platform::write_u32(door + 0x184, 0xFFFF_FFFF);
    platform::write_u32(door + 0x60, crate::platform::rel(0x8081_50A0));
    abi_call1!(0x8006_9020, door + 0x188);
    platform::write_u32(door + 0x1A4, 0);
    abi_call1!(0x8016_A2F0, door + 0x1A8);
    // unknown: 0x802DC9A0 builds an inline array of three 0x2C-byte animation
    // slots at +0x1B4 with the constructor/destructor pair given.
    abi_call5!(
        0x802D_C9A0,
        door + 0x1B4,
        crate::platform::rel(0x806F_3080u32),
        0x8016_5E70,
        0x2C,
        3
    );
    platform::write_u32(door + 0x244, 0);
    door
}
