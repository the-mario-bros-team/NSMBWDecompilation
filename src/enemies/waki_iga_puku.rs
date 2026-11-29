//! `daEnWakiIgaPuku_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Releases the live projectile held at `+0x524`.
///
/// The object is resolved through `0x80162D00`; on success its release flag at
/// `+0x5EC` is set and the slot is cleared.
///
/// # Original
/// - Ghidra: `FUN_80b194b0` at `0x80B194B0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b194b0_FUN_80b194b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Side effects
/// Writes the projectile's `+0x5EC` and clears `+0x524`.
///
/// # Safety
/// A non-zero `+0x524` must be a live object.
///
/// # Confidence
/// medium - the three steps are literal; the resolver's "still alive" result
/// is inferred from the null check.
pub unsafe fn fn_80b194b0(this: usize) {
    let projectile = call1(FN_80162D00, platform::read_u32(this + 0x524)) as usize;
    if projectile != 0 {
        platform::write_u32(projectile + 0x5EC, 1);
        platform::write_u32(this + 0x524, 0);
    }
}

/// Chooses the next state from the player-window search.
///
/// When [`fn_80b19250`] reports a player inside the window, the actor either
/// enters the "projectile alive" state `0x80B790B8` (when `+0x524` is set) or
/// the "launch" state `0x80B79078`. Otherwise it enters the idle state
/// `0x80B79038`.
///
/// # Original
/// - Ghidra: `FUN_80b19510` at `0x80B19510` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19510_FUN_80b19510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Side effects
/// May enter one of the three states through vtable slot `+0xD4`.
///
/// # Safety
/// `this` and its class vtable must be valid.
///
/// # Confidence
/// medium - the state descriptors are literal; which name each descriptor
/// carries is inferred from the slot role.
pub unsafe fn fn_80b19510(this: usize) {
    if fn_80b19250(this, 0) != 0 {
        if platform::read_u32(this + 0x524) == 0 {
            switch_state(this, crate::platform::rel(DAT_80B79078));
        } else {
            switch_state(this, crate::platform::rel(DAT_80B790B8));
        }
    }
}

/// Fires the projectile on a countdown whenever a player is in range.
///
/// With a player inside the window and no active effect-manager entry, the
/// `u16` at `+0x528` decrements; at zero the actor spawns the projectile via
/// [`fn_80b193a0`], reloads the delay from the low byte of the spawn word at
/// `+0x04` (`(byte + 1) * 30`) and enters the "projectile alive" state. On the
/// early-out paths the delay is reloaded and the launch/idle state entered.
///
/// # Original
/// - Ghidra: `FUN_80b195b0` at `0x80B195B0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b195b0_FUN_80b195b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Side effects
/// Writes `+0x524` and `+0x528`; spawns effect `0xC0`; may change state.
///
/// # Safety
/// The effect manager global and the class vtable must be valid.
///
/// # Confidence
/// medium - the countdown and the reload formula are literal; the role of the
/// `0x80429D40 + 0x24` gate and the despawn path is inferred.
pub unsafe fn fn_80b195b0(this: usize) {
    if fn_80b19250(this, 0) != 0
        && platform::read_u32(platform::read_u32(DAT_80429D40) as usize + 0x24) == 0
    {
        let remaining = read_i16(this + 0x528) - 1;
        platform::write_u16(this + 0x528, remaining as u16);
        if remaining != 0 {
            return;
        }
        let projectile = fn_80b193a0(this);
        platform::write_u32(this + 0x524, projectile);
        let delay = ((platform::read_u32(this + 4) >> 8) & 0xFF) as u16;
        platform::write_u16(this + 0x528, delay.wrapping_add(1).wrapping_mul(0x1E));
        switch_state(this, crate::platform::rel(DAT_80B790B8));
        return;
    }

    let delay = ((platform::read_u32(this + 4) >> 8) & 0xFF) as u16;
    platform::write_u16(this + 0x528, delay.wrapping_add(1).wrapping_mul(0x1E));
    switch_state(this, crate::platform::rel(DAT_80B79038));
}

/// Waits out the current projectile and returns to the launch state.
///
/// When [`fn_80b19250`] reports no player in range, the delay is reloaded and
/// the actor enters the idle state. Otherwise it resolves the live projectile
/// through `0x80162D00`; only when that object is gone does it enter the
/// launch state.
///
/// # Original
/// - Ghidra: `FUN_80b196a0` at `0x80B196A0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b196a0_FUN_80b196a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Side effects
/// Writes `+0x528`; may change state.
///
/// # Safety
/// `this` and its class vtable must be valid.
///
/// # Confidence
/// medium - the branches are literal; the state roles are inferred from the
/// same descriptors used by [`fn_80b19510`].
pub unsafe fn fn_80b196a0(this: usize) {
    if fn_80b19250(this, 0) == 0 {
        let delay = ((platform::read_u32(this + 4) >> 8) & 0xFF) as u16;
        platform::write_u16(this + 0x528, delay.wrapping_add(1).wrapping_mul(0x1E));
        switch_state(this, crate::platform::rel(DAT_80B79038));
    } else {
        let projectile = call1(FN_80162D00, platform::read_u32(this + 0x524)) as usize;
        if projectile == 0 {
            switch_state(this, crate::platform::rel(DAT_80B79078));
        }
    }
}
