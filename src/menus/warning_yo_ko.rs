//! `dWarningYoKo_c`: 17 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::ui::hud::*;
use crate::game::layouts::{DWarningYoKo};
use crate::game::layouts::LytPane;
use crate::game::layouts::{UirWarningYoKoThis};


/// Constructs the `extensionControllerYokomochi` warning scene.
///
/// Installs scene vtable `0x80300F1C`, constructs the embedded layout at `+4`,
/// installs four member vtables and the embedded base sub-object at `+0x1B4`,
/// clears the build flag at `+0x1E4`, then installs the final member vtable.
///
/// # Original
/// - Ghidra: `FUN_8001a6b0` at `0x8001A6B0` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a6b0_FUN_8001a6b0.c`
///
/// # Arguments
/// - `this`: storage for the scene; must be writable through `+0x1E8`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the five vtables, constructs the layout and base sub-object, and
/// clears `+0x1E4`/`+0x1E8`.
///
/// # Safety
/// `this` must be target memory large enough for the scene (at least `0x1E9`
/// bytes) and `this + 4` must be writable.
///
/// # Confidence
/// medium - every store and call is observed; the vtable identities are
/// unknown and named by address.
pub unsafe fn warning_yo_ko_ct(this: usize) -> usize {
    let warning = DWarningYoKo::at(this);
    platform::write_u32(this, VT_YOKO_SCENE);
    platform::call1(FN_800C8950, p32(this + 4));

    platform::write_u32(warning.state_mgr_addr() as usize, VT_YOKO_MEMBER_19C_FIRST);
    UiStateMgr::at(this + DWarningYoKo::OFFSET_STATE_MGR).set_unk_4( VT_SHARED_MEMBER_1A4);
    UiStateMgr::at(this + DWarningYoKo::OFFSET_STATE_MGR).set_unk_8( VT_YOKO_MEMBER_A4);
    UiStateMgr::at(this + DWarningYoKo::OFFSET_STATE_MGR).set_unk_c( VT_YOKO_MEMBER_A8);
    UiStateMgr::at(this + DWarningYoKo::OFFSET_STATE_MGR).set_unk_10( p32(this));
    UiStateMgr::at(this + DWarningYoKo::OFFSET_STATE_MGR).set_unk_14( 0);

    call4(
        FN_8015FC90,
        p32(this + DWarningYoKo::OFFSET_STATE_MGR + 0x18),
        p32(this + DWarningYoKo::OFFSET_STATE_MGR + 0x4),
        p32(this + DWarningYoKo::OFFSET_STATE_MGR + 0x8),
        p32(STATE_YOKO_START),
    );

    warning.set_unk_1e4(0);
    platform::write_u32(warning.state_mgr_addr() as usize, VT_YOKO_MEMBER_19C);
    warning.set_unk_1e8(0);

    this
}

/// Conditional delete of a Yokomochi warning record.
///
/// Frees the record only when `this` is non-null and `flag` is positive.
///
/// # Original
/// - Ghidra: `FUN_8001a760` at `0x8001A760` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a760_FUN_8001a760.c`
///
/// # Arguments
/// - `this`: record pointer; may be null.
/// - `flag`: when greater than zero, `0x802B9280(this)` frees the record.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May free `this`.
///
/// # Safety
/// A non-null `this` must have been allocated by the scene factory.
///
/// # Confidence
/// high - both guards and the free call are literal.
pub unsafe fn s_f_state_dt_8001a760(this: usize, flag: i32) -> usize {
    if this != 0 && flag > 0 {
        platform::call1(FN_802B9280, p32(this));
    }
    this
}

/// Byte-identical twin of [`s_f_state_dt_8001a760`].
///
/// # Original
/// - Ghidra: `FUN_8001a7a0` at `0x8001A7A0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a7a0_FUN_8001a7a0.c`
///
/// # Arguments
/// - `this`: record pointer; may be null.
/// - `flag`: when greater than zero, the record is freed.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May free `this`.
///
/// # Safety
/// A non-null `this` must have been allocated by the scene factory.
///
/// # Confidence
/// high - byte-identical twin of [`s_f_state_dt_8001a760`].
pub unsafe fn s_f_state_fct_dt_8001a7a0(this: usize, flag: i32) -> usize {
    if this != 0 && flag > 0 {
        platform::call1(FN_802B9280, p32(this));
    }
    this
}

/// Releases the `+0x1B4` sub-object, destroys the layout at `+4` and optionally
/// frees the record.
///
/// The `this != -0x19C` test of the original is preserved as printed; it can
/// never be false for a normal scene pointer.
///
/// # Original
/// - Ghidra: `FUN_8001a8b0` at `0x8001A8B0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a8b0_FUN_8001a8b0.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene.
/// - `flag`: when greater than zero, `0x802B9280(this)` frees the record.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases `+0x1B4`, calls `0x800C89A0(this + 4, -1)`, then may free `this`.
///
/// # Safety
/// A non-null `this` must be a live scene; `+4` must be a live layout.
///
/// # Confidence
/// high - both guards and all three calls are literal.
pub unsafe fn warning_yo_ko_dt(this: usize, flag: i32) -> usize {
    if this != 0 {
        if this != 0xFFFF_FE64 && this + DWarningYoKo::OFFSET_STATE_MGR + 0x18 != 0 {
            platform::call2(FN_8015F9F0, p32(this + DWarningYoKo::OFFSET_STATE_MGR + 0x18), 0);
        }
        platform::call2(FN_800C89A0, p32(this + 4), 0xFFFF_FFFF);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Builds the `extensionControllerYokomochi` warning layout on first use.
///
/// Loads the Yokomochi archive, opens the `_05_` layout, binds three
/// animations and three window panes, resolves the animation object at
/// `+0x1D8` and the `"T_player"` pane at `+0x1DC`, binds two text panes and one
/// extra pane, then advances/hides the layout and marks the scene built.
///
/// # Original
/// - Ghidra: `FUN_8001a930` at `0x8001A930` (348 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a930_FUN_8001a930.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene.
///
/// # Returns
/// `1` when built (or already built), `0` when the archive load fails.
///
/// # Side effects
/// Loads an archive and layout, resolves panes and animations, writes
/// `+0x1D8..+0x1E7`, and sets `+0x10 = 0x97`.
///
/// # Safety
/// `this + 4` must be a live layout and the pane/name tables must be valid.
///
/// # Confidence
/// medium - the flow and every call argument are observed; the string
/// constants are truncated in the export and used by address.
pub unsafe fn warning_yo_ko_create_layout(this: usize) -> u32 {
    let warning = DWarningYoKo::at(this);
    if warning.unk_1e4() != 0 {
        return 1;
    }

    let loaded = platform::call3(
        FN_800C8CB0,
        p32(this + 4),
        p32(S_YOKO_ARCHIVE),
        0,
    );
    if loaded == 0 {
        return 0;
    }

    let load = vtable_method(this, 0x0C, 0x14);
    platform::call3(load, p32(this + 4), p32(S_YOKO_LAYOUT), 0);
    platform::call3(FN_800C8FB0, p32(this + 4), p32(TABLE_YOKO_ANIMS), 3);
    platform::call4(
        FN_800C90F0,
        p32(this + 4),
        p32(TABLE_YOKO_PANES),
        p32(DATA_YOKO_WINDOW),
        3,
    );

    let animation = platform::call1(FN_80007220, p32(this + 4));
    warning.set_unk_1d8(animation);

    let player = platform::call2(THUNK_80007320, p32(this + 4), p32(S_YOKO_T_PLAYER));
    warning.set_unk_1dc(player);

    call5(
        FN_800C8F20,
        p32(this + 4),
        p32(TABLE_YOKO_TEXT_NAMES),
        p32(TABLE_YOKO_TEXT_FRAMES),
        0x68,
        2,
    );
    call4(
        FN_800C8DD0,
        p32(this + 4),
        p32(TABLE_YOKO_TEXT_PANE),
        p32(this + 0x1E0),
        1,
    );

    platform::call3(FN_800C93D0, p32(this + 4), 0, 0);
    platform::call1(FN_800C9560, p32(this + 4));

    let detach = vtable_method(this, 0x0C, 0x10);
    platform::call1(detach, p32(this + 4));
    platform::call1(FN_800C9500, p32(this + 4));

    platform::write_u8(this + DWarningYoKo::OFFSET_LAYOUT + 0xC, 0x97);
    let pane = warning.unk_1d8() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    warning.set_unk_1e5(0);
    warning.set_unk_1e7(0);
    warning.set_unk_1e4(1);

    1
}

/// Detaches the Yokomochi scene from the pane manager when it is open.
///
/// The export prints the first virtual call without an operand; the register
/// still holds `this` at the call, matching the translated nunchuk twin
/// `0x80019080` in `crate::game::actor`.
///
/// # Original
/// - Ghidra: `FUN_8001aa90` at `0x8001AA90` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001aa90_FUN_8001aa90.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene.
///
/// # Side effects
/// Calls member slot `+0x10`, `0x800C9560(layout)` and pane slot `+0x10`.
///
/// # Safety
/// `+0x19C`, `+4` and `+0xC` must hold live objects.
///
/// # Confidence
/// medium - the dropped first operand is reconstructed from `r3` and the twin
/// body; the other calls are literal.
pub unsafe fn warning_yo_ko_execute(this: usize) {
    let warning = DWarningYoKo::at(this);
    if warning.unk_1e5() != 0 {
        let scene_vtable = platform::read_u32(warning.state_mgr_addr() as usize) as usize;
        let detach_scene = platform::read_u32(scene_vtable + crate::game::vslot::S_STATE_MGR_PUMP_STATE_MANAGER_WHILE_IDLE) as usize;
        // observed: `lwzu r12,0x19c(r3)`: r3 = this + 0x19C at the `bctrl`.
        platform::call1(detach_scene, p32(this + DWarningYoKo::OFFSET_STATE_MGR));

        platform::call1(FN_800C9560, p32(this + 4));

        let pane_vtable = warning.layout().sub_vtable() as usize;
        let detach_pane = platform::read_u32(pane_vtable + crate::game::vslot::D2D_MULTI_COPY_TRANSLATED_MATRIX) as usize;
        platform::call1(detach_pane, p32(this + 4));
    }
}

/// Inserts the open Yokomochi scene into the sorted pane list.
///
/// The export calls the thunk `0x80006EA0`, which forwards to the sorted-list
/// insert `0x80163850`, with `this + 4` as its only operand.
///
/// # Original
/// - Ghidra: `FUN_8001ab00` at `0x8001AB00` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ab00_FUN_8001ab00.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene.
///
/// # Side effects
/// Inserts the layout at `+4` into the global sorted pane list when `+0x1E5`
/// is set.
///
/// # Safety
/// `+4` must be a live layout and `+0x1E5` readable.
///
/// # Confidence
/// high - the guard, thunk and operand are literal.
pub unsafe fn warning_yo_ko_draw(this: usize) {
    let warning = DWarningYoKo::at(this);
    if warning.unk_1e5() == 0 {
        return;
    }
    platform::call1(THUNK_80163850, p32(this + 4));
}

/// Starts the Yokomochi open animation and notifies the member object.
///
/// The frame value comes from `0x800CDC60`; the animation handle is at
/// `+0x1DC`, the frame-limit pointer at `+0x1E8` and the member object at
/// `+0x19C`.
///
/// # Original
/// - Ghidra: `FUN_8001ab50` at `0x8001AB50` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ab50_FUN_8001ab50.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene.
///
/// # Side effects
/// Starts one layout animation and calls virtual slot `+0x18` of the member at
/// `+0x19C` with the notification object `0x80352538`.
///
/// # Safety
/// `+0x1DC`, `+0x1E8` and the member at `+0x19C` must be live objects.
///
/// # Confidence
/// high - the call order and all operands are literal.
pub unsafe fn warning_yo_ko_execute_state_start_wait(this: usize) {
    let warning = DWarningYoKo::at(this);
    let frame = call0_r(FN_800CDC60);
    call5(
        FN_800C9A60,
        warning.unk_1dc(),
        frame,
        0x68,
        (warning.unk_1e8() as i32) as u32 + 4,
        0,
    );
    let notify = vtable_method(this, 0x19C, 0x18);
    // observed 0x8001AB98: the open notification passes the open state
    // descriptor itself (`&DAT_80352538`), not the `-0x10` event object.
    platform::call2(notify, p32(this + DWarningYoKo::OFFSET_STATE_MGR), p32(STATE_YOKO_OPEN));
}

/// Notifies the member object when the Yokomochi open animation ends.
///
/// # Original
/// - Ghidra: `FUN_8001ac10` at `0x8001AC10` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ac10_FUN_8001ac10.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene.
///
/// # Side effects
/// Queries `0x800C9610(layout, -1)` and, when it reports finished, calls
/// virtual slot `+0x18` of the member at `+0x19C` with `0x80352578`.
///
/// # Safety
/// `+4` must be a live layout and `+0x19C` a live member object.
///
/// # Confidence
/// high - the query, guard and call are literal.
pub unsafe fn warning_yo_ko_execute_state_open_anime_end_wait(this: usize) {
    let finished = platform::call2(FN_800C9610, p32(this + 4), 0xFFFF_FFFF);
    if finished == 0 {
        let notify = vtable_method(this, 0x19C, 0x18);
        platform::call2(notify, p32(this + DWarningYoKo::OFFSET_STATE_MGR), p32(EVENT_YOKO_OPEN_DONE));
    }
}

/// Notifies the member object when the Yokomochi exit animation ends.
///
/// # Original
/// - Ghidra: `FUN_8001ad00` at `0x8001AD00` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ad00_FUN_8001ad00.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene.
///
/// # Side effects
/// Queries `0x800C9610(layout, -1)` and, when it reports finished, calls
/// virtual slot `+0x18` of the member at `+0x19C` with `0x803524F8`.
///
/// # Safety
/// `+4` must be a live layout and `+0x19C` a live member object.
///
/// # Confidence
/// high - the query, guard and call are literal.
pub unsafe fn warning_yo_ko_execute_state_exit_anime_end_wait(this: usize) {
    let finished = platform::call2(FN_800C9610, p32(this + 4), 0xFFFF_FFFF);
    if finished == 0 {
        let notify = vtable_method(this, 0x19C, 0x18);
        platform::call2(notify, p32(this + DWarningYoKo::OFFSET_STATE_MGR), p32(EVENT_YOKO_EXIT_DONE));
    }
}

/// Stores the Yokomochi frame limit and sets the open/start markers.
///
/// # Original
/// - Ghidra: `FUN_8001ad70` at `0x8001AD70` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ad70_FUN_8001ad70.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene.
/// - `value`: frame-limit pointer stored at `+0x1E8`.
///
/// # Side effects
/// Writes `+0x1E8`, `+0x1E5 = 1` and `+0x1E6 = 1`.
///
/// # Safety
/// `this + 0x1E8` must be writable.
///
/// # Confidence
/// high - one word store and two literal byte stores.
pub unsafe fn warning_yo_ko_set_player_no(this: usize, value: u32) {
    let warning = DWarningYoKo::at(this);
    warning.set_unk_1e8(value);
    warning.set_unk_1e5(1);
    warning.set_unk_1e6(1);
}

/// Sets the Yokomochi start markers.
///
/// # Original
/// - Ghidra: `FUN_8001ad90` at `0x8001AD90` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ad90_FUN_8001ad90.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene.
///
/// # Side effects
/// Writes `+0x1E6 = 1` and `+0x1E7 = 1`.
///
/// # Safety
/// `this + 0x1E7` must be writable.
///
/// # Confidence
/// high - two literal byte stores.
pub unsafe fn warning_yo_ko_window_close_setup(this: usize) {
    let warning = DWarningYoKo::at(this);
    warning.set_unk_1e6(1);
    warning.set_unk_1e7(1);
}

/// Attaches an object to the Yokomochi scene when it accepts the binding.
///
/// Calls virtual slot `+0xC` of `object` with `object` as its operand. When
/// that returns `0`, stores `object` at `this + 0xC` and returns `this + 4`;
/// otherwise returns `0`.
///
/// # Original
/// - Ghidra: `FUN_8001ada0` at `0x8001ADA0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ada0_FUN_8001ada0.c`
///
/// # Arguments
/// - `this`: scene/member storage.
/// - `object`: candidate object with a vtable at `+0`.
///
/// # Returns
/// `this + 4` on success, `0` when the object refuses the binding.
///
/// # Side effects
/// On success, writes the object pointer at `this + 0xC`.
///
/// # Safety
/// `object` must have a readable vtable and `this + 0xC` must be writable.
///
/// # Confidence
/// medium - the virtual slot and store are literal; the "binding accepted"
/// role of the `0` result is inferred from the two return paths.
pub unsafe fn s_f_state_fct_build_8001ada0(this: usize, object: usize) -> usize {
    let this_fields = UirWarningYoKoThis::at(this);
    let accept = vtable_method(object, 0, 0xC);
    if platform::call1(accept, p32(object)) == 0 {
        this_fields.set_unk_c(p32(object));
        this + 4
    } else {
        0
    }
}

/// First factory trampoline before the `dWarningYoKo_c` state table.
///
/// Forwards `(b, b, a)` to the unresolved `0x802DCBFC` stub, exactly like the
/// `dWarningOther_c` twins [`s_f_state_id_execute_state_8001a220`]/[`s_f_state_id_initialize_state_8001a250`].
///
/// # Original
/// - Ghidra: `FUN_8001af10` at `0x8001AF10` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001af10_FUN_8001af10.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Calls the interface method selected by `a`'s embedded descriptor.
///
/// # Safety
/// The stub's requirements are unknown; the two operands are forwarded
/// unchanged.
///
/// # Confidence
/// medium - byte-identical twin of [`s_f_state_id_execute_state_8001a220`].
pub unsafe fn s_f_state_id_execute_state_8001af10(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Second factory trampoline before the `dWarningYoKo_c` state table.
///
/// # Original
/// - Ghidra: `FUN_8001af40` at `0x8001AF40` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001af40_FUN_8001af40.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Calls the interface method selected by `a`'s embedded descriptor.
///
/// # Safety
/// The stub's requirements are unknown; the two operands are forwarded
/// unchanged.
///
/// # Confidence
/// medium - byte-identical twin of [`s_f_state_id_execute_state_8001af10`].
pub unsafe fn s_f_state_id_initialize_state_8001af40(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0xc);
}

/// Releases one `dWarningYoKo_c` state record.
///
/// The record is destroyed through `0x8015F800(this, 0)` and, when `flag` is
/// positive, freed through `0x802B9280(this)`.
///
/// # Original
/// - Ghidra: `FUN_8001b2b0` at `0x8001B2B0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001b2b0_FUN_8001b2b0.c`
///
/// # Arguments
/// - `this`: record pointer; may be null.
/// - `flag`: when greater than zero, `0x802B9280(this)` frees the record.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys the record, then may free it.
///
/// # Safety
/// A non-null `this` must be a live record created by [`sinit_d_warning_yo_ko_cpp`].
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn s_f_state_id_dt_8001b2b0(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Tears down the Yokomochi warning layout at `+4`.
///
/// This is the missing sibling of [`small_score_do_delete`] and [`warning_battery_do_delete`]: the same
/// single `0x800C9930` layout teardown, applied to the Yokomochi scene's layout
/// pointer instead of `+8`.
///
/// # Original
/// - Ghidra: `FUN_8001ab20` at `0x8001AB20` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ab20_FUN_8001ab20.c`
///
/// # Arguments
/// - `this`: Yokomochi warning scene whose layout pointer is at `+4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the NW4R layout subtree through `0x800C9930`.
///
/// # Safety
/// `+4` must hold a live layout object.
///
/// # Confidence
/// high - the single call and its argument are literal.
pub unsafe fn warning_yo_ko_do_delete(this: usize) -> u32 {
    platform::call1(FN_800C9930, p32(this + 4))
}
