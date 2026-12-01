//! `daEnCoinJugem_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Emits the `Wm_ob_coin` effect and runs the four-stage teardown of the actor.
///
/// # Original
/// - Ghidra: `FUN_80a442d0` at `0x80A442D0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a442d0_FUN_80a442d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the retiring actor; `+0x534` is the collision block, `+0x8D0` the
///   effect emitter whose slot `+0xA0` is dispatched.
///
/// # Side effects
/// Refreshes the collision block, runs the two shared steps, spawns the coin
/// effect at `y + 8.0` when bit 0 of `0x80027B00` is clear, then runs the three
/// teardown steps and releases the collision block.
///
/// # Safety
/// The actor, its `+0x534` block and its `+0x8D0` emitter must be live.
///
/// # Confidence
/// high - the gate bit, the three position components, the effect name, the
/// `+0xA0` slot and the five tail calls are literal.
pub unsafe fn fn_80a442d0(this: usize) {
    let _ = call1(W134_FN_8007F950, (this + 0x534) as u32);
    let _ = call1(W134_FN_8006CDE0, this as u32);
    let _ = call1(W134_FN_800955F0, this as u32);

    let gate = call4_f64(
        W134_FN_80027B00,
        read_f32(crate::platform::rel(W134_DAT_80B2C728)) as f64,
        this as u32,
        0,
        0,
    );
    // observed: `rlwinm r0,r3,0,31,31` + `bne` is the bit-0 test.
    if (gate & 1) == 0 {
        let mut pos = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(W134_DAT_80B2C72C)),
            crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
        ]);
        let emit =
            platform::read_u32(platform::read_u32(this + 0x8D0) as usize + 0xA0) as usize;
        let _ = call6(
            emit,
            (this + 0x8D0) as u32,
            crate::platform::rel(W134_STR_WM_OB_COIN),
            0,
            pos.as_mut_ptr() as u32,
            0,
            0,
        );
    }

    let _ = call1(W134_FN_80027A60, this as u32);
    let _ = call1(W134_FN_80036A70, this as u32);
    let _ = call1(W134_FN_80027D70, this as u32);
    let _ = call1(W134_FN_8007FDA0, (this + 0x534) as u32);
}
