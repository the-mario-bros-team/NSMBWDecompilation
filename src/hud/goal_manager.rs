//! `dGoalManager_c`: 12 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{W97Table80354e60Data, W97Table80354e90Data};
use crate::game::worldmap::*;
use crate::game::layouts::{UirGoalManagerState};
use crate::game::layouts::{UirGoalManagerOwner};
use crate::game::layouts::{UirGoalManagerPlayer};


/// Constructs the goal-manager screen controller.
///
/// Calls the base constructor `0x8006C420`, installs vtable `0x803222F0` at
/// `+0x60` and the five interface tables at `+0x74..+0x80`, back-links the
/// object at `+0x84`, clears `+0x88`, builds the embedded state manager at
/// `+0x8C` from the `0x80374C90` table, then swaps `+0x74` to the runtime
/// interface table `0x80322340` and publishes the object at `r13 - 0x53BC`.
///
/// # Original
/// - Ghidra: `FUN_8010AF70` at `0x8010AF70` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010af70_FUN_8010af70.c`
///
/// # Arguments
/// * `this` - controller storage, at least `0x8C`+manager bytes.
///
/// # Returns
/// `this`, unchanged (constructor convention).
///
/// # Side effects
/// Nine pointer stores, one state-manager construction and one global publish.
///
/// # Safety
/// `this` must be writable through `+0x88` and the state table must be built
/// before first dispatch.
///
/// # Confidence
/// high - every store and the four-argument state-manager call are literal;
/// the "screen controller" role is inferred from the `dGoalManager_c` state
/// names in `0x8010B890`.
pub unsafe fn goal_manager_ct(this: usize) -> usize {
    platform::call1(FUN_8006C420, this as u32);
    platform::write_u32(this + crate::game::layouts::DGoalManager::OFFSET_VPTR, W97_VTABLE_803222F0 as u32);
    crate::game::layouts::DGoalManager::at(this as usize).set_unk_74(W97_TABLE_80322370 as u32);
    crate::game::layouts::DGoalManager::at(this as usize).set_unk_78(W97_TABLE_802FEAF8 as u32);
    crate::game::layouts::DGoalManager::at(this as usize).set_unk_7c(W97_TABLE_803223A0 as u32);
    crate::game::layouts::DGoalManager::at(this as usize).set_unk_80(W97_TABLE_803223B8 as u32);
    crate::game::layouts::DGoalManager::at(this as usize).set_unk_84(this as u32);
    crate::game::layouts::DGoalManager::at(this as usize).set_unk_88(0);
    platform::call4(
        FUN_8015FC90,
        (this + 0x8C) as u32,
        (this + 0x78) as u32,
        (this + 0x7C) as u32,
        W97_STATE_TABLE_80374C90 as u32,
    );
    crate::game::layouts::DGoalManager::at(this as usize).set_unk_74(W97_TABLE_80322340 as u32);
    platform::write_u32(W97_SDA_53BC, this as u32);
    this
}

/// Frees a screen sub-object when asked.
///
/// # Original
/// - Ghidra: `FUN_8010B010` at `0x8010B010` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b010_FUN_8010b010.c`
///
/// # Arguments
/// * `this` - object, possibly null.
/// * `free_base` - when positive, the object is released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One `0x802B9280(this)` call when both conditions hold.
///
/// # Safety
/// A non-null `this` must be an allocated object.
///
/// # Confidence
/// high - the two guards and the call are literal; the free argument is
/// recovered from the sibling [`s_state_mgr_c_d_goal_manager_c_s_state_method_usr_fi_c_s_f_state_fct_c_s_state_id_chk_cdestructor`], which prints `param_1`.
pub unsafe fn s_f_state_dt(this: usize, free_base: i32) -> usize {
    if this != 0 && free_base > 0 {
        platform::call1(FUN_802B9280, this as u32);
    }
    this
}

/// Frees a screen sub-object when asked (byte-identical to
/// [`s_f_state_dt`]).
///
/// # Original
/// - Ghidra: `FUN_8010B050` at `0x8010B050` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b050_FUN_8010b050.c`
///
/// # Arguments
/// * `this` - object, possibly null.
/// * `free_base` - when positive, the object is released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One `0x802B9280(this)` call when both conditions hold.
///
/// # Safety
/// A non-null `this` must be an allocated object.
///
/// # Confidence
/// high - identical control flow to `0x8010B010`.
pub unsafe fn s_f_state_fct_dt_8010b050(this: usize, free_base: i32) -> usize {
    if this != 0 && free_base > 0 {
        platform::call1(FUN_802B9280, this as u32);
    }
    this
}

/// Dispatches the `+0x74` interface's `+0x10` slot and reports success.
///
/// # Original
/// - Ghidra: `FUN_8010B1F0` at `0x8010B1F0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b1f0_FUN_8010b1f0.c`
///
/// # Arguments
/// * `this` - goal-manager screen controller.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// One virtual call on the interface object at `this + 0x74`.
///
/// # Safety
/// `this + 0x74` must hold a live interface vtable.
///
/// # Confidence
/// medium - the store and the slot offset are literal, but the export drops
/// the receiver; every sibling slot call in this group passes `this + 0x74`,
/// which is the receiver used here.
pub unsafe fn goal_manager_execute(this: usize) -> u32 {
    let _ = vcall0(this + 0x74, 0x10);
    1
}

/// Leaves the wait state when any player controller is idle.
///
/// Scans player slots `0..3` while `0x800B4710` returns null or the shared
/// `+0x10` word still has bit `0x10` set. When the scan runs past slot `3`,
/// marks the owner's `+0x375` byte and posts the `KiMePose` state record on
/// the `+0x74` interface.
///
/// # Original
/// - Ghidra: `FUN_8010B2C0` at `0x8010B2C0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b2c0_FUN_8010b2c0.c`
///
/// # Arguments
/// * `this` - goal-manager screen controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four controller lookups and, on timeout, one byte store plus one
/// state transition.
///
/// # Safety
/// The global at `r13 - 0x59EC` must be a live state object; `this + 0xB0`
/// must point at the owner record.
///
/// # Confidence
/// medium - the loop, mask test and event are literal; the `+0xB0` owner and
/// `+0x375` byte roles are inferred from the surrounding handlers.
pub unsafe fn goal_manager_execute_state_ki_me_pose_start_wait(this: usize) {
    let state = platform::read_u32(SDA_59EC_PTR) as usize;
    let state_fields = UirGoalManagerState::at(state);
    let mut slot = 0usize;
    loop {
        let record = platform::call1(W97_FUN_800B4710, slot as u32);
        if record != 0 && (state_fields.unk_10() & 0x10) == 0 {
            return;
        }
        slot += 1;
        if slot > 3 {
            let owner = crate::game::layouts::DGoalManager::at(this as usize).unk_b0() as usize;
            let owner_fields = UirGoalManagerOwner::at(owner);
            owner_fields.set_unk_375(1);
            let _ = vcall1(this + 0x74, 0x18, W97_STATE_80374CD0 as u32);
            return;
        }
    }
}

/// Posts the `MessageOpen` state when no controller reports idle.
///
/// Scans player slots `0..3` while `0x800B4710` returns null or the shared
/// `+0x10` word has bit `0x10` clear. When the scan runs past slot `3`, posts
/// the `MessageOpen` state record on the `+0x74` interface.
///
/// # Original
/// - Ghidra: `FUN_8010B370` at `0x8010B370` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b370_FUN_8010b370.c`
///
/// # Arguments
/// * `this` - goal-manager screen controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four controller lookups and, on timeout, one state transition.
///
/// # Safety
/// The global at `r13 - 0x59EC` must be live.
///
/// # Confidence
/// medium - the mirrored mask test and event are literal; the state name is
/// read from the `0x8010B890` table.
pub unsafe fn goal_manager_execute_state_ki_me_pose(this: usize) {
    let state = platform::read_u32(SDA_59EC_PTR) as usize;
    let state_fields = UirGoalManagerState::at(state);
    let mut slot = 0usize;
    loop {
        let record = platform::call1(W97_FUN_800B4710, slot as u32);
        if record != 0 && (state_fields.unk_10() & 0x10) != 0 {
            return;
        }
        slot += 1;
        if slot > 3 {
            let _ = vcall1(this + 0x74, 0x18, W97_STATE_80374D50 as u32);
            return;
        }
    }
}

/// Posts the `ScoreCalc` state when no layout animation is still running.
///
/// Walks the three stored animation indices (skipping index `1`) through
/// `0x800C9610`; the first unfinished animation aborts without a transition,
/// otherwise the `ScoreCalc` record is posted on `+0x74`.
///
/// # Original
/// - Ghidra: `FUN_8010B420` at `0x8010B420` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b420_FUN_8010b420.c`
///
/// # Arguments
/// * `this` - goal-manager screen controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three animation-state queries and one possible state transition.
///
/// # Safety
/// `this + 0xB0` must point at a record whose `+0x70` is a live layout.
///
/// # Confidence
/// medium - the loop and its `slot == 1` skip are literal; the animation and
/// state roles are inferred.
pub unsafe fn goal_manager_execute_state_message_on_stage(this: usize) {
    let owner = crate::game::layouts::DGoalManager::at(this as usize).unk_b0() as usize;
    let mut slot = 0usize;
    let mut finished = true;
    loop {
        if slot != 1
            // observed 0x8010B454: `bl 0x800C9610` (animation still playing).
            && platform::call2(0x800C_9610, (owner + 0x70) as u32, slot as u32) != 0
        {
            break;
        }
        slot += 1;
        if slot > 2 {
            finished = false;
            break;
        }
    }
    if !finished {
        let _ = vcall1(this + 0x74, 0x18, W97_STATE_80374D90 as u32);
    }
}

/// Posts the `ClearWait` state when the goal is finished.
///
/// # Original
/// - Ghidra: `FUN_8010B570` at `0x8010B570` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b570_FUN_8010b570.c`
///
/// # Arguments
/// * `this` - goal-manager screen controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the owner's `+0x376` byte is set: resets the goal timer through
/// `0x8005C1A0`, sets the global player's `+0x44C` byte and posts the
/// `ClearWait` state.
///
/// # Safety
/// `this + 0xB0` must point at the owner record; the globals at
/// `r13 - 0x59EC` and `r13 - 0x5358` must be live.
///
/// # Confidence
/// medium - every store and call is literal; the flag/owner roles are
/// inferred from the state handlers.
pub unsafe fn goal_manager_execute_state_message_exit(this: usize) {
    let owner = crate::game::layouts::DGoalManager::at(this as usize).unk_b0() as usize;
    let owner_fields = UirGoalManagerOwner::at(owner);
    if owner_fields.unk_376() != 0 {
        platform::call1(W97_FUN_8005C1A0, platform::read_u32(SDA_59EC_PTR));
        let player = platform::read_u32(W97_SDA_5358) as usize;
        let player_fields = UirGoalManagerPlayer::at(player);
        player_fields.set_unk_44c(1);
        let _ = vcall1(this + 0x74, 0x18, W97_STATE_80374E50 as u32);
    }
}

/// Selects the course mode and binds the four result panes.
///
/// Reads the global goal state: `0` selects mode `1`, anything else mode `3`.
/// Then, for each of the four pane indices in `0x80354E60`, binds the pane
/// from `0x80354E90` on the object at `r13 - 0x56D0`.
///
/// # Original
/// - Ghidra: `FUN_8010B5F0` at `0x8010B5F0` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b5f0_FUN_8010b5f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One mode selection and up to four layout animation binds.
///
/// # Safety
/// The globals at `r13 - 0x59EC` and `r13 - 0x56D0` must be live; the pane
/// table entries must be valid.
///
/// # Confidence
/// medium - the mode branch, the four-iteration table walk and the indexed
/// table read are literal; the pane roles come from `0x800CE940`'s use in
/// `src/engine/display.rs`.
pub unsafe fn goal_manager_initialize_state_clear_wait() {
    let state = platform::read_u32(SDA_59EC_PTR);
    let mode = if platform::call1(W97_FUN_8005B7D0, state) == 0 {
        1
    } else {
        3
    };
    platform::call1(W97_FUN_800B4FB0, mode);
    let layout = platform::read_u32(W94_SDA_56D0) as usize;
    if layout != 0 {
        for index in 0..4usize {
            let pane = W97Table80354e60Data::at(W97_TABLE_80354E60).unk_0(index as usize) as usize;
            let value = W97Table80354e90Data::at(W97_TABLE_80354E90).unk_0(pane as usize);
            platform::call3(W97_FUN_800CE940, layout as u32, value, index as u32);
        }
    }
}

/// Forwards three arguments to `0x802DCBFC` with the first repeated.
///
/// # Original
/// - Ghidra: `FUN_8010B830` at `0x8010B830` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b830_FUN_8010b830.c`
///
/// # Arguments
/// * `first` - argument printed as `param_1`; passed third.
/// * `second` - argument printed as `param_2`; passed first and second.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x802DCBFC(second, second, first)` call.
///
/// # Safety
/// Both values must satisfy the callee's expectations.
///
/// # Confidence
/// high - the argument order is literal; the callee role is unknown.
/// `// unknown:` `0x802DCBFC` is not identified in the image.
pub unsafe fn s_f_state_id_execute_state_8010b830(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards three arguments to `0x802DCBFC` (byte-identical to
/// [`s_f_state_id_execute_state_8010b830`]).
///
/// # Original
/// - Ghidra: `FUN_8010B860` at `0x8010B860` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010b860_FUN_8010b860.c`
///
/// # Arguments
/// * `first` - passed third.
/// * `second` - passed first and second.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x802DCBFC(second, second, first)` call.
///
/// # Safety
/// Both values must satisfy the callee's expectations.
///
/// # Confidence
/// high - identical instruction sequence to `0x8010B830`.
pub unsafe fn s_f_state_id_initialize_state_8010b860(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0xc, second, first);
}

/// Releases the named state object and optionally frees the wrapper.
///
/// # Original
/// - Ghidra: `FUN_8010BF30` at `0x8010BF30` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010bf30_FUN_8010bf30.c`
///
/// # Arguments
/// * `this` - object, possibly null.
/// * `free_base` - when positive, the wrapper is released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` for every non-null `this`, then `0x802B9280(this)`
/// when `free_base > 0`.
///
/// # Safety
/// A non-null `this` must be a live state/name object.
///
/// # Confidence
/// high - the comma-operator order (destroy first, free conditionally) is
/// literal.
pub unsafe fn s_f_state_id_dt_8010bf30(this: usize, free_base: i32) -> usize {
    if this != 0 {
        platform::call2(FUN_8015F800, this as u32, 0);
        if free_base > 0 {
            platform::call1(FUN_802B9280, this as u32);
        }
    }
    this
}
