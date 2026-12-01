//! `daEnPataMet_c`: 1 function.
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
/// height, and the second matrix `+0x588` is stepped through its `+0x1C`
/// slot.
///
/// # Original
/// - Ghidra: `FUN_80ae1080` at `0x80AE1080` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1080_FUN_80ae1080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - body actor; speed `+0xEC`, limit `+0xF8`, acceleration
///   `+0x114`, holder `+0x588`.
///
/// # Side effects
/// Steps the speed, runs the base step and the contact handler, and commits the
/// matrix.
///
/// # Safety
/// `actor` must be live and the `+0x588` holder's slot `+0x1C` callable.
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
    fn_80ae0d30(actor);
    invoke_slot(actor + 0x588, 0x1C);
}
