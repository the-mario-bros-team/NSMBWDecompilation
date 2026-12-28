//! `dCourseClear_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DCourseClear};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{CourseTimeUpElement};


/// Destroys one `0x128`-byte `dCourseTimeUp_c` array element.
///
/// # Original
/// `FUN_8060c0f0`, `0x8060C0F0`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060c0f0_FUN_8060c0f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `element` - array element, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Reinstalls vtable `0x80329958`, tears down the base object through
/// `0x8016D4B0`/`0x802D7B20`, and frees when `free > 0`.
///
/// # Safety
/// `element` must be null or a live array element.
///
/// # Confidence
/// high - the body is explicit; the element role is `// inferred:` from the
/// `0x802DC9A0` call in [`date_file_construct`].
pub unsafe fn destroy_course_time_up_element_8060c0f0(element: usize, free: i32) -> usize {
    let element_fields = CourseTimeUpElement::at(element);
    if element != 0 {
        element_fields.set_unk_0(0x8032_9958);
        // unknown: 0x8016D4B0 and 0x802D7B20 tear down main.dol sub-objects;
        // Ghidra drops the receiver of the first call.
        platform::call1(0x8016_D4B0, element as u32);
        if element != 0 {
            abi_call2!(0x802D_7B20, element, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Constructs a `dContinue_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D38F0` at `+0x60`, builds the NW4R layout at `+0x70`, and wraps the
/// interface group at `+0x330..+0x33C` with `0x8015FC90`. The object keeps the
/// interface context `0x80823580` and the back-pointer to itself at `+0x340`.
///
/// # Original
/// `FUN_8060c000`, `0x8060C000`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060c000_FUN_8060c000.c`.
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
/// `+0x60`, `+0x208`, `+0x31C..+0x374`.
///
/// # Safety
/// `actor` must point to at least `0x375` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dContinue_c` table and vtable family.
pub unsafe fn course_clear_construct(actor: usize) -> usize {
    let course_clear = DCourseClear::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DCourseClear::OFFSET_VPTR, crate::platform::rel(0x807D_38F0));
    abi_call1!(0x800C_8950, actor + DCourseClear::OFFSET_LAYOUT);
    // unknown: 0x802D7AA0 constructs the NW4R interface sub-object.
    abi_call1!(0x802D_7AA0, actor + 0x208);
    // unknown: 0x80329958 is an imported main.dol vtable stored at +0x208.
    course_clear.set_unk_208(0x8032_9958);
    course_clear.set_unk_31c(0);
    // observed: the C spells this offset as decimal 800, i.e. 0x320.
    course_clear.set_unk_320(0);
    course_clear.set_unk_324(0);
    course_clear.set_unk_325(0);
    course_clear.set_unk_328(0);
    course_clear.set_unk_32c(0);
    platform::write_u32(course_clear.state_mgr_addr() as usize, crate::platform::rel(0x807D_3970));
    UiStateMgr::at(actor + DCourseClear::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DCourseClear::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_39A0));
    UiStateMgr::at(actor + DCourseClear::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_39B8));
    UiStateMgr::at(actor + DCourseClear::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DCourseClear::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DCourseClear::OFFSET_STATE_MGR + 0x18,
        actor + DCourseClear::OFFSET_STATE_MGR + 0x4,
        actor + DCourseClear::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_3580u32)
    );
    course_clear.set_unk_374(0);
    platform::write_u32(course_clear.state_mgr_addr() as usize, crate::platform::rel(0x807D_3940));
    actor
}

// ---------------------------------------------------------------------------
// Wave 155: `0x8060` planner bucket (0x8060A040..0x8060F630)
// ---------------------------------------------------------------------------

/// Stops dDraw channel 1 and starts channel 2 on the owner's channel set.
///
/// # Original
/// - Ghidra: `FUN_8060c910` at `0x8060C910` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060c910_FUN_8060c910.c`
///
/// # Arguments
/// * `this` - the object whose dDraw channel set starts at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops channel 1 through `0x800C9490` and starts channel 2 with a zero
/// argument through `0x800C92F0`.
///
/// # Safety
/// The channel set at `+0x70` must be live; both callees are the already
/// translated dDraw channel helpers.
///
/// # Confidence
/// high - both calls and both literal channel indices are visible in the export
/// and the raw words.
pub unsafe fn course_clear_initialize_state_exit_anime_end_check(this: usize) {
    abi_call2!(0x800C_9490, this + 0x70, 1);
    abi_call3!(0x800C_92F0, this + 0x70, 2, 0);
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_8060c1b0` at `0x8060C1B0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060c1b0_FUN_8060c1b0.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` frees the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free through `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - the two guards, the free and the return are literal.
pub unsafe fn free_object_when_flagged_8060c1b0(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor: destroys `+0x18` when present, optionally frees, returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8060c1f0` at `0x8060C1F0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060c1f0_FUN_8060c1f0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` frees the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and may free.
///
/// # Safety
/// A non-null `this` must hold a live `+0x18` member.
///
/// # Confidence
/// high - the `addic.` guard, the call and the free are literal.
pub unsafe fn destroy_member_then_free_when_flagged_8060c1f0(this: usize, count: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if count > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Destructor: destroys `+0x18` when present, optionally frees, returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8060c250` at `0x8060C250` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060c250_FUN_8060c250.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` frees the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Same as `0x80606AF0`.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - byte-identical body to `0x80606AF0`.
pub unsafe fn destroy_member_then_free_when_flagged_8060c250(this: usize, count: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if count > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Loads the `corseClear` layout for the `dCourseClear_c` screen.
///
/// Calls `0x800C8CB0` with the archive name `corseClear/corseClear.arc`; when
/// that succeeds it builds `corseClear_<region>.brlyt` in a 100-byte buffer
/// (memset via `0x800046B4`, then three `0x802E1A68` appends), loads it through
/// virtual slot `+0x14` of the layout object at `+0x70` (vtable word at
/// `+0x78`), binds `corseClear_<region>_inText.brlan` with `0x800C8FB0`, binds
/// the `A00_inText` animation with `0x800C90F0`, stores the animation handle
/// from `0x80007220` at `+0x36C`, and binds `N_marioClear_00` into the array at
/// `+0x370`.
///
/// # Original
/// - Ghidra: `FUN_8060c400` at `0x8060C400` (496 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060c400_FUN_8060c400.c`
///
/// # Arguments
/// * `this` - constructed `dCourseClear_c` screen; layout object `+0x70`,
///   vtable word `+0x78`.
///
/// # Returns
/// `true` when the archive loaded and the layout was bound, `false` when
/// `0x800C8CB0` returns 0.
///
/// # Side effects
/// Loads the archive, layout and animations; writes the animation id at
/// `+0x36C` and the `N_marioClear_00` pane handle array at `+0x370`.
///
/// # Safety
/// `this`, its layout object at `+0x70`, and the NW4R layout API must be valid.
///
/// # Confidence
/// high - the archive/layout/pane strings, every branch and every offset are
/// literal in the export and re-checked against the raw words. The five
/// `0x800C8FB0` arguments are the `.data` pointer slots
/// `0x807D_3634/36AC/3724/379C/3814` whose pointees are the five
/// `corseClear_<region>_inText.brlan` names (observed in the REL).
pub unsafe fn load_course_clear_layout_8060c400(this: usize) -> bool {
    let course_clear = DCourseClear::at(this);
    // observed 0x8060C424: `addi r4,r31,684` = 0x807D386C, "corseClear/corseClear.arc".
    let loaded = abi_call3!(0x800C_8CB0, this + DCourseClear::OFFSET_LAYOUT, crate::platform::rel(0x807D_386Cu32), 1);
    if loaded == 0 {
        return false;
    }

    let mut name = crate::platform::GuestLocal::new( [0u8; 100]);
    abi_call3!(0x8000_46B4, name.as_mut_ptr() as u32, 0, 100);
    abi_call3!(0x802E_1A68, name.as_mut_ptr() as u32, crate::platform::rel(0x807D_3888u32), 99);

    // observed: region id from 0x800B4600; the five strings are
    // EngUS_00/FraUS_01/GerEU_00/ItaEU_00/SpaUS_01.
    let region = call0_ret(0x800B_4600) as u8;
    let region_name: u32 = match region {
        3 => crate::platform::rel(0x807D_38A0),
        2 => crate::platform::rel(0x807D_38AC),
        5 => crate::platform::rel(0x807D_38B8),
        4 => crate::platform::rel(0x807D_38C4),
        _ => crate::platform::rel(0x807D_3894),
    };
    abi_call3!(0x802E_1A68, name.as_mut_ptr() as u32, region_name, 99);
    abi_call3!(0x802E_1A68, name.as_mut_ptr() as u32, crate::platform::rel(0x807D_38D0u32), 99);

    // observed: vtable word lives at +0x78 while `this` is +0x70.
    let vtable = course_clear.layout().sub_vtable() as usize;
    let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(load_layout, this + DCourseClear::OFFSET_LAYOUT, name.as_mut_ptr() as u32, 0);

    // observed: the region byte is queried again, not cached.
    let region = call0_ret(0x800B_4600) as u8;
    let animation: u32 = match region {
        3 => crate::platform::rel(0x807D_36AC),
        2 => crate::platform::rel(0x807D_3724),
        5 => crate::platform::rel(0x807D_379C),
        4 => crate::platform::rel(0x807D_3814),
        _ => crate::platform::rel(0x807D_3634),
    };
    abi_call3!(0x800C_8FB0, this + DCourseClear::OFFSET_LAYOUT, animation, 3);
    abi_call4!(0x800C_90F0, this + DCourseClear::OFFSET_LAYOUT, crate::platform::rel(0x807D_3848u32), crate::platform::rel(0x807C_6948u32), 3);

    let handle = abi_call1!(0x8000_7220, this + DCourseClear::OFFSET_LAYOUT);
    course_clear.set_unk_36c(handle);
    abi_call4!(
        0x800C_8D60,
        this + DCourseClear::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_3868u32),
        this + 0x370,
        1
    );

    true
}

/// Runs the active `dCourseClear_c` state and re-commits the course-clear HUD.
///
/// Two latches gate the body: only when `+0x374` and `+0x375` are both set does
/// it execute the state object at `+0x330` (slot `+0x10`), reset the layout at
/// `+0x70`, update it, and rebuild the course-clear text through `0x8060C6D0`.
/// The return value is always `1`.
///
/// # Original
/// - Ghidra: `FUN_8060c5f0` at `0x8060c5f0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060c5f0_FUN_8060c5f0.c`
///
/// # Arguments
/// * `this` - `dCourseClear_c`; latches `+0x374`/`+0x375`, state machine
///   `+0x330`, layout `+0x70` (vtable word at `+0x78`), actor `+0x370` and
///   interface `+0x208` consumed by `0x8060C6D0`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// State execute slot `+0x10`, layout reset `0x800C9560(this + 0x70)`, layout
/// update slot `+0x10`, then `0x8060C6D0(this)` (240 bytes, not yet translated)
/// which uploads the two-line course-clear text.
///
/// # Safety
/// Both latches set means the state object, the layout and the `+0x370` actor
/// must all be live.
///
/// # Confidence
/// high - both latch bytes, both slots, the two callees and the trailing
/// `li r3,1` are literal; `0x8060C6D0` stays an address because it has no Rust
/// body.
pub unsafe fn update_course_clear_hud_8060c5f0(this: usize) -> u32 {
    let course_clear = DCourseClear::at(this);
    if course_clear.unk_374() != 0 && course_clear.unk_375() != 0 {
        // observed: `lwzu r12,0x330(r3)` makes r3 = this+0x330 for the call.
        vmethod0(this + DCourseClear::OFFSET_STATE_MGR, 0x10);
        // unknown: 0x800C9560 resets/clears the NW4R layout at +0x70.
        abi_call1!(0x800C_9560, this + DCourseClear::OFFSET_LAYOUT);
        // observed: vtable word is at +0x78 while the receiver is +0x70.
        let vtable = course_clear.layout().sub_vtable() as usize;
        let update = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_COPY_TRANSLATED_MATRIX) as usize;
        abi_call1!(update, this + DCourseClear::OFFSET_LAYOUT);
        abi_call1!(crate::platform::rel(0x8060_C6D0), this);
    }
    1
}

/// Moves the course-clear state machine to `Disp` when its animation has ended.
///
/// # Original
/// - Ghidra: `FUN_8060c840` at `0x8060c840` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060c840_FUN_8060c840.c`
///
/// # Arguments
/// * `this` - `dCourseClear_c`; layout `+0x70`, state machine `+0x330`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries the layout animation with `0x800C9610(this + 0x70, -1)` and, when
/// that reports finished (`result == 0`), calls the state machine's change slot
/// `+0x18` with the `Disp` descriptor (`0x80823600`,
/// `dCourseClear_c::StateID_Disp`, registered by [`register_course_clear_states_8060cbe0`]).
///
/// # Safety
/// The layout at `+0x70` and the state machine at `+0x330` must be live.
///
/// # Confidence
/// high - the `-1` argument, the `result == 0` test, the `+0x18` slot and the
/// descriptor address are literal.
pub unsafe fn course_clear_execute_state_on_satge_anime_end_check(this: usize) {
    // unknown: 0x800C9610 queries an NW4R layout animation; -1 means "any".
    if abi_call2!(0x800C_9610, this + DCourseClear::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        // observed: descriptor name at 0x807D3B5C is
        // "dCourseClear_c::StateID_Disp".
        vmethod1(this + DCourseClear::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3600));
    }
}

/// Clears the course-clear latches and moves the state machine to
/// `GoalDeMoEndWait` once the animation has ended.
///
/// # Original
/// - Ghidra: `FUN_8060c960` at `0x8060c960` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060c960_FUN_8060c960.c`
///
/// # Arguments
/// * `this` - `dCourseClear_c`; layout `+0x70`, state machine `+0x330`,
///   latches `+0x375`/`+0x376`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610(this + 0x70, -1)` reports finished it writes `0` to `+0x376`
/// and `+0x375` (in that order, both from one zeroed register) and calls the
/// state machine's change slot `+0x18` with the `GoalDeMoEndWait` descriptor
/// (`0x80823680`, `dCourseClear_c::StateID_GoalDeMoEndWait`).
///
/// # Safety
/// The layout at `+0x70` and the state machine at `+0x330` must be live.
///
/// # Confidence
/// high - the `-1` argument, both byte stores, the `+0x18` slot and the
/// descriptor address are literal.
pub unsafe fn course_clear_execute_state_exit_anime_end_check(this: usize) {
    let course_clear = DCourseClear::at(this);
    // unknown: 0x800C9610 queries an NW4R layout animation; -1 means "any".
    if abi_call2!(0x800C_9610, this + DCourseClear::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        course_clear.set_unk_376(0);
        course_clear.set_unk_375(0);
        // observed: descriptor name at 0x807D3BA8 is
        // "dCourseClear_c::StateID_GoalDeMoEndWait".
        vmethod1(this + DCourseClear::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3680));
    }
}

/// Spawns the `Wm_2d_courseclear` effect at the course-clear screen's model.
///
/// # Original
/// - Ghidra: `FUN_8060c6d0` at `0x8060C6D0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8060c6d0_FUN_8060c6d0.c`
///
/// # Arguments
/// * `this` - `dCourseClear_c`; actor at `+0x370`, interface at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the 16-word transform record from `actor+0x84..+0xB0`, runs
/// `0x800B37E0(record, 0)` and calls interface virtual `+0xA0` with the
/// `Wm_2d_courseclear` name.
///
/// # Safety
/// `this`, `+0x370` and `+0x208` must be live; the record is read from
/// `actor+0x84..+0xB0`.
///
/// # Confidence
/// high - the twelve copied words, the duplicated translation words at record
/// indices 7/11, the `0x807C6954` constant and both calls are literal. The
/// role of `0x800B37E0` stays `// unknown:`; record index 3 is never written
/// by the export (`// unknown:`).
pub unsafe fn spawn_course_clear_effect_8060c6d0(this: usize) {
    let course_clear = DCourseClear::at(this);
    let actor = course_clear.unk_370() as usize;

    // observed: 3x4 matrix record at r1+0x08. Words 0..2 are the translation,
    // word 3 is never written by the stream, words 4..15 are the copied basis.
    let mut record = crate::platform::GuestLocal::new( [0u32; 16]);
    record[0] = LytPane::at(actor as usize).glb_mtx_03().to_bits();
    record[1] = LytPane::at(actor as usize).glb_mtx_13().to_bits();
    record[2] = platform::read_u32(crate::platform::rel(0x807C_6954));
    record[4] = LytPane::at(actor as usize).glb_mtx_00().to_bits();
    record[5] = LytPane::at(actor as usize).glb_mtx_01().to_bits();
    record[6] = LytPane::at(actor as usize).glb_mtx_02().to_bits();
    record[7] = record[0];
    record[8] = LytPane::at(actor as usize).glb_mtx_10().to_bits();
    record[9] = LytPane::at(actor as usize).glb_mtx_11().to_bits();
    record[10] = LytPane::at(actor as usize).glb_mtx_12().to_bits();
    record[11] = record[1];
    record[12] = LytPane::at(actor as usize).glb_mtx_20().to_bits();
    record[13] = LytPane::at(actor as usize).glb_mtx_21().to_bits();
    record[14] = LytPane::at(actor as usize).glb_mtx_22().to_bits();
    record[15] = LytPane::at(actor as usize).glb_mtx_23().to_bits();

    // unknown: 0x800B37E0 post-processes the transform record.
    abi_call2!(0x800B_37E0, record.as_mut_ptr(), 0);
    let vtable = course_clear.unk_208() as usize;
    let spawn = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        spawn,
        this + 0x208,
        crate::platform::rel(0x807D_38D8u32), // "Wm_2d_courseclear"
        0,
        record.as_mut_ptr(),
        0,
        0
    );
}


// ---------------------------------------------------------------------------
// Wave 12: course/menu state actors and their lifecycle
// (0x8060C0F0..0x8061E6D0 and 0x80673830..0x80673E20)
// ---------------------------------------------------------------------------

/// Registers the five `dCourseClear_c` state descriptors.
///
/// Each descriptor is a 0x30-byte object built from a nine-word parameter
/// block, the shared state vtable `0x807D3BD0`, and a destructor callback. The
/// five state names are `OnSatgeSetup`, `OnSatgeAnimeEndCheck`, `Disp`,
/// `ExitAnimeEndCheck` and `GoalDeMoEndWait` (the `Satge` spelling is in the
/// original string).
///
/// # Original
/// `FUN_8060cbe0`, `0x8060CBE0`, 1,012 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060cbe0_FUN_8060cbe0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes five state descriptors at `0x80823580..0x808236AC` and pushes five
/// nodes onto the global state registry through [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - state strings, descriptor addresses and the shared vtable are
/// explicit in the export.
pub unsafe fn register_course_clear_states_8060cbe0() {
    // observed: five parameter blocks at 0x807D3A50..0x807D3B00, stride 0x24.
    register_state_desc(
        crate::platform::rel(0x8082_3580),
        crate::platform::rel(0x807D_3B04), // dCourseClear_c::StateID_OnSatgeSetup
        crate::platform::rel(0x807D_3BD0),
        crate::platform::rel(0x807D_3A50),
        crate::platform::rel(0x8060_CFE0),
        crate::platform::rel(0x8082_3570),
    );
    register_state_desc(
        crate::platform::rel(0x8082_35C0),
        crate::platform::rel(0x807D_3B2C), // dCourseClear_c::StateID_OnSatgeAnimeEndCheck
        crate::platform::rel(0x807D_3BD0),
        crate::platform::rel(0x807D_3A74),
        crate::platform::rel(0x8060_CFE0),
        crate::platform::rel(0x8082_35B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3600),
        crate::platform::rel(0x807D_3B5C), // dCourseClear_c::StateID_Disp
        crate::platform::rel(0x807D_3BD0),
        crate::platform::rel(0x807D_3A98),
        crate::platform::rel(0x8060_CFE0),
        crate::platform::rel(0x8082_35F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3640),
        crate::platform::rel(0x807D_3B7C), // dCourseClear_c::StateID_ExitAnimeEndCheck
        crate::platform::rel(0x807D_3BD0),
        crate::platform::rel(0x807D_3ABC),
        crate::platform::rel(0x8060_CFE0),
        crate::platform::rel(0x8082_3630),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3680),
        crate::platform::rel(0x807D_3BA8), // dCourseClear_c::StateID_GoalDeMoEndWait
        crate::platform::rel(0x807D_3BD0),
        crate::platform::rel(0x807D_3AE0),
        crate::platform::rel(0x8060_CFE0),
        crate::platform::rel(0x8082_3670),
    );
}

/// Destroys one registered `dCourseClear_c` state object.
///
/// # Original
/// `FUN_8060cfe0`, `0x8060CFE0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060cfe0_FUN_8060cfe0.c`.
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
pub unsafe fn destroy_course_clear_state_8060cfe0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8060cb80` at `0x8060CB80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060cb80_FUN_8060cb80.c`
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
/// - Ghidra: `FUN_8060cb80` at `0x8060CB80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060cb80_FUN_8060cb80.c`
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
pub unsafe fn call_interface_slot_18_8060cb80(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8060cbb0` at `0x8060CBB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060cbb0_FUN_8060cbb0.c`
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
/// - Ghidra: `FUN_8060cbb0` at `0x8060CBB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060cbb0_FUN_8060cbb0.c`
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
pub unsafe fn call_interface_slot_c_8060cbb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
