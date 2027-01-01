//! `dActorState_c`, an actor driven by a state machine.
//!
//! It adds one state manager at `+0x394` to `dActor_c` (`actor.rs`), and holds
//! the template code that calls a state's methods on the actor and walks the
//! chain of state IDs a subclass overrides.
//!
//! Start at [`d_actor_state_ctor`], the constructor, then [`s_f_state_id_d_actor_state_initialize_state`] (entering a
//! state). Original address range `0x80066FC0..0x80067F20`.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80066fc0ThisArr};
use crate::game::layouts::{ActUnkSFStateVirtualIdDActorStateNumberVtableView, ActUnkSFStateVirtualIdDActorStateSuperIdVtableView};
use crate::game::layouts::{ActUnkSFStateVirtualIdDActorStateNumberParent, ActUnkSFStateVirtualIdDActorStateSuperIdParent};
use crate::game::layouts::{DActorStateC};
use crate::game::layouts::{DActorState};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80066FC0 - construct the interface-owning actor
// ---------------------------------------------------------------------------

/// Constructs a `dActorState_c`: a `dActor_c` with a state machine (`+0x394`)
/// that runs one state at a time.
///
/// # Original
/// - Ghidra: `FUN_80066FC0` at `0x80066FC0` (156 bytes)
/// - Symbol: `dActorState_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/80066fc0_FUN_80066fc0.c`
///
/// # Arguments
/// - `this`: storage for the object; must be at least `0x3B0` bytes.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base constructor, writes six words and two pointers, and builds the
/// `+0x3AC` interface object.
///
/// # Safety
/// `this` must point at `0x3B0` writable bytes, and the base constructor plus
/// the interface builder must be live.
///
/// # Confidence
/// high - every stored word was read off `0x80066FD8..0x80067044`; the
/// four-argument build call takes `(+0x3AC, +0x398, +0x39C, 0x80377A04)` in
/// `r3..r6`.
pub unsafe fn d_actor_state_ctor(this: usize) -> usize {
    platform::call1(W92_BASE_CTOR_80064110, this as u32);

    platform::write_u32(this + DActorState::OFFSET_VPTR, VTABLE_8030ECA0_B);
    ActUnk80066fc0ThisArr::at(this).set_unk_394(VTABLE_8030EDB0_B);
    DActorStateC::at(this).set_unk_398(W92_INTERFACE_DESC_802FEAF8);
    DActorStateC::at(this).set_unk_39c(VTABLE_8030EDE0_B);
    DActorStateC::at(this).set_unk_3a0(VTABLE_8030EDF8_B);
    DActorStateC::at(this).set_unk_3a4(this as u32);
    DActorStateC::at(this).set_unk_3a8(0);

    platform::call4(
        W92_INTERFACE_BUILD_8015FC90,
        (this + 0x3AC) as u32,
        (this + 0x398) as u32,
        (this + 0x39C) as u32,
        W92_DEFAULT_HANDLER_80377A04 as u32,
    );

    ActUnk80066fc0ThisArr::at(this).set_unk_394(VTABLE_8030ED80_B);
    this
}

// ---------------------------------------------------------------------------
// 0x800670A0 - releaser without a member
// ---------------------------------------------------------------------------

/// Destructs the state factory, freeing it when `count` is positive.
///
/// # Original
/// - Ghidra: `FUN_800670A0` at `0x800670A0` (64 bytes)
/// - Symbol: `sFStateFct_c<dActorState_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800670a0_FUN_800670a0.c`
///
/// # Arguments
/// - `this`: block to release, or `0`.
/// - `count`: free only when greater than zero.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Conditionally calls `0x802B9280(this)` (`0x802B8F70(this, 0)`).
///
/// # Safety
/// `this` must be null or a live heap block of this family.
///
/// # Confidence
/// high - one guard, one signed compare and one call, all visible in
/// `0x800670A0..0x800670DC`.
pub unsafe fn s_f_state_fct_d_actor_state_dtor(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(DEALLOC_802B9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800671B0 - base reset: drop +0x3AC, reset the actor, free
// ---------------------------------------------------------------------------

/// Destructs a `dActorState_c`: releases its state machine, then the `dActor_c`
/// part, freeing it when `count` is positive.
///
/// # Original
/// - Ghidra: `FUN_800671B0` at `0x800671B0` (120 bytes)
/// - Symbol: `dActorState_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800671b0_FUN_800671b0.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `count`: free only when greater than zero.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x3AC, 0)`, then `0x800642B0(this, 0)`, then
/// conditionally `0x80162920(this)`.
///
/// # Safety
/// `this` must be null or a live object of this family whose `+0x3AC` is a
/// readable interface member.
///
/// # Confidence
/// high - both `addic.` guards, the zero count, the two `li r4,0` argument
/// setups and the `cr7` count test were verified in
/// `0x800671B0..0x80067224`.
pub unsafe fn d_actor_state_dtor(this: usize, count: i32) -> usize {
    if this != 0 {
        let owner = (this as u32).wrapping_add(0x394);
        let member = owner.wrapping_add(0x18);
        if owner != 0 && member != 0 {
            platform::call2(W72_MEMBER_RELEASE_8015F9F0, member, 0);
        }
        platform::call2(W72_MEMBER_RESET_800642B0, this as u32, 0);
        if count > 0 {
            platform::call1(W72_HEAP_FREE_80162920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80067740..0x80067800 - five 0x802DCBFC member-descriptor forwarders
// ---------------------------------------------------------------------------
//
// All five share the same 48-byte shape:
//
//   mr   r5,r3            ; r5 = first
//   mr   r3,r4            ; r3 = second
//   addi r12,r5,<offset>  ; descriptor = first + offset
//   bl   0x802DCBFC
//   blr
//
// `0x802DCBFC` reads the three-word descriptor at `r12`
// (`lwz r0,0(r12)` / `lwz r11,4(r12)` / `lwz r12,8(r12)`), adds word 0 to the
// incoming `r3` (the this-adjust), then jumps through `*(*(r3+word2)+word1)`
// when the slot index `word1` is zero or positive (a virtual member), or
// straight through `word2` when it is negative (`0x802DCC0C`). So each thunk
// invokes the member function described by the descriptor at `first + offset`,
// on object `second`, with `first` as its only visible argument.
//
// The register file has no way to pass `r12` through `platform::call3`, so -
// exactly as the wave-106 forwarders in this module do - only the `r3`/`r4`/`r5`
// triple is modelled and the descriptor pointer is recorded in prose.

/// Runs a state's execute method on an actor (`sFStateID_c::executeState`),
/// through the member function pointer stored in the state ID.
///
/// # Original
/// - Ghidra: `FUN_80067740` at `0x80067740` (48 bytes)
/// - Symbol: `sFStateID_c<dActorState_c>::executeState(dActorState_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/80067740_FUN_80067740.c`
/// - Prologue 16 bytes, `blr` at `0x8006776C`; real extent 0x30 = 48 bytes.
///
/// # Arguments
/// - `first`: object word; passed third, and its `+0x18` word is the member
///   descriptor handed to `0x802DCBFC` in `r12`.
/// - `second`: object word; passed first and second (the this-adjust target).
///
/// # Returns
/// Nothing; the export declares the callee `void`.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)` with `r12 = first + 0x18`.
///
/// # Safety
/// `first + 0x18` must be a readable three-word member descriptor and `second`
/// must be the object of the class that descriptor belongs to.
///
/// # Confidence
/// high - the argument reshuffle and the `+0x18` descriptor offset are
/// literal; `interface_call3` resolves that descriptor and forwards
/// `(second, second, first)`.
pub unsafe fn s_f_state_id_d_actor_state_execute_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Runs a state's initialize method on an actor
/// (`sFStateID_c::initializeState`).
///
/// # Original
/// - Ghidra: `FUN_80067770` at `0x80067770` (48 bytes)
/// - Symbol: `sFStateID_c<dActorState_c>::initializeState(dActorState_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/80067770_FUN_80067770.c`
/// - Prologue 16 bytes, `blr` at `0x8006779C`; real extent 0x30 = 48 bytes.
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
/// high - same shape as [`s_f_state_id_d_actor_state_execute_state`]; only the `+0x0C` descriptor offset
/// differs.
pub unsafe fn s_f_state_id_d_actor_state_initialize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0xc, second, first);
}

// ---------------------------------------------------------------------------
// 0x80067A80 - release the state object, then free the block
// ---------------------------------------------------------------------------

/// Destructs a state ID that a subclass can override (`sFStateVirtualID_c`),
/// freeing it when `delete_flag` is positive.
///
/// # Original
/// - Ghidra: `FUN_80067A80` at `0x80067A80` (92 bytes)
/// - Symbol: `sFStateVirtualID_c<dActorState_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80067a80_FUN_80067a80.c`
/// - Prologue 16 bytes, `blr` at `0x80067AD8`; real extent 0x5C = 92 bytes.
///
/// # Arguments
/// - `this`: object, or `0` (skips everything).
/// - `delete_flag`: signed; the free runs only when it is `> 0`.
///
/// # Returns
/// `this` unchanged (`mr r3,r30` before the epilogue).
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `delete_flag > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object whose first member is a releasable state
/// descriptor, or `0`.
///
/// # Confidence
/// high - the release call, the flag test and the returned `r3` are literal; the
/// duplicated branch is preserved in prose as a known no-op.
pub unsafe fn s_f_state_virtual_id_d_actor_state_dtor(this: usize, delete_flag: i32) -> usize {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this as u32, 0);
        if delete_flag > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80067D60 - five-deep walker, recurse elsewhere, then release
// ---------------------------------------------------------------------------

/// The number of a virtual state ID: the number of the last state in its
/// `+0x30` chain of base IDs that is not the null ID.
///
/// # Original
/// - Ghidra: FUN_80067d60 at 0x80067D60 (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80067d60_FUN_80067d60.c`
///
/// # Arguments
/// - `object`: first parent; `+0x30` is the sub-object link.
///
/// # Returns
/// The word that `0x8015F930` returns for the node found (its `+8` word).
///
/// # Side effects
/// The virtual `+0xC` predicate on every stage's child and the final
/// `0x8015F930` read of `+0x08` of the node found, on every path.
///
/// # Confidence
/// high - the five stages, the `bl 0x80067E40` at `0x80067E18` and the
/// `bl 0x8015F930` at `0x80067E24` are literal. Prologue 16 bytes, `blr` at
/// `0x80067E38` (real body 216 bytes; 220 in `functions.tsv` with the pad).
///
/// Symbol: `sFStateVirtualID_c<dActorState_c>::number() const`
pub unsafe fn s_f_state_virtual_id_d_actor_state_number(object: usize) -> u32 {
    let mut parent = object;
    let mut stage = 0u32;
    while stage < 5 {
        let child = ActUnkSFStateVirtualIdDActorStateNumberParent::at(parent as usize).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let method = ActUnkSFStateVirtualIdDActorStateNumberVtableView::at(vtable).unk_c() as usize;
        if platform::call1(method, child as u32) != 0 {
            // 0x80067E20: this arm reads the number of its parent too.
            return platform::call1(FN_8015F930_D, parent as u32);
        }
        // 0x80067D90: `+0x30` is loaded again after the probe.
        parent = ActUnkSFStateVirtualIdDActorStateNumberParent::at(parent as usize).unk_30() as usize;
        stage += 1;
    }
    let released = s_f_state_virtual_id_d_actor_state_super_id(parent);
    // 0x80067E24..0x80067E38: the result stays in r3 through the epilogue.
    platform::call1(FN_8015F930_D, released as u32)
}

// ---------------------------------------------------------------------------
// 0x80067E40 - five-deep `+0x30` chain walker (self-recursive)
// ---------------------------------------------------------------------------

/// The root of a virtual state ID's chain of base IDs (`superID`): follows
/// `+0x30` until the next link is the null ID.
///
/// # Original
/// - Ghidra: FUN_80067e40 at 0x80067E40 (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80067e40_FUN_80067e40.c`
///
/// # Arguments
/// - `object`: first parent; `+0x30` is the sub-object link.
///
/// # Returns
/// The first parent whose child's `vtable[3]` predicate is non-zero, or the
/// result of the recursive walk from the fifth child.
///
/// # Confidence
/// high - same literal stage pattern as [`s_f_state_virtual_id_d_actor_multi_state_super_id`], with the recursion
/// target `0x80067E40`. Prologue 16 bytes, `blr` at `0x80067F1C` (real body
/// 220 bytes; 224 in `functions.tsv` with the pad).
///
/// Symbol: `sFStateVirtualID_c<dActorState_c>::superID() const`
pub unsafe fn s_f_state_virtual_id_d_actor_state_super_id(object: usize) -> usize {
    let mut parent = object;
    let mut stage = 0u32;
    while stage < 5 {
        let child = ActUnkSFStateVirtualIdDActorStateSuperIdParent::at(parent as usize).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let method = ActUnkSFStateVirtualIdDActorStateSuperIdVtableView::at(vtable).unk_c() as usize;
        if platform::call1(method, child as u32) != 0 {
            return parent;
        }
        // 0x80067E70: `+0x30` is loaded again after the probe.
        parent = ActUnkSFStateVirtualIdDActorStateSuperIdParent::at(parent as usize).unk_30() as usize;
        stage += 1;
    }
    s_f_state_virtual_id_d_actor_state_super_id(parent)
}
