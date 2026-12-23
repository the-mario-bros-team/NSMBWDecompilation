//! `daEnUnira_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Constructor of the second `0x670`-byte bucket actor.
///
/// # Original
/// - Ghidra: `FUN_80b15ef0` at `0x80B15EF0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15ef0_FUN_80b15ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - None; the allocator is called with the fixed size `0x670`.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Byte-identical to [`da_en_unizoo_c_class_init`] except that the class vtable is replaced
/// with `0x80B69EE8` as the last store.
///
/// # Safety
/// The allocator, `0x80094E80` and the four sub-object initialisers must be
/// available.
///
/// # Confidence
/// high - the body differs from [`da_en_unizoo_c_class_init`] in exactly one final store,
/// which is literal.
pub unsafe fn da_en_unira_c_class_init() -> usize {
    let actor = call1(W131_FN_801628C0, 0x670) as usize;
    if actor == 0 {
        return 0;
    }
    call1(W131_FN_80094E80, actor as u32);
    platform::write_u32(actor + 0x60, crate::platform::rel(W131_VT_80B6A168));
    platform::write_u32(actor + 0x524, crate::platform::rel(W131_VT_80B6A3E8));
    platform::write_u32(actor + 0x528, actor as u32);
    call1(W131_FN_80069020, (actor + 0x52C) as u32);
    platform::write_u32(actor + 0x548, 0);
    call1(W131_FN_80169CD0, (actor + 0x54C) as u32);
    call1(W131_FN_80168D10, (actor + 0x58C) as u32);
    platform::write_u32(actor + 0x58C, crate::platform::rel(W131_VT_80B330E0));
    platform::write_u32(actor + 0x5C4, W131_VT_803295D8);
    platform::write_u32(actor + 0x5C8, 0);
    platform::write_u32(actor + 0x5CC, 0);
    call1(W131_FN_8016A5E0, (actor + 0x5D0) as u32);
    platform::write_u32(actor + 0x5C4, W131_VT_80329548);
    platform::write_u32(actor + 0x5EC, 0);
    platform::write_u32(actor + 0x60, crate::platform::rel(W131_VT_80B69EE8));
    actor
}
