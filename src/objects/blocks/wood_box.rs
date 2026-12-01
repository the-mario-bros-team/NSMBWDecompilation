//! `daEnWoodBox_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Clears the velocity triple and arms the first `+0x738` contact step.
///
/// # Original
/// - Ghidra: `FUN_80b29910` at `0x80B29910` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29910_FUN_80b29910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x738` gates the arming path.
///
/// # Side effects
/// Writes `0.0` to `+0xE8`, `+0xEC` and `+0xF0`, clears `+0x724`, then either
/// probes `+0x1EC` and arms `+0x710 = 0xC1`/`+0x728 = 1`, or clears `+0x728`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - every store and both guards are literal; the `0x80072BC0` probe is
/// inferred from its use in [`fn_80b297a0`].
pub unsafe fn fn_80b29910(this: usize) {
    let zero = platform::read_u32(crate::platform::rel(W137_DAT_80B32CE0));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    platform::write_u32(this + 0x724, 0);
    if platform::read_u32(this + 0x738) == 0 {
        if call1(W137_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
            platform::write_u32(this + 0x724, 1);
        }
        platform::write_u32(this + 0x710, 0xC1);
        platform::write_u32(this + 0x728, 1);
    } else {
        platform::write_u32(this + 0x728, 0);
    }
}

/// Per-frame step of the `+0x734` rotation actor.
///
/// # Original
/// - Ghidra: `FUN_80b299a0` at `0x80B299A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b299a0_FUN_80b299a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor.
///
/// # Side effects
/// Moves `+0x704` into `+0xE8`, clears `+0x704`, calls `0x800955F0(this)`,
/// clears `+0xE8` again, then runs [`fn_80b297a0`] and [`fn_80b29450`].
///
/// # Safety
/// `this` must be live and the two sibling steps callable.
///
/// # Confidence
/// medium - the two copies and both clears are literal; `0x8006CDE0` is a
/// `main.dol` `+0xEC` ramp and takes `this`, read from its own export.
pub unsafe fn fn_80b299a0(this: usize) {
    let _ = call1(W137_FN_8006CDE0, this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(this + 0x704));
    write_f32(this + 0x704, read_f32(crate::platform::rel(W137_DAT_80B32CE0)));
    let _ = call1(W137_FN_800955F0, this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W137_DAT_80B32CE0)));
    fn_80b297a0(this);
    fn_80b29450(this);
}
