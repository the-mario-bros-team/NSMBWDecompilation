//! `daEnSwitchDoor_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates the `0x5E0`-byte actor and installs class vtable `0x80B675AC`.
///
/// Follows the same skeleton as [`da_en_super_big_pile_left_c_class_init`] but with one `+0x584` holder
/// instead of the `+0x594`/`+0x5C4` pair. The class word is first written as
/// `0x80303658`, then replaced by the final `0x80B675AC`.
///
/// # Original
/// - Ghidra: `FUN_80b0a410` at `0x80B0A410` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a410_FUN_80b0a410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x5E0` bytes and writes the vtable and holder words at `+0x60`,
/// `+0x540`, `+0x584`, `+0x5D0` and `+0x5DC`.
///
/// # Safety
/// The allocator and every initialiser it calls must be callable.
///
/// # Confidence
/// high - the size, both vtable words and every store are literal.
pub unsafe fn da_en_switch_door_c_class_init() -> usize {
    let object = call1(FN_801628C0, 0x5E0) as usize;
    if object != 0 {
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, W97_VT_80303658);
        call1(FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(FN_80169CD0, (object + 0x544) as u32);
        call1(FN_80168D10, (object + 0x584) as u32);
        platform::write_u32(object + 0x584, crate::platform::rel(W97_VT_80B330E0));
        platform::write_u32(object + 0x5D0, 0);
        platform::write_u32(object + 0x60, crate::platform::rel(W97_VT_80B675AC));
        platform::write_u32(object + 0x5DC, 0);
    }
    object
}

/// Frame helper of the `0x5E0` actor: gates visibility and seeds two floats.
///
/// When the `0x80429D19` byte is set and the word at `0x80429D18` does not
/// intersect the high half of the `0x8042A078` mask, `+0x5DC` is cleared and
/// the `+0x148` transform is left untouched. Otherwise `+0x5DC` is set to `1`
/// and the transform is committed with `0x8008C330`. Either way the two floats
/// at `+0x320`/`+0x324` are rewritten as `0.0` and `24.0`.
///
/// # Original
/// - Ghidra: `FUN_80b0a4b0` at `0x80B0A4B0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0a4b0_FUN_80b0a4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x5E0`-byte actor.
///
/// # Side effects
/// Writes `+0x5DC`, possibly commits the `+0x148` transform, and writes
/// `+0x320`/`+0x324`.
///
/// # Safety
/// The `main.dol` words and the actor's transform block must be readable and
/// writable.
///
/// # Confidence
/// medium - the branch, the mask test and the two float stores are literal;
/// the meaning of the two `main.dol` words is not established.
pub unsafe fn fn_80b0a4b0(this: usize) {
    let mut commit = true;
    if platform::read_u8(W97_DAT_80429D19) != 0 {
        // unknown: the role of the word at 0x80429D18; it is only tested here.
        let mask = platform::read_u16(W97_DAT_80429D18) as u32;
        let high_half = platform::read_u32(platform::read_u32(EN82_DAT_8042A078) as usize + 4);
        if (high_half & mask) == 0 {
            platform::write_u32(this + 0x5DC, 0);
            commit = false;
        }
    }
    if commit {
        platform::write_u32(this + 0x5DC, 1);
        call1(FN_8008C330, (this + 0x148) as u32);
    }
    write_f32(this + 0x320, read_f32(crate::platform::rel(W97_DAT_80B31D00)));
    write_f32(this + 0x324, read_f32(crate::platform::rel(W97_DAT_80B31D04)));
}
