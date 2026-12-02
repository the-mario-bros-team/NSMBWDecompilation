//! `daEnPataMet_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Body-actor motion integrator and matrix commit.
///
/// The horizontal speed `+0xEC` is advanced by the acceleration `+0x114` and
/// clamped to the `+0xF8` limit in the direction the acceleration points.
/// The base actor step `0x8006CD40` runs, [`fn_80ae0d30`] updates contacts and
/// height, and the second matrix `+0x548` is stepped through its `+0x1C`
/// slot.
///
/// # Original
/// - Ghidra: `FUN_80ae1080` at `0x80AE1080` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1080_FUN_80ae1080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - body actor; speed `+0xEC`, limit `+0xF8`, acceleration
///   `+0x114`, holder `+0x548`.
///
/// # Side effects
/// Steps the speed, runs the base step and the contact handler, and commits the
/// matrix.
///
/// # Safety
/// `actor` must be live and the `+0x548` holder's slot `+0x1C` callable.
///
/// # Confidence
/// high - the clamp, the three calls and the slot dispatch are literal.
pub unsafe fn fn_80ae1080(actor: usize) {
    let acceleration = crate::game::layouts::DBaseActor::at(actor as usize).gravity();
    let mut speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + acceleration;
    if acceleration < read_f32(crate::platform::rel(W89_F32_ZERO_BODY)) {
        if speed < crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y() {
            speed = crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y();
        }
    } else if crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y() < speed {
        speed = crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y();
    }
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);

    call1(FN_8006CD40, actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x80AE_0D30u32), || fn_80ae0d30(actor));
    invoke_slot(actor + 0x548, 0x1C);
}


/// Releases a world-map object and optionally returns it to the allocator.
///
/// `0x8015F800(actor, 0)` always runs for a non-null object; the free call
/// `0x802B9280` only runs when the second argument is positive, which is the
/// usual `delete this` flag.
///
/// # Original
/// - Ghidra: `FUN_80ae1430` at `0x80AE1430` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1430_FUN_80ae1430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - `this` pointer; may be null.
/// * `free` - non-zero to return the block to the allocator.
///
/// # Returns
/// The `object` pointer, as the C++ ABI expects.
///
/// # Side effects
/// Releases sub-objects and may free the block.
///
/// # Safety
/// `object` must be null or the live object built by [`fn_80ae15b0`].
///
/// # Confidence
/// high - both calls, the null guard and the return are literal.
pub unsafe fn fn_80ae1430(object: usize, free: i32) -> usize {
    if object != 0 {
        call2(0x8015_F800, object as u32, 0);
        if free > 0 {
            call1(0x802B_9280, object as u32);
        }
    }
    object
}

/// 48-byte deleting-destructor forwarder: `0x802DCBFC(free, free, this)`.
///
/// # Original
/// - Ghidra: `FUN_80ae1550` at `0x80AE1550` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1550_FUN_80ae1550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word, duplicated in both argument slots by the
///   original compiler output.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of the `0xAB0`-byte class.
///
/// # Confidence
/// high - the three-argument forward is the whole function.
pub unsafe fn fn_80ae1550(actor: usize, free: u32) {
    interface_call(actor as usize, free, 0x18);
}

/// Second 48-byte deleting-destructor forwarder, identical to
/// [`fn_80ae1550`].
///
/// # Original
/// - Ghidra: `FUN_80ae1580` at `0x80AE1580` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1580_FUN_80ae1580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of the `0xAB0`-byte class.
///
/// # Confidence
/// high - byte-for-byte the same call as `0x80AE1550`.
pub unsafe fn fn_80ae1580(actor: usize, free: u32) {
    interface_call(actor as usize, free, 0x24);
}
