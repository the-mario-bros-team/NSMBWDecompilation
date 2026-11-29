//! `dYesNoWindow_c`: 1 function.
//!
//! Moved from `src/game/profile.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::profile::*;


// ---------------------------------------------------------------------------
// Yes/no window object lifecycle
// ---------------------------------------------------------------------------

/// Constructs the yes/no window object.
///
/// The constructor runs the `main.dol` base constructor, installs the window
/// vtable at `+0x60`, constructs the embedded `lyt` layout at `+0x70`, builds
/// four interface sub-objects at `+0x208..+0x214`, constructs the state manager
/// at `+0x220` with the `InitWait` descriptor, and finally replaces the
/// `+0x208` interface vtable with the state-manager vtable.
///
/// # Original
/// - Ghidra: `FUN_805005f0` at `0x805005F0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805005f0_FUN_805005f0.c`
/// - synthetic base: 0x80500000
/// - observed: vtable stores `0x80503470`, `0x805034F0`, `0x80503580`,
///   `0x80503520`, `0x80503538`, final `0x805034C0`; call
///   `0x8015FC90(obj+0x220, obj+0x20C, obj+0x210, 0x80503918)`.
/// - inferred: `0x8015FC90` is the state-manager constructor; it writes the
///   vtable at `+0x220` and receives the initial descriptor.
///
/// # Arguments
/// - `param_1`: storage for the object (at least `0x29B` bytes).
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Writes vtables and interface pointers throughout the object, constructs the
/// NW4R layout, and constructs the state manager. The `+0x208` word is written
/// twice: first `0x805034F0`, then `0x805034C0`.
///
/// # Safety
/// `param_1` must point to writable storage large enough for the object and the
/// `main.dol` constructors must be available.
///
/// # Confidence
/// high - every store and call is observed; the class boundary is inferred from
/// the vtable addresses.
pub unsafe fn yes_no_window_ctor(param_1: usize) -> usize {
    // observed: 0x8006C420 takes the object in r3 (main.dol base constructor,
    // confirmed in 8006c420_FUN_8006c420.c). Ghidra printed no argument here.
    call1(0x8006_C420, param_1 as u32);
    write_u32(param_1 + 0x60, crate::platform::rel(0x8050_3470));
    call1(0x800C_8950, (param_1 + 0x70) as u32);
    write_u32(param_1 + 0x208, crate::platform::rel(0x8050_34F0));
    write_u32(param_1 + 0x20c, crate::platform::rel(0x8050_3580));
    write_u32(param_1 + 0x210, crate::platform::rel(0x8050_3520));
    write_u32(param_1 + 0x214, crate::platform::rel(0x8050_3538));
    write_u32(param_1 + 0x218, param_1 as u32);
    write_u32(param_1 + 0x21c, 0);

    // inferred: 0x8015FC90 is the state-manager constructor; its extra
    // arguments are the two interface sub-objects and the initial descriptor.
    // The Ghidra main.dol export only proves that it writes a vtable.
    call4(
        0x8015_FC90,
        (param_1 + 0x220) as u32,
        (param_1 + 0x20c) as u32,
        (param_1 + 0x210) as u32,
        crate::platform::rel(0x8050_3918),
    );

    write_u8(param_1 + 0x294, 0);
    write_u32(param_1 + 0x208, crate::platform::rel(0x8050_34C0));
    param_1
}
