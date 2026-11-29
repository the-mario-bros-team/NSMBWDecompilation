//! `daDokanCannon_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts down the `180`-frame burst timer while the actor is on screen.
///
/// At `3` the animation counters are reset through [`fn_80677110`]; at `0` the
/// timer reloads to `0xB4` and [`fn_80676f30`] spawns the burst.
///
/// # Original
/// - Ghidra: `FUN_80677390` at `0x80677390` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677390_FUN_80677390.c`
///
/// # Arguments
/// * `actor` - owner; timer at `+0x630`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x630`, may call [`fn_80677110`] and [`fn_80676f30`], and
/// reloads `+0x630` with `0xB4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the countdown and both thresholds are literal; the export calls
/// `FUN_80677090()` with no argument, and the owner is `r3` in the instruction
/// stream.
pub unsafe fn fn_80677390(actor: usize) {
    if fn_80677090(actor) != 0 {
        let mut timer = platform::read_u32(actor + 0x630);
        if timer != 0 {
            timer -= 1;
            platform::write_u32(actor + 0x630, timer);
        }
        if timer == 3 {
            fn_80677110(actor);
        }
        if timer == 0 {
            platform::write_u32(actor + 0x630, 0xB4);
            fn_80676f30(actor);
        }
    }
}
