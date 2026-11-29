//! `daEnSyncroBarnar_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// SyncroBarnar step: copies the matched class-`0x99` record id and seeds the
/// three timers.
///
/// # Original
/// - Ghidra: `FUN_80b0af60` at `0x80B0AF60` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0af60_FUN_80b0af60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the SyncroBarnar actor; `+0x9B4` receives the record's id word.
///
/// # Side effects
/// `fn_80b0ac50(this)` runs first; when it finds a record, its first word is
/// stored at `+0x9B4` and [`fn_80b0abf0`] seeds `+0x99C`/`+0x9A0`/`+0x9A4`.
///
/// # Safety
/// The actor and the registry it searches must be live.
///
/// # Confidence
/// medium - every instruction is literal, but the `li r4,0` at `0x80B0AF68` is
/// a leftover register fill: the callee is the one-argument recursive search
/// [`fn_80b0ac50`], so the port passes one argument.
pub unsafe fn fn_80b0af60(this: usize) {
    let found = fn_80b0ac50(this);
    if found != 0 {
        platform::write_u32(this + 0x9B4, platform::read_u32(found));
        fn_80b0abf0(this, found);
    }
}
