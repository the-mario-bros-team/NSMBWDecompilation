//! `dYesNoWindow_c`: 27 functions.
//!
//! Moved from `src/game/profile.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::profile::*;
use crate::game::layouts::{DYesNoWindow};
use crate::game::layouts::{MenuStateDescriptor};
use crate::game::layouts::{UirYesNoWindowFlags};
use crate::game::layouts::{YesNoWindowRow4};


// ---------------------------------------------------------------------------
// Yes/no window object lifecycle
// ---------------------------------------------------------------------------

/// Constructs the yes/no window object.
///
/// The constructor runs the `main.dol` base constructor, installs the window
/// vtable at `+0x60`, constructs the embedded `lyt` layout at `+0x70`, builds
/// four interface sub-objects at `+0x208..+0x214`, constructs the state manager
/// at `+0x220` with the `InitWait` descriptor, and finally replaces the
/// `+0x208` interface vtable with the state-manager vtable.
///
/// # Original
/// - Ghidra: `FUN_805005f0` at `0x805005F0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805005f0_FUN_805005f0.c`
/// - synthetic base: 0x80500000
/// - observed: vtable stores `0x80503470`, `0x805034F0`, `0x80503580`,
///   `0x80503520`, `0x80503538`, final `0x805034C0`; call
///   `0x8015FC90(obj+0x220, obj+0x20C, obj+0x210, 0x80503918)`.
/// - inferred: `0x8015FC90` is the state-manager constructor; it writes the
///   vtable at `+0x220` and receives the initial descriptor.
///
/// # Arguments
/// - `param_1`: storage for the object (at least `0x29B` bytes).
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Writes vtables and interface pointers throughout the object, constructs the
/// NW4R layout, and constructs the state manager. The `+0x208` word is written
/// twice: first `0x805034F0`, then `0x805034C0`.
///
/// # Safety
/// `param_1` must point to writable storage large enough for the object and the
/// `main.dol` constructors must be available.
///
/// # Confidence
/// high - every store and call is observed; the class boundary is inferred from
/// the vtable addresses.
pub unsafe fn yes_no_window_ctor(param_1: usize) -> usize {
    let window = DYesNoWindow::at(param_1);
    // observed: 0x8006C420 takes the object in r3 (main.dol base constructor,
    // confirmed in 8006c420_FUN_8006c420.c). Ghidra printed no argument here.
    call1(0x8006_C420, param_1 as u32);
    write_u32(param_1 + DYesNoWindow::OFFSET_VPTR, crate::platform::rel(0x8050_3470));
    call1(0x800C_8950, window.layout().addr);
    write_u32(window.state_mgr_addr() as usize, crate::platform::rel(0x8050_34F0));
    write_u32(param_1 + DYesNoWindow::OFFSET_STATE_MGR + 0x4, crate::platform::rel(0x8050_3580));
    write_u32(param_1 + DYesNoWindow::OFFSET_STATE_MGR + 0x8, crate::platform::rel(0x8050_3520));
    write_u32(param_1 + DYesNoWindow::OFFSET_STATE_MGR + 0xC, crate::platform::rel(0x8050_3538));
    write_u32(param_1 + DYesNoWindow::OFFSET_STATE_MGR + 0x10, param_1 as u32);
    write_u32(param_1 + DYesNoWindow::OFFSET_STATE_MGR + 0x14, 0);

    // inferred: 0x8015FC90 is the state-manager constructor; its extra
    // arguments are the two interface sub-objects and the initial descriptor.
    // The Ghidra main.dol export only proves that it writes a vtable.
    call4(
        0x8015_FC90,
        (param_1 + DYesNoWindow::OFFSET_STATE_MGR + 0x18) as u32,
        (param_1 + DYesNoWindow::OFFSET_STATE_MGR + 0x4) as u32,
        (param_1 + DYesNoWindow::OFFSET_STATE_MGR + 0x8) as u32,
        crate::platform::rel(0x8050_3918),
    );

    window.set_unk_294(0);
    write_u32(window.state_mgr_addr() as usize, crate::platform::rel(0x8050_34C0));
    param_1
}


/// State-record cleanup callback: runs the base destructor and optionally frees
/// the object.
///
/// The base destructor call is unconditional when the object is non-null; the
/// deallocation wrapper only runs when the delete flag is positive. The
/// function still returns the (possibly freed) pointer, matching the original
/// deleting-destructor convention.
///
/// # Original
/// - Ghidra: `FUN_80501fb0` at `0x80501FB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501fb0_FUN_80501fb0.c`
/// - synthetic base: 0x80500000
/// - observed: `func_0x8015f800(param_1, 0); if (0 < param_2)
///   func_0x802b9280(param_1);`
///
/// # Arguments
/// - `param_1`: state descriptor object.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`, even when it was released.
///
/// # Side effects
/// Calls `0x8015F800` (base destructor) and, when `param_2 > 0`, `0x802B9280`
/// (deallocation wrapper).
///
/// # Safety
/// `param_1` must be null or a live state descriptor allocated with the
/// `main.dol` allocator.
///
/// # Confidence
/// high - the two-call destructor shape is observed.
pub unsafe fn state_cleanup(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 {
        call2(0x8015_F800, param_1 as u32, 0);
        if param_2 > 0 {
            call1(0x802B_9280, param_1 as u32);
        }
    }
    param_1
}

/// Builds and registers all eight `dYesNoWindow_c` state descriptors.
///
/// For each state the function:
///
/// 1. loads nine seed words from `0x805035D0 + i*0x24`;
/// 2. constructs a state base with `0x8015F7C0(descriptor, name)`;
/// 3. overwrites the base vtable with `0x80503850`;
/// 4. copies the nine words into the descriptor's three callback triples;
/// 5. pushes the record with [`register_state_descriptor`].
///
/// The callback triples are stored in a different order than the seed table:
/// seed words 6..8 go to `+0x0C`, words 3..5 to `+0x18`, and words 0..2 to
/// `+0x24`. Each triple is `{0, -1, callback}`.
///
/// # Original
/// - Ghidra: `FUN_80501980` at `0x80501980` (1576 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501980_FUN_80501980.c`
/// - synthetic base: 0x80500000
/// - observed: eight repetitions of `func_0x8015f7c0`, nine field stores and
///   `FUN_80500150`; prologue/epilogue are `__savegprlr_27` helpers.
///
/// # Arguments
/// None.
///
/// # Side effects
/// Writes the BSS records at `0x80503908..0x80503B08`, calls the state-base
/// constructor eight times, and links eight records into the global list.
///
/// # Safety
/// The BSS records and list head must be writable; `0x8015F7C0` must be the
/// matching state-base constructor.
///
/// # Confidence
/// high - the unrolled original and the seed table were both read from the
/// relocated image.
pub unsafe fn register_yes_no_states() {
    // observed: 0x802DCD74 = __savegprlr_27 prologue; it saves registers only
    // and has no Rust equivalent. The original ends with __restgprlr_27
    // (0x802DCDC0), likewise omitted.

    // Names are the eight strings referenced by the original; they are not a
    // fixed-stride table (each StateID string has a different length).
    const STATE_NAMES: [usize; 8] = [
        0x8050_36F0, // dYesNoWindow_c::StateID_InitWait
        0x8050_3714, // dYesNoWindow_c::StateID_OpenAnimeEndWait
        0x8050_3740, // dYesNoWindow_c::StateID_ButtonOnStageAnimeEndWait
        0x8050_3774, // dYesNoWindow_c::StateID_ButtonChangeAnimeEndWait
        0x8050_37A8, // dYesNoWindow_c::StateID_SelectWait
        0x8050_37D0, // dYesNoWindow_c::StateID_HitAnimeEndWait
        0x8050_37F8, // dYesNoWindow_c::StateID_ClouseAnimeEndWait (sic)
        0x8050_3824, // dYesNoWindow_c::StateID_HitAnimeAfterWait
    ];

    for (i, name) in STATE_NAMES.iter().enumerate() {
        let node = crate::platform::rel(STATE_RECORD_BASE) + i * STATE_RECORD_STRIDE;
        let descriptor = node + 0x10;
        let state_entry = MenuStateDescriptor::at(descriptor);
        let seed = crate::platform::rel(STATE_SEED_TABLE) + i * STATE_SEED_STRIDE;
        let state_entry_2 = MenuStateDescriptor::at(seed);

        let s0 = MenuStateDescriptor::at(seed).unk_0();
        let s1 = state_entry_2.unk_4();
        let s2 = state_entry_2.unk_8();
        let s3 = state_entry_2.unk_c();
        let s4 = state_entry_2.unk_10();
        let s5 = state_entry_2.unk_14();
        let s6 = state_entry_2.unk_18();
        let s7 = state_entry_2.unk_1c();
        let s8 = state_entry_2.unk_20();

        // observed: dStateBase_ctor (0x8015F7C0) writes a vtable, stores the
        // name pointer and assigns a state id. This REL replaces the vtable.
        call2(0x8015_F7C0, descriptor as u32, crate::platform::rel(*name) as u32);

        MenuStateDescriptor::at(descriptor).set_unk_0(crate::platform::rel(STATE_DESCRIPTOR_VTABLE));
        state_entry.set_unk_c(s6);
        state_entry.set_unk_10(s7);
        state_entry.set_unk_14(s8);
        state_entry.set_unk_18(s3);
        state_entry.set_unk_1c(s4);
        state_entry.set_unk_20(s5);
        state_entry.set_unk_24(s0);
        state_entry.set_unk_28(s1);
        state_entry.set_unk_2c(s2);

        register_state_descriptor(descriptor, crate::platform::rel(0x8050_1FB0), node);
    }
}

/// One of seven identical deleting-destructor stubs at
/// `0x805006A0..0x80500820`.
///
/// The body releases `param_1` only when the object is non-null and the delete
/// flag is positive, then returns the pointer. Ghidra recovered no owning class
/// for these seven slots, so the address name is retained.
///
/// # Original
/// - Ghidra: `FUN_805006a0` at `0x805006A0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805006a0_FUN_805006a0.c`
/// - synthetic base: 0x80500000
/// - observed: `if ((param_1 != 0) && (0 < param_2)) func_0x802b9280();`
///
/// # Arguments
/// - `param_1`: object pointer.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Calls `0x802B9280` (deallocation wrapper) when both conditions hold.
///
/// # Safety
/// `param_1` must be null or a heap object from this module.
///
/// # Confidence
/// medium - the free call is observed, the owning class is not.
pub unsafe fn free_object_when_flagged_805006a0(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 && param_2 > 0 {
        // observed: Ghidra dropped the argument; the pointer is still in r3.
        call1(0x802B_9280, param_1 as u32);
    }
    param_1
}

/// Second of seven identical deleting-destructor stubs.
///
/// See [`free_object_when_flagged_805006a0`] for the shared body and the unresolved owner.
///
/// # Original
/// - Ghidra: `FUN_805006e0` at `0x805006E0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805006e0_FUN_805006e0.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: object pointer.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Calls `0x802B9280` when `param_1 != 0` and `param_2 > 0`.
///
/// # Safety
/// `param_1` must be null or a heap object from this module.
///
/// # Confidence
/// medium - identical to [`free_object_when_flagged_805006a0`]; owner unresolved.
pub unsafe fn free_object_when_flagged_805006e0(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 && param_2 > 0 {
        call1(0x802B_9280, param_1 as u32);
    }
    param_1
}

/// Third of seven identical deleting-destructor stubs.
///
/// # Original
/// - Ghidra: `FUN_80500720` at `0x80500720` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500720_FUN_80500720.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: object pointer.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Calls `0x802B9280` when `param_1 != 0` and `param_2 > 0`.
///
/// # Safety
/// `param_1` must be null or a heap object from this module.
///
/// # Confidence
/// medium - identical to [`free_object_when_flagged_805006a0`]; owner unresolved.
pub unsafe fn free_object_when_flagged_80500720(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 && param_2 > 0 {
        call1(0x802B_9280, param_1 as u32);
    }
    param_1
}

/// Fourth of seven identical deleting-destructor stubs.
///
/// # Original
/// - Ghidra: `FUN_80500760` at `0x80500760` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500760_FUN_80500760.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: object pointer.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Calls `0x802B9280` when `param_1 != 0` and `param_2 > 0`.
///
/// # Safety
/// `param_1` must be null or a heap object from this module.
///
/// # Confidence
/// medium - identical to [`free_object_when_flagged_805006a0`]; owner unresolved.
pub unsafe fn free_object_when_flagged_80500760(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 && param_2 > 0 {
        call1(0x802B_9280, param_1 as u32);
    }
    param_1
}

/// Fifth of seven identical deleting-destructor stubs.
///
/// # Original
/// - Ghidra: `FUN_805007a0` at `0x805007A0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805007a0_FUN_805007a0.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: object pointer.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Calls `0x802B9280` when `param_1 != 0` and `param_2 > 0`.
///
/// # Safety
/// `param_1` must be null or a heap object from this module.
///
/// # Confidence
/// medium - identical to [`free_object_when_flagged_805006a0`]; owner unresolved.
pub unsafe fn free_object_when_flagged_805007a0(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 && param_2 > 0 {
        call1(0x802B_9280, param_1 as u32);
    }
    param_1
}

/// Sixth of seven identical deleting-destructor stubs.
///
/// # Original
/// - Ghidra: `FUN_805007e0` at `0x805007E0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805007e0_FUN_805007e0.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: object pointer.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Calls `0x802B9280` when `param_1 != 0` and `param_2 > 0`.
///
/// # Safety
/// `param_1` must be null or a heap object from this module.
///
/// # Confidence
/// medium - identical to [`free_object_when_flagged_805006a0`]; owner unresolved.
pub unsafe fn free_object_when_flagged_805007e0(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 && param_2 > 0 {
        call1(0x802B_9280, param_1 as u32);
    }
    param_1
}

/// Seventh of seven identical deleting-destructor stubs.
///
/// # Original
/// - Ghidra: `FUN_80500820` at `0x80500820` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500820_FUN_80500820.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: object pointer.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Calls `0x802B9280` when `param_1 != 0` and `param_2 > 0`.
///
/// # Safety
/// `param_1` must be null or a heap object from this module.
///
/// # Confidence
/// medium - identical to [`free_object_when_flagged_805006a0`]; owner unresolved.
pub unsafe fn free_object_when_flagged_80500820(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 && param_2 > 0 {
        call1(0x802B_9280, param_1 as u32);
    }
    param_1
}

/// Deleting destructor that first releases an embedded object at `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80500860` at `0x80500860` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500860_FUN_80500860.c`
/// - synthetic base: 0x80500000
/// - observed: `func_0x8015f9f0(param_1 + 0x18, 0);` then the usual delete test.
///
/// # Arguments
/// - `param_1`: object pointer.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Calls `0x8015F9F0` for the sub-object at `+0x18`, then `0x802B9280` when
/// `param_2 > 0`.
///
/// # Safety
/// `param_1` must be null or an object whose `+0x18` sub-object is a valid
/// destructible object.
///
/// # Confidence
/// medium - the two-step destructor is observed; the owning class is not.
pub unsafe fn destroy_member_then_free_when_flagged_80500860(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 {
        if param_1 + 0x18 != 0 {
            call2(0x8015_F9F0, (param_1 + 0x18) as u32, 0);
        }
        if param_2 > 0 {
            call1(0x802B_9280, param_1 as u32);
        }
    }
    param_1
}

/// Second deleting destructor with an embedded `+0x18` sub-object.
///
/// # Original
/// - Ghidra: `FUN_805008c0` at `0x805008C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805008c0_FUN_805008c0.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: object pointer.
/// - `param_2`: delete flag; `> 0` releases the object.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Same two-step destructor as [`destroy_member_then_free_when_flagged_80500860`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_80500860`].
///
/// # Confidence
/// medium - identical body to [`destroy_member_then_free_when_flagged_80500860`].
pub unsafe fn destroy_member_then_free_when_flagged_805008c0(param_1: usize, param_2: i32) -> usize {
    if param_1 != 0 {
        if param_1 + 0x18 != 0 {
            call2(0x8015_F9F0, (param_1 + 0x18) as u32, 0);
        }
        if param_2 > 0 {
            call1(0x802B_9280, param_1 as u32);
        }
    }
    param_1
}

/// Refreshes the controller hint: pane visibility, button animation ids and
/// the current focused button, all indexed by the profile/question index.
///
/// Two paths exist. Profile index `6` binds the special three-word animation
/// table at `0x80503384` and runs the three hit animations at frames `7`, `7`
/// and `8`. Every other index selects one frame id from `0x80502138`, with a
/// special frame `0x38` for index `0x14` when the two hint-variant bytes are
/// `7` and `0x17`.
///
/// # Original
/// - Ghidra: `FUN_80500c70` at `0x80500C70` (876 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500c70_FUN_80500c70.c`
/// - synthetic base: 0x80500000
/// - observed: table reads at `0x80502138`, `0x805021AC`, `0x80502204`; pane
///   flag updates at `+0xBB`; calls to `0x800C9A60`, `0x800B3B60`,
///   `0x80195380` and `0x800CDC60`.
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Writes pane flag bytes, the focused-button word at `+0x284`, an unnamed
/// global word for profile index `0x0E`, and starts layout animations.
///
/// # Safety
/// `param_1` must be a constructed yes/no window and every pane pointer at
/// `+0x244..+0x280` must be valid.
///
/// # Confidence
/// medium - the control flow and table addresses are exact, but the meaning of
/// the table values and of the NW4R animation calls is inferred.
pub unsafe fn refresh_controller_hint(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    // unknown: 0x800CDC60 returns the global word at 0x80359CB4, apparently a
    // frame/clock value. The name is not proven. `call1` is used only because
    // `platform::call0` discards the return value; the extra register is ignored
    // by a no-argument function.
    let frame_clock = call1(0x800C_DC60, 0);
    let index = window.unk_28c() as i32;
    let mut frame_id = read_u32(crate::platform::rel(PROFILE_ANIM_IDS) + index as usize * 4);

    if index == 6 {
        // observed: special binding table whose first word is 2.
        call4(
            0x800B_3B60,
            (param_1 + 0x290) as u32,
            crate::platform::rel(CONTROLLER_HIT_TABLE) as u32,
            window.unk_268(),
            1,
        );
        // unknown: 0x800C9A60 starts one layout animation at a frame id.
        call5(
            0x800C_9A60,
            window.unk_25c(),
            frame_clock,
            0x12e,
            7,
            0,
        );
        call5(
            0x800C_9A60,
            window.unk_260(),
            frame_clock,
            0x12e,
            7,
            0,
        );
        call5(
            0x800C_9A60,
            window.unk_264(),
            frame_clock,
            0x12e,
            8,
            0,
        );
        set_pane_bit0(param_1, 0x254, false);
        set_pane_bit0(param_1, 0x27c, true);
    } else {
        if index == 0x0e {
            // observed: *(u32 *)(0x80429F7C + 0x3B4) = DAT_8042A24D + 1.
            // unknown: Ghidra prints DAT_8042A24D without a width; the address
            // is unaligned, so this reconstruction reads one byte.
            write_u32(read_u32(0x8042_9F7C) as usize + 0x3b4, read_u8(0x8042_A24D) as u32 + 1);
        }
        if window.unk_28c() == 0x14
            && read_u8(HINT_VARIANT_A) == 7
            && read_u8(HINT_VARIANT_B) == 0x17
        {
            frame_id = 0x38;
        }

        set_pane_bit0(param_1, 0x254, true);
        set_pane_bit0(param_1, 0x27c, false);
        call5(
            0x800C_9A60,
            window.unk_254(),
            frame_clock,
            0,
            frame_id,
            0,
        );
        call5(
            0x800C_9A60,
            window.unk_258(),
            frame_clock,
            0,
            frame_id,
            0,
        );
    }

    // Three button panes, one visibility byte each in the 29 x 3 table.
    for column in 0..3 {
        let pane = crate::game::layouts::LytPane::at(read_u32(param_1 + 0x248 + column * 4) as usize);
        let row = window.unk_28c().wrapping_mul(3);
        let flags = crate::platform::rel(PROFILE_PANE_FLAGS).wrapping_add(row as usize);
        pane.set_flags_bb((pane.flags_bb() & 0xFE) | read_u8(flags + column));
    }

    // The focused-button table is read through a fresh load of +0x28C, exactly
    // as the original does after the animation branch.
    let index = window.unk_28c() as i32;
    window.set_unk_284(read_u32(crate::platform::rel(PROFILE_DEFAULT_BUTTON) + index as usize * 4));

    let (primary, secondary) = match index {
        1 => (0x2a, 0x2b),
        0x0f => (0x2d, 0x2b),
        0x13 => (0x26, 0x27),
        0x14 => {
            let mut primary = 0x24;
            if read_u8(HINT_VARIANT_A) == 7 && read_u8(HINT_VARIANT_B) == 0x17 {
                primary = 0x23;
            }
            (primary, 0x25)
        }
        _ => {
            let primary = if index == 4 || index == 6 { 0x2c } else { 0x28 };
            (primary, 0x29)
        }
    };

    call5(
        0x800C_9A60,
        window.unk_26c(),
        frame_clock,
        0,
        primary,
        0,
    );
    call5(
        0x800C_9A60,
        window.unk_270(),
        frame_clock,
        0,
        primary,
        0,
    );
    call5(
        0x800C_9A60,
        window.unk_274(),
        frame_clock,
        0,
        secondary,
        0,
    );
    call5(
        0x800C_9A60,
        window.unk_278(),
        frame_clock,
        0,
        secondary,
        0,
    );

    set_pane_bit0(param_1, 0x280, window.unk_28c() == 0x10);
}

// ---------------------------------------------------------------------------
// Descriptor lookup and state callbacks
// ---------------------------------------------------------------------------

/// `OpenAnimeEndWait` enter callback: stop the previous animations, reset the
/// button panes and start the open sequence.
///
/// # Original
/// - Ghidra: `FUN_80501050` at `0x80501050` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501050_FUN_80501050.c`
/// - synthetic base: 0x80500000
/// - observed: clears `+0x299`, shows pane `+0x244`, sets `+0x297`, stops
///   animations 4/5/6, plays optional animation `0x14`, plays animation `0`,
///   emits event `0x7F`, then calls [`refresh_controller_hint`].
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Writes flags and pane visibility, calls NW4R animation helpers, emits one
/// event through `0x80195380`, and refreshes the controller hint.
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - the switch cases and call arguments are observed.
pub unsafe fn state_enter_open_wait(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    window.set_unk_299(0);
    set_pane_bit0(param_1, 0x244, true);
    window.set_unk_297(1);

    // unknown: 0x800C9500 resets every layout animation in the embedded layout.
    call1(0x800C_9500, window.layout().addr);
    call3(0x800C_93D0, window.layout().addr, 4, 0);
    call3(0x800C_93D0, window.layout().addr, 5, 0);
    call3(0x800C_93D0, window.layout().addr, 6, 0);

    let index = window.unk_28c();
    if matches!(
        index,
        1 | 2 | 3 | 4 | 6 | 10 | 0x0f | 0x10 | 0x12 | 0x19 | 0x1b | 0x1c
    ) {
        if window.unk_29a() == 0 {
            call3(0x800C_92F0, window.layout().addr, 0x14, 0);
        }
    }
    if window.unk_28c() == 0x10 {
        call3(0x800C_92F0, window.layout().addr, 1, 0);
    }
    call3(0x800C_92F0, window.layout().addr, 0, 0);

    // unknown: 0x80195380(manager, id, flag) is an event/sound cue helper.
    call3(0x8019_5380, read_u32(EVENT_MANAGER), 0x7f, 1);
    crate::platform::in_frame(crate::platform::rel(0x8050_0C70u32), || {
        refresh_controller_hint(param_1)
    });
}

/// `OpenAnimeEndWait` poll callback: wait for the open animation to finish and
/// advance to the button-on-stage descriptor.
///
/// # Original
/// - Ghidra: `FUN_80501160` at `0x80501160` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501160_FUN_80501160.c`
/// - synthetic base: 0x80500000
/// - observed: `if (func_0x800c9640(layout) == 0) { +0x296 = 0;
///   vtable[+0x18](+0x208, 0x80503998); }`
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Clears `+0x296` and changes state to `0x80503998`
/// (`ButtonOnStageAnimeEndWait`).
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - the animation query and descriptor address are observed.
pub unsafe fn state_poll_open_wait(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    // unknown: 0x800C9640 returns non-zero while any layout animation runs.
    if call1(0x800C_9640, window.layout().addr) == 0 {
        window.set_unk_296(0);
        switch_state(param_1, crate::platform::rel(0x8050_3998));
    }
}

/// `ButtonOnStageAnimeEndWait` enter callback: start animations 4, 5 and 6.
///
/// # Original
/// - Ghidra: `FUN_805011d0` at `0x805011D0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805011d0_FUN_805011d0.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Sets `+0x297` and starts three layout animations.
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - three calls and one flag store are observed.
pub unsafe fn state_enter_button_on(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    window.set_unk_297(1);
    call3(0x800C_92F0, window.layout().addr, 4, 0);
    call3(0x800C_92F0, window.layout().addr, 5, 0);
    call3(0x800C_92F0, window.layout().addr, 6, 0);
}

/// `ButtonOnStageAnimeEndWait` poll callback: advance to button-change.
///
/// # Original
/// - Ghidra: `FUN_80501230` at `0x80501230` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501230_FUN_80501230.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Changes state to `0x805039D8` (`ButtonChangeAnimeEndWait`) when the layout
/// animation query returns zero.
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - the descriptor address is observed.
pub unsafe fn state_poll_button_on(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    if call1(0x800C_9640, window.layout().addr) == 0 {
        switch_state(param_1, crate::platform::rel(0x8050_39D8));
    }
}

/// `ButtonChangeAnimeEndWait` enter callback: play the previous-button
/// animation, then the newly focused button animation.
///
/// # Original
/// - Ghidra: `FUN_805012b0` at `0x805012B0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805012b0_FUN_805012b0.c`
/// - synthetic base: 0x80500000
/// - observed: if `+0x288 >= 0`, play `+0x288 + 0x11`; then copy
///   `+0x288 = +0x284` and play `+0x284 + 7`.
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Stops all layout animations, plays up to two button animations, updates the
/// previous-button word.
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - the signed test and both animation ids are observed.
pub unsafe fn state_enter_button_change(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    window.set_unk_297(1);
    call1(0x800C_9500, window.layout().addr);

    let previous = window.unk_288() as i32;
    if previous >= 0 {
        call3(
            0x800C_92F0,
            window.layout().addr,
            previous as u32 + 0x11,
            0,
        );
    }

    let current = window.unk_284() as i32;
    window.set_unk_288(current as u32);
    call3(
        0x800C_92F0,
        window.layout().addr,
        current as u32 + 7,
        0,
    );
}

/// `ButtonChangeAnimeEndWait` poll callback: advance to select-wait.
///
/// # Original
/// - Ghidra: `FUN_80501320` at `0x80501320` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501320_FUN_80501320.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Changes state to `0x80503A18` (`SelectWait`) when the current animation flag
/// at layout index `-1` is zero.
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - the descriptor address and index `-1` are observed.
pub unsafe fn state_poll_button_change(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    if call2(0x800C_9610, window.layout().addr, 0xffff_ffff) == 0 {
        switch_state(param_1, crate::platform::rel(0x8050_3A18));
    }
}

/// `SelectWait` enter callback: start the idle button animation and hide the
/// currently focused button pane.
///
/// # Original
/// - Ghidra: `FUN_80501390` at `0x80501390` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501390_FUN_80501390.c`
/// - synthetic base: 0x80500000
/// - observed: index `0x10` plays animation 3 before animation 2; then
///   `func_0x800b44d0(pane[+0x284], 0, 0)`.
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Clears animation flags through `0x800C9380`, then hides one of the three
/// button panes through `0x800B44D0`.
///
/// # Safety
/// `param_1` must be a constructed yes/no window and `+0x284` must be `0..2`.
///
/// # Confidence
/// high - the conditional animation id and the pane table index are observed.
pub unsafe fn state_enter_select(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    if window.unk_28c() == 0x10 {
        // unknown: 0x800C9380 clears one layout animation flag.
        call2(0x800C_9380, window.layout().addr, 3);
    }
    call2(0x800C_9380, window.layout().addr, 2);

    let button = (window.unk_284() as i32) as usize;
    let pane = YesNoWindowRow4::at(param_1 + button * 4).unk_248();
    // unknown: 0x800B44D0(pane, 0, 0) hides/deactivates the pane; exact
    // semantics live in main.dol.
    call3(0x800B_44D0, pane, 0, 0);
}

/// `SelectWait` poll callback: react to confirm/cancel and choose the next
/// descriptor.
///
/// Three branches are observed; the confirm/cancel labels are inferred from
/// the destination descriptors:
///
/// * no decision: if the focused button changed, emit event `0x78` and go back
///   to button-change;
/// * confirm-like: optionally call `0x8006A990` for profiles `0x0C`, `0x1A` and
///   `0x0D` with button `0`, then go to hit-anime;
/// * cancel-like: stop animations (profile `0x10` only) and go to close-anime.
///
/// # Original
/// - Ghidra: `FUN_80501400` at `0x80501400` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501400_FUN_80501400.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Emits event `0x78`, calls `0x8006A990` on one path, stops animations on
/// another, and changes state to one of three descriptors.
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - the branch conditions and all three descriptor addresses are
/// observed.
pub unsafe fn state_poll_select(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    if window.unk_299() == 0 {
        if window.unk_296() == 0 {
            if (window.unk_288() as i32) != (window.unk_284() as i32) {
                call3(0x8019_5380, read_u32(EVENT_MANAGER), 0x78, 1);
                switch_state(param_1, crate::platform::rel(0x8050_39D8));
            }
        } else {
            let index = window.unk_28c();
            if (index == 0x0c || index == 0x1a || index == 0x0d)
                && window.unk_284() == 0
            {
                // unknown: 0x8006A990 takes no arguments in the C export.
                call0(0x8006_A990);
            }
            switch_state(param_1, crate::platform::rel(0x8050_3A58));
        }
    } else {
        if window.unk_28c() == 0x10 {
            call1(0x800C_9500, window.layout().addr);
            call3(0x800C_92F0, window.layout().addr, 0x10, 0);
        }
        switch_state(param_1, crate::platform::rel(0x8050_3A98));
    }
}

/// `HitAnimeEndWait` enter callback: start the button-hit animation.
///
/// # Original
/// - Ghidra: `FUN_80501530` at `0x80501530` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501530_FUN_80501530.c`
/// - synthetic base: 0x80500000
/// - observed: stop animations, set `+0x297 = 1`, clear `+0x296`, play
///   animation `0x10` for profile `0x10`, then play `+0x284 + 0x0D`; emit
///   event `0x79`.
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Stops and starts layout animations and emits event `0x79`.
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - all flags and ids are observed.
pub unsafe fn state_enter_hit(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    call1(0x800C_9500, window.layout().addr);
    window.set_unk_297(1);
    window.set_unk_296(0);
    if window.unk_28c() == 0x10 {
        call3(0x800C_92F0, window.layout().addr, 0x10, 0);
    }
    let button = window.unk_284() as i32;
    call3(
        0x800C_92F0,
        window.layout().addr,
        button as u32 + 0x0d,
        0,
    );
    call3(0x8019_5380, read_u32(EVENT_MANAGER), 0x79, 1);
}

/// `HitAnimeEndWait` poll callback: wait for the hit animation and choose
/// close or hit-after.
///
/// # Original
/// - Ghidra: `FUN_805015c0` at `0x805015C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805015c0_FUN_805015c0.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Changes state to `0x80503A98` (`ClouseAnimeEndWait`) when `+0x298` is zero,
/// otherwise to `0x80503AD8` (`HitAnimeAfterWait`).
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - both descriptor addresses and the flag test are observed.
pub unsafe fn state_poll_hit(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    if call2(0x800C_9610, window.layout().addr, 0xffff_ffff) == 0 {
        let next = if window.unk_298() == 0 {
            crate::platform::rel(0x8050_3A98)
        } else {
            crate::platform::rel(0x8050_3AD8)
        };
        switch_state(param_1, next);
    }
}

/// `ClouseAnimeEndWait` enter callback: start the close animation.
///
/// (The misspelling `Clouse` is in the original state string.)
///
/// # Original
/// - Ghidra: `FUN_80501660` at `0x80501660` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501660_FUN_80501660.c`
/// - synthetic base: 0x80500000
/// - observed: set `+0x297 = 1`, stop animations, optional animation `0x15`
///   for the same 12 profile indices, event `0x7A`, then animation `0x16`.
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Writes a flag, stops/starts layout animations and emits event `0x7A`.
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - the switch list, event id and final animation id are observed.
pub unsafe fn state_enter_close(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    window.set_unk_297(1);
    call1(0x800C_9500, window.layout().addr);

    let index = window.unk_28c();
    if matches!(
        index,
        1 | 2 | 3 | 4 | 6 | 10 | 0x0f | 0x10 | 0x12 | 0x19 | 0x1b | 0x1c
    ) {
        if window.unk_29a() == 0 {
            call3(0x800C_92F0, window.layout().addr, 0x15, 0);
        }
    }
    call3(0x8019_5380, read_u32(EVENT_MANAGER), 0x7a, 1);
    call3(0x800C_92F0, window.layout().addr, 0x16, 0);
}

/// `ClouseAnimeEndWait` poll callback: finish the dialog and return to
/// `InitWait`.
///
/// # Original
/// - Ghidra: `FUN_80501700` at `0x80501700` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501700_FUN_80501700.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: yes/no window object base.
///
/// # Side effects
/// Clears `+0x295` and changes state to `0x80503918` (`InitWait`).
///
/// # Safety
/// `param_1` must be a constructed yes/no window.
///
/// # Confidence
/// high - the flag store and descriptor address are observed.
pub unsafe fn state_poll_close(param_1: usize) {
    let window = DYesNoWindow::at(param_1);
    if call2(0x800C_9610, window.layout().addr, 0xffff_ffff) == 0 {
        window.set_unk_295(0);
        switch_state(param_1, crate::platform::rel(0x8050_3918));
    }
}

// ---------------------------------------------------------------------------
// Virtual-forwarding thunks
// ---------------------------------------------------------------------------

/// Vtable forwarder at `0x80503850 + 0x2C` with hidden `this` adjustment
/// `+0x18`.
///
/// The assembly loads `r12 = self + 0x18` before the branch and passes `r3 =
/// arg`, `r4 = arg`, `r5 = self`. Ghidra shows the three visible arguments
/// only; the `r12` adjustment is the fourth, hidden operand.
///
/// # Original
/// - Ghidra: `FUN_80501920` at `0x80501920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501920_FUN_80501920.c`
/// - synthetic base: 0x80500000
/// - observed: `func_0x802dcbfc(param_2, param_2, param_1);`
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded argument.
///
/// # Side effects
/// Calls the unresolved indirect-jump stub `0x802DCBFC`.
///
/// # Safety
/// The `+0x18` sub-object must be a valid object for the called vtable slot.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80501920(param_1: usize, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Vtable forwarder at `0x80503850 + 0x28` with hidden `this` adjustment
/// `+0x0C`.
///
/// Identical to [`call_interface_slot_18_80501920`] except that `r12` is `self + 0x0C`.
///
/// # Original
/// - Ghidra: `FUN_80501950` at `0x80501950` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80501950_FUN_80501950.c`
/// - synthetic base: 0x80500000
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded argument.
///
/// # Side effects
/// Calls the unresolved indirect-jump stub `0x802DCBFC`.
///
/// # Safety
/// The `+0x0C` sub-object must be a valid object for the called vtable slot.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0xc` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0xc` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_c_80501950(param_1: usize, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0xc`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0xc);
}
