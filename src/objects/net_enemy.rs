//! `daNetEnemy_c`: 6 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::player::*;
use crate::game::layouts::{DaNetEnemyNode};


// ---------------------------------------------------------------------------
// 0x80044E50 / 0x80044EB0 - release a state descriptor, then the object
// ---------------------------------------------------------------------------

/// Releases the state descriptor held by `this` through `0x8015F800` and then,
/// when `destroy` is positive, frees `this` itself.
///
/// Third copy of the [`state_virtual_id_destroy_800418c0`] shape; the body is textually identical.
///
/// # Original
/// - Ghidra: `FUN_80044E50` at `0x80044E50` (88 bytes)
/// - Symbol: `sFStateID_c<daNetEnemy_c>::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/80044e50_FUN_80044e50.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` whenever `this` is non-null, then may call
/// `0x802B9280(this)`. The descriptor release runs even when `destroy` is zero.
///
/// # Safety
/// `this` must be a live object accepted by both callees.
///
/// # Confidence
/// high - the comma-expression in the guard and both call shapes are literal and
/// match [`state_virtual_id_destroy_800418c0`].
pub unsafe fn state_id_destroy_80044e50(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this as u32, 0);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

/// Releases the state descriptor held by `this` through `0x8015F800` and then,
/// when `destroy` is positive, frees `this` itself.
///
/// Fourth copy of the [`state_virtual_id_destroy_800418c0`] shape; identical to [`state_id_destroy_80044e50`] and
/// four bytes longer because of alignment.
///
/// # Original
/// - Ghidra: `FUN_80044EB0` at `0x80044EB0` (92 bytes)
/// - Symbol: `sFStateVirtualID_c<daNetEnemy_c>::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/80044eb0_FUN_80044eb0.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` whenever `this` is non-null, then may call
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object accepted by both callees.
///
/// # Confidence
/// high - the body is textually identical to `FUN_80044E50`.
pub unsafe fn state_virtual_id_destroy_80044eb0(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this as u32, 0);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80044FF0 - walk a `+0x30` chain looking for a failed probe
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` children, stopping at the first one whose virtual
/// slot `+0x0C` reports success, and recurses one level when all five fail.
///
/// This is the argument-free sibling of [`state_virtual_id_super_id_80041a00`]; the export is five
/// unrolled `if` blocks, folded into the same loop shape.
///
/// # Original
/// - Ghidra: `FUN_80044FF0` at `0x80044FF0` (224 bytes)
/// - Symbol: `sFStateVirtualID_c<daNetEnemy_c>::superID( void ) const`
/// - Evidence: `work/ghidra/main-gb/export/80044ff0_FUN_80044ff0.c`
///
/// # Arguments
/// - `this`: head of the chain.
///
/// # Returns
/// The node whose child probe succeeded, or the deeper recursion's result.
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
/// medium - the five probes and the recursion are literal; the export prints
/// the virtual calls without arguments, so the receiver is inferred from the
/// `lwz r3, 0x30(rN); lwz r12, 0(r3)` sequence.
pub unsafe fn state_virtual_id_super_id_80044ff0(this: usize) -> usize {
    let mut node = this;
    let mut probe = 0;
    while probe < 4 {
        let child = DaNetEnemyNode::at(node as usize).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let method = platform::read_u32(vtable + 0xC) as usize;
        if platform::call1(method, child as u32) != 0 {
            return node;
        }
        // 0x80045020: `+0x30` is loaded again after the probe.
        node = DaNetEnemyNode::at(node as usize).unk_30() as usize;
        probe += 1;
    }
    let child = DaNetEnemyNode::at(node as usize).unk_30() as usize;
    let vtable = platform::read_u32(child) as usize;
    let method = platform::read_u32(vtable + 0xC) as usize;
    if platform::call1(method, child as u32) != 0 {
        return node;
    }
    // 0x800450A4: `+0x30` is loaded again after the probe.
    let next = DaNetEnemyNode::at(node as usize).unk_30() as usize;
    crate::platform::in_frame(0x8004_4FF0, || state_virtual_id_super_id_80044ff0(next))
}

// ---------------------------------------------------------------------------
// 0x800450D0 - compare the object's name with a path, ignoring the prefix
// ---------------------------------------------------------------------------

/// Compares the text after the last `:` of the object's virtual name with the
/// text after the last `:` of `path`.
///
/// Same predicate as [`state_id_is_same_name_80041ae0`], but the receiver's first word is the
/// vtable pointer and the virtual call is slot `+0x20`.
///
/// # Original
/// - Ghidra: `FUN_800450D0` at `0x800450D0` (136 bytes)
/// - Symbol: `sFStateID_c<daNetEnemy_c>::isSameName( const char* ) const`
/// - Evidence: `work/ghidra/main-gb/export/800450d0_FUN_800450d0.c`
///
/// # Arguments
/// - `object`: object whose first word is a vtable pointer.
/// - `path`: NUL-terminated `prefix:suffix` string.
///
/// # Returns
/// `true` when both suffixes are byte-identical.
///
/// # Side effects
/// One virtual call; nothing is written.
///
/// # Safety
/// `object` must be live with slot `+0x20` returning a NUL-terminated name;
/// both strings must contain a `:` because the original adds one to the
/// `strrchr` result without testing it.
///
/// # Confidence
/// high - the two `strrchr` calls, the `+1` and the `strcmp == 0` test are
/// literal, and both callees are already translated in
/// [`crate::engine::main_loop`].
pub unsafe fn state_id_is_same_name_800450d0(object: usize, path: usize) -> bool {
    let mut other = path;
    // The virtual get-name call inherits r4 from the first string search.
    #[cfg(feature = "guest-memory")]
    let (colon, r4) = {
        let result = platform::call_registers(0x802E_1C40, &[other as u32, 0x3A], &[])
            .expect("state name search failed");
        (result.r3 as usize, result.r4)
    };
    #[cfg(not(feature = "guest-memory"))]
    let colon = platform::call2(0x802E_1C40, other as u32, 0x3A) as usize;
    if colon != 0 {
        other = colon + 1;
    }
    let vtable = platform::read_u32(object) as usize;
    let method = platform::read_u32(vtable + vslot::SF_STATE_IDC_DA_NET_ENEMY_C_GET_NAME) as usize;
    #[cfg(feature = "guest-memory")]
    let name = platform::call2(method, object as u32, r4);
    #[cfg(not(feature = "guest-memory"))]
    let name = platform::call1(method, object as u32);
    let name_colon = platform::call2(0x802E_1C40, name, 0x3A);
    platform::call2(0x802E_1AB4, name_colon.wrapping_add(1), other as u32) == 0
}

// ---------------------------------------------------------------------------
// 0x80045190 - pointer-to-member forwarder
// ---------------------------------------------------------------------------

/// Pointer-to-member forwarder, byte-identical to [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Original
/// - Ghidra: `FUN_80045190` at `0x80045190` (48 bytes)
/// - Symbol: `sFStateID_c<daNetEnemy_c>::executeState( daNetEnemy_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80045190_FUN_80045190.c`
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
pub unsafe fn state_id_execute_state_80045190(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

// ---------------------------------------------------------------------------
// 0x800451C0 - pointer-to-member forwarder
// ---------------------------------------------------------------------------

/// Pointer-to-member forwarder, byte-identical to [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Original
/// - Ghidra: `FUN_800451C0` at `0x800451C0` (48 bytes)
/// - Symbol: `sFStateID_c<daNetEnemy_c>::finalizeState( daNetEnemy_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/800451c0_FUN_800451c0.c`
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
pub unsafe fn state_id_finalize_state_800451c0(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
