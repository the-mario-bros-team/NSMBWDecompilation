//! `daEnBossCastleLarry_c`: 3 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Two-state landing handler: per-frame model update, a downward-speed test
/// that reverses the vertical velocity and plays clip `0x523`, then a final
/// ground call.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c05d80`, address `0x80C05D80`, size 300 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c05d80_FUN_80c05d80.c`.
///
/// # Arguments
/// * `actor` - boss actor with the model at `+0x604`, the animation block at
///   `+0x6AC`, the class vtable at `+0x60`, the animation controller at
///   `+0x544` and the state counter at `+0x360`.
///
/// # Side effects
/// State 1 (when `+0xEC` is below `0x80C572D8` and the ground probe
/// `0x80072BC0(+0x1EC)` is non-zero): scales `+0xEC` by `-0x80C5A274`, writes
/// the gravity constant `0x80C5A278` to `+0x114`, clears `+0x274`, calls the
/// `+0x550` slot with that constant as `f64`, plays clip `0x523`, state -> 2.
/// State 2 calls `0x80064F50(actor, 0)`.
///
/// # Safety
/// All offsets must be valid and the vtable slots must accept the argument
/// shapes printed by the export.
///
/// # Confidence
/// medium - stores, branch order and constants are exact; the `+0x550` slot
/// takes an `f64` first argument and is modelled with
/// [`vcall_f64_1`].
pub unsafe fn fn_80c05d80(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    vcall1(actor + 0x6AC, 0x14, (actor + 0x6AC) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    vcall1(actor + 0x60, 0x54C, actor as u32);

    let state = crate::game::layouts::DActor::at(actor as usize).action_state() as i32;
    if state == 1 {
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x80C5_72D8))
            && platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0
        {
            let impulse = platform::read_f32(crate::platform::rel(0x80C5_7310)) as f64;
            let velocity = platform::read_f32(crate::platform::rel(0x80C5_A274)) * -crate::game::layouts::DBaseActor::at(actor as usize).speed().y();
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(velocity);
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_A278))));
            crate::game::layouts::DActor::at(actor as usize).bc().set_unk_88(0);
            vcall_f64_1(actor + 0x60, 0x550, impulse, actor as u32);
            vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x523, 0);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
    } else if state == 2 {
        platform::call2(0x8006_4F50, actor as u32, 0);
    }
}

/// Linearly interpolates between two floats with the `0..1` clamp points.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c05cb0`, address `0x80C05CB0`, size 72 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c05cb0_FUN_80c05cb0.c`.
///
/// # Arguments
/// * `t` - interpolation factor.
/// * `low` - pointer to the value used when `t < 0`.
/// * `high` - pointer to the value used when `t > 1`.
///
/// # Returns
/// `low`, `high`, or the single-precision interpolation
/// `low + (t * (high - low))`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `low` and `high` must point to readable `f32` values.
///
/// # Confidence
/// high - the two thresholds and the interpolation are literal.
pub unsafe fn fn_80c05cb0(t: f64, low: usize, high: usize) -> f64 {
    if t < platform::read_f32(crate::platform::rel(0x80C5_72D8)) as f64 {
        return platform::read_f32(low) as f64;
    }
    if (platform::read_f32(crate::platform::rel(0x80C5_7310)) as f64) < t {
        return platform::read_f32(high) as f64;
    }
    (platform::read_f32(low)
        + (t * (platform::read_f32(high) - platform::read_f32(low)) as f64) as f32) as f64
}

// ---------------------------------------------------------------------------
// Wave 22 - factories, route/phase helpers, collision probe and chain utilities
// (0x80C05380..0x80C56EC0)
// ---------------------------------------------------------------------------

/// Runs the base effect teardown and releases the sub-object at `+0x148`.
///
/// `0x800AE420` performs the shared effect teardown and `0x8008C380` releases
/// the embedded object whose first byte is at `+0x148`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c05380`, address `0x80C05380`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c05380_FUN_80c05380.c`.
///
/// # Arguments
/// * `this` - owner of the embedded object at `+0x148`.
///
/// # Side effects
/// Two calls; the second releases the sub-object.
///
/// # Safety
/// `this + 0x148` must be a live embedded object.
///
/// # Confidence
/// high - both call targets and the offset are literal; the same pair is used
/// by the already-translated wave-12 effect teardowns.
pub unsafe fn fn_80c05380(this: usize) {
    platform::call1(0x800A_E420, this as u32);
    platform::call1(0x8008_C380, (this + 0x148) as u32);
}
