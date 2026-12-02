//! `daEnKaitenHoudai_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `0xC90`-byte `killer_rot_houdai` platform.
///
/// The class vtable [`VT_80B51D10`] goes to `+0x60`. Five containers are then
/// built with `0x802DC9A0(this, ctor, dtor, element_size, count)`:
/// `+0x544` (`0x40` bytes, 8 elements), `+0x744` (`0x38`, 8), `+0xB64`
/// (`0x0C`, 8) and `+0xBC4` (`0x0C`, 8). The `+0x904` holder is initialised
/// by `0x8007F7A0`.
///
/// # Original
/// - Ghidra: `FUN_80a9a800` at `0x80A9A800` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a800_FUN_80a9a800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0xC90` bytes and builds four slot containers plus the `+0x904`
/// holder.
///
/// # Safety
/// The allocator and every element constructor/destructor must be callable.
///
/// # Confidence
/// high - the allocation, all four container calls and the holder
/// initialisation are explicit.
pub unsafe fn fn_80a9a800() -> usize {
    let object = call1(FN_801628C0, 0xC90) as usize;
    if object != 0 {
        // inferred: the base constructor takes the receiver in r3; Ghidra
        // prints it without arguments.
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(VT_80B51D10) as u32);
        call1(FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call5(
            FN_802DC9A0,
            (object + 0x544) as u32,
            FN_80169CD0 as u32,
            FN_80169D20 as u32,
            0x40,
            8,
        );
        call5(
            FN_802DC9A0,
            (object + 0x744) as u32,
            crate::platform::rel(FN_80A66C40) as u32,
            crate::platform::rel(FN_80A00360) as u32,
            0x38,
            8,
        );
        call1(FN_8007F7A0, (object + 0x904) as u32);
        call5(
            FN_802DC9A0,
            (object + 0xB64) as u32,
            crate::platform::rel(FN_80A2FC50) as u32,
            crate::platform::rel(FN_80A00200) as u32,
            0x0C,
            8,
        );
        call5(
            FN_802DC9A0,
            (object + 0xBC4) as u32,
            crate::platform::rel(FN_80A2FC50) as u32,
            crate::platform::rel(FN_80A00200) as u32,
            0x0C,
            8,
        );
    }
    object
}

/// Releases every `killer_rot_houdai` slot and hands the actor to the retire
/// path.
///
/// For each of the `+0xC81` slots, both sides (`0` and `1`) are swept through
/// [`fn_80a9aff0`] and the holder is released through `0x80A9B280`. After the
/// loop `0x80A9B310` releases the active holders, `+0xC84` is cleared and the
/// `+0x904` container is released. When `+0xC24` is zero the actor is hidden
/// with `0x80064F50(actor, 0)`; otherwise, if the two bytes `+0xC85`/`+0xC86`
/// match, it is retired with `0x80064D10(actor, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80a9ab50` at `0x80A9AB50` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ab50_FUN_80a9ab50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `killer_rot_houdai` platform.
///
/// # Returns
/// `1`, the dispose-callback convention.
///
/// # Side effects
/// Releases every slot holder and may hide or retire the actor.
///
/// # Safety
/// The slot arrays, the `+0x904` holder and both callees must be valid.
///
/// # Confidence
/// high - the loop bounds, both releases and the three-way tail are explicit.
pub unsafe fn fn_80a9ab50(actor: usize) -> u32 {
    let count = platform::read_u8(actor + 0xC81) as i32;
    let mut index = 0i32;
    while index < count {
        platform::in_frame(crate::platform::rel(0x80A9_AFF0u32), || fn_80a9aff0(actor, index as usize, 0));
        platform::in_frame(crate::platform::rel(0x80A9_AFF0u32), || fn_80a9aff0(actor, index as usize, 1));
        call2(crate::platform::rel(FN_80A9B280), actor as u32, index as u32);
        index += 1;
    }
    call1(crate::platform::rel(FN_80A9B310), actor as u32);
    platform::write_u8(actor + 0xC84, 0);
    call1(FN_8007FDA0, (actor + 0x904) as u32);

    if platform::read_i32(actor + 0xC24) == 0 {
        call2(FN_80064F50, actor as u32, 0);
    } else if platform::read_u8(actor + 0xC85) == platform::read_u8(actor + 0xC86) {
        call2(FN_80064D10, actor as u32, 1);
    }
    1
}

/// Releases the `+0x904` holder and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a9af00` at `0x80A9AF00` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9af00_FUN_80a9af00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `killer_rot_houdai` platform.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs `0x8007F950` on the holder.
///
/// # Safety
/// The holder must be a live object.
///
/// # Confidence
/// high - one call and one constant return are explicit.
pub unsafe fn fn_80a9af00(actor: usize) -> u32 {
    call1(FN_8007F950, (actor + 0x904) as u32);
    1
}
