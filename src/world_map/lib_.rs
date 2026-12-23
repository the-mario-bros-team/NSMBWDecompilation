//! `dWmLib`: 1 function.
//!
//! Moved from `src/game/actor.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::actor::*;


// ===========================================================================
// 4. Actor release helpers and intrusive node list (0x80014200..0x80014970)
// ===========================================================================
//
// This block is a small C++ subsystem recovered from its own code:
//
// * four "delete when the signed release flag is positive" helpers, emitted
//   once per translation unit (`0x80014200`, `0x80014240`, `0x80014340`,
//   `0x800145F0`);
// * a registration/unregistration pair for the sub-objects of a scene node
//   (`0x80014380`, `0x80014480`);
// * four state-scaled accessors (`0x80014640`..`0x800147E0`);
// * an intrusive doubly-linked list (`0x80014820`..`0x80014910`), followed by
//   an adjacent vtable constructor (`0x80014970`) whose class is not named.
//
// List layout used by the four list functions:
//
// | offset | contents |
// |---|---|
// | `+0x00` | `u32` element count |
// | `+0x04` | pointer to the first node (the head) |
// | `+0x08` | pointer to the last node (the tail) |
//
// Node layout:
//
// | offset | contents |
// |---|---|
// | `+0x00` | next node toward the head |
// | `+0x04` | previous node toward the tail |

/// Releases `this` when the pointer is non-null and `release` is positive.
///
/// This is the smallest member of the CodeWarrior "release if positive"
/// family. The pointer is returned unchanged so callers can chain deletion.
///
/// # Original
/// - Ghidra: `FUN_80014200` at `0x80014200` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014200_FUN_80014200.c`
///
/// # Arguments
/// * `this` - object pointer, returned unchanged.
/// * `release` - signed release flag; freeing happens only when it is `> 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` on the guarded path.
///
/// # Safety
/// A non-null `this` with positive `release` must be a heap object that
/// `0x802B9280` can free.
///
/// # Confidence
/// high - the two guards and the return are explicit.
pub unsafe fn force_in_course_list_t_dtor(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        // observed 0x80014218: `bl 0x802b9280` with r3 still `this`.
        let _ = call1(FN_802B9280, this as u32);
    }
    this
}
