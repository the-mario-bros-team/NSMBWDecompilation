//! `daEnBubbleCtrl_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;



// --- 132b.11 `0x80A2FA30` 0x6950-byte actor constructor ---------------------

/// Allocates and constructs the `0x6950`-byte actor with five count-500 arrays.
///
/// The allocation is `fn_801628c0(0x6950)`; the base constructor `0x80094E80`
/// runs, vtable `0x80B3C838` is installed at `+0x60`, the `+0x524` sub-object is
/// initialised by `0x80069020`, `+0x540` is cleared, the `+0x544` owner is
/// initialised by `0x8016A010` and then carries vtable `0x80B3CAB8`. Six
/// `__construct_array` calls tile the rest of the allocation: two `stride 8`
/// arrays of 500, two `stride 4` arrays of 500, one `stride 12` array of 500 and
/// one `stride 12` array of 4.
///
/// # Original
/// - Ghidra: `FUN_80a2fa30` at `0x80A2FA30` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2fa30_FUN_80a2fa30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constructed actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x6950` bytes, writes three vtable/owner words and constructs six
/// element arrays (four destructors and two element constructors are invoked).
///
/// # Safety
/// The allocator, the base constructor and all six descriptors must be valid.
///
/// # Confidence
/// high - the size, both vtable words and every descriptor (stride, count,
/// constructor, destructor) are literal; the class identity beyond the two
/// vtable words is not recorded in this repo.
pub unsafe fn fn_80a2fa30() -> usize {
    let base = call1(FN_801628C0, 0x6950) as usize;
    if base == 0 {
        return 0;
    }
    // observed: r3 still holds `base` at the call site; the export prints the
    // base constructor as argument-less.
    call1(FN_80094E80, base as u32);
    platform::write_u32(base + 0x60, crate::platform::rel(0x80B3_C838));
    call1(FN_80069020, (base + 0x524) as u32);
    platform::write_u32(base + 0x540, 0);
    call1(FN_8016A010, (base + 0x544) as u32);
    platform::write_u32(base + 0x544, crate::platform::rel(0x80B3_CAB8));

    call5(FN_802DC9A0, (base + 0x56C) as u32, crate::platform::rel(0x80A2_FC30), crate::platform::rel(0x80A0_0240), 8, 500);
    call5(FN_802DC9A0, (base + 0x150C) as u32, crate::platform::rel(0x80A2_FC30), crate::platform::rel(0x80A0_0240), 8, 500);
    call5(FN_802DC9A0, (base + 0x2C7C) as u32, crate::platform::rel(0x80A2_FC40), crate::platform::rel(0x80A2_2AE0), 4, 500);
    call5(FN_802DC9A0, (base + 0x344C) as u32, crate::platform::rel(0x80A2_FC40), crate::platform::rel(0x80A2_2AE0), 4, 500);
    call5(FN_802DC9A0, (base + 0x4BBC) as u32, crate::platform::rel(0x80A2_FC50), crate::platform::rel(0x80A0_0200), 12, 500);
    call5(FN_802DC9A0, (base + 0x6910) as u32, crate::platform::rel(0x80A2_FC50), crate::platform::rel(0x80A0_0200), 12, 4);
    base
}

/// Binds the `env_underwater` / `wmy_ef_bubble` model pair and seeds the
/// emitter state block.
///
/// # Original
/// - Ghidra: `FUN_80a2fd40` at `0x80A2FD40` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2fd40_FUN_80a2fd40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` the model holder, `+0x540` the loaded model,
///   `+0x544` the model record, `+0x6910` the twelve-word emitter block and
///   `+0x6940`/`+0x6944` the two node slots.
///
/// # Returns
/// `1` on the normal path.
///
/// # Side effects
/// Resets and fills the model holder, writes the 12 `-999999.0` sentinels,
/// releases the holder and dispatches the `+0x60` slot `+0x20`.
///
/// # Safety
/// The archive manager at `0x8042A038` and the actor's class vtable must be
/// live.
///
/// # Confidence
/// high - every string, offset, argument and the `off != 0` self-relative arm
/// are literal in the export.
pub unsafe fn fn_80a2fd40(this: usize) -> u32 {
    call1(W132_FN_8005F900, 0);

    call5(
        W132_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W132_WORD_80377C48),
        0,
        0x20,
    );

    let model = call3(
        W132_FN_800DF180,
        platform::read_u32(W132_PTR_8042A038) + 4,
        crate::platform::rel(W132_STR_ENV_UNDERWATER),
        crate::platform::rel(W132_STR_G3D_ENV_UNDERWATER),
    );
    platform::write_u32(this + 0x540, model);

    let handle = crate::platform::GuestLocal::new( call2(W132_FN_80239F20, (this + 0x540) as u32, crate::platform::rel(W132_STR_WMY_EF_BUBBLE)));
    call5(
        W132_FN_800099D0,
        (this + 0x544) as u32,
        ((handle.as_ptr() as *const u32)) as u32,
        0xFFFF_FFFF,
        0x84,
        (this + 0x524) as u32,
    );

    let mut node = crate::platform::GuestLocal::new( call2(W132_FN_80239E30, (this + 0x540) as u32, crate::platform::rel(W132_STR_EF_BUBBLE)));
    let accessor = call2(
        W132_FN_8023B800,
        ((node.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    // 0x80A2FDF0: the `+0x3C` word is a self-relative offset, not a null test.
    let offset = platform::read_u32(accessor as usize + 0x3C);
    let base = if offset != 0 {
        accessor.wrapping_add(offset)
    } else {
        0
    };
    let mut slot = crate::platform::GuestLocal::new( base + 0x20);
    call3(
        W132_FN_8023D300,
        ((slot.as_ptr() as *const u32)) as u32,
        1,
        (this + 0x6940) as u32,
    );
    call3(
        W132_FN_8023D300,
        ((slot.as_ptr() as *const u32)) as u32,
        2,
        (this + 0x6944) as u32,
    );

    let sentinel = read_f32(crate::platform::rel(W132_DAT_80B2BD54));
    for index in 0..12 {
        write_f32(this + 0x6910 + index * 4, sentinel);
    }

    call1(W132_FN_800690E0, (this + 0x524) as u32);
    let _ = w144_actor_vcall(this as u32, 0x20);
    1
}


/// Releases the actor's `+0x544` holder through its `+0x14` slot and reports
/// success.
///
/// # Original
/// - Ghidra: `FUN_80a30cb0` at `0x80A30CB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a30cb0_FUN_80a30cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the holder lives at `+0x544`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls holder vtable slot `+0x14`.
///
/// # Safety
/// `+0x544` must hold an object with a callable `+0x14` slot.
///
/// # Confidence
/// medium - the slot load and the constant return are literal. Ghidra prints
/// the indirect call without arguments, so the holder address is supplied as
/// the receiver here, as its sibling [`fn_80a3ca30`] does for slot `+0x10`.
pub unsafe fn fn_80a30cb0(this: usize) -> u32 {
    let vtable = platform::read_u32(this + 0x544) as usize;
    let slot = platform::read_u32(vtable + 0x14) as usize;
    call1(slot, (this + 0x544) as u32);
    1
}

/// Releases the `+0x544` holder when the scene handle at `+0x538` changed.
///
/// # Original
/// - Ghidra: `FUN_80a30ce0` at `0x80A30CE0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a30ce0_FUN_80a30ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; owner word at `+0x538`, holder at `+0x544`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// May run holder slot `+0x10` on the holder.
///
/// # Safety
/// `+0x544` must hold an object with a callable `+0x10` slot.
///
/// # Confidence
/// medium - the compare, the slot and the argument are literal; the global
/// `0x8016A5D0` is used identically by [`fn_80a3ca30`], which names it a scene
/// handle.
pub unsafe fn fn_80a30ce0(this: usize) -> u32 {
    let owner = call0_ret_u32(0x8016_A5D0);
    if platform::read_u32(this + 0x538) != owner {
        let vtable = platform::read_u32(this + 0x544) as usize;
        call1(
            platform::read_u32(vtable + 0x10) as usize,
            (this + 0x544) as u32,
        );
    }
    1
}
