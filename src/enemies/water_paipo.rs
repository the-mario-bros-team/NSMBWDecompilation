//! `daEnWaterPaipo_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Clamps the actor's height to the scene floor and enters `0x80B795F8`.
///
/// `0x8006CDE0()` and `0x800955F0(actor)` run first. The floor is read from the
/// scene global `0x80429DD0` at `+0x8FEC4`; when the actor's `+0xB0` is below
/// it, `+0xB0` is snapped to the floor and the state switches.
///
/// # Original
/// - Ghidra: `FUN_80b22680` at `0x80B22680` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22680_FUN_80b22680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x600`-byte `waterbubble` actor.
///
/// # Side effects
/// May write `actor + 0xB0` and switch the class state.
///
/// # Safety
/// The scene global must hold a live pointer and `actor` must be live.
///
/// # Confidence
/// medium - the clamp and the state switch are literal; the `+0x8FEC4` field's
/// role is `// inferred:` from its use as a floor.
pub unsafe fn fn_80b22680(actor: usize) {
    call1(W94_FN_8006CDE0, actor as u32);
    call1(W94_FN_800955F0, actor as u32);
    let scene = platform::read_u32(W94_DAT_80429DD0) as usize;
    let floor = read_f32(scene + 0x8FEC4);
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < floor {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(floor);
        switch_state(actor, crate::platform::rel(W94_STATE_80B795F8));
    }
}

// --- 132b.14 `0x80B22750` halfword-angle ground clamp with `qr3` ------------

/// Advances the `+0x550` halfword angle and clamps `+0xB0` to the stage surface.
///
/// The base steps `0x8006CD90`/`0x800955F0` run first, the `s16` angle at
/// `+0x550` advances by `0x300`, and the **same halfword** is then read as one
/// unsigned 16-bit value through a `psq_l ...,qr3` load (`GQR3 = 0x00050005`,
/// `W = 1`, `I = 3`, so `(f32)(u16)`), scaled by `1/256` and passed through the
/// sine helper `0x80237BD0`. The result lifts `+0xB0` by `2.0 * sin` above the
/// stage surface height at `0x80429DD0 + 0x8FEC4`.
///
/// # Original
/// - Ghidra: `FUN_80b22750` at `0x80B22750` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22750_FUN_80b22750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x550` the `s16` angle, `+0xB0` the height to clamp.
///
/// # Side effects
/// Writes `+0x550` and `+0xB0` and calls one `main.dol` sine helper.
///
/// # Safety
/// The stage object and the sine tables behind `0x80237BD0` must be mapped.
///
/// # Confidence
/// medium - the `qr3` widen, the `0x300` step, the `1/256` scale and the surface
/// offset are literal; the angle's role beyond "phase of a vertical bob" is
/// `// inferred:` from the single call site.
pub unsafe fn fn_80b22750(this: usize) {
    call1(FN_8006CD90, this as u32);
    call1(FN_800955F0, this as u32);

    let angle = crate::game::layouts::DaEnWaterPaipo::at(this as usize).unk_550().wrapping_add(0x300);
    crate::game::layouts::DaEnWaterPaipo::at(this as usize).set_unk_550(angle);

    // observed: `psq_l f1,0(r1+0xA),qr3,W=1` re-reads the halfword just stored;
    // `GQR3 = 0x00050005` makes it `(f32)(u16)` with scale 1.
    let widened = crate::game::layouts::DaEnWaterPaipo::at(this as usize).unk_550() as f32;
    let warped = call1_f64_ret_f64(FN_80237BD0, (read_f32(crate::platform::rel(0x80B3_2874)) * widened) as f64);

    let stage = platform::read_u32(0x8042_9DD0) as usize;
    let lift = (read_f32(crate::platform::rel(0x80B3_2878)) as f64 * warped) as f32;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(read_f32(stage + 0x8FEC4) + lift);
}
