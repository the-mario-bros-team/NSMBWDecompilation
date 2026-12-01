//! `daEndingMain_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Ticks the `daYoshiEgg_c` exit timer and dispatches when it reaches zero.
///
/// Decrements `+0x3FC` when non-zero. At exactly 8 it calls `0x800B5150`; at
/// zero it dispatches state `0x808332A0` through the interface at `+0x394`.
///
/// # Original
/// `FUN_807A5B20`, `0x807A5B20`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5b20_FUN_807a5b20.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daYoshiEgg_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC`, calls `0x800B5150`, and may dispatch through `+0x394`.
///
/// # Safety
/// `actor` and the interface at `+0x394` must be live.
///
/// # Confidence
/// high - both timer comparisons and the dispatch descriptor are explicit.
pub unsafe fn fn_807a5b20(actor: usize) {
    if platform::read_u32(actor + 0x3FC) != 0 {
        platform::write_u32(
            actor + 0x3FC,
            platform::read_u32(actor + 0x3FC) - 1,
        );
    }
    if platform::read_u32(actor + 0x3FC) == 8 {
        platform::call0(0x800B_5150);
    }
    if platform::read_u32(actor + 0x3FC) == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_32A0));
    }
}

/// Advances the `daYoshiEgg_c` rotation and counts completed turns.
///
/// Adds the angular step at `+0xEC` to the accumulator at `+0x3F0`. When the
/// accumulator reaches the full-turn constant at `0x807D0540`, it wraps by
/// subtracting that constant, calls the untranslated spawn-record tick
/// `0x807A58E0` with `actor`, increments the turn counter at `+0x404`, and
/// dispatches state `0x808332E0` once the target at `+0x400` is reached.
///
/// # Original
/// `FUN_807A5BC0`, `0x807A5BC0`, 140 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5bc0_FUN_807a5bc0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daYoshiEgg_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3F0`, `+0x404`; calls `0x807A58E0`; may dispatch through
/// `+0x394`.
///
/// # Safety
/// `actor`, its interface at `+0x394` and the untranslated `0x807A58E0` must
/// be valid.
///
/// # Confidence
/// high - the arithmetic, wrap constant and counter are explicit. The C prints
/// `FUN_807a58e0()` without arguments, but that body clearly consumes `r3`, so
/// the Rust passes `actor`.
pub unsafe fn fn_807a5bc0(actor: usize) {
    let full_turn = platform::read_f32(crate::platform::rel(0x807D_0540));
    let mut angle = platform::read_f32(actor + 0x3F0)
        + platform::read_f32(actor + 0xEC);
    platform::write_f32(actor + 0x3F0, angle);

    if full_turn <= angle {
        angle -= full_turn;
        platform::write_f32(actor + 0x3F0, angle);

        // unknown: 0x807A58E0 is the untranslated spawn-record tick; Ghidra
        // drops its `this` argument.
        abi_call1!(crate::platform::rel(0x807A_58E0), actor);

        let count = platform::read_i32(actor + 0x404) + 1;
        platform::write_u32(actor + 0x404, count as u32);
        if platform::read_i32(actor + 0x400) <= count {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_32E0));
        }
    }
}

/// Counts down the hint screen's display timer and opens the exit dialog.
///
/// The word at `+0x3FC` is decremented while non-zero. Once it reaches zero the
/// function plays sound `(8, 3, 2, 1)`, raises the `+0x40C` exit flag and
/// forwards the interface descriptor `0x8083_3360` to the view object at
/// `+0x394`.
///
/// # Original
/// - Ghidra: `FUN_807a5cc0` at `0x807A5CC0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a5cc0_FUN_807a5cc0.c`
///
/// # Arguments
/// * `this` - hint screen object; timer `+0x3FC`, exit flag `+0x40C`,
///   interface view `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC` and `+0x40C`, calls `0x8010_2260(8, 3, 2, 1)` and the
/// virtual slot `+0x18` of the view at `+0x394`.
///
/// # Safety
/// `this` must be a live screen and its view's vtable must hold a valid
/// function at `+0x18`.
///
/// # Confidence
/// high - the guarded decrement, the four sound arguments, the flag store and
/// the vtable slot are all literal in the raw words.
pub unsafe fn fn_807a5cc0(this: usize) {
    if crate::game::layouts::DaEndingMain::at(this as usize).unk_3fc() != 0 {
        crate::game::layouts::DaEndingMain::at(this as usize).set_unk_3fc(crate::game::layouts::DaEndingMain::at(this as usize).unk_3fc() - 1);
    }
    if crate::game::layouts::DaEndingMain::at(this as usize).unk_3fc() == 0 {
        abi_call4!(0x8010_2260, 8, 3, 2, 1);
        crate::game::layouts::DaEndingMain::at(this as usize).set_unk_40c(1);
        let vtable = platform::read_u32(this + 0x394) as usize;
        abi_call2!(ptr_at(vtable + 0x18), this + 0x394, crate::platform::rel(0x8083_3360u32));
    }
}
