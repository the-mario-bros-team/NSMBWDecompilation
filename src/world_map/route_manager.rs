//! `dWmRouteManager_c`: the walker along a world-map route, 4 functions.
//!
//! Start at [`d_wm_route_manager_update_end_pos`] (its first function). The fields are typed by the
//! [`DWmRouteManager`] view of guest memory
//! (`layouts/worldmap/dWmRouteManager_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::{DWmRouteManager};


/// Copies three consecutive 32-bit words from `src` into `dst + 0x1C`.
///
/// The source reads happen in the order `src[1]`, `src[2]`, `src[0]`, matching
/// the Ghidra temporary order. This matters if source and destination overlap.
///
/// # Original
/// - Ghidra: `FUN_80103D90` at `0x80103D90` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103d90_FUN_80103d90.c`
///
/// # Arguments
/// - `dst`: destination object base.
/// - `src`: source vector of three 32-bit words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `dst + 0x1C`, `+0x20` and `+0x24`.
///
/// # Safety
/// `src..src+12` must be readable and the three destination words writable.
///
/// # Confidence
/// high - three loads and three stores, order preserved.
pub unsafe fn d_wm_route_manager_update_end_pos(dst: usize, src: usize) {
    let route = DWmRouteManager::at(dst);
    let y = platform::read_u32(src + 4);
    let z = platform::read_u32(src + 8);
    let x = platform::read_u32(src);
    route.set_unk_1c(x);
    route.set_unk_20(y);
    route.set_unk_24(z);
}

/// Resets three motion fields to `0.0`, `0.0` and `9999.0`.
///
/// Writes the raw r2 constant words to `+0x28`, `+0x2C` and `+0x34`. The first
/// two are both `0.0f`; the third is `9999.0f`.
///
/// `// inferred:` a per-object motion reset, because neighbouring functions
/// `0x80103840` and `0x80103B40` treat `+0x28`, `+0x2C` and `+0x34` as floats.
///
/// # Original
/// - Ghidra: `FUN_80103E20` at `0x80103E20` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103e20_FUN_80103e20.c`
///
/// # Arguments
/// - `param_1`: mutable object address.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x28`, `+0x2C` and `+0x34`.
///
/// # Safety
/// The object must be writable for at least `0x38` bytes.
///
/// # Confidence
/// high - three constant copies; both r2 values are resolved.
pub unsafe fn d_wm_route_manager_reset_route(param_1: usize) {
    let route = DWmRouteManager::at(param_1);
    // observed: one load of 0.0 is reused for both +0x28 and +0x2C.
    let zero = platform::read_u32(R2_5EB8_ZERO);
    route.set_unk_28(f32::from_bits(zero));
    route.set_unk_2c(f32::from_bits(zero));
    route.set_unk_34(f32::from_bits(platform::read_u32(R2_5EA4_9999)));
}

/// Advances a damped/zoomed motion value.
///
/// Reads the distance from [`wm_effect_weight`] (`0x80103D30`) and compares it
/// with the current `+0x2C` value after subtracting from the limit at `+0x18`.
/// When inside the limit the function adjusts the rate at `+0x34` from the
/// signed `+0x14` counter, clamps the position at `+0x28` to `0.05`, and sets
/// the `+0x30` flag. Otherwise it moves by `+0x0C` and clamps to `+0x10`.
/// Finally it advances `+0x2C` by the new position, clamps to
/// `distance - 0.01`, and stores `9999.0` in the rate when the clamp fires.
///
/// # Original
/// - Ghidra: `FUN_80103B40` at `0x80103B40` (320 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103b40_FUN_80103b40.c`
///
/// # Arguments
/// * `record` - motion record. Fields: `+0x0C`/`+0x10` (f32 move/clamp),
///   `+0x14` (u32 counter), `+0x18` (f32 limit), `+0x28`/`+0x2C` (f32
///   position), `+0x30` (u8 flag), `+0x34` (f32 rate).
///
/// # Returns
/// `true` when the final `+0x2C` clamp fired.
///
/// # Side effects
/// Writes `+0x28`, `+0x2C`, `+0x30` and `+0x34`; calls `0x80103D30`.
///
/// # Safety
/// `record` must be readable/writable for `0x38` bytes and its `+0x04`
/// pointer (consumed by [`wm_effect_weight`]) must be valid.
///
/// # Confidence
/// high for the arithmetic and clamps; medium for the "damped zoom" role.
pub unsafe fn wm_effect_motion_step(record: usize) -> bool {
    let route = DWmRouteManager::at(record);
    let distance =
        crate::game::bases::call_u32x2_f64(0x8010_3D30, record as u32, (record + 0x1C) as u32);
    let limit = route.unk_18();
    let old_position = route.unk_2c();
    if !(((distance - old_position as f64) as f32) > limit) {
        if 0.0f32 < route.unk_34() {
            let counter = route.unk_14();
            let position = route.unk_28();
            // observed: the 0x43300000 double-bias pattern converts the
            // unsigned counter to `(counter as i32) as f64`.
            let counter_signed = counter as i32 as f32;
            let product = counter.wrapping_mul(1u32.wrapping_sub(counter));
            let product_signed = product as i32 as f32;
            let numerator = (-2.0f32 * limit + 2.0f32 * position * counter_signed) - position;
            route.set_unk_34(numerator / product_signed);
        }
        let moved = route.unk_28() + route.unk_34();
        route.set_unk_28(moved);
        if moved < 0.05f32 {
            route.set_unk_28(0.05f32);
        }
        route.set_unk_30(1);
    } else {
        let moved = route.unk_28() + route.unk_c();
        route.set_unk_28(moved);
        let clamp = route.unk_10();
        if clamp < moved {
            route.set_unk_28(clamp);
        }
        route.set_unk_30(0);
    }
    let target = (distance - 0.01f32 as f64) as f32;
    let moved = route.unk_2c() + route.unk_28();
    route.set_unk_2c(moved);
    if target < moved {
        route.set_unk_2c(target);
        route.set_unk_34(9999.0f32);
    }
    target < moved
}

/// Forwards a record's vector pointer to the shared weight scan.
///
/// Ghidra shows one argument at `0x80106C70`, but that function requires a
/// second pointer. The caller `0x80103B40` passes `record + 0x1C`, so the
/// second parameter is reconstructed from the call site.
///
/// # Original
/// - Ghidra: `FUN_80103D30` at `0x80103D30` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80103d30_FUN_80103d30.c`
///
/// # Arguments
/// * `record` - object whose `+0x04` word points at the weight/vector record.
/// * `query` - address of the 3-float query vector.
///
/// # Returns
/// Result of [`d_wm_spline_get_length_to`].
///
/// # Side effects
/// None beyond the callee.
///
/// # Safety
/// `record + 0x04` must be a valid pointer and `query` must point at three
/// readable floats.
///
/// # Confidence
/// medium - the second argument is inferred from the only caller.
pub unsafe fn wm_effect_weight(record: usize, query: usize) -> f64 {
    let route = DWmRouteManager::at(record);
    crate::game::bases::call_u32x2_f64(0x8010_6C70, route.unk_4() as u32, query as u32)
}
