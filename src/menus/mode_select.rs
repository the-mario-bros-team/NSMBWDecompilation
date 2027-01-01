//! `dModeSelect_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DModeSelect};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{UirModeSelectRecord};
use crate::game::layouts::{ModeSelectRow4};


/// Constructs a `dMiniGameWire_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807DA178` at `+0x60`, and builds the NW4R layout at `+0x74`. The
/// interface group at `+0x20C..+0x220` uses context `0x80825580`
/// (`// inferred:` the same address is the first `dModeSelect_c` descriptor
/// recorded in wave 14), then `+0x20C` is replaced by the derived
/// interface vtable `0x807DA1C8` and `+0x26C` is cleared.
///
/// # Original
/// `FUN_80622e00`, `0x80622E00`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80622e00_FUN_80622e00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`, `+0x74`, `+0x20C..+0x224` and `+0x26C`.
///
/// # Safety
/// `actor` must point to at least 0x270 writable bytes and the
/// base/NW4R constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:`
/// from the adjacent `dMiniGameWire_c` table and vtable family.
pub unsafe fn mode_select_construct(actor: usize) -> usize {
    let mode_select = DModeSelect::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DModeSelect::OFFSET_VPTR, crate::platform::rel(0x807D_A178));
    abi_call1!(0x800C_8950, actor + DModeSelect::OFFSET_LAYOUT);
    platform::write_u32(mode_select.state_mgr_addr() as usize, crate::platform::rel(0x807D_A1F8));
    UiStateMgr::at(actor + DModeSelect::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DModeSelect::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_A228));
    UiStateMgr::at(actor + DModeSelect::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_A240));
    UiStateMgr::at(actor + DModeSelect::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DModeSelect::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DModeSelect::OFFSET_STATE_MGR + 0x18,
        actor + DModeSelect::OFFSET_STATE_MGR + 0x4,
        actor + DModeSelect::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_5580u32)
    );
    mode_select.set_unk_26c(0);
    platform::write_u32(mode_select.state_mgr_addr() as usize, crate::platform::rel(0x807D_A1C8));
    actor
}

// ---------------------------------------------------------------------------
// `dModeSelect_c` member bodies, `0x80622EB0..0x80623860`.
//
// These routines operate on the mode-select screen whose class vtable
// `0x807DA178` is stored at `+0x60` by [`mode_select_construct`] and whose six state
// descriptors `0x80825580..0x808256C0` are registered by [`register_mode_select_states_80623ab0`]
// (Ghidra names them `dModeSelect_c::StateID_*`). Observed layout used below:
// NW4R layout block at `+0x74` (its vtable word at `+0x7C`), the state object
// at `+0x20C` whose virtual slot `+0x18` takes a state descriptor, the
// `modeSelect/modeSelect.arc` handles at `+0x244`/`+0x248`/`+0x24C`/`+0x254`,
// the float scroll fields `+0x258`/`+0x25C`/`+0x260` guarded by the byte at
// `+0x270`, and the row words `+0x264` (chosen row) / `+0x268` (row whose
// exit animation is running).
// ---------------------------------------------------------------------------

/// Frees a mode-select screen object that has no embedded sub-object.
///
/// # Original
/// - Ghidra: `FUN_80622eb0` at `0x80622eb0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80622eb0_FUN_80622eb0.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls the operator-delete helper `0x802B9280` when `this != 0` and
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a heap block from the matching allocator.
///
/// # Confidence
/// medium - the guard and the return are literal; Ghidra drops the argument of
/// `0x802B9280`, whose delete role is `// inferred:` from the sibling
/// destructors.
pub unsafe fn free_object_when_flagged_80622eb0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        // inferred: 0x802B9280 is the allocator's operator delete; the dropped
        // argument is `this` (same call shape as destroy_mini_game_cannon_state_806202b0).
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Second copy of [`free_object_when_flagged_80622eb0`] for a sibling state slot.
///
/// # Original
/// - Ghidra: `FUN_80622ef0` at `0x80622ef0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80622ef0_FUN_80622ef0.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280` when `this != 0` and `free > 0`.
///
/// # Safety
/// `this` must be null or a heap block from the matching allocator.
///
/// # Confidence
/// medium - byte-identical body to [`free_object_when_flagged_80622eb0`]; only the state slot that
/// owns it differs.
pub unsafe fn free_object_when_flagged_80622ef0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destroys the embedded object at `+0x18`, then frees the screen.
///
/// # Original
/// - Ghidra: `FUN_80622f30` at `0x80622f30` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80622f30_FUN_80622f30.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed member at `+0x18`.
///
/// # Confidence
/// medium - the member teardown and the delete are literal; both callees are
/// identified only by their call shape.
pub unsafe fn destroy_member_then_free_when_flagged_80622f30(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: the C null-checks `this + 0x18`, which can only fail when
        // the whole object is the null page; the call always runs.
        // unknown: 0x8015F9F0 destroys the embedded object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Second copy of [`destroy_member_then_free_when_flagged_80622f30`] for a sibling state slot.
///
/// # Original
/// - Ghidra: `FUN_80622f90` at `0x80622f90` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80622f90_FUN_80622f90.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed member at `+0x18`.
///
/// # Confidence
/// medium - same body as [`destroy_member_then_free_when_flagged_80622f30`] with the four extra bytes of the
/// second instantiation.
pub unsafe fn destroy_member_then_free_when_flagged_80622f90(this: usize, free: i32) -> usize {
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

/// Loads `modeSelect/modeSelect.arc`, its `_09.brlyt` layout and five bindings.
///
/// # Original
/// - Ghidra: `FUN_80623170` at `0x80623170` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80623170_FUN_80623170.c`
///
/// # Arguments
/// * `screen` - the mode-select screen; its layout block starts at `+0x74`.
///
/// # Returns
/// `true` when the archive mount `0x800C8CB0` succeeded, `false` otherwise.
///
/// # Side effects
/// On success the layout vtable slot `+0x14` is called with
/// `modeSelect_09.brlyt`, then `0x800C8FB0` (animation ids, 5),
/// `0x800C90F0` (`A00_Window`, 8), `0x800C8F20` (`T_story_00`, 0x32, 6),
/// `0x800C8E40` (`P_story_00` -> `+0x24C`) and `0x800C8EB0` (`T_guideS_00` ->
/// `+0x254`) run. The id read back by `0x80007220` is stored at `+0x248`.
///
/// # Safety
/// `screen` must be a live screen whose layout block at `+0x74` is zeroed, and
/// the main.dol resource manager must be initialised.
///
/// # Confidence
/// high - every string pointer, count and destination field is literal.
pub unsafe fn load_mode_select_layout_80623170(screen: usize) -> bool {
    let mode_select = DModeSelect::at(screen);
    let loaded = abi_call3!(0x800C_8CB0, screen + DModeSelect::OFFSET_LAYOUT, crate::platform::rel(0x807D_A144u32), 0);
    if loaded != 0 {
        // observed: the layout vtable word lives at `+0x7C`, not at `+0x74`.
        let layout_vtable = mode_select.layout().sub_vtable() as usize;
        abi_call3!(
            platform::read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize,
            screen + DModeSelect::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_A160u32),
            0
        );
        abi_call3!(0x800C_8FB0, screen + DModeSelect::OFFSET_LAYOUT, crate::platform::rel(0x807D_A064u32), 5);
        abi_call4!(0x800C_90F0, screen + DModeSelect::OFFSET_LAYOUT, crate::platform::rel(0x807D_A0A0u32), crate::platform::rel(0x807C_6F00u32), 8);
        abi_call5!(0x800C_8F20, screen + DModeSelect::OFFSET_LAYOUT, crate::platform::rel(0x807D_A108u32), crate::platform::rel(0x807C_6F20u32), 0x32, 6);
        // unknown: 0x80007220 reads back the id of the animation just started.
        mode_select.set_unk_248(abi_call1!(0x8000_7220, screen + DModeSelect::OFFSET_LAYOUT));
        abi_call4!(0x800C_8E40, screen + DModeSelect::OFFSET_LAYOUT, crate::platform::rel(0x807D_A138u32), screen + 0x24C, 2);
        abi_call4!(0x800C_8EB0, screen + DModeSelect::OFFSET_LAYOUT, crate::platform::rel(0x807D_A140u32), screen + 0x254, 1);
    }
    loaded != 0
}

/// Reports whether the pad query for the mode-select screen is idle.
///
/// # Original
/// - Ghidra: `FUN_80623260` at `0x80623260` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80623260_FUN_80623260.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when the scene query succeeds, the pad scan returns 0 and the
/// `0x80600510` probe returns 0; `0` otherwise.
///
/// # Side effects
/// Reads the scene, controller and screen-probe state only.
///
/// # Safety
/// The main.dol scene and controller managers must be live.
///
/// # Confidence
/// medium - the guards and the `countLeadingZeros >> 5` fold are literal; the
/// two main.dol callees are identified only by their call shape.
pub unsafe fn check_mode_select_pad_idle_80623260(this: u32) -> u32 {
    if crate::platform::call1(0x8006_C5C0, this) == 0 {
        return 0;
    }
    // unknown: 0x800B3B50 queries a controller record; -1 scans every pad.
    if abi_call1!(0x800B_3B50, 0xFFFF_FFFF) != 0 {
        return 0;
    }
    // unknown: 0x80600510 is the screen-side probe whose zero result is the
    // answer this routine reports.
    let value = call0_ret(crate::platform::rel(0x8060_0510));
    // observed: countLeadingZeros(value) >> 5 is 1 only when value == 0.
    if value == 0 {
        1
    } else {
        0
    }
}

/// Advances the vertical scroll of the `T_guideS_00` text box and wraps it.
///
/// # Original
/// - Ghidra: `FUN_806233a0` at `0x806233a0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806233a0_FUN_806233a0.c`
///
/// # Arguments
/// * `screen` - the mode-select screen; scroll fields at `+0x258`, `+0x25C`,
///   `+0x260`, text handle at `+0x254`, enable byte at `+0x270`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x270` is non-zero, writes `handle->+0x2C - screen->+0x260` back to
/// the handle at `+0x2C`, replaced by `screen->+0x258` when the difference is
/// at most `screen->+0x25C`.
///
/// # Safety
/// `screen` must be live and its `+0x254` handle must point to at least
/// `0x30` writable bytes.
///
/// # Confidence
/// medium - the arithmetic and the clamp are literal; the role of the three
/// floats (`// inferred:` scroll offset, limit and wrap value) is not provable
/// from the export.
pub unsafe fn scroll_mode_select_text_box_806233a0(screen: usize) {
    let mode_select = DModeSelect::at(screen);
    if mode_select.unk_270() == 0 {
        return;
    }
    let text = mode_select.unk_254() as usize;
    let mut offset = LytPane::at(text as usize).translate().x() - mode_select.unk_260();
    if offset <= mode_select.unk_25c() {
        offset = mode_select.unk_258();
    }
    LytPane::at(text as usize).translate().set_x(offset);
    // observed: the export then re-stores `+0x30` and `+0x34` into themselves
    // (`*(int *)(iVar1 + 0x30) = *(int *)(iVar1 + 0x30)`); those two
    // self-assignments have no observable effect and are omitted.
}

/// Resets the mode-select layout and plays animation `0` after ids `1` and `2`.
///
/// # Original
/// - Ghidra: `FUN_806234d0` at `0x806234d0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806234d0_FUN_806234d0.c`
///
/// # Arguments
/// * `screen` - the mode-select screen; layout block at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500` (layout stop), then `0x800C93D0` with ids `1` and `2`,
/// then `0x800C92F0` with id `0`.
///
/// # Safety
/// `screen` must be a live screen with a mounted layout at `+0x74`.
///
/// # Confidence
/// high - four literal calls with literal animation ids.
pub unsafe fn mode_select_initialize_state_open_anime_end_wait(screen: usize) {
    abi_call1!(0x800C_9500, screen + DModeSelect::OFFSET_LAYOUT);
    abi_call3!(0x800C_93D0, screen + DModeSelect::OFFSET_LAYOUT, 1, 0);
    abi_call3!(0x800C_93D0, screen + DModeSelect::OFFSET_LAYOUT, 2, 0);
    abi_call3!(0x800C_92F0, screen + DModeSelect::OFFSET_LAYOUT, 0, 0);
}

/// Enters `StateID_Action` once the `modeSelect_09` animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80623530` at `0x80623530` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80623530_FUN_80623530.c`
///
/// # Arguments
/// * `screen` - the mode-select screen; layout at `+0x74`, state object at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the layout query `0x800C9640` reports the end of the animation,
/// dispatches descriptor `0x80825600` (the `Action` state) through virtual slot
/// `+0x18` of the state object.
///
/// # Safety
/// `screen` must be live and its state object at `+0x20C` must have a valid
/// vtable.
///
/// # Confidence
/// high - the guard, the descriptor address and the dispatch are literal.
pub unsafe fn mode_select_execute_state_open_anime_end_wait(screen: usize) {
    if abi_call1!(0x800C_9640, screen + DModeSelect::OFFSET_LAYOUT) == 0 {
        vmethod1(screen + DModeSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5600));
    }
}

/// Swaps the selected row and restarts the row indicator animations.
///
/// # Original
/// - Ghidra: `FUN_806235b0` at `0x806235b0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806235b0_FUN_806235b0.c`
///
/// # Arguments
/// * `screen` - the mode-select screen; chosen row at `+0x264`, previous row
///   at `+0x268`, layout at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops the layout (`0x800C9500`), starts the exit animation `previous + 5`
/// when `previous >= 0`, copies `+0x264` into `+0x268`, then starts the enter
/// animation `chosen + 1`.
///
/// # Safety
/// `screen` must be a live screen with a mounted layout.
///
/// # Confidence
/// high - the guard, both index offsets and the copy are literal.
pub unsafe fn mode_select_initialize_state_button_change_anime_end_wait(screen: usize) {
    let mode_select = DModeSelect::at(screen);
    abi_call1!(0x800C_9500, screen + DModeSelect::OFFSET_LAYOUT);
    let previous = mode_select.unk_268() as i32;
    if previous >= 0 {
        abi_call3!(0x800C_92F0, screen + DModeSelect::OFFSET_LAYOUT, previous + 5, 0);
    }
    let chosen = mode_select.unk_264() as i32;
    mode_select.set_unk_268((chosen) as u32);
    abi_call3!(0x800C_92F0, screen + DModeSelect::OFFSET_LAYOUT, chosen + 1, 0);
}

/// Enters `StateID_OnStage` once the row animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80623620` at `0x80623620` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80623620_FUN_80623620.c`
///
/// # Arguments
/// * `screen` - the mode-select screen; layout at `+0x74`, state object at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610(layout, -1)` reports the animation as finished,
/// dispatches descriptor `0x80825640` through the state object's virtual
/// slot `+0x18`.
///
/// # Safety
/// `screen` must be live with a valid state object at `+0x20C`.
///
/// # Confidence
/// high - guard, descriptor and dispatch are literal.
pub unsafe fn mode_select_execute_state_button_change_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DModeSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DModeSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5640));
    }
}

/// Moves the row cursor according to the active player's controller flags.
///
/// # Original
/// - Ghidra: `FUN_806236b0` at `0x806236b0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806236b0_FUN_806236b0.c`
///
/// # Arguments
/// * `screen` - the mode-select screen; chosen row at `+0x264`, state object
///   at `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the flags word at `+0x1C` of the current player record
/// (`0x80429F50[0x8042A464] + 4`). Bit 1 forces row `0`, bit 0 forces row `1`.
/// When the row would not change it polls the view virtual `+0x20` with
/// `0x900` and dispatches `0x80825680` on a hit; otherwise it stores the new
/// row, plays sound `0x78` and dispatches `0x80825600` (`Action`).
///
/// # Safety
/// `screen` must be live, the player table at `0x80429F50` must be
/// initialised and the view object at `0x8042A468` must have a valid vtable.
///
/// # Confidence
/// medium - every mask, index and descriptor is literal; the meaning of the
/// two flag bits (`// inferred:` pad direction) is not provable here.
pub unsafe fn mode_select_execute_state_select_wait(screen: usize) {
    let mode_select = DModeSelect::at(screen);
    let current = mode_select.unk_264() as i32;

    let frame_array = platform::read_u32(0x8042_9F50) as usize;
    let player_index = platform::read_u32(0x8042_A464) as usize;
    let record = ModeSelectRow4::at(frame_array + player_index * 4).unk_4() as usize;
    let record_fields = UirModeSelectRecord::at(record);
    let flags = record_fields.unk_1c();

    let mut target = current;
    if flags & 2 == 0 {
        if flags & 1 != 0 && current != 1 {
            target = 1;
        }
    } else if current != 0 {
        target = 0;
    }

    if target == current {
        let view = platform::read_u32(0x8042_A468) as usize;
        if vmethod1(view, 0x20, 0x900) != 0 {
            vmethod1(screen + DModeSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5680));
        }
    } else {
        mode_select.set_unk_264((target) as u32);
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x78, 1);
        vmethod1(screen + DModeSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5600));
    }
}

/// Enters `StateID_DateSelect` once the row animation has finished.
///
/// # Original
/// - Ghidra: `FUN_806237e0` at `0x806237e0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806237e0_FUN_806237e0.c`
///
/// # Arguments
/// * `screen` - the mode-select screen; layout at `+0x74`, state object at
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610(layout, -1)` reports the animation as finished,
/// dispatches descriptor `0x808256C0` through the state object's virtual
/// slot `+0x18`.
///
/// # Safety
/// `screen` must be live with a valid state object at `+0x20C`.
///
/// # Confidence
/// high - guard, descriptor and dispatch are literal.
pub unsafe fn mode_select_execute_state_hit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DModeSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DModeSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_56C0));
    }
}

/// Clears the busy and guide flags and returns to `StateID_StartWait`.
///
/// # Original
/// - Ghidra: `FUN_80623860` at `0x80623860` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80623860_FUN_80623860.c`
///
/// # Arguments
/// * `screen` - the mode-select screen; layout at `+0x74`, state object at
///   `+0x20C`, flag bytes at `+0x26D` and `+0x26F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the exit animation `0x800C9610(layout, -1)` has finished, clears
/// `+0x26D`, sets `+0x26F` and dispatches descriptor `0x80825580`
/// (`StateID_Start`).
///
/// # Safety
/// `screen` must be live with a valid state object at `+0x20C`.
///
/// # Confidence
/// medium - guard, stores and descriptor are literal; the two flag roles are
/// `// inferred:` from their use in the sibling state handlers.
pub unsafe fn mode_select_execute_state_exit_anime_end_wait(screen: usize) {
    let mode_select = DModeSelect::at(screen);
    if abi_call2!(0x800C_9610, screen + DModeSelect::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        mode_select.set_unk_26d(0);
        mode_select.set_unk_26f(1);
        vmethod1(screen + DModeSelect::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5580));
    }
}


/// Registers the six `dModeSelect_c` state descriptors.
///
/// The states are `StartWait`, `OpenAnimeEndWait`,
/// `ButtonChangeAnimeEndWait`, `SelectWait`, `HitAnimeEndWait` and
/// `ExitAnimeEndWait`. All use the shared state vtable `0x807DA4A8` and the
/// destructor [`destroy_mode_select_state_80623f80`].
///
/// Before the first descriptor the function runs a one-time initialiser guarded
/// by the byte `0x808256F0`, which copies the word at `0x807C6EF0` to
/// `0x80825570` and sets the guard. The first registry node sits at
/// `descriptor - 0x0C`; the other five sit at `descriptor - 0x10`.
///
/// # Original
/// `FUN_80623ab0`, `0x80623AB0`, 1,232 bytes,
/// `work/ghidra/rel-d_basesNP/export/80623ab0_FUN_80623ab0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80825570`/`0x808256F0` once, then builds six 0x30-byte
/// descriptors from `0x80825580` through `0x808256C0`.
///
/// # Safety
/// The REL data and BSS must be writable; run once during boot.
///
/// # Confidence
/// high - all six state strings, the one-time guard and the shared vtable are
/// explicit.
pub unsafe fn register_mode_select_states_80623ab0() {
    // observed: one-time initialiser for the shared word at 0x80825570. The
    // instruction stream copies it with lfs/stfs, so it is a 32-bit float word.
    if platform::read_u8(crate::platform::rel(0x8082_56F0)) == 0 {
        platform::write_u32(crate::platform::rel(0x8082_5570), platform::read_u32(crate::platform::rel(0x807C_6EF0)));
        platform::write_u8(crate::platform::rel(0x8082_56F0), 1);
    }
    register_state_desc(
        crate::platform::rel(0x8082_5580),
        crate::platform::rel(0x807D_A3B0), // dModeSelect_c::StateID_StartWait
        crate::platform::rel(0x807D_A4A8),
        crate::platform::rel(0x807D_A2D8),
        crate::platform::rel(0x8062_3F80),
        crate::platform::rel(0x8082_5574),
    );
    register_state_desc(
        crate::platform::rel(0x8082_55C0),
        crate::platform::rel(0x807D_A3D8), // dModeSelect_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_A4A8),
        crate::platform::rel(0x807D_A2FC),
        crate::platform::rel(0x8062_3F80),
        crate::platform::rel(0x8082_55B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5600),
        crate::platform::rel(0x807D_A400), // dModeSelect_c::StateID_ButtonChangeAnimeEndWait
        crate::platform::rel(0x807D_A4A8),
        crate::platform::rel(0x807D_A320),
        crate::platform::rel(0x8062_3F80),
        crate::platform::rel(0x8082_55F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5640),
        crate::platform::rel(0x807D_A430), // dModeSelect_c::StateID_SelectWait
        crate::platform::rel(0x807D_A4A8),
        crate::platform::rel(0x807D_A344),
        crate::platform::rel(0x8062_3F80),
        crate::platform::rel(0x8082_5630),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5680),
        crate::platform::rel(0x807D_A454), // dModeSelect_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_A4A8),
        crate::platform::rel(0x807D_A368),
        crate::platform::rel(0x8062_3F80),
        crate::platform::rel(0x8082_5670),
    );
    register_state_desc(
        crate::platform::rel(0x8082_56C0),
        crate::platform::rel(0x807D_A480), // dModeSelect_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_A4A8),
        crate::platform::rel(0x807D_A38C),
        crate::platform::rel(0x8062_3F80),
        crate::platform::rel(0x8082_56B0),
    );
}

/// Destroys one registered `dModeSelect_c` state object.
///
/// # Original
/// `FUN_80623f80`, `0x80623F80`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80623f80_FUN_80623f80.c`.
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
pub unsafe fn destroy_mode_select_state_80623f80(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80623a50` at `0x80623A50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80623a50_FUN_80623a50.c`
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
/// - Ghidra: `FUN_80623a50` at `0x80623A50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80623a50_FUN_80623a50.c`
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
pub unsafe fn call_interface_slot_18_80623a50(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80623a80` at `0x80623A80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80623a80_FUN_80623a80.c`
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
/// - Ghidra: `FUN_80623a80` at `0x80623A80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80623a80_FUN_80623a80.c`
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
pub unsafe fn call_interface_slot_c_80623a80(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
