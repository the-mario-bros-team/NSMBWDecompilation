//! `daMantaMgr_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates `0x4A0` bytes and constructs the actor whose vtable is
/// `0x807FF0CC` and whose interface table at `+0x39C` has 16 entries.
///
/// # Original
/// `FUN_806F1CB0`, `0x806F1CB0`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f1cb0_FUN_806f1cb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110` and `0x802DC9A0`; writes `+0x60` and the
/// callback table at `+0x39C`.
///
/// # Safety
/// The allocator, base constructor and callback-table builder must be
/// initialised.
///
/// # Confidence
/// high - allocation, vtable and table geometry are explicit; the class
/// identity is `// unknown:`.
pub unsafe fn fn_806f1cb0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4A0) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807F_F0CC));
        // unknown: 0x802DC9A0 builds a callback table (stride 0x10, 0x10 entries).
        abi_call5!(
            0x802D_C9A0,
            object + 0x39C,
            crate::platform::rel(0x806F_1D20u32),
            crate::platform::rel(0x806F_1D30u32),
            0x10,
            0x10
        );
    }
    object
}

/// Starts the respawn spawner.
///
/// Publishes the collision plane (`0x8042BB0C` and `0x8042BB08 + 128.0`) into
/// the actor box, arms the respawn timer from the spawn flags, collects the
/// level records through `0x806F2100` and either spawns them or kills the actor
/// when none are found.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1d70` at `0x806F1D70` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1d70_FUN_806f1d70.c`
///
/// # Arguments
/// - `actor`: live spawner; flags `+0x4`, box `+0x338..+0x344`, timer `+0x394`,
///   record count `+0x398`.
///
/// # Returns
/// `true` when at least one spawn record was collected.
///
/// # Side effects
/// Writes the box and timer, calls `0x806F2100` and then either
/// `0x806F1FD0(actor)` or the kill `0x80064D10(actor, 1)`.
///
/// # Safety
/// `actor` must be live and the level actor list at `0x80429E98` initialised.
///
/// # Confidence
/// medium - every store and both branches are literal; the meaning of the
/// `+0x394` countdown follows from [`fn_806f1ea0`].
pub unsafe fn fn_806f1d70(actor: usize) -> bool {
    let plane = platform::read_f32(0x8042_BB0C);
    let height = platform::read_f32(crate::platform::rel(0x807C_C0D0)) + platform::read_f32(0x8042_BB08);
    platform::write_f32(actor + 0x338, plane);
    platform::write_f32(actor + 0x33C, plane);
    platform::write_f32(actor + 0x340, height);
    platform::write_f32(actor + 0x344, height);
    // observed: rlwinm 24,16,27 - the low 16 bits of the flags are ignored.
    platform::write_u32(
        actor + 0x394,
        (platform::read_u32(actor + 4) >> 8) & 0xFFF0,
    );
    abi_call1!(crate::platform::rel(0x806F_2100), actor);
    let spawned = platform::read_i32(actor + 0x398) != 0;
    if spawned {
        abi_call1!(crate::platform::rel(0x806F_1FD0), actor);
    } else {
        abi_call2!(0x8006_4D10, actor, 1);
    }
    spawned
}

/// Per-frame driver of the respawn spawner.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1e10` at `0x806F1E10` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1e10_FUN_806f1e10.c`
///
/// # Arguments
/// - `actor`: live spawner.
///
/// # Returns
/// Always `1` (keep the actor alive).
///
/// # Side effects
/// Calls [`fn_806f1ea0`] and then `0x80064F50(actor, 0)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call order and the constant return are literal; `0x80064F50`
/// is a main.dol actor notification whose exact role is `// unknown:`.
pub unsafe fn fn_806f1e10(actor: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x806F_1EA0u32), || fn_806f1ea0(actor));
    abi_call2!(0x8006_4F50, actor, 0);
    1
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806f1d30` at `0x806F1D30` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1d30_FUN_806f1d30.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_806f1d30(this: usize, count: u32) -> usize {
    // `cmpwi r4,0; ble`: a signed test.
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}
