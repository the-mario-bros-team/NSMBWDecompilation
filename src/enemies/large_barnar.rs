//! `daEnLargeBarnar_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Arms the actor's animation holder with a zero blend, a `0x5A` timer and
/// mode 1.
///
/// # Original
/// - Ghidra: `FUN_80ab6f30` at `0x80AB6F30` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6f30_FUN_80ab6f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0xBE8`-byte actor whose holder is at `+0x5F8`.
///
/// # Side effects
/// Calls `0x80167B20(0.0, actor + 0x5F8, 0)`, writes `u16 0x5A` at `+0x994`
/// and word `1` at `+0x360`.
///
/// # Safety
/// `actor` and its holder must be valid.
///
/// # Confidence
/// high - the constant, the three-argument call and both stores are literal.
pub unsafe fn fn_80ab6f30(actor: usize) {
    call3_f64(
        FN_80167B20,
        read_f32(crate::platform::rel(DAT_80B2FDE0)) as f64,
        (actor + 0x5F8) as u32,
        0,
    );
    platform::write_u16(actor + 0x994, 0x5A);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}
