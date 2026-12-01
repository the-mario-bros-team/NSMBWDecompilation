//! `daRotCannon_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts down the pedestal timer and advances the `0x80830A18` state.
///
/// # Original
/// - Ghidra: `FUN_8072ebc0` at `0x8072ebc0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ebc0_FUN_8072ebc0.c`
///
/// # Arguments
/// * `this` - pedestal; countdown `+0x930`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x930`, resets the scale fields through [`fn_8072e7b0`] when it
/// hits `3`, and when it hits `0` calls `0x8072E520` if [`fn_8072eaa0`] reports
/// the pedestal on screen, then transitions to descriptor `0x80830A18`.
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the three timer branches and the descriptor are literal; the
/// `0x8072E520` body is out of scope and stays an address-only call.
pub unsafe fn fn_8072ebc0(this: usize) {
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) != 0 {
        let next = (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) - 1;
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_930(next as u32);
    }
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) == 3 {
        fn_8072e7b0(this);
    }
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) == 0 {
        if fn_8072eaa0(this) != 0 {
            // observed: 0x8072E520 is not translated in this pass.
            abi_call1!(crate::platform::rel(0x8072_E520), this);
        }
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0A18));
    }
}

/// Rotates the pedestal step upward until it saturates at `0x2600`.
///
/// # Original
/// - Ghidra: `FUN_8072ec80` at `0x8072ec80` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ec80_FUN_8072ec80.c`
///
/// # Arguments
/// * `this` - pedestal; countdown `+0x930`, step `+0x942`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the countdown reaches `0`, adds `0x200` to `+0x942`; if the result
/// exceeds `0x25FF` it clamps to `0x2600` and transitions to `0x80830A58`.
/// Finally recomputes the mirrored angles with [`fn_8072eb20`].
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the clamp, descriptor and call are literal.
pub unsafe fn fn_8072ec80(this: usize) {
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) != 0 {
        let next = (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) - 1;
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_930(next as u32);
    }
    if (crate::game::layouts::DaRotCannon::at(this as usize).unk_930() as i32) == 0 {
        let step = (crate::game::layouts::DaRotCannon::at(this as usize).unk_942() as i16).wrapping_add(0x200);
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_942(step as u16);
        if 0x25FF < step as u16 {
            crate::game::layouts::DaRotCannon::at(this as usize).set_unk_942(0x2600);
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0A58));
        }
        fn_8072eb20(this);
    }
}

/// Rotates the pedestal step downward until it saturates at `0x2000`.
///
/// # Original
/// - Ghidra: `FUN_8072ed30` at `0x8072ed30` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ed30_FUN_8072ed30.c`
///
/// # Arguments
/// * `this` - pedestal; step `+0x942`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `0x200` from `+0x942`; when the result drops below `0x2001` it
/// clamps to `0x2000` and transitions to `0x808309D8`, then recomputes the
/// mirrored angles with [`fn_8072eb20`].
///
/// # Safety
/// `this` and its interface object must be live.
///
/// # Confidence
/// high - the clamp, descriptor and call are literal.
pub unsafe fn fn_8072ed30(this: usize) {
    let step = (crate::game::layouts::DaRotCannon::at(this as usize).unk_942() as i16).wrapping_sub(0x200);
    crate::game::layouts::DaRotCannon::at(this as usize).set_unk_942(step as u16);
    if (step as u16) < 0x2001 {
        crate::game::layouts::DaRotCannon::at(this as usize).set_unk_942(0x2000);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_09D8));
    }
    fn_8072eb20(this);
}
