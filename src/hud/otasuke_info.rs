//! `dOtasukeInfo_c`: 25 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DOtasukeInfo};
use crate::game::layouts::LytPane;


/// Constructs the screen whose interface context is `0x808333E0` in place.
///
/// Runs the actor base constructor, installs class vtable `0x8081D660`, builds
/// the layout at `+0x70`, the interface group at `+0x208..+0x21C`, and the NW4R
/// interface wrapper at `+0x220`. The interface vtable is replaced by
/// `0x8081D6B0` and `+0x268` is cleared.
///
/// # Original
/// `FUN_807A8A90`, `0x807A8A90`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a8a90_FUN_807a8a90.c`.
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
/// `+0x70`, `+0x208..+0x220` and `+0x268`.
///
/// # Safety
/// `actor` must point to at least `0x269` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// unknown:`.
pub unsafe fn otasuke_info_construct(actor: usize) -> usize {
    let otasuke_info = DOtasukeInfo::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DOtasukeInfo::OFFSET_VPTR, crate::platform::rel(0x8081_D660));
    abi_call1!(0x800C_8950, actor + DOtasukeInfo::OFFSET_LAYOUT);
    platform::write_u32(otasuke_info.state_mgr_addr() as usize, crate::platform::rel(0x8081_D6E0));
    UiStateMgr::at(actor + DOtasukeInfo::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DOtasukeInfo::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x8081_D710));
    UiStateMgr::at(actor + DOtasukeInfo::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x8081_D728));
    UiStateMgr::at(actor + DOtasukeInfo::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DOtasukeInfo::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DOtasukeInfo::OFFSET_STATE_MGR + 0x18,
        actor + DOtasukeInfo::OFFSET_STATE_MGR + 0x4,
        actor + DOtasukeInfo::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8083_33E0u32)
    );
    otasuke_info.set_unk_268(0);
    platform::write_u32(otasuke_info.state_mgr_addr() as usize, crate::platform::rel(0x8081_D6B0));
    actor
}

/// Frees one `otasukeInfo` sub-object without running its interface release.
///
/// # Original
/// - Ghidra: `FUN_807a8b40` at `0x807A8B40` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8b40_FUN_807a8b40.c`
///
/// # Arguments
/// * `object` - object to free; may be null.
/// * `free` - positive when `0x802B9280` must run.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(object)` when both guards pass.
///
/// # Safety
/// `object` must be zero or a live heap object.
///
/// # Confidence
/// high - the two guards and the single free call are literal; the C prints the
/// free without an argument, matching the `abi_call1!` fixup used elsewhere.
pub unsafe fn free_otasuke_info_when_flagged_807a8b40(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Second instantiation of [`free_otasuke_info_when_flagged_807a8b40`], one byte-compatible template.
///
/// # Original
/// - Ghidra: `FUN_807a8b80` at `0x807A8B80` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8b80_FUN_807a8b80.c`
///
/// # Arguments
/// * `object` - object to free; may be null.
/// * `free` - positive when `0x802B9280` must run.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(object)` when both guards pass.
///
/// # Safety
/// `object` must be zero or a live heap object.
///
/// # Confidence
/// high - the export is identical to [`free_otasuke_info_when_flagged_807a8b40`]; only the address differs.
pub unsafe fn free_otasuke_info_when_flagged_807a8b80(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Releases the interface at `+0x18` and optionally frees the object.
///
/// # Original
/// - Ghidra: `FUN_807a8bc0` at `0x807A8BC0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8bc0_FUN_807a8bc0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Runs `0x8015F9F0(object + 0x18, 0)`, then `0x802B9280(object)` when
/// `free > 0`.
///
/// # Safety
/// `object` must be zero or a live object of at least `0x1C` bytes.
///
/// # Confidence
/// high - the nested guards and both calls are literal; the C prints
/// `param_1 + 0x18 != 0`, which is always true for a non-null object.
pub unsafe fn destroy_interface_then_free_when_flagged_807a8bc0(object: usize, free: i32) -> usize {
    if object != 0 {
        // observed: `param_1 + 0x18 != 0` can only fail for a null object,
        // which the outer guard already excluded.
        abi_call2!(0x8015_F9F0, object + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Second instantiation of [`destroy_interface_then_free_when_flagged_807a8bc0`], one byte-compatible template.
///
/// # Original
/// - Ghidra: `FUN_807a8c20` at `0x807A8C20` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8c20_FUN_807a8c20.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Runs `0x8015F9F0(object + 0x18, 0)`, then `0x802B9280(object)` when
/// `free > 0`.
///
/// # Safety
/// `object` must be zero or a live object of at least `0x1C` bytes.
///
/// # Confidence
/// high - the export is identical to [`destroy_interface_then_free_when_flagged_807a8bc0`]; only the four-byte size
/// difference (alignment padding) separates them.
pub unsafe fn destroy_interface_then_free_when_flagged_807a8c20(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F9F0, object + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Loads the `otasukeInfo` layout and binds its panes and animations.
///
/// The archive is `otasukeInfo/otasukeInfo.arc`; the root layout is
/// `otasukeInfo_18.brlyt`. Seven `inWindow` animations, twelve `A00_inWindow`
/// pane animations, two `P_yesBase_00` panes and six `T_infoS_00` textboxes are
/// bound, the pane handle is stored at `+0x244`, and [`write_otasuke_info_lines_807a9020`] fills the
/// six message slots.
///
/// # Original
/// - Ghidra: `FUN_807a8db0` at `0x807A8DB0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8db0_FUN_807a8db0.c`
///
/// # Arguments
/// * `actor` - help-screen object with the NW4R layout at `+0x70`.
///
/// # Returns
/// `true` when the archive accessor was created, `false` otherwise.
///
/// # Side effects
/// Creates the layout accessor `0x800C8CB0`, loads the `.brlyt` through the
/// layout slot `+0x14`, binds the animations and panes with `0x800C8FB0`,
/// `0x800C90F0`, `0x800C8E40` and `0x800C8EB0`, writes `+0x244`, `+0x248..` and
/// `+0x260..+0x264`.
///
/// # Safety
/// `actor` must be an object whose layout at `+0x70` is constructible, and the
/// course archive must be mounted.
///
/// # Confidence
/// high - every string pointer, count and call is literal; the class name is
/// `// inferred:` from the `otasukeInfo` resource names.
pub unsafe fn load_otasuke_info_layout_807a8db0(actor: usize) -> bool {
    let otasuke_info = DOtasukeInfo::at(actor);
    // observed: `otasukeInfo/otasukeInfo.arc`.
    let loaded = abi_call3!(0x800C_8CB0, actor + DOtasukeInfo::OFFSET_LAYOUT, crate::platform::rel(0x8081_D628u32), 0);
    if loaded != 0 {
        // observed: `otasukeInfo_18.brlyt` through the layout slot +0x14.
        let layout_vtable = otasuke_info.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, actor + DOtasukeInfo::OFFSET_LAYOUT, crate::platform::rel(0x8081_D644u32), 0);
        // observed: the `otasukeInfo_18_inWindow_brlan` set (7 entries).
        abi_call3!(0x800C_8FB0, actor + DOtasukeInfo::OFFSET_LAYOUT, crate::platform::rel(0x8081_D528u32), 7);
        // observed: the `A00_inWindow` pane-animation table (0xC entries).
        abi_call4!(0x800C_90F0, actor + DOtasukeInfo::OFFSET_LAYOUT, crate::platform::rel(0x8081_D578u32), crate::platform::rel(0x807D_06B0u32), 0xC);
        let pane = abi_call1!(0x8000_7220, actor + DOtasukeInfo::OFFSET_LAYOUT);
        otasuke_info.set_root_pane(pane);
        // observed: the two `P_yesBase_00` panes.
        abi_call4!(0x800C_8E40, actor + DOtasukeInfo::OFFSET_LAYOUT, crate::platform::rel(0x8081_D5C8u32), actor + 0x260, 2);
        // observed: the six `T_infoS_00` textboxes.
        abi_call4!(0x800C_8EB0, actor + DOtasukeInfo::OFFSET_LAYOUT, crate::platform::rel(0x8081_D610u32), actor + 0x248, 6);
        crate::platform::in_frame(crate::platform::rel(0x807A_9020u32), || write_otasuke_info_lines_807a9020(actor));
    }
    loaded != 0
}

/// Writes the six info lines for the current mode.
///
/// The mode word `0x8042A204` selects one of three six-word rows in the table
/// at `0x807D06E0`: mode `1` uses row 1, mode `4` uses row 2 and every other
/// value uses row 0. Each row entry is passed to `0x800C9A60` together with the
/// matching textbox handle at `+0x248 + index * 4`.
///
/// # Original
/// - Ghidra: `FUN_807a9020` at `0x807A9020` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9020_FUN_807a9020.c`
///
/// # Arguments
/// * `actor` - help-screen object; the six textbox handles start at `+0x248`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800CDC60` once for the message id and `0x800C9A60` six times.
///
/// # Safety
/// All six handles at `+0x248..+0x25C` must be live textboxes and the table
/// rows must be in range.
///
/// # Confidence
/// high - the selector arithmetic, the row stride and the six stores are
/// literal; the meaning of the mode word is `// inferred:` from
/// `docs/COVERAGE_WAVE5_PLAYER.md`.
pub unsafe fn write_otasuke_info_lines_807a9020(actor: usize) {
    // unknown: 0x800CDC60 returns the message id used by all six lines.
    let message = call0_ret(0x800C_DC60);

    let mode = platform::read_i32(0x8042_A204);
    let selector = if mode == 1 {
        1
    } else if mode == 4 {
        2
    } else {
        0
    };

    let mut textbox = actor + 0x248;
    // observed: `&DAT_807d06e0 + selector * 0x18` on an `undefined4 *` is a
    // byte offset of `selector * 0x60`.
    let mut entry = crate::platform::rel(0x807D_06E0) + selector * 0x60;
    for _ in 0..6 {
        abi_call5!(
            0x800C_9A60,
            platform::read_u32(textbox),
            message,
            1,
            platform::read_u32(entry),
            0
        );
        textbox += 4;
        entry += 4;
    }
}

/// Marks the pause controller as paused and enters descriptor `0x80833560`.
///
/// # Original
/// - Ghidra: `FUN_807a90e0` at `0x807A90E0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a90e0_FUN_807a90e0.c`
///
/// # Arguments
/// * `actor` - help-screen object; interface object at `+0x208`, flag
///   `+0x26C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801020F0`, sets the pause-controller byte `0x80429FD8 + 0x1C` and
/// the flag `+0x26C`, then dispatches descriptor `0x80833560` through slot
/// `+0x18` of `+0x208`.
///
/// # Safety
/// The interface object at `+0x208` must be constructed and its vtable valid.
///
/// # Confidence
/// medium - every call and store is literal; the pause-controller identity of
/// `0x80429FD8` is `// inferred:` from `docs/COVERAGE_WAVE16_ENGINE.md`.
pub unsafe fn enter_otasuke_info_pause_state_807a90e0(actor: usize) {
    let otasuke_info = DOtasukeInfo::at(actor);
    // unknown: 0x801020F0 is the shared pause/close prelude.
    platform::call0(0x8010_20F0);
    platform::write_u8(platform::read_u32(0x8042_9FD8) as usize + 0x1C, 1);
    otasuke_info.set_unk_26c(1);
    vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_3560));
}

/// Copies the colour constant into the fade record and starts the window fade.
///
/// # Original
/// - Ghidra: `FUN_807a9150` at `0x807A9150` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9150_FUN_807a9150.c`
///
/// # Arguments
/// * `actor` - help-screen object; interface object at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches descriptor `0x808335A0`, copies the word at `0x80315B90` and the
/// top byte of `0x80315B94` into the record at `0x80373D60..0x80373D64`, fills
/// the flags `0x80373D65..0x80373D6B` with `0xFF, 0, 1, 1` and the word at
/// `0x80315B9C` into `0x80373D6C`, then calls `0x80102260(6, 0, 2, 1)`.
///
/// # Safety
/// The source constants and the fade record must be readable/writable.
///
/// # Confidence
/// medium - every copy is literal; the record layout is `// inferred:` to be a
/// colour-plus-fade descriptor because of the `0x80102260` call.
pub unsafe fn start_otasuke_info_fade_807a9150(actor: usize) {
    vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_35A0));

    let colour = platform::read_u32(0x8031_5B90);
    let alpha = (platform::read_u32(0x8031_5B94) >> 24) as u8;
    platform::write_u32(0x8037_3D60, colour);
    platform::write_u8(0x8037_3D64, alpha);
    platform::write_u8(0x8037_3D65, 0xFF);
    platform::write_u8(0x8037_3D66, 0);
    platform::write_u8(0x8037_3D67, 1);
    platform::write_u32(0x8037_3D68, 1);
    platform::write_u32(0x8037_3D6C, platform::read_u32(0x8031_5B9C));
    // unknown: 0x80102260 starts the window fade (type 6, 2, flag 1).
    abi_call4!(0x8010_2260, 6, 0, 2, 1);
}

/// Resets the layout, starts three window animations and enters descriptor
/// `0x80833420`.
///
/// # Original
/// - Ghidra: `FUN_807a9220` at `0x807A9220` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9220_FUN_807a9220.c`
///
/// # Arguments
/// * `actor` - help-screen object; layout at `+0x70`, pane `+0x244`, interface
///   at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500`, starts animations `1`, `2` and `0` with `0x800C92F0`,
/// sets the pane's visible bit (`+0xBB |= 1`), and dispatches descriptor
/// `0x80833420`.
///
/// # Safety
/// The layout and the pane handle must be live.
///
/// # Confidence
/// high - all four calls, the three animation ids and the bit set are literal.
pub unsafe fn otasuke_info_execute_state_initial(actor: usize) {
    let otasuke_info = DOtasukeInfo::at(actor);
    abi_call1!(0x800C_9500, actor + DOtasukeInfo::OFFSET_LAYOUT);
    abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 1, 0);
    abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 2, 0);
    abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 0, 0);

    // observed: `*(int *)(param_1 + 0x244)` is the `T_infoS_00` pane handle.
    let pane = otasuke_info.root_pane() as usize;
    LytPane::at(pane).set_flags_bb((LytPane::at(pane).flags_bb() & 0xFE) | 1);
    vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_3420));
}

/// Clears the toggle flag and enters descriptor `0x80833460` when the window
/// animation finished.
///
/// # Original
/// - Ghidra: `FUN_807a9310` at `0x807A9310` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9310_FUN_807a9310.c`
///
/// # Arguments
/// * `actor` - help-screen object; layout at `+0x70`, toggle `+0x26A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9640` reports the animation finished, clears `+0x26A`, starts
/// animation `4` and dispatches descriptor `0x80833460`.
///
/// # Safety
/// The layout at `+0x70` must be constructed.
///
/// # Confidence
/// high - the call, the guard, the animation id and the descriptor are literal.
pub unsafe fn otasuke_info_execute_state_open_anime_end_wait(actor: usize) {
    let otasuke_info = DOtasukeInfo::at(actor);
    if abi_call1!(0x800C_9640, actor + DOtasukeInfo::OFFSET_LAYOUT) == 0 {
        otasuke_info.set_page_latch(0);
        abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 4, 0);
        vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_3460));
    }
}

/// Enters descriptor `0x808334A0` when the current animation reached its end.
///
/// # Original
/// - Ghidra: `FUN_807a93a0` at `0x807A93A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a93a0_FUN_807a93a0.c`
///
/// # Arguments
/// * `actor` - help-screen object; layout at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9610(layout, -1)`; when it returns zero, dispatches descriptor
/// `0x808334A0`.
///
/// # Safety
/// The layout at `+0x70` must be constructed.
///
/// # Confidence
/// high - the call, the `-1` argument and the descriptor are literal.
pub unsafe fn otasuke_info_execute_state_first_button_change_anime_end_wait(actor: usize) {
    if abi_call2!(0x800C_9610, actor + DOtasukeInfo::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_34A0));
    }
}

/// Toggles the info page, or confirms/backs out, from the pad and mode.
///
/// The body is the input dispatcher of the help screen: button `4` opens the
/// second page, button `8` returns to the first, the `0x900` virtual opens the
/// "special" path and `0x800B53A0(0)` confirms. Mode `1` also marks the pause
/// controller as paused before leaving.
///
/// # Original
/// - Ghidra: `FUN_807a9420` at `0x807A9420` (388 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9420_FUN_807a9420.c`
///
/// # Arguments
/// * `actor` - help-screen object; page latch `+0x26A`, close latch `+0x26B`,
///   interface object `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x26A`, `0x80429FD8 + 0x1C`, and dispatches one of the
/// descriptors `0x808334E0`, `0x80833520`, `0x80833560`.
///
/// # Safety
/// The pad table `0x80429F50`, the mode word `0x8042A204` and the interface
/// object `+0x208` must be valid.
///
/// # Confidence
/// medium - every guard, id and descriptor is literal; the roles of
/// `0x800B63A0`'s button ids and of the `0x900` virtual are `// unknown:`.
pub unsafe fn otasuke_info_execute_state_select(actor: usize) {
    let otasuke_info = DOtasukeInfo::at(actor);
    if otasuke_info.unk_26b() != 0 {
        return;
    }

    if otasuke_info.page_latch() == 0 {
        // observed: first pad record `0x80429F50[0] + 4`, button 4.
        if abi_call2!(0x800B_63A0, platform::read_u32(platform::read_u32(0x8042_9F50) as usize + 4), 4) != 0 {
            otasuke_info.set_page_latch(1);
            vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_34E0));
            return;
        }
    } else if abi_call2!(0x800B_63A0, platform::read_u32(platform::read_u32(0x8042_9F50) as usize + 4), 8) != 0 {
        otasuke_info.set_page_latch(0);
        vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_34E0));
        return;
    }

    // unknown: the virtual at 0x80377C88 slot +0x20 with id 0x900 reports the
    // "special" state.
    let special = vmethod1(platform::read_u32(0x8037_7C88) as usize, 0x20, 0x900);
    if special == 0 {
        if abi_call1!(0x800B_53A0, 0) != 0 {
            otasuke_info.set_page_latch(0);
            if platform::read_i32(0x8042_A204) == 1 {
                platform::write_u8(platform::read_u32(0x8042_9FD8) as usize + 0x1C, 1);
            }
            vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_3560));
        }
        return;
    }

    if otasuke_info.page_latch() != 0
        && platform::read_i32(0x8042_A204) == 0
        && (platform::read_u32(0x8042_9F80) & 4) == 0
    {
        return;
    }
    vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_3520));
}

/// Starts the page/window animations for the current page and plays cue `0x78`.
///
/// # Original
/// - Ghidra: `FUN_807a95c0` at `0x807A95C0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a95c0_FUN_807a95c0.c`
///
/// # Arguments
/// * `actor` - help-screen object; layout at `+0x70`, page latch `+0x26A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays sound `0x78` through `0x80195380`, resets the layout with
/// `0x800C9500`, then starts animations `9`/`4` for page 0 and `3`/`10` for
/// page 1.
///
/// # Safety
/// The sound manager `0x8042A488` and the layout at `+0x70` must be live.
///
/// # Confidence
/// high - the cue, the four animation ids and the two branches are literal.
pub unsafe fn otasuke_info_initialize_state_button_change_anime_end_wait(actor: usize) {
    let otasuke_info = DOtasukeInfo::at(actor);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x78, 1);
    abi_call1!(0x800C_9500, actor + DOtasukeInfo::OFFSET_LAYOUT);
    if otasuke_info.page_latch() == 0 {
        abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 9, 0);
        abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 4, 0);
    } else {
        abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 3, 0);
        abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 0xA, 0);
    }
}

/// Enters descriptor `0x808334A0` when the current animation reached its end.
///
/// # Original
/// - Ghidra: `FUN_807a9660` at `0x807A9660` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9660_FUN_807a9660.c`
///
/// # Arguments
/// * `actor` - help-screen object; layout at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9640(layout)`; when it returns zero, dispatches descriptor
/// `0x808334A0`.
///
/// # Safety
/// The layout at `+0x70` must be constructed.
///
/// # Confidence
/// high - the call, the guard and the descriptor are literal.
pub unsafe fn otasuke_info_execute_state_button_change_anime_end_wait(actor: usize) {
    if abi_call1!(0x800C_9640, actor + DOtasukeInfo::OFFSET_LAYOUT) == 0 {
        vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_34A0));
    }
}

/// Plays the page animation for the current page and cue `0x79`.
///
/// # Original
/// - Ghidra: `FUN_807a96d0` at `0x807A96D0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a96d0_FUN_807a96d0.c`
///
/// # Arguments
/// * `actor` - help-screen object; layout at `+0x70`, page latch `+0x26A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animation `8` for page 0 and `7` for page 1, then plays cue `0x79`.
///
/// # Safety
/// The sound manager `0x8042A488` and the layout must be live.
///
/// # Confidence
/// high - both animation ids and the cue are literal.
pub unsafe fn otasuke_info_initialize_state_hit_anime_end_wait(actor: usize) {
    let otasuke_info = DOtasukeInfo::at(actor);
    if otasuke_info.page_latch() == 0 {
        abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 8, 0);
    } else {
        abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 7, 0);
    }
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
}

/// Leaves the window and routes the exit by mode and page.
///
/// # Original
/// - Ghidra: `FUN_807a9730` at `0x807A9730` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9730_FUN_807a9730.c`
///
/// # Arguments
/// * `actor` - help-screen object; close latch `+0x26C`, page latch `+0x26A`,
///   exit latch `+0x26D`, interface object `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only after `0x800C9610(layout, -1)` returns zero: clears `+0x26C`; for page
/// 0 sets the pause-controller byte when mode is `1` and dispatches
/// `0x80833560`; for page 1 mode `1` calls [`enter_otasuke_info_pause_state_807a90e0`], mode `0` calls
/// [`start_otasuke_info_fade_807a9150`], and mode `4` calls `0x801018C0`, clears `+0x26D` and
/// dispatches `0x808335A0`.
///
/// # Safety
/// The layout, the interface object and the mode word must be valid.
///
/// # Confidence
/// high - every guard, callee and descriptor is literal; the pause-controller
/// field at `0x80429FD8 + 0x1C` is `// inferred:` from
/// `docs/COVERAGE_WAVE16_ENGINE.md`.
pub unsafe fn otasuke_info_execute_state_hit_anime_end_wait(actor: usize) {
    let otasuke_info = DOtasukeInfo::at(actor);
    if abi_call2!(0x800C_9610, actor + DOtasukeInfo::OFFSET_LAYOUT, 0xFFFF_FFFF) != 0 {
        return;
    }

    otasuke_info.set_unk_26c(0);
    if otasuke_info.page_latch() == 0 {
        if platform::read_i32(0x8042_A204) == 1 {
            platform::write_u8(platform::read_u32(0x8042_9FD8) as usize + 0x1C, 1);
        }
        vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_3560));
        return;
    }

    let mode = platform::read_i32(0x8042_A204);
    if mode == 1 {
        crate::platform::in_frame(crate::platform::rel(0x807A_90E0u32), || enter_otasuke_info_pause_state_807a90e0(actor));
    } else if mode == 0 {
        crate::platform::in_frame(crate::platform::rel(0x807A_9150u32), || start_otasuke_info_fade_807a9150(actor));
    } else if mode == 4 {
        // unknown: 0x801018C0 is the mode-4 exit prelude.
        platform::call0(0x8010_18C0);
        otasuke_info.set_exit_latch(0);
        vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_35A0));
    }
}

/// Starts animation `0xB` and plays the closing cue `0x7A`.
///
/// # Original
/// - Ghidra: `FUN_807a9840` at `0x807A9840` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9840_FUN_807a9840.c`
///
/// # Arguments
/// * `actor` - help-screen object; layout at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500`, starts animation `0xB` and plays cue `0x7A`.
///
/// # Safety
/// The sound manager `0x8042A488` and the layout must be live.
///
/// # Confidence
/// high - the animation id, the cue and the two calls are literal.
pub unsafe fn otasuke_info_initialize_state_clouse_anime_end_wait(actor: usize) {
    abi_call1!(0x800C_9500, actor + DOtasukeInfo::OFFSET_LAYOUT);
    abi_call3!(0x800C_92F0, actor + DOtasukeInfo::OFFSET_LAYOUT, 0xB, 0);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7A, 1);
}

/// Restores the previous screen when the closing animation finished.
///
/// # Original
/// - Ghidra: `FUN_807a98a0` at `0x807A98A0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a98a0_FUN_807a98a0.c`
///
/// # Arguments
/// * `actor` - help-screen object; closing latch `+0x269`, pane `+0x244`,
///   retain latch `+0x26C`, interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// After `0x800C9610(layout, -1)` returns zero: clears `+0x269` and the pane's
/// visible bit, dispatches descriptor `0x808333E0`, calls
/// `0x8010C780(0x8042A2C8, 0)`; when `+0x26C` is set it re-runs
/// [`write_otasuke_info_lines_807a9020`] and `0x80159D20(0x8042A328)`; in mode `4` it calls
/// [`clear_global_80429fe0_807a9960`].
///
/// # Safety
/// The layout, the pane handle and the two main.dol managers must be live.
///
/// # Confidence
/// medium - every call, guard and store is literal; the two manager roles are
/// `// inferred:` from the addresses.
pub unsafe fn otasuke_info_execute_state_clouse_anime_end_wait(actor: usize) {
    let otasuke_info = DOtasukeInfo::at(actor);
    if abi_call2!(0x800C_9610, actor + DOtasukeInfo::OFFSET_LAYOUT, 0xFFFF_FFFF) != 0 {
        return;
    }

    otasuke_info.set_unk_269(0);
    let pane = otasuke_info.root_pane() as usize;
    LytPane::at(pane).set_flags_bb(LytPane::at(pane).flags_bb() & 0xFE);
    vmethod1(actor + DOtasukeInfo::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_33E0));
    // unknown: 0x8010C780 releases the window holder at 0x8042A2C8.
    abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);

    if otasuke_info.unk_26c() != 0 {
        crate::platform::in_frame(crate::platform::rel(0x807A_9020u32), || write_otasuke_info_lines_807a9020(actor));
        abi_call1!(0x8015_9D20, platform::read_u32(0x8042_A328));
    }
    if platform::read_i32(0x8042_A204) == 4 {
        clear_global_80429fe0_807a9960();
    }
}

/// Clears the global "returning" word `0x80429FE0`.
///
/// # Original
/// - Ghidra: `FUN_807a9960` at `0x807A9960` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9960_FUN_807a9960.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `0x80429FE0`.
///
/// # Safety
/// None; the address is a writable BSS word.
///
/// # Confidence
/// high - a single word store; the role of the global is `// unknown:`.
pub unsafe fn clear_global_80429fe0_807a9960() {
    platform::write_u8(0x8042_9FE0, 0);
}

/// Clears the exit latch and releases the driver in mode `0`.
///
/// # Original
/// - Ghidra: `FUN_807a9970` at `0x807A9970` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9970_FUN_807a9970.c`
///
/// # Arguments
/// * `actor` - help-screen object; exit latch `+0x26D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// In mode `0` calls `0x8019CC70(0x8042A4A8)`, then clears `+0x26D`.
///
/// # Safety
/// The driver pointer `0x8042A4A8` must be live when the mode is `0`.
///
/// # Confidence
/// high - the guard, the call and the store are literal.
pub unsafe fn otasuke_info_finalize_state_clouse_anime_end_wait(actor: usize) {
    let otasuke_info = DOtasukeInfo::at(actor);
    if platform::read_i32(0x8042_A204) == 0 {
        // unknown: 0x8019CC70 releases the mode-0 driver.
        abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
    }
    otasuke_info.set_exit_latch(0);
}


/// Registers the eight `dOtasukeInfo_c` state descriptors.
///
/// The Otasuke-info panel uses `Initial`, the open and button-change
/// animations, `Select`, the hit and close animations and the Otehon-
/// course exit (`Clouse` is the original spelling). All use the shared
/// state vtable `0x8081DA38` and the destructor [`destroy_otasuke_info_state_807aa1f0`].
///
/// # Original
/// `FUN_807a9bc0`, `0x807A9BC0`, 1,576 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a9bc0_FUN_807a9bc0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 8 0x30-byte descriptors from `0x808333E0` through
/// `0x808335A0` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - all eight state strings, the parameter blocks and the
/// shared vtable are explicit.
pub unsafe fn register_otasuke_info_states_807a9bc0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8083_33E0),
        crate::platform::rel(0x8081_D8E0), // dOtasukeInfo_c::StateID_Initial
        crate::platform::rel(0x8081_DA38),
        crate::platform::rel(0x8081_D7C0),
        crate::platform::rel(0x807A_A1F0),
        crate::platform::rel(0x8083_33D0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3420),
        crate::platform::rel(0x8081_D900), // dOtasukeInfo_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x8081_DA38),
        crate::platform::rel(0x8081_D7E4),
        crate::platform::rel(0x807A_A1F0),
        crate::platform::rel(0x8083_3410),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3460),
        crate::platform::rel(0x8081_D92C), // dOtasukeInfo_c::StateID_FirstButtonChangeAnimeEndWait
        crate::platform::rel(0x8081_DA38),
        crate::platform::rel(0x8081_D808),
        crate::platform::rel(0x807A_A1F0),
        crate::platform::rel(0x8083_3450),
    );
    register_state_desc(
        crate::platform::rel(0x8083_34A0),
        crate::platform::rel(0x8081_D964), // dOtasukeInfo_c::StateID_Select
        crate::platform::rel(0x8081_DA38),
        crate::platform::rel(0x8081_D82C),
        crate::platform::rel(0x807A_A1F0),
        crate::platform::rel(0x8083_3490),
    );
    register_state_desc(
        crate::platform::rel(0x8083_34E0),
        crate::platform::rel(0x8081_D984), // dOtasukeInfo_c::StateID_ButtonChangeAnimeEndWait
        crate::platform::rel(0x8081_DA38),
        crate::platform::rel(0x8081_D850),
        crate::platform::rel(0x807A_A1F0),
        crate::platform::rel(0x8083_34D0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3520),
        crate::platform::rel(0x8081_D9B8), // dOtasukeInfo_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x8081_DA38),
        crate::platform::rel(0x8081_D874),
        crate::platform::rel(0x807A_A1F0),
        crate::platform::rel(0x8083_3510),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3560),
        crate::platform::rel(0x8081_D9E0), // dOtasukeInfo_c::StateID_ClouseAnimeEndWait
        crate::platform::rel(0x8081_DA38),
        crate::platform::rel(0x8081_D898),
        crate::platform::rel(0x807A_A1F0),
        crate::platform::rel(0x8083_3550),
    );
    register_state_desc(
        crate::platform::rel(0x8083_35A0),
        crate::platform::rel(0x8081_DA0C), // dOtasukeInfo_c::StateID_OtehonCourseOutWait
        crate::platform::rel(0x8081_DA38),
        crate::platform::rel(0x8081_D8BC),
        crate::platform::rel(0x807A_A1F0),
        crate::platform::rel(0x8083_3590),
    );
}

/// Destroys one registered `dOtasukeInfo_c` state object.
///
/// # Original
/// `FUN_807aa1f0`, `0x807AA1F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807aa1f0_FUN_807aa1f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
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
pub unsafe fn destroy_otasuke_info_state_807aa1f0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_807a9b60` at `0x807A9B60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9b60_FUN_807a9b60.c`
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
/// - Ghidra: `FUN_807a9b60` at `0x807A9B60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9b60_FUN_807a9b60.c`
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
pub unsafe fn call_interface_slot_18_807a9b60(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807a9b90` at `0x807A9B90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9b90_FUN_807a9b90.c`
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
/// - Ghidra: `FUN_807a9b90` at `0x807A9B90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a9b90_FUN_807a9b90.c`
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
pub unsafe fn call_interface_slot_c_807a9b90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
