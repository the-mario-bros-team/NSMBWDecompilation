//! `daLiftDownOnBase_c`: 6 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::player::*;
use crate::game::layouts::{DaLiftDownOnBaseNode};


// ---------------------------------------------------------------------------
// 0x80043430 - release a state descriptor, then the object
// ---------------------------------------------------------------------------

/// Second copy of the `0x800418C0` shape: release the state descriptor with
/// `0x8015F800`, then free `this` when `destroy` is positive.
///
/// # Original
/// - Ghidra: `FUN_80043430` at `0x80043430` (88 bytes)
/// - Symbol: `sFStateID_c<daLiftDownOnBase_c>::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/80043430_FUN_80043430.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and may call `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object accepted by both callees.
///
/// # Confidence
/// high - the body is textually identical to `FUN_800418C0`, four bytes
/// shorter because of alignment.
pub unsafe fn state_id_destroy_80043430(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this as u32, 0);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80043490 - release a state descriptor, then the object (second copy)
// ---------------------------------------------------------------------------

/// Third copy of the `0x800418C0` shape. The decompiled body is identical to
/// [`state_id_destroy_80043430`]; only the recorded size differs.
///
/// # Original
/// - Ghidra: `FUN_80043490` at `0x80043490` (92 bytes)
/// - Symbol: `sFStateVirtualID_c<daLiftDownOnBase_c>::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/80043490_FUN_80043490.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and may call `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object accepted by both callees.
///
/// # Confidence
/// medium - the body matches `FUN_80043430` line for line, but the recorded
/// size is four bytes larger and the extra instruction is not visible in the
/// decompilation.
pub unsafe fn state_virtual_id_destroy_80043490(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this as u32, 0);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800435D0 - walk a `+0x30` child chain looking for a failed probe
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` children, stopping at the first one whose virtual
/// slot `+0x0C` reports success, and recurses one level when all five report
/// failure.
///
/// This is the second copy of [`state_virtual_id_super_id_80041a00`]: same five unrolled probes, same
/// return value (the parent of the child that was probed) and same recursion.
///
/// # Original
/// - Ghidra: `FUN_800435D0` at `0x800435D0` (224 bytes)
/// - Symbol: `sFStateVirtualID_c<daLiftDownOnBase_c>::superID( void ) const`
/// - Evidence: `work/ghidra/main-gb/export/800435d0_FUN_800435d0.c`
///
/// # Arguments
/// - `this`: head of the chain.
///
/// # Returns
/// The node whose child probe succeeded, or the value the recursive call
/// returns from the deeper level.
///
/// # Side effects
/// Calls vtable slot `+0x0C` once per probed child. No memory is written.
///
/// # Safety
/// Every reachable node must be readable at `+0x30`, and each child must hold a
/// vtable pointer in its first word whose `+0x0C` entry is callable with the
/// child as its only argument.
///
/// # Confidence
/// medium - the five probes and the recursion are literal; the export prints the
/// virtual calls with no argument, so the receiver is inferred from the standard
/// `lwz r3, 0x30(rN); lwz r12, 0(r3)` call sequence, exactly as for
/// [`state_virtual_id_super_id_80041a00`].
pub unsafe fn state_virtual_id_super_id_800435d0(this: usize) -> usize {
    let mut node = this;
    let mut probe = 0;
    // observed: four unrolled probes, each advancing to the child it tested.
    while probe < 4 {
        let child = DaLiftDownOnBaseNode::at(node as usize).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let method = platform::read_u32(vtable + 0xC) as usize;
        if platform::call1(method, child as u32) != 0 {
            return node;
        }
        // 0x80043600: `+0x30` is loaded again after the probe.
        node = DaLiftDownOnBaseNode::at(node as usize).unk_30() as usize;
        probe += 1;
    }
    // observed: the fifth probe decides between returning `node` and recursing.
    let child = DaLiftDownOnBaseNode::at(node as usize).unk_30() as usize;
    let vtable = platform::read_u32(child) as usize;
    let method = platform::read_u32(vtable + 0xC) as usize;
    if platform::call1(method, child as u32) != 0 {
        return node;
    }
    // 0x80043684: `+0x30` is loaded again after the probe.
    let next = DaLiftDownOnBaseNode::at(node as usize).unk_30() as usize;
    crate::platform::in_frame(0x8004_35D0, || state_virtual_id_super_id_800435d0(next))
}

// ---------------------------------------------------------------------------
// 0x800436B0 - compare the object's name with a path, ignoring the prefix
// ---------------------------------------------------------------------------

/// Compares the text after the last `:` of the object's own name with the text
/// after the last `:` of `path`.
///
/// Same convention as [`state_id_is_same_name_80041ae0`], with one difference: this copy does not
/// test the name's `strrchr` result for null and always adds one to it, so a
/// colon-free name would compare from address `1`.
///
/// # Original
/// - Ghidra: `FUN_800436B0` at `0x800436B0` (136 bytes)
/// - Symbol: `sFStateID_c<daLiftDownOnBase_c>::isSameName( const char* ) const`
/// - Evidence: `work/ghidra/main-gb/export/800436b0_FUN_800436b0.c`
///
/// # Arguments
/// - `this`: object whose first word is a vtable pointer.
/// - `path`: NUL-terminated `prefix:suffix` string.
///
/// # Returns
/// `true` when both suffixes are byte-identical.
///
/// # Side effects
/// One virtual call; nothing is written.
///
/// # Safety
/// `this` must be a live object whose slot `+0x20` returns a NUL-terminated
/// name. `path` must contain a `:`, otherwise the comparison starts at `1`.
///
/// # Confidence
/// high - the two `strrchr` calls, the unconditional `+1` on the name and the
/// `strcmp == 0` test are literal; the callees are the already-translated
/// [`crate::engine::main_loop::strrchr`] and
/// [`crate::engine::main_loop::strcmp_802e1ab4`].
pub unsafe fn state_id_is_same_name_800436b0(this: usize, path: usize) -> bool {
    let mut suffix = path;
    let colon = crate::engine::main_loop::strrchr(path, 0x3A);
    if colon != 0 {
        suffix = colon + 1;
    }
    let vtable = platform::read_u32(this) as usize;
    let method = platform::read_u32(vtable + vslot::SF_STATE_IDC_DA_LIFT_DOWN_ON_BASE_C_GET_NAME) as usize;
    let name = platform::call1(method, this as u32) as usize;
    // observed: `+1` is applied without the null test [`state_id_is_same_name_80041ae0`] performs.
    let name_colon = crate::engine::main_loop::strrchr(name, 0x3A);
    crate::engine::main_loop::strcmp_802e1ab4(name_colon + 1, suffix) == 0
}

// ---------------------------------------------------------------------------
// 0x80043770 - pointer-to-member forwarder
// ---------------------------------------------------------------------------

/// Pointer-to-member forwarder, byte-identical to [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Original
/// - Ghidra: `FUN_80043770` at `0x80043770` (48 bytes)
/// - Symbol: `sFStateID_c<daLiftDownOnBase_c>::executeState( daLiftDownOnBase_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80043770_FUN_80043770.c`
///
/// # Arguments
/// Same as [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same as [`s_f_state_id_da_en_togezo_base_finalize_state`]; the hidden `r12` descriptor is not modelled.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `first` and forwards `second` as the receiver.
pub unsafe fn state_id_execute_state_80043770(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

// ---------------------------------------------------------------------------
// 0x800437A0 - pointer-to-member forwarder
// ---------------------------------------------------------------------------

/// Pointer-to-member forwarder, byte-identical to [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Original
/// - Ghidra: `FUN_800437A0` at `0x800437A0` (48 bytes)
/// - Symbol: `sFStateID_c<daLiftDownOnBase_c>::finalizeState( daLiftDownOnBase_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/800437a0_FUN_800437a0.c`
///
/// # Arguments
/// Same as [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same as [`s_f_state_id_da_en_togezo_base_finalize_state`]; the hidden `r12` descriptor is not modelled.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `first` and forwards `second` as the receiver.
pub unsafe fn state_id_finalize_state_800437a0(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
