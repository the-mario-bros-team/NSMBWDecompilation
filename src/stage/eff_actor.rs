//! `dEffActor_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DEffActor, MVec3};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800908F0
// ---------------------------------------------------------------------------

/// Releases a stage block through its vtable.
///
/// Reinstalls `0x8031133C`, unlinks the `+0x54` list node and frees the block
/// when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_800908f0` at `0x800908F0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800908f0_FUN_800908f0.c`
/// - observed: `*param_1 = &DAT_8031133c; FUN_80160f60(r13-0x5790,
///   param_1+0x15); if (0 < param_2) FUN_802b9280(param_1);`
///
/// # Arguments
/// - `this`: block address, or 0.
/// - `size`: when positive, the block is freed.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be a live block whose list node is linked.
///
/// # Confidence
/// high - the vtable store, the unlink and the delete guard are explicit.
pub unsafe fn stage_block_release(this: usize, size: i32) -> usize {
    if this != 0 {
        write_u32(this, STAGE_BLOCK_VTABLE as u32);
        platform::call2(LIST_REMOVE, STAGE_BLOCK_LIST as u32, (this + DEffActor::OFFSET_UNK_54) as u32);
        if size > 0 {
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80092290
// ---------------------------------------------------------------------------

/// Adds a three-float offset to the block position.
///
/// # Original
/// - Ghidra: `FUN_80092290` at `0x80092290` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092290_FUN_80092290.c`
/// - observed: `+0x04 += offset[0]`, `+0x08 += offset[1]`,
///   `+0x0C += offset[2]`.
///
/// # Arguments
/// - `this`: block object.
/// - `offset`: address of three `f32` values.
///
/// # Safety
/// `offset` must be readable for 12 bytes; `this+4..+0xC` writable.
///
/// # Confidence
/// high - literal three-word add.
pub unsafe fn stage_block_position_add(this: usize, offset: usize) {
    let m_vec3 = MVec3::at(offset);
    let eff_actor = DEffActor::at(this);
    eff_actor.set_unk_4(eff_actor.unk_4() + read_f32(offset));
    eff_actor.set_unk_8(eff_actor.unk_8() + m_vec3.unk_4());
    eff_actor.set_unk_c(eff_actor.unk_c() + m_vec3.unk_8());
}

// ---------------------------------------------------------------------------
// 0x800922D0
// ---------------------------------------------------------------------------

/// Integrates the vertical velocity and clamps it to the block's floor.
///
/// # Original
/// - Ghidra: `FUN_800922d0` at `0x800922D0` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800922d0_FUN_800922d0.c`
/// - observed: `y += +0x3C`; if `y < +0x20`, `y = +0x20`.
///
/// # Arguments
/// - `this`: block object.
///
/// # Safety
/// `this+0x14`, `+0x20` and `+0x3C` must be readable/writable floats.
///
/// # Confidence
/// high - literal clamp.
pub unsafe fn stage_block_vertical_advance(this: usize) {
    let eff_actor = DEffActor::at(this);
    let mut y = eff_actor.unk_14() + eff_actor.unk_3c();
    eff_actor.set_unk_14(y);
    if eff_actor.unk_20() <= y {
        return;
    }
    y = eff_actor.unk_20();
    eff_actor.set_unk_14(y);
}
