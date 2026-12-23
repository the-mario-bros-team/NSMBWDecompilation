//! `dTimeUp_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{TimeUpRelArray};
use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DTimeUp};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{UirTimeUpScreen};
use crate::game::layouts::{TimeUpRow4};


/// Constructs a `dTimeUp_c` object in place.
///
/// Runs base constructor `0x8006C420`, installs class vtable `0x807E31D8` at
/// `+0x60`, initialises the layout at `+0x70`, builds the NW4R interface group
/// and clears the byte at `+0x258`.
///
/// # Original
/// `FUN_80645c80`, `0x80645C80`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80645c80_FUN_80645c80.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Writes `+0x60`, `+0x208..+0x21C`, calls `0x8015FC90` on `+0x220`, clears
/// `+0x258`, then replaces `+0x208` with the final interface vtable.
///
/// # Safety
/// `actor` must point to a whole allocated object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dTimeUp_c` table and vtable family.
pub unsafe fn time_up_construct(actor: usize) -> usize {
    let time_up = DTimeUp::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DTimeUp::OFFSET_VPTR, crate::platform::rel(0x807E_31D8));
    abi_call1!(0x800C_8950, actor + DTimeUp::OFFSET_LAYOUT);
    platform::write_u32(time_up.state_mgr_addr() as usize, crate::platform::rel(0x807E_3258));
    UiStateMgr::at(actor + DTimeUp::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DTimeUp::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807E_3288));
    UiStateMgr::at(actor + DTimeUp::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807E_32A0));
    UiStateMgr::at(actor + DTimeUp::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DTimeUp::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DTimeUp::OFFSET_STATE_MGR + 0x18,
        actor + DTimeUp::OFFSET_STATE_MGR + 0x4,
        actor + DTimeUp::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_7C10u32)
    );
    time_up.set_unk_258(0);
    platform::write_u32(time_up.state_mgr_addr() as usize, crate::platform::rel(0x807E_3228));
    actor
}

// ---------------------------------------------------------------------------
// `dTimeUp_c` member bodies (0x80645F90..0x806463B0)
// ---------------------------------------------------------------------------

/// Loads `timeUp/timeUp.arc` and binds the time-up panes.
///
/// Mounts the archive, loads `timeUp_02.brlyt`, the three
/// `timeUp_02_inTimeUp`/`weit`/`out` animations, the three `A00_timeUp` values
/// from `0x807C8428` (`0, 1, 2`) and the four `T_timeUP_00` panes at `+0x248`.
/// The root pane goes to `+0x244`.
///
/// # Original
/// - Ghidra: `FUN_80645F90` at `0x80645F90` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80645f90_FUN_80645f90.c`
///
/// # Arguments
/// * `this` - live `dTimeUp_c` screen; layout context at `+0x70`.
///
/// # Returns
/// `true` when the archive opened, matching the C's `iVar1 != 0`.
///
/// # Side effects
/// Opens and loads layout resources and writes `+0x244`/`+0x248..`.
///
/// # Safety
/// The NW4R layout manager must be initialised.
///
/// # Confidence
/// medium - every string, count and store is literal; the layout-call roles are
/// `// inferred:` from the other loaders in this file.
pub unsafe fn load_time_up_layout_80645f90(this: usize) -> bool {
    let time_up = DTimeUp::at(this);
    // unknown: 0x800C8CB0 mounts an archive; the first argument is the layout
    // context, the second the archive name, the third a load-mode word.
    let loaded = abi_call3!(0x800C_8CB0, this + DTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807E_31B0u32), 0);
    if loaded != 0 {
        let vtable = time_up.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, this + DTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807E_31C8u32), 0);
        abi_call3!(0x800C_8FB0, this + DTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807E_3144u32), 3);
        abi_call4!(0x800C_90F0, this + DTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807E_315Cu32), crate::platform::rel(0x807C_8428u32), 3);
        time_up.set_root_pane(abi_call1!(0x8000_7220, this + DTimeUp::OFFSET_LAYOUT));
        abi_call4!(0x800C_8EB0, this + DTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807E_31A0u32), this + 0x248, 4);
    }
    loaded != 0
}

/// Reports whether the time-up screen still owns a free player slot.
///
/// Same shape as [`pre_execute_unless_game_stopped_80642340`], but the second query is the in-module
/// [`check_character_change_available_80600510`] instead of `0x800B3B50`.
///
/// # Original
/// - Ghidra: `FUN_80646050` at `0x80646050` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646050_FUN_80646050.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when no free player id was found, otherwise `0`.
///
/// # Side effects
/// Calls `0x8006C5C0` and `0x80600510`.
///
/// # Safety
/// Both queries must be initialised.
///
/// # Confidence
/// medium - the count-leading-zeros trick is literal; the two query roles are
/// `// inferred:` from [`pre_execute_unless_game_stopped_80642340`], which has the identical shape.
pub unsafe fn check_time_up_can_count_80646050(this: u32) -> u32 {
    if crate::platform::call1(0x8006_C5C0, this) == 0 {
        return 0;
    }
    let free_id = call0_ret(crate::platform::rel(0x8060_0510));
    free_id.leading_zeros() >> 5
}

/// Writes the four player time labels.
///
/// For each of the four `+0x248` panes the body passes the text encoding
/// object, format `1000` and the message ids `0x0A, 0x0C, 0x0D, 0x0D` from
/// `0x807C8438` to `0x800C9A60`. It then clears `+0x25A` and raises the state
/// transition `0x80827C50`.
///
/// # Original
/// - Ghidra: `FUN_80646180` at `0x80646180` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646180_FUN_80646180.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` right after it is the screen, so `r3` is the incoming
///   argument rather than a registry getter.
///
/// # Arguments
/// - `screen`: the `dStockItem_c` window, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four text panes, one flag byte and one state transition.
///
/// # Safety
/// `screen` must be live and the four panes bound.
///
/// # Confidence
/// medium - every id, pane offset and transition pointer is literal.
pub unsafe fn time_up_execute_state_disp_wait(screen: usize) {
    let screen_fields = UirTimeUpScreen::at(screen);
    let encoding = call0_ret(0x800C_DC60);
    for player in 0..4 {
        let pane = TimeUpRow4::at(screen + player * 4).unk_248();
        // observed: 0x807C8438 holds 0x0A, 0x0C, 0x0D, 0x0D.
        let message = TimeUpRelArray::at(crate::platform::rel(0x807C_8438)).unk_0(player as usize);
        abi_call5!(0x800C_9A60, pane, encoding, 1000, message, 0);
    }
    screen_fields.set_unk_25a(0);
    vmethod1(screen + 0x208, 0x18, crate::platform::rel(0x8082_7C50));
}

/// Restarts the time-up screen's open animation.
///
/// Clears the layout animation state, starts animation `0`, shows the root pane
/// at `+0x244` and sets `+0x24B`.
///
/// # Original
/// - Ghidra: `FUN_80646240` at `0x80646240` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646240_FUN_80646240.c`
///
/// # Arguments
/// * `this` - live `dTimeUp_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two layout calls, the pane visibility bit and one byte store.
///
/// # Safety
/// `+0x244` must hold the live root pane.
///
/// # Confidence
/// high - the call order and the bit set are literal.
pub unsafe fn time_up_initialize_state_open_anime_end_wait(this: usize) {
    let time_up = DTimeUp::at(this);
    abi_call1!(0x800C_9500, this + DTimeUp::OFFSET_LAYOUT);
    abi_call3!(0x800C_92F0, this + DTimeUp::OFFSET_LAYOUT, 0, 0);
    let root = time_up.root_pane() as usize;
    LytPane::at(root).set_flags_bb(LytPane::at(root).flags_bb() & 0xFE | 1);
}

/// Raises the "open animation finished" transition.
///
/// # Original
/// - Ghidra: `FUN_806462A0` at `0x806462A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806462a0_FUN_806462a0.c`
///
/// # Arguments
/// * `this` - live `dTimeUp_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches state descriptor `0x80827C90` through interface slot `+0x18`.
///
/// # Safety
/// `+0x208` must hold the live state interface.
///
/// # Confidence
/// high - the gate, the slot and the descriptor pointer are literal.
pub unsafe fn time_up_execute_state_open_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DTimeUp::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(this + DTimeUp::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7C90));
    }
}

/// Plays the time-up sound and restarts the layout.
///
/// Sound cue `0x364` is raised through the main.dol audio owner, layout
/// animation `1` is started and `+0x25C` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80646310` at `0x80646310` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646310_FUN_80646310.c`
///
/// # Arguments
/// * `this` - live `dTimeUp_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays a sound cue, starts one layout animation and writes `+0x25C`.
///
/// # Safety
/// The audio owner at `0x8042A488` must be initialised.
///
/// # Confidence
/// high - the cue id, the animation index and the store are literal.
pub unsafe fn time_up_initialize_state_disp_end_wait(this: usize) {
    let time_up = DTimeUp::at(this);
    // unknown: 0x80195380 plays a sound cue through the owner at 0x8042A488.
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x364, 1);
    abi_call2!(0x800C_9380, this + DTimeUp::OFFSET_LAYOUT, 1);
    time_up.set_unk_25c(0);
}

/// Raises the time-up display transition once its animation has finished.
///
/// Sets the `+0x25A` flag and dispatches state descriptor `0x80827C10`.
///
/// # Original
/// - Ghidra: `FUN_806463B0` at `0x806463B0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806463b0_FUN_806463b0.c`
///
/// # Arguments
/// * `this` - live `dTimeUp_c` screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte and dispatches one interface transition.
///
/// # Safety
/// `+0x208` must hold the live state interface.
///
/// # Confidence
/// high - the gate, the byte store and the descriptor pointer are literal.
pub unsafe fn time_up_execute_state_exit_anime_end_wait(this: usize) {
    let time_up = DTimeUp::at(this);
    if abi_call2!(0x800C_9610, this + DTimeUp::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        time_up.set_unk_25a(1);
        vmethod1(this + DTimeUp::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7C10));
    }
}

/// Releases a plain state object and returns it.
///
/// # Original
/// - Ghidra: `FUN_80645d30` at `0x80645D30` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80645d30_FUN_80645d30.c`
///
/// # Arguments
/// * `this` - object to destroy.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` when both conditions hold.
///
/// # Safety
/// `this` must be null or a live allocation.
///
/// # Confidence
/// high - the guard and the release call are explicit.
pub unsafe fn free_object_when_flagged_80645d30(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destroys the `+0x18` member, then releases the state object.
///
/// # Original
/// - Ghidra: `FUN_80645db0` at `0x80645DB0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80645db0_FUN_80645db0.c`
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
pub unsafe fn destroy_member_then_free_when_flagged_80645db0(this: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80645e10` at `0x80645E10` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80645e10_FUN_80645e10.c`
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
/// high - identical in shape to [`release_sub_object_8062b460`]; the class is `// unknown:`.
pub unsafe fn destroy_member_then_free_when_flagged_80645e10(this: usize, free: i32) -> usize {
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

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80645d70` at `0x80645D70` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80645d70_FUN_80645d70.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn free_object_when_flagged_80645d70(this: usize, count: u32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}


/// Registers the four `dTimeUp_c` state descriptors.
///
/// The states are `DispWait`, `OpenAnimeEndWait`, `DispEndWait` and
/// `ExitAnimeEndWait`. All use state vtable `0x807E344C` and destructor
/// [`destroy_time_up_state_80646930`].
///
/// # Original
/// `FUN_806465f0`, `0x806465F0`, 824 bytes,
/// `work/ghidra/rel-d_basesNP/export/806465f0_FUN_806465f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds four descriptors at `0x80827C10..0x80827CFC` and pushes four
/// registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable is
/// explicit.
pub unsafe fn register_time_up_states_806465f0() {
    register_state_desc(
        crate::platform::rel(0x8082_7C10),
        crate::platform::rel(0x807E_33C8), // dTimeUp_c::StateID_DispWait
        crate::platform::rel(0x807E_344C),
        crate::platform::rel(0x807E_3338),
        crate::platform::rel(0x8064_6930),
        crate::platform::rel(0x8082_7C00),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7C50),
        crate::platform::rel(0x807E_33E4), // dTimeUp_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807E_344C),
        crate::platform::rel(0x807E_335C),
        crate::platform::rel(0x8064_6930),
        crate::platform::rel(0x8082_7C40),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7C90),
        crate::platform::rel(0x807E_3408), // dTimeUp_c::StateID_DispEndWait
        crate::platform::rel(0x807E_344C),
        crate::platform::rel(0x807E_3380),
        crate::platform::rel(0x8064_6930),
        crate::platform::rel(0x8082_7C80),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7CD0),
        crate::platform::rel(0x807E_3428), // dTimeUp_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807E_344C),
        crate::platform::rel(0x807E_33A4),
        crate::platform::rel(0x8064_6930),
        crate::platform::rel(0x8082_7CC0),
    );
}

/// Destroys one registered `dTimeUp_c` state object.
///
/// # Original
/// `FUN_80646930`, `0x80646930`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80646930_FUN_80646930.c`.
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
pub unsafe fn destroy_time_up_state_80646930(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80646590` at `0x80646590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646590_FUN_80646590.c`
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
/// - Ghidra: `FUN_80646590` at `0x80646590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80646590_FUN_80646590.c`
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
pub unsafe fn call_interface_slot_18_80646590(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806465c0` at `0x806465C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806465c0_FUN_806465c0.c`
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
/// - Ghidra: `FUN_806465c0` at `0x806465C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806465c0_FUN_806465c0.c`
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
pub unsafe fn call_interface_slot_c_806465c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
