//! `dActorMultiState_c`, an actor with two state machines.
//!
//! Like `dActorState_c` (`actor_state.rs`) with a second manager, so two states
//! can run side by side. The functions here are the destructors, the calls into
//! a state's methods and the state ID helpers for this class.
//!
//! Start at [`d_actor_multi_state_dtor`] and [`s_f_state_id_d_actor_multi_state_execute_state`].

#![allow(unused_imports)]

use crate::game::layouts::{ActUnkSFStateIdDActorMultiStateIsSameNameVtableView, ActUnkSFStateVirtualIdDActorMultiStateSuperIdVtableView};
use crate::game::layouts::{ActUnkSFStateVirtualIdDActorMultiStateSuperIdParent};
use crate::game::player::*;


// ===========================================================================
// Wave 212 lane C - the 0x80067270..0x80067A80 actor teardown cluster
// ===========================================================================
//
// Ten bodies from the same main.dol band:
//
// * 0x80067270 - three-member deleting destructor for one actor class
// * 0x80067510 / 0x80067550 - byte-identical "free the object" destructors
// * 0x80067740 / 0x80067770 / 0x800677A0 / 0x800677D0 / 0x80067800 - five
//   `0x802DCBFC` pointer-to-member forwarders that differ only in the member
//   descriptor offset baked into `r12` (+0x18, +0x0C, +0x24, +0x18, +0x0C)
// * 0x80067830 - the two-descriptor static registration function
// * 0x80067A80 - release-then-free destructor (the callback registered for the
//   first descriptor by 0x80067830)
//
// Every size was re-derived from the prologue and the closing `blr`; all ten
// match `work/ghidra/main-gb/export/functions.tsv` exactly, and none is a
// 16/20-byte prologue artefact. New constants are suffixed `_C`.

// ---------------------------------------------------------------------------
// 0x80067270 - deleting destructor with two sub-object members
// ---------------------------------------------------------------------------

/// Destructs a `dActorMultiState_c`: releases its two state machines, then the
/// `dActor_c` part, freeing it when `delete_flag` is positive.
///
/// # Original
/// - Ghidra: `FUN_80067270` at `0x80067270` (168 bytes)
/// - Symbol: `dActorMultiState_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80067270_FUN_80067270.c`
/// - Prologue 32 bytes at `0x80067270`, `blr` at `0x80067314`; real extent
///   0xA8 = 168 bytes, matching `functions.tsv`.
///
/// # Arguments
/// - `this`: actor object, or `0` (the whole body is skipped).
/// - `delete_flag`: signed; the heap free runs only when it is `> 0`
///   (`cmpi cr0,r30,0` + `bc 4,1`).
///
/// # Returns
/// `this` unchanged, including the null case (`mr r3,r29` before the epilogue).
///
/// # Side effects
/// Releases the two members at `+0x3EC` and `+0x3B0` through `0x8015F9F0`,
/// destroys the base model with `0x800642B0(this, 0)`, and calls
/// `0x80162920(this)` when `delete_flag > 0`.
///
/// # Safety
/// `this` must be a live object of this class, or `0`; both members must be
/// valid helper objects when their adjusted pointers are non-null.
///
/// # Confidence
/// high - the null gates, the two member offsets (`+0x3EC`, `+0x3B0`), the base
/// destructor and the `0 < delete_flag` test are literal. The `-0x394`/`-0x3D4`
/// values Ghidra prints are just the negative forms of the adjusted-pointer
/// tests.
pub unsafe fn d_actor_multi_state_dtor(this: usize, delete_flag: i32) -> usize {
    if this != 0 {
        // r31 = this + 0x394; the compiler null-tests each adjusted pointer.
        let member_owner = this.wrapping_add(0x394);
        if member_owner != 0 {
            let first = member_owner.wrapping_add(0x40);
            if first != 0 && first.wrapping_add(0x18) != 0 {
                platform::call2(
                    W72_MEMBER_RELEASE_8015F9F0,
                    first.wrapping_add(0x18) as u32,
                    0,
                );
            }
            let second = member_owner.wrapping_add(0x4);
            if second != 0 && second.wrapping_add(0x18) != 0 {
                platform::call2(
                    W72_MEMBER_RELEASE_8015F9F0,
                    second.wrapping_add(0x18) as u32,
                    0,
                );
            }
        }
        platform::call2(W72_MEMBER_RESET_800642B0, this as u32, 0);
        if delete_flag > 0 {
            platform::call1(W72_HEAP_FREE_80162920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80067510 / 0x80067550 - identical one-line delete helpers
// ---------------------------------------------------------------------------

/// Destructs the state factory, freeing it when `delete_flag` is positive.
///
/// # Original
/// - Ghidra: `FUN_80067510` at `0x80067510` (64 bytes)
/// - Symbol: `sFStateFct_c<dActorMultiState_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80067510_FUN_80067510.c`
/// - Prologue 16 bytes, `blr` at `0x8006754C`; real extent 0x40 = 64 bytes.
///
/// # Arguments
/// - `this`: object, or `0` (skips the free).
/// - `delete_flag`: signed; the free runs only when it is `> 0`.
///
/// # Returns
/// `this` unchanged (`r3` is never rewritten before the epilogue).
///
/// # Side effects
/// Conditionally calls `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live block owned by the `0x802B9280` allocator, or `0`.
///
/// # Confidence
/// high - three tests and one call; the callee receives the untouched incoming
/// `r3`.
pub unsafe fn s_f_state_fct_d_actor_multi_state_dtor(this: usize, delete_flag: i32) -> usize {
    if this != 0 && delete_flag > 0 {
        platform::call1(DEALLOC_802B9280, this as u32);
    }
    this
}

/// Destructs a state (`sFState_c`), freeing it when `delete_flag` is positive.
///
/// # Original
/// - Ghidra: `FUN_80067550` at `0x80067550` (64 bytes)
/// - Symbol: `sFState_c<dActorMultiState_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80067550_FUN_80067550.c`
/// - Prologue 16 bytes, `blr` at `0x8006758C`; real extent 0x40 = 64 bytes.
///
/// # Arguments
/// Same as [`s_f_state_fct_d_actor_multi_state_dtor`].
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Conditionally calls `0x802B9280(this)`.
///
/// # Safety
/// As [`s_f_state_fct_d_actor_multi_state_dtor`].
///
/// # Confidence
/// high - byte-identical to [`s_f_state_fct_d_actor_multi_state_dtor`].
pub unsafe fn s_f_state_d_actor_multi_state_dtor(this: usize, delete_flag: i32) -> usize {
    if this != 0 && delete_flag > 0 {
        platform::call1(DEALLOC_802B9280, this as u32);
    }
    this
}

/// Runs a state's finalize method on an actor (`sFStateID_c::finalizeState`).
///
/// # Original
/// - Ghidra: `FUN_800677A0` at `0x800677A0` (48 bytes)
/// - Symbol: `sFStateID_c<dActorMultiState_c>::finalizeState(dActorMultiState_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/800677a0_FUN_800677a0.c`
/// - Prologue 16 bytes, `blr` at `0x800677CC`; real extent 0x30 = 48 bytes.
///
/// # Arguments
/// As [`s_f_state_id_d_actor_state_execute_state`], except the descriptor word is at `first + 0x24`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)` with `r12 = first + 0x24`.
///
/// # Safety
/// As [`s_f_state_id_d_actor_state_execute_state`], with the descriptor at `first + 0x24`.
///
/// # Confidence
/// high - same shape as [`s_f_state_id_d_actor_state_execute_state`]; only the `+0x24` descriptor offset
/// differs.
pub unsafe fn s_f_state_id_d_actor_multi_state_finalize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Runs a state's execute method on an actor (`sFStateID_c::executeState`).
///
/// # Original
/// - Ghidra: `FUN_800677D0` at `0x800677D0` (48 bytes)
/// - Symbol: `sFStateID_c<dActorMultiState_c>::executeState(dActorMultiState_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/800677d0_FUN_800677d0.c`
/// - Prologue 16 bytes, `blr` at `0x800677FC`; real extent 0x30 = 48 bytes.
///
/// # Arguments
/// As [`s_f_state_id_d_actor_state_execute_state`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)` with `r12 = first + 0x18`.
///
/// # Safety
/// As [`s_f_state_id_d_actor_state_execute_state`].
///
/// # Confidence
/// high - identical to [`s_f_state_id_d_actor_state_execute_state`] apart from the entry address.
pub unsafe fn s_f_state_id_d_actor_multi_state_execute_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Runs a state's initialize method on an actor
/// (`sFStateID_c::initializeState`).
///
/// # Original
/// - Ghidra: `FUN_80067800` at `0x80067800` (48 bytes)
/// - Symbol: `sFStateID_c<dActorMultiState_c>::initializeState(dActorMultiState_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/80067800_FUN_80067800.c`
/// - Prologue 16 bytes, `blr` at `0x8006782C`; real extent 0x30 = 48 bytes.
///
/// # Arguments
/// As [`s_f_state_id_d_actor_state_execute_state`], except the descriptor word is at `first + 0x0C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)` with `r12 = first + 0x0C`.
///
/// # Safety
/// As [`s_f_state_id_d_actor_state_execute_state`], with the descriptor at `first + 0x0C`.
///
/// # Confidence
/// high - identical to [`s_f_state_id_d_actor_state_initialize_state`] apart from the entry address.
pub unsafe fn s_f_state_id_d_actor_multi_state_initialize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0xc, second, first);
}

// ---------------------------------------------------------------------------
// 0x80067B40 - null- and count-guarded handle release
// ---------------------------------------------------------------------------

/// Destructs a virtual state ID, freeing it when `count` is positive.
///
/// # Original
/// - Ghidra: FUN_80067b40 at 0x80067B40 (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80067b40_FUN_80067b40.c`
///
/// # Arguments
/// - `handle`: object to release; `0` is accepted.
/// - `count`: signed count; only values `> 0` call the free.
///
/// # Returns
/// `handle` unchanged, including the null case.
///
/// # Confidence
/// high - both guards, the `li r4,0` second argument and both absolute calls
/// are literal. Prologue 16 bytes, `blr` at `0x80067B98` (92 bytes).
///
/// Symbol: `sFStateVirtualID_c<dActorMultiState_c>::__dt()`
pub unsafe fn s_f_state_virtual_id_d_actor_multi_state_dtor(handle: usize, count: i32) -> usize {
    if handle != 0 {
        // observed: the dead duplicate test at 0x80067B64.
        if handle != 0 {
            platform::call2(FN_8015F800_D, handle as u32, 0);
        }
        if count > 0 {
            platform::call1(FN_802B9280_D, handle as u32);
        }
    }
    handle
}

// ---------------------------------------------------------------------------
// 0x80067C80 - five-deep `+0x30` chain walker (self-recursive)
// ---------------------------------------------------------------------------

/// The root of a virtual state ID's chain of base IDs (`superID`): follows
/// `+0x30` until the next link is the null ID.
///
/// # Original
/// - Ghidra: FUN_80067c80 at 0x80067C80 (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80067c80_FUN_80067c80.c`
///
/// # Arguments
/// - `object`: first parent; `+0x30` is the sub-object link.
///
/// # Returns
/// The first parent whose child's `vtable[3]` predicate is non-zero, or the
/// result of the recursive walk from the fifth child.
///
/// # Confidence
/// high - five identical stages with distinct branch targets are literal; the
/// vtable is the object's first word at slot `+0xC`. Prologue 16 bytes, `blr`
/// at `0x80067D5C` (224 bytes).
///
/// Symbol: `sFStateVirtualID_c<dActorMultiState_c>::superID() const`
pub unsafe fn s_f_state_virtual_id_d_actor_multi_state_super_id(object: usize) -> usize {
    let mut parent = object;
    let mut stage = 0u32;
    while stage < 5 {
        let child = ActUnkSFStateVirtualIdDActorMultiStateSuperIdParent::at(parent as usize).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let method = ActUnkSFStateVirtualIdDActorMultiStateSuperIdVtableView::at(vtable).unk_c() as usize;
        if platform::call1(method, child as u32) != 0 {
            return parent;
        }
        parent = child;
        stage += 1;
    }
    s_f_state_virtual_id_d_actor_multi_state_super_id(parent)
}

// ---------------------------------------------------------------------------
// 0x80067F20 - compare the name suffix after the last ':'
// ---------------------------------------------------------------------------

/// Whether `name` names this state, ignoring any `Class::` prefix on both
/// (`sFStateID_c::isSameName`).
///
/// # Original
/// - Ghidra: FUN_80067f20 at 0x80067F20 (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80067f20_FUN_80067f20.c`
///
/// # Arguments
/// - `object`: interface-like object whose first word is the vtable; slot
///   `+0x20` returns the `char *` name.
/// - `name`: reference C string.
///
/// # Returns
/// `true` when `strcmp` reports equality.
///
/// # Side effects
/// Only the two string reads and the vtable call.
///
/// # Confidence
/// high - the `0x3A` separator, the two `strrchr` calls at `0x802E1C40`, the
/// `+1` adjustments and the `strcmp(...) == 0` result are literal. Prologue
/// 16 bytes, `blr` at `0x80067FA4` (real body 132 bytes; 136 in
/// `functions.tsv` with the pad).
///
/// Symbol: `sFStateID_c<dActorMultiState_c>::isSameName(const char*) const`
pub unsafe fn s_f_state_id_d_actor_multi_state_is_same_name(object: usize, name: usize) -> bool {
    let mut reference = name;
    let colon = platform::call2(FN_802E1C40_D, name as u32, 0x3A) as usize;
    if colon != 0 {
        reference = colon + 1;
    }
    let vtable = platform::read_u32(object) as usize;
    let method = ActUnkSFStateIdDActorMultiStateIsSameNameVtableView::at(vtable).unk_20() as usize;
    let own_name = platform::call1(method, object as u32) as usize;
    let own_colon = platform::call2(FN_802E1C40_D, own_name as u32, 0x3A) as usize;
    let diff = platform::call2(FN_802E1AB4_D, (own_colon + 1) as u32, reference as u32) as i32;
    diff == 0
}
