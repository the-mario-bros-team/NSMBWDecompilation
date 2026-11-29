//! `daGearGyration_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Snaps the owner's yaw and per-slot angles to a freshly matched target.
///
/// # Original
/// - Ghidra: `FUN_8068eb80` at `0x8068EB80` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068eb80_FUN_8068eb80.c`
///
/// # Arguments
/// * `actor` - live owner; slot count `+0xC68`, yaw `+0xC7E`, angle table
///   `+0xC6E`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves a target with [`fn_8068e8e0`] and returns when none exists.
/// Otherwise it copies the target with [`fn_8068e970`], sets yaw `+0x104` from
/// `+0xC7E`, fills `count - 1` halfwords at `+0xC6E` with `+0xC7E` plus the
/// per-slot offsets read from `0x807C9BF6`, and dispatches interface virtual
/// `+0x18` with `0x8082AE70`.
///
/// # Safety
/// `actor` must be live and `+0xC68` must not exceed the table length.
///
/// # Confidence
/// medium - the loop, the table address and the state pointer are literal; the
/// export prints [`fn_8068e8e0`] without its argument.
pub unsafe fn fn_8068eb80(actor: usize) {
    let target = fn_8068e8e0(actor);
    if target == 0 {
        return;
    }

    fn_8068e970(actor, target);
    platform::write_u16(actor + 0x104, platform::read_u16(actor + 0xC7E));

    let mut offset = crate::platform::rel(0x807C_9BF6usize);
    let count = platform::read_i32(actor + 0xC68);
    let yaw = platform::read_u16(actor + 0xC7E);
    for index in 1..count {
        let delta = platform::read_u16(offset) as i16;
        offset += 2;
        platform::write_u16(
            actor + 0xC6E + (index as usize - 1) * 2,
            yaw.wrapping_add(delta as u16),
        );
    }

    vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_AE70));
}
