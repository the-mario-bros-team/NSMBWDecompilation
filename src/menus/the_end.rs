//! `dTheEnd_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DTheEnd};
use crate::game::layouts::LytPane;


/// Constructs the screen whose interface context is `0x80827B10` in place.
///
/// Runs the actor base constructor, installs class vtable `0x807E2E38`, builds
/// the layout at `+0x70`, the interface group at `+0x208..+0x21C`, and the NW4R
/// interface wrapper at `+0x220`. The class vtable is replaced by the derived
/// `0x807E2E88`. The context `0x80827B10` is the first `dTheEnd_c` state
/// descriptor, so the class is adjacent to that family.
///
/// # Original
/// `FUN_80644EF0`, `0x80644EF0`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80644ef0_FUN_80644ef0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`,
/// `+0x70`, `+0x208..+0x220` and `+0x248`.
///
/// # Safety
/// `actor` must point to at least `0x249` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// unknown:` and only the
/// shared descriptor context is inferred.
pub unsafe fn the_end_construct(actor: usize) -> usize {
    let the_end = DTheEnd::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DTheEnd::OFFSET_VPTR, crate::platform::rel(0x807E_2E38));
    abi_call1!(0x800C_8950, actor + DTheEnd::OFFSET_LAYOUT);
    platform::write_u32(the_end.state_mgr_addr() as usize, crate::platform::rel(0x807E_2EB8));
    UiStateMgr::at(actor + DTheEnd::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DTheEnd::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807E_2EE8));
    UiStateMgr::at(actor + DTheEnd::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807E_2F00));
    UiStateMgr::at(actor + DTheEnd::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DTheEnd::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DTheEnd::OFFSET_STATE_MGR + 0x18,
        actor + DTheEnd::OFFSET_STATE_MGR + 0x4,
        actor + DTheEnd::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_7B10u32)
    );
    the_end.set_unk_248(0);
    platform::write_u32(the_end.state_mgr_addr() as usize, crate::platform::rel(0x807E_2E88));
    actor
}

// ---------------------------------------------------------------------------
// `dTheEnd_c` member bodies (0x80645200..0x806455E0)
// ---------------------------------------------------------------------------

/// Loads `TheEnd/TheEnd.arc` and binds the ending-screen panes.
///
/// Mounts the archive, loads `TheEnd_00.brlyt`, the two
/// `TheEnd_00_inDraw`/`outDraw` animations, the two `A00_draw` pane values from
/// `0x807C8418` (the pair `0, 1`), and publishes the root pane at `+0x244`.
/// Finally it starts `T_TheEnd_00` with the parameters `0x807C8420` (`0`) and
/// message id `0x12F`, loop flag `1`.
///
/// # Original
/// - Ghidra: `FUN_80645200` at `0x80645200` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80645200_FUN_80645200.c`
///
/// # Arguments
/// * `this` - live `dTheEnd_c` screen; layout context at `+0x70`.
///
/// # Returns
/// `true` when the archive opened, matching the C's `iVar1 != 0`.
///
/// # Side effects
/// Opens and loads layout resources, writes `+0x244`, and starts one animation.
///
/// # Safety
/// The NW4R layout manager must be initialised and `this` must be a live
/// screen.
///
/// # Confidence
/// medium - every string, count and store is literal; the roles of the
/// unprototyped layout calls are `// inferred:` from [`staff_credit_score_create_layout`], the other
/// loader in this file with the same shape.
pub unsafe fn load_the_end_layout_80645200(this: usize) -> bool {
    let the_end = DTheEnd::at(this);
    // unknown: 0x800C8CB0 mounts an archive; the first argument is the layout
    // context, the second the archive name, the third a load-mode word.
    let loaded = abi_call3!(0x800C_8CB0, this + DTheEnd::OFFSET_LAYOUT, crate::platform::rel(0x807E_2E10u32), 0);
    if loaded != 0 {
        // observed: the layout vtable lives at `+0x78`, eight bytes past the
        // context, so the receiver stays `this + 0x70`.
        let vtable = the_end.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, this + DTheEnd::OFFSET_LAYOUT, crate::platform::rel(0x807E_2E28u32), 0);
        abi_call3!(0x800C_8FB0, this + DTheEnd::OFFSET_LAYOUT, crate::platform::rel(0x807E_2DE0u32), 2);
        abi_call4!(0x800C_90F0, this + DTheEnd::OFFSET_LAYOUT, crate::platform::rel(0x807E_2DF8u32), crate::platform::rel(0x807C_8418u32), 2);
        the_end.set_unk_244(abi_call1!(0x8000_7220, this + DTheEnd::OFFSET_LAYOUT));
        // unknown: 0x800CDC60 returns the text-encoding object; this call is
        // the only one in the file that discards it.
        call0_ret(0x800C_DC60);
        abi_call5!(
            0x800C_8F20,
            this + DTheEnd::OFFSET_LAYOUT,
            crate::platform::rel(0x807E_2E0Cu32),
            crate::platform::rel(0x807C_8420u32),
            0x12F,
            1
        );
    }
    loaded != 0
}

/// Resets the ending screen before its out animation.
///
/// Clears the layout animation state through `0x800C9500`, hides the root pane
/// at `+0x244` and clears the two state bytes `+0x249`/`+0x24B`.
///
/// # Original
/// - Ghidra: `FUN_806453E0` at `0x806453E0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806453e0_FUN_806453e0.c`
///
/// # Arguments
/// * `this` - live `dTheEnd_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls one layout routine and writes three bytes.
///
/// # Safety
/// `+0x244` must hold the live root pane.
///
/// # Confidence
/// high - the pane-bit merge and both byte stores are literal.
pub unsafe fn the_end_initialize_state_on_stage_wait(this: usize) {
    let the_end = DTheEnd::at(this);
    // unknown: 0x800C9500 resets the NW4R layout animation state.
    abi_call1!(0x800C_9500, this + DTheEnd::OFFSET_LAYOUT);
    let root = the_end.unk_244() as usize;
    LytPane::at(root as usize).set_flags_bb(LytPane::at(root as usize).flags_bb() & 0xFE);
    the_end.set_unk_24b(0);
    the_end.set_unk_249(0);
}

/// Shows the ending screen and starts its draw animation.
///
/// Starts layout animation `0`, shows the root pane and sets `+0x24B`.
///
/// # Original
/// - Ghidra: `FUN_80645480` at `0x80645480` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80645480_FUN_80645480.c`
///
/// # Arguments
/// * `this` - live `dTheEnd_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts one layout animation and writes the pane visibility bit and one byte.
///
/// # Safety
/// `+0x244` must hold the live root pane.
///
/// # Confidence
/// high - the animation index, the bit set and the store are literal.
pub unsafe fn the_end_initialize_state_on_stage_anime_end_wait(this: usize) {
    let the_end = DTheEnd::at(this);
    abi_call3!(0x800C_92F0, this + DTheEnd::OFFSET_LAYOUT, 0, 0);
    let root = the_end.unk_244() as usize;
    LytPane::at(root as usize).set_flags_bb(LytPane::at(root as usize).flags_bb() & 0xFE | 1);
    the_end.set_unk_24b(1);
}

/// Raises the "draw finished" transition once the animation has stopped.
///
/// # Original
/// - Ghidra: `FUN_806454E0` at `0x806454E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806454e0_FUN_806454e0.c`
///
/// # Arguments
/// * `this` - live `dTheEnd_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches state descriptor `0x80827B90` through interface slot `+0x18`.
///
/// # Safety
/// `+0x208` must hold the live state interface.
///
/// # Confidence
/// high - the gate, the slot and the descriptor pointer are literal.
pub unsafe fn the_end_execute_state_on_stage_anime_end_wait(this: usize) {
    // unknown: 0x800C9610 queries an NW4R layout animation; 0xFFFFFFFF means
    // "any animation" and a zero result means it has finished.
    if abi_call2!(0x800C_9610, this + DTheEnd::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(this + DTheEnd::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7B90));
    }
}

/// Starts the layout's second draw animation.
///
/// # Original
/// - Ghidra: `FUN_806455A0` at `0x806455A0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806455a0_FUN_806455a0.c`
///
/// # Arguments
/// * `this` - live `dTheEnd_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animation `1` and sets `+0x24B`.
///
/// # Safety
/// `this` must be a live screen.
///
/// # Confidence
/// high - the animation index and the store are literal.
pub unsafe fn the_end_initialize_state_exit_anime_end_wait(this: usize) {
    let the_end = DTheEnd::at(this);
    abi_call3!(0x800C_92F0, this + DTheEnd::OFFSET_LAYOUT, 1, 0);
    the_end.set_unk_24b(1);
}

/// Raises the "exit animation finished" transition.
///
/// # Original
/// - Ghidra: `FUN_806455E0` at `0x806455E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806455e0_FUN_806455e0.c`
///
/// # Arguments
/// * `this` - live `dTheEnd_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches state descriptor `0x80827B10` through interface slot `+0x18`.
///
/// # Safety
/// `+0x208` must hold the live state interface.
///
/// # Confidence
/// high - the gate, the slot and the descriptor pointer are literal.
pub unsafe fn the_end_execute_state_exit_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DTheEnd::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(this + DTheEnd::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7B10));
    }
}

/// Releases a plain object and returns it.
///
/// # Original
/// - Ghidra: `FUN_80644fa0` at `0x80644FA0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80644fa0_FUN_80644fa0.c`
///
/// # Arguments
/// * `this` - object to destroy.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` when both conditions hold; no other write.
///
/// # Safety
/// `this` must be null or a live allocation.
///
/// # Confidence
/// high - the guard and the release call are explicit.
pub unsafe fn free_object_when_flagged_80644fa0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destroys the `+0x18` member, then releases the object.
///
/// # Original
/// - Ghidra: `FUN_80645020` at `0x80645020` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80645020_FUN_80645020.c`
///
/// # Arguments
/// * `this` - object to destroy.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object whose `+0x18` member is destructible.
///
/// # Confidence
/// high - the guard and both calls are explicit.
pub unsafe fn destroy_member_then_free_when_flagged_80645020(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Releases the `+0x18` sub-object and optionally frees the record.
///
/// # Original
/// - Ghidra: `FUN_80645080` at `0x80645080` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80645080_FUN_80645080.c`
///
/// # Arguments
/// * `this` - record base; `this + 0x18` is the owned sub-object.
/// * `free` - when greater than zero, release the record itself.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Frees the `+0x18` sub-object through `0x8015F9F0` and, for `free > 0`, the
/// record through `0x802B9280`.
///
/// # Safety
/// `this` must be null or point to a live record with a valid `+0x18` word.
///
/// # Confidence
/// high - byte-for-byte the same body as [`destroy_member_then_free_when_flagged_80645e10`]; the class is
/// `// unknown:`, only the ownership word at `+0x18` is proven.
pub unsafe fn destroy_member_then_free_when_flagged_80645080(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0u32);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// A-type destructor: releases `this` through `0x802B9280` when
/// `this` is non-null and the signed count is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80644fe0` at `0x80644FE0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80644fe0_FUN_80644fe0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count carried in r4.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn free_object_when_flagged_80644fe0(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}


/// Registers the four `dTheEnd_c` state descriptors.
///
/// The states are `OnStageWait`, `OnStageAnimeEndWait`, `NowDisp` and
/// `ExitAnimeEndWait`. All use state vtable `0x807E30B0` and destructor
/// [`destroy_the_end_state_80645b60`]. This family has no exported constructor body.
///
/// # Original
/// `FUN_80645820`, `0x80645820`, 824 bytes,
/// `work/ghidra/rel-d_basesNP/export/80645820_FUN_80645820.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds four descriptors at `0x80827B10..0x80827BFC` and pushes four
/// registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable is
/// explicit.
pub unsafe fn register_the_end_states_80645820() {
    register_state_desc(
        crate::platform::rel(0x8082_7B10),
        crate::platform::rel(0x807E_3028), // dTheEnd_c::StateID_OnStageWait
        crate::platform::rel(0x807E_30B0),
        crate::platform::rel(0x807E_2F98),
        crate::platform::rel(0x8064_5B60),
        crate::platform::rel(0x8082_7B00),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7B50),
        crate::platform::rel(0x807E_3048), // dTheEnd_c::StateID_OnStageAnimeEndWait
        crate::platform::rel(0x807E_30B0),
        crate::platform::rel(0x807E_2FBC),
        crate::platform::rel(0x8064_5B60),
        crate::platform::rel(0x8082_7B40),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7B90),
        crate::platform::rel(0x807E_3070), // dTheEnd_c::StateID_NowDisp
        crate::platform::rel(0x807E_30B0),
        crate::platform::rel(0x807E_2FE0),
        crate::platform::rel(0x8064_5B60),
        crate::platform::rel(0x8082_7B80),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7BD0),
        crate::platform::rel(0x807E_308C), // dTheEnd_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807E_30B0),
        crate::platform::rel(0x807E_3004),
        crate::platform::rel(0x8064_5B60),
        crate::platform::rel(0x8082_7BC0),
    );
}

/// Destroys one registered `dTheEnd_c` state object.
///
/// # Original
/// `FUN_80645b60`, `0x80645B60`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80645b60_FUN_80645b60.c`.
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
pub unsafe fn destroy_the_end_state_80645b60(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806457c0` at `0x806457C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806457c0_FUN_806457c0.c`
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
/// - Ghidra: `FUN_806457c0` at `0x806457C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806457c0_FUN_806457c0.c`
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
pub unsafe fn call_interface_slot_18_806457c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806457f0` at `0x806457F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806457f0_FUN_806457f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806457f0` at `0x806457F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806457f0_FUN_806457f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_806457f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
