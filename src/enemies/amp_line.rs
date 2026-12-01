//! `daEnLineBirikyu_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Starts the `body_wait` clip on the `+0x584` holder and arms the sub-state.
///
/// Binds the `body_wait` animation of the `+0x540` model to the `+0x544`
/// clip holder and the `+0x584` animator, starts both at rate `1.0`, and sets
/// the `+0x360` sub-state word to `1`.
///
/// # Original
/// - Ghidra: `FUN_80abca30` at `0x80ABCA30` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abca30_FUN_80abca30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnLiftRotHalf_c` actor.
///
/// # Side effects
/// Writes the two holders and `+0x360`.
///
/// # Safety
/// The model and clip holders must be constructed.
///
/// # Confidence
/// high - the clip name, the rates and the sub-state store are literal.
pub unsafe fn fn_80abca30(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(
        FN_8023A0B0,
        (actor + 0x540) as u32,
        crate::platform::rel(W101_STR_80B5776C) as u32,
    )]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W101_DAT_80B30060)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W101_DAT_80B30060)) as f64,
        (actor + 0x584) as u32,
    );
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Installs the twelve-byte zero pose record at `+0x148` and refreshes the
/// pose variant byte.
///
/// The block is installed with the `0x8008C3E0`/`0x8008C330` pair; `+0x1E7`
/// then receives `0x8042BB18[byte(+0x391)]`, the same variant table the other
/// actors of this file use.
///
/// # Original
/// - Ghidra: `FUN_80abcab0` at `0x80ABCAB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abcab0_FUN_80abcab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnLiftRotHalf_c` actor.
///
/// # Side effects
/// Writes the `+0x148` record and the `+0x1E7` byte.
///
/// # Safety
/// The `+0x148` block must be writable and the table readable.
///
/// # Confidence
/// medium - the installer pair and the table read are literal; the table's
/// element meaning is not established.
pub unsafe fn fn_80abcab0(actor: usize) {
    call3(
        FN_8008C3E0,
        (actor + 0x148) as u32,
        actor as u32,
        crate::platform::rel(W101_DAT_80B2B4C4) as u32,
    );
    call1(FN_8008C330, (actor + 0x148) as u32);
    let variant = platform::read_u8(actor + 0x391) as usize;
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_9f(platform::read_u8(variant + 0x8042_BB18));
}

/// Two-phase vertical grow step that ends in a state switch.
///
/// While `+0x360` is `1` the helper `0x8015F470` runs with the `1.25`/`0.125`
/// pair and merely advances the sub-state when it reports completion. In every
/// other state the `1.0`/`0.0625` pair is used and, on completion, the new
/// value is written to the three `+0xDC` speed words and the state descriptor
/// at `0x80B6F558` is entered through the class vtable slot `+0xD4`. The
/// common tail stores the value and runs the `0x80A19EE0` sibling step.
///
/// # Original
/// - Ghidra: `FUN_80abcb10` at `0x80ABCB10` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abcb10_FUN_80abcb10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnLiftRotHalf_c` actor.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, `+0x360` and the `+0x544` holder; may switch state.
///
/// # Safety
/// The `+0x544` holder, the class vtable and the state descriptor must be
/// valid.
///
/// # Confidence
/// medium - the two rate pairs, the guard and the state switch are literal;
/// the `0x8015F470` interpolation contract is inferred from its two-rate
/// argument pair.
pub unsafe fn fn_80abcb10(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    let mut value = crate::platform::GuestLocal::new( [crate::game::layouts::DBaseActor::at(actor as usize).scale().x().to_bits()]);
    if crate::game::layouts::DActor::at(actor as usize).action_state() == 1 {
        if call3_f64_f64(
            FN_8015F470,
            read_f32(crate::platform::rel(W101_DAT_80B30064)) as f64,
            read_f32(crate::platform::rel(W101_DAT_80B30068)) as f64,
            value.as_mut_ptr() as u32,
        ) != 0
        {
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    } else if call3_f64_f64(
        FN_8015F470,
        read_f32(crate::platform::rel(W101_DAT_80B30060)) as f64,
        read_f32(crate::platform::rel(W101_DAT_80B3006C)) as f64,
        value.as_mut_ptr() as u32,
    ) != 0
    {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(value[0]));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(value[0]));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(value[0]));
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W101_DAT_80B6F558) as u32,
        );
        return;
    }

    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(value[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(value[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(value[0]));
    call1(crate::platform::rel(W101_FN_80A19EE0), actor as u32);
}
