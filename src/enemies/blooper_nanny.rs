//! `daEnBaramakiGesso_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the `3` entry clip and seeds the `+0x115C` state block of the
/// `0x80A06760` actor.
///
/// # Original
/// - Ghidra: `FUN_80a06b00` at `0x80A06B00` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a06b00_FUN_80a06b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x5AC` is converted to the `+0x115E` halfword and
///   `+0x115C`/`+0x1162`/`+0x1154`/`+0x1158` are the state words.
///
/// # Side effects
/// Calls `0x80A61A80(0.0, 1.0, this, 3, 1)` and writes five fields.
///
/// # Safety
/// The actor must be a live `0x80A61A80` receiver.
///
/// # Confidence
/// high - the `fctiwz` + `slwi 8` conversion, the `0xFFFF` store and the four
/// constants are literal.
pub unsafe fn fn_80a06b00(this: usize) {
    fn_80a61a80(
        read_f32(crate::platform::rel(W132_DAT_80B2D384)) as f64,
        read_f32(crate::platform::rel(W132_DAT_80B2D380)) as f64,
        this,
        3,
        1,
    );

    platform::write_u16(this + 0x115C, 0xFFFF);
    platform::write_u8(this + 0x1162, 0);
    // 0x80A06B40 `fctiwz` then `slwi r0,r3,8`.
    let shifted = (read_f32(this + 0x5AC) as i32) << 8;
    platform::write_u16(this + 0x115E, shifted as u16);
    write_f32(this + 0x1154, read_f32(crate::platform::rel(W132_DAT_80B2AAA8)));
    write_f32(this + 0x1158, read_f32(crate::platform::rel(W132_DAT_80B2AAA8)));
}
