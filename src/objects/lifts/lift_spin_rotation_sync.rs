//! `daLiftSpinRotationSync_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Binds the actor whose `+0x6F8` key matches `+0x6FC` and selects state
/// `0x8082DEE8` on the interface object at `+0x394`.
///
/// Runs the key search [`fn_806e0dc0`]; when it finds a partner, copies its
/// first word into `+0x700` through [`fn_806e0e20`] and dispatches virtual
/// `+0x18` of the `+0x394` interface with the state descriptor `0x8082DEE8`.
///
/// # Original
/// - Ghidra: `FUN_806e0ea0` at `0x806E0EA0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e0ea0_FUN_806e0ea0.c`
///
/// # Arguments
/// * `this` - actor built by [`fn_806e08a0`]; key word at `+0x6FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks actor kind `0x1F7`, writes `+0x700`, and calls the `+0x394`
/// interface's virtual `+0x18` with `0x8082DEE8`.
///
/// # Safety
/// `this` must be live and the `+0x394` interface constructed.
///
/// # Confidence
/// high - both call targets are already-translated neighbours, and the
/// `lwz r12,0x394` / `lwz r12,0x18(r12)` / `addi r3,r31,916` /
/// `addi r4,r4,-8472` sequence is the exact `vmethod1` shape.
pub unsafe fn fn_806e0ea0(this: usize) {
    let found = crate::platform::in_frame(crate::platform::rel(0x806E_0DC0u32), || fn_806e0dc0(this));
    if found != 0 {
        fn_806e0e20(this, found);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DEE8));
    }
}


// ---------------------------------------------------------------------------
// Wave 9: lift and single-state prop actors (0x806E0FB0..0x80787990)
// ---------------------------------------------------------------------------

/// Registers the single `daLiftSpinRotationSync_c` state.
///
/// The state string is truncated in the Ghidra symbol as `StateI...`; the
/// descriptor is `0x8082DFE8`, the nine parameter words start at
/// `0x807FC770`, and the shared state vtable is `0x807FC7C0`.
///
/// # Original
/// `FUN_806E0FB0`, `0x806E0FB0`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e0fb0_FUN_806e0fb0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one 0x30-byte state descriptor and links its node at
/// `0x8082DFD8` through [`fn_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - the name, descriptor, parameter block and vtable are explicit.
pub unsafe fn fn_806e0fb0() {
    register_state_desc(
        crate::platform::rel(0x8082_DFE8),
        crate::platform::rel(0x807F_C794),
        crate::platform::rel(0x807F_C7C0),
        crate::platform::rel(0x807F_C770),
        crate::platform::rel(0x806E_10C0),
        crate::platform::rel(0x8082_DFD8),
    );
}

/// Destroys one registered `daLiftSpinRotationSync_c` state object.
///
/// # Original
/// `FUN_806E10C0`, `0x806E10C0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e10c0_FUN_806e10c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn fn_806e10c0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

// ---------------------------------------------------------------------------
// Wave 109: four `0x806E` object families
// - 0x806E08A0..0x806E0DC0  the 0x708-byte actor that scans kind 0x1F7
// - 0x806E3C50..0x806E4A00  the four-slot rail actor and a `lift_zen_kaiten`
//                           sibling with its `lift_zen_kaiten_kanaami` loader
// - 0x806E5AC0..0x806E66A0  a 0x598-byte lift that drives the
//                           `daLiftZenShiro_c` Move/Vanish descriptors
// - 0x806E8780..0x806E90E0  the character carrier whose state ids live at
//                           0x8082E408/0x8082E448/0x8082E488
// ---------------------------------------------------------------------------

/// Allocates and constructs the `0x708`-byte actor whose lookup key is `+0x6FC`.
///
/// Two-stage construction: the shared base constructor runs on the fresh block,
/// the base vtable `0x807FC428` goes to `+0x60`, the model instance and three
/// animation objects are initialised, the four `0x60`-byte children at `+0x474`
/// are built in place, and the derived vtable `0x807FC688` replaces the base one
/// as the very last store.
///
/// # Original
/// - Ghidra: `FUN_806e08a0` at `0x806E08A0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e08a0_FUN_806e08a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x708` bytes. Calls the base constructor `0x80066FC0`, the model
/// instance initialiser `0x80069020` (at `+0x3D4`), `0x80169CD0` at `+0x3F4`,
/// `+0x434` and `+0x6AC`, and the four-element `0x60`-byte array constructor
/// `0x802DC9A0` at `+0x474` with `0x800DB130`/`0x806691D0` as element hooks.
///
/// # Safety
/// The allocator must be initialised and both element hooks must be valid
/// functions; the returned actor is uninitialised beyond the calls above.
///
/// # Confidence
/// high - the size, both vtables, every offset and every call are literal; only
/// the `this` of the argument-less `0x80066FC0` is inferred from the sibling
/// constructors.
pub unsafe fn fn_806e08a0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x708) as usize;
    if actor != 0 {
        // observed: the C prints `func_0x80066fc0()`; the base constructor takes
        // the new object in r3.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u8(actor + 0x3D0, 0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_C428));
        abi_call1!(0x8006_9020, actor + 0x3D4);
        platform::write_u32(actor + 0x3F0, 0);
        abi_call1!(0x8016_9CD0, actor + 0x3F4);
        abi_call1!(0x8016_9CD0, actor + 0x434);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x474,
            0x800D_B130,
            crate::platform::rel(0x8066_91D0u32),
            0x60,
            4
        );
        abi_call1!(0x8016_9CD0, actor + 0x6AC);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_C688));
    }
    actor
}

/// Runs the shared teardown and releases the resource handle at `+0x3D4`.
///
/// # Original
/// - Ghidra: `FUN_806e0d60` at `0x806E0D60` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e0d60_FUN_806e0d60.c`
///
/// # Arguments
/// * `this` - live actor built by [`fn_806e08a0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens and closes a loader guard around `+0x3D4` (`0x800690C0`/`0x800690E0`)
/// and calls the class teardown `0x806DF570`.
///
/// # Safety
/// `this` must be live; `0x80377C48` is the loader's default heap handle.
///
/// # Confidence
/// high - the guard pair, the five guard arguments and the teardown call are
/// literal.
pub unsafe fn fn_806e0d60(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x3D4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    abi_call1!(crate::platform::rel(0x806D_F570), this);
    abi_call1!(0x8006_90E0, this + 0x3D4);
}

/// Finds the live actor of kind `0x1F7` whose `+0x6F8` word equals `+0x6FC`.
///
/// The search uses the engine's index-based actor walk `0x80162D50(kind, i)` and
/// stops at the first null result.
///
/// # Original
/// - Ghidra: `FUN_806e0dc0` at `0x806E0DC0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e0dc0_FUN_806e0dc0.c`
///
/// # Arguments
/// * `this` - object whose `+0x6FC` key is compared.
///
/// # Returns
/// The matching actor, or `0` when the walk is exhausted.
///
/// # Side effects
/// None beyond the actor walk.
///
/// # Safety
/// Every actor returned by `0x80162D50` must be readable at `+0x6F8`.
///
/// # Confidence
/// high - the loop, the kind word and both offsets are literal.
pub unsafe fn fn_806e0dc0(this: usize) -> usize {
    let mut index = 0u32;
    loop {
        let other = abi_call2!(0x8016_2D50, 0x1F7, index) as usize;
        if other == 0 {
            return 0;
        }
        if platform::read_u32(this + 0x6FC) == platform::read_u32(other + 0x6F8) {
            return other;
        }
        index += 1;
    }
}

/// Copies the word at `*source` into `+0x700`.
///
/// # Original
/// - Ghidra: `FUN_806e0e20` at `0x806E0E20` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e0e20_FUN_806e0e20.c`
///
/// # Arguments
/// * `this` - object with the destination word at `+0x700`.
/// * `source` - pointer to the word to copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One load and one store.
///
/// # Safety
/// `source` must point to a readable word and `this` must be live.
///
/// # Confidence
/// high - `lwz`/`stw`/`blr`.
pub unsafe fn fn_806e0e20(this: usize, source: usize) {
    platform::write_u32(this + 0x700, platform::read_u32(source));
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806e11e0` at `0x806E11E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e11e0_FUN_806e11e0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806e11e0` at `0x806E11E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e11e0_FUN_806e11e0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806e11e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e1210` at `0x806E1210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e1210_FUN_806e1210.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e1210` at `0x806E1210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e1210_FUN_806e1210.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806e1210(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
