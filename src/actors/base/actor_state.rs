//! `dActorState_c`: 8 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80066FC0 - construct the interface-owning actor
// ---------------------------------------------------------------------------

/// Constructs the actor that owns a `+0x394` interface group, returning it.
///
/// The base constructor [`W92_BASE_CTOR_80064110`] initialises the whole
/// object (including its own `+0x60` vtable `0x80309F6C`), then this body
/// overrides the vtable with [`VTABLE_8030ECA0_B`] and lays out the interface
/// group exactly the way [`W92_INTERFACE_BUILD_8015FC90`] expects it:
///
/// * `+0x394` vtable, `+0x398` descriptor, `+0x39C` descriptor, `+0x3A0`
///   descriptor, `+0x3A4` back-pointer to `this`, `+0x3A8` zero;
/// * `0x8015FC90(+0x3AC, +0x398, +0x39C, 0x80377A04)` builds the interface
///   object at `+0x3AC` from the two descriptors and the default handler;
/// * `+0x394` is finally re-pointed at [`VTABLE_8030ED80_B`], the "built"
///   vtable.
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
pub unsafe fn fn_80066fc0(this: usize) -> usize {
    platform::call1(W92_BASE_CTOR_80064110, this as u32);

    platform::write_u32(this + 0x60, VTABLE_8030ECA0_B);
    platform::write_u32(this + 0x394, VTABLE_8030EDB0_B);
    platform::write_u32(this + 0x398, W92_INTERFACE_DESC_802FEAF8);
    platform::write_u32(this + 0x39C, VTABLE_8030EDE0_B);
    platform::write_u32(this + 0x3A0, VTABLE_8030EDF8_B);
    platform::write_u32(this + 0x3A4, this as u32);
    platform::write_u32(this + 0x3A8, 0);

    platform::call4(
        W92_INTERFACE_BUILD_8015FC90,
        (this + 0x3AC) as u32,
        (this + 0x398) as u32,
        (this + 0x39C) as u32,
        W92_DEFAULT_HANDLER_80377A04 as u32,
    );

    platform::write_u32(this + 0x394, VTABLE_8030ED80_B);
    this
}

// ---------------------------------------------------------------------------
// 0x800670A0 - releaser without a member
// ---------------------------------------------------------------------------

/// Frees `this` when `count > 0` and returns it unchanged.
///
/// The `this != 0` test and the signed `0 < count` test are separate, and the
/// free is a plain [`DEALLOC_802B9280`] call with `this` as its only argument
/// (`r3` is never reloaded, so the original's `param_1` is what the callee
/// sees).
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
pub unsafe fn fn_800670a0(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(DEALLOC_802B9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800671B0 - base reset: drop +0x3AC, reset the actor, free
// ---------------------------------------------------------------------------

/// The base-class scalar deleting destructor: release the `+0x3AC` interface,
/// reset the actor through [`W72_MEMBER_RESET_800642B0`], and free `this` when
/// `count > 0`.
///
/// The interface release is guarded by two `addic.` tests: the address
/// `this + 0x394` must be non-zero and so must `this + 0x3AC`. Both are
/// tautologies once `this != 0`, but they are how the compiler emitted the
/// `if (member) release(member)` source shape, so they are kept.
///
/// This is the `0x800671B0` entry that `fn_800622a0` calls as the base reset of
/// the same family.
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
pub unsafe fn fn_800671b0(this: usize, count: i32) -> usize {
    if this != 0 {
        if this + 0x394 != 0 && this + 0x3AC != 0 {
            platform::call2(W72_MEMBER_RELEASE_8015F9F0, (this + 0x3AC) as u32, 0);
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
// when the slot index `word1` is non-zero, or straight through `word2` when it
// is zero. So each thunk invokes the member function described by the
// descriptor at `first + offset`, on object `second`, with `first` as its only
// visible argument.
//
// The register file has no way to pass `r12` through `platform::call3`, so -
// exactly as the wave-106 forwarders in this module do - only the `r3`/`r4`/`r5`
// triple is modelled and the descriptor pointer is recorded in prose.

/// Pointer-to-member forwarder with the descriptor at `first + 0x18`.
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
pub unsafe fn fn_80067740(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Pointer-to-member forwarder with the descriptor at `first + 0x0C`.
///
/// # Original
/// - Ghidra: `FUN_80067770` at `0x80067770` (48 bytes)
/// - Symbol: `sFStateID_c<dActorState_c>::initializeState(dActorState_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/80067770_FUN_80067770.c`
/// - Prologue 16 bytes, `blr` at `0x8006779C`; real extent 0x30 = 48 bytes.
///
/// # Arguments
/// As [`fn_80067740`], except the descriptor word is at `first + 0x0C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)` with `r12 = first + 0x0C`.
///
/// # Safety
/// As [`fn_80067740`], with the descriptor at `first + 0x0C`.
///
/// # Confidence
/// high - same shape as [`fn_80067740`]; only the `+0x0C` descriptor offset
/// differs.
pub unsafe fn fn_80067770(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0xc, second, first);
}

// ---------------------------------------------------------------------------
// 0x80067A80 - release the state object, then free the block
// ---------------------------------------------------------------------------

/// Releases the object's state descriptor and frees the block when the delete
/// flag is positive.
///
/// The body is the destructor registered for the first descriptor by
/// [`fn_80067830`]; `0x80067A80` is also the `+0x08` slot of the
/// `0x8030EF8C` vtable. Two `beq`s test the same `cmpi cr0,3,r3,0` result at
/// `0x80067AA0` and `0x80067AA4`, so the second one is dead code emitted by the
/// compiler: once `this != 0` the `0x8015F800` call always runs. The sibling at
/// `0x80067AE0` is the same shape with only one such branch, which supports
/// reading the pair as an artifact rather than a second null test.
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
pub unsafe fn fn_80067a80(this: usize, delete_flag: i32) -> usize {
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

/// Same five-deep `+0x30` chain walk as [`fn_80067c80`], but the sixth link is
/// handed to [`fn_80067e40`] and the returned node is passed to
/// `0x8015F930` (which reads `node + 0x08`).
///
/// The result word is left in `r3` by the last call; Ghidra types the function
/// `void`, and no caller in the export set reads it, so the body is written as
/// `void` and the residue is documented rather than invented as a return.
///
/// # Original
/// - Ghidra: FUN_80067d60 at 0x80067D60 (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80067d60_FUN_80067d60.c`
///
/// # Arguments
/// - `object`: first parent; `+0x30` is the sub-object link.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The virtual `+0xC` predicate on every stage's child and the final
/// `0x8015F930(released)` read of `released + 0x08`.
///
/// # Confidence
/// high - the five stages, the `bl 0x80067E40` at `0x80067E18` and the
/// `bl 0x8015F930` at `0x80067E24` are literal. Prologue 16 bytes, `blr` at
/// `0x80067E38` (real body 216 bytes; 220 in `functions.tsv` with the pad).
///
/// Symbol: `sFStateVirtualID_c<dActorState_c>::number() const`
pub unsafe fn fn_80067d60(object: usize) {
    let mut parent = object;
    let mut stage = 0u32;
    while stage < 5 {
        let child = platform::read_u32(parent + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let method = platform::read_u32(vtable + 0xC) as usize;
        if platform::call1(method, child as u32) != 0 {
            return;
        }
        parent = child;
        stage += 1;
    }
    let released = fn_80067e40(parent);
    platform::call1(FN_8015F930_D, released as u32);
}

// ---------------------------------------------------------------------------
// 0x80067E40 - five-deep `+0x30` chain walker (self-recursive)
// ---------------------------------------------------------------------------

/// Second copy of the self-recursive five-deep walker.
///
/// The instruction stream is byte-identical to [`fn_80067c80`] apart from the
/// displacement of its own `bl` at `0x80067EF8`, which targets `0x80067E40`
/// itself. It is kept as its own body because [`fn_80067d60`] calls it and the
/// original really does carry two separate copies.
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
/// result of the recursive walk from the sixth link.
///
/// # Confidence
/// high - same literal stage pattern as [`fn_80067c80`], with the recursion
/// target `0x80067E40`. Prologue 16 bytes, `blr` at `0x80067F1C` (real body
/// 220 bytes; 224 in `functions.tsv` with the pad).
///
/// Symbol: `sFStateVirtualID_c<dActorState_c>::superID() const`
pub unsafe fn fn_80067e40(object: usize) -> usize {
    let mut parent = object;
    let mut stage = 0u32;
    while stage < 5 {
        let child = platform::read_u32(parent + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let method = platform::read_u32(vtable + 0xC) as usize;
        if platform::call1(method, child as u32) != 0 {
            return parent;
        }
        parent = child;
        stage += 1;
    }
    fn_80067e40(parent)
}
