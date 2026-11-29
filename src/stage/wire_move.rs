//! `daWireMove_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the y axis of the `0x568`-byte wire-fence actor.
///
/// # Original
/// `FUN_807560D0`, `0x807560D0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807560d0_FUN_807560d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x568`-byte actor; y `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the countdown [`fn_80755ed0`] is non-zero, runs the sweep
/// [`fn_80755f70`] on `+0xB0`, then adds the sequence step
/// [`fn_80755f00`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the countdown gate and the two-axis updates are explicit; the C
/// drops the argument of `0x80755ED0` and the reconstruction passes `actor`.
pub unsafe fn fn_807560d0(actor: usize) {
    if fn_80755ed0(actor) != 0 {
        let value = fn_80755f70(platform::read_f32(actor + 0xB0) as f64, actor);
        platform::write_f32(actor + 0xB0, value as f32);
    }
    let step = fn_80755f00(actor);
    platform::write_f32(
        actor + 0xB0,
        (platform::read_f32(actor + 0xB0) as f64 + step) as f32,
    );
}

/// Advances the x axis of the `0x568`-byte wire-fence actor.
///
/// # Original
/// `FUN_80756160`, `0x80756160`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756160_FUN_80756160.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x568`-byte actor; x `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_807560d0`] but updates `+0xAC`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the body mirrors `FUN_807560D0` exactly.
pub unsafe fn fn_80756160(actor: usize) {
    if fn_80755ed0(actor) != 0 {
        let value = fn_80755f70(platform::read_f32(actor + 0xAC) as f64, actor);
        platform::write_f32(actor + 0xAC, value as f32);
    }
    let step = fn_80755f00(actor);
    platform::write_f32(
        actor + 0xAC,
        (platform::read_f32(actor + 0xAC) as f64 + step) as f32,
    );
}
