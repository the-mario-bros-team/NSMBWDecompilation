//! `dDateFile_c`: 24 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DDateFile, FBase};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{DateFileElement};
use crate::game::layouts::{DateFileRecord};
use crate::game::layouts::{DateFileAnimation};
use crate::game::layouts::{CourseTimeUpElement};
use crate::game::layouts::{UirDateFileOwner};
use crate::game::layouts::{UirDateFilePad};
use crate::game::layouts::{UirDateFileRecordB};
use crate::game::layouts::{DateFileRow4};


/// Constructs a `dCourseTimeUp_c` screen object in place.
///
/// Runs `0x8006C420`, installs the class vtable `0x807D49D8`, initialises the
/// layout at `+0x74`, builds two five-element arrays of `0x128`-byte elements
/// at `+0x20C` and `+0x7D4`, and finishes the NW4R interface at `+0xDB4`.
/// The word at `+0xE44` copies the low nibble of the object's `+4` word.
///
/// # Original
/// `FUN_8060f490`, `0x8060F490`, 252 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060f490_FUN_8060f490.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable object storage; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes vtables, builds two element arrays through `0x802DC9A0`, and clears
/// the byte at `+0xE48`.
///
/// # Safety
/// `actor` must point to the full writable object.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dCourseTimeUp_c` table.
pub unsafe fn date_file_construct(actor: usize) -> usize {
    let date_file = DDateFile::at(actor);
    let fbase = FBase::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DDateFile::OFFSET_VPTR, crate::platform::rel(0x807D_49D8));
    abi_call1!(0x800C_8950, actor + DDateFile::OFFSET_LAYOUT);
    // observed: two five-element arrays sharing the element helpers below.
    abi_call5!(
        0x802D_C9A0,
        actor + 0x20C,
        crate::platform::rel(0x8060_F590u32),
        crate::platform::rel(0x8060_C0F0u32),
        0x128,
        5
    );
    abi_call5!(
        0x802D_C9A0,
        actor + 0x7D4,
        crate::platform::rel(0x8060_F590u32),
        crate::platform::rel(0x8060_C0F0u32),
        0x128,
        5
    );
    platform::write_u32(date_file.state_mgr_addr() as usize, crate::platform::rel(0x807D_4A58));
    UiStateMgr::at(actor + DDateFile::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DDateFile::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_4A88));
    UiStateMgr::at(actor + DDateFile::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_4AA0));
    UiStateMgr::at(actor + DDateFile::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DDateFile::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DDateFile::OFFSET_STATE_MGR + 0x18,
        actor + DDateFile::OFFSET_STATE_MGR + 0x4,
        actor + DDateFile::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_3958u32)
    );
    platform::write_u32(date_file.state_mgr_addr() as usize, crate::platform::rel(0x807D_4A28));
    date_file.set_unk_e48(0);
    date_file.set_unk_e44(fbase.params() & 0xF);
    actor
}

/// Constructs one `0x128`-byte `dCourseTimeUp_c` array element.
///
/// Installs the shared element vtable `0x80329958` and clears the element
/// fields at `+0x114..+0x124`.
///
/// # Original
/// `FUN_8060f590`, `0x8060F590`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8060f590_FUN_8060f590.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `element` - writable `0x128`-byte array element.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Writes the vtable and six cleared words/bytes.
///
/// # Safety
/// `element` must point to `0x128` writable bytes.
///
/// # Confidence
/// high - the body and offsets are explicit; the element role is
/// `// inferred:` from the `0x802DC9A0` call in [`date_file_construct`].
pub unsafe fn construct_date_file_element_8060f590(element: usize) -> usize {
    let element_fields = DateFileElement::at(element);
    let element_view = DateFileElement::at(element);
    // observed: `0x802D7AA0` is a main.dol base constructor; Ghidra drops its
    // receiver, but the call site leaves `r3 = param_1` untouched.
    platform::call1(0x802D_7AA0, element as u32);
    element_fields.set_unk_0(0x8032_9958);
    element_view.set_unk_114(0);
    element_view.set_unk_118(0);
    element_view.set_unk_11c(0);
    element_view.set_unk_11d(0);
    element_view.set_unk_120(0);
    element_view.set_unk_124(0);
    element
}

// ---------------------------------------------------------------------------
// Wave 53: `dDateFile_c` animation tail (0x80610020..0x80610320)
//
// The `dDateFile_c` screen is the date/file screen whose seven state
// descriptors are registered by [`register_date_file_states_806108b0`]. These eight methods drive the
// NW4R layout at `+0x74`, publish transitions through the interface object at
// `+0xD9C` (virtual `+0x18`), and raise the `+0xE4D` "layout changed" flag.
// `+0xDD8` is the screen's mode word and `+0xDF8`/`+0xDFC`/`+0xE00`/`+0xE04`
// are the text objects that receive the button/digit strings; the five pane
// pointers at `+0xE18..+0xE28` each expose their visible flag at `+0xBB` bit 0.
// ---------------------------------------------------------------------------

/// Starts the date-file screen's layout animation `2` and raises the update flag.
///
/// # Original
/// - Ghidra: `FUN_80610020` at `0x80610020` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610020_FUN_80610020.c`
///
/// # Arguments
/// * `screen` - `dDateFile_c` screen; layout at `+0x74`, update flag `+0xE4D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts layout animation `2` and writes `1` to the `+0xE4D` flag byte.
///
/// # Safety
/// `screen` and its layout object must be live.
///
/// # Confidence
/// high - the animation index and the flag store are literal.
pub unsafe fn date_file_initialize_state_hit_anime_end_wait(screen: usize) {
    let date_file = DDateFile::at(screen);
    abi_call3!(0x800C_92F0, screen + DDateFile::OFFSET_LAYOUT, 2, 0);
    date_file.set_unk_e4d(1);
}

/// Chooses between `ActionWait` and `InterruptSaveMarkExit` after the layout ends.
///
/// # Original
/// - Ghidra: `FUN_80610060` at `0x80610060` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610060_FUN_80610060.c`
///
/// # Arguments
/// * `screen` - `dDateFile_c` screen; layout `+0x74`, interface `+0xD9C`,
///   flags `+0xE4B`/`+0xE4E`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle it transitions to descriptor
/// `0x80823998` (`dDateFile_c::StateID_ActionWait`) when either `+0xE4B` or
/// `+0xE4E` is clear, otherwise to `0x80823A58`
/// (`dDateFile_c::StateID_InterruptSaveMarkExit`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the idle guard, both flags and both descriptor addresses are literal.
pub unsafe fn date_file_execute_state_hit_anime_end_wait(screen: usize) {
    let date_file = DDateFile::at(screen);
    if abi_call2!(0x800C_9610, screen + DDateFile::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        if date_file.unk_e4b() == 0 || date_file.unk_e4e() == 0 {
            vmethod1(screen + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3998));
        } else {
            vmethod1(screen + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3A58));
        }
    }
}

/// Starts layout animations `5` and `6` and raises the `+0xE4D` update flag.
///
/// # Original
/// - Ghidra: `FUN_80610100` at `0x80610100` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610100_FUN_80610100.c`
///
/// # Arguments
/// * `screen` - `dDateFile_c` screen; layout at `+0x74`, flag at `+0xE4D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Launches animation `5`, launches animation `6` and writes `1` to `+0xE4D`.
///
/// # Safety
/// `screen` and its layout object must be live.
///
/// # Confidence
/// high - both animation ids and the store are literal.
pub unsafe fn date_file_initialize_state_interrupt_save_mark_exit(screen: usize) {
    let date_file = DDateFile::at(screen);
    abi_call2!(0x800C_9490, screen + DDateFile::OFFSET_LAYOUT, 5);
    abi_call3!(0x800C_92F0, screen + DDateFile::OFFSET_LAYOUT, 6, 0);
    date_file.set_unk_e4d(1);
}

/// Returns to `ActionWait` once the date-file layout animation finishes.
///
/// # Original
/// - Ghidra: `FUN_80610150` at `0x80610150` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610150_FUN_80610150.c`
///
/// # Arguments
/// * `screen` - `dDateFile_c` screen; layout `+0x74`, interface `+0xD9C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When animation `0xFFFFFFFF` is idle, transitions to `0x80823998`
/// (`dDateFile_c::StateID_ActionWait`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn date_file_execute_state_interrupt_save_mark_exit(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DDateFile::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3998));
    }
}

/// Restarts layout animation `3` and raises the `+0xE4D` update flag.
///
/// # Original
/// - Ghidra: `FUN_806101c0` at `0x806101c0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806101c0_FUN_806101c0.c`
///
/// # Arguments
/// * `screen` - `dDateFile_c` screen; layout at `+0x74`, flag at `+0xE4D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Launches animation `3` and writes `1` to the `+0xE4D` flag byte.
///
/// # Safety
/// `screen` and its layout object must be live.
///
/// # Confidence
/// high - the two-argument animation call and the store are literal.
pub unsafe fn date_file_initialize_state_select_copy_file_anime_start(screen: usize) {
    let date_file = DDateFile::at(screen);
    abi_call2!(0x800C_9380, screen + DDateFile::OFFSET_LAYOUT, 3);
    date_file.set_unk_e4d(1);
}

/// Finishes animation `3`, starts animation `4` and raises the update flag.
///
/// # Original
/// - Ghidra: `FUN_80610230` at `0x80610230` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610230_FUN_80610230.c`
///
/// # Arguments
/// * `screen` - `dDateFile_c` screen; layout at `+0x74`, flag at `+0xE4D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// If animation `3` is still running it is restarted with the two-argument
/// animation call; animation `4` is then launched and `+0xE4D` is set to `1`.
///
/// # Safety
/// `screen` and its layout object must be live.
///
/// # Confidence
/// high - the guard and all three animation operations are literal.
pub unsafe fn date_file_initialize_state_off_anime_end_wait(screen: usize) {
    let date_file = DDateFile::at(screen);
    if abi_call2!(0x800C_9610, screen + DDateFile::OFFSET_LAYOUT, 3) != 0 {
        abi_call2!(0x800C_9490, screen + DDateFile::OFFSET_LAYOUT, 3);
    }
    abi_call3!(0x800C_92F0, screen + DDateFile::OFFSET_LAYOUT, 4, 0);
    date_file.set_unk_e4d(1);
}

/// Selects `OnAnimeEndWait` while the mode word is 1, otherwise `ActionWait`.
///
/// # Original
/// - Ghidra: `FUN_80610290` at `0x80610290` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610290_FUN_80610290.c`
///
/// # Arguments
/// * `screen` - `dDateFile_c` screen; layout `+0x74`, interface `+0xD9C`,
///   mode word `+0xDD8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Transitions to `0x808239D8` (`dDateFile_c::StateID_OnAnimeEndWait`) when
/// `+0xDD8 == 1`; otherwise, when animation `0xFFFFFFFF` is idle, transitions
/// to `0x80823998` (`dDateFile_c::StateID_ActionWait`).
///
/// # Safety
/// `screen`, its layout and the interface object must be live.
///
/// # Confidence
/// high - the mode test and both descriptors are literal.
pub unsafe fn date_file_execute_state_off_anime_end_wait(screen: usize) {
    let date_file = DDateFile::at(screen);
    if (date_file.unk_dd8() as i32) == 1 {
        vmethod1(screen + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_39D8));
    } else if abi_call2!(0x800C_9610, screen + DDateFile::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3998));
    }
}

/// Destroys one `dDateFile_c` helper element with its `+0x18` part.
///
/// # Original
/// - Ghidra: `FUN_8060f6d0` at `0x8060F6D0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060f6d0_FUN_8060f6d0.c`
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
/// medium - the teardown call and guards are literal; the release argument is
/// restored from the sibling `0x8060E390` export.
pub unsafe fn destroy_date_file_element_8060f6d0(element: usize, free: i32) -> usize {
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

/// Loads the `dateFile_09.brlyt` layout for `dDateFile_c`.
///
/// # Original
/// - Ghidra: `FUN_8060f8b0` at `0x8060F8B0` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060f8b0_FUN_8060f8b0.c`
///
/// # Arguments
/// * `actor` - the date-file screen; layout `+0x74`, vtable `+0x7C`, pane
///   handles `+0xDDC..+0xE18`, file counts `+0xE08`/`+0xE0C`, current file
///   `+0xE44`.
///
/// # Returns
/// `true` when the archive opened, `false` otherwise.
///
/// # Side effects
/// Opens `dateFile.arc`, loads the layout, binds the `onDateFile` animation,
/// the `A00_dateFile` group, the `N_dateFile_00`/`W_select_00`/
/// `T_worldNumber_00`/`P_Star_00` panes, and writes the two file counts with
/// `0x800B3BE0`.
///
/// # Safety
/// `actor` must point to a live screen and the NW4R layout API must be ready.
///
/// # Confidence
/// high - every archive/layout/pane name, pane count and field offset is
/// literal.
pub unsafe fn load_date_file_layout_8060f8b0(actor: usize) -> bool {
    let date_file = DDateFile::at(actor);
    let loaded = abi_call3!(0x800C_8CB0, actor + DDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_4980u32), 0);
    if loaded != 0 {
        // observed: the vtable word is at +0x7C while `this` is +0x74.
        let vtable = date_file.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, actor + DDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_4998u32), 0);
        // unknown: 0x800C8FB0 binds the `onDateFile` layout animation.
        abi_call3!(0x800C_8FB0, actor + DDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_477Cu32), 7);
        // unknown: 0x800C90F0 binds an animation group; 0x807C69FC is shared.
        abi_call4!(0x800C_90F0, actor + DDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_47B4u32), crate::platform::rel(0x807C_69FCu32), 7);
        // unknown: 0x80007220 reads the current animation id.
        let animation = abi_call1!(0x8000_7220, actor + DDateFile::OFFSET_LAYOUT);
        date_file.set_unk_ddc(animation);
        // unknown: 0x800C8D60 binds a numeric/word pane group.
        abi_call4!(0x800C_8D60, actor + DDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_4808u32), actor + 0xDE0, 4);
        // unknown: 0x800C8DD0 binds the world-select pane pair.
        abi_call4!(0x800C_8DD0, actor + DDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_4830u32), actor + 0xDF0, 2);
        // unknown: 0x800C8EB0 binds the `T_worldNumber_00` text group.
        abi_call4!(0x800C_8EB0, actor + DDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_48C0u32), actor + 0xDF8, 8);
        // unknown: 0x800C8E40 binds the ten `P_Star_00` pane handles.
        abi_call4!(0x800C_8E40, actor + DDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_4958u32), actor + 0xE18, 10);
        // observed: both calls format the current file number plus one.
        let primary = crate::platform::GuestLocal::new( (date_file.unk_e44() as i32) + 1);
        abi_call3!(
            0x800B_3BE0,
            (primary.as_ptr() as *const i32) as u32,
            date_file.unk_e08(),
            0
        );
        let secondary = crate::platform::GuestLocal::new( (date_file.unk_e44() as i32) + 1);
        abi_call3!(
            0x800B_3BE0,
            (secondary.as_ptr() as *const i32) as u32,
            date_file.unk_e0c(),
            0
        );
    }
    loaded != 0
}

/// Resets the date-file screen for its opening animation.
///
/// # Original
/// - Ghidra: `FUN_8060fce0` at `0x8060FCE0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060fce0_FUN_8060fce0.c`
///
/// # Arguments
/// * `actor` - the date-file screen; layout `+0x74`, animation object
///   `+0xDDC`, channel owner `+0x1F8`, flags `+0xE4B`/`+0xE4E`, scale
///   `+0xE40`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two animation constants into the `+0xDDC` object, clears
/// `+0xE4E`, stops the layout, and when `+0xE4B` is set selects animation `5`
/// and pushes the `+0xE40` float into the channel at `+0x1F8 + 0xC8`.
///
/// # Safety
/// `actor`, its layout and the channel object must be live.
///
/// # Confidence
/// medium - the stores, the animation id and the channel calls are literal;
/// the channel helper `0x801637D0` is identified by the same call shape used in
/// the wave-16 screen writer.
pub unsafe fn date_file_initialize_state_initial_setup(actor: usize) {
    let date_file = DDateFile::at(actor);
    let animation = date_file.unk_ddc() as usize;
    let animation_view = DateFileAnimation::at(animation);
    animation_view.set_unk_44(platform::read_u32(crate::platform::rel(0x807C_6A18usize)));
    animation_view.set_unk_48(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_6A1Cusize))));
    date_file.set_unk_e4e(0);
    abi_call1!(0x800C_9500, actor + DDateFile::OFFSET_LAYOUT);
    if date_file.unk_e4b() != 0 {
        abi_call2!(0x800C_9380, actor + DDateFile::OFFSET_LAYOUT, 5);
        // observed: decimal 200 in the export is the channel word at +0xC8.
        let channel = date_file.layout().groups() as usize + 0xC8;
        // unknown: 0x801637D0 copies one float into the channel object.
        let set_float = crate::platform::guest_fn!(0x8016_37D0usize, fn(f32, u32));
        set_float(date_file.unk_e40(), platform::read_u32(channel));
        abi_call1!(0x8016_44D0, channel);
    }
    abi_call3!(0x800C_93D0, actor + DDateFile::OFFSET_LAYOUT, 0, 0);
}

/// Runs one date-file screen transition step.
///
/// # Original
/// - Ghidra: `FUN_8060fe20` at `0x8060FE20` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060fe20_FUN_8060fe20.c`
///
/// # Arguments
/// * `actor` - the date-file screen; pending action `+0xDD8`, interface
///   `+0xD9C`, layout `+0x74`, file object `+0xDE0`, flag `+0xE49`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches on `+0xDD8`: events `0x808239D8`/`0x80823A18`/`0x80823A98`/
/// `0x80823AD8`, event `0x80823958` plus a flag clear, animation/frame stop
/// for the save transition, or the scene resume `0x8010C780`.
///
/// # Safety
/// `actor`, the interface object and the referenced managers must be live.
///
/// # Confidence
/// high - every case value, event pointer and call is literal.
pub unsafe fn date_file_execute_state_action_wait(actor: usize) {
    let date_file = DDateFile::at(actor);
    match date_file.unk_dd8() as i32 {
        1 => {
            vmethod1(actor + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_39D8));
        }
        2 => {
            vmethod1(actor + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3A18));
        }
        3 => {
            vmethod1(actor + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3A98));
        }
        4 => {
            vmethod1(actor + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3AD8));
        }
        5 => {
            vmethod1(actor + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3958));
            date_file.set_unk_e49(0);
        }
        6 => {
            abi_call3!(0x800C_93D0, actor + DDateFile::OFFSET_LAYOUT, 4, 0);
            abi_call3!(
                0x800B_44D0,
                date_file.unk_de0(),
                1,
                0
            );
            date_file.set_unk_dd8(0);
        }
        7 => {
            abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 1);
            date_file.set_unk_dd8(0);
        }
        _ => {}
    }
}

/// Shows the date-file save pane at frame `0`.
///
/// # Original
/// - Ghidra: `FUN_8060ff70` at `0x8060FF70` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ff70_FUN_8060ff70.c`
///
/// # Arguments
/// * `actor` - the date-file screen; layout `+0x74`, state byte `+0xE4D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Selects pane animation `0` at frame `0` and writes `1` at `+0xE4D`.
///
/// # Safety
/// `actor` must point to a live screen.
///
/// # Confidence
/// high - the frame write and the flag store are literal.
pub unsafe fn date_file_initialize_state_on_anime_end_wait(actor: usize) {
    let date_file = DDateFile::at(actor);
    abi_call3!(0x800C_92F0, actor + DDateFile::OFFSET_LAYOUT, 0, 0);
    date_file.set_unk_e4d(1);
}

/// Posts the date-file close event when its animation has finished.
///
/// # Original
/// - Ghidra: `FUN_8060ffb0` at `0x8060FFB0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060ffb0_FUN_8060ffb0.c`
///
/// # Arguments
/// * `actor` - the date-file screen; layout `+0x74`, interface `+0xD9C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts event `0x80823998` when `0x800C9610` reports `0`.
///
/// # Safety
/// `actor` and the interface object must be live.
///
/// # Confidence
/// high - the query, the compare and the event are literal.
pub unsafe fn date_file_execute_state_on_anime_end_wait(actor: usize) {
    if abi_call2!(0x800C_9610, actor + DDateFile::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(actor + DDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_3998));
    }
}

/// Releases a resource owner when it is non-null and the count is positive.
///
/// Same 16-instruction leaf as [`free_object_when_flagged_8060a040`]; the shipped image carries one
/// copy per owning class.
///
/// # Original
/// - Ghidra: `FUN_8060f630` at `0x8060F630` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060f630_FUN_8060f630.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the release call runs only when it is above
///   zero.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be a live owner accepted by `0x802B9280`.
///
/// # Confidence
/// high - the null test, the signed `amount > 0` test and the single callee are
/// literal.
pub unsafe fn free_object_when_flagged_8060f630(this: usize, amount: i32) -> usize {
    if this != 0 && amount > 0 {
        // unknown: 0x802B9280 is the heap release entry used by this family.
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Spawns the two title-star effects on the five map panes.
///
/// Runs only when `+0xE4F` is set, `+0xE50` is clear and the camera record at
/// `+0xDDC` reports `+0x48 >= 1.0`. For each of the five panes whose
/// `0xE18[i]` object has bit `0` set in its `+0xBB` byte, it copies the twelve
/// words at `0xE2C[i] + 0x84..+0xB0` into a 4x4 record whose first row is
/// `(x, y, 0.0, <unset>)` and submits it through `0x800B37E0` before calling
/// virtual slot `+0xA0` with `Wm_2d_titlestar01` (pane object `+0x20C`) and
/// `Wm_2d_titlestar02` (pane object `+0x7D4`).
///
/// # Original
/// - Ghidra: `FUN_8060fb50` at `0x8060FB50` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8060fb50_FUN_8060fb50.c`
///
/// # Arguments
/// * `this` - the world-select map screen. Recovered from the `0x802DCD68`
///   register-save thunk (Ghidra prints `void`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds five stack records and issues ten effect spawns; writes no field of
/// `this`.
///
/// # Safety
/// `this` must be live, `+0xDDC` must hold a camera record readable through
/// `+0x48`, and `0xE18[i]`/`0xE2C[i]` must be valid for all five slots.
///
/// # Confidence
/// high - the record layout is word-for-word the translated
/// [`spawn_multiclear_effect_80630e60`] builder (`w0 = src+0x90`, `w1 = src+0xA0`, `w4..w15 =
/// src+0x84..+0xB0`, duplicates at `w7`/`w11`) and both effect names
/// (`0x807D49AC`, `0x807D49C0`) were read from the REL. The export's
/// `in_f31`/`psq_st` text is the compiler f31 save bracket on GQR0.
pub unsafe fn spawn_title_star_effects_8060fb50(this: usize) {
    let date_file = DDateFile::at(this);
    if date_file.unk_e4f() == 0 {
        return;
    }
    if date_file.unk_e50() != 0 {
        return;
    }
    let camera = date_file.unk_ddc() as usize;
    let animation_view = DateFileAnimation::at(camera);
    // observed: 0x807C6A18 is 1.0; the body runs only for `>= 1.0`.
    if animation_view.unk_48() < platform::read_f32(crate::platform::rel(0x807C_6A18)) {
        return;
    }

    let pane_a = this + 0x20C;
    let pane_b = this + 0x7D4;
    let zero = platform::read_f32(crate::platform::rel(0x807C_69F8)); // 0.0

    for slot in 0..5usize {
        let owner = DateFileRow4::at(this + slot * 4).unk_e18() as usize;
        let owner_fields = UirDateFileOwner::at(owner);
        if owner_fields.unk_bb() & 1 == 0 {
            continue;
        }

        let source = DateFileRow4::at(this + slot * 4).unk_e2c() as usize;
        let mut record = crate::platform::GuestLocal::new( [0u32; 16]);
        record[0] = LytPane::at(source as usize).glb_mtx_03().to_bits();
        record[1] = LytPane::at(source as usize).glb_mtx_13().to_bits();
        record[2] = zero.to_bits();
        // unknown: slot 3 is never written by the export; zero-filled here.
        record[4] = LytPane::at(source as usize).glb_mtx_00().to_bits();
        record[5] = LytPane::at(source as usize).glb_mtx_01().to_bits();
        record[6] = LytPane::at(source as usize).glb_mtx_02().to_bits();
        record[7] = record[0];
        record[8] = LytPane::at(source as usize).glb_mtx_10().to_bits();
        record[9] = LytPane::at(source as usize).glb_mtx_11().to_bits();
        record[10] = LytPane::at(source as usize).glb_mtx_12().to_bits();
        record[11] = record[1];
        record[12] = LytPane::at(source as usize).glb_mtx_20().to_bits();
        record[13] = LytPane::at(source as usize).glb_mtx_21().to_bits();
        record[14] = LytPane::at(source as usize).glb_mtx_22().to_bits();
        record[15] = LytPane::at(source as usize).glb_mtx_23().to_bits();

        // unknown: 0x800B37E0 prepares the 0x40-byte effect parameter record.
        abi_call2!(0x800B_37E0, record.as_mut_ptr() as u32, 0);

        let first = pane_a + slot * 0x128;
        let first_slot = platform::read_u32(platform::read_u32(first) as usize + 0xA0) as usize;
        abi_call6!(
            first_slot,
            first,
            crate::platform::rel(0x807D_49ACu32), // "Wm_2d_titlestar01"
            0,
            record.as_mut_ptr() as u32,
            0,
            0,
        );

        let second = pane_b + slot * 0x128;
        let second_slot = platform::read_u32(platform::read_u32(second) as usize + 0xA0) as usize;
        abi_call6!(
            second_slot,
            second,
            crate::platform::rel(0x807D_49C0u32), // "Wm_2d_titlestar02"
            0,
            record.as_mut_ptr() as u32,
            0,
            0,
        );
    }
}

/// Destroys the `+0x18` sub-object and optionally releases the storage.
///
/// The raw words are instruction-for-instruction identical to [`destroy_member_then_free_when_flagged_806357e0`]
/// apart from the two `bl` displacements, so the body is the same deleting
/// destructor shape the module already uses for this family.
///
/// # Original
/// - Ghidra: `FUN_8060f670` at `0x8060F670` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8060f670_FUN_8060f670.c`
///
/// # Arguments
/// * `state` - object with a constructed sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged (`mr r3,r30` in the epilogue).
///
/// # Side effects
/// Calls `0x8015_F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B_9280`.
///
/// # Safety
/// `state` must be null or a live allocation whose `+0x18` sub-object is
/// constructed.
///
/// # Confidence
/// high - `cmpi`/`beq` guards, `addic. r3,r3,24` and `bc 4,1` (`ble` over the
/// release) are literal, and the twin at `0x806357E0` is already translated.
pub unsafe fn destroy_member_then_free_when_flagged_8060f670(state: usize, free: i32) -> usize {
    if state != 0 {
        // observed: `addic. r3,r3,24` is the compiler's null test on `state + 0x18`.
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            // observed: Ghidra prints `func_0x802b9280()`; `mr r3,r30` precedes it.
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}


/// Registers the seven `dDateFile_c` states.
///
/// The names are `InitialSetup`, `ActionWait`, `OnAnimeEndWait`,
/// `HitAnimeEndWait`, `InterruptSaveMarkExit`, `SelectCopyFileAnimeStart` and
/// `OffAnimeEndWait`.
///
/// # Original
/// `FUN_806108b0`, `0x806108B0`, 1,388 bytes,
/// `work/ghidra/rel-d_basesNP/export/806108b0_FUN_806108b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes seven descriptors at `0x80823958..0x80823B04` and seven nodes.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - state strings, shared vtable `0x807D4D48` and parameter blocks are
/// explicit.
pub unsafe fn register_date_file_states_806108b0() {
    register_state_desc(
        crate::platform::rel(0x8082_3958),
        crate::platform::rel(0x807D_4C34), // dDateFile_c::StateID_InitialSetup
        crate::platform::rel(0x807D_4D48),
        crate::platform::rel(0x807D_4B38),
        crate::platform::rel(0x8061_0E20),
        crate::platform::rel(0x8082_3948),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3998),
        crate::platform::rel(0x807D_4C58), // dDateFile_c::StateID_ActionWait
        crate::platform::rel(0x807D_4D48),
        crate::platform::rel(0x807D_4B5C),
        crate::platform::rel(0x8061_0E20),
        crate::platform::rel(0x8082_3988),
    );
    register_state_desc(
        crate::platform::rel(0x8082_39D8),
        crate::platform::rel(0x807D_4C78), // dDateFile_c::StateID_OnAnimeEndWait
        crate::platform::rel(0x807D_4D48),
        crate::platform::rel(0x807D_4B80),
        crate::platform::rel(0x8061_0E20),
        crate::platform::rel(0x8082_39C8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3A18),
        crate::platform::rel(0x807D_4C9C), // dDateFile_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_4D48),
        crate::platform::rel(0x807D_4BA4),
        crate::platform::rel(0x8061_0E20),
        crate::platform::rel(0x8082_3A08),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3A58),
        crate::platform::rel(0x807D_4CC4), // dDateFile_c::StateID_InterruptSaveMarkExit
        crate::platform::rel(0x807D_4D48),
        crate::platform::rel(0x807D_4BC8),
        crate::platform::rel(0x8061_0E20),
        crate::platform::rel(0x8082_3A48),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3A98),
        crate::platform::rel(0x807D_4CF0), // dDateFile_c::StateID_SelectCopyFileAnimeStart
        crate::platform::rel(0x807D_4D48),
        crate::platform::rel(0x807D_4BEC),
        crate::platform::rel(0x8061_0E20),
        crate::platform::rel(0x8082_3A88),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3AD8),
        crate::platform::rel(0x807D_4D20), // dDateFile_c::StateID_OffAnimeEndWait
        crate::platform::rel(0x807D_4D48),
        crate::platform::rel(0x807D_4C10),
        crate::platform::rel(0x8061_0E20),
        crate::platform::rel(0x8082_3AC8),
    );
}

/// Destroys one registered `dDateFile_c` state object.
///
/// # Original
/// `FUN_80610e20`, `0x80610E20`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80610e20_FUN_80610e20.c`.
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
pub unsafe fn destroy_date_file_state_80610e20(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Fills one save file's card: two numbers and the star panes.
///
/// # Original
/// - Ghidra: `FUN_80610320` at `0x80610320` (488 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610320_FUN_80610320.c`
///
/// # Arguments
/// * `screen` - `dDateFile_c` screen; text objects `+0xDF8`/`+0xDFC` and
///   `+0xE00`/`+0xE04`, pane pointers `+0xE18..+0xE28`.
/// * `pad` - despite the name, one save file's record (the caller gets it from
///   the save image through `0x800E0380`/`0x800E03B0`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one more than the highest index `8..0` whose byte `+0x32 + index` has
/// bit 0 (`0x800CE350`) into the `+0xDFC` text, and the byte `+0x22`
/// (`0x800CE0B0`) into `+0xE04`. Then hides five panes and shows those whose
/// bit `0x02/0x04/0x08/0x10/0x20` is set in the record's byte `+2`.
///
/// # Safety
/// `screen` and `pad` must be live; the five pane pointers must be non-null.
///
/// # Confidence
/// high - the scan, both format calls and the five bit branches are literal;
/// reading the index as the world and the panes as stars is `// inferred:`.
pub unsafe fn render_pressed_button_digit_80610320(screen: usize, pad: usize) {
    let pad_fields = UirDateFilePad::at(pad);
    let date_file = DDateFile::at(screen);
    let text_token = call0_ret(0x800C_DC60);

    // observed: the loop stops at the highest index in `8..0` whose query is
    // non-zero, leaving `count` at index + 1; no hit leaves it at 0.
    let mut count = crate::platform::GuestLocal::<i32>::new( 9);
    let mut index: i32 = 8;
    loop {
        if (abi_call3!(0x800C_E350, pad, index as u32, 1) & 0xFF) != 0 {
            break;
        }
        index -= 1;
        *count -= 1;
        if index < 0 {
            break;
        }
    }
    let count_ptr = (count.as_ptr() as *const i32) as u32;
    abi_call3!(
        0x800B_3BE0,
        count_ptr,
        date_file.unk_dfc(),
        1
    );
    abi_call5!(
        0x800C_9A60,
        date_file.unk_df8(),
        text_token,
        0x32,
        0xF,
        0
    );

    let face = crate::platform::GuestLocal::new( abi_call2!(0x800C_E0B0, pad, 0) & 0xFF);
    let face_ptr = (face.as_ptr() as *const u32) as u32;
    abi_call4!(
        0x800B_3B60,
        face_ptr,
        crate::platform::rel(0x807D_49D4u32),
        date_file.unk_e04(),
        1
    );
    abi_call5!(
        0x800C_9A60,
        date_file.unk_e00(),
        text_token,
        0x32,
        0x12,
        0
    );

    // observed: each of the five panes hides by clearing bit 0 of its `+0xBB`
    // visibility byte.
    let pane_offsets = [0xE18usize, 0xE1C, 0xE20, 0xE24, 0xE28];
    for offset in pane_offsets {
        let pane = platform::read_u32(screen + offset) as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }
    let pad_bits = [0x02u8, 0x04, 0x08, 0x10, 0x20];
    for (slot, mask) in pad_bits.iter().enumerate() {
        if pad_fields.unk_2() & mask != 0 {
            let pane = platform::read_u32(screen + pane_offsets[slot]) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
        }
    }
}

/// Refreshes the date-file screen's two pad-status flags and the matching panes.
///
/// Reads the current file index `+0xE44`, asks the save-file manager
/// (`[0x8042A040]`) for the two per-file records through `0x800E0380` and
/// `0x800E03B0`, and publishes bit 0 of each record's `+2` status byte into
/// `+0xE4A`/`+0xE4B`. The `+0xE4B` branch stops the closed pane, starts
/// animation `5`, pushes the `+0xE40` float into the channel at
/// `[+0x1F8] + 0xC8`, starts animation `6` and reveals `+0xDEC`.
///
/// # Original
/// - Ghidra: `FUN_80610510` at `0x8061_0510` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610510_FUN_80610510.c`
///
/// # Arguments
/// * `screen` - `dDateFile_c` screen; layout `+0x74`, channel owner `+0x1F8`,
///   panes `+0xDEC`/`+0xDE4`/`+0xDE8`, text panes `+0xE10`/`+0xE14`, file index
///   `+0xE44`, flags `+0xE4A`/`+0xE4B`/`+0xE4F`, scale `+0xE40`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two flags and `+0xE4F`, optionally starts layout animations `5`
/// and `6`, sets channel `+0xC8`, toggles bit 0 of five panes' `+0xBB` byte,
/// writes two text rows through `0x800C9A60`, and renders the pressed button
/// through [`render_pressed_button_digit_80610320`].
///
/// # Safety
/// `screen`, the manager global `0x8042A040`, its two records and every pane
/// pointer must be live.
///
/// # Confidence
/// high - every offset, mask, animation id, text id and call is literal;
/// `observed:` the `0x802DCD6C` prologue is the compiler register-save thunk
/// (Ghidra prints `void`, the incoming `r3` is `screen`), and the record `+2`
/// bit roles are `// inferred:` from [`render_pressed_button_digit_80610320`], which takes the same
/// record as its pad argument.
pub unsafe fn refresh_date_file_save_flags_80610510(screen: usize) {
    let date_file = DDateFile::at(screen);
    let manager = platform::read_u32(0x8042_A040);
    // observed: `lwz` + `extsb` sign-extends the low byte of the index word.
    let index = (date_file.unk_e44() as i32) as i8 as u32;
    let record_a = abi_call2!(0x800E_0380, manager, index) as usize;
    let record_view = DateFileRecord::at(record_a);
    let record_b = abi_call2!(0x800E_03B0, manager, index) as usize;
    let record_b_fields = UirDateFileRecordB::at(record_b);
    let token = call0_ret(0x800C_DC60);

    date_file.set_unk_e4f(0);
    let flag_b = record_b_fields.unk_2() & 1 == 0;
    let flag_a = !flag_b && record_view.unk_2() & 1 != 0;
    date_file.set_unk_e4a(flag_a as u8);
    date_file.set_unk_e4b(flag_b as u8);

    if flag_b {
        abi_call2!(0x800C_9380, screen + DDateFile::OFFSET_LAYOUT, 5);
        let channel = date_file.layout().groups() as usize + 0xC8;
        // unknown: 0x801637D0 copies one float into the channel object.
        let set_float = crate::platform::guest_fn!(0x8016_37D0usize, fn(f32, u32));
        set_float(
            date_file.unk_e40(),
            platform::read_u32(channel),
        );
        abi_call1!(0x8016_44D0, channel);
        abi_call3!(0x800C_93D0, screen + DDateFile::OFFSET_LAYOUT, 6, 0);
        let pane = date_file.unk_dec() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
    } else {
        let pane = date_file.unk_dec() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }

    if flag_a {
        let pane = date_file.unk_de4() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        let pane = date_file.unk_de8() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
        abi_call5!(
            0x800C_9A60,
            date_file.unk_e10(),
            token,
            0x32,
            0x11,
            0
        );
        abi_call5!(
            0x800C_9A60,
            date_file.unk_e14(),
            token,
            0x32,
            0x11,
            0
        );
    } else {
        let pane = date_file.unk_de4() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE | 1);
        let pane = date_file.unk_de8() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        if flag_b {
            crate::platform::in_frame(crate::platform::rel(0x8061_0320u32), || render_pressed_button_digit_80610320(screen, record_b));
        } else {
            if record_view.unk_2() & 0x40 == 0 {
                date_file.set_unk_e4f(1);
            }
            crate::platform::in_frame(crate::platform::rel(0x8061_0320u32), || render_pressed_button_digit_80610320(screen, record_a));
        }
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80610850` at `0x80610850` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610850_FUN_80610850.c`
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
/// - Ghidra: `FUN_80610850` at `0x80610850` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610850_FUN_80610850.c`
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
pub unsafe fn call_interface_slot_18_80610850(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80610880` at `0x80610880` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610880_FUN_80610880.c`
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
/// - Ghidra: `FUN_80610880` at `0x80610880` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80610880_FUN_80610880.c`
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
pub unsafe fn call_interface_slot_c_80610880(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
