//! `daSpinChildBase_c`: 10 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorStageFieldsS, DBaseActor, DaSpinChildBase};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80046070 - reset the member through 0x800671B0, then free
// ---------------------------------------------------------------------------

/// Resets the object's member state through `0x800671B0` and then, when
/// `destroy` is positive, returns it to the heap through `0x80162920`.
///
/// Fifth copy of the [`state_virtual_id_destroy_800418c0`] shape, with a different reset callee and a
/// different free.
///
/// # Original
/// - Ghidra: `FUN_80046070` at `0x80046070` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80046070_FUN_80046070.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800671B0(this, 0)` whenever `this` is non-null, then may call
/// `0x80162920(this)`.
///
/// # Safety
/// `this` must be a live object accepted by both callees.
///
/// # Confidence
/// high - the guard, the comma expression and both call targets are literal;
/// both constants already exist in this file (`W72_MEMBER_RESET_800671B0`,
/// `W72_HEAP_FREE_80162920`).
pub unsafe fn da_spin_child_base_destruct(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W72_MEMBER_RESET_800671B0, this as u32, 0);
        if destroy > 0 {
            platform::call1(W72_HEAP_FREE_80162920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80063820 - scan class 0x23C for a tag byte
// ---------------------------------------------------------------------------

/// Finds the first class-`0x23C` object whose byte `+0x438` equals `tag`.
///
/// The scan walks the class with `0x80162D50(0x23C, previous)`, starting from
/// `previous = 0`. It returns the object itself (not a copy), or `0` when the
/// class runs out.
///
/// # Original
/// - Ghidra: `FUN_80063820` at `0x80063820` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80063820_FUN_80063820.c`
/// - observed: `blr` at `0x80063874`, so the 88-byte size is the real extent.
///
/// # Arguments
/// - `tag`: value compared with the zero-extended byte `+0x438` (the compare is
///   `cmpl`, i.e. unsigned, on the full word).
///
/// # Returns
/// The matching object address, or `0`.
///
/// # Side effects
/// None beyond the class walk.
///
/// # Safety
/// The class chain returned by `0x80162D50` must be valid `0x23C` objects with
/// a readable `+0x438` byte.
///
/// # Confidence
/// high - the do/while shape, the class id, the byte offset and the unsigned
/// compare are literal.
pub unsafe fn da_spin_child_base_search_parent(tag: u32) -> usize {
    let mut object = 0usize;
    loop {
        object = platform::call2(FN_80162D50_E, 0x23C, object as u32) as usize;
        if object == 0 {
            return 0;
        }
        if tag == DaSpinChildBase::at(object as usize).unk_438() as u32 {
            return object;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80063880 - remember the anchor's first word
// ---------------------------------------------------------------------------

/// Stores the first word of `source` at `+0x3D0`; this is how the actor records
/// its current anchor handle.
///
/// # Original
/// - Ghidra: `FUN_80063880` at `0x80063880` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80063880_FUN_80063880.c`
/// - observed: `blr` at `0x80063888`, so the 12-byte size is the real extent.
///
/// # Arguments
/// - `this`: actor receiving the handle.
/// - `source`: object whose first word is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One word store.
///
/// # Safety
/// `this + 0x3D0` must be writable and `source` readable for four bytes.
///
/// # Confidence
/// high - the whole function is `lwz r0,0(r4)` / `stw r0,0x3D0(r3)` / `blr`.
pub unsafe fn da_spin_child_base_set_parent_info(this: usize, source: usize) {
    DaSpinChildBase::at(this).set_unk_3d0(platform::read_u32(source));
}

// ---------------------------------------------------------------------------
// 0x80063890 - drive one world axis from the anchor speed
// ---------------------------------------------------------------------------

/// Positions the actor on one world axis from the anchor's speed.
///
/// The amount is `anchor+0x434 * this+0x3D4`. The axis byte `+0x3DD` selects
/// the target:
///
/// * `0` - `+0xAC = +0x3D8 + amount`;
/// * `1` - `+0xAC = +0x3D8 - amount`;
/// * `2` - `+0xB0 = +0x3D8 + amount`;
/// * anything else - `+0xB0 = +0x3D8 - amount`.
///
/// Both axes use the same base coordinate `+0x3D8`; the original loads
/// `0x3D8(r3)` in all four paths.
///
/// # Original
/// - Ghidra: `FUN_80063890` at `0x80063890` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80063890_FUN_80063890.c`
/// - observed: `blr` at `0x800638F8`, so the 108-byte size is the real extent.
///
/// # Arguments
/// - `this`: actor; reads the rate `+0x3D4`, the base `+0x3D8` and the axis byte
///   `+0x3DD`.
/// - `anchor`: object whose `+0x434` float is the speed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `f32` store to `+0xAC` or `+0xB0`.
///
/// # Safety
/// `this` and `anchor` must be live; `this + 0xAC` writable.
///
/// # Confidence
/// high - the `lbz` axis switch, the single `fmuls` and the four
/// `fadds`/`fsubs` + `stfs` pairs are literal.
pub unsafe fn da_spin_child_base_move_with_parent(this: usize, anchor: usize) {
    let spin_child_base = DaSpinChildBase::at(this);
    let base_actor = DBaseActor::at(this);
    let axis = spin_child_base.unk_3dd();
    let amount = DActorStageFieldsS::at(anchor).unk_434() * spin_child_base.unk_3d4();
    let base = spin_child_base.unk_3d8();

    match axis {
        0 => base_actor.pos().set_x(base + amount),
        1 => base_actor.pos().set_x(base - amount),
        2 => base_actor.pos().set_y(base + amount),
        _ => base_actor.pos().set_y(base - amount),
    }
}

// ---------------------------------------------------------------------------
// 0x80063900 - resolve the anchor handle and re-apply the drive
// ---------------------------------------------------------------------------

/// Resolves the anchor handle at `+0x3D0` and, when it resolves, re-applies
/// [`da_spin_child_base_move_with_parent`].
///
/// # Original
/// - Ghidra: `FUN_80063900` at `0x80063900` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80063900_FUN_80063900.c`
/// - observed: `blr` at `0x80063950`, so the 84-byte size is the real extent.
///
/// # Arguments
/// - `this`: actor with the handle at `+0x3D0` and the drive fields.
///
/// # Returns
/// The resolved object, or `0` when `0x80162D00` found no live object for the
/// handle.
///
/// # Side effects
/// The `0x80162D00` lookup and, on success, one axis write.
///
/// # Safety
/// `this` must be live; the handle must be a valid registry id or `0`.
///
/// # Confidence
/// high - one lookup call, one guarded call and the returned register are the
/// whole body.
pub unsafe fn da_spin_child_base_move_with_parent_3900(this: usize) -> usize {
    let anchor = platform::call1(FN_80162D00_E, DaSpinChildBase::at(this).unk_3d0()) as usize;
    if anchor != 0 {
        da_spin_child_base_move_with_parent(this, anchor);
    }
    anchor
}

// ---------------------------------------------------------------------------
// 0x80063960 - attach a found anchor and rebuild its pose
// ---------------------------------------------------------------------------

/// Attaches the tag's anchor object to this actor and re-binds the model
/// context.
///
/// When [`da_spin_child_base_search_parent`] finds an object, its first word is stored through
/// [`da_spin_child_base_set_parent_info`], the axis drive is applied through [`da_spin_child_base_move_with_parent`], and the
/// model context `+0x394` receives `0x80355E10` through slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80063960` at `0x80063960` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80063960_FUN_80063960.c`
/// - observed: `blr` at `0x800639D8`, so the 124-byte size is the real extent.
///
/// # Arguments
/// - `this`: actor.
/// - `tag`: tag byte passed to [`da_spin_child_base_search_parent`].
///
/// # Returns
/// The found object, or `0` when the scan failed (in which case nothing is
/// written).
///
/// # Side effects
/// Two word/float writes plus one model-context dispatch.
///
/// # Safety
/// `this` must be live with a valid `+0x394` context; the `0x23C` class chain
/// must be readable.
///
/// # Confidence
/// high - the two direct calls, the `lis/addi 0x8035,0x5E10` argument and the
/// `+0x18` context slot are literal; `// unknown:` the contents of
/// `0x80355E10` (BSS) are not decoded here.
pub unsafe fn da_spin_child_base_set_parent_info_3960(this: usize, tag: u32) -> usize {
    let anchor = crate::platform::in_frame(0x8006_3820, || da_spin_child_base_search_parent(tag));
    if anchor != 0 {
        da_spin_child_base_set_parent_info(this, anchor);
        da_spin_child_base_move_with_parent(this, anchor);
        call_interface_slot(this + W211A_MODEL_CONTEXT, 0x18, DAT_80355E10_A as u32);
    }
    anchor
}

// ---------------------------------------------------------------------------
// 0x80063AC0 - per-frame update
// ---------------------------------------------------------------------------

/// Per-frame update: run the track step, then either finish the anchor path or
/// switch to the falling branch.
///
/// Sequence:
/// 1. `0x80064F50(this, 0)`; a non-zero result ends the frame and returns `1`;
/// 2. with no anchor handle (`+0x3D0 == 0`) or a successful
///    [`da_spin_child_base_move_with_parent_3900`], the model context `+0x394` is committed through slot
///    `+0x10` and class slot `+0xE8` runs on `this`;
/// 3. otherwise `0x80064D10(this, 1)` switches the actor to its falling branch;
/// 4. returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80063ac0` at `0x80063AC0` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80063ac0_FUN_80063ac0.c`
/// - observed: `blr` at `0x80063B58`, so the 156-byte size is the real extent.
///
/// # Arguments
/// - `this`: actor.
///
/// # Returns
/// Always `1`, the C constant.
///
/// # Side effects
/// One track step; then either two virtual calls or one fall switch.
///
/// # Safety
/// `this` must be a live actor with valid `+0x394` context and `+0x60` vtable.
///
/// # Confidence
/// high - the guard order, the null test on `+0x3D0`, the two vtable bases
/// (`+0x394` for slot `+0x10`, `+0x60` for slot `+0xE8`) and the `1` argument of
/// `0x80064D10` are literal.
pub unsafe fn da_spin_child_base_execute(this: usize) -> u32 {
    if platform::call2(FN_80064F50_A, this as u32, 0) != 0 {
        return 1;
    }

    if DaSpinChildBase::at(this).unk_3d0() == 0 || crate::platform::in_frame(0x8006_3900, || da_spin_child_base_move_with_parent_3900(this)) != 0 {
        call_interface_slot0(this + W211A_MODEL_CONTEXT, 0x10);
        w211a_class_slot(this, 0xE8);
    } else {
        platform::call2(FN_80064D10_A, this as u32, 1);
    }

    1
}

// ---------------------------------------------------------------------------
// 0x80063E00 - release and optionally free
// ---------------------------------------------------------------------------

/// Releases `this` through `0x8015F800(this, 0)` and, when `destroy` is
/// positive, frees the block through `0x802B9280`. Returns `this` unchanged, so
/// the original can be used as an ordinary destructor helper.
///
/// # Original
/// - Ghidra: `FUN_80063e00` at `0x80063E00` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80063e00_FUN_80063e00.c`
/// - observed: `blr` at `0x80063E54`, so the 88-byte size is the real extent.
///
/// # Arguments
/// - `this`: object to release; `0` is accepted and skips both calls.
/// - `destroy`: signed count; only values `> 0` free the block.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Always `0x8015F800` on a non-null `this` (when the block is not freed it is
/// reset in place); `0x802B9280` when `destroy > 0`.
///
/// # Safety
/// `this` must be null or a live object of this family; after a positive
/// `destroy` the pointer must not be used again.
///
/// # Confidence
/// high - the null test, the signed `> 0` compare and the two call targets are
/// literal, and the shape matches the already-translated release/free pairs
/// (`da_rot_objs_base_destruct`, `fn_800622e0`).
pub unsafe fn s_f_state_id_c_da_spin_child_base_c_dt(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this as u32, 0);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80063F20 - invoke the member pointer at `owner + 0x18`
// ---------------------------------------------------------------------------

/// Invokes the pointer-to-member function embedded at `owner + 0x18` with
/// `object` as the receiver and `object`/`owner` as its two arguments.
///
/// The original sets `r5 = owner`, `r3 = r4 = object`, `r12 = owner + 0x18`
/// and tail-calls the member-pointer thunk `0x802DCBFC`; see
/// [`invoke_pmf_d`].
///
/// # Original
/// - Ghidra: `FUN_80063F20` at `0x80063F20` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80063f20_FUN_80063f20.c`
///
/// # Arguments
/// - `owner`: object holding the 12-byte member-pointer record at `+0x18`.
/// - `object`: receiver, passed in `r3` and `r4`.
///
/// # Returns
/// Nothing; the thunk tail-calls the target and the result is discarded.
///
/// # Side effects
/// One indirect call whose arguments are `(object, object, owner)`.
///
/// # Safety
/// `owner + 0x18` must hold a live member-pointer record and the selected
/// method must accept `(this, u32, u32)`.
///
/// # Confidence
/// high - the three register moves, the `addi r12` and the `bl 0x802DCBFC`
/// are literal, and the body is byte-identical to the wave-210 twin
/// `0x80062090` with only the `addi` displacement changed. Prologue 16 bytes,
/// `blr` at `0x80063F4C` (real body 44 bytes; the `functions.tsv` 48 includes
/// the 4-byte alignment pad that fills `0x80063F4C..0x80063F50`).
pub unsafe fn s_f_state_id_c_da_spin_child_base_c_execute_state(owner: usize, object: usize) {
    invoke_pmf_d(owner + 0x18, object, object as u32, owner as u32);
}

// ---------------------------------------------------------------------------
// 0x80063F50 - invoke the member pointer at `owner + 0x24`
// ---------------------------------------------------------------------------

/// Invokes the pointer-to-member function at `owner + 0x24`; the twin of
/// [`s_f_state_id_c_da_spin_child_base_c_execute_state`] for the next member-pointer slot.
///
/// # Original
/// - Ghidra: `FUN_80063F50` at `0x80063F50` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80063f50_FUN_80063f50.c`
///
/// # Arguments
/// - `owner`: object holding the 12-byte member-pointer record at `+0x24`.
/// - `object`: receiver, passed in `r3` and `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One indirect call whose arguments are `(object, object, owner)`.
///
/// # Safety
/// `owner + 0x24` must hold a live member-pointer record and the selected
/// method must accept `(this, u32, u32)`.
///
/// # Confidence
/// high - the only difference from `0x80063F20` is `addi r12,r5,0x24`.
/// Prologue 16 bytes, `blr` at `0x80063F7C` (real body 44 bytes; 48 in
/// `functions.tsv` with the pad).
pub unsafe fn s_f_state_id_c_da_spin_child_base_c_finalize_state(owner: usize, object: usize) {
    invoke_pmf_d(owner + 0x24, object, object as u32, owner as u32);
}
