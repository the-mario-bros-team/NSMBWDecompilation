//! `dWarningBattery_c`: 17 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{TableBatteryPresentPaneData, WarningBatteryTableArray};
use crate::game::layouts::{UiStateMgr};
use crate::ui::hud::*;
use crate::game::layouts::{DWarningBattery};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{WarningBatteryShared};
use crate::game::layouts::{WarningBatteryBase};
use crate::game::layouts::{WarningBatteryPlayer};
use crate::game::layouts::{UirWarningBatteryRecord};
use crate::game::layouts::{UirWarningBatterySource};
use crate::game::layouts::{WarningBatteryRow4};


// ===========================================================================
// Cluster 2: batteryInfo warning scene (layout at +0x08)
// ===========================================================================

/// Constructs the `batteryInfo` warning scene: installs the scene and four
/// member vtables, constructs the layout at `+0x08` and a base sub-object at
/// `+0x1B8`, then placement-constructs four 12-byte battery records at
/// `+0x254`.
///
/// The member vtables at `+0x1A0..+0x1AC` and the self pointer at `+0x1B0`
/// are written first; `+0x1A0` is then overwritten with the "constructed"
/// vtable (`0x802FFAE8`), which is the pattern NW4R uses for
/// `Scene`/`Layout` multiple inheritance.
///
/// # Original
/// - Ghidra: `FUN_80015d60` at `0x80015D60` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015d60_FUN_80015d60.c`
///
/// # Arguments
/// - `this`: storage for the scene; must be at least `0x285` bytes.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtables, calls the layout constructor and
/// `0x8015FC90(this+0x1B8, ...)`, constructs four 12-byte objects at `+0x254`
/// with constructor `0x80015E30` and destructor `0x8000FBF0`, clears the
/// build flag at `+0x284`.
///
/// # Safety
/// `this` must be writable target memory of sufficient size.
///
/// # Confidence
/// medium - all writes/addresses are observed; the vtable identities and the
/// four-object record type are unknown.
///
/// Ghidra: 80015d60 80015d60_FUN_80015d60.c
pub unsafe fn warning_battery_ct(this: usize) -> usize {
    let warning = DWarningBattery::at(this);
    // +0x00: scene vtable.
    platform::write_u32(this, VT_BATTERY_SCENE);

    // +0x08: embedded layout.
    platform::call1(FN_800C8950, p32(this + 8));

    // +0x1A0..+0x1AC: four member sub-object vtables.
    platform::write_u32(warning.state_mgr_addr() as usize, VT_BATTERY_MEMBER_A_FIRST);
    UiStateMgr::at(this + DWarningBattery::OFFSET_STATE_MGR).set_unk_4( VT_SHARED_MEMBER_1A4);
    UiStateMgr::at(this + DWarningBattery::OFFSET_STATE_MGR).set_unk_8( VT_BATTERY_MEMBER_A8);
    UiStateMgr::at(this + DWarningBattery::OFFSET_STATE_MGR).set_unk_c( VT_BATTERY_MEMBER_AC);

    // +0x1B0/+0x1B4: back-pointer to the scene and a zero word.
    UiStateMgr::at(this + DWarningBattery::OFFSET_STATE_MGR).set_unk_10( p32(this));
    UiStateMgr::at(this + DWarningBattery::OFFSET_STATE_MGR).set_unk_14( 0);

    // +0x1B8: base sub-object; Ghidra shows a 1-argument prototype but the
    // call site passes four arguments, so all four are forwarded here.
    call4(
        FN_8015FC90,
        p32(this + DWarningBattery::OFFSET_STATE_MGR + 0x18),
        p32(this + DWarningBattery::OFFSET_STATE_MGR + 0x4),
        p32(this + DWarningBattery::OFFSET_STATE_MGR + 0x8),
        p32(DAT_80351EF8),
    );

    // +0x1A0: vtable after base construction.
    platform::write_u32(warning.state_mgr_addr() as usize, VT_BATTERY_MEMBER_A);

    // +0x254..+0x283: four 12-byte records (ctor 0x80015E30, dtor 0x8000FBF0).
    call5(
        FN_802DC9A0,
        p32(this + 0x254),
        p32(FN_80015E30),
        p32(FN_8000FBF0),
        0xC,
        4,
    );

    // +0x284: build flag.
    warning.set_unk_284(0);

    this
}

/// Destroys a `batteryInfo`-family object when the delete flag is positive.
///
/// This is the usual MetroWerks deleting-destructor shape: if the pointer is
/// non-null and `flag > 0`, release it with `0x802B9280`; return the pointer.
///
/// # Original
/// - Ghidra: `FUN_80015e80` at `0x80015E80` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015e80_FUN_80015e80.c`
///
/// # Arguments
/// - `this`: object pointer (`0` is allowed).
/// - `flag`: `> 0` requests the release; `<= 0` only returns `this`.
///
/// # Returns
/// `this` (the Ghidra output returns the incoming pointer even after release).
///
/// # Side effects
/// Frees `this` when `flag > 0`.
///
/// # Safety
/// If `flag > 0`, `this` must be a heap pointer owned by the game allocator.
///
/// # Confidence
/// high - canonical destructor shape, no unresolved fields.
///
/// Ghidra: 80015e80 80015e80_FUN_80015e80.c
pub unsafe fn s_f_state_fct_dt_80015e80(this: usize, flag: i32) -> usize {
    if this != 0 && flag > 0 {
        // observed: r3 still holds `this` at the call; the callee prototype
        // takes the pointer as its first argument.
        platform::call1(FN_802B9280, p32(this));
    }
    this
}

/// Destroys the full `batteryInfo` warning scene: destroys the four 12-byte
/// records at `+0x254`, releases the base sub-object at `+0x1B8`, destroys the
/// embedded layout, then optionally frees the scene.
///
/// # Original
/// - Ghidra: `FUN_80015f90` at `0x80015F90` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015f90_FUN_80015f90.c`
///
/// # Arguments
/// - `this`: scene object (`0` is allowed).
/// - `flag`: `> 0` frees the scene after teardown.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the record destructors (`0x8000FBF0`), the base-object destructor, and
/// `lyt::Layout` destruction (`0x800C89A0(..., -1)`); optionally frees.
///
/// # Safety
/// `this` must be a fully constructed scene (or null); the records and layout
/// must be valid.
///
/// # Confidence
/// medium - the call sequence is exact; `0x802DCA98`'s element type is
/// inferred from the paired constructor call in [`warning_battery_ct`].
///
/// Ghidra: 80015f90 80015f90_FUN_80015f90.c
pub unsafe fn warning_battery_dt(this: usize, flag: i32) -> usize {
    if this != 0 {
        // Destroy four 12-byte records at +0x254 with dtor 0x8000FBF0.
        call4(FN_802DCA98, p32(this + 0x254), p32(FN_8000FBF0), 0xC, 4);

        // observed: `this != -0x1A0` and `this + 0x1B8 != 0` guards. The first
        // is a Ghidra artifact of pointer arithmetic; both are preserved.
        if p32(this) != 0xFFFF_FE60 && this.wrapping_add(0x1B8) != 0 {
            platform::call2(FN_8015F9F0, p32(this + DWarningBattery::OFFSET_STATE_MGR + 0x18), 0);
        }

        // Destroy the embedded layout with flag -1 (no free).
        platform::call2(FN_800C89A0, p32(this + 8), 0xFFFF_FFFF);

        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Builds the `batteryInfo` warning scene on first use and initialises its
/// four player battery widgets.
///
/// Sequence (observed):
/// 1. guard on `+0x284`; load `batteryInfo/batteryInfo.arc` (`0` -> failure);
/// 2. virtual `layout + 0x14` loads `batteryInfo_10.brlyt`;
/// 3. bind 10 `.brlan` animations and 11 battery-bar panes with their player
///    index table;
/// 4. fetch the layout animation handle into `+0x1DC`;
/// 5. resolve 9 node names into `+0x1E0` and 20 piece names into `+0x204`;
/// 6. bind 8 text names to animation indices `[0,0,1,1,2,3,4,5]`;
/// 7. show the animation handle, clear the six per-widget flags, copy the
///    four `Null_battPosNP` translations into local records, then flush and
///    advance the layout.
///
/// # Original
/// - Ghidra: `FUN_80016020` at `0x80016020` (488 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80016020_FUN_80016020.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene object from [`warning_battery_ct`].
///
/// # Returns
/// `1` when built (or already built), `0` when the archive load fails.
///
/// # Side effects
/// Loads an archive and layout, allocates panes/animation objects, writes
/// `+0x1DC..+0x283` and the flags `+0x284..+0x28A`.
///
/// # Safety
/// `this` must be a live scene; the vtable at `+0x10` and the pane pointers
/// written into the object must be valid.
///
/// # Confidence
/// high - every table address and count is observed in the Ghidra output and
/// its contents were verified in the ELF.
///
/// Ghidra: 80016020 80016020_FUN_80016020.c
pub unsafe fn warning_battery_create_layout(this: usize) -> u32 {
    let warning = DWarningBattery::at(this);
    // +0x284: build flag. Already built -> success.
    if warning.unk_284() != 0 {
        return 1;
    }

    // Load "batteryInfo/batteryInfo.arc"; 0 means the load failed.
    let loaded = platform::call3(
        FN_800C8CB0,
        p32(this + 8),
        p32(S_BATTERY_INFO_ARC),
        0,
    );
    if loaded == 0 {
        return 0;
    }

    // Virtual layout+0x14: load "batteryInfo_10.brlyt".
    let load = vtable_method(this, 0x10, 0x14);
    platform::call3(load, p32(this + 8), p32(S_BATTERY_INFO_BRLYT), 0);

    // Bind the 4 in-window animations.
    platform::call3(FN_800C8FB0, p32(this + 8), p32(TABLE_BATTERY_ANIMS), 4);

    // Bind 11 battery-bar panes; 0x802EDE40 maps each to a player index.
    call4(
        FN_800C90F0,
        p32(this + 8),
        p32(TABLE_BATTERY_BARS),
        p32(TABLE_BATTERY_BAR_PLAYER),
        0xB,
    );

    // +0x1DC: layout animation handle.
    let anim = platform::call1(FN_80007220, p32(this + 8));
    warning.set_unk_1dc(anim);

    // +0x1E0..+0x1FF: 9 node names (N_batt_00 .. Null_battPos4P .. N_batt).
    call4(
        FN_800C8D60,
        p32(this + 8),
        p32(TABLE_BATTERY_NODES),
        p32(this + 0x1E0),
        9,
    );

    // +0x204..+0x253: 20 battery-piece panes.
    call4(
        FN_800C8E40,
        p32(this + 8),
        p32(TABLE_BATTERY_PIECES),
        p32(this + 0x204),
        0x14,
    );

    // 8 text panes bound to animation indices [0,0,1,1,2,3,4,5], frame 200.
    call5(
        FN_800C8F20,
        p32(this + 8),
        p32(TABLE_BATTERY_TEXTS),
        p32(TABLE_BATTERY_TEXT_INDEX),
        200,
        8,
    );

    // Show the animation handle (set visibility bit 0).
    let anim_ptr = warning.unk_1dc() as usize;
    LytPane::at(anim_ptr as usize).set_flags_bb((LytPane::at(anim_ptr as usize).flags_bb() & 0xFE) | 1);

    // +0x284: built. The following flag clears are interleaved exactly as in
    // the Ghidra output (pane loads happen between them).
    warning.set_unk_284(1);

    let pane0 = warning.unk_1e0() as usize;
    warning.set_unk_285(0);

    let pane1 = warning.unk_1e4() as usize;
    warning.set_unk_28a(0);

    let pane2 = warning.unk_1e8() as usize;
    warning.set_unk_286(0);

    let pane3 = warning.unk_1ec() as usize;

    // Copy the four node translations (pane +0x2C/+0x30/+0x34) into the four
    // 12-byte records at +0x254, +0x260, +0x26C, +0x278.
    copy_vec3(pane0 + 0x2C, this + 0x254);
    warning.set_unk_287(0);

    copy_vec3(pane1 + 0x2C, this + 0x260);
    warning.set_unk_288(0);

    copy_vec3(pane2 + 0x2C, this + 0x26C);
    warning.set_unk_289(0);

    copy_vec3(pane3 + 0x2C, this + 0x278);

    // Flush/animate the layout and run the virtual close-like method +0x10.
    platform::call3(FN_800C93D0, p32(this + 8), 0, 0);
    platform::call1(FN_800C9560, p32(this + 8));

    let flush = vtable_method(this, 0x10, 0x10);
    platform::call1(flush, p32(this + 8));

    platform::call1(FN_800C9500, p32(this + 8));

    // +0x14: page/mode id (0x97 = 151).
    platform::write_u8(this + DWarningBattery::OFFSET_LAYOUT + 0xC, 0x97);
    1
}

/// Finalises the `batteryInfo` scene: if the "window open" flag `+0x28A` is
/// set, snap animations to their end state and notify the member sub-object;
/// then always tick and close the layout.
///
/// # Original
/// - Ghidra: `FUN_80016210` at `0x80016210` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80016210_FUN_80016210.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x28A = 0`, calls virtual `+0x18` on `this + 0x1A0`, ticks
/// `0x800C9560`, and calls virtual `+0x10` on the layout.
///
/// # Safety
/// `this` must be a live scene; both vtables must be valid.
///
/// # Confidence
/// high - exact control flow and vtable offsets.
///
/// Ghidra: 80016210 80016210_FUN_80016210.c
pub unsafe fn warning_battery_execute(this: usize) {
    let warning = DWarningBattery::at(this);
    if warning.unk_28a() != 0 {
        platform::call1(FN_800C9500, p32(this + 8));
        warning.set_unk_28a(0);

        // Virtual +0x18 on the member at +0x1A0 (animation/state argument).
        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningBattery::OFFSET_STATE_MGR), p32(DAT_80351EF8));
    }

    // Virtual +0x10 on the member at +0x1A0.
    let member_close = vtable_method(this, 0x1A0, 0x10);
    platform::call1(member_close, p32(this + DWarningBattery::OFFSET_STATE_MGR));

    platform::call1(FN_800C9560, p32(this + 8));

    // Virtual +0x10 on the layout.
    let layout_close = vtable_method(this, 0x10, 0x10);
    platform::call1(layout_close, p32(this + 8));
}

/// Inserts the `batteryInfo` layout node into the global sorted list when the
/// scene's "visible/started" flag `+0x285` is set.
///
/// # Original
/// - Ghidra: `FUN_800162c0` at `0x800162C0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800162c0_FUN_800162c0.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene object; list node at `+0x08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May link the node into the global list at `0x80377AB0`.
///
/// # Safety
/// `this + 8` must be a valid list node whose `+0x0C` byte is readable.
///
/// # Confidence
/// medium - the guard is exact; the global list's role is inferred from the
/// insert helper's body.
///
/// Ghidra: 800162c0 800162c0_FUN_800162c0.c
pub unsafe fn warning_battery_draw(this: usize) {
    let warning = DWarningBattery::at(this);
    if warning.unk_285() != 0 {
        platform::call1(THUNK_80163850, p32(this + 8));
    }
}

/// Stops animation index `0` at the current frame and clears the "window open"
/// flag `+0x28A`.
///
/// # Original
/// - Ghidra: `FUN_800163f0` at `0x800163F0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800163f0_FUN_800163f0.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(layout, 0, 0)` and writes `+0x28A = 0`.
///
/// # Safety
/// `this + 8` must be a live layout object.
///
/// # Confidence
/// high - exact control flow.
///
/// Ghidra: 800163f0 800163f0_FUN_800163f0.c
pub unsafe fn warning_battery_initialize_state_open_anime_end_wait(this: usize) {
    let warning = DWarningBattery::at(this);
    platform::call3(FN_800C92F0, p32(this + 8), 0, 0);
    warning.set_unk_28a(0);
}

/// Refreshes the battery widget's pane set after the layout animation ends:
/// shows animation slot 5 and, for each connected controller channel, the
/// matching `Null_battPosNP` slot (indices 6..9).
///
/// `0x800C9610(layout, -1)` returns the "finished" byte of the current
/// animation; the body only runs when it is `0`.
///
/// # Original
/// - Ghidra: `FUN_800166b0` at `0x800166B0` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800166b0_FUN_800166b0.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears per-animation bytes via `0x800C9380` for slots `5` and `6 + i`, and
/// calls virtual `+0x18` on the member at `+0x1A0`.
///
/// # Safety
/// `this` must be a live scene; the layout at `+0x08` must have animations
/// bound.
///
/// # Confidence
/// medium - control flow is exact; the `0x800B4710` controller-type test is
/// inferred from its `value == 3` body.
///
/// Ghidra: 800166b0 800166b0_FUN_800166b0.c
pub unsafe fn warning_battery_execute_state_low_battery_anime_end_wait(this: usize) {
    let finished = platform::call2(FN_800C9610, p32(this + 8), 0xFFFF_FFFF);
    if finished == 0 {
        // Slot 5 = "N_batt" summary animation.
        platform::call2(FN_800C9380, p32(this + 8), 5);

        // Slots 6..9 = Null_battPos1P..4P; show only connected channels.
        let mut i: u32 = 0;
        loop {
            if platform::call1(FN_800B4710, i) != 0 {
                platform::call2(FN_800C9380, p32(this + 8), i + 6);
            }
            i += 1;
            if i >= 4 {
                break;
            }
        }

        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningBattery::OFFSET_STATE_MGR), p32(DAT_80351FB8));
    }
}

/// Restarts the `batteryInfo` layout animations: snaps them to their end state
/// and starts animation index `10` with the "no seek" flag.
///
/// # Original
/// - Ghidra: `FUN_800167b0` at `0x800167B0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800167b0_FUN_800167b0.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500(layout)` and `0x800C92F0(layout, 10, 0)`.
///
/// # Safety
/// `this + 8` must be a live layout with at least 11 animations.
///
/// # Confidence
/// high - exact control flow.
///
/// Ghidra: 800167b0 800167b0_FUN_800167b0.c
pub unsafe fn warning_battery_initialize_state_exit_anime_end_wait(this: usize) {
    platform::call1(FN_800C9500, p32(this + 8));
    platform::call3(FN_800C92F0, p32(this + 8), 10, 0);
}

/// Closes the `batteryInfo` window once its animation has finished: clears the
/// visible flag and the "started" flag, then notifies the member sub-object.
///
/// # Original
/// - Ghidra: `FUN_800167f0` at `0x800167F0` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800167f0_FUN_800167f0.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x285 = 0`, clears bit 0 at `[+0x1DC]+0xBB`, calls virtual `+0x18`
/// on `this + 0x1A0`.
///
/// # Safety
/// `this` must be a live scene; `+0x1DC` must hold a pane pointer.
///
/// # Confidence
/// high - exact control flow and offsets.
///
/// Ghidra: 800167f0 800167f0_FUN_800167f0.c
pub unsafe fn warning_battery_execute_state_exit_anime_end_wait(this: usize) {
    let warning = DWarningBattery::at(this);
    let finished = platform::call2(FN_800C9610, p32(this + 8), 0xFFFF_FFFF);
    if finished == 0 {
        warning.set_unk_285(0);

        let pane = warning.unk_1dc() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);

        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningBattery::OFFSET_STATE_MGR), p32(DAT_80351EF8));
    }
}

/// Marks the battery window as started and records which of its four player
/// widgets are enabled.
///
/// Bit 0 -> player 1 (`+0x286`), bit 1 -> player 2 (`+0x287`), bit 2 ->
/// player 3 (`+0x288`), bit 3 -> player 4 (`+0x289`). The started flag
/// `+0x285` is always set.
///
/// # Original
/// - Ghidra: `FUN_80016870` at `0x80016870` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80016870_FUN_80016870.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene object.
/// - `mask`: per-player enable bits (only the low four are used).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x285..+0x289`.
///
/// # Safety
/// `this` must be writable for at least `0x28A` bytes.
///
/// # Confidence
/// high - exact bit mapping from the Ghidra output.
///
/// Ghidra: 80016870 80016870_FUN_80016870.c
pub unsafe fn warning_battery_set_disp(this: usize, mask: u32) {
    let warning = DWarningBattery::at(this);
    warning.set_unk_285(1);

    if mask & 1 != 0 {
        warning.set_unk_286(1);
    }
    if mask & 2 != 0 {
        warning.set_unk_287(1);
    }
    if mask & 4 != 0 {
        warning.set_unk_288(1);
    }
    if mask & 8 == 0 {
        return;
    }
    warning.set_unk_289(1);
}

/// Releases an `errorInfo` warning object.
///
/// The embedded sub-object destructor `0x8015F800` is called on `this`, then
/// the storage is freed when `flag > 0`.
///
/// # Original
/// - Ghidra: `FUN_80016e80` at `0x80016E80` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80016e80_FUN_80016e80.c`
///
/// # Arguments
/// - `this`: object to release; `0` is accepted.
/// - `flag`: `> 0` frees the storage.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls the record destructor and optionally `0x802B9280`.
///
/// # Safety
/// `this` must be a constructed object or null.
///
/// # Confidence
/// high - one guarded call pair.
pub unsafe fn s_f_state_id_dt_80016e80(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Destroys the embedded layout of a `batteryInfo` scene.
///
/// The body is a single call to the layout teardown `0x800C9930` on `this + 8`,
/// matching [`small_score_do_delete`] for the `pointGet` layout at `+4`.
///
/// # Original
/// - Ghidra: `FUN_800162e0` at `0x800162E0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800162e0_FUN_800162e0.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the layout children and animation lists through `0x800C9930`.
///
/// # Safety
/// `this + 8` must point at a live NW4R layout object.
///
/// # Confidence
/// high - one call with one observed argument.
pub unsafe fn warning_battery_do_delete(this: usize) -> u32 {
    platform::call1(FN_800C9930, p32(this + 8))
}

/// Refreshes the four per-player battery slots.
///
/// Hides the four pane slots at `+0x1E0..+0x1EC`, asks `0x800B4710` whether
/// each controller channel is present, and for a present channel clears the
/// enabled byte, reads the level word from `+0x50` of the SDA controller
/// record, stores it at `+0x294` of the slot, and sets the enabled byte. A
/// negative level aborts the scan. On normal completion the shared animation
/// handle at `+0x1DC` is shown and virtual slot `+0x18` of the member object is
/// notified.
///
/// # Original
/// - Ghidra: `FUN_80016300` at `0x80016300` (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80016300_FUN_80016300.c`
/// - Removed: the modelled `0x802DCD70`/`0x802DCDBC` calls. They are the
///   `_savegpr_26`/`_restgpr_26` compiler helpers (register spill/restore
///   only); the object is the incoming `r3`.
///
/// # Arguments
/// - `param_1`: controller-info object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four pane visibility bytes, the four enabled bytes at
/// `+0x286 + i`, four level words at `+0x294 + i*4`, the handle at `+0x1DC`,
/// and calls the member notification.
///
/// # Safety
/// The controller-info object must be live; every pane pointer at
/// `+0x1E0 + i*4` must be valid.
///
/// # Confidence
/// medium - the loop and stores are literal; the SDA record at
/// `r13 - 0x5658` is read by address and its name is unknown.
pub unsafe fn warning_battery_execute_state_disp_wait(param_1: usize) {
    let base = param_1;
    let base_view = WarningBatteryBase::at(base);
    if base_view.unk_285() != 0 {
        let mut aborted = false;
        let mut index = 0u32;
        let mut slot = base;
        let mut entry_offset = 0usize;

        while index < 4 {
            let pane = WarningBatteryPlayer::at(slot).unk_1e0() as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);

            if platform::call1(FN_800B4710, index) != 0 {
                WarningBatteryBase::at(base).set_unk_286(index as usize, 0);

                let table = platform::read_u32(SDA_BASE - 0x5658) as usize;
                let record = WarningBatteryTableArray::at(table).unk_4(entry_offset as usize) as usize;
                let record_fields = UirWarningBatteryRecord::at(record);
                let level = record_fields.unk_50();
                if level < 0 {
                    aborted = true;
                    break;
                }
                WarningBatteryPlayer::at(slot).set_unk_294(level);
                WarningBatteryBase::at(base).set_unk_286(index as usize, 1);
            }

            index += 1;
            slot += 4;
            entry_offset += 4;
        }

        if !aborted {
            let pane = base_view.unk_1dc() as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
            let notify = vtable_method(base, 0x1A0, 0x18);
            platform::call2(notify, p32(base + 0x1A0), p32(DAT_80351F38));
        }
    }
}

/// Per-frame update of the battery warning panes.
///
/// Waits for the layout animation to finish, hides the twenty battery bar
/// panes, then walks the four controller slots. For every connected player it
/// shows the player's `N_batt` pane, copies the three position words, starts
/// the player animation, and shows one bar pane per battery level. Finally it
/// copies the position of the last visible bar into the shared `A00_Battery`
/// pane and notifies the member object.
///
/// # Original
/// - Ghidra: `FUN_80016430` at `0x80016430` (596 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80016430_FUN_80016430.c`
/// - Removed: the modelled `0x802DCD70`/`0x802DCDBC` calls. They are the
///   `_savegpr_26`/`_restgpr_26` compiler helpers (register spill/restore
///   only); the scene object is the incoming `r3`.
///
/// # Arguments
/// - `param_1`: `batteryInfo` scene (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes pane visibility bytes, pane position words, animation state, and
/// calls the member notification at virtual slot `+0x18`.
///
/// # Safety
/// `param_1` must be the live `batteryInfo` scene; every pane pointer read
/// from `+0x1E0`/`+0x204` must be valid.
///
/// # Confidence
/// high - every loop bound, store and call is literal. The two tables are
/// used by address and their contents are observed, not interpreted.
pub unsafe fn warning_battery_execute_state_open_anime_end_wait(param_1: usize) {
    let base = param_1;
    let base_view = WarningBatteryBase::at(base);
    let finished = platform::call2(FN_800C9610, p32(base + 8), 0xFFFF_FFFF);

    if finished == 0 {
        // Hide two blocks of ten bar panes: nine pointers at +0x204..+0x224
        // followed by the tenth at +0x228, then advance to the next block.
        let mut block = base;
        for _ in 0..2 {
            for index in 0..9 {
                let pane = WarningBatteryRow4::at(block + index * 4).unk_204() as usize;
                LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
            }
            let last = WarningBatteryPlayer::at(block).unk_228() as usize;
            LytPane::at(last as usize).set_flags_bb(LytPane::at(last as usize).flags_bb() & 0xFE);
            block += 0x28;
        }

        let mut present = 0usize;
        let mut record_offset = 0usize;
        let mut player_slot = base;
        let mut level_map = TABLE_BATTERY_LEVEL_PANES;

        for player in 0..4usize {
            if platform::call1(FN_800B4710, player as u32) != 0 {
                let pane = WarningBatteryPlayer::at(player_slot).unk_1e0() as usize;
                LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);

                LytPane::at(pane as usize).translate().set_x(f32::from_bits(WarningBatteryBase::at(base).unk_254(record_offset as usize)));
                LytPane::at(pane as usize).translate().set_y(f32::from_bits(WarningBatteryBase::at(base).unk_258(record_offset as usize)));
                LytPane::at(pane as usize).translate().set_z(f32::from_bits(WarningBatteryBase::at(base).unk_25c(record_offset as usize)));

                platform::call3(FN_800C92F0, p32(base + 8), player as u32 + 1, 0);

                let level = WarningBatteryPlayer::at(player_slot).unk_294();
                record_offset += 0xC;
                present += 1;

                if level < 2 {
                    let index = platform::read_i32(level_map) as usize;
                    let bar = WarningBatteryRow4::at(base + index * 4).unk_204() as usize;
                    LytPane::at(bar as usize).set_flags_bb(LytPane::at(bar as usize).flags_bb() & 0xFE | 1);
                } else {
                    let mut remaining = level;
                    let mut entry = level_map + level as usize * 4;
                    while remaining != 0 {
                        let index = platform::read_i32(entry) as usize;
                        remaining -= 1;
                        entry -= 4;
                        let bar = WarningBatteryRow4::at(base + index * 4).unk_204() as usize;
                        LytPane::at(bar as usize).set_flags_bb(LytPane::at(bar as usize).flags_bb() & 0xFE | 1);
                    }
                }
            }

            player_slot += 4;
            level_map += 20;
        }

        // The shared pane receives the position of the bar selected by the
        // number of present players; the two self-copies are preserved because
        // they are explicit reads and writes in the original.
        let shared = base_view.unk_200() as usize;
        let shared_view = WarningBatteryShared::at(shared);
        let pane_index =
            TableBatteryPresentPaneData::at(TABLE_BATTERY_PRESENT_PANE).unk_0(present as usize) as usize;
        let source =
            WarningBatteryRow4::at(base + pane_index * 4).unk_1e0() as usize;
            let source_fields = UirWarningBatterySource::at(source);
        shared_view.set_unk_2c(source_fields.unk_2c());
        shared_view.set_unk_30(shared_view.unk_30());
        shared_view.set_unk_34(shared_view.unk_34());

        let notify = vtable_method(base, 0x1A0, 0x18);
        platform::call2(notify, p32(base + 0x1A0), p32(DAT_80351F78));
    }
}

/// Forwards the receiver to the interface method selected by the object's embedded descriptor.
///
/// # Original
/// - Ghidra: `FUN_80016a20` at `0x80016A20` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80016a20_FUN_80016a20.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Confidence
/// medium - the call and the duplicated second operand are literal, but the
/// callee has no recovered control flow.
pub unsafe fn s_f_state_id_execute_state_80016a20(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards the receiver to the interface method selected by the object's embedded descriptor.
///
/// # Original
/// - Ghidra: `FUN_80016a50` at `0x80016A50` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80016a50_FUN_80016a50.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Confidence
/// medium - same shape as [`s_f_state_id_execute_state_80016a20`]; the callee is unresolved.
pub unsafe fn s_f_state_id_initialize_state_80016a50(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0xc);
}
