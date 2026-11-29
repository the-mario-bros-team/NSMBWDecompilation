//! `daKameckMagic_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Per-frame step of the `0x6E0` effect actor.
///
/// `0x8006CD40` advances the actor. When the `+0x480` counter is positive it is
/// decremented and class slot `+0x140` runs; slot `+0x13C` always runs. The
/// 20-byte state block filled by `0x8006CED0` is then packed into the 8-byte
/// sound record and sound `0x58D` plays with the `+0x00` id. Finally class slot
/// `+0x154` is queried and, when non-zero, slot `+0x164` runs and `0x80162510`
/// kills the actor.
///
/// # Original
/// - Ghidra: `FUN_806ae9d0` at `0x806AE9D0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ae9d0_FUN_806ae9d0.c`
///
/// # Arguments
/// * `actor` - live effect actor; class vtable `+0x60`, counter `+0x480`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four class virtual calls, one sound and possibly the actor's removal.
///
/// # Safety
/// The class vtable and the `0x8006CED0` state block source must be live.
///
/// # Confidence
/// medium - every offset, slot and constant is literal; the two bracketed
/// universe calls are unprototyped, so the meaning of the 20-byte block stays
/// `// unknown:`.
pub unsafe fn fn_806ae9d0(actor: usize) {
    abi_call1!(0x8006_CD40, actor);

    let vtable = platform::read_u32(actor + 0x18) as usize;
    if platform::read_i32(actor + 0x480) > 0 {
        platform::write_i32(actor + 0x480, platform::read_i32(actor + 0x480) - 1);
        abi_call1!(platform::read_u32(vtable + 0x140) as usize, actor);
    }
    abi_call1!(platform::read_u32(vtable + 0x13C) as usize, actor);

    let mut state = crate::platform::GuestLocal::new( [0u8; 20]);
    abi_call2!(0x8006_CED0, state.as_mut_ptr() as u32, actor);
    let mut record = crate::platform::GuestLocal::new( [0u8; 8]);
    abi_call2!(
        0x8006_A4B0,
        record.as_mut_ptr() as u32,
        state.as_mut_ptr() as u32
    );
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x58D,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );

    if abi_call1!(platform::read_u32(vtable + 0x154) as usize, actor) != 0 {
        abi_call1!(platform::read_u32(vtable + 0x164) as usize, actor);
        abi_call1!(0x8016_2510, actor);
    }
}
