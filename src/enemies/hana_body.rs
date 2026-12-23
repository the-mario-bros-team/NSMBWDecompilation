//! `dHanaBody_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B7C50
// ---------------------------------------------------------------------------

/// Tears a stage-element object down to its base vtable and frees it.
///
/// The motion block at `+0x240` is cleared, the base vtable `0x803158D8` is
/// installed, the two linked sub-objects at `+0xC4`/`+0x168` are destroyed and
/// released, the `+0x48` interface is detached and the `+8` node is cleared.
/// A positive `count` finally hands the object to `operator delete`.
///
/// # Original
/// - Ghidra: `FUN_800b7c50` at `0x800B7C50` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b7c50_FUN_800b7c50.c`
/// - observed: `FUN_80166a70(param_1 + 0x90, 0xffffffff);`,
///   `*param_1 = &DAT_803158d8;`, `FUN_8008c380(param_1 + 0x31);`,
///   `FUN_8008c380(param_1 + 0x5a);`, the two `FUN_8008c260(..., 0xffffffff)`
///   calls, `FUN_80168d80(param_1 + 0x12, 0)`, `FUN_80169d20(param_1 + 2,
///   0xffffffff)` and `FUN_802b9280(param_1)`. The second `param_1 != 0` test
///   repeats the outer one and is omitted.
///
/// # Arguments
/// - `this`: object to tear down (`0` is accepted).
/// - `count`: when positive, the object is also freed.
///
/// # Returns
/// `this`, so destructor chains can keep using it.
///
/// # Side effects
/// Six teardown calls, one vtable store and one optional free.
///
/// # Safety
/// A non-zero `this` must be a live object of this layout.
///
/// # Confidence
/// high - every offset and call is literal; the word offsets are multiplied by
/// four in the Rust body.
pub unsafe fn d_hana_body_destruct(this: usize, count: i32) -> usize {
    if this != 0 {
        platform::call2(W88_MOTION_CLEAR, (this + 0x240) as u32, 0xffff_ffff);
        write_u32(this, W88_VT_803158D8 as u32);
        platform::call1(W88_SUB_DESTROY, (this + 0xc4) as u32);
        platform::call1(W88_SUB_DESTROY, (this + 0x168) as u32);
        platform::call2(W88_SUB_RELEASE, (this + 0x168) as u32, 0xffff_ffff);
        platform::call2(W88_SUB_RELEASE, (this + 0xc4) as u32, 0xffff_ffff);
        if this + 0x48 != 0 {
            platform::call2(W88_INTERFACE_DETACH, (this + 0x48) as u32, 0);
        }
        platform::call2(W88_NODE_CLEAR, (this + 8) as u32, 0xffff_ffff);
        if count > 0 {
            platform::call1(W88_OPERATOR_DELETE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B7B10
// ---------------------------------------------------------------------------

/// Submits the record's count as a scaled float to `0x80168FE0`.
///
/// # Original
/// - Ghidra: `FUN_800b7b10` at `0x800B7B10` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b7b10_FUN_800b7b10.c`
/// - observed: `FUN_80168fe0((double)(*(float *)(unaff_r2 + -0x6a60) *
///   (float)((double)CONCAT44(0x43300000, *(int *)(param_1 + 0x270) + 1U ^
///   0x80000000) - *(double *)(unaff_r2 + -0x6a68))),param_1 + 0x48);`.
///
/// # Arguments
/// - `this`: record; `+0x270` is the count and `+0x48` the destination.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call on `0x80168FE0`.
///
/// # Safety
/// `this+0x270` must be readable and `this+0x48` must be a valid target for
/// that call.
///
/// # Confidence
/// medium - the arithmetic is the literal word-to-float idiom times `0x6A60`;
/// what `0x80168FE0` writes at `+0x48` is inferred.
pub unsafe fn d_hana_body_init_dush_frame(this: usize) {
    // observed: `CONCAT44(0x43300000, word ^ 0x80000000) - 2^52` is `word`.
    let count = crate::game::layouts::DActor::at(this as usize).bc().unk_84().wrapping_add(1);
    // observed 0x800B7B38: `xoris r0,r0,0x8000` against the 2^52+2^31 bias at
    // 0x8042C618 - a signed int -> float conversion of `count + 1`.
    let value = read_f32(W94_F_COUNT_SCALE) * count as i32 as f32;
    w94_call_f64_u32(0x8016_8FE0, value as f64, (this + 0x48) as u32);
}
