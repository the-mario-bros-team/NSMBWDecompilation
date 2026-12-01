//! `daEnWaterStream_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `0x678`-byte actor of the bucket.
///
/// `0x801628C0(0x678)`, the base constructor `0x80094E80`, the class vtable
/// `0x80B6CF40` at `+0x60`, a three-word block copied from `0x802FD328` to
/// `+0x528..+0x530`, two cleared words at `+0x534`/`+0x538`, the
/// `Wm_ob_stream` helper at `+0x53C` (`0x802D7AA0`, then vtable `0x80329958`),
/// two zeroed handles at `+0x650`/`+0x654`, two zeroed bytes at
/// `+0x658`/`+0x659` and two more cleared words at `+0x65C`/`+0x660`.
///
/// # Original
/// - Ghidra: `FUN_80b24b60` at `0x80B24B60` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24b60_FUN_80b24b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x678` bytes and initialises the fields listed above.
///
/// # Safety
/// The allocator, the base constructor and `0x802D7AA0` must be callable.
///
/// # Confidence
/// high - the size and every store are literal; only the three `0x802FD328`
/// words have unknown roles.
pub unsafe fn fn_80b24b60() -> usize {
    let actor = call1(FN_801628C0, 0x678) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W79_VT_80B6CF40));
        platform::write_u32(actor + 0x528, platform::read_u32(W79_W_802FD328));
        platform::write_u32(actor + 0x52C, platform::read_u32(W79_W_802FD328 + 4));
        platform::write_u32(actor + 0x530, platform::read_u32(W79_W_802FD328 + 8));
        platform::write_u32(actor + 0x534, 0);
        platform::write_u32(actor + 0x538, 0);
        call1(FN_802D7AA0, (actor + 0x53C) as u32);
        platform::write_u32(actor + 0x53C, DAT_80329958);
        platform::write_u32(actor + 0x650, 0);
        platform::write_u32(actor + 0x654, 0);
        platform::write_u8(actor + 0x658, 0);
        platform::write_u8(actor + 0x659, 0);
        platform::write_u32(actor + 0x65C, 0);
        platform::write_u32(actor + 0x660, 0);
    }
    actor
}
