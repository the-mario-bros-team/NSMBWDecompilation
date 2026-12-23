//! `dCourseSelectMenu_c`: the pause-style menu of the course select screen, 21
//! functions.
//!
//! Start at [`d_course_select_menu_ctor`] (its first function). The fields are typed by the
//! [`DCourseSelectMenu`] view of guest memory
//! (`layouts/worldmap/dCourseSelectMenu_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::Obj80429F50;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::{CourseSelectMenuUnk244, DCourseSelectMenu, RecDCourseSelectMenuExecuteStatePauseDispPad};
use super::engine::*;

/// Data table at `0x807C_69C0`, indexed by `setup_menu_select_cursor_8060d6f0`.
const TBL_807C69C0: usize = 0x807C_69C0;

/// `"corseSelectMenu/corseSelectMenu.arc"`
const STR_CORSESELECTMENU_CORSESELECTMENU_ARC: usize = 0x807D_3F14;
/// `"corseSelectMenu_11.brlyt"`
const STR_CORSESELECTMENU_11_BRLYT: usize = 0x807D_3F38;
/// `"dCourseSelectMenu_c::StateID_InitWait"`
const STR_DCOURSESELECTMENU_C_STATEID_INITWAIT: usize = 0x807D_4190;
/// `"dCourseSelectMenu_c::StateID_OpenAnimeEndWait"`
const STR_DCOURSESELECTMENU_C_STATEID_OPENANIMEENDWAIT: usize = 0x807D_41B8;
/// `"dCourseSelectMenu_c::StateID_ButtonChangeAnimeEndWait"`
const STR_DCOURSESELECTMENU_C_STATEID_BUTTONCHANGEANIMEENDWAIT: usize = 0x807D_41E8;
/// `"dCourseSelectMenu_c::StateID_PauseDisp"`
const STR_DCOURSESELECTMENU_C_STATEID_PAUSEDISP: usize = 0x807D_4220;
/// `"dCourseSelectMenu_c::StateID_HitAnimeEndWait"`
const STR_DCOURSESELECTMENU_C_STATEID_HITANIMEENDWAIT: usize = 0x807D_4248;
/// `"dCourseSelectMenu_c::StateID_ClouseAnimeEndWait"`
const STR_DCOURSESELECTMENU_C_STATEID_CLOUSEANIMEENDWAIT: usize = 0x807D_4278;
/// `dCourseSelectMenu_c`'s vtable.
const VTABLE: u32 = 0x807D_3F58;


/// Constructs a `dCourseClear_c` screen object in place.
///
/// Runs the shared base constructor `0x8006C420`, installs the class vtable
/// `0x807D3F58` at `+0x60`, builds the NW4R layout/interface sub-objects, and
/// finally replaces the interface vtable at `+0x208` with `0x807D3FA8`.
///
/// # Original
/// `FUN_8060d100`, `0x8060D100`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060d100_FUN_8060d100.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable object storage; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes vtables at `+0x60`/`+0x208`, initialises sub-objects at `+0x70` and
/// `+0x220`, and clears the byte flag at `+0x270`.
///
/// # Safety
/// `actor` must point to the full writable object.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dCourseClear_c` state table and its vtable family.
pub unsafe fn d_course_select_menu_ctor(actor: usize) -> usize {
    let menu = DCourseSelectMenu::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(D_BASE_CT, actor);
    platform::write_u32(actor + DCourseSelectMenu::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(LYT_BASE_CT, menu.layout().addr());
    menu.set_unk_208(crate::platform::rel(0x807D_3FD8));
    menu.set_unk_20c(crate::platform::rel(0x807D_1018));
    menu.set_unk_210(crate::platform::rel(0x807D_4008));
    menu.set_unk_214(crate::platform::rel(0x807D_4020));
    menu.set_unk_218(actor as u32);
    menu.set_unk_21c(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        S_STATE_METHOD_USR_FI_CT,
        actor + 0x220,
        actor + 0x20C,
        actor + 0x210,
        crate::platform::rel(0x8082_36D0u32)
    );
    menu.set_unk_270(0);
    menu.set_unk_208(crate::platform::rel(0x807D_3FA8));
    actor
}

// ---------------------------------------------------------------------------
// Wave 62: `dCourseSelectMenu_c`, `dCourseTimeUp_c` and `dDateFile_c` tails
// ---------------------------------------------------------------------------
//
// These three course/menu screens already have their state tables, registered
// destructors and in-place constructors from waves 12-14. The bodies below are
// the remaining member functions of the same three objects: the loader that
// binds each screen's `.arc`/`.brlyt`/`.brlan` resources, the pane and
// animation reset helpers, and the per-frame transition writers. All three use
// the same NW4R layout API (`0x800C8CB0` opens a layout, `0x800C93D0` selects a
// pane animation, `0x800C92F0` sets the frame); only the offsets and the
// registered event pointers differ.

/// Destroys one `dCourseSelectMenu_c` helper element and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8060d1b0` at `0x8060D1B0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d1b0_FUN_8060d1b0.c`
///
/// # Arguments
/// * `element` - the element to release; may be null.
/// * `free` - when positive, the storage is released through `0x802B9280`.
///
/// # Returns
/// `element`, so the caller can chain the result.
///
/// # Side effects
/// Calls `0x802B9280(element)` when both guards hold.
///
/// # Safety
/// `element` must be null or a live heap allocation.
///
/// # Confidence
/// medium - the two guards and the return are literal; Ghidra prints the
/// release call without its argument, and the sibling `0x8060E390` export
/// passes the element in `r3`.
pub unsafe fn destroy_menu_element_8060d1b0(element: usize, free: i32) -> usize {
    if element != 0 && free > 0 {
        // observed: the export prints `func_0x802b9280()`; the element is in r3.
        abi_call1!(0x802B_9280, element);
    }
    element
}

/// Destroys one `dCourseSelectMenu_c` helper element and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8060d1f0` at `0x8060D1F0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d1f0_FUN_8060d1f0.c`
///
/// # Arguments
/// * `element` - the element to release; may be null.
/// * `free` - when positive, the storage is released through `0x802B9280`.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Calls `0x802B9280(element)` when both guards hold.
///
/// # Safety
/// `element` must be null or a live heap allocation.
///
/// # Confidence
/// medium - same literal shape as `destroy_menu_element_8060d1b0`; the release argument is
/// restored from the sibling export.
pub unsafe fn destroy_menu_element_8060d1f0(element: usize, free: i32) -> usize {
    if element != 0 && free > 0 {
        // observed: the export prints `func_0x802b9280()`; the element is in r3.
        abi_call1!(0x802B_9280, element);
    }
    element
}

/// Destroys one `dCourseSelectMenu_c` helper element with its `+0x18` part.
///
/// # Original
/// - Ghidra: `FUN_8060d230` at `0x8060D230` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d230_FUN_8060d230.c`
///
/// # Arguments
/// * `element` - the element to release; may be null.
/// * `free` - when positive, the storage is released through `0x802B9280`.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Tears down the sub-object at `+0x18` through `0x8015F9F0` and optionally
/// frees the element.
///
/// # Safety
/// `element` must be null or a live heap allocation.
///
/// # Confidence
/// medium - the teardown call and the guards are literal; the release argument
/// is restored from the sibling export.
pub unsafe fn destroy_menu_element_with_part_8060d230(element: usize, free: i32) -> usize {
    if element != 0 {
        // observed: the `element + 0x18 != 0` test can never fail; kept literal.
        if element + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, element + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Destroys one `dCourseSelectMenu_c` helper element with its `+0x18` part.
///
/// # Original
/// - Ghidra: `FUN_8060d290` at `0x8060D290` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d290_FUN_8060d290.c`
///
/// # Arguments
/// * `element` - the element to release; may be null.
/// * `free` - when positive, the storage is released through `0x802B9280`.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Tears down the sub-object at `+0x18` through `0x8015F9F0` and optionally
/// frees the element.
///
/// # Safety
/// `element` must be null or a live heap allocation.
///
/// # Confidence
/// medium - same literal shape as `destroy_menu_element_with_part_8060d230`; the release argument is
/// restored from the sibling export.
pub unsafe fn destroy_menu_element_with_part_8060d290(element: usize, free: i32) -> usize {
    if element != 0 {
        // observed: the `element + 0x18 != 0` test can never fail; kept literal.
        if element + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, element + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Loads the `corseSelectMenu_11.brlyt` layout for `dCourseSelectMenu_c`.
///
/// Binds the window animation, the `A00_Window` pane animation, the
/// `P_SBBase_01` pane handle, and the `T_corseSelectS03`/`T_corseSelectS01`
/// text panes.
///
/// # Original
/// - Ghidra: `FUN_8060d4f0` at `0x8060D4F0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d4f0_FUN_8060d4f0.c`
///
/// # Arguments
/// * `actor` - the course-select menu; layout object `+0x70`, interface
///   vtable `+0x78`, pane handles `+0x244..+0x260`.
///
/// # Returns
/// `true` when the layout archive was opened, `false` otherwise.
///
/// # Side effects
/// Opens the layout, plays the opening animation, writes the pane/animation
/// handles and plays the `T_corseSelectS01` group animation.
///
/// # Safety
/// `actor` must point to a live screen and the NW4R layout API must be ready.
///
/// # Confidence
/// high - the archive name, layout name, pane names and every id are literal.
pub unsafe fn d_course_select_menu_create_layout(actor: usize) -> bool {
    let menu = DCourseSelectMenu::at(actor);
    let loaded = abi_call3!(LYT_BASE_READ_RESOURCE, menu.layout().addr(), crate::platform::rel(STR_CORSESELECTMENU_CORSESELECTMENU_ARC), 0);
    if loaded != 0 {
        // observed: the vtable word is at +0x78 while `this` is +0x70.
        let vtable = menu.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, menu.layout().addr(), crate::platform::rel(STR_CORSESELECTMENU_11_BRLYT), 0);
        // unknown: 0x800C8FB0 binds a layout animation resource.
        abi_call3!(LYT_BASE_ANIME_RES_REGISTER, menu.layout().addr(), crate::platform::rel(0x807D_3D44u32), 7);
        // unknown: 0x800C90F0 binds an animation group; 0x807C6958 is shared.
        abi_call4!(LYT_BASE_GROUP_REGISTER, menu.layout().addr(), crate::platform::rel(0x807D_3D9Cu32), crate::platform::rel(0x807C_6958u32), 0x13);
        // unknown: 0x80007220 reads the current animation id.
        let animation = abi_call1!(MULTI_GET_ROOT_PANE, menu.layout().addr());
        menu.set_unk_244(animation);
        // unknown: 0x800C8E40 binds the `P_SBBase_01` pane handle.
        abi_call4!(LYT_BASE_P_PANE_REGISTER, menu.layout().addr(), crate::platform::rel(0x807D_3E30u32), actor + 0x248, 6);
        // unknown: 0x800C8EB0 binds the `T_corseSelectS03` text pane.
        abi_call4!(LYT_BASE_T_PANE_REGISTER, menu.layout().addr(), crate::platform::rel(0x807D_3E70u32), actor + 0x260, 2);
        // unknown: 0x800C8F20 binds the `T_corseSelectS01` text group.
        abi_call5!(LYT_BASE_T_PANE_NAME_REGISTER, menu.layout().addr(), crate::platform::rel(0x807D_3EF8u32), crate::platform::rel(0x807C_69A4u32), 2, 7);
    }
    loaded != 0
}

/// Reports whether a course-select input is available this frame.
///
/// # Original
/// - Ghidra: `FUN_8060d5e0` at `0x8060D5E0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d5e0_FUN_8060d5e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when no tracked input is pending, `0` otherwise.
///
/// # Side effects
/// Reads the scene state and the controller/button record.
///
/// # Safety
/// The scene and controller managers must be live.
///
/// # Confidence
/// medium - the two-call shape and the `countLeadingZeros >> 5` fold are
/// literal; the exact meaning of `0x800B3B50` is `// inferred:` from its use in
/// `display.rs` (a controller/button query).
pub unsafe fn check_menu_pre_execute_allowed_8060d5e0(this: u32) -> u32 {
    if crate::platform::call1(D_BASE_PRE_EXECUTE, this) == 0 {
        return 0;
    }
    // unknown: 0x800B3B50 queries a controller record; -1 scans every pad.
    let value = abi_call1!(D_GAME_COM_IS_GAME_STOP, 0xFFFF_FFFF);
    // observed: countLeadingZeros(value) >> 5 is 1 only when value == 0.
    if value == 0 {
        1
    } else {
        0
    }
}

/// Closes the course-select menu when its exit flag is set.
///
/// # Original
/// - Ghidra: `FUN_8060d620` at `0x8060D620` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d620_FUN_8060d620.c`
///
/// # Arguments
/// * `actor` - the course-select menu; exit flag byte `+0x271`, layout
///   `+0x70`, interface vtable `+0x208`.
///
/// # Returns
/// `1` always.
///
/// # Side effects
/// Calls the `+0x10` virtual on the interface, resets the layout through
/// `0x800C9560`, then calls the layout vtable's `+0x10` virtual.
///
/// # Safety
/// `actor` and both interface objects must be live.
///
/// # Confidence
/// medium - the guard and all three calls are literal; the two virtual slots
/// are identified only by offset.
pub unsafe fn update_menu_when_flag_set_8060d620(actor: usize) -> u32 {
    let menu = DCourseSelectMenu::at(actor);
    if menu.unk_271() != 0 {
        // observed: the interface slot +0x10 takes only its receiver.
        vmethod0(actor + 0x208, 0x10);
        // unknown: 0x800C9560 resets the layout's animation state.
        abi_call1!(LYT_BASE_ANIME_PLAY, menu.layout().addr());
        let vtable = menu.layout().sub_vtable() as usize;
        abi_call1!(platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_COPY_TRANSLATED_MATRIX) as usize, menu.layout().addr());
    }
    1
}

/// Rebuilds the course-select menu panes after a selection change.
///
/// # Original
/// - Ghidra: `FUN_8060d740` at `0x8060D740` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d740_FUN_8060d740.c`
///
/// # Arguments
/// * `actor` - the course-select menu; layout `+0x70`, interface `+0x208`,
///   window pane handle `+0x244`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops panes `2..6`, clears frame `0`, clears the `+0x272` byte, enables the
/// window pane's visible bit at `+0xBB`, and posts event `0x80823710`.
///
/// # Safety
/// `actor` and the pane handle must be live.
///
/// # Confidence
/// high - the loop bounds, frame write, bit change and event are literal.
pub unsafe fn d_course_select_menu_execute_state_init_wait(actor: usize) {
    let menu = DCourseSelectMenu::at(actor);
    abi_call1!(LYT_BASE_ALL_ANIME_END_SETUP, menu.layout().addr());
    let mut pane = 2;
    while pane < 6 {
        abi_call3!(LYT_BASE_REVERSE_ANIME_START_SETUP, menu.layout().addr(), pane, 0);
        pane += 1;
    }
    abi_call3!(LYT_BASE_ANIME_START_SETUP, menu.layout().addr(), 0, 0);
    menu.set_unk_272(0);
    let window = menu.unk_244() as usize;
    let window_obj = CourseSelectMenuUnk244::at(window);
    let visible = window_obj.unk_bb();
    window_obj.set_unk_bb(visible & 0xFE | 1);
    vmethod1(actor + 0x208, 0x18, crate::platform::rel(0x8082_3710));
}

/// Posts the menu-open event when the opening animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8060d810` at `0x8060D810` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d810_FUN_8060d810.c`
///
/// # Arguments
/// * `actor` - the course-select menu; layout `+0x70`, interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts event `0x80823750` on the interface when `0x800C9610` reports `0`.
///
/// # Safety
/// `actor` and the interface object must be live.
///
/// # Confidence
/// high - the query, the compare and the event are literal.
pub unsafe fn d_course_select_menu_execute_state_open_anime_end_wait(actor: usize) {
    let menu = DCourseSelectMenu::at(actor);
    if abi_call2!(LYT_BASE_IS_ANIME, menu.layout().addr(), 0xFFFF_FFFF) == 0 {
        vmethod1(actor + 0x208, 0x18, crate::platform::rel(0x8082_3750));
    }
}

/// Advances the course-select menu's pane animation to the selected slot.
///
/// # Original
/// - Ghidra: `FUN_8060d890` at `0x8060D890` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d890_FUN_8060d890.c`
///
/// # Arguments
/// * `actor` - the course-select menu; layout `+0x70`, previous slot `+0x26C`,
///   requested slot `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops the layout, plays cue `0x78` when a previous slot exists, then writes
/// the previous slot's frame and the requested slot's frame at `slot + 2`.
///
/// # Safety
/// `actor` and the sound manager at `0x8042A488` must be live.
///
/// # Confidence
/// medium - the frame arithmetic and cue are literal; the cue role and the
/// sound-manager identity are `// inferred:`.
pub unsafe fn d_course_select_menu_initialize_state_button_change_anime_end_wait(actor: usize) {
    let menu = DCourseSelectMenu::at(actor);
    abi_call1!(LYT_BASE_ALL_ANIME_END_SETUP, menu.layout().addr());
    if menu.unk_26c() >= 0 {
        // unknown: 0x80195380 plays sound cue 0x78 through 0x8042A488.
        abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x78, 1);
        abi_call3!(
            LYT_BASE_ANIME_START_SETUP,
            menu.layout().addr(),
            menu.unk_26c() + 0xE,
            0
        );
    }
    menu.set_unk_26c((menu.unk_268() as u32) as i32);
    abi_call3!(
        LYT_BASE_ANIME_START_SETUP,
        menu.layout().addr(),
        menu.unk_268() + 2,
        0
    );
}

/// Posts the menu-close event when the close animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8060d910` at `0x8060D910` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d910_FUN_8060d910.c`
///
/// # Arguments
/// * `actor` - the course-select menu; layout `+0x70`, interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts event `0x80823790` on the interface when `0x800C9610` reports `0`.
///
/// # Safety
/// `actor` and the interface object must be live.
///
/// # Confidence
/// high - the query, the compare and the event are literal.
pub unsafe fn d_course_select_menu_execute_state_button_change_anime_end_wait(actor: usize) {
    let menu = DCourseSelectMenu::at(actor);
    if abi_call2!(LYT_BASE_IS_ANIME, menu.layout().addr(), 0xFFFF_FFFF) == 0 {
        vmethod1(actor + 0x208, 0x18, crate::platform::rel(0x8082_3790));
    }
}

/// Handles the course-select menu's confirm/cancel input.
///
/// Bit 1 of the pad word moves the slot down (wrapping `0..3`), bit 0 moves it
/// up (wrapping `3..0`). With neither bit, a clean `0x10` test plus a successful
/// `0x900` allocation posts the select event `0x808237D0`; otherwise the
/// invalid-choice event `0x80823810` fires.
///
/// # Original
/// - Ghidra: `FUN_8060d990` at `0x8060D990` (380 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d990_FUN_8060d990.c`
///
/// # Arguments
/// * `actor` - the course-select menu; slot index `+0x268`, layout `+0x70`,
///   interface `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x272`, updates `+0x268`, plays cue `0x79`, and posts one of the
/// events `0x80823750`, `0x80823810` or `0x808237D0`.
///
/// # Safety
/// `actor`, the frame array `0x80429F50`, the view object `0x8042A468` and the
/// sound manager must be live.
///
/// # Confidence
/// medium - every branch and event is literal; the pad-bit roles are
/// `// inferred:` from the shared select-screen pattern, and the guard helper
/// `0x8060D6F0` is truncated in the export (its receiver is restored here).
pub unsafe fn d_course_select_menu_execute_state_pause_disp(actor: usize) {
    let menu = DCourseSelectMenu::at(actor);
    let frames = platform::read_u32(0x8042_9F50) as usize;
    menu.set_unk_272(0);
    if menu.unk_273() != 0 {
        return;
    }
    // unknown: 0x8060D6F0 is truncated by bad instruction data; the guard
    // routine takes the same screen pointer in r3.
    abi_call1!(crate::platform::rel(0x8060_D6F0), actor);
    let player = platform::read_u32(0x8042_A464) as usize;
    let pad = WmWordCell::at(frames + Obj80429F50::OFFSET_UNK_4 + player * 4).value() as usize;
    let flags = RecDCourseSelectMenuExecuteStatePauseDispPad::at(pad).unk_1c();
    if flags & 2 != 0 {
        let mut slot = menu.unk_268() - 1;
        if slot < 0 {
            slot = 3;
        }
        menu.set_unk_268((slot as u32) as i32);
        vmethod1(actor + 0x208, 0x18, crate::platform::rel(0x8082_3750));
    } else if flags & 1 != 0 {
        let mut slot = menu.unk_268() + 1;
        if slot > 3 {
            slot = 0;
        }
        menu.set_unk_268((slot as u32) as i32);
        vmethod1(actor + 0x208, 0x18, crate::platform::rel(0x8082_3750));
    } else if flags & 0x10 == 0 && abi_call1!(D_GAME_COM_CHK_CANCEL_BUTTON, 0) == 0 {
        let view = platform::read_u32(0x8042_A468) as usize;
        if vmethod1(view, 0x20, 0x900) != 0 {
            abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x79, 1);
            vmethod1(actor + 0x208, 0x18, crate::platform::rel(0x8082_37D0));
        }
    } else {
        vmethod1(actor + 0x208, 0x18, crate::platform::rel(0x8082_3810));
    }
}

/// Clears the `+0x274` flag and plays the `+0x268` pane animation.
///
/// # Original
/// - Ghidra: `FUN_8060d6f0` at `0x8060D6F0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060d6f0_FUN_8060d6f0.c`
///
/// # Arguments
/// * `this` - object with the flag `+0x274`, index `+0x268`, and pane pointers
///   at `+0x248 + 4*offset`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The `+0x274` block is a read-then-write of the same zero, so it is a no-op.
/// The real work indexes `0x807C69C0[index]`, scales it by four, loads
/// `*(this + offset + 0x248)` and tail-calls `0x800B44D0(pane, 4, 0)`.
///
/// # Safety
/// `+0x268` must index the table and the selected pane must be live.
///
/// # Confidence
/// high - every shift, table load and the `b` are literal; the leading store is
/// preserved because it is present in the shipped words.
pub unsafe fn setup_menu_select_cursor_8060d6f0(this: usize) -> u32 {
    let menu = DCourseSelectMenu::at(this);
    if menu.unk_274() == 0 {
        menu.set_unk_274(0);
    }
    let index = (menu.unk_268() as u32) as usize;
    let offset = platform::read_u32(crate::platform::rel(TBL_807C69C0) + index * 4) << 2;
    let pane = WmWordCell::at(this + DCourseSelectMenu::OFFSET_UNK_248 + offset as usize).value() as usize;
    abi_call3!(D_GAME_COM_SELECT_CURSOR_SETUP, pane, 4, 0)
}

/// Flags the failed confirm and dispatches the invalid-choice state.
///
/// # Original
/// - Ghidra: `FUN_8060db40` at `0x8060DB40` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060db40_FUN_8060db40.c`
///
/// # Arguments
/// * `actor` - course-select menu; layout `+0x70`, state bytes
///   `+0x271`/`+0x272` and interface vtable `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the `-1` layout query reports `0`, sets `+0x272` and dispatches
/// `0x8082_3810`, the invalid-choice descriptor registered by [`register_menu_state_descriptors_8060de60`]
/// and already posted by [`d_course_select_menu_execute_state_pause_disp`].
///
/// # Safety
/// `actor` and the `+0x208` interface object must be live.
///
/// # Confidence
/// high - `cmpi cr0,3,r3,0` + `bne` around the body, `li r0,1` /
/// `stb r0,0x272(r31)`, `addi r4,r4,14352` (`0x8082_3810`) and the `+0x18`
/// slot load are all literal.
pub unsafe fn d_course_select_menu_execute_state_hit_anime_end_wait(actor: usize) {
    let menu = DCourseSelectMenu::at(actor);
    // unknown: 0x800C9610 queries the NW4R layout animation; -1 means "any".
    if abi_call2!(LYT_BASE_IS_ANIME, menu.layout().addr(), 0xFFFF_FFFF) == 0 {
        menu.set_unk_272(1);
        // observed: slot +0x18 of the `+0x208` interface takes the state object.
        vmethod1(actor + 0x208, 0x18, crate::platform::rel(0x8082_3810));
    }
}

/// Plays the course-select menu's exit animation and sound cue `0x7A`.
///
/// # Original
/// - Ghidra: `FUN_8060dbb0` at `0x8060DBB0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060dbb0_FUN_8060dbb0.c`
///
/// # Arguments
/// * `actor` - course-select menu; layout at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts sound `0x7A` through `0x8019_5380`, stops the layout with
/// `0x800C_9500` and starts animation `0x12` with `0x800C_92F0`.
///
/// # Safety
/// `actor`, the sound manager at `0x8042_A488` and the layout must be live.
///
/// # Confidence
/// high - `lis r4,0x8043` + `lwz r3,-0x5B78(r4)` is exactly `0x8042_A488`,
/// and `li r4,0x7A`, `li r5,1`, `li r4,0x12`, `li r5,0` are immediate fields.
pub unsafe fn d_course_select_menu_initialize_state_clouse_anime_end_wait(actor: usize) {
    let menu = DCourseSelectMenu::at(actor);
    // unknown: 0x80195380 posts a sound/effect event on the 0x8042A488 manager.
    abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0x7A, 1);
    abi_call1!(LYT_BASE_ALL_ANIME_END_SETUP, menu.layout().addr());
    // unknown: 0x800C92F0 starts an NW4R layout animation by index.
    abi_call3!(LYT_BASE_ANIME_START_SETUP, menu.layout().addr(), 0x12, 0);
}

/// Clears the exit flag, hides the window pane and returns to `InitWait`.
///
/// # Original
/// - Ghidra: `FUN_8060dc10` at `0x8060DC10` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060dc10_FUN_8060dc10.c`
///
/// # Arguments
/// * `actor` - course-select menu; layout `+0x70`, exit flag `+0x271`, window
///   pane handle `+0x244` and interface vtable `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the `-1` layout query reports `0`, clears `+0x271`, clears bit 0 of
/// `*(*(actor + 0x244) + 0xBB)` and dispatches `0x8082_36D0`
/// (`dCourseSelectMenu_c::StateID_InitWait`).
///
/// # Safety
/// `actor`, the pane handle and the `+0x208` interface must be live.
///
/// # Confidence
/// high - `li r0,0` / `stb r0,0x271(r31)`, `rlwinm r0,r0,0,24,30` (the `& 0xFE`
/// mask), `addi r4,r4,14032` (`0x8082_36D0`) and the `+0x18` slot are literal.
pub unsafe fn d_course_select_menu_execute_state_clouse_anime_end_wait(actor: usize) {
    let menu = DCourseSelectMenu::at(actor);
    // unknown: 0x800C9610 queries the NW4R layout animation; -1 means "any".
    if abi_call2!(LYT_BASE_IS_ANIME, menu.layout().addr(), 0xFFFF_FFFF) == 0 {
        menu.set_unk_271(0);
        let window = menu.unk_244() as usize;
    let window_obj = CourseSelectMenuUnk244::at(window);
        window_obj.set_unk_bb(window_obj.unk_bb() & 0xFE);
        // observed: slot +0x18 of the `+0x208` interface takes the state object.
        vmethod1(actor + 0x208, 0x18, crate::platform::rel(0x8082_36D0));
    }
}


/// Registers the six `dCourseSelectMenu_c` state descriptors.
///
/// The states are `InitWait`, `OpenAnimeEndWait`,
/// `ButtonChangeAnimeEndWait`, `PauseDisp`, `HitAnimeEndWait` and
/// `ClouseAnimeEndWait` (the `Clouse` spelling is in the original string). All
/// use the shared state vtable `0x807D42A8` and the destructor
/// [`destroy_menu_state_object_8060e390`].
///
/// The function first copies four shared data words and links the class-name
/// node through `0x8060E370`, then copies one more main.dol word before the
/// first descriptor, mirroring the `dStockItem_c` prelude.
///
/// # Original
/// `FUN_8060de60`, `0x8060DE60`, 1,292 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060de60_FUN_8060de60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x807D3C24` and `0x807D3C30..0x807D3C38`, pushes the class node at
/// `0x808236B0`, writes `0x808236BC`, then builds six descriptors from
/// `0x808236D0` (stride 0x40) with nodes at `-0x10`.
///
/// # Safety
/// The REL data and BSS must be writable; run once during boot.
///
/// # Confidence
/// high - all six state strings, the prelude stores and the shared vtable are
/// explicit.
pub unsafe fn register_menu_state_descriptors_8060de60() {
    // observed: four shared data words copied from main.dol/REL data.
    platform::write_u32(crate::platform::rel(0x807D_3C24), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x807D_3C30), platform::read_u32(crate::platform::rel(0x807C_69D0)));
    platform::write_u32(crate::platform::rel(0x807D_3C34), platform::read_u32(crate::platform::rel(0x807C_69D4)));
    platform::write_u32(crate::platform::rel(0x807D_3C38), platform::read_u32(crate::platform::rel(0x807C_69D8)));
    // unknown: 0x8060E370 is the class-name node callback; no exported body.
    push_registry_node_80600160(0, crate::platform::rel(0x8060_E370), crate::platform::rel(0x8082_36B0));
    // observed: one main.dol word copied into the shared data block.
    platform::write_u32(crate::platform::rel(0x8082_36BC), platform::read_u32(0x8042_CF84));
    register_state_desc(
        crate::platform::rel(0x8082_36D0),
        crate::platform::rel(STR_DCOURSESELECTMENU_C_STATEID_INITWAIT), // dCourseSelectMenu_c::StateID_InitWait
        crate::platform::rel(0x807D_42A8),
        crate::platform::rel(0x807D_40B8),
        crate::platform::rel(0x8060_E390),
        crate::platform::rel(0x8082_36C0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3710),
        crate::platform::rel(STR_DCOURSESELECTMENU_C_STATEID_OPENANIMEENDWAIT), // dCourseSelectMenu_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_42A8),
        crate::platform::rel(0x807D_40DC),
        crate::platform::rel(0x8060_E390),
        crate::platform::rel(0x8082_3700),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3750),
        crate::platform::rel(STR_DCOURSESELECTMENU_C_STATEID_BUTTONCHANGEANIMEENDWAIT), // dCourseSelectMenu_c::StateID_ButtonChangeAnimeEndWait
        crate::platform::rel(0x807D_42A8),
        crate::platform::rel(0x807D_4100),
        crate::platform::rel(0x8060_E390),
        crate::platform::rel(0x8082_3740),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3790),
        crate::platform::rel(STR_DCOURSESELECTMENU_C_STATEID_PAUSEDISP), // dCourseSelectMenu_c::StateID_PauseDisp
        crate::platform::rel(0x807D_42A8),
        crate::platform::rel(0x807D_4124),
        crate::platform::rel(0x8060_E390),
        crate::platform::rel(0x8082_3780),
    );
    register_state_desc(
        crate::platform::rel(0x8082_37D0),
        crate::platform::rel(STR_DCOURSESELECTMENU_C_STATEID_HITANIMEENDWAIT), // dCourseSelectMenu_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_42A8),
        crate::platform::rel(0x807D_4148),
        crate::platform::rel(0x8060_E390),
        crate::platform::rel(0x8082_37C0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3810),
        crate::platform::rel(STR_DCOURSESELECTMENU_C_STATEID_CLOUSEANIMEENDWAIT), // dCourseSelectMenu_c::StateID_ClouseAnimeEndWait
        crate::platform::rel(0x807D_42A8),
        crate::platform::rel(0x807D_416C),
        crate::platform::rel(0x8060_E390),
        crate::platform::rel(0x8082_3800),
    );
}

/// Destroys one registered `dCourseSelectMenu_c` state object.
///
/// # Original
/// `FUN_8060e390`, `0x8060E390`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060e390_FUN_8060e390.c`.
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
pub unsafe fn destroy_menu_state_object_8060e390(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(S_STATE_ID_DT, state, 0);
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
/// - Ghidra: `FUN_8060de00` at `0x8060DE00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060de00_FUN_8060de00.c`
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
/// - Ghidra: `FUN_8060de00` at `0x8060DE00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060de00_FUN_8060de00.c`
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
pub unsafe fn call_interface_slot_18_8060de00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8060de30` at `0x8060DE30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060de30_FUN_8060de30.c`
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
/// - Ghidra: `FUN_8060de30` at `0x8060DE30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060de30_FUN_8060de30.c`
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
pub unsafe fn call_interface_slot_c_8060de30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
