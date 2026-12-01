//! `daEnWanPile_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Steps the actor down a per-countdown height ramp.
///
/// `0x8006CD40` runs first. The target height is
/// `+0x560 - 16.0 * (3 - +0x568)`; when the actor's `+0xB0` is already at or
/// below it, `+0xB0` is snapped to the target and either the spawn latch path
/// runs (`+0x568 < 1`, ending with `0x80064D10(actor, 1)`) or the
/// `0x80B794B8` state is entered.
///
/// The export spells the countdown conversion as
/// `CONCAT44(0x43300000, (3 - x) ^ 0x80000000) - DAT_80b32770`, which is the
/// usual unsigned-int-to-double idiom (`DAT_80b32770` holds the `2^52`
/// bias); the subtraction is therefore simply `3 - x`.
///
/// # Original
/// - Ghidra: `FUN_80b20550` at `0x80B20550` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b20550_FUN_80b20550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Side effects
/// May write `actor + 0xB0`, spawn the effect, switch state or end the actor.
///
/// # Safety
/// `actor` must be live; `0x8006CD40` and the two helper calls must be
/// callable.
///
/// # Confidence
/// medium - the ramp arithmetic and both branches are literal; the role of
/// `0x8006CD40` is `// unknown:`.
pub unsafe fn fn_80b20550(actor: usize) {
    call1(FN_8006CD40, actor as u32);
    let countdown = (3 - platform::read_i32(actor + 0x568)) as f32;
    let target = read_f32(actor + 0x560) - read_f32(crate::platform::rel(W79_F32_80B3274C)) * countdown;
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= target {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(target);
        if platform::read_i32(actor + 0x568) < 1 {
            fn_80b20450(actor);
            fn_80b204a0(actor);
            call2(FN_80064D10, actor as u32, 1);
        } else {
            switch_state(actor, crate::platform::rel(W79_DESC_80B794B8));
        }
    }
}
