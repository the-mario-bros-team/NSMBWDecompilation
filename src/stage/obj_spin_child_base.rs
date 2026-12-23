//! `daObjSpinChildBase_c`: 1 function.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DaObjSpinChildBase};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80045EF0 - tick the `+0x3E0` sub-object
// ---------------------------------------------------------------------------

/// Runs the `0x8007F950` update on the sub-object at `+0x3E0` and reports
/// success.
///
/// # Original
/// - Ghidra: `FUN_80045EF0` at `0x80045EF0` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80045ef0_FUN_80045ef0.c`
///
/// # Arguments
/// - `this`: actor. `+0x3E0` is a sub-object handed to the update routine.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x8007F950(this + 0x3E0)`; whatever it writes is its own.
///
/// # Safety
/// `this` must be a live actor whose `+0x3E0` sub-object is accepted by
/// `0x8007F950`.
///
/// # Confidence
/// high - the single call, its argument and the constant return are literal;
/// only the callee's own role is `// unknown:`.
pub unsafe fn da_obj_spin_child_base_do_delete(this: usize) -> u32 {
    platform::call1(0x8007_F950, (this + DaObjSpinChildBase::OFFSET_UNK_3E0) as u32);
    1
}
