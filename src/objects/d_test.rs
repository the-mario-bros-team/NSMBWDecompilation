//! `daDTest_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DBgParameter};


/// Returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807c5b00` at `0x807C5B00` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c5b00_FUN_807c5b00.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body performs no memory access.
///
/// # Confidence
/// high - `li r3,1` and `blr`.
pub unsafe fn return_1_807c5b00() -> u32 {
    1
}

/// Rebuilds the panel transform from the offset position and the three stored
/// angles.
///
/// # Original
/// - Ghidra: `FUN_807c5b10` at `0x807C5B10` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c5b10_FUN_807c5b10.c`
/// - Raw words: `addi r4,r4,19760` (`0x80834D30`) feeds `lfs 0x10/0x14/0x18` =
///   the `0x80834D40/44/48` BSS offsets; `ec61002a`, `ec42002a`, `ec21002a`
///   are the three `fadds` against `+0xAC/+0xB0/+0xB4`; `addi r3,r3,124` +
///   `bl 0x801C0BD0` is `MTXTrans(this+0x7C, x, y, z)`; the three `lha`/
///   `sth`/`lhz` round trips feed `bl 0x8016EF50`.
/// - Note: the Ghidra C stops after the `0x8016EF50` call, but the raw words
///   `0x807C5BA8..0x807C5BF0` still belong to the 248-byte body (the epilogue
///   at `0x807C5BF4` restores this frame) and are executed on return.
///
/// # Arguments
/// * `this` - panel actor: position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Translates and rotates `+0x7C` via `0x801C0BD0` and `0x8016EF50`; the tail
/// loads the global at `0x80429E00` and the constants `0.5`/`1000.0`.
///
/// # Safety
/// `this` must be a live panel actor; `0x80429E00` may be null (checked).
///
/// # Confidence
/// high for the transform; the `0x807C5BA8` tail is `medium` because Ghidra
/// dropped it as unreachable (it treats `0x8016EF50` as non-returning) - the
/// arithmetic is kept verbatim but its results land in stack slots that
/// nothing reads afterwards.
pub unsafe fn rebuild_panel_transform_807c5b10(this: usize) {
    let x = DBaseActor::at(this).pos().x() + platform::read_f32(crate::platform::rel(0x8083_4D40));
    let y = DBaseActor::at(this).pos().y() + platform::read_f32(crate::platform::rel(0x8083_4D44));
    let z = DBaseActor::at(this).pos().z() + platform::read_f32(crate::platform::rel(0x8083_4D48));
    call_f32x3_u32(0x801C_0BD0, x, y, z, (this + DBaseActor::OFFSET_MATRIX) as u32);

    let mut angle_x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_z = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_x[0] = DBaseActor::at(this).angle().x() as u16;
    angle_y[0] = DBaseActor::at(this).angle().y() as u16;
    angle_z[0] = DBaseActor::at(this).angle().z() as u16;
    abi_call4!(
        0x8016_EF50,
        this + DBaseActor::OFFSET_MATRIX,
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32
    );

    // observed: the tail scales four floats of the object at `0x80429E00` and
    // writes them into `r1+0x30/+0x34/+0x20`, which nothing reads before the
    // epilogue; only the four loads are observable.
    let object = platform::read_u32(0x8042_9E00) as usize;
    if object != 0 {
        let half = platform::read_f32(crate::platform::rel(0x807D_0BB8)); // 0.5
        let _y = half * DBgParameter::at(object).width() + DBgParameter::at(object).x();
        let _z = DBgParameter::at(object).y() - half * DBgParameter::at(object).height();
        let _scale = platform::read_f32(crate::platform::rel(0x807D_0BBC)); // 1000.0
    }
}
