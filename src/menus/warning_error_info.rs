//! `dWarningErrorInfo_c`: 24 functions.
//!
//! Moved from `src/game/actor.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::actor::*;
    use crate::game::layouts::{DWarningErrorInfo};
    use crate::game::layouts::{UirWarningErrorInfoRecord};


// ===========================================================================
// 8. Warning-scene teardown helpers (0x80017060..0x80018EA0)
//
// These are the emitted destructor/release helpers of the error, nunchuk and
// classic-controller warning scenes. Each takes `(this, release)` and frees
// `this` only when `release > 0`; the bigger ones first release a sub-object
// or clear a pane group. The second argument of `0x8015F9F0` is always zero,
// so that call only performs its non-null guard in this image.
// ===========================================================================

/// Releases a warning-scene object when the signed release flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80017060` at `0x80017060` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017060_FUN_80017060.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls the allocator's free (`0x802B9280`) when `this != 0 && release > 0`.
///
/// # Safety
/// `this` must be a live allocation when it is non-null.
///
/// # Confidence
/// high - the guards and the free call match the instruction stream.
pub unsafe fn s_f_state_fct_dt_80017060(this: usize, release: i32) -> usize {
    // observed 0x80017060: `cmpwi r3,0; beq`; then `cmpwi r4,0; ble`.
    if this != 0 && release > 0 {
        // observed: r3 still holds `this` at the call.
        let _ = call1(FN_802B9280, this as u32);
    }
    this
}

/// Releases the error-window object: guarded `+0x1B8` sub-object, pane-group
/// cleanup at `+0x08`, then the optional free.
///
/// # Original
/// - Ghidra: `FUN_80017170` at `0x80017170` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017170_FUN_80017170.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x1B8, 0)`, `0x800C89A0(this + 8, -1)`, and
/// frees `this` when `release > 0`.
///
/// # Safety
/// `this` must be valid through `+0x1BC` when non-null.
///
/// # Confidence
/// high for the flow; medium for the exact meaning of the pane-group block.
pub unsafe fn warning_error_info_dt(this: usize, release: i32) -> usize {
    let warning = DWarningErrorInfo::at(this);
    if this != 0 {
        // observed 0x80017194: `addic. r0, r3, 0x1A0` (guard on this + 0x1A0).
        let guard = warning.state_mgr_addr() as usize;
        if guard != 0 {
            let sub = this + DWarningErrorInfo::OFFSET_STATE_MGR + 0x18;
            if sub != 0 {
                let _ = call2(FN_8015F9F0, sub as u32, 0);
            }
        }
        // observed 0x800171B0: `addi r3, r30, 8; li r4, -1`.
        let _ = call2(FN_800C89A0, warning.layout().addr, 0xFFFF_FFFF);
        if release > 0 {
            let _ = call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Releases a nunchuk/classic warning object after its base release helper.
///
/// # Original
/// - Ghidra: `FUN_80018BB0` at `0x80018BB0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80018bb0_FUN_80018bb0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` for every non-null object, then frees `this`
/// when `release > 0`.
///
/// # Safety
/// `this` must be a live allocation when non-null.
///
/// # Confidence
/// high.
pub unsafe fn s_f_state_id_dt_80018bb0(this: usize, release: i32) -> usize {
    if this != 0 {
        // observed 0x80018BD4: `li r4,0; bl 0x8015F800`.
        let _ = call2(FN_8015F800, this as u32, 0);
        if release > 0 {
            let _ = call1(FN_802B9280, this as u32);
        }
    }
    this
}

// ===========================================================================
// 9. Warning-scene state steps (0x80017BB0..0x80017FD0)
// ===========================================================================

/// Chooses the error-window state from the active player's buttons and
/// signals a transition through the scene vtable.
///
/// When the "force" byte `+0x22F` is zero, the body reads the active player's
/// controller record and maps bit 3 of its `+0x1C` word to state `1` and bit 2
/// to state `0`. A changed state is recorded at `+0x224` (with the old value
/// at `+0x228`), plays sound `0x78` and sends event `0x803520F8`.
///
/// The path taken when the force byte is set (or the state did not change)
/// asks the global allocation interface for `0x900` bytes; on success it
/// records the previous state, sends event `0x80352178`, and enables vibration
/// for state `3` when the global lock is clear.
///
/// # Original
/// - Ghidra: `FUN_80017BB0` at `0x80017BB0` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017bb0_FUN_80017bb0.c`
///
/// # Arguments
/// * `this` - error-window object; state at `+0x224`, previous at `+0x228`,
///   flags at `+0x22F`, event target at `+0x1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x224`/`+0x228`; calls `0x80195380`, vtable slot `+0x18`, the
/// allocator slot `+0x20`, `0x80107F10` and `0x80108160`.
///
/// # Safety
/// `this` must be valid through `+0x22F`; the controller table, allocator
/// pointer and sound handle globals must be initialised.
///
/// # Confidence
/// medium - the field roles are inferred from the state transitions; the
/// three-load pointer chain at `0x80017BE4..0x80017BEC` follows the
/// instruction stream (Ghidra prints one indirection fewer).
pub unsafe fn warning_error_info_execute_state_button_select(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    let current = warning.unk_224() as i32;

    // observed 0x80017BC4..0x80017BD8: `lbz +0x22F; beq` into the check block.
    if warning.unk_22f() == 0 {
        let mut next = current;
        let table = platform::read_u32(SDA_CONTROLLER_TABLE) as usize;
        let index = platform::read_i32(SDA_ACTIVE_PLAYER) as usize;
        // observed 0x80017BE4..0x80017BEC: `add r4,r5,index*4`, then
        // `lwz r4,4(r4)` (controller record pointer), then `lwz +0x1C`.
        let record = platform::read_u32(table + index * 4 + 4) as usize;
        let record_fields = UirWarningErrorInfoRecord::at(record);
        let flags = record_fields.unk_1c();
        if flags & 8 != 0 {
            next = 1;
        }
        if flags & 4 != 0 {
            next = 0;
        }

        if next != current {
            warning.set_unk_228((current) as u32);
            warning.set_unk_224((next) as u32);
            let _ = call3(
                FN_80195380,
                platform::read_u32(SDA_WARNING_SOUND_HANDLE),
                0x78,
                1,
            );
            let vtable = platform::read_u32(warning.state_mgr_addr() as usize) as usize;
            let notify = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
            let _ = call2(notify, warning.state_mgr_addr(), EVENT_803520F8);
            return;
        }
    }

    // observed 0x80017C58: allocator interface slot +0x20, size 0x900.
    let allocator = platform::read_u32(SDA_WARNING_ALLOCATOR) as usize;
    let allocator_vtable = platform::read_u32(allocator) as usize;
    let allocate = platform::read_u32(allocator_vtable + 0x20) as usize;
    if call2(allocate, allocator as u32, 0x900) != 0 {
        warning.set_unk_228(((warning.unk_224() as i32)) as u32);
        let vtable = platform::read_u32(warning.state_mgr_addr() as usize) as usize;
        let notify = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
        let _ = call2(notify, warning.state_mgr_addr(), EVENT_80352178);

        // observed 0x80017C9C..0x80017CB0: u16 lock == 0 and state == 3.
        if platform::read_u16(SDA_VIBRATION_LOCK) == 0
            && (warning.unk_220() as i32) == 3
        {
            let handler = call0_r(FN_80107F10);
            let _ = call2(FN_80108160, handler, 1);
        }
    }
}

/// Selects the error-window animation from the previous state and restarts
/// the pane group.
///
/// # Original
/// - Ghidra: `FUN_80017D00` at `0x80017D00` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017d00_FUN_80017d00.c`
///
/// # Arguments
/// * `this` - error-window object; previous state at `+0x228`, force byte at
///   `+0x22F`, pane group at `+0x08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8010C780(global 0x8042A2C8, 0)` and plays animation
/// `previous + 7` or `9` through `0x800C9490`.
///
/// # Safety
/// `this + 0x08` must be an initialised pane group.
///
/// # Confidence
/// high for the flow; medium for the animation indices' meaning.
pub unsafe fn warning_error_info_finalize_state_button_select(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    // observed 0x80017D18: `lwz r3, -0x53B8(r13); li r4, 0`.
    let _ = call2(
        FN_8010C780,
        platform::read_u32(SDA_HUD_OWNER),
        0,
    );

    // observed 0x80017D20..0x80017D48: byte +0x22F selects 9 or previous + 7.
    let animation = if warning.unk_22f() == 0 {
        (warning.unk_228() as i32) + 7
    } else {
        9
    };
    let _ = call2(FN_800C9490, warning.layout().addr, animation as u32);
}

/// Asks the pane-group owner for `0x900` bytes and sends the "finished" event
/// when the request succeeds.
///
/// # Original
/// - Ghidra: `FUN_80017EE0` at `0x80017EE0` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017ee0_FUN_80017ee0.c`
///
/// # Arguments
/// * `this` - error-window object; owner index at `+0x218`, event target at
///   `+0x1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0x20` of the owner selected from the global table
/// `0x80377C88`; on success calls vtable slot `+0x18` with event
/// `0x803521F8`.
///
/// # Safety
/// The global table and the selected owner must be valid.
///
/// # Confidence
/// medium - the owner table's element type is inferred from the `lwzx`.
pub unsafe fn warning_error_info_execute_state_disp_end_wait(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    let index = (warning.unk_218() as i32) as usize;
    let owner = platform::read_u32(SDA_PANE_GROUP_TABLE + index * 4) as usize;
    let vtable = platform::read_u32(owner) as usize;
    let allocate = platform::read_u32(vtable + 0x20) as usize;
    let allocated = call2(allocate, owner as u32, 0x900);
    if allocated != 0 {
        let state_vtable = platform::read_u32(warning.state_mgr_addr() as usize) as usize;
        let notify = platform::read_u32(state_vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
        let _ = call2(notify, warning.state_mgr_addr(), EVENT_803521F8);
    }
}

/// Starts the error-window close animation and arms a 30-frame timer.
///
/// # Original
/// - Ghidra: `FUN_80017F70` at `0x80017F70` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017f70_FUN_80017f70.c`
///
/// # Arguments
/// * `this` - error-window object; pane group at `+0x08`, timer at `+0x21C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays sound `0x81`, starts animation `0x11`, stops slot `0x12`, and stores
/// `0x1E` at `+0x21C`.
///
/// # Safety
/// The pane group and the global sound handle must be valid.
///
/// # Confidence
/// high.
pub unsafe fn warning_error_info_initialize_state_hit_anime_end_wait(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    let _ = call3(
        FN_80195380,
        platform::read_u32(SDA_WARNING_SOUND_HANDLE),
        0x81,
        1,
    );
    let _ = call2(FN_800C9490, warning.layout().addr, 0x11);
    let _ = call3(FN_800C92F0, warning.layout().addr, 0x12, 0);
    warning.set_unk_21c((0x1E) as u32);
}

/// Counts down the close timer and sends the "closed" event when it reaches
/// zero and the pane animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80017FD0` at `0x80017FD0` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017fd0_FUN_80017fd0.c`
///
/// # Arguments
/// * `this` - error-window object; timer at `+0x21C`, pane group at `+0x08`,
///   event target at `+0x1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the decremented timer or calls vtable slot `+0x18` with event
/// `0x80352238`.
///
/// # Safety
/// The pane group and event target must be valid.
///
/// # Confidence
/// high.
pub unsafe fn warning_error_info_execute_state_hit_anime_end_wait(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    if call2(FN_800C9610, warning.layout().addr, 0xFFFF_FFFF) != 0 {
        return;
    }
    let timer = warning.unk_21c() as i32;
    if timer == 0 {
        let vtable = platform::read_u32(warning.state_mgr_addr() as usize) as usize;
        let notify = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
        let _ = call2(notify, warning.state_mgr_addr(), EVENT_80352238);
    } else {
        warning.set_unk_21c((timer - 1) as u32);
    }
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::game::layouts::{WarningErrorInfoRow4};
    use crate::game::layouts::{UiStateMgr};
    use crate::ui::hud::*;
    use crate::game::layouts::{DWarningErrorInfo, LytPane};


// ===========================================================================
// Cluster 3: errorInfo warning scene (layout at +0x08)
// ===========================================================================

/// Constructs the `errorInfo` error-window scene: installs the scene and four
/// member vtables, constructs the layout at `+0x08` and the base sub-object at
/// `+0x1B8`, clears the build flag, and installs the final member vtable.
///
/// # Original
/// - Ghidra: `FUN_80016f70` at `0x80016F70` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80016f70_FUN_80016f70.c`
///
/// # Arguments
/// - `this`: storage for the scene; must be at least `0x22F` bytes.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtables, constructs the layout and the base sub-object, clears
/// `+0x22C`.
///
/// # Safety
/// `this` must be writable target memory of sufficient size.
///
/// # Confidence
/// medium - all writes/addresses are observed; the vtable identities are
/// unknown.
///
/// Ghidra: 80016f70 80016f70_FUN_80016f70.c
pub unsafe fn warning_error_info_ct(this: usize) -> usize {
    let warning = DWarningErrorInfo::at(this);
    // +0x00: scene vtable.
    platform::write_u32(this, VT_ERROR_SCENE);

    // +0x08: embedded layout.
    platform::call1(FN_800C8950, p32(this + 8));

    // +0x1A0..+0x1AC: four member sub-object vtables.
    platform::write_u32(warning.state_mgr_addr() as usize, VT_ERROR_MEMBER_A0);
    UiStateMgr::at(this + DWarningErrorInfo::OFFSET_STATE_MGR).set_unk_4( VT_SHARED_MEMBER_1A4);
    UiStateMgr::at(this + DWarningErrorInfo::OFFSET_STATE_MGR).set_unk_8( VT_ERROR_MEMBER_A8);
    UiStateMgr::at(this + DWarningErrorInfo::OFFSET_STATE_MGR).set_unk_c( VT_ERROR_MEMBER_AC);

    // +0x1B0/+0x1B4: back-pointer and zero word.
    UiStateMgr::at(this + DWarningErrorInfo::OFFSET_STATE_MGR).set_unk_10( p32(this));
    UiStateMgr::at(this + DWarningErrorInfo::OFFSET_STATE_MGR).set_unk_14( 0);

    // +0x1B8: base sub-object (4 arguments as observed at the call site).
    call4(
        FN_8015FC90,
        p32(this + DWarningErrorInfo::OFFSET_STATE_MGR + 0x18),
        p32(this + DWarningErrorInfo::OFFSET_STATE_MGR + 0x4),
        p32(this + DWarningErrorInfo::OFFSET_STATE_MGR + 0x8),
        p32(DAT_80352038),
    );

    // +0x22C: build flag.
    warning.set_unk_22c(0);

    // +0x1A0: vtable after base construction.
    platform::write_u32(warning.state_mgr_addr() as usize, VT_ERROR_MEMBER_A);

    this
}

/// Builds the `errorInfo` error window on first use: loads
/// `errorInfo/errorInfo.arc`, binds the 10 window/button animations, 20 pane
/// names and 20 button animation indices, then sets the initial state.
///
/// The two `r13`-relative name tables resolve to `0x80427778` (one text pane,
/// `"T_player_01"`) and `0x80427780` (two button panes,
/// `"N_playerButton"`, `"N_yesnoButton_00"`); the `r2`-relative integer table
/// at `0x8042B1D0` holds the single frame value `5`.
///
/// # Original
/// - Ghidra: `FUN_800171f0` at `0x800171F0` (332 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800171f0_FUN_800171f0.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene object from [`warning_error_info_ct`].
///
/// # Returns
/// `1` when built (or already built), `0` when the archive load fails.
///
/// # Side effects
/// Loads an archive/layout, allocates panes and animations, writes
/// `+0x1DC..+0x22E`.
///
/// # Safety
/// `this` must be a live scene; the vtable at `+0x10` and all resolved pane
/// pointers must be valid.
///
/// # Confidence
/// high - all tables, counts, and the two SDA tables were verified in the ELF.
///
/// Ghidra: 800171f0 800171f0_FUN_800171f0.c
pub unsafe fn warning_error_info_create_layout(this: usize) -> u32 {
    let warning = DWarningErrorInfo::at(this);
    // +0x22C: build flag. Already built -> success.
    if warning.unk_22c() != 0 {
        return 1;
    }

    // Load "errorInfo/errorInfo.arc"; 0 means the load failed.
    let loaded = platform::call3(FN_800C8CB0, p32(this + 8), p32(S_ERROR_INFO_ARC), 0);
    if loaded == 0 {
        return 0;
    }

    // Virtual layout+0x14: load "errorInfo_14.brlyt".
    let load = vtable_method(this, 0x10, 0x14);
    platform::call3(load, p32(this + 8), p32(S_ERROR_INFO_BRLYT), 0);

    // Bind the 10 window/button animations.
    platform::call3(FN_800C8FB0, p32(this + 8), p32(TABLE_ERROR_ANIMS), 10);

    // Bind 20 pane names to button animation indices, frame 0x14.
    call4(
        FN_800C90F0,
        p32(this + 8),
        p32(TABLE_ERROR_PANES),
        p32(TABLE_ERROR_PANE_INDEX),
        0x14,
    );

    // +0x1DC: layout animation handle.
    let anim = platform::call1(FN_80007220, p32(this + 8));
    warning.set_unk_1dc(anim);

    // +0x1E0..+0x203: 9 text panes (T_infoS_00 .. T_center_01).
    call4(
        FN_800C8EB0,
        p32(this + 8),
        p32(TABLE_ERROR_TEXTS),
        p32(this + 0x1E0),
        9,
    );

    // Bind "T_player_01" to frame 5 (one entry).
    call5(
        FN_800C8F20,
        p32(this + 8),
        p32(TABLE_SDA_T_PLAYER_01),
        p32(TABLE_SDA2_FRAME_5),
        0xC9,
        1,
    );

    // +0x220: selected button index (0 = yes).
    warning.set_unk_220(0);

    // +0x204..+0x20B: two button panes.
    call4(
        FN_800C8D60,
        p32(this + 8),
        p32(TABLE_SDA_PLAYER_BUTTONS),
        p32(this + 0x204),
        2,
    );

    // +0x20C..+0x217: three button-base panes.
    call4(
        FN_800C8E40,
        p32(this + 8),
        p32(TABLE_ERROR_BUTTON_BASES),
        p32(this + 0x20C),
        3,
    );

    // Hide the animation handle and publish the scene state.
    let anim_ptr = warning.unk_1dc() as usize;
    LytPane::at(anim_ptr as usize).set_flags_bb(LytPane::at(anim_ptr as usize).flags_bb() & 0xFE);

    // +0x14: page/mode id (0x97 = 151). +0x22C..+0x22E: build/state flags.
    platform::write_u8(this + DWarningErrorInfo::OFFSET_LAYOUT + 0xC, 0x97);
    warning.set_unk_22c(1);
    warning.set_unk_22d(0);
    warning.set_unk_22e(0);

    1
}

/// Advances the `errorInfo` window one step: opens it when `+0x22E` is clear,
/// otherwise snaps the four button animations to their end frames, updates the
/// per-player data for the current player, and notifies the member sub-object.
///
/// # Original
/// - Ghidra: `FUN_80017340` at `0x80017340` (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017340_FUN_80017340.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x8010C780` for the global player-data pointer at `0x8042A2C8`,
/// starts animations `1..3` with seek, clears `+0x22D/+0x22E`, and calls two
/// virtual methods.
///
/// # Safety
/// `this` must be a live scene; the globals at `0x8042A2C8` and the vtables
/// must be valid.
///
/// # Confidence
/// medium - the call sequence is exact; the first virtual call shows no formal
/// arguments in Ghidra, so passing `this + 0x1A0` is inferred from its
/// neighbours.
///
/// Ghidra: 80017340 80017340_FUN_80017340.c
pub unsafe fn warning_error_info_execute(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    if warning.unk_22e() == 0 {
        // inferred: same member sub-object as the other calls; Ghidra lost the
        // argument list for this virtual call.
        let open = vtable_method(this, 0x1A0, 0x10);
        platform::call1(open, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR));
    } else {
        platform::call1(FN_800C9500, p32(this + 8));
        warning.set_unk_22e(0);

        // Global player-data pointer; only present once the game has a player.
        let player = platform::read_u32(G_SDA_53B8) as usize;
        if player != 0 {
            platform::call2(FN_8010C780, p32(player), 0);
        }

        // Snap animations 1..3 to their end frames (third arg = seek).
        platform::call3(FN_800C92F0, p32(this + 8), 1, 1);
        platform::call3(FN_800C92F0, p32(this + 8), 2, 1);
        platform::call3(FN_800C92F0, p32(this + 8), 3, 1);

        warning.set_unk_22d(0);

        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR), p32(DAT_80352038));
    }

    platform::call1(FN_800C9560, p32(this + 8));

    let close = vtable_method(this, 0x10, 0x10);
    platform::call1(close, p32(this + 8));
}

/// Notifies the `errorInfo` member sub-object once the current layout
/// animation has finished.
///
/// `0x800C9610(layout, -1) == 0` means "not finished"; only then does the
/// virtual `+0x18` call with `0x803520B8` run.
///
/// # Original
/// - Ghidra: `FUN_800175c0` at `0x800175C0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800175c0_FUN_800175c0.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual `+0x18` on `this + 0x1A0`.
///
/// # Safety
/// `this` must be a live scene with a valid vtable at `+0x1A0`.
///
/// # Confidence
/// high - exact control flow and offsets.
///
/// Ghidra: 800175c0 800175c0_FUN_800175c0.c
pub unsafe fn warning_error_info_execute_state_open_anime_end_wait(this: usize) {
    let finished = platform::call2(FN_800C9610, p32(this + 8), 0xFFFF_FFFF);
    if finished == 0 {
        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR), p32(DAT_803520B8));
    }
}

/// Closes the error window if it is currently open.
///
/// The byte at `+0x22D` is the open flag; when set, the window animation at
/// `+8` is stopped through thunk `0x80163850`.
///
/// # Original
/// - Ghidra: `FUN_80017440` at `0x80017440` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017440_FUN_80017440.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the close thunk when `+0x22D` is non-zero.
///
/// # Safety
/// `this` must be readable through `+0x22D`.
///
/// # Confidence
/// high - a single guarded thunk call.
pub unsafe fn warning_error_info_draw(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    if warning.unk_22d() == 0 {
        return;
    }
    platform::call1(THUNK_80163850, p32(this + 8));
}

/// Plays the error-window open animation for the selected button.
///
/// A 40-byte argument block is built with `0x800CDDB0`, then two keyframed
/// animations are started on the panes at `+0x1E0`/`+0x1E4`. The selected
/// button at `+0x220` indexes the two tables `0x802EDF48` and `0x802EDF64`.
/// The layout at `+8` is advanced, its animation is reset to frame `0x10`,
/// the pane at `+0x208` is hidden, and the open/advance byte `+0x22E` is
/// cleared.
///
/// # Original
/// - Ghidra: `FUN_800174c0` at `0x800174C0` (256 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800174c0_FUN_800174c0.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts two animations, advances the layout to frame `0x10`, hides one
/// pane, and clears `+0x22E`.
///
/// # Safety
/// `this` must hold valid layout, animation and pane pointers.
///
/// # Confidence
/// medium - the call order and offsets are exact; the two tables' contents
/// are data and are not interpreted.
pub unsafe fn warning_error_info_initialize_state_open_anime_end_wait(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 40]);
    let time = call0_r(FN_800CDC60);
    platform::call5(FN_800CDDB0, 1, scratch.as_mut_ptr() as u32, 0x10, 1, 0);

    let anim = warning.unk_1e0();
    let index = (warning.unk_220() as i32) as usize * 4;
    platform::call6(
        FN_800C9A60,
        anim,
        time,
        platform::read_u32(DAT_802EDF48 + index),
        platform::read_u32(DAT_802EDF64 + index),
        1,
        scratch.as_ptr() as u32,
    );

    let anim2 = warning.unk_1e4();
    let index2 = (warning.unk_220() as i32) as usize * 4;
    platform::call6(
        FN_800C9A60,
        anim2,
        time,
        platform::read_u32(DAT_802EDF48 + index2),
        platform::read_u32(DAT_802EDF64 + index2),
        1,
        scratch.as_ptr() as u32,
    );

    platform::call1(FN_800C9500, p32(this + 8));
    platform::call3(FN_800C93D0, p32(this + 8), 0x10, 0);
    platform::call3(FN_800C92F0, p32(this + 8), 0, 0);

    let pane = warning.unk_208() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    warning.set_unk_22e(0);
}

/// Chooses and plays the error-window animation for the current button state.
///
/// The function first waits for the layout animation to finish
/// (`0x800C9610(layout, -1) == 0`). When the yes/no button pane at `+0x208` is
/// hidden and `+0x22F` is clear, it selects one of two notifications depending
/// on whether the player-button pane at `+0x204` is visible; otherwise it uses
/// the window notification.
///
/// # Original
/// - Ghidra: `FUN_80017910` at `0x80017910` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017910_FUN_80017910.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call virtual slot `+0x18` of the member object at `+0x1A0` with one of
/// three data objects.
///
/// # Safety
/// `this` and the pane pointers at `+0x204`/`+0x208` must be live.
///
/// # Confidence
/// high - the visibility tests and all three notification arguments are
/// literal.
pub unsafe fn warning_error_info_execute_state_button_on_stage_anime_end_wait(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    let finished = platform::call2(FN_800C9610, p32(this + 8), 0xFFFF_FFFF);
    if finished != 0 {
        return;
    }

    let yes_pane = warning.unk_208() as usize;
    if LytPane::at(yes_pane as usize).flags_bb() & 1 == 0 && warning.unk_22f() == 0 {
        let player_pane = warning.unk_204() as usize;
        let argument = if LytPane::at(player_pane as usize).flags_bb() & 1 != 0 {
            DAT_803521B8
        } else {
            DAT_803522B8
        };
        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR), p32(argument));
        return;
    }

    let notify = vtable_method(this, 0x1A0, 0x18);
    platform::call2(notify, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR), p32(DAT_803520F8));
}

/// Starts the error-window button/player animations.
///
/// The layout at `+8` is advanced with `0x800C9500`. In normal mode the
/// previous selection at `+0x228` (when non-negative) starts animation
/// `+0xD + index`, then the current mode at `+0x224` starts animation
/// `+4 + index`; in the alternate mode (`+0x22F` set) animation `6` starts.
///
/// # Original
/// - Ghidra: `FUN_80017a10` at `0x80017A10` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017a10_FUN_80017a10.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the layout and starts one or two animations without seek.
///
/// # Safety
/// `this + 8` must be a live layout; the animation indices must exist.
///
/// # Confidence
/// high - both branches and every index computation are literal.
pub unsafe fn warning_error_info_initialize_state_button_change(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    platform::call1(FN_800C9500, p32(this + 8));

    if warning.unk_22f() == 0 {
        let previous = warning.unk_228() as i32;
        if previous >= 0 {
            platform::call3(FN_800C92F0, p32(this + 8), previous as u32 + 0xD, 0);
        }
        let current = warning.unk_224() as i32;
        platform::call3(FN_800C92F0, p32(this + 8), current as u32 + 4, 0);
    } else {
        platform::call3(FN_800C92F0, p32(this + 8), 6, 0);
    }
}

/// Notifies the error-window member when the button animation has finished.
///
/// In normal mode the completion test uses animation `+4 + mode`; in the
/// alternate mode (`+0x22F` set) it tests all animations with `-1`. On
/// completion virtual slot `+0x18` receives the data object `0x80352138`.
///
/// # Original
/// - Ghidra: `FUN_80017a90` at `0x80017A90` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017a90_FUN_80017a90.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May notify the member object at `+0x1A0`.
///
/// # Safety
/// `this + 8` must be a live layout and `+0x1A0` a valid member object.
///
/// # Confidence
/// high - the two completion queries and the notification are literal.
pub unsafe fn warning_error_info_execute_state_button_change(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    let finished = if warning.unk_22f() == 0 {
        let mode = warning.unk_224() as i32;
        platform::call2(FN_800C9610, p32(this + 8), mode as u32 + 4)
    } else {
        platform::call2(FN_800C9610, p32(this + 8), 0xFFFF_FFFF)
    };

    if finished == 0 {
        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR), p32(DAT_80352138));
    }
}

/// Shows the answer button selected by the error window.
///
/// In normal mode the button pane at `+0x20C + mode*4` is started through
/// `0x800B44D0` and animation `+7 + mode` is selected; in the alternate mode
/// (`+0x22F` set) the pane at `+0x214` and animation `9` are used.
///
/// # Original
/// - Ghidra: `FUN_80017b20` at `0x80017B20` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017b20_FUN_80017b20.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts one button widget and one layout animation.
///
/// # Safety
/// The selected pane slot must hold a live object.
///
/// # Confidence
/// high - the two branches and both index computations are literal.
pub unsafe fn warning_error_info_initialize_state_button_select(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    if warning.unk_22f() == 0 {
        let mode = (warning.unk_224() as i32) as usize;
        let pane = WarningErrorInfoRow4::at(this + mode * 4).unk_20c() as usize;
        platform::call3(FN_800B44D0, p32(pane), 0, 1);
        platform::call3(FN_800C92F0, p32(this + 8), mode as u32 + 7, 0);
    } else {
        let pane = warning.unk_214() as usize;
        platform::call3(FN_800B44D0, p32(pane), 0, 1);
        platform::call3(FN_800C92F0, p32(this + 8), 9, 0);
    }
}

/// Confirms the selected error-window answer.
///
/// Plays sound `0x79`, starts the confirm animation for the current mode
/// (`+0x22F == 0` uses `+0xA + mode`, otherwise `0xC`), and arms the
/// thirty-tick timer at `+0x21C` when the mode is zero.
///
/// # Original
/// - Ghidra: `FUN_80017d60` at `0x80017D60` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017d60_FUN_80017d60.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays a sound through the SDA audio handle at `r13 - 0x51F8`, starts one
/// animation, and may write `+0x21C = 0x1E`.
///
/// # Safety
/// `this + 8` must be a live layout; the SDA audio handle must be valid when
/// the sound call runs.
///
/// # Confidence
/// medium - all stores and indices are literal; the global at `r13 - 0x51F8`
/// is unnamed in the export.
pub unsafe fn warning_error_info_initialize_state_button_hit_anime_end_wait(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    platform::call3(
        FN_80195380,
        platform::read_u32(SDA_BASE - 0x51F8),
        0x79,
        1,
    );

    if warning.unk_22f() == 0 {
        let mode = warning.unk_224() as i32;
        platform::call3(FN_800C92F0, p32(this + 8), mode as u32 + 10, 0);
    } else {
        platform::call3(FN_800C92F0, p32(this + 8), 0xC, 0);
    }

    if (warning.unk_224() as i32) == 0 {
        warning.set_unk_21c((0x1E) as u32);
    }
}

/// Advances the error window after its animation ends.
///
/// When the layout reports completion, mode `0` either starts the empty-answer
/// animation (timer at `+0x21C` is zero) or decrements that timer; selected
/// answer `3` starts the `"yes"` follow-up animation; every other selection
/// finalises the player data and starts the generic follow-up.
///
/// # Original
/// - Ghidra: `FUN_80017de0` at `0x80017DE0` (212 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017de0_FUN_80017de0.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May decrement `+0x21C`, call the player-data helpers `0x80107F10`/
/// `0x801083C0`, and notify the member object at `+0x1A0`.
///
/// # Safety
/// `this` and its layout/member pointers must be live.
///
/// # Confidence
/// high - every branch condition and notification argument is literal.
pub unsafe fn warning_error_info_execute_state_button_hit_anime_end_wait(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    let finished = platform::call2(FN_800C9610, p32(this + 8), 0xFFFF_FFFF);
    if finished != 0 {
        return;
    }

    if (warning.unk_224() as i32) == 0 {
        if (warning.unk_21c() as i32) == 0 {
            let notify = vtable_method(this, 0x1A0, 0x18);
            platform::call2(notify, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR), p32(DAT_80352238));
        } else {
            let timer = (warning.unk_21c() as i32) - 1;
            warning.set_unk_21c((timer) as u32);
        }
    } else if (warning.unk_220() as i32) == 3 {
        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR), p32(DAT_80352278));
    } else {
        // observed: the instance 0x80107F10 returns is still in r3 for the setter.
        let hbm = crate::platform::guest_fn!(FN_80107F10, fn() -> u32)();
        platform::call1(FN_801083C0, hbm);
        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR), p32(DAT_803522B8));
    }
}

/// Closes the error window after its close animation finishes.
///
/// When `0x800C9610(layout, -1)` reports completion, the open flag `+0x22D`
/// is cleared, the animation handle at `+0x1DC` is hidden, and the member
/// object at `+0x1A0` receives the data object `0x80352038`.
///
/// # Original
/// - Ghidra: `FUN_80018060` at `0x80018060` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80018060_FUN_80018060.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x22D`, clears visibility bit 0 at `+0xBB` of the animation
/// handle, and calls virtual slot `+0x18`.
///
/// # Safety
/// `this + 8` must be a live layout and `+0x1DC` a live pane object.
///
/// # Confidence
/// high - one completion query, two stores and one virtual call.
pub unsafe fn warning_error_info_execute_state_exit_anime_end_wait(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    let finished = platform::call2(FN_800C9610, p32(this + 8), 0xFFFF_FFFF);
    if finished == 0 {
        warning.set_unk_22d(0);
        let pane = warning.unk_1dc() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        let notify = vtable_method(this, 0x1A0, 0x18);
        platform::call2(notify, p32(this + DWarningErrorInfo::OFFSET_STATE_MGR), p32(DAT_80352038));
    }
}

/// Binds the error-window answer panes and their animations.
///
/// For the selected answer (`+0x220`), the function copies five visibility
/// bytes into the answer panes `+0x204..+0x214`, then either starts the
/// per-answer animation pairs or the alternate `+0x1E8` animation, and finally
/// starts the window animation selected by the two player-button panes.
///
/// # Original
/// - Ghidra: `FUN_80017630` at `0x80017630` (736 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80017630_FUN_80017630.c`
///
/// # Arguments
/// - `this`: `errorInfo` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes pane visibility bytes, up to six animation records, the alternate
/// flag `+0x22F` and starts one or two layout animations.
///
/// # Safety
/// `this + 8` must be a live layout and every pane pointer at `+0x204..+0x214`
/// must be valid.
///
/// # Confidence
/// high - the table strides, the five visibility writes and both animation
/// branches are literal. The table contents are observed data.
pub unsafe fn warning_error_info_initialize_state_button_on_stage_anime_end_wait(this: usize) {
    let warning = DWarningErrorInfo::at(this);
    // Integer-only instructions between the calls leave the callee's f1 live.
    #[cfg(feature = "guest-memory")]
    let manager = platform::call_registers(FN_800CDC60, &[this as u32], &[])
        .expect("message manager lookup failed");
    #[cfg(feature = "guest-memory")]
    let time = manager.r3;
    #[cfg(not(feature = "guest-memory"))]
    let time = call0_r(FN_800CDC60);
    #[cfg(feature = "guest-memory")]
    let mut f1 = manager.f1;
    let mut animate = |pane: u32, bank: u32, message: u32| {
        #[cfg(feature = "guest-memory")]
        {
            f1 = platform::call_registers(FN_800C9A60, &[pane, time, bank, message, 0], &[f1])
                .expect("message animation failed")
                .f1;
        }
        #[cfg(not(feature = "guest-memory"))]
        call5(FN_800C9A60, pane, time, bank, message, 0);
    };
    let visible_at = |index: u32| {
        platform::read_u8(
            (TABLE_ERROR_ANSWER_VISIBLE as u32)
                .wrapping_add(warning.unk_220().wrapping_mul(5))
                .wrapping_add(index) as usize,
        )
    };
    let animation = |offset: u32| {
        platform::read_u32(
            (TABLE_ERROR_ANSWER_ANIMS as u32)
                .wrapping_add(warning.unk_220().wrapping_mul(12))
                .wrapping_add(offset) as usize,
        )
    };

    for index in 0..5usize {
        let pane = WarningErrorInfoRow4::at(this + index * 4).unk_204() as usize;
        let visible = visible_at(index as u32);
        LytPane::at(pane as usize)
            .set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | visible);
    }

    if visible_at(0) == 0 {
        let first = animation(0);
        if first != 0 {
            animate(warning.unk_1ec(), 90000, first);
            animate(warning.unk_1f0(), 90000, animation(0));
            animate(warning.unk_1f4(), 90000, animation(4));
            animate(warning.unk_1f8(), 90000, animation(4));
        }
        let third = animation(8);
        if third != 0 {
            animate(warning.unk_1fc(), 90000, third);
            animate(warning.unk_200(), 90000, animation(8));
        }
        warning.set_unk_22f((third != 0) as u8);
    } else {
        animate(warning.unk_1e8(), 0xC9, warning.unk_218().wrapping_add(1));
        warning.set_unk_22f(0);
    }

    let player_pane = warning.unk_204() as usize;
    if LytPane::at(player_pane as usize).flags_bb() & 1 == 0 {
        let answer_pane = warning.unk_208() as usize;
        if LytPane::at(answer_pane as usize).flags_bb() & 1 == 0 {
            platform::call3(FN_800C92F0, p32(this + 8), 3, 0);
        } else {
            platform::call3(FN_800C92F0, p32(this + 8), 1, 0);
            platform::call3(FN_800C92F0, p32(this + 8), 2, 0);
        }
    } else {
        platform::call3(FN_800C92F0, p32(this + 8), 0x10, 0);
    }
}

// ===========================================================================
// Wave 28: nunchuk scene factory thunks and open/close marker bodies
// ===========================================================================

/// Forwards two operands to the unresolved dispatch stub `0x802DCBFC`.
///
/// The call passes the second operand twice and the first operand third:
/// `0x802DCBFC(b, b, a)`. This is the same shape as the two error-warning
/// thunks [`s_f_state_id_execute_state_80016a20`] / [`s_f_state_id_initialize_state_80016a50`]; the stub's jump table is not
/// recovered, so the callee's behaviour stays unknown.
///
/// # Original
/// - Ghidra: `FUN_800182d0` at `0x800182D0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800182d0_FUN_800182d0.c`
/// - observed: the four bodies `0x800182D0`, `0x80018300`, `0x80019500` and
///   `0x80019530` are byte-identical.
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - the call and the duplicated operand are literal, but the callee
/// has no recovered control flow.
pub unsafe fn s_f_state_id_execute_state_800182d0(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Twin of [`s_f_state_id_execute_state_800182d0`] immediately before the `dWarningErrorInfo_c`
/// state-table builder `0x80018330`.
///
/// # Original
/// - Ghidra: `FUN_80018300` at `0x80018300` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80018300_FUN_80018300.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_execute_state_800182d0`].
pub unsafe fn s_f_state_id_initialize_state_80018300(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0xc);
}
}

