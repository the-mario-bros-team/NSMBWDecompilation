//! `dSelectPlayer_c`: 21 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DSelectPlayer};
use crate::game::layouts::{FileSelectFrame};
use crate::game::layouts::{SelectPlayerRow4};


// ---------------------------------------------------------------------------
// `dSelectPlayer_c` stage/player select screen (0x8063F300..0x80640240)
// ---------------------------------------------------------------------------

/// Moves or confirms the highlighted player slot on the `dSelectPlayer_c`
/// screen.
///
/// Reads the current index at `+0x26C` and the frame-record flags at
/// `0x80429F50[0x8042A464] + 4 + 0x1C`. Bit 3 moves the highlight down
/// (`current > 1`), bit 2 moves it up (`current < 3`). A changed index is
/// stored and dispatches state `0x80827560` (`ButtonChangeAnimeEndWait`). An
/// unchanged index asks the view object for virtual slot `+0x20` with `0x900`
/// (confirm; state `0x80827620`), then polls `0x800B53A0(0)` for the cancel
/// button and dispatches state `0x80827660` (`ExitAnimeEndWait`).
///
/// # Original
/// `FUN_8063F300`, `0x8063F300`, 312 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063f300_FUN_8063f300.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `handler` - state-handler object; `+0x70` is the layout/interface object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x26C`, `+0x270`; queues sound id `0x7A`; dispatches through the
/// vtable at `handler + 0x70`.
///
/// # Safety
/// `handler`, the frame array at `0x80429F50`, the selected-index word at
/// `0x8042A464`, the view object at `0x8042A468` and the sound manager at
/// `0x8042A488` must be live.
///
/// # Confidence
/// medium - flow and all addresses are explicit; the input-bit and `0x900`
/// meanings follow the shared select-screen pattern.
pub unsafe fn select_player_execute_state_multi_start_member_select(handler: usize) {
    let select_player = DSelectPlayer::at(handler);
    let current = select_player.unk_26c() as i32;
    let frame_array = platform::read_u32(0x8042_9F50) as usize;
    let player_index = platform::read_u32(0x8042_A464) as usize;
    let record =
        SelectPlayerRow4::at(frame_array + player_index * 4).unk_4() as usize;
        let frame_view = FileSelectFrame::at(record);
    let flags = frame_view.unk_1c();

    let mut selected = current;
    if flags & 8 == 0 {
        if flags & 4 != 0 && current < 3 {
            selected = current + 1;
        }
    } else if current > 1 {
        selected = current - 1;
    }

    if selected == current {
        let view = platform::read_u32(0x8042_A468) as usize;
        if vmethod1(view, 0x20, 0x900) != 0 {
            select_player.set_unk_270(1);
            vmethod1(handler + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7620));
        }

        if abi_call1!(0x800B_53A0, 0) != 0 {
            select_player.set_unk_270(0xFFFF_FFFF);
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x7A,
                1
            );
            vmethod1(handler + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7660));
        }
    } else {
        select_player.set_unk_26c(selected as u32);
        vmethod1(handler + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7560));
    }
}

/// Starts the `dSelectPlayer_c` entry/selection animation.
///
/// Always starts animation `0x17` on the layout object at `+0xAC`. When the
/// mode word at `+0x270` equals 1 it also starts animation `0x18`; otherwise it
/// starts animation `0x19`.
///
/// # Original
/// `FUN_8063F550`, `0x8063F550`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063f550_FUN_8063f550.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `handler` - state-handler object with the layout at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0` once or twice with animation ids `0x17`, `0x18`, `0x19`.
///
/// # Safety
/// `handler` and the layout object at `+0xAC` must be live.
///
/// # Confidence
/// high - the three animation ids and the `+0x270` test are explicit.
pub unsafe fn select_player_initialize_state_exit_anime_end_wait(handler: usize) {
    let select_player = DSelectPlayer::at(handler);
    abi_call3!(0x800C_92F0, handler + DSelectPlayer::OFFSET_LAYOUT, 0x17, 0);
    if (select_player.unk_270() as i32) == 1 {
        abi_call3!(0x800C_92F0, handler + DSelectPlayer::OFFSET_LAYOUT, 0x18, 0);
    } else {
        abi_call3!(0x800C_92F0, handler + DSelectPlayer::OFFSET_LAYOUT, 0x19, 0);
    }
}

/// Waits for the `dSelectPlayer_c` animations to finish, then returns to the
/// `StartWait` state.
///
/// Probes animation ids `0x17`, `0x18` and `0x19` with `0x800C9610`. When all
/// three report idle it dispatches descriptor `0x808274A0`
/// (`StateID_StartWait`). The short-circuit order matches the C exactly: a live
/// animation stops the probe chain.
///
/// # Original
/// `FUN_8063F5C0`, `0x8063F5C0`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063f5c0_FUN_8063f5c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `handler` - state-handler object with the layout at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9610` up to three times and may dispatch through the vtable at
/// `handler + 0x70`.
///
/// # Safety
/// `handler` and the layout object at `+0xAC` must be live.
///
/// # Confidence
/// high - all three ids and the all-idle condition are explicit.
pub unsafe fn select_player_execute_state_exit_anime_end_wait(handler: usize) {
    if abi_call2!(0x800C_9610, handler + DSelectPlayer::OFFSET_LAYOUT, 0x17) == 0
        && abi_call2!(0x800C_9610, handler + DSelectPlayer::OFFSET_LAYOUT, 0x18) == 0
        && abi_call2!(0x800C_9610, handler + DSelectPlayer::OFFSET_LAYOUT, 0x19) == 0
    {
        vmethod1(handler + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_74A0));
    }
}

/// Constructs a `dPointResultMulti_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807E1198` at `+0x60`, and builds the interface group directly at
/// `+0x70..+0x84` with context `0x808274A0`; `+0x70` then receives the
/// derived interface vtable `0x807E11E8`. The NW4R layout is built at
/// `+0xAC` and `+0x268` is cleared.
///
/// # Original
/// `FUN_8063e7c0`, `0x8063E7C0`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063e7c0_FUN_8063e7c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`, `+0x70..+0x88`, `+0xAC` and `+0x268`.
///
/// # Safety
/// `actor` must point to at least 0x26C writable bytes and the
/// base/NW4R constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:`
/// from the adjacent `dPointResultMulti_c` table and vtable family.
pub unsafe fn select_player_construct(actor: usize) -> usize {
    let select_player = DSelectPlayer::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DSelectPlayer::OFFSET_VPTR, crate::platform::rel(0x807E_1198));
    platform::write_u32(select_player.state_mgr_addr() as usize, crate::platform::rel(0x807E_1218));
    UiStateMgr::at(actor + DSelectPlayer::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DSelectPlayer::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807E_1248));
    UiStateMgr::at(actor + DSelectPlayer::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807E_1260));
    UiStateMgr::at(actor + DSelectPlayer::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DSelectPlayer::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DSelectPlayer::OFFSET_STATE_MGR + 0x18,
        actor + DSelectPlayer::OFFSET_STATE_MGR + 0x4,
        actor + DSelectPlayer::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_74A0u32)
    );
    platform::write_u32(select_player.state_mgr_addr() as usize, crate::platform::rel(0x807E_11E8));
    abi_call1!(0x800C_8950, actor + DSelectPlayer::OFFSET_LAYOUT);
    select_player.set_unk_268(0);
    actor
}

/// Releases `this` through `0x802B9280` at a seventh registration site.
///
/// # Original
/// - Ghidra: `FUN_8063e870` at `0x8063E870` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063e870_FUN_8063e870.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - identical shape to [`free_object_when_flagged_806369d0`]; only the `bl` word differs.
pub unsafe fn free_object_when_flagged_8063e870(this: usize, free: i32) -> usize {
    // observed: 0x807E1268 holds this address.
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Releases `this` through `0x802B9280` at an eighth registration site.
///
/// # Original
/// - Ghidra: `FUN_8063e8b0` at `0x8063E8B0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063e8b0_FUN_8063e8b0.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - identical shape to [`free_object_when_flagged_806369d0`]; only the `bl` word differs.
pub unsafe fn free_object_when_flagged_8063e8b0(this: usize, free: i32) -> usize {
    // observed: 0x807E1250 holds this address, one slot above free_object_when_flagged_8063e870.
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Clears the `+0x18` sub-object, then releases `this`.
///
/// # Original
/// - Ghidra: `FUN_8063e8f0` at `0x8063E8F0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063e8f0_FUN_8063e8f0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` and `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object of at least `0x1C` bytes.
///
/// # Confidence
/// high - identical shape to [`destroy_member_then_free_when_flagged_80636a50`]; only the two call words differ.
pub unsafe fn destroy_member_then_free_when_flagged_8063e8f0(this: usize, free: i32) -> usize {
    // observed: 0x807E1220 holds this address.
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Clears the `+0x18` sub-object, then releases `this` (deeper variant).
///
/// # Original
/// - Ghidra: `FUN_8063e950` at `0x8063E950` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063e950_FUN_8063e950.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` and `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object of at least `0x1C` bytes.
///
/// # Confidence
/// high - the body is [`destroy_member_then_free_when_flagged_8063e8f0`] plus the redundant duplicate `beq`.
pub unsafe fn destroy_member_then_free_when_flagged_8063e950(this: usize, free: i32) -> usize {
    // observed: 0x807E11F0 holds this address.
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Rebuilds the nine-slot animation list at `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_8063ee20` at `0x8063EE20` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063ee20_FUN_8063ee20.c`
///
/// # Arguments
/// * `this` - screen/actor; `+0xAC` holds the NW4R animation object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500(handle)`, then `0x800C93D0(handle, slot, 0)` for slots
/// `1..8`, then `0x800C92F0(handle, 0, 0)`.
///
/// # Safety
/// `this+0xAC` must be a live animation object.
///
/// # Confidence
/// high - the loop counts (1..=8), the three call targets and the zero
/// arguments are literal.
pub unsafe fn select_player_initialize_state_on_stage_anime_end_wait(this: usize) {
    // observed: 0x807E133C holds this address.
    abi_call1!(0x800C_9500, this + DSelectPlayer::OFFSET_LAYOUT);
    for slot in 1..9u32 {
        abi_call3!(0x800C_93D0, this + DSelectPlayer::OFFSET_LAYOUT, slot, 0);
    }
    abi_call3!(0x800C_92F0, this + DSelectPlayer::OFFSET_LAYOUT, 0, 0);
}

/// Notifies the `+0x70` interface when the `+0xAC` animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8063ee90` at `0x8063EE90` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063ee90_FUN_8063ee90.c`
///
/// # Arguments
/// * `this` - screen/actor; `+0xAC` is the animation object, `+0x70` the
///   interface pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9610(handle, -1)`; when it reports 0, dispatches the interface's
/// `+0x18` virtual with the zero-fill descriptor `0x80827520`.
///
/// # Safety
/// `this+0xAC` must be a live animation object and `*(this+0x70)` a live vtable.
///
/// # Confidence
/// medium - the same shape as [`point_result_date_file_execute_state_on_satge_anime_end_check`] with a different handle offset and
/// descriptor; the comparison helper's meaning is inferred.
pub unsafe fn select_player_execute_state_on_stage_anime_end_wait(this: usize) {
    // observed: 0x807E1330 holds this address.
    let state = abi_call2!(0x800C_9610, this + DSelectPlayer::OFFSET_LAYOUT, 0xFFFF_FFFFu32);
    if state == 0 {
        vmethod1(this + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7520));
    }
}

/// Notifies the `+0x70` interface when the `+0xAC` animation has reached tag 1.
///
/// # Original
/// - Ghidra: `FUN_8063ef10` at `0x8063EF10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063ef10_FUN_8063ef10.c`
///
/// # Arguments
/// * `this` - screen/actor; `+0xAC` is the animation object, `+0x70` the
///   interface pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9610(handle, 1)`; when it reports 0, dispatches the interface's
/// `+0x18` virtual with the zero-fill descriptor `0x80827560`.
///
/// # Safety
/// `this+0xAC` must be a live animation object and `*(this+0x70)` a live vtable.
///
/// # Confidence
/// medium - identical shape to [`select_player_execute_state_on_stage_anime_end_wait`]; the only difference is the `r4`
/// tag (`1` instead of `-1`) and the descriptor.
pub unsafe fn select_player_execute_state_info_on_stage_anime_end_wait(this: usize) {
    // observed: 0x807E1354 holds this address.
    let state = abi_call2!(0x800C_9610, this + DSelectPlayer::OFFSET_LAYOUT, 1);
    if state == 0 {
        vmethod1(this + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7560));
    }
}

/// Notifies the `+0x70` interface when the `+0xAC` animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8063f4e0` at `0x8063F4E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063f4e0_FUN_8063f4e0.c`
///
/// # Arguments
/// * `this` - screen/actor; `+0xAC` is the animation object, `+0x70` the
///   interface pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9610(handle, -1)`; when it reports 0, dispatches the interface's
/// `+0x18` virtual with the zero-fill descriptor `0x80827660`.
///
/// # Safety
/// `this+0xAC` must be a live animation object and `*(this+0x70)` a live vtable.
///
/// # Confidence
/// medium - identical shape to [`select_player_execute_state_on_stage_anime_end_wait`]; only the descriptor differs.
pub unsafe fn select_player_execute_state_start_member_button_anime(this: usize) {
    // observed: 0x807E13E4 holds this address.
    let state = abi_call2!(0x800C_9610, this + DSelectPlayer::OFFSET_LAYOUT, 0xFFFF_FFFFu32);
    if state == 0 {
        vmethod1(this + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7660));
    }
}

/// Loads the player-select layout and caches its node handles.
///
/// # Original
/// - Ghidra: `FUN_8063eaf0` at `0x8063EAF0` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063eaf0_FUN_8063eaf0.c`
///
/// # Arguments
/// * `this` - layout owner with the `+0xAC` archive, `+0xB4` vtable and the
///   `+0x268` loaded flag.
///
/// # Returns
/// `1` when the layout loaded or was already loaded, otherwise `0`.
///
/// # Side effects
/// Runs the `0x800C8CB0`..`0x800C8F20` layout calls and sets `+0xB8 = 8`.
///
/// # Safety
/// The `0x807E1154` archive names and the `+0xAC` context must be valid.
///
/// # Confidence
/// high - the archive name, the `0x1A`/`0x6B`/`0x6C`/`2` row ids and the
/// `+0x244`/`+0x260` handle destinations are literal.
pub unsafe fn select_player_create_layout(this: usize) -> u32 {
    let select_player = DSelectPlayer::at(this);
    if select_player.unk_268() != 0 {
        return 1;
    }
    if abi_call3!(0x800C_8CB0, select_player.layout().addr, crate::platform::rel(0x807E_1154u32), 0) == 0 {
        return 0;
    }
    let vtable = select_player.layout().sub_vtable() as usize;
    let function = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(function, select_player.layout().addr, crate::platform::rel(0x807E_117Cu32), 0);
    abi_call3!(0x800C_8FB0, select_player.layout().addr, crate::platform::rel(0x807E_0EE8u32), 8);
    abi_call4!(0x800C_90F0, select_player.layout().addr, crate::platform::rel(0x807E_0F88u32), crate::platform::rel(0x807C_8088u32), 0x1A);
    abi_call4!(0x800C_8E40, select_player.layout().addr, crate::platform::rel(0x807E_1028u32), (this + 0x244) as u32, 7);
    abi_call4!(0x800C_8D60, select_player.layout().addr, crate::platform::rel(0x807E_1068u32), (this + 0x260) as u32, 2);
    abi_call5!(
        0x800C_8F20,
        select_player.layout().addr,
        crate::platform::rel(0x807E_10C8u32),
        crate::platform::rel(0x807C_80F0u32),
        0x6B,
        10
    );
    abi_call5!(
        0x800C_8F20,
        select_player.layout().addr,
        crate::platform::rel(0x807E_112Cu32),
        crate::platform::rel(0x807C_8118u32),
        0x6C,
        7
    );
    abi_call5!(0x800C_8F20, select_player.layout().addr, crate::platform::rel(0x807E_1150u32), crate::platform::rel(0x807C_8134u32), 2, 1);
    platform::write_u8(this + DSelectPlayer::OFFSET_LAYOUT + 0xC, 8);
    1
}

/// Handles the `dSelectPlayer_c` player-slot highlight for the single-player
/// start screen.
///
/// The sibling of [`select_player_execute_state_multi_start_member_select`] for the four-slot variant. A zero index is
/// not moved by the `+4`/`+8` bits; instead bit 0 of the frame-record flags
/// restores the remembered index at `+0x27C`. A nonzero index is moved by bits
/// `+4`/`+8` (clamped to `1..3`), and bit 1 latches the current index into
/// `+0x27C` and resets the highlight to `0`. A changed index dispatches
/// `0x80827560`; an unchanged index asks the view object for virtual slot
/// `+0x20` with `0x900` (confirm, state `0x80827620`), then, for index `0`
/// only, queues sound `0x323`, or polls `0x800B53A0(0)` for the cancel button
/// and dispatches `0x80827660`.
///
/// # Original
/// - Ghidra: `FUN_8063f120` at `0x8063_F120` (428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063f120_FUN_8063f120.c`
///
/// # Arguments
/// * `handler` - state-handler object; `+0x26C` index, `+0x270` exit word,
///   `+0x27C` remembered index, `+0x70` the layout/interface object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x26C`, `+0x270`, `+0x27C`; queues sound ids `0x323` or `0x7A`;
/// dispatches through the vtable at `handler + 0x70`.
///
/// # Safety
/// `handler`, the frame array at `0x80429F50`, the selected-index word at
/// `0x8042A464`, the view object at `0x8042A468` and the sound manager at
/// `0x8042A488` must be live.
///
/// # Confidence
/// high - every branch was re-read from the raw words; the two `rlwinm rc`
/// masks are `& 2` (`MB=ME=30`) and `& 8` (`MB=ME=28`), `& 1` is `MB=ME=31`,
/// and the `bc 12,6` at `0x8063_F174` tests the dead `cr1` result of the
/// `cmpi cr1,6,r6,0` at `0x8063_F14C` (`r6` is nonzero there), so the
/// `+0x27C` latch is unconditional exactly as the export prints it.
pub unsafe fn select_player_execute_state_start_member_select(handler: usize) {
    let select_player = DSelectPlayer::at(handler);
    let current = select_player.unk_26c() as i32;
    let frame_array = platform::read_u32(0x8042_9F50) as usize;
    let player_index = platform::read_u32(0x8042_A464) as usize;
    let record =
        SelectPlayerRow4::at(frame_array + player_index * 4).unk_4() as usize;
        let frame_view = FileSelectFrame::at(record);
    let flags = frame_view.unk_1c();

    let mut selected = current;
    if current == 0 {
        // observed: the zero-index branch only consults flag bit 0 and the
        // remembered index; bits 2/4/8 are ignored here.
        if flags & 1 != 0 {
            selected = select_player.unk_27c() as i32;
        }
    } else if flags & 2 != 0 {
        select_player.set_unk_27c((current) as u32);
        selected = 0;
    } else if flags & 8 != 0 {
        selected = current - 1;
        if selected < 1 {
            selected = 1;
        }
    } else if flags & 4 != 0 {
        selected = current + 1;
        if selected > 3 {
            selected = 3;
        }
    }

    if selected != current {
        select_player.set_unk_26c((selected) as u32);
        vmethod1(handler + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7560));
        return;
    }

    let view = platform::read_u32(0x8042_A468) as usize;
    if vmethod1(view, 0x20, 0x900) != 0 {
        select_player.set_unk_270(1);
        vmethod1(handler + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7620));
        // observed: the confirm sound is queued only from index 0.
        if (select_player.unk_26c() as i32) == 0 {
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x323,
                1
            );
        }
    } else if abi_call1!(0x800B_53A0, 0) != 0 {
        select_player.set_unk_270(0xFFFF_FFFF);
        abi_call3!(
            0x8019_5380,
            platform::read_u32(0x8042_A488),
            0x7A,
            1
        );
        vmethod1(handler + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7660));
    }
}

/// Dispatches the results-screen descriptor once the `+0xAC` animation ends.
///
/// Polls `0x800C_9610(this + 0xAC, [this + 0x274])`; when it reports zero the
/// `+0x18` virtual of the interface at `+0x70` receives `0x8082_75A0` while bit
/// `0x10` of `0x8042_9F80` is clear, and `0x8082_75E0` when it is set.
///
/// # Original
/// - Ghidra: `FUN_8063f060` at `0x8063F060` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063f060_FUN_8063f060.c`
///
/// # Arguments
/// * `this` - screen/owner; animation object `+0xAC`, handle `+0x274`,
///   interface `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x800C_9610` poll and one interface dispatch.
///
/// # Safety
/// `this` must be live, `this + 0xAC` a valid animation object and the vtable at
/// `[this + 0x70]` valid.
///
/// # Confidence
/// high - the poll arguments, the `rlwinm ...,27,27` bit-`0x10` test, and both
/// descriptors (`0x75A0` on the clear path, `0x75E0` on the set path) are
/// literal and match Ghidra's branch sense.
pub unsafe fn select_player_execute_state_button_change_anime_end_wait(this: usize) {
    let select_player = DSelectPlayer::at(this);
    if abi_call2!(0x800C_9610, this + DSelectPlayer::OFFSET_LAYOUT, select_player.unk_274()) != 0 {
        return;
    }
    if platform::read_u32(0x8042_9F80) & 0x10 == 0 {
        vmethod1(this + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_75A0));
    } else {
        vmethod1(this + DSelectPlayer::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_75E0));
    }
}

/// Plays the results-screen enter cue and binds the closing pane animation.
///
/// Plays sound `(0x79, 1)`, resets the `0x8042_A2C8` object with
/// `0x8010_C780(..., 0)`, then binds `[this + 0x26C] + 9` (bit `0x10` of
/// `0x8042_9F80` clear) or `[this + 0x26C] + 0xC` (bit set) on the `+0xAC`
/// animation through `0x800C_92F0`.
///
/// # Original
/// - Ghidra: `FUN_8063f450` at `0x8063F450` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063f450_FUN_8063f450.c`
///
/// # Arguments
/// * `this` - screen/owner; animation object `+0xAC`, pane index `+0x26C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sound cue, one object reset and one animation bind.
///
/// # Safety
/// `this` must be live, `0x8042_A488`/`0x8042_A2C8` must hold their managers and
/// `this + 0xAC` must be a valid animation object.
///
/// # Confidence
/// high - all three call sites are literal; the raw `bc 12,2` at `0x8063F494`
/// jumps to the `+9` arm when bit `0x10` is clear, matching Ghidra's ordering.
pub unsafe fn select_player_initialize_state_start_member_button_anime(this: usize) {
    let select_player = DSelectPlayer::at(this);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
    abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);

    let index = select_player.unk_26c();
    let pane = if platform::read_u32(0x8042_9F80) & 0x10 == 0 {
        index + 9
    } else {
        index + 0x0C
    };
    abi_call3!(0x800C_92F0, this + DSelectPlayer::OFFSET_LAYOUT, pane, 0);
}

/// Retargets the `+0xAC` pane animation to the next result frame.
///
/// Finalises the `+0xAC` pane object through `0x800C9500`, copies `+0x274`
/// into `+0x278`, and while `+0x274 >= 0` advances the pane to
/// `+0x274 + 0xE` through `0x800C92F0` and cues `0x80195380([0x8042A488],
/// 0x78, 1)`. It then reloads `+0x274` from `+0x26C` plus `2` (or plus `5`
/// when `[0x80429F80] & 0x10` is set) and applies that frame too.
///
/// # Original
/// - Ghidra: `FUN_8063ef90` at `0x8063EF90` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063ef90_FUN_8063ef90.c`
///
/// # Arguments
/// * `this` - results screen; the pane object is at `+0xAC`, the source frame
///   at `+0x274`, the latched frame at `+0x278`, and the base frame at `+0x26C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x278` and `+0x274`, drives the `+0xAC` pane, and cues the
/// `0x78` sound/animation id through the `[0x8042A488]` manager.
///
/// # Safety
/// `this` must be live, the global at `0x8042A488` must hold a valid manager,
/// and `0x800C92F0` must accept `(pane, frame, 0)`.
///
/// # Confidence
/// high - the `+0xE`, `+2`/`+5`, the `rlwinm rc ...,27,27` test of bit `0x10`
/// in `[0x80429F80]`, the `0x78` id and the `0x1` third argument are literal.
/// The export prints the two sides of the bit test as distinct branches, but
/// the raw words at `0x8063EFCC` and `0x8063EFE4` are identical, so the first
/// `+0x274 + 0xE` apply is unconditional.
pub unsafe fn select_player_initialize_state_button_change_anime_end_wait(this: usize) {
    let select_player = DSelectPlayer::at(this);
    abi_call1!(0x800C_9500, this + DSelectPlayer::OFFSET_LAYOUT);
    let frame = select_player.unk_274() as i32;
    select_player.set_unk_278(frame as u32);
    if frame >= 0 {
        let advanced = frame + 0xE;
        select_player.set_unk_278(advanced as u32);
        abi_call3!(0x800C_92F0, this + DSelectPlayer::OFFSET_LAYOUT, advanced as u32, 0);
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x78, 1);
    }
    let flags = platform::read_u32(0x8042_9F80);
    let next = (select_player.unk_26c() as i32)
        + if flags & 0x10 != 0 { 5 } else { 2 };
    select_player.set_unk_274(next as u32);
    abi_call3!(0x800C_92F0, this + DSelectPlayer::OFFSET_LAYOUT, next as u32, 0);
}


/// Registers the eight `dSelectPlayer_c` state descriptors.
///
/// Each descriptor uses vtable `0x807E158C`, nine parameter words from a
/// 0x24-byte block, callback [`destroy_select_player_state_8063fe80`], and a node at
/// `descriptor - 0x10`.
///
/// # Original
/// `FUN_8063F850`, `0x8063F850`, 1,576 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063f850_FUN_8063f850.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds eight 0x30-byte descriptors and eight registry nodes. The
/// `0x802DCD74` / `0x802DCDC0` calls in the C are compiler save/restore
/// fragments and are omitted.
///
/// # Safety
/// The REL state data and the BSS descriptors must be readable/writable; run
/// once during boot.
///
/// # Confidence
/// high - all eight state strings, parameter blocks and nodes are explicit.
pub unsafe fn register_select_player_states_8063f850() {
    // observed: StateID_StartWait.
    register_state_desc(
        crate::platform::rel(0x8082_74A0),
        crate::platform::rel(0x807E_1418),
        crate::platform::rel(0x807E_158C),
        crate::platform::rel(0x807E_12F8),
        crate::platform::rel(0x8063_FE80),
        crate::platform::rel(0x8082_7490),
    );
    // observed: StateID_OnStageAnimeEndWait.
    register_state_desc(
        crate::platform::rel(0x8082_74E0),
        crate::platform::rel(0x807E_143C),
        crate::platform::rel(0x807E_158C),
        crate::platform::rel(0x807E_131C),
        crate::platform::rel(0x8063_FE80),
        crate::platform::rel(0x8082_74D0),
    );
    // observed: StateID_InfoOnStageAnimeEndWait.
    register_state_desc(
        crate::platform::rel(0x8082_7520),
        crate::platform::rel(0x807E_146C),
        crate::platform::rel(0x807E_158C),
        crate::platform::rel(0x807E_1340),
        crate::platform::rel(0x8063_FE80),
        crate::platform::rel(0x8082_7510),
    );
    // observed: StateID_ButtonChangeAnimeEndWait.
    register_state_desc(
        crate::platform::rel(0x8082_7560),
        crate::platform::rel(0x807E_14A0),
        crate::platform::rel(0x807E_158C),
        crate::platform::rel(0x807E_1364),
        crate::platform::rel(0x8063_FE80),
        crate::platform::rel(0x8082_7550),
    );
    // observed: StateID_StartMemberSelect.
    register_state_desc(
        crate::platform::rel(0x8082_75A0),
        crate::platform::rel(0x807E_14D4),
        crate::platform::rel(0x807E_158C),
        crate::platform::rel(0x807E_1388),
        crate::platform::rel(0x8063_FE80),
        crate::platform::rel(0x8082_7590),
    );
    // observed: StateID_MultiStartMemberSelect.
    register_state_desc(
        crate::platform::rel(0x8082_75E0),
        crate::platform::rel(0x807E_1500),
        crate::platform::rel(0x807E_158C),
        crate::platform::rel(0x807E_13AC),
        crate::platform::rel(0x8063_FE80),
        crate::platform::rel(0x8082_75D0),
    );
    // observed: StateID_StartMemberButtonAnime.
    register_state_desc(
        crate::platform::rel(0x8082_7620),
        crate::platform::rel(0x807E_1530),
        crate::platform::rel(0x807E_158C),
        crate::platform::rel(0x807E_13D0),
        crate::platform::rel(0x8063_FE80),
        crate::platform::rel(0x8082_7610),
    );
    // observed: StateID_ExitAnimeEndWait.
    register_state_desc(
        crate::platform::rel(0x8082_7660),
        crate::platform::rel(0x807E_1560),
        crate::platform::rel(0x807E_158C),
        crate::platform::rel(0x807E_13F4),
        crate::platform::rel(0x8063_FE80),
        crate::platform::rel(0x8082_7650),
    );
}

/// Destroys one registered `dSelectPlayer_c` state descriptor.
///
/// # Original
/// `FUN_8063FE80`, `0x8063FE80`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063fe80_FUN_8063fe80.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or null.
/// * `free` - positive when the caller owns the descriptor storage.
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
/// high - standard registered-destructor shape.
pub unsafe fn destroy_select_player_state_8063fe80(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8063f7f0` at `0x8063F7F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063f7f0_FUN_8063f7f0.c`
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
/// - Ghidra: `FUN_8063f7f0` at `0x8063F7F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063f7f0_FUN_8063f7f0.c`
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
pub unsafe fn call_interface_slot_18_8063f7f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8063f820` at `0x8063F820` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063f820_FUN_8063f820.c`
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
/// - Ghidra: `FUN_8063f820` at `0x8063F820` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063f820_FUN_8063f820.c`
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
pub unsafe fn call_interface_slot_c_8063f820(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
