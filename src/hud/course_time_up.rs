//! `dCourseTimeUp_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DCourseTimeUp};
use crate::game::layouts::LytPane;
use crate::game::layouts::{UirCourseTimeUpInterface};


/// Constructs a `dCourseSelectMenu_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D43D0` at `+0x60`, builds the NW4R layout at `+0x74`, and wraps the
/// interface group at `+0x334..+0x340`. The final interface vtable is
/// `0x807D4420`; the context passed to `0x8015FC90` is `0x80823850`.
///
/// # Original
/// `FUN_8060e4b0`, `0x8060E4B0`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060e4b0_FUN_8060e4b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950`, `0x802D7AA0` and `0x8015FC90`; writes
/// `+0x60`, `+0x20C`, `+0x320..+0x378`.
///
/// # Safety
/// `actor` must point to at least `0x379` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dCourseSelectMenu_c` table and vtable family.
pub unsafe fn course_time_up_construct(actor: usize) -> usize {
    let course_time_up = DCourseTimeUp::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DCourseTimeUp::OFFSET_VPTR, crate::platform::rel(0x807D_43D0));
    abi_call1!(0x800C_8950, actor + DCourseTimeUp::OFFSET_LAYOUT);
    // unknown: 0x802D7AA0 constructs the NW4R interface sub-object.
    abi_call1!(0x802D_7AA0, actor + 0x20C);
    // unknown: 0x80329958 is an imported main.dol vtable stored at +0x20C.
    course_time_up.set_unk_20c(0x8032_9958);
    // observed: the C spells this offset as decimal 800, i.e. 0x320.
    course_time_up.set_unk_320(0);
    course_time_up.set_unk_324(0);
    course_time_up.set_unk_328(0);
    course_time_up.set_unk_329(0);
    course_time_up.set_unk_32c(0);
    course_time_up.set_unk_330(0);
    platform::write_u32(course_time_up.state_mgr_addr() as usize, crate::platform::rel(0x807D_4450));
    UiStateMgr::at(actor + DCourseTimeUp::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DCourseTimeUp::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_4480));
    UiStateMgr::at(actor + DCourseTimeUp::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_4498));
    UiStateMgr::at(actor + DCourseTimeUp::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DCourseTimeUp::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DCourseTimeUp::OFFSET_STATE_MGR + 0x18,
        actor + DCourseTimeUp::OFFSET_STATE_MGR + 0x4,
        actor + DCourseTimeUp::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_3850u32)
    );
    course_time_up.set_unk_378(0);
    platform::write_u32(course_time_up.state_mgr_addr() as usize, crate::platform::rel(0x807D_4420));
    actor
}

/// Destroys one `dCourseTimeUp_c` helper element and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8060e5e0` at `0x8060E5E0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060e5e0_FUN_8060e5e0.c`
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
/// medium - the guards are literal; the release argument is restored from the
/// sibling `0x8060E390` export.
pub unsafe fn free_course_time_up_element_when_flagged_8060e5e0(element: usize, free: i32) -> usize {
    if element != 0 && free > 0 {
        // observed: the export prints `func_0x802b9280()`; the element is in r3.
        abi_call1!(0x802B_9280, element);
    }
    element
}

/// Destroys one `dCourseTimeUp_c` helper element with its `+0x18` part.
///
/// # Original
/// - Ghidra: `FUN_8060e620` at `0x8060E620` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060e620_FUN_8060e620.c`
///
/// # Arguments
/// * `element` - the element to release; may be null.
/// * `free` - when positive, the storage is released through `0x802B9280`.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Tears down the sub-object at `+0x18` and optionally frees the element.
///
/// # Safety
/// `element` must be null or a live heap allocation.
///
/// # Confidence
/// medium - the teardown call and guards are literal; the release argument is
/// restored from the sibling export.
pub unsafe fn destroy_course_time_up_member_then_free_8060e620(element: usize, free: i32) -> usize {
    if element != 0 {
        // observed: the `element + 0x18 != 0` test can never fail; kept literal.
        if element + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, element + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Destroys one `dCourseTimeUp_c` helper element with its `+0x18` part.
///
/// # Original
/// - Ghidra: `FUN_8060e680` at `0x8060E680` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060e680_FUN_8060e680.c`
///
/// # Arguments
/// * `element` - the element to release; may be null.
/// * `free` - when positive, the storage is released through `0x802B9280`.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Tears down the sub-object at `+0x18` and optionally frees the element.
///
/// # Safety
/// `element` must be null or a live heap allocation.
///
/// # Confidence
/// medium - same literal shape as `destroy_course_time_up_member_then_free_8060e620`; the release argument is
/// restored from the sibling export.
pub unsafe fn destroy_course_time_up_member_then_free_8060e680(element: usize, free: i32) -> usize {
    if element != 0 {
        // observed: the `element + 0x18 != 0` test can never fail; kept literal.
        if element + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, element + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Loads the `timeUpinCourse_01.brlyt` layout for `dCourseTimeUp_c`.
///
/// # Original
/// - Ghidra: `FUN_8060e840` at `0x8060E840` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060e840_FUN_8060e840.c`
///
/// # Arguments
/// * `actor` - the time-up screen; layout `+0x74`, vtable `+0x7C`.
///
/// # Returns
/// `true` when the archive opened, `false` otherwise.
///
/// # Side effects
/// Opens `timeUpinCorse.arc`, loads the layout, binds the `timeUp`
/// animation/pane and writes the pane handle at `+0x370` and the text handle
/// at `+0x374`.
///
/// # Safety
/// `actor` must point to a live screen and the NW4R layout API must be ready.
///
/// # Confidence
/// high - the archive/layout/pane names and the animation id are literal.
pub unsafe fn load_course_time_up_layout_8060e840(actor: usize) -> bool {
    let course_time_up = DCourseTimeUp::at(actor);
    let loaded = abi_call3!(0x800C_8CB0, actor + DCourseTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807D_4388u32), 0);
    if loaded != 0 {
        // observed: the vtable word is at +0x7C while `this` is +0x74.
        let vtable = course_time_up.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, actor + DCourseTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807D_43A8u32), 0);
        // unknown: 0x800C8FB0 binds the `timeUp` layout animation.
        abi_call3!(0x800C_8FB0, actor + DCourseTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807D_4354u32), 3);
        // unknown: 0x800C90F0 binds an animation group; 0x807C69E8 is shared.
        abi_call4!(0x800C_90F0, actor + DCourseTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807D_436Cu32), crate::platform::rel(0x807C_69E8u32), 3);
        // unknown: 0x80007220 reads the current animation id.
        let animation = abi_call1!(0x8000_7220, actor + DCourseTimeUp::OFFSET_LAYOUT);
        course_time_up.set_banner_pane(animation);
        // unknown: 0x800C8EB0 binds the `T_timeUP_00` text pane.
        abi_call4!(0x800C_8EB0, actor + DCourseTimeUp::OFFSET_LAYOUT, crate::platform::rel(0x807D_4384u32), actor + 0x374, 1);
    }
    loaded != 0
}

/// Reports whether the time-up screen may count down this frame.
///
/// # Original
/// - Ghidra: `FUN_8060e900` at `0x8060E900` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060e900_FUN_8060e900.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when the scene is up, no input is pending and
/// [`check_character_change_available_80600510`] reports both indicator flags clear; otherwise `0`.
///
/// # Side effects
/// Reads the scene state, the controller record and the two indicator flags.
///
/// # Safety
/// The scene/controller managers and the indicator bytes must be readable.
///
/// # Confidence
/// medium - the call sequence and the `countLeadingZeros >> 5` fold are
/// literal; `0x800B3B50` is identified by its use in `display.rs`.
pub unsafe fn check_course_time_up_can_count_8060e900(this: u32) -> u32 {
    if crate::platform::call1(0x8006_C5C0, this) == 0 {
        return 0;
    }
    // unknown: 0x800B3B50 queries a controller record; -1 scans every pad.
    if abi_call1!(0x800B_3B50, 0xFFFF_FFFF) != 0 {
        return 0;
    }
    // observed: countLeadingZeros(bool) >> 5 is 1 only when the bool is 0.
    if check_character_change_available_80600510() {
        0
    } else {
        1
    }
}

/// Spawns the `Wm_2d_timeup` effect at the time-up model's transform.
///
/// # Original
/// - Ghidra: `FUN_8060ea50` at `0x8060EA50` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ea50_FUN_8060ea50.c`
///
/// # Arguments
/// * `actor` - the time-up screen; model object `+0x374`, effect interface
///   `+0x20C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a `0x40`-byte transform record from the model's `+0x84..+0xB0`
/// fields, post-processes it through `0x800B37E0`, and calls the interface's
/// `+0xA0` spawn slot with the `Wm_2d_timeup` name.
///
/// # Safety
/// `actor` and its model/interface objects must be live.
///
/// # Confidence
/// medium - every field load and the spawn call are literal; the record's
/// index 3 (matrix W slot) is never written in the export and starts as zero
/// here, and the `0x800B37E0` post-processing is `// unknown:`.
pub unsafe fn spawn_course_time_up_effect_8060ea50(actor: usize) {
    let course_time_up = DCourseTimeUp::at(actor);
    let model = course_time_up.unk_374() as usize;
    let mut record = crate::platform::GuestLocal::new( [0u32; 16]);
    record[0] = LytPane::at(model as usize).glb_mtx_03().to_bits();
    record[1] = LytPane::at(model as usize).glb_mtx_13().to_bits();
    record[2] = platform::read_u32(crate::platform::rel(0x807C_69F4));
    // observed: index 3 is the untouched matrix W slot.
    record[4] = LytPane::at(model as usize).glb_mtx_00().to_bits();
    record[5] = LytPane::at(model as usize).glb_mtx_01().to_bits();
    record[6] = LytPane::at(model as usize).glb_mtx_02().to_bits();
    record[7] = record[0];
    record[8] = LytPane::at(model as usize).glb_mtx_10().to_bits();
    record[9] = LytPane::at(model as usize).glb_mtx_11().to_bits();
    record[10] = LytPane::at(model as usize).glb_mtx_12().to_bits();
    record[11] = record[1];
    record[12] = LytPane::at(model as usize).glb_mtx_20().to_bits();
    record[13] = LytPane::at(model as usize).glb_mtx_21().to_bits();
    record[14] = LytPane::at(model as usize).glb_mtx_22().to_bits();
    record[15] = LytPane::at(model as usize).glb_mtx_23().to_bits();
    // unknown: 0x800B37E0 post-processes the transform record.
    abi_call2!(0x800B_37E0, record.as_mut_ptr() as u32, 0);
    let interface = course_time_up.unk_20c() as usize;
    let interface_fields = UirCourseTimeUpInterface::at(interface);
    abi_call6!(
        interface_fields.unk_a0() as usize,
        actor + 0x20C,
        crate::platform::rel(0x807D_43C0u32), // Wm_2d_timeup
        0,
        record.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Starts the time-up countdown animation.
///
/// # Original
/// - Ghidra: `FUN_8060eb50` at `0x8060EB50` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060eb50_FUN_8060eb50.c`
///
/// # Arguments
/// * `actor` - the time-up screen; layout `+0x74`, countdown limit `+0x380`,
///   override `+0x384`, interface `+0x334`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x50` (or the `+0x384` override) at `+0x380`, clears `+0x37A`,
/// starts the scene animation through `0x800C9A60`, and posts event
/// `0x80823890`.
///
/// # Safety
/// `actor` and the interface object must be live.
///
/// # Confidence
/// medium - the stores, the animation call and the event are literal; the
/// `0x800CDC60` token source is `// unknown:` (same helper as the wave-53
/// digit renderer).
pub unsafe fn course_time_up_execute_state_disp_wait(actor: usize) {
    let course_time_up = DCourseTimeUp::at(actor);
    course_time_up.set_countdown_limit(0x50);
    course_time_up.set_unk_37a(0);
    // observed: decimal 900 in the export is the override word at +0x384.
    if (course_time_up.unk_384() as i32) != 0 {
        course_time_up.set_countdown_limit(course_time_up.unk_384());
    }
    // unknown: 0x800CDC60 returns the scene text token.
    let token = call0_ret(0x800C_DC60);
    // unknown: 0x800C9A60 starts a pane animation (id 0x66, speed 0x15).
    abi_call5!(
        0x800C_9A60,
        course_time_up.unk_374(),
        token,
        0x66,
        0x15,
        0
    );
    vmethod1(actor + DCourseTimeUp::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3890));
}

/// Hides the time-up banner and shows its base pane.
///
/// # Original
/// - Ghidra: `FUN_8060ec00` at `0x8060EC00` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ec00_FUN_8060ec00.c`
///
/// # Arguments
/// * `actor` - the time-up screen; layout `+0x74`, banner handle `+0x370`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops the layout, sets frame `0`, and turns on the visible bit of the
/// banner pane at `+0xBB`.
///
/// # Safety
/// `actor` and the banner pane must be live.
///
/// # Confidence
/// high - the two layout calls and the bit change are literal.
pub unsafe fn course_time_up_initialize_state_open_anime_end_wait(actor: usize) {
    let course_time_up = DCourseTimeUp::at(actor);
    abi_call1!(0x800C_9500, actor + DCourseTimeUp::OFFSET_LAYOUT);
    abi_call3!(0x800C_92F0, actor + DCourseTimeUp::OFFSET_LAYOUT, 0, 0);
    let banner = course_time_up.banner_pane() as usize;
    let visible = LytPane::at(banner).flags_bb();
    LytPane::at(banner).set_flags_bb(visible & 0xFE | 1);
}

/// Posts the time-up open event when its animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8060ec60` at `0x8060EC60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ec60_FUN_8060ec60.c`
///
/// # Arguments
/// * `actor` - the time-up screen; layout `+0x74`, interface `+0x334`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts event `0x808238D0` when `0x800C9610` reports `0`.
///
/// # Safety
/// `actor` and the interface object must be live.
///
/// # Confidence
/// high - the query, the compare and the event are literal.
pub unsafe fn course_time_up_execute_state_open_anime_end_wait(actor: usize) {
    if abi_call2!(0x800C_9610, actor + DCourseTimeUp::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(actor + DCourseTimeUp::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_38D0));
    }
}

/// Arms the time-up scroll animation and clears its speed.
///
/// # Original
/// - Ghidra: `FUN_8060ecd0` at `0x8060ECD0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ecd0_FUN_8060ecd0.c`
///
/// # Arguments
/// * `actor` - the time-up screen; layout `+0x74`, scroll speed `+0x37C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Enables layout flag `1` through `0x800C9380` and writes `0` at `+0x37C`.
///
/// # Safety
/// `actor` must point to a live screen.
///
/// # Confidence
/// high - the flag and the store are literal.
pub unsafe fn course_time_up_initialize_state_disp_end_wait(actor: usize) {
    let course_time_up = DCourseTimeUp::at(actor);
    abi_call2!(0x800C_9380, actor + DCourseTimeUp::OFFSET_LAYOUT, 1);
    course_time_up.set_scroll_speed(0);
}

/// Starts the time-up exit animation.
///
/// # Original
/// - Ghidra: `FUN_8060ed60` at `0x8060ED60` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ed60_FUN_8060ed60.c`
///
/// # Arguments
/// * `actor` - the time-up screen; layout `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Disables layout flag `1` and selects pane animation `2` at frame `0`.
///
/// # Safety
/// `actor` must point to a live screen.
///
/// # Confidence
/// high - the flag, the pane id and the frame are literal.
pub unsafe fn course_time_up_initialize_state_exit_anime_end_wait(actor: usize) {
    abi_call2!(0x800C_9490, actor + DCourseTimeUp::OFFSET_LAYOUT, 1);
    abi_call3!(0x800C_92F0, actor + DCourseTimeUp::OFFSET_LAYOUT, 2, 0);
}

/// Posts the time-up close event when the exit animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8060edb0` at `0x8060EDB0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060edb0_FUN_8060edb0.c`
///
/// # Arguments
/// * `actor` - the time-up screen; layout `+0x74`, banner handle `+0x370`,
///   interface `+0x334`, flags `+0x379`/`+0x37A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the `+0x379` flag, hides the banner pane, sets `+0x37A` and posts
/// event `0x80823850` when `0x800C9610` reports `0`.
///
/// # Safety
/// `actor`, the banner pane and the interface object must be live.
///
/// # Confidence
/// high - the guard, the two flag writes, the bit clear and the event are
/// literal.
pub unsafe fn course_time_up_execute_state_exit_anime_end_wait(actor: usize) {
    let course_time_up = DCourseTimeUp::at(actor);
    if abi_call2!(0x800C_9610, actor + DCourseTimeUp::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        course_time_up.set_unk_379(0);
        let banner = course_time_up.banner_pane() as usize;
        let visible = LytPane::at(banner).flags_bb();
        LytPane::at(banner).set_flags_bb(visible & 0xFE);
        course_time_up.set_unk_37a(1);
        vmethod1(actor + DCourseTimeUp::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3850));
    }
}


/// Registers the four `dCourseTimeUp_c` states.
///
/// The state names are `DispWait`, `OpenAnimeEndWait`, `DispEndWait` and
/// `ExitAnimeEndWait`. The first call also performs a one-time setup that
/// stores `0x50` at `0x80823840` and sets the guard byte `0x80823940`.
///
/// # Original
/// `FUN_8060f010`, `0x8060F010`, 852 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060f010_FUN_8060f010.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the guard/configuration words, four descriptors at
/// `0x80823850..0x8082393C`, and four registry nodes.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - state strings, vtable and parameter blocks are explicit.
pub unsafe fn register_course_time_up_states_8060f010() {
    // observed: one-time guard around the 0x80823840 configuration word.
    if platform::read_u8(crate::platform::rel(0x8082_3940)) == 0 {
        platform::write_u16(crate::platform::rel(0x8082_3840), 0x50);
        platform::write_u8(crate::platform::rel(0x8082_3940), 1);
    }

    register_state_desc(
        crate::platform::rel(0x8082_3850),
        crate::platform::rel(0x807D_45C0), // dCourseTimeUp_c::StateID_DispWait
        crate::platform::rel(0x807D_4664),
        crate::platform::rel(0x807D_4530),
        crate::platform::rel(0x8060_F370),
        crate::platform::rel(0x8082_3844),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3890),
        crate::platform::rel(0x807D_45E4), // dCourseTimeUp_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_4664),
        crate::platform::rel(0x807D_4554),
        crate::platform::rel(0x8060_F370),
        crate::platform::rel(0x8082_3880),
    );
    register_state_desc(
        crate::platform::rel(0x8082_38D0),
        crate::platform::rel(0x807D_4610), // dCourseTimeUp_c::StateID_DispEndWait
        crate::platform::rel(0x807D_4664),
        crate::platform::rel(0x807D_4578),
        crate::platform::rel(0x8060_F370),
        crate::platform::rel(0x8082_38C0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3910),
        crate::platform::rel(0x807D_4638), // dCourseTimeUp_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_4664),
        crate::platform::rel(0x807D_459C),
        crate::platform::rel(0x8060_F370),
        crate::platform::rel(0x8082_3900),
    );
}

/// Destroys one registered `dCourseTimeUp_c` state object.
///
/// # Original
/// `FUN_8060f370`, `0x8060F370`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060f370_FUN_8060f370.c`.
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
pub unsafe fn destroy_course_time_up_state_8060f370(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8060efb0` at `0x8060EFB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060efb0_FUN_8060efb0.c`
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
/// - Ghidra: `FUN_8060efb0` at `0x8060EFB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060efb0_FUN_8060efb0.c`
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
pub unsafe fn call_interface_slot_18_8060efb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8060efe0` at `0x8060EFE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060efe0_FUN_8060efe0.c`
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
/// - Ghidra: `FUN_8060efe0` at `0x8060EFE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060efe0_FUN_8060efe0.c`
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
pub unsafe fn call_interface_slot_c_8060efe0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
