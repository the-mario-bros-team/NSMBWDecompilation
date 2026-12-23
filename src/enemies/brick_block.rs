//! `daEnBrickBlock_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DaEnBrickBlock};


/// Counts the `+0x6C0` timer down and retires the actor when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80a2d660` at `0x80A2D660` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d660_FUN_80a2d660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x1EC` is the shared body object, `+0x6C0` the `u16`
///   countdown, `+0x6C4` the path-update gate, `+0x534` the path sub-object and
///   `+0x366` the cleared byte.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Probes the body, then either retires the actor or decrements `+0x6C0` and
/// runs the `0x80A2D460` state tail. Updates the path when `+0x6C4 != 0`, runs
/// the post-step and clears `+0x366`.
///
/// # Safety
/// The actor, its body object and the path helpers must be live.
///
/// # Confidence
/// high - the `lhz`/`sth` reload-decrement, both guards, the five calls and the
/// final byte store are literal.
pub unsafe fn brick_block_count_down_and_retire_80a2d660(this: usize) -> u32 {
    let act = DActor::at(this);
    let brick = DaEnBrickBlock::at(this);
    let _ = call2(D_BC_CHECK_HEAD, act.bc().addr, 0);

    let count = brick.countdown();
    if count == 0 {
        let _ = call1(F_BASE_DELETE_REQUEST, this as u32);
    } else {
        brick.set_countdown(count.wrapping_sub(1));
        let _ = call1(crate::platform::rel(W136_FN_80A2D460), this as u32);
    }

    if brick.path_update_gate() != 0 {
        let _ = call1(D_BG_CTR_CALC, brick.path_addr());
    }

    let _ = call1(W136_FN_800217B0, this as u32);
    act.set_block_hit_pending(false);
    1
}

/// Selects the normal or alternate per-frame base on the `+0x666` category.
///
/// # Original
/// - Ghidra: `FUN_80a2d460` at `0x80A2D460` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d460_FUN_80a2d460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x666` is the category byte (`lbz`, so unsigned).
///
/// # Returns
/// The selected base's result.
///
/// # Side effects
/// Tail-branches to `0x80021600` when the category is `2`, else to
/// `0x800214F0`.
///
/// # Safety
/// The actor must be live for the selected base.
///
/// # Confidence
/// high - the unsigned load, the compare against `2` and both import addends
/// are literal; the two callees are the bases already named by
/// `bounce_block_on_hit_80a1c7a0`.
pub unsafe fn brick_block_bg_pon_check_by_category_80a2d460(this: usize) -> u32 {
    let brick = DaEnBrickBlock::at(this);
    if brick.category() == 2 {
        return call1(DA_EN_BLOCK_MAIN_OBJ_BG_PON_CHECK_JUMP, this as u32);
    }
    call1(DA_EN_BLOCK_MAIN_OBJ_BG_PON_CHECK, this as u32)
}
