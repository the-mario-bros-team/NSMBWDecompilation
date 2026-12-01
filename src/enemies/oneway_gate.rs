//! `daEnOnewayGate_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Steps the facing offset toward the per-side turn clamp.
///
/// The halfword pair at `0x80B30A38`/`0x80B30A3C` gives the step and clamp for
/// the byte at `+0x348` (`-2560`/`-16384` on side 0, `2560`/`16384` on side
/// 1). The step is added to `+0x556`, the value is clamped once its magnitude
/// reaches the clamp, and `+0x104 = +0x554 + +0x556`. When the clamp fires the
/// actor switches state to `0x80B768C8`.
///
/// # Original
/// - Ghidra: `FUN_80ad9b70` at `0x80AD9B70` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9b70_FUN_80ad9b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; side `+0x348`, angle words `+0x554`/`+0x556`,
///   facing `+0x104`.
///
/// # Side effects
/// Writes `+0x556`, `+0x104` and may change state.
///
/// # Safety
/// The class vtable must be readable and the side byte `0` or `1`.
///
/// # Confidence
/// high - the table values were read from the image and both comparisons are
/// literal.
pub unsafe fn fn_80ad9b70(this: usize) {
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize * 2;
    let limit = read_i16(crate::platform::rel(EN80_DAT_80B30A3C) + index);
    let step = read_i16(crate::platform::rel(EN80_DAT_80B30A38) + index);

    let stepped = (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16).wrapping_add(step);
    crate::game::layouts::DaEnOnewayGate::at(this as usize).set_unk_556(stepped as u16);

    let limit_abs = call1(EN80_FN_802DE514, limit as i32 as u32) as i32;
    let stepped_abs = call1(EN80_FN_802DE514, (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16) as i32 as u32) as i32;
    if limit_abs <= stepped_abs {
        crate::game::layouts::DaEnOnewayGate::at(this as usize).set_unk_556(limit as u16);
    }

    let total = crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_554().wrapping_add(crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((total as u16) as i16);

    if limit_abs <= stepped_abs {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B768C8),
        );
    }
}

/// Switches state when the overlap test finds no player nearby.
///
/// The `+0x500` halfword must be zero and `0x80AD98B0` (the four-player overlap
/// test, left untranslated) must report non-zero; the actor then switches
/// through class slot `+0xD4` to `0x80B76908`.
///
/// # Original
/// - Ghidra: `FUN_80ad9c80` at `0x80AD9C80` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9c80_FUN_80ad9c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; gate word `+0x500`.
///
/// # Side effects
/// May change the actor state.
///
/// # Safety
/// The class vtable must be readable; `0x80AD98B0` is called by address.
///
/// # Confidence
/// medium - the guard and the state key are literal; the callee is a
/// not-translated helper whose GQR-noise export prevents a faithful body.
pub unsafe fn fn_80ad9c80(this: usize) {
    if (crate::game::layouts::DEn::at(this as usize).timer_0() as i16) != 0 {
        return;
    }
    if call1(crate::platform::rel(EN80_FN_80AD98B0), this as u32) == 0 {
        return;
    }
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        this as u32,
        crate::platform::rel(EN80_NAME_80B76908),
    );
}

/// Second turn step; it uses the mirrored table pair and the other state key.
///
/// The halfword pair at `0x80B30A40`/`0x80B30A44` gives the step and clamp
/// (`2560`/`16384` on side 0, `-2560`/`-16384` on side 1). The flow is
/// otherwise identical to [`fn_80ad9b70`], but the state switch key is
/// `0x80B76848`.
///
/// # Original
/// - Ghidra: `FUN_80ad9d10` at `0x80AD9D10` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9d10_FUN_80ad9d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; side `+0x348`, angle words `+0x554`/`+0x556`,
///   facing `+0x104`.
///
/// # Side effects
/// Writes `+0x556`, `+0x104` and may change state.
///
/// # Safety
/// The class vtable must be readable and the side byte `0` or `1`.
///
/// # Confidence
/// high - the mirrored table values were read from the image and the state key
/// is literal.
pub unsafe fn fn_80ad9d10(this: usize) {
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize * 2;
    let limit = read_i16(crate::platform::rel(EN80_DAT_80B30A44) + index);
    let step = read_i16(crate::platform::rel(EN80_DAT_80B30A40) + index);

    let stepped = (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16).wrapping_add(step);
    crate::game::layouts::DaEnOnewayGate::at(this as usize).set_unk_556(stepped as u16);

    let limit_abs = call1(EN80_FN_802DE514, limit as i32 as u32) as i32;
    let stepped_abs = call1(EN80_FN_802DE514, (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16) as i32 as u32) as i32;
    if limit_abs <= stepped_abs {
        crate::game::layouts::DaEnOnewayGate::at(this as usize).set_unk_556(limit as u16);
    }

    let total = crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_554().wrapping_add(crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((total as u16) as i16);

    if limit_abs <= stepped_abs {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B76848),
        );
    }
}
