//! `dNumberOfPeopleChange_c`: 35 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{NumberOfPeopleChangePermutationArray, NumberOfPeopleChangeSeatsArray};
use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DNumberOfPeopleChange};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{NumberOfPeoplePanel};
use crate::game::layouts::{NumberOfPeopleModel};
use crate::game::layouts::{NumberOfPeopleGroup};
use crate::game::layouts::{NumberOfPeopleScreen};
use crate::game::layouts::{NumberOfPeoplePositions};
use crate::game::layouts::{NumberOfPeopleModes};
use crate::game::layouts::{NumberOfPeopleOrigin};
use crate::game::layouts::{NumberOfPeoplePane};
use crate::game::layouts::{NumberOfPeopleHigh};
use crate::game::layouts::{UirNumberOfPeopleChangePad};
use crate::game::layouts::{UirNumberOfPeopleChangeObject};
use crate::game::layouts::{NumberOfPeopleChangeRow4};
use crate::game::layouts::{NumberOfPeopleSelected};


/// Constructs a `dMultiCourseSelectContents_c` object in place.
///
/// Runs base constructor `0x8006C420`, installs class vtable `0x807DDFD0` at
/// `+0x60`, constructs four small sub-objects, builds the NW4R interface group
/// and clears the screen's flag bytes and 16 panel words.
///
/// # Original
/// `FUN_80631fe0`, `0x80631FE0`, 288 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631fe0_FUN_80631fe0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x80006AA0` on `+0xB4`, `+0x188`, `+0x25C` and `+0x330`,
/// `0x800C8950` on `+0x404`, `0x8015FC90` on `+0x5B4`, and zeroes the 16 words
/// at `+0x74..+0xB0` plus the flag/pointer block at `+0x59C..+0x683`.
///
/// # Safety
/// `actor` must point to a whole allocated object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dMultiCourseSelectContents_c` table and vtable family.
pub unsafe fn number_of_people_change_construct(actor: usize) -> usize {
    let number_of_people_change = DNumberOfPeopleChange::at(actor);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DNumberOfPeopleChange::OFFSET_VPTR, crate::platform::rel(0x807D_DFD0));
    // unknown: 0x80006AA0 initialises a small sub-object; its type is not
    // exported, so only the address and the four calls are claimed.
    abi_call1!(0x8000_6AA0, actor + 0xB4);
    abi_call1!(0x8000_6AA0, actor + 0x188);
    abi_call1!(0x8000_6AA0, actor + 0x25C);
    abi_call1!(0x8000_6AA0, actor + 0x330);
    abi_call1!(0x800C_8950, actor + DNumberOfPeopleChange::OFFSET_LAYOUT);
    platform::write_u32(number_of_people_change.state_mgr_addr() as usize, crate::platform::rel(0x807D_E050));
    UiStateMgr::at(actor + DNumberOfPeopleChange::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DNumberOfPeopleChange::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_E080));
    UiStateMgr::at(actor + DNumberOfPeopleChange::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_E098));
    UiStateMgr::at(actor + DNumberOfPeopleChange::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DNumberOfPeopleChange::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DNumberOfPeopleChange::OFFSET_STATE_MGR + 0x18,
        actor + DNumberOfPeopleChange::OFFSET_STATE_MGR + 0x4,
        actor + DNumberOfPeopleChange::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_65C8u32)
    );
    number_of_people_change.set_unk_67c(0);
    platform::write_u32(number_of_people_change.state_mgr_addr() as usize, crate::platform::rel(0x807D_E020));
    number_of_people_change.set_unk_681(0);
    number_of_people_change.set_unk_682(0);
    number_of_people_change.set_unk_683(0);
    number_of_people_change.set_unk_685(0);
    // observed: 16 panel words cleared in the order emitted by the compiler.
    number_of_people_change.set_unk_a4(0);
    number_of_people_change.set_unk_74(0);
    number_of_people_change.set_unk_84(0);
    number_of_people_change.set_unk_94(0);
    number_of_people_change.set_unk_a8(0);
    number_of_people_change.set_unk_78(0);
    number_of_people_change.set_unk_88(0);
    number_of_people_change.set_unk_98(0);
    number_of_people_change.set_unk_ac(0);
    number_of_people_change.set_unk_7c(0);
    number_of_people_change.set_unk_8c(0);
    number_of_people_change.set_unk_9c(0);
    number_of_people_change.set_unk_b0(0);
    number_of_people_change.set_unk_80(0);
    number_of_people_change.set_unk_90(0);
    number_of_people_change.set_unk_a0(0);
    actor
}

/// Releases a course-select state object without touching its `+0x18` member.
///
/// # Original
/// `FUN_80632100`, `0x80632100`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/80632100_FUN_80632100.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object; may be null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(state)` when both conditions hold.
///
/// # Safety
/// `state` must be null or a live allocation.
///
/// # Confidence
/// high - the guard and the release call are literal; Ghidra prints the call
/// without its pointer argument, restored here as `state`.
pub unsafe fn free_object_when_flagged_80632100(state: usize, free: i32) -> usize {
    if state != 0 && free > 0 {
        // observed: the export prints `func_0x802b9280()` with no arguments.
        abi_call1!(0x802B_9280, state);
    }
    state
}

/// Twin of [`free_object_when_flagged_80632100`] at the next entry point.
///
/// # Original
/// `FUN_80632140`, `0x80632140`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/80632140_FUN_80632140.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// Same as [`free_object_when_flagged_80632100`].
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`free_object_when_flagged_80632100`].
///
/// # Safety
/// Same as [`free_object_when_flagged_80632100`].
///
/// # Confidence
/// high - the export body is identical to `0x80632100`.
pub unsafe fn free_object_when_flagged_80632140(state: usize, free: i32) -> usize {
    if state != 0 && free > 0 {
        abi_call1!(0x802B_9280, state);
    }
    state
}

/// Destroys the `+0x18` sub-object and optionally releases the state storage.
///
/// # Original
/// `FUN_80632180`, `0x80632180`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/80632180_FUN_80632180.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object with a member at `+0x18`; may be null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(state + 0x18, 0)` and, when `free > 0`,
/// `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live object with a constructed `+0x18` member.
///
/// # Confidence
/// high - the nested guard and both calls are literal.
pub unsafe fn destroy_member_then_free_when_flagged_80632180(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_80632180`].
///
/// # Original
/// `FUN_806321e0`, `0x806321e0`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/806321e0_FUN_806321e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// Same as [`destroy_member_then_free_when_flagged_80632180`].
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_then_free_when_flagged_80632180`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_80632180`].
///
/// # Confidence
/// high - the export body matches `0x80632180` statement for statement.
pub unsafe fn destroy_member_then_free_when_flagged_806321e0(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

// ---------------------------------------------------------------------------
// Character-change contents member tail (0x80632650..0x80634800)
// ---------------------------------------------------------------------------
//
// These bodies continue the screen constructed by [`number_of_people_change_construct`]. The NW4R
// layout lives at `+0x404`, the interface object at `+0x59C`, the ten position
// panes at `+0x5DC`, the title pane at `+0x604`, the `yesBase` group at
// `+0x614`, the button group at `+0x644`, the four model records at `+0x64C`
// and the four per-player status words at `+0x690`. `0x80354E60..0x80354E6C`
// is the shared four-seat index array; `0x80429F7C` is the per-player mode
// block and `0x80428732` the global game mode (`3` selects the four-player
// layout). The loader string names the layout `characterChange_70.brlyt`; the
// class name remains inferred because the adjacent state table names a
// different screen. Every call target stays an address.

/// Loads the `characterChange_70.brlyt` layout and binds its panes.
///
/// Opens the archive, installs the layout, starts the window animation, then
/// caches the layout handle at `+0x5D8` and resolves the ten `N_pos1P_*` panes
/// into `+0x5DC`, the title pane into `+0x604`, the `yesBase` pane group into
/// `+0x614` and the button group into `+0x644`.
///
/// # Original
/// - Ghidra: `FUN_80632650` at `0x80632650` (364 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80632650_FUN_80632650.c`
///
/// # Arguments
/// * `screen` - character-change contents screen built by [`number_of_people_change_construct`].
///
/// # Returns
/// `true` when the archive opened, `false` otherwise.
///
/// # Side effects
/// Loads the archive/layout/animations, writes the handle at `+0x5D8`, the ten
/// pane pointers at `+0x5DC`, the title/yes/button pane groups and the mode
/// byte `+0x410 = 10`.
///
/// # Safety
/// `screen` must be a live, constructed screen and the NW4R archive API must be
/// initialised.
///
/// # Confidence
/// high - the archive, layout and animation strings as well as every pane
/// offset are literal in the export.
pub unsafe fn number_of_people_change_create_layout(screen: usize) -> bool {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    // observed: Ghidra prints the archive label as `s_x... + 1`, so the string
    // itself starts one byte later at 0x807DDF90.
    let loaded = abi_call3!(0x800C_8CB0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, crate::platform::rel(0x807D_DF90u32), 0);
    if loaded == 0 {
        return false;
    }
    // observed: the layout vtable is at +0x40C while `this` is +0x404.
    let layout_vtable = ptr_at(screen + DNumberOfPeopleChange::OFFSET_LAYOUT + 0x8);
    let load_layout = ptr_at(layout_vtable + 0x14);
    abi_call3!(load_layout, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, crate::platform::rel(0x807D_DFB4u32), 0);
    abi_call3!(0x800C_8FB0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, crate::platform::rel(0x807D_DCC8u32), 8);
    abi_call4!(
        0x800C_90F0,
        screen + DNumberOfPeopleChange::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_DD20u32),
        crate::platform::rel(0x807C_7C40u32),
        0x12
    );
    let handle = abi_call1!(0x8000_7220, screen + DNumberOfPeopleChange::OFFSET_LAYOUT);
    number_of_people_change.set_unk_5d8(handle);
    abi_call4!(
        0x800C_8D60,
        screen + DNumberOfPeopleChange::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_DDD8u32),
        screen + 0x5DC,
        10
    );
    let text = call0_ret(0x800C_DC60);
    abi_call5!(
        0x800C_8F20,
        screen + DNumberOfPeopleChange::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_DE38u32),
        crate::platform::rel(0x807C_7C88u32),
        2,
        5
    );
    abi_call4!(
        0x800C_8EB0,
        screen + DNumberOfPeopleChange::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_DE80u32),
        screen + 0x604,
        4
    );
    abi_call5!(
        0x800C_9A60,
        number_of_people_change.unk_604(),
        text,
        2,
        0x1B,
        0
    );
    if platform::read_u32(0x8042_9F80) & 0x10 != 0 {
        let pane = number_of_people_change.unk_604() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }
    abi_call4!(
        0x800C_8E40,
        screen + DNumberOfPeopleChange::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_DF48u32),
        screen + 0x614,
        0xC
    );
    abi_call4!(
        0x800C_8DD0,
        screen + DNumberOfPeopleChange::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_DF88u32),
        screen + 0x644,
        2
    );
    platform::write_u8(screen + DNumberOfPeopleChange::OFFSET_LAYOUT + 0xC, 10);
    true
}

/// Tests that all four player sub-objects and the layout are ready.
///
/// # Original
/// - Ghidra: `FUN_80632950` at `0x80632950` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80632950_FUN_80632950.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// The layout query result when the four sub-objects exist, otherwise `0`.
///
/// # Side effects
/// None; the four sub-objects and the layout are only queried.
///
/// # Safety
/// `screen` and its four `+0xB4`/`+0x188`/`+0x25C`/`+0x330` sub-objects must be
/// live.
///
/// # Confidence
/// medium - the guard order is literal; `0x80006BF0` and `0x800C9930` are
/// unresolved queries whose exact predicates are not exported.
pub unsafe fn number_of_people_change_do_delete(screen: usize) -> u32 {
    if abi_call1!(0x8000_6BF0, screen + 0xB4) == 0 {
        return 0;
    }
    if abi_call1!(0x8000_6BF0, screen + 0x188) == 0 {
        return 0;
    }
    if abi_call1!(0x8000_6BF0, screen + 0x25C) == 0 {
        return 0;
    }
    if abi_call1!(0x8000_6BF0, screen + 0x330) == 0 {
        return 0;
    }
    // unknown: 0x800C9930 queries the layout state at +0x404.
    abi_call1!(0x800C_9930, screen + DNumberOfPeopleChange::OFFSET_LAYOUT)
}

/// Copies each player's placement transform into the pane records.
///
/// For the first three per-player records, the seat word at `+0x6B8` selects
/// one of the `N_pos1P` panes at `+0x5DC`. The function writes the model
/// position into the layout records `+0x264`, `+0x244` and `+0x208`, lifts the
/// `y` component by `DAT_807C7CA4`, and copies the scale words from the
/// `+0x268`/`+0x26C`/`+0x270` children.
///
/// # Original
/// - Ghidra: `FUN_80632af0` at `0x80632AF0` (712 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80632af0_FUN_80632af0.c`
///
/// # Arguments
/// * `screen` - character-change contents screen; the receiver is lost to the
///   `0x802DCD40` register-save thunk in the export.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six fields of three layout records per player record and the
/// `+0x2C..+0x48` words of the two `+0x250`/`+0x24C` child panes.
///
/// # Safety
/// `screen` and every recorded seat index must resolve to live layout records;
/// seat words are assumed to stay in `0..10`.
///
/// # Confidence
/// medium - the stores, offsets and the lifted `y` are literal; the record and
/// child roles are `// inferred:` from their use as transform slots.
pub unsafe fn number_of_people_change_set_cc_lyt_position(screen: usize) {
    let lift = platform::read_f32(crate::platform::rel(0x807C_7CA4));
    let zero_bits = platform::read_u32(crate::platform::rel(0x807C_7C9C));
    let mut record = screen;
    // observed: the C loop counter starts at 3, so three records are rewritten.
    for _ in 0..3 {
        let seat = NumberOfPeopleScreen::at(record).unk_6b8();
        if seat != 10 {
            let model = NumberOfPeopleChangeRow4::at(screen + seat as usize * 4).unk_5dc() as usize;
            let y = LytPane::at(model as usize).glb_mtx_13();
            let x = LytPane::at(model as usize).glb_mtx_03().to_bits();
            let scale_x = LytPane::at(model as usize).glb_mtx_00().to_bits();
            let scale_z = LytPane::at(model as usize).glb_mtx_11().to_bits();

            let pane = platform::read_u32(ptr_at(record + 0x78) + 0x264) as usize;
            LytPane::at(pane as usize).translate().set_x(f32::from_bits(x));
            LytPane::at(pane as usize).translate().set_y(lift + y);
            LytPane::at(pane as usize).translate().set_z(f32::from_bits(zero_bits));

            let pane = platform::read_u32(ptr_at(record + 0x98) + 0x244) as usize;
            LytPane::at(pane as usize).translate().set_x(f32::from_bits(x));
            LytPane::at(pane as usize).translate().set_y(lift + y);
            LytPane::at(pane as usize).translate().set_z(f32::from_bits(zero_bits));

            let pane = platform::read_u32(ptr_at(record + 0xA8) + 0x208) as usize;
            LytPane::at(pane as usize).translate().set_x(f32::from_bits(x));
            LytPane::at(pane as usize).translate().set_y(lift + y);
            LytPane::at(pane as usize).translate().set_z(f32::from_bits(zero_bits));
            LytPane::at(pane as usize).scale().set_x(f32::from_bits(scale_x));
            LytPane::at(pane as usize).scale().set_y(f32::from_bits(scale_z));

            // observed: the next pair is copied as raw words, without the lift.
            let high = platform::read_u32(ptr_at(record + 0x78) + 0x270) as usize;
            let high_view = NumberOfPeopleHigh::at(high);
            let low = platform::read_u32(ptr_at(record + 0x78) + 0x268) as usize;
            let top = high_view.unk_a0();
            let child_scale_x = LytPane::at(low as usize).glb_mtx_00().to_bits();
            let child_scale_z = LytPane::at(low as usize).glb_mtx_11().to_bits();

            let pane = platform::read_u32(ptr_at(record + 0x88) + 0x250) as usize;
            LytPane::at(pane as usize).translate().set_x(f32::from_bits(high_view.unk_90()));
            LytPane::at(pane as usize).translate().set_y(f32::from_bits(top));
            LytPane::at(pane as usize).translate().set_z(f32::from_bits(zero_bits));
            LytPane::at(pane as usize).scale().set_x(f32::from_bits(child_scale_x));
            LytPane::at(pane as usize).scale().set_y(f32::from_bits(child_scale_z));

            let low = platform::read_u32(ptr_at(record + 0x78) + 0x26C) as usize;
            let pane = platform::read_u32(ptr_at(record + 0x88) + 0x24C) as usize;
            let top = LytPane::at(low as usize).glb_mtx_13().to_bits();
            LytPane::at(pane as usize).translate().set_x(f32::from_bits(LytPane::at(low as usize).glb_mtx_03().to_bits()));
            LytPane::at(pane as usize).translate().set_y(f32::from_bits(top));
            LytPane::at(pane as usize).translate().set_z(f32::from_bits(zero_bits));
            LytPane::at(pane as usize).scale().set_x(f32::from_bits(child_scale_x));
            LytPane::at(pane as usize).scale().set_y(f32::from_bits(child_scale_z));

            let pane = platform::read_u32(ptr_at(record + 0x98) + 0x244) as usize;
            LytPane::at(pane as usize).scale().set_x(f32::from_bits(child_scale_x));
            LytPane::at(pane as usize).scale().set_y(f32::from_bits(child_scale_z));
        }
        record += 4;
    }
}

/// Publishes the four seat slots' used flags into the player-mode block.
///
/// # Original
/// - Ghidra: `FUN_80633140` at `0x80633140` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80633140_FUN_80633140.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the `+0x54` byte of each player object at `0x8042A028` to `1` when the
/// matching status word is `3` and writes the mode word `3`; otherwise clears
/// the byte.
///
/// # Safety
/// The player-manager table at `0x8042A028` and its four objects must be live.
///
/// # Confidence
/// high - every comparison, byte store and mode word is literal.
pub unsafe fn number_of_people_change_disable_inactive_controllers(screen: usize) {
    let managers = platform::read_u32(0x8042_A028) as usize;
    let modes = platform::read_u32(0x8042_9F7C) as usize;
    for slot in 0..4 {
        let status = NumberOfPeopleChangeRow4::at(screen + slot * 4).unk_690();
        let pane = NumberOfPeopleChangeRow4::at(managers + slot * 4).unk_4() as usize;
        let pane_view = NumberOfPeoplePane::at(pane);
        if status == 3 {
            pane_view.set_unk_54(1);
            NumberOfPeopleChangeRow4::at(modes + slot * 4).set_unk_384(3);
        } else {
            pane_view.set_unk_54(0);
        }
    }
}

/// Refreshes the four readiness panes and the selected-count word.
///
/// For each of the four slots the function tests the player object through
/// `0x80371870` and updates the pane flag at `+0xBB` of the pane group at
/// `+0x628`. When the mode word is below `1` it is raised to `1` on entry and
/// cleared again when the pane turns off and `+0x689` is set.
///
/// # Original
/// - Ghidra: `FUN_806331f0` at `0x806331F0` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806331f0_FUN_806331f0.c`
///
/// # Arguments
/// * `screen` - character-change contents screen; the receiver comes from the
///   `0x802DCD68` register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0xBB` flag of four panes and the four mode words at
/// `0x80429F7C + 0x384 + slot * 4`.
///
/// # Safety
/// The player table and every pane pointer must be live.
///
/// # Confidence
/// medium - the pane flags and mode words are literal; the callee at
/// `0x800B53A0`/`0x80371870` identity is unknown.
pub unsafe fn number_of_people_change_check_remo_connect(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    let modes = platform::read_u32(0x8042_9F7C) as usize;
    for slot in 0..4 {
        let pane = NumberOfPeopleChangeRow4::at(screen + slot * 4).unk_628() as usize;
        let flags = LytPane::at(pane as usize).flags_bb();
        let actor = player_actor(slot);
        let is_player = vmethod1(actor, 0x10, 0x8037_1870) != 0;
        if flags & 1 == 0 {
            if is_player {
                LytPane::at(pane as usize).set_flags_bb((flags & 0xFE) | 1);
                if (NumberOfPeopleChangeRow4::at(modes + slot * 4).unk_384() as i32) < 1 {
                    NumberOfPeopleChangeRow4::at(modes + slot * 4).set_unk_384(1);
                }
            }
        } else if !is_player {
            LytPane::at(pane as usize).set_flags_bb(flags & 0xFE);
            if number_of_people_change.unk_689() != 0 {
                NumberOfPeopleChangeRow4::at(modes + slot * 4).set_unk_384(0);
            }
        }
    }
}

/// Looks up one word of the four-row seat permutation table.
///
/// # Original
/// - Ghidra: `FUN_80633330` at `0x80633330` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80633330_FUN_80633330.c`
///
/// # Arguments
/// * `_screen` - unused; the C signature keeps the receiver that the caller
///   passes but the body never reads it.
/// * `row` - row index (`count - 1` at the only call site).
/// * `column` - column index `0..3`.
///
/// # Returns
/// The selected seat word.
///
/// # Side effects
/// None.
///
/// # Safety
/// `row`/`column` must stay inside the four-by-four table at `0x807C7CB0`.
///
/// # Confidence
/// high - the address is the literal `-0x7F838350` base plus `row * 0x10` and
/// `column * 4`.
pub unsafe fn number_of_people_change_get_base_for_player_count(_screen: usize, row: usize, column: usize) -> u32 {
    // observed: -0x7F838350 in the export is 0x807C7CB0 modulo 2^32.
    platform::read_u32(crate::platform::rel(0x807C_7CB0) + row * 0x10 + column * 4)
}

/// Initialises the four seat-index pairs from the permutation table.
///
/// # Original
/// - Ghidra: `FUN_80633350` at `0x80633350` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80633350_FUN_80633350.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x6B4` and `+0x6A4` words of all four per-player records from
/// [`number_of_people_change_get_base_for_player_count`] with row `count - 1`.
///
/// # Safety
/// `screen` must be live and `+0x6C4` must hold at least `1`.
///
/// # Confidence
/// high - the four-iteration loop and both destination offsets are literal.
pub unsafe fn number_of_people_change_calc_bases_for_player_count(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    let count = number_of_people_change.unk_6c4() as i32;
    let mut record = screen;
    for column in 0..4usize {
        let value = number_of_people_change_get_base_for_player_count(screen, (count - 1) as usize, column);
        NumberOfPeopleScreen::at(record).set_unk_6b4(value);
        NumberOfPeopleScreen::at(record).set_unk_6a4(value);
        record += 4;
    }
}

/// Fills the shared seat array with the first free seat for each unused player.
///
/// # Original
/// - Ghidra: `FUN_80633570` at `0x80633570` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80633570_FUN_80633570.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the four `+0x6E0` seat words into `0x80354E60..` for used players and
/// builds a `taken` bitmap; for every unused player it writes the first free
/// seat (clamped to `3`).
///
/// # Safety
/// The seat words must stay in `0..3` (the C indexes a four-byte stack array);
/// this translation guards that index instead of corrupting the stack.
///
/// # Confidence
/// medium - the selection tree is literal; the `taken` array and the global
/// seat array roles are `// inferred:` from the stores.
pub unsafe fn number_of_people_change_setup_player_types(screen: usize) {
    let mut taken = [0u8; 4];
    for slot in 0..4 {
        if NumberOfPeopleChangeRow4::at(screen + slot * 4).unk_690() == 3 {
            let seat = NumberOfPeopleChangeRow4::at(screen + slot * 4).unk_6e0();
            platform::write_u32(0x8035_4E60 + slot * 4, seat);
            if (seat as usize) < 4 {
                taken[seat as usize] = 1;
            }
        }
    }
    for slot in 0..4 {
        if NumberOfPeopleChangeRow4::at(screen + slot * 4).unk_690() != 3 {
            let mut free = 0u32;
            if taken[0] == 0 {
                taken[0] = 1;
            } else {
                free = 1;
                if taken[1] == 0 {
                    taken[1] = 1;
                } else {
                    free = 2;
                    if taken[2] == 0 {
                        taken[2] = 1;
                    } else {
                        free = 3;
                        if taken[3] == 0 {
                            taken[3] = 1;
                        } else {
                            free = 4;
                        }
                    }
                }
            }
            if free > 3 {
                free = 3;
            }
            platform::write_u32(0x8035_4E60 + slot * 4, free);
        }
    }
}

/// Tests whether the confirm input is pressed.
///
/// # Original
/// - Ghidra: `FUN_806336a0` at `0x806336A0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806336a0_FUN_806336a0.c`
///
/// # Arguments
/// None; the body reads the global mode word `0x80428732`.
///
/// # Returns
/// `1` when the pad query reports the `0x900` mask, otherwise `0`.
///
/// # Side effects
/// None; the pad/global object is only queried.
///
/// # Safety
/// The pad manager at `0x8042A468` must be live in the four-player mode.
///
/// # Confidence
/// medium - both branches and the `0x900` mask are literal; the mask's button
/// meaning is not exported.
pub unsafe fn number_of_people_change_check_cancel() -> u32 {
    if platform::read_u16(0x8042_8732) as i32 == 3 {
        if vmethod1(platform::read_u32(0x8042_A468) as usize, 0x20, 0x900) != 0 {
            return 1;
        }
    } else if abi_call1!(0x800B_53A0, 0) != 0 {
        return 1;
    }
    0
}

/// Initialises the screen's four player records, panes and state flags.
///
/// Reads the four global seat words, arms the per-player mode block at
/// `0x80429F7C`, fills the `+0x6E0`/`+0x6F0` seat pairs, then walks the four
/// player records: for a chosen player it lifts the model by
/// `DAT_807C7CF0`, links the record's child panes, publishes the selected
/// status array at `+0x690` and the selected count at `+0x6A0`, and clears the
/// two pane flags.
///
/// # Original
/// - Ghidra: `FUN_80633730` at `0x80633730` (932 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80633730_FUN_80633730.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four status words, the seat arrays, the per-player child panes,
/// the mode block at `0x80429F7C + 0x3CC`, the five `+0xBB` pane flags, the
/// `+0x680` flag, and starts the `+0x404` layout at clip `2`/`3`.
///
/// # Safety
/// `screen` and every seat/pointer field must resolve to live objects.
///
/// # Confidence
/// medium - every store, offset and call is literal; the pane and record roles
/// are `// inferred:` from the constructor layout and the sibling handlers.
pub unsafe fn number_of_people_change_execute_state_initial_setup(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    let modes = platform::read_u32(0x8042_9F7C) as usize;
    let modes_view = NumberOfPeopleModes::at(modes);
    if platform::read_u32(0x8042_9F80) & 0x10 != 0 {
        // unknown: 0x800BB130 receives the per-player mode block.
        abi_call1!(0x800B_B130, modes);
    }
    modes_view.set_unk_afc(1);
    number_of_people_change.set_unk_6a0(0);
    for slot in 0..4 {
        let seat = platform::read_u32(0x8035_4E60 + slot * 4);
        NumberOfPeopleChangeRow4::at(screen + slot * 4).set_unk_6e0(seat);
        NumberOfPeopleChangeRow4::at(screen + slot * 4).set_unk_6f0(seat);
        let status = (NumberOfPeopleChangeRow4::at(modes + slot * 4).unk_384() as i32);
        NumberOfPeopleChangeRow4::at(screen + slot * 4).set_unk_690(status);
        if status == 3 {
            number_of_people_change.set_unk_6a0(number_of_people_change.unk_6a0() + 1);
        }
    }
    crate::platform::in_frame(crate::platform::rel(0x8063_3350u32), || number_of_people_change_calc_bases_for_player_count(screen));

    let lift = platform::read_f32(crate::platform::rel(0x807C_7CF0));
    let word = platform::read_u32(crate::platform::rel(0x807C_7CAC));
    let count = number_of_people_change.unk_6c4() as i32;
    let mut record = screen;
    for slot in 0..4 {
        let seat = platform::read_u32(0x8035_4E60 + slot * 4) as usize;
        if NumberOfPeopleScreen::at(record).unk_690() == 3 {
            let model = NumberOfPeopleChangeRow4::at(screen + seat * 4).unk_64c() as usize;
            let icon = NumberOfPeopleModel::at(model);
            icon.set_unk_261(1);
            icon.set_unk_b0((f32::from_bits(icon.unk_b0()) + lift).to_bits());
        }
        let model = NumberOfPeopleChangeRow4::at(screen + seat * 4).unk_64c() as usize;
        let icon_2 = NumberOfPeopleModel::at(model);
        icon_2.set_unk_267(1);

        let pane = NumberOfPeopleScreen::at(record).unk_74() as usize;
        let panel = NumberOfPeoplePanel::at(pane);
        panel.set_unk_280((screen + 0x690) as u32);
        panel.set_unk_74(NumberOfPeopleScreen::at(record).unk_84());
        panel.set_unk_78(NumberOfPeopleScreen::at(record).unk_94());
        panel.set_unk_7c(NumberOfPeopleScreen::at(record).unk_a4());
        platform::write_u32(
            NumberOfPeopleScreen::at(record).unk_84() as usize + 0x208,
            NumberOfPeopleScreen::at(record).unk_a4(),
        );
        panel.set_unk_2e8(count as u32);
        panel.set_unk_288((screen + 0x6A0) as u32);
        panel.set_unk_80(number_of_people_change.unk_64c());
        panel.set_unk_84(number_of_people_change.unk_650());
        panel.set_unk_88(number_of_people_change.unk_654());
        panel.set_unk_8c(number_of_people_change.unk_658());
        NumberOfPeopleScreen::at(record).set_unk_6d0(0xFFFF_FFFF);

        let group = NumberOfPeopleScreen::at(record).unk_a4() as usize;
        let group_view = NumberOfPeopleGroup::at(group);
        let sub = group_view.unk_21c() as usize;
        LytPane::at(sub as usize).set_flags_bb((LytPane::at(sub as usize).flags_bb() & 0xFE) | 1);
        let sub = group_view.unk_220() as usize;
        LytPane::at(sub as usize).set_flags_bb((LytPane::at(sub as usize).flags_bb() & 0xFE) | 1);

        platform::write_u32(
            NumberOfPeopleScreen::at(record).unk_64c() as usize + 0x25C,
            word,
        );
        panel.set_unk_2f0(word);
        record += 4;
    }
    number_of_people_change.set_unk_6d0(0);

    if platform::read_u16(0x8042_8732) as i32 == 3 {
        for offset in [0x61Cusize, 0x620, 0x624, 0x604, 0x608] {
            let pane = platform::read_u32(screen + offset) as usize;
            let flags = LytPane::at(pane as usize).flags_bb();
            let on = offset != 0x624 && offset != 0x608;
            LytPane::at(pane as usize).set_flags_bb((flags & 0xFE) | u8::from(on));
        }
    } else {
        for offset in [0x624usize, 0x61C, 0x620, 0x604, 0x608] {
            let pane = platform::read_u32(screen + offset) as usize;
            let flags = LytPane::at(pane as usize).flags_bb();
            let on = offset == 0x624 || offset == 0x608;
            LytPane::at(pane as usize).set_flags_bb((flags & 0xFE) | u8::from(on));
        }
        let text = call0_ret(0x800C_DC60);
        modes_view.set_unk_3cc(count as u32);
        abi_call5!(
            0x800C_9A60,
            number_of_people_change.unk_608(),
            text,
            2,
            0x1C,
            0
        );
    }
    abi_call1!(0x800C_9500, screen + DNumberOfPeopleChange::OFFSET_LAYOUT);
    abi_call3!(0x800C_93D0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 2, 0);
    abi_call3!(0x800C_93D0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 3, 0);
    let pane = number_of_people_change.unk_5d8() as usize;
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);
    number_of_people_change.set_unk_680(0);
    vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6608));
}

/// Starts the screen's enter animation and resets the player records.
///
/// # Original
/// - Ghidra: `FUN_80633b20` at `0x80633B20` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80633b20_FUN_80633b20.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x687`/`+0x688`, starts clips `0`/`1`, updates the per-player child
/// panes, links the three arrays at `+0x6D0`/`+0x6E0`/`+0x6F0`, invokes the
/// four `+0x64C` animation vtable slots, and arms the special player-0 flag.
///
/// # Safety
/// `screen` and the four `+0x64C` records must be live.
///
/// # Confidence
/// medium - the stores and the vtable chain are literal; the dropped receiver
/// of the four virtual `+0xAC` calls is supplied from the record's `+0x128`
/// holder, which is `// inferred:` from the surrounding fields.
pub unsafe fn number_of_people_change_initialize_state_on_stage_anime_end_wait(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    number_of_people_change.set_unk_687(1);
    number_of_people_change.set_unk_688(0);
    abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 1, 0);
    abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0, 0);
    let zero_bits = platform::read_u32(crate::platform::rel(0x807C_7C9C));
    let count = number_of_people_change.unk_6c4() as i32;
    let mut record = screen;
    let mut slot = 1;
    while slot < count {
        platform::write_u8(ptr_at(record + 0x78) + 0x295, 1);
        let model = ptr_at(record + 0xA8);
        let group_view = NumberOfPeopleGroup::at(model);
        group_view.set_unk_23c(0);
        group_view.set_unk_239(1);
        group_view.set_unk_248(3);
        group_view.set_unk_24c(0);
        group_view.set_unk_234(zero_bits);
        platform::write_u32(ptr_at(record + 0x78) + 0x284, (screen + 0x6D0) as u32);
        platform::write_u32(ptr_at(record + 0x78) + 0x28C, (screen + 0x6E0) as u32);
        platform::write_u32(ptr_at(record + 0x78) + 0x290, (screen + 0x6F0) as u32);
        record += 4;
        slot += 1;
    }
    let mut record = screen;
    for _ in 0..4 {
        let holder = ptr_at(ptr_at(record + 0x64C) + 0x128);
        let animation = ptr_at(holder + 4);
        vmethod0(animation, 0xAC);
        record += 4;
    }
    if platform::read_u16(0x8042_8732) as i32 == 3 {
        platform::write_u8(ptr_at(screen + 0x64C) + 0x26A, 1);
    }
}

/// Waits for both layout animations, then arms state `0x80826648`.
///
/// # Original
/// - Ghidra: `FUN_80633c50` at `0x80633C50` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80633c50_FUN_80633c50.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches state `0x80826648` when clips `0` and `1` have finished.
///
/// # Safety
/// `screen` and its interface object at `+0x59C` must be live.
///
/// # Confidence
/// high - both animation queries, the zero test and the state id are literal.
pub unsafe fn number_of_people_change_execute_state_on_stage_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 1) == 0
        && abi_call2!(0x800C_9610, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0) == 0
    {
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6648));
    }
}

/// Advances the ready-check state and plays the confirm cue.
///
/// In the four-player mode it scans the four player objects, and when a free
/// player confirms it calls `0x8010E600` and leaves the function. Otherwise it
/// compares the selected count with the required count and dispatches one of
/// the three state descriptors.
///
/// # Original
/// - Ghidra: `FUN_80633d00` at `0x80633D00` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80633d00_FUN_80633d00.c`
///
/// # Arguments
/// * `screen` - character-change contents screen; the receiver comes from the
///   `0x802DCD70` register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x8010E600`, the paired-single placement `0x806333D0` (kept as an
/// address because its GQR state is not recoverable), and dispatches states
/// `0x80826688`, `0x808266C8` or `0x80826748`.
///
/// # Safety
/// The player table, the pad manager and `screen` must be live.
///
/// # Confidence
/// medium - every branch and state id is literal; the player query chain is
/// reconstructed through [`player_actor`] and the GQR body stays an address.
pub unsafe fn number_of_people_change_execute_state_info_on_stage_anime_end_wait(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    if platform::read_u16(0x8042_8732) as i32 == 3 {
        for slot in 0..4 {
            let actor = player_actor(slot);
            if vmethod1(actor, 0x10, 0x8037_1870) == 0
                && abi_call1!(0x800B_4710, slot as u32) != 0
            {
                abi_call2!(
                    0x8010_E600,
                    platform::read_u32(0x8042_A2D8),
                    slot as u32
                );
                return;
            }
        }
    }
    if (number_of_people_change.unk_6a0() as i32) < (number_of_people_change.unk_6c4() as i32) {
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6688));
    } else if platform::read_u16(0x8042_8732) as i32 == 3 {
        // unknown: 0x806333D0 is the paired-single pane placement body; only
        // its address and single receiver argument are claimed here.
        abi_call1!(crate::platform::rel(0x8063_33D0), screen);
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_66C8));
    } else {
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6748));
    }
}

/// Waits for the per-player fade-outs and chooses the confirm/cancel path.
///
/// # Original
/// - Ghidra: `FUN_80633e90` at `0x80633E90` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80633e90_FUN_80633e90.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays sound cue `0x79` or `0x7A`, sets `+0x6C8`, sets the per-player
/// `+0x29B` flags and dispatches `0x80826708` or `0x80826848`.
///
/// # Safety
/// `screen` and its four `+0x78` child panes must be live.
///
/// # Confidence
/// medium - the scans and state ids are literal; the `+0x296`/`+0x29A`/`+0x29B`
/// pane flags are `// inferred:` from their use as fade/ready gates.
pub unsafe fn number_of_people_change_execute_state_now_entrant_recruit(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    let count = number_of_people_change.unk_6c4() as i32;
    if count > 1 {
        let mut left = count - 1;
        let mut record = screen;
        loop {
            if platform::read_u8(ptr_at(record + 0x78) + 0x296) != 0 {
                return;
            }
            left -= 1;
            record += 4;
            if left == 0 {
                break;
            }
        }
    }
    if crate::platform::in_frame(crate::platform::rel(0x8063_36A0u32), || number_of_people_change_check_cancel()) == 0 {
        if platform::read_u16(0x8042_8732) as i32 != 3 {
            let mut left = count - 1;
            let mut record = screen;
            if count > 1 {
                loop {
                    if platform::read_u8(ptr_at(record + 0x78) + 0x29A) == 0 {
                        return;
                    }
                    left -= 1;
                    record += 4;
                    if left == 0 {
                        break;
                    }
                }
            }
            let mut record = screen;
            let mut slot = 1;
            while slot < count {
                platform::write_u8(ptr_at(record + 0x78) + 0x29B, 1);
                record += 4;
                slot += 1;
            }
            vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6708));
        }
    } else {
        if platform::read_u16(0x8042_8732) as i32 == 3 {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
        } else {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7A, 1);
        }
        if platform::read_u16(0x8042_8732) as i32 == 3 {
            number_of_people_change.set_unk_6c8(0);
        } else {
            number_of_people_change.set_unk_6c8(1);
        }
        let mut record = screen;
        let mut slot = 1;
        while slot < count {
            platform::write_u8(ptr_at(record + 0x78) + 0x29B, 1);
            record += 4;
            slot += 1;
        }
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6848));
    }
}

/// Confirms the selection when the per-player fade-outs finish.
///
/// # Original
/// - Ghidra: `FUN_80634090` at `0x80634090` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80634090_FUN_80634090.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays cue `0x79`/`0x7A`, clears `+0x6C8`, sets the per-player `+0x29B`
/// flags and dispatches `0x80826848`.
///
/// # Safety
/// `screen` and its four `+0x78` child panes must be live.
///
/// # Confidence
/// medium - the scan and the state id are literal; the pane flag role is
/// `// inferred:`.
pub unsafe fn number_of_people_change_execute_state_story_mode_course_select_exit_wait(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    let count = number_of_people_change.unk_6c4() as i32;
    if count > 1 {
        let mut left = count - 1;
        let mut record = screen;
        loop {
            if platform::read_u8(ptr_at(record + 0x78) + 0x296) != 0 {
                return;
            }
            left -= 1;
            record += 4;
            if left == 0 {
                break;
            }
        }
    }
    if crate::platform::in_frame(crate::platform::rel(0x8063_36A0u32), || number_of_people_change_check_cancel()) != 0 {
        if platform::read_u16(0x8042_8732) as i32 == 3 {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
        } else {
            abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7A, 1);
        }
        number_of_people_change.set_unk_6c8(0);
        let mut record = screen;
        let mut slot = 1;
        while slot < count {
            platform::write_u8(ptr_at(record + 0x78) + 0x29B, 1);
            record += 4;
            slot += 1;
        }
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6848));
    }
}

/// Clears the four player panes and starts the exit animation.
///
/// # Original
/// - Ghidra: `FUN_806341e0` at `0x806341E0` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806341e0_FUN_806341e0.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts clips `4`, `2`, `5` and `3`, sets the four `+0x266` flags, clears the
/// two `+0x21C`/`+0x220` pane flags per player, and sets `+0x688`/`+0x680`.
///
/// # Safety
/// `screen` and its four `+0xA4` group pointers must be live.
///
/// # Confidence
/// high - the four identical pane groups and all clip ids are literal.
pub unsafe fn number_of_people_change_initialize_state_button_on_stage_anime_end_wait(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 4, 0);
    abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 2, 0);
    abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 5, 0);
    abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 3, 0);
    for slot in 0..4 {
        platform::write_u8(ptr_at(screen + 0x64C + slot * 4) + 0x266, 1);
        let group = ptr_at(screen + 0xA4 + slot * 4);
        for pane_off in [0x21Cusize, 0x220] {
            let pane = ptr_at(group + pane_off);
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        }
    }
    number_of_people_change.set_unk_688(1);
    number_of_people_change.set_unk_680(0);
}

/// Waits for the four exit animations, then arms the next state.
///
/// # Original
/// - Ghidra: `FUN_80634310` at `0x80634310` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80634310_FUN_80634310.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x6C8`, writes `0xFFFFFFFF` to `+0x6CC` and dispatches
/// `0x80826788` when clips `4`, `2`, `5` and `3` have finished.
///
/// # Safety
/// `screen` and its `+0x59C` interface must be live.
///
/// # Confidence
/// high - the four queries, the two stores and the state id are literal.
pub unsafe fn number_of_people_change_execute_state_button_on_stage_anime_end_wait(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    if abi_call2!(0x800C_9610, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 4) == 0
        && abi_call2!(0x800C_9610, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 2) == 0
        && abi_call2!(0x800C_9610, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 5) == 0
        && abi_call2!(0x800C_9610, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 3) == 0
    {
        number_of_people_change.set_unk_6c8(0);
        number_of_people_change.set_unk_6cc(0xFFFF_FFFF);
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6788));
    }
}

/// Plays the current and previous cursor clips.
///
/// # Original
/// - Ghidra: `FUN_806343d0` at `0x806343D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806343d0_FUN_806343d0.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts clip `+0x6CC + 0xC` when the previous index is non-negative, then
/// clip `+0x6C8 + 6`.
///
/// # Safety
/// `screen` and its layout must be live; the two indices must be valid clips.
///
/// # Confidence
/// high - both offsets and the `-1` guard are literal.
pub unsafe fn number_of_people_change_initialize_state_button_change_anime_end_wait(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    if (number_of_people_change.unk_6cc() as i32) >= 0 {
        abi_call3!(
            0x800C_92F0,
            screen + DNumberOfPeopleChange::OFFSET_LAYOUT,
            (number_of_people_change.unk_6cc() as i32) + 0x0C,
            0
        );
    }
    abi_call3!(
        0x800C_92F0,
        screen + DNumberOfPeopleChange::OFFSET_LAYOUT,
        (number_of_people_change.unk_6c8() as i32) + 6,
        0
    );
}

/// Waits for the two cursor clips, then arms the cursor-move state.
///
/// # Original
/// - Ghidra: `FUN_80634430` at `0x80634430` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80634430_FUN_80634430.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches `0x808267C8` when the previous clip (if any) and the current clip
/// have both finished.
///
/// # Safety
/// `screen` and its `+0x59C` interface must be live.
///
/// # Confidence
/// high - the negative-index guard and both animation queries are literal.
pub unsafe fn number_of_people_change_execute_state_button_change_anime_end_wait(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    let previous = number_of_people_change.unk_6cc() as i32;
    let previous_done = previous < 0
        || abi_call2!(0x800C_9610, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, previous + 0x0C) == 0;
    if previous_done
        && abi_call2!(
            0x800C_9610,
            screen + DNumberOfPeopleChange::OFFSET_LAYOUT,
            (number_of_people_change.unk_6c8() as i32) + 6
        ) == 0
    {
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_67C8));
    }
}

/// Switches the cursor between the cancel and confirm rows on pad input.
///
/// # Original
/// - Ghidra: `FUN_806344e0` at `0x806344E0` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806344e0_FUN_806344e0.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Moves `+0x6C8` between `0` and `1`, plays cues `0x78`, `0x79`, `0x7A`,
/// `0x323` or `0x324`, updates `+0x6CC`, and dispatches `0x80826788` or
/// `0x80826808`.
///
/// # Safety
/// The pad manager, the sound object and `screen` must be live.
///
/// # Confidence
/// medium - the masks `8`/`4` and the four cue ids are literal; the pad row
/// meaning is `// inferred:` from the two-way state swap.
pub unsafe fn number_of_people_change_execute_state_button_select(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    let current = number_of_people_change.unk_6c8() as i32;
    let mut next = current;
    let pad = platform::read_u32(
        platform::read_u32(0x8042_9F50) as usize + platform::read_i32(0x8042_A464) as usize * 4 + 4,
    ) as usize;
    let pad_fields = UirNumberOfPeopleChangePad::at(pad);
    if current == 0 {
        if pad_fields.unk_1c() & 8 != 0 {
            next = 1;
        }
    } else if current == 1 && pad_fields.unk_1c() & 4 != 0 {
        next = 0;
    }
    if current == next {
        if vmethod1(platform::read_u32(0x8042_A468) as usize, 0x20, 0x900) != 0 {
            if (number_of_people_change.unk_6c8() as i32) == 0 {
                abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
                if platform::read_u32(0x8042_9F80) & 0x10 == 0 {
                    if platform::read_i32(ptr_at(screen + 0x64C) + 0x238) == 3 {
                        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x324, 1);
                    } else {
                        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x323, 1);
                    }
                }
            } else {
                abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7A, 1);
            }
            vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6808));
        }
    } else {
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x78, 1);
        number_of_people_change.set_unk_6cc(number_of_people_change.unk_6c8());
        number_of_people_change.set_unk_6c8(next as u32);
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6788));
    }
}

/// Waits for the last animation, then arms the confirm state.
///
/// # Original
/// - Ghidra: `FUN_806346b0` at `0x806346B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806346b0_FUN_806346b0.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches `0x80826848` when animation `0xFFFFFFFF` has finished.
///
/// # Safety
/// `screen` and its `+0x59C` interface must be live.
///
/// # Confidence
/// high - one query, one zero test and one state id.
pub unsafe fn number_of_people_change_execute_state_button_decision(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6848));
    }
}

/// Selects the confirm/cancel cursor clips for the current mode.
///
/// # Original
/// - Ghidra: `FUN_80634720` at `0x80634720` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80634720_FUN_80634720.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts clips `0x11`/`0x10`, `0x11`/`0x10` or `0xF`/`0xE` depending on the
/// global mode and `+0x6C8`, then sets `+0x687`.
///
/// # Safety
/// `screen` and its layout must be live.
///
/// # Confidence
/// high - the three mode branches and all six clip ids are literal.
pub unsafe fn number_of_people_change_initialize_state_exit_anime_end_check(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    number_of_people_change.set_unk_680(0);
    if platform::read_u16(0x8042_8732) as i32 == 3 {
        if number_of_people_change.unk_688() == 0 {
            abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0x11, 0);
        }
        abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0x10, 0);
    } else if (number_of_people_change.unk_6c8() as i32) == 1 {
        if number_of_people_change.unk_688() == 0 {
            abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0x11, 0);
        }
        abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0x10, 0);
    } else {
        if number_of_people_change.unk_688() == 0 {
            abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0xF, 0);
        }
        abi_call3!(0x800C_92F0, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0xE, 0);
    }
    number_of_people_change.set_unk_687(1);
}

/// Closes the screen and restores the four player states.
///
/// # Original
/// - Ghidra: `FUN_80634800` at `0x80634800` (508 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80634800_FUN_80634800.c`
///
/// # Arguments
/// * `screen` - character-change contents screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the `+0x5D8` pane flag, dispatches `0x808265C8`, clears
/// `0x80429F7C + 0xAFC` and the per-player mode words, updates the four seat
/// pairs and child panes, then either publishes the four status words or runs
/// [`number_of_people_change_setup_player_types`]/[`number_of_people_change_disable_inactive_controllers`]; finally it flushes the save board at
/// `0x80429F7C + 8`.
///
/// # Safety
/// `screen`, the player table and the save board must be live.
///
/// # Confidence
/// medium - the long body is fully literal; the seat-permutation table at
/// `0x807C7C20` and the player-mode block roles are `// inferred:`.
pub unsafe fn number_of_people_change_execute_state_exit_anime_end_check(screen: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(screen);
    if abi_call2!(0x800C_9610, screen + DNumberOfPeopleChange::OFFSET_LAYOUT, 0xFFFF_FFFF) != 0 {
        return;
    }
    let dialog = number_of_people_change.unk_5d8() as usize;
    LytPane::at(dialog as usize).set_flags_bb(LytPane::at(dialog as usize).flags_bb() & 0xFE);
    vmethod1(screen + DNumberOfPeopleChange::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_65C8));
    number_of_people_change.set_unk_67e(0);
    let modes = platform::read_u32(0x8042_9F7C) as usize;
    let modes_view = NumberOfPeopleModes::at(modes);
    modes_view.set_unk_afc(0);
    let permutation = crate::platform::rel(0x807C_7C20usize);
    let seats = 0x8035_4E60usize;
    let mut record = screen;
    for slot in 0..4 {
        if (number_of_people_change.unk_6c8() as i32) == 1
            && platform::read_u16(0x8042_8732) as i32 == 10
        {
            let value = NumberOfPeopleChangePermutationArray::at(permutation).unk_0(slot as usize);
            NumberOfPeopleScreen::at(record).set_unk_6e0(value);
            NumberOfPeopleChangeSeatsArray::at(seats).set_unk_0(slot as usize, value);
        }
        let seat = NumberOfPeopleChangeSeatsArray::at(seats).unk_0(slot as usize) as usize;
        let model = NumberOfPeopleChangeRow4::at(screen + seat * 4).unk_64c() as usize;
        let icon = NumberOfPeopleModel::at(model);
        if icon.unk_261() != 0 {
            icon.set_unk_269(1);
        }
        NumberOfPeopleChangeRow4::at(modes + slot * 4).set_unk_384(0);
        let group = NumberOfPeopleScreen::at(record).unk_a4() as usize;
        for pane_off in [0x20Cusize, 0x210, 0x214, 0x218] {
            let pane = platform::read_u32(group + pane_off) as usize;
            LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
        }
        let group = NumberOfPeopleScreen::at(record).unk_a4() as usize;
        let group_view = NumberOfPeopleGroup::at(group);
        group_view.set_unk_23c(0);
        group_view.set_unk_239(0);
        record += 4;
    }
    if (number_of_people_change.unk_6c8() as i32) == 1 {
        for slot in 0..4 {
            let status = NumberOfPeopleChangeRow4::at(screen + slot * 4).unk_690();
            let value = if status == 3 { status } else { 0 };
            NumberOfPeopleChangeRow4::at(modes + slot * 4).set_unk_384((value) as u32);
        }
    } else {
        number_of_people_change_setup_player_types(screen);
        number_of_people_change_disable_inactive_controllers(screen);
        platform::write_u8(platform::read_u32(0x8042_A2D8) as usize + 0xB8D, 1);
    }
    let board = modes + 8;
    if abi_call1!(0x8008_EEC0, board) == 0 {
        abi_call1!(0x8008_EDB0, board);
    }
}

/// Synchronises the four model-pane transforms from the `+0x5DC` object table.
///
/// # Original
/// - Ghidra: `FUN_80632dc0` at `0x80632DC0` (884 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80632dc0_FUN_80632dc0.c`
///
/// # Arguments
/// * `this` - owner: pane pointer table `+0x5DC`, target table `+0x64C`,
///   per-slot type `+0x690`, per-slot index `+0x6A4`, per-slot target
///   `+0x6F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the twelve-word transform block out of `+0x5DC`, runs it through
/// `0x800B32E0`, writes the three position lanes into the target panes'
/// `+0xAC..+0xB4`, and writes the `+0x220`/`+0x228`/`+0x25C` fields.
///
/// # Safety
/// `this` and the `+0x5DC`/`+0x64C` pointers must be live; `0x80428732` must be
/// readable (main.dol data).
///
/// # Confidence
/// medium - the twelve-word blocks are copied by raw offset and only their three
/// position lanes are semantically used, and path B's `bdnz` loop runs twice with
/// `this += 8`, so it addresses two *pairs* of objects (`+0x64C`/`+0x650`, then
/// `+0x654`/`+0x658`), not one pair with a `0xE4` stride.
pub unsafe fn number_of_people_change_set2d_ply_position(this: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(this);
    let one = platform::read_f32(crate::platform::rel(0x807C_7CA8));
    let fifty = platform::read_f32(crate::platform::rel(0x807C_7CAC));

    // observed: `lhz r0,-30926(r4)` with `lis r4,0x8043`.
    if platform::read_u16(0x8042_8732) == 3 {
        let zero = platform::read_f32(crate::platform::rel(0x807C_7C9C)).to_bits();
        let mut index = 0usize;
        while index < 4 {
            let target_index = (NumberOfPeopleChangeRow4::at(this + index * 4).unk_6f0() as i32);
            if target_index >= 0 && NumberOfPeopleChangeRow4::at(this + index * 4).unk_690() == 3 {
                let source_index = NumberOfPeopleChangeRow4::at(this + index * 4).unk_6a4() as usize;
                let source = ptr_at(this + source_index * 4 + 0x5DC);
                let mut block = [0u32; 12];
                let mut word = 0usize;
                while word < 12 {
                    block[word] = NumberOfPeopleChangeRow4::at(source + word * 4).unk_84();
                    word += 1;
                }
                let staging = crate::platform::GuestLocal::new( [block[3], block[7], zero]);
                let mut result = crate::platform::GuestLocal::new( [0u32; 3]);
                abi_call2!(
                    0x800B_32E0,
                    result.as_mut_ptr() as u32,
                    staging.as_ptr() as u32
                );
                let target = ptr_at(this + target_index as usize * 4 + 0x64C);
                let icon_5 = NumberOfPeopleModel::at(target);
                icon_5.set_unk_ac(result[0]);
                icon_5.set_unk_b0(result[1]);
                icon_5.set_unk_b4(result[2]);

                let source = ptr_at(this + source_index * 4 + 0x5DC);
                let origin_view = NumberOfPeopleOrigin::at(source);
                let target = ptr_at(this + target_index as usize * 4 + 0x64C);
                let icon_6 = NumberOfPeopleModel::at(target);
                icon_6.set_unk_220(origin_view.unk_44());
                icon_6.set_unk_224(origin_view.unk_48());
                icon_6.set_unk_228(one);
                icon_6.set_unk_25c(fifty);
            }
            index += 1;
        }
    } else {
        let base = this + (number_of_people_change.unk_6a4() as i32) as usize * 4;
        let source = ptr_at(base + 0x5DC);
        let mut block = [0u32; 12];
        let mut word = 0usize;
        while word < 12 {
            block[word] = NumberOfPeopleChangeRow4::at(source + word * 4).unk_84();
            word += 1;
        }
        let staging = crate::platform::GuestLocal::new( [block[3], block[7], 0u32]);
        let mut result = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(
            0x800B_32E0,
            result.as_mut_ptr() as u32,
            staging.as_ptr() as u32
        );
        let first = ptr_at(this + 0x64C);
        let first_view = NumberOfPeopleModel::at(first);
        first_view.set_unk_ac(result[0]);
        first_view.set_unk_b0(result[1]);
        first_view.set_unk_b4(result[2]);

        let mut step = 0usize;
        while step < 2 {
            let object = ptr_at(this + 0x64C + 8 * step);
            let icon = NumberOfPeopleModel::at(object);
            let keep_x = icon.unk_ac();
            let keep_z = icon.unk_b4();
            icon.set_unk_ac(keep_x);
            icon.set_unk_b0(result[1]);
            icon.set_unk_b4(keep_z);

            let origin = ptr_at(base + 0x5DC);
            let object = ptr_at(this + 0x64C + 8 * step);
            let icon_2 = NumberOfPeopleModel::at(object);
            icon_2.set_unk_220(NumberOfPeopleOrigin::at(origin).unk_44());
            icon_2.set_unk_224(NumberOfPeopleOrigin::at(origin).unk_48());
            icon_2.set_unk_228(one);
            icon_2.set_unk_25c(fifty);

            let object = ptr_at(this + 0x650 + 8 * step);
            let icon_3 = NumberOfPeopleModel::at(object);
            let keep_x = icon_3.unk_ac();
            let keep_z = icon_3.unk_b4();
            icon_3.set_unk_ac(keep_x);
            icon_3.set_unk_b0(result[1]);
            icon_3.set_unk_b4(keep_z);

            let origin = ptr_at(base + 0x5DC);
            let object = ptr_at(this + 0x650 + 8 * step);
            let icon_4 = NumberOfPeopleModel::at(object);
            icon_4.set_unk_220(NumberOfPeopleOrigin::at(origin).unk_44());
            icon_4.set_unk_224(NumberOfPeopleOrigin::at(origin).unk_48());
            icon_4.set_unk_228(one);
            icon_4.set_unk_25c(fifty);
            step += 1;
        }
    }
}

/// Copies one collision object's 3x4 matrix into four parallel pane arrays.
///
/// For each of four pane slots the body reads the selected collision element
/// (`+0x6A4` selection, `+0x5DC` element table), assembles a twelve-word matrix
/// from the element's `+0x84..+0xA4` fields, converts it to a position through
/// `0x800B32E0`, and scatters `{x, y, z}` into the four arrays reachable from
/// `+0x74`/`+0x78`/`+0x7C`/`+0x80` at `+0x2A4` plus a `0xC`-per-slot offset.
///
/// # Original
/// - Ghidra: `FUN_806333d0` at `0x806333D0` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806333d0_FUN_806333d0.c`
///
/// # Arguments
/// * `this` - actor: selection words `+0x6A4 + 4*i`, element table
///   `+0x5DC + 4*sel`, four output arrays `+0x74..+0x80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes twelve floats per slot into the four output arrays (four copies of
/// the same three-vector).
///
/// # Safety
/// `this` must be a live actor; every selected element pointer and every output
/// array pointer must be valid for `0x2AC + 0xC * i` bytes.
///
/// # Confidence
/// medium - every load, store and call site is literal; the row/column meaning
/// of the twelve-word block handed to `0x800B32E0` is not recoverable, so the
/// words are emitted in the export's order.
pub unsafe fn number_of_people_change_set_player_select_pos(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_7C9C)); // 0.0
    let mut slot = 0usize;
    while slot < 4 {
        let sel = NumberOfPeopleChangeRow4::at(this + slot * 4).unk_6a4();
        // observed: the export zeroes the three output floats first and leaves
        // them zero when the selection word is exactly 10.
        let mut out = crate::platform::GuestLocal::new( [zero, zero, zero]);
        if sel != 10 {
            let element = NumberOfPeopleChangeRow4::at(this + sel as usize * 4).unk_5dc() as usize;
            // unknown: 3x4 layout. The export interleaves the two position
            // fields into m[0]/m[1] and repeats them at m[6]/m[10], and forces
            // m[2] to 0.0; the twelve words are otherwise a literal copy.
            let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
            matrix[0] = LytPane::at(element as usize).glb_mtx_03().to_bits();
            matrix[1] = LytPane::at(element as usize).glb_mtx_13().to_bits();
            matrix[2] = 0; // 0.0f32
            matrix[3] = LytPane::at(element as usize).glb_mtx_00().to_bits();
            matrix[4] = LytPane::at(element as usize).glb_mtx_01().to_bits();
            matrix[5] = LytPane::at(element as usize).glb_mtx_02().to_bits();
            matrix[6] = matrix[0];
            matrix[7] = LytPane::at(element as usize).glb_mtx_10().to_bits();
            matrix[8] = LytPane::at(element as usize).glb_mtx_11().to_bits();
            matrix[9] = LytPane::at(element as usize).glb_mtx_12().to_bits();
            matrix[10] = matrix[1];
            matrix[11] = LytPane::at(element as usize).glb_mtx_20().to_bits();
            // The export also copies e+0xA8/e+0xAC/e+0xB0 to r1+0x44..0x4C, but
            // those three words lie past the twelve-word block and are never
            // read by the callee (dead stores).
            abi_call2!(
                0x800B_32E0,
                out.as_mut_ptr() as usize,
                matrix.as_ptr() as usize
            );
        }
        // observed: the scatter runs even when the selection was skipped.
        let mut lane = 0usize;
        while lane < 4 {
            let base = NumberOfPeopleChangeRow4::at(this + lane * 4).unk_74() as usize + slot * 0xC;
            let positions_view = NumberOfPeoplePositions::at(base);
            positions_view.set_unk_2a4(out[0]);
            positions_view.set_unk_2a8(out[1]);
            positions_view.set_unk_2ac(out[2]);
            lane += 1;
        }
        slot += 1;
    }
}

/// Finds the highest probe value among slots 1..3 and copies it into six panes.
///
/// Each slot object at `this+0xA4+4*i` is probed twice with the same byte test
/// `0x800C9610(obj+0x70, 0)`. When the probe is non-zero the value is
/// `*(f32*)(*(u32*)(*(u32*)(obj+0x1F4)) + 8)`, otherwise `107.0`. Slots whose
/// value is not `>=` the running maximum are skipped; the first slot that
/// qualifies is re-probed and its value becomes the result. The value is then
/// stored into the three `+0x2EC` panes and the three `+0x2B4` panes.
///
/// # Original
/// - Ghidra: `FUN_806329e0` at `0x806329E0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806329e0_FUN_806329e0.c`
///
/// # Arguments
/// * `this` - actor: slot array at `+0xA4`, target panes at `+0x78..+0x90`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six pane float writes and up to six probe calls.
///
/// # Safety
/// Every slot pointer at `+0xA4..+0xB0` must be null or a live record whose
/// `+0x1F4` chain resolves to a readable `f32`.
///
/// # Confidence
/// high - the loop, both probes and the `cror`-merged skip are literal. The
/// second probe's index is `0`, not `4*i`: `0x80632A50` is `li r4,0` and the
/// `rlwinm r0,r27,2` result is consumed only by the `add` that re-selects the
/// slot pointer.
pub unsafe fn number_of_people_change_set_cc_anim_frame(this: usize) {
    let number_of_people_change = DNumberOfPeopleChange::at(this);
    let mut maximum = -1.0f32; // observed: 0x807C7C9C
    let mut index = 1usize;
    while index < 4 {
        let object = NumberOfPeopleChangeRow4::at(this + index * 4).unk_a4() as usize;
        let object_fields = UirNumberOfPeopleChangeObject::at(object);
        let value = if abi_call2!(0x800C_9610, object + 0x70, 0) != 0 {
            let record = object_fields.unk_1f4() as usize;
            platform::read_f32(platform::read_u32(record) as usize + 8)
        } else {
            107.0f32 // observed: 0x807C7CA0
        };
        // observed: `cror 2,1,2` + `bne` skips when `value < maximum` (and on NaN)
        if !(value >= maximum) {
            index += 1;
            continue;
        }
        let selected = NumberOfPeopleChangeRow4::at(this + index * 4).unk_a4() as usize;
        maximum = if abi_call2!(0x800C_9610, selected + 0x70, 0) != 0 {
            let record = NumberOfPeopleSelected::at(selected).unk_1f4() as usize;
            platform::read_f32(platform::read_u32(record) as usize + 8)
        } else {
            107.0f32
        };
        break;
    }

    platform::write_f32(number_of_people_change.unk_78() as usize + 0x2EC, maximum);
    platform::write_f32(number_of_people_change.unk_88() as usize + 0x2B4, maximum);
    platform::write_f32(number_of_people_change.unk_7c() as usize + 0x2EC, maximum);
    platform::write_f32(number_of_people_change.unk_8c() as usize + 0x2B4, maximum);
    platform::write_f32(number_of_people_change.unk_80() as usize + 0x2EC, maximum);
    platform::write_f32(number_of_people_change.unk_90() as usize + 0x2B4, maximum);
}


// ---------------------------------------------------------------------------
// `dNumberOfPeopleChange_c` player-count screen (0x80634CF0..0x80635EA0)
// ---------------------------------------------------------------------------

/// Registers the eleven `dNumberOfPeopleChange_c` states and runs one-time
/// shared-word initialisation.
///
/// Each state builds a 0x30-byte descriptor at `0x808265C8 + 0x40 * n`. The
/// shared vtable is `0x807DE514`, the callback is [`destroy_number_of_people_state_80635580`], and the link
/// node is `descriptor - 0x10`; the parameter blocks are the consecutive
/// 0x24-byte records at `0x807DE130..0x807DE2B8`. Before the first state the
/// function copies two section-4 words into the BSS pair `0x807DDA74` /
/// `0x807DDA78`, guarded by the init byte `0x80826878`.
///
/// # Original
/// `FUN_80634CF0`, `0x80634CF0`, 2,188 bytes,
/// `work/ghidra/rel-d_basesNP/export/80634cf0_FUN_80634cf0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds eleven descriptors and eleven registry nodes, writes the two shared
/// words and the init byte, and calls `0x8015F7C0` once per state. The
/// `0x802DCD74` / `0x802DCDC0` calls in the C are compiler save/restore
/// fragments and have no Rust-visible effect.
///
/// # Safety
/// The REL data tables, the BSS descriptors and the registry list must be
/// writable, and `0x8015F7C0` must be callable. Run once during boot.
///
/// # Confidence
/// high - every state string, vtable, parameter block and link node is explicit
/// in the export; the state names are the eleven `StateID_*` strings.
pub unsafe fn register_number_of_people_states_80634cf0() {
    // observed: one-time copy of two section-4 words into the BSS pair.
    if platform::read_u8(crate::platform::rel(0x8082_6878)) == 0 {
        platform::write_u32(crate::platform::rel(0x807D_DA74), platform::read_u32(crate::platform::rel(0x807C_7C34)));
        platform::write_u32(crate::platform::rel(0x807D_DA78), platform::read_u32(crate::platform::rel(0x807C_7C38)));
        platform::write_u8(crate::platform::rel(0x8082_6878), 1);
    }

    // observed: StateID_InitialSetup.
    register_state_desc(
        crate::platform::rel(0x8082_65C8),
        crate::platform::rel(0x807D_E2BC),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E130),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_65B8),
    );
    // observed: StateID_OnStageAnimeEndWait.
    register_state_desc(
        crate::platform::rel(0x8082_6608),
        crate::platform::rel(0x807D_E2EC),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E154),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_65F8),
    );
    // observed: StateID_InfoOnStageAnimeEndWait.
    register_state_desc(
        crate::platform::rel(0x8082_6648),
        crate::platform::rel(0x807D_E324),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E178),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_6638),
    );
    // observed: StateID_NowEntrantRecruit.
    register_state_desc(
        crate::platform::rel(0x8082_6688),
        crate::platform::rel(0x807D_E360),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E19C),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_6678),
    );
    // observed: StateID_StoryModeCourseSelectExitWait.
    register_state_desc(
        crate::platform::rel(0x8082_66C8),
        crate::platform::rel(0x807D_E394),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E1C0),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_66B8),
    );
    // observed: StateID_InfoWindowExitWait.
    register_state_desc(
        crate::platform::rel(0x8082_6708),
        crate::platform::rel(0x807D_E3D4),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E1E4),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_66F8),
    );
    // observed: StateID_ButtonOnStageAnimeEndWait.
    register_state_desc(
        crate::platform::rel(0x8082_6748),
        crate::platform::rel(0x807D_E408),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E208),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_6738),
    );
    // observed: StateID_ButtonChangeAnimeEndWait.
    register_state_desc(
        crate::platform::rel(0x8082_6788),
        crate::platform::rel(0x807D_E444),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E22C),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_6778),
    );
    // observed: StateID_ButtonSelect.
    register_state_desc(
        crate::platform::rel(0x8082_67C8),
        crate::platform::rel(0x807D_E480),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E250),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_67B8),
    );
    // observed: StateID_ButtonDecision.
    register_state_desc(
        crate::platform::rel(0x8082_6808),
        crate::platform::rel(0x807D_E4B0),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E274),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_67F8),
    );
    // observed: StateID_ExitAnimeEndCheck.
    register_state_desc(
        crate::platform::rel(0x8082_6848),
        crate::platform::rel(0x807D_E4E0),
        crate::platform::rel(0x807D_E514),
        crate::platform::rel(0x807D_E298),
        crate::platform::rel(0x8063_5580),
        crate::platform::rel(0x8082_6838),
    );
}

/// Destroys one registered `dNumberOfPeopleChange_c` state descriptor.
///
/// Calls the shared state/interface destructor `0x8015F800` with a zero
/// argument, then releases the storage when the caller owns it.
///
/// # Original
/// `FUN_80635580`, `0x80635580`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80635580_FUN_80635580.c`.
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
/// `state` must be null or a live descriptor whose name object is valid.
///
/// # Confidence
/// high - the body is the standard registered-destructor shape used by every
/// state table in this module.
pub unsafe fn destroy_number_of_people_state_80635580(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80634c90` at `0x80634C90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80634c90_FUN_80634c90.c`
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
/// - Ghidra: `FUN_80634c90` at `0x80634C90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80634c90_FUN_80634c90.c`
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
pub unsafe fn call_interface_slot_18_80634c90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80634cc0` at `0x80634CC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80634cc0_FUN_80634cc0.c`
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
/// - Ghidra: `FUN_80634cc0` at `0x80634CC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80634cc0_FUN_80634cc0.c`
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
pub unsafe fn call_interface_slot_c_80634cc0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
