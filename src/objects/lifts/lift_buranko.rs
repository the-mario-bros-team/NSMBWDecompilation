//! `daEnLiftBuranko_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DaEnLiftBuranko};


/// Binds the `lift_buranko` model from `g3d/lift_buranko.brres` to the actor.
///
/// Resets the model holder at `+0x524`, allocates the resource tuple
/// `(name, file)`, looks the node up by name and binds it with the `0x20`-byte
/// element size used by every model binder of this family.
///
/// # Original
/// - Ghidra: `FUN_80ab85d0` at `0x80AB85D0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab85d0_FUN_80ab85d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the model holder at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `g3d/lift_buranko.brres`, stores the model at `+0x540` and binds it to
/// the `+0x544` holder.
///
/// # Safety
/// The resource manager at `0x8042A038` must be initialised and `actor` must be
/// writable through `+0x544`.
///
/// # Confidence
/// high - both resource-name addresses and every call offset are literal (the
/// two strings were read from the REL data section).
pub unsafe fn bind_lift_buranko_model_80ab85d0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        (platform::read_u32(DAT_8042A038) + 4) as u32,
        crate::platform::rel(0x80B5_61C4), // "lift_buranko"
        crate::platform::rel(0x80B5_61AC), // "g3d/lift_buranko.brres"
    );
    DaEnLiftBuranko::at(actor).set_unk_540(model);

    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_80239E30, (actor + DaEnLiftBuranko::OFFSET_UNK_540) as u32, crate::platform::rel(0x80B5_61C4));
    call6(
        FN_8016A3A0,
        (actor + 0x544) as u32,
        record.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x544) as u32);
    call1(FN_800690E0, (actor + 0x524) as u32);
}
