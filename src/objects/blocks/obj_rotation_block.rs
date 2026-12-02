//! `daEnObjRotationBlock_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Retargets the actor and re-enters the follow state.
///
/// [`fn_80ad8790`] is called to find a player; when it returns non-zero the
/// target link is written by [`fn_80ad8820`] and the class state switches
/// through virtual slot `+0xD4` to the name word `0x80B767C8`.
///
/// # Original
/// - Ghidra: `FUN_80ad8a60` at `0x80AD8A60` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8a60_FUN_80ad8a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor being retargeted.
///
/// # Side effects
/// Writes the target block and may change state.
///
/// # Safety
/// The class vtable and the target search must be valid.
///
/// # Confidence
/// medium - the search argument is `// inferred:` from the live register, as
/// at the identical coin entry `0x80A42BC0`; the rest of the flow is explicit.
pub unsafe fn fn_80ad8a60(this: usize) {
    // inferred: Ghidra prints no argument for the search, but the actor is
    // still live in r3.
    let target = crate::platform::in_frame(crate::platform::rel(0x80AD_8790u32), || fn_80ad8790(this));
    if target != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80AD_8820u32), || fn_80ad8820(this, target));
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B767C8),
        );
    }
}


/// Deleting-destructor copy of the `0x640`-byte ben actor.
///
/// # Original
/// - Ghidra: `FUN_80ad8e90` at `0x80AD8E90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8e90_FUN_80ad8e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy; may be null.
/// - `flags` - when positive the storage is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base destructor and, for `flags > 0`, frees the object.
///
/// # Safety
/// `this` must be null or a live ben actor.
///
/// # Confidence
/// high - identical statement sequence to [`fn_80ad6200`].
pub unsafe fn fn_80ad8e90(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(EN80_FN_8015F800, this as u32, 0);
        if flags > 0 {
            call1(EN80_FN_802B9280, this as u32);
        }
    }
    this
}

/// First 48-byte forwarder in front of the ben constructor.
///
/// # Original
/// - Ghidra: `FUN_80ad8fb0` at `0x80AD8FB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8fb0_FUN_80ad8fb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the hidden `r12` this-adjust is not
/// modelled.
pub unsafe fn fn_80ad8fb0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x18);
}

/// Second copy of the ben forwarder.
///
/// # Original
/// - Ghidra: `FUN_80ad8fe0` at `0x80AD8FE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8fe0_FUN_80ad8fe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`fn_80ad8fb0`].
pub unsafe fn fn_80ad8fe0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x24);
}
