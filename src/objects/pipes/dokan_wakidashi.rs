//! `daDokanWakidashi_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// ---------------------------------------------------------------------------
// 38b. `0x3C0`-byte actor (`0x80B18940..0x80B18D90`)
// ---------------------------------------------------------------------------
//
// The constructor is the only evidence for the layout: class vtable at
// `+0x60`, a `u16` timer at `+0x392`, a `u16` step counter at `+0x394`, a
// `u16` face flag at `+0x3AC`, an animation index at `+0x3A8` and a 12-byte
// vector copied to `+0x3B0`. Two effect spawners use the direction byte at
// `+0x348` to select an offset row.

/// Allocates and constructs one `0x3C0`-byte actor.
///
/// The export calls the allocator `0x801628C0`, the base constructor
/// `0x80064110`, installs vtable `0x80B6A63C`, seeds the timer at `+0x392`
/// with `0x3C` and zeroes the step counter at `+0x394`, then copies three
/// words from the constants at `0x802FD328..330` into `+0x3B0..+0x3B8`.
///
/// # Original
/// - Ghidra: `FUN_80b18940` at `0x80B18940` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18940_FUN_80b18940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates memory and runs the base constructor.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - the allocation, vtable store and six field writes are literal.
pub unsafe fn fn_80b18940() -> usize {
    let actor = call1(FN_801628C0, 0x3C0) as usize;
    if actor == 0 {
        return 0;
    }
    // inferred: Ghidra drops the receiver of 0x80064110; the only actor in
    // scope is the freshly allocated object.
    call1(FN_80064110, actor as u32);
    platform::write_u32(actor + 0x60, crate::platform::rel(VTABLE_80B6A63C) as u32);
    platform::write_u16(actor + 0x392, 0x3C);
    platform::write_u16(actor + 0x394, 0);
    platform::write_u32(actor + 0x3B0, platform::read_u32(0x802F_D328));
    platform::write_u32(actor + 0x3B4, platform::read_u32(0x802F_D32C));
    platform::write_u32(actor + 0x3B8, platform::read_u32(0x802F_D330));
    actor
}
