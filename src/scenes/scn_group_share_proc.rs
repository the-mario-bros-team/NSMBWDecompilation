//! `dScnGroupShareProc_c`: 1 function.
//!
//! Moved from `src/game/path.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::path::*;
use crate::game::layouts::{UirScnGroupShareProcThis};


/// Prepares the model sub-object at `+8`, runs the shared actor base
/// initialiser, and stores one word at `+0x24` on success.
///
/// This is the sibling copy of `0x8000F270` in `game::actor`; the two bodies
/// are byte-identical and differ only in which translation unit emitted them.
///
/// # Original
/// - Ghidra: `FUN_8000F370` at `0x8000F370` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000f370_FUN_8000f370.c`
///
/// # Arguments
/// * `this` - object whose `+8` sub-object is prepared.
/// * `param_2` - word stored at `+0x24` when the base initialiser succeeds
///   (`// unknown:` role).
/// * `param_3` - forwarded to `0x8016A690`.
///
/// # Returns
/// `true` when `0x80164FD0` reports success, `false` otherwise.
///
/// # Side effects
/// Calls `0x8016A690(this+8, param_3, 0x20)` and
/// `0x80164FD0(this, this+8, 0)`; on success writes `+0x24`.
///
/// # Safety
/// `this` must be valid up to `+0x28` and acceptable to both callees.
///
/// # Confidence
/// high - the call order, operands and conditional store are explicit.
pub unsafe fn scn_group_share_proc_create(this: usize, param_2: u32, param_3: u32) -> bool {
    let this_fields = UirScnGroupShareProcThis::at(this);
    // observed 0x8000F384..0x8000F398: r4 = param_3, r5 = 0x20, r3 = this+8.
    call3(FN_8016A690, (this + 8) as u32, param_3, 0x20);

    // observed 0x8000F3A8: `bl 0x80007510`, the 4-byte thunk to 0x80164FD0.
    let ok = call3(FN_80164FD0, this as u32, (this + 8) as u32, 0);

    if ok != 0 {
        // observed 0x8000F3BC: `stw r31,0x24(r30)`.
        this_fields.set_unk_24(param_2);
    }

    ok != 0
}
