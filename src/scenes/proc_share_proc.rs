//! `dProcShareProc_c`: 1 function.
//!
//! Moved from `src/game/actor.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::actor::*;
use crate::game::layouts::{UirProcShareProcThis};


/// Constructor variant that first prepares a sub-object at `this+8`, then runs
/// the shared actor base initialiser and stores one word at `+0x24`.
///
/// The body is byte-identical to `0x8000F370`; the two addresses differ only in
/// which translation unit's inline copy the compiler emitted.
///
/// # Original
/// - Ghidra: `FUN_8000F270` at `0x8000F270` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000f270_FUN_8000f270.c`
///
/// # Arguments
/// * `this` - new object; `this+8` is the model/scene sub-object.
/// * `param_2` - word stored at `+0x24` when construction succeeds (role
///   `// unknown:`).
/// * `param_3` - forwarded to the sub-object setup `0x8016A690`.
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
pub unsafe fn proc_share_proc_create(this: usize, param_2: u32, param_3: u32) -> bool {
    let this_fields = UirProcShareProcThis::at(this);
    // observed 0x8000F280: `0x8016A690(this + 8, param_3, 0x20)`.
    call3(FN_8016A690, (this + 8) as u32, param_3, 0x20);

    // observed 0x8000F290: `bl 0x80007510`, the shared 4-byte thunk to
    // 0x80164FD0; r4 is `this + 8`.
    let ok = call3(FN_80164FD0, this as u32, (this + 8) as u32, 0);

    if ok != 0 {
        // observed 0x8000F2A0: store param_2 at +0x24 only on success.
        this_fields.set_unk_24(param_2);
    }

    ok != 0
}
