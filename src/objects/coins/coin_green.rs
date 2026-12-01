//! `daEnGreenCoin_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Spawns the balloon's burst effect.
///
/// When `+0x628` is non-zero, builds a position eight units above the actor,
/// spawns `Wm_en_burst_ss`, emits effect `0x244`, sets `+0x124` to `1` and
/// switches the actor to the state record `0x80B727B0` through vtable slot
/// `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_80a6c2f0` at `0x80A6C2F0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c2f0_FUN_80a6c2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - balloon actor that is bursting.
///
/// # Side effects
/// Spawns effect objects, sets `+0x124`, and changes the actor state.
///
/// # Safety
/// `actor` must be live and its vtable slot `+0xD4` valid.
///
/// # Confidence
/// high - the guard, vector, effect ids and state record are explicit.
pub unsafe fn fn_80a6c2f0(actor: usize) {
    if platform::read_u32(actor + 0x628) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        platform::write_u32(base, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
        write_f32(base + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(DAT_80B2D880)));
        platform::write_u32(base + 8, platform::read_u32(crate::platform::rel(DAT_80B2D8A8)));
        call5(
            FN_8016C890,
            crate::platform::rel(DAT_80B4A100) as u32,
            0,
            position.as_ptr() as usize as u32,
            0,
            0,
        );
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            FN_8006A4B0,
            out.as_mut_ptr() as usize as u32,
            position.as_ptr() as usize as u32,
        );
        call4(
            FN_80198C30,
            platform::read_u32(DAT_80429D60),
            0x244,
            out.as_ptr() as usize as u32,
            0,
        );
        crate::game::layouts::DBaseActor::at(actor as usize).set_draw_enabled(true);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DAT_80B727B0) as u32,
        );
    }
}

/// Advances the balloon after the green-coin handler.
///
/// Calls [`fn_80a6be90`] and, when global byte flag `0x80429CFA` bit 3 is
/// clear, advances the three holders at `+0x544`, `+0x5BC` and `+0x5E8`
/// through their vtable slots `+0x1C` and `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80a6c3e0` at `0x80A6C3E0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c3e0_FUN_80a6c3e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - balloon actor.
///
/// # Side effects
/// Runs the coin handler and up to three holder advances.
///
/// # Safety
/// `actor` must be live and all three holder vtables valid.
///
/// # Confidence
/// high - the flag test and all three vtable slots are explicit.
pub unsafe fn fn_80a6c3e0(actor: usize) {
    call1(crate::platform::rel(DAT_80A6BE90), actor as u32);
    if platform::read_u8(DAT_80429CFA) & 8 == 0 {
        let vtable = platform::read_u32(actor + 0x544) as usize;
        call1(
            platform::read_u32(vtable + 0x1C) as usize,
            (actor + 0x544) as u32,
        );
        let vtable = platform::read_u32(actor + 0x5BC) as usize;
        call1(
            platform::read_u32(vtable + 0x14) as usize,
            (actor + 0x5BC) as u32,
        );
        let vtable = platform::read_u32(actor + 0x5E8) as usize;
        call1(
            platform::read_u32(vtable + 0x14) as usize,
            (actor + 0x5E8) as u32,
        );
    }
}
