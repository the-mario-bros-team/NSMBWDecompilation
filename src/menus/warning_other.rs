//! `dWarningOther_c`: 18 functions.
//!
//! Moved from `src/game/actor.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::layouts::UiStateMgr;
    use crate::game::actor::*;
    use crate::game::layouts::{DWarningOther, LytPane};


// ===========================================================================
// 11. Classic-controller warning scene construction (0x80019990, 0x80019C10)
// ===========================================================================

/// Constructs the classic-controller warning scene object.
///
/// The constructor installs the base vtable `0x80300B30`, builds the pane
/// helper at `+0x04`, fills the state block at `+0x19C..+0x1B0`, constructs
/// the sub-object at `+0x1B4`, clears the loaded byte and the link word, and
/// replaces the state vtable with the "constructed" one `0x80300B40`.
///
/// # Original
/// - Ghidra: `FUN_80019990` at `0x80019990` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019990_FUN_80019990.c`
///
/// # Arguments
/// * `this` - object to construct.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs six vtables/pointers, calls `0x800C8950(this + 4)` and
/// `0x8015FC90(this + 0x1B4, this + 0x1A0, this + 0x1A4, 0x803523F8)`, and
/// writes bytes `+0x1E4` and words `+0x1E8`.
///
/// # Safety
/// `this` must be writable through `+0x1EC`.
///
/// # Confidence
/// high for the stores; medium for the class identity (no RTTI name).
pub unsafe fn warning_other_ct(this: usize) -> usize {
    let warning = DWarningOther::at(this);
    // observed 0x800199B0..0x800199B8.
    platform::write_u32(this, VT_80300B30);
    let _ = call1(FN_800C8950, warning.layout().addr);

    // observed 0x800199E4..0x80019A08: four vtable/pointer words, self and 0.
    platform::write_u32(warning.state_mgr_addr() as usize, VT_80300B70);
    UiStateMgr::at(this + DWarningOther::OFFSET_STATE_MGR).set_unk_4( VT_802FEAF8);
    UiStateMgr::at(this + DWarningOther::OFFSET_STATE_MGR).set_unk_8( VT_80300BA0);
    UiStateMgr::at(this + DWarningOther::OFFSET_STATE_MGR).set_unk_c( VT_80300BB8);
    UiStateMgr::at(this + DWarningOther::OFFSET_STATE_MGR).set_unk_10( this as u32);
    UiStateMgr::at(this + DWarningOther::OFFSET_STATE_MGR).set_unk_14( 0);

    // observed 0x80019A0C: four arguments, the last is the BSS event object.
    let _ = call4(
        FN_8015FC90,
        (this + DWarningOther::OFFSET_STATE_MGR + 0x18) as u32,
        (this + DWarningOther::OFFSET_STATE_MGR + 0x4) as u32,
        (this + DWarningOther::OFFSET_STATE_MGR + 0x8) as u32,
        EVENT_803523F8,
    );

    // observed 0x80019A10..0x80019A24.
    warning.set_unk_1e4(0);
    platform::write_u32(warning.state_mgr_addr() as usize, VT_80300B40);
    warning.set_unk_1e8(0);
    this
}

/// Builds the classic-controller warning scene: loads the archive and layout,
/// binds three pane sets, resolves the root and `T_player` panes, and marks
/// the scene loaded.
///
/// The body returns `1` when the loaded byte `+0x1E4` is already set, `0` when
/// the archive cannot be bound, and `1` after a successful build. On success
/// it also clears bit 0 of the root pane's visibility byte `+0xBB` and clears
/// `+0x1E5`/`+0x1E7`.
///
/// # Original
/// - Ghidra: `FUN_80019C10` at `0x80019C10` (348 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019c10_FUN_80019c10.c`
///
/// # Arguments
/// * `this` - classic-controller scene object; pane group at `+0x04`,
///   loaded byte at `+0x1E4`, root pane at `+0x1D8`.
///
/// # Returns
/// `1` when loaded/ready, `0` when the archive is missing.
///
/// # Side effects
/// Binds `extensionControllerClasic/extensionControllerClasic.arc` and
/// `extensionControllerClasic_05.brlyt`, calls the pane helpers
/// `0x800C8FB0`/`0x800C90F0`/`0x800C8F20`/`0x800C8DD0`/`0x800C93D0`/
/// `0x800C9560`/`0x800C9500`, two vtable slots (`+0x14`, `+0x10`), and writes
/// the pane and scene fields.
///
/// # Safety
/// `this` must be writable through `+0x1E7`; the archive path must exist.
///
/// # Confidence
/// high for the call sequence and string tables; medium for the meaning of
/// the `0x68`/`0x97` constants and the pane tables.
pub unsafe fn warning_other_create_layout(this: usize) -> u32 {
    let warning = DWarningOther::at(this);
    // observed 0x80019C30: `lbz +0x1E4; beq` → return 1 when already loaded.
    if warning.unk_1e4() != 0 {
        return 1;
    }

    // observed 0x80019C44..0x80019C50: (group, arc path, 0).
    let archive = call3(
        FN_800C8CB0,
        warning.layout().addr,
        ARC_CLASSIC_CONTROLLER,
        0,
    );
    if archive == 0 {
        return 0;
    }

    // observed 0x80019C64..0x80019C7C: pane vtable slot +0x14, brlyt + 0.
    let layout_vtable = warning.layout().sub_vtable() as usize;
    let bind_layout = platform::read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    let _ = call3(
        bind_layout,
        warning.layout().addr,
        BRLYT_CLASSIC_CONTROLLER,
        0,
    );

    // observed 0x80019C80..0x80019CA4: two pane tables and the data table.
    let _ = call3(FN_800C8FB0, warning.layout().addr, PANES_CLASSIC_3, 3);
    let _ = call4(
        FN_800C90F0,
        warning.layout().addr,
        PANES_CLASSIC_3B,
        DATA_802EE018,
        3,
    );

    // observed 0x80019CA8..0x80019CC0: root pane and T_player lookup.
    let root = call1(FN_80007220, warning.layout().addr);
    warning.set_unk_1d8(root);
    let player = call2(FN_800C8A90, warning.layout().addr, NAME_T_PLAYER);
    warning.set_unk_1dc(player);

    // observed 0x80019CC4..0x80019CEC.
    let _ = call5(
        FN_800C8F20,
        warning.layout().addr,
        TABLE_80427790,
        TABLE_8042B1D8,
        0x68,
        2,
    );
    let _ = call4(
        FN_800C8DD0,
        warning.layout().addr,
        TABLE_80427798,
        (this + 0x1E0) as u32,
        1,
    );

    // observed 0x80019CF0..0x80019D20.
    let _ = call3(FN_800C93D0, warning.layout().addr, 0, 0);
    let _ = call1(FN_800C9560, warning.layout().addr);
    let commit_vtable = warning.layout().sub_vtable() as usize;
    let commit = platform::read_u32(commit_vtable + crate::game::vslot::D2D_MULTI_COPY_TRANSLATED_MATRIX) as usize;
    let _ = call1(commit, warning.layout().addr);
    let _ = call1(FN_800C9500, warning.layout().addr);

    // observed 0x80019D24..0x80019D50.
    platform::write_u8(this + DWarningOther::OFFSET_LAYOUT + 0xC, 0x97);
    let root_pane = warning.unk_1d8() as usize;
    LytPane::at(root_pane as usize).set_flags_bb(LytPane::at(root_pane as usize).flags_bb() & 0xFE);
    warning.set_unk_1e5(0);
    warning.set_unk_1e7(0);
    warning.set_unk_1e4(1);
    1
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::ui::hud::*;
    use crate::game::layouts::{DWarningOther};
    use crate::game::layouts::{UirWarningOtherThis};


/// Releases the `+0x1B4` sub-object, destroys the layout at `+4` and optionally
/// frees the record.
///
/// The `this != -0x19C` test of the original is preserved as printed.
///
/// # Original
/// - Ghidra: `FUN_80019b90` at `0x80019B90` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019b90_FUN_80019b90.c`
///
/// # Arguments
/// - `this`: nunchuk-warning scene.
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
pub unsafe fn warning_other_dt(this: usize, flag: i32) -> usize {
    if this != 0 {
        if this != 0xFFFF_FE64 && this + DWarningOther::OFFSET_STATE_MGR + 0x18 != 0 {
            platform::call2(FN_8015F9F0, p32(this + DWarningOther::OFFSET_STATE_MGR + 0x18), 0);
        }
        platform::call2(FN_800C89A0, p32(this + 4), 0xFFFF_FFFF);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Starts the nunchuk-warning animation and notifies the member object.
///
/// The frame value comes from `0x800CDC60`; the animation handle is at
/// `+0x1DC`, the frame limit pointer at `+0x1E8`, and the member object at
/// `+0x19C`.
///
/// # Original
/// - Ghidra: `FUN_80019e30` at `0x80019E30` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019e30_FUN_80019e30.c`
///
/// # Arguments
/// - `this`: nunchuk-warning scene.
///
/// # Side effects
/// Starts one layout animation and calls virtual slot `+0x18` of the member at
/// `+0x19C` with the notification object `0x80352438`.
///
/// # Safety
/// `+0x1DC`, `+0x1E8` and the member at `+0x19C` must be live objects.
///
/// # Confidence
/// high - the call order and all operands are literal.
pub unsafe fn warning_other_execute_state_start_wait(this: usize) {
    let warning = DWarningOther::at(this);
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
    platform::call2(notify, p32(this + DWarningOther::OFFSET_STATE_MGR), p32(DAT_80352438));
}

/// Notifies the member object once the nunchuk animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80019ef0` at `0x80019EF0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019ef0_FUN_80019ef0.c`
///
/// # Arguments
/// - `this`: nunchuk-warning scene.
///
/// # Side effects
/// Queries the layout animation; when it reports finished, calls virtual slot
/// `+0x18` of the member at `+0x19C` with `0x80352478`.
///
/// # Safety
/// `+4` must be a live layout and `+0x19C` a live member object.
///
/// # Confidence
/// high - the query, guard and virtual call are literal.
pub unsafe fn warning_other_execute_state_open_anime_end_wait(this: usize) {
    let finished = platform::call2(FN_800C9610, p32(this + 4), 0xFFFF_FFFF);
    if finished == 0 {
        let notify = vtable_method(this, 0x19C, 0x18);
        platform::call2(notify, p32(this + DWarningOther::OFFSET_STATE_MGR), p32(DAT_80352478));
    }
}

// ===========================================================================
// Wave 26: nunchuk release, close and start bodies
// ===========================================================================
//
// These seven entries complete the small end of the nunchuk warning scene.
// The two identical bodies at 0x80019A40/0x80019A80 are the deleting
// destructors used by the two record sub-objects; the remaining four are the
// close transition, sorted-list insert, layout teardown and start marker.

/// Deletes a nunchuk record when the delete flag is positive.
///
/// The body first checks the record pointer, then the flag. The free call is
/// printed without an operand by Ghidra; the operand is supplied from `this`
/// because the callee `0x802B9280` is declared as `FUN_802b9280(param_1)` and
/// every neighbouring destructor passes the record pointer.
///
/// # Original
/// - Ghidra: `FUN_80019a40` at `0x80019A40` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019a40_FUN_80019a40.c`
///
/// # Arguments
/// - `this`: record pointer; may be null.
/// - `flag`: when greater than zero, `0x802B9280(this)` frees the record.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May release the record through `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a record allocated by the nunchuk constructor.
///
/// # Confidence
/// high - both guards and the call target are literal; the free operand is
/// inferred from the callee's declared parameter and the twin bodies.
pub unsafe fn s_f_state_dt_80019a40(this: usize, flag: i32) -> usize {
    if this != 0 {
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Twin of [`s_f_state_dt_80019a40`] for the second nunchuk record sub-object.
///
/// The Ghidra body is byte-for-byte identical to `0x80019A40`. It is kept as
/// its own entry because the two addresses have separate vtables and separate
/// call sites.
///
/// # Original
/// - Ghidra: `FUN_80019a80` at `0x80019A80` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019a80_FUN_80019a80.c`
///
/// # Arguments
/// - `this`: record pointer; may be null.
/// - `flag`: when greater than zero, `0x802B9280(this)` frees the record.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May release the record through `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a record allocated by the nunchuk constructor.
///
/// # Confidence
/// high - the body is identical to [`s_f_state_dt_80019a40`].
pub unsafe fn s_f_state_fct_dt_80019a80(this: usize, flag: i32) -> usize {
    if this != 0 {
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Closes the nunchuk scene's open transition and its layout.
///
/// The open byte at `+0x1E5` gates every call. The first virtual call is
/// printed with no operands; its target is slot `+0x10` of the object at
/// `+0x19C`. The layout at `+4` is then torn down through `0x800C9560`, and
/// slot `+0x10` of the object at `+0x0C` is called with `this + 4`.
///
/// # Original
/// - Ghidra: `FUN_80019d70` at `0x80019D70` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019d70_FUN_80019d70.c`
///
/// # Arguments
/// - `this`: nunchuk-warning scene.
///
/// # Side effects
/// Calls two virtual methods and releases the layout at `+4`.
///
/// # Safety
/// `+0x19C` and `+0x0C` must hold live objects with readable vtables; `+4`
/// must be a live layout.
///
/// # Confidence
/// medium - the call order, offsets and second operand are literal; the first
/// virtual call has no operand in the export, so it is translated as a
/// zero-argument call exactly as printed.
pub unsafe fn warning_other_execute(this: usize) {
    let warning = DWarningOther::at(this);
    if warning.unk_1e5() != 0 {
        let first = vtable_method(this, 0x19C, 0x10);
        // observed: `lwzu r12,0x19c(r3)`: r3 = this + 0x19C at the `bctrl`.
        platform::call1(first, p32(this + DWarningOther::OFFSET_STATE_MGR));
        platform::call1(FN_800C9560, p32(this + 4));
        let second = vtable_method(this, 0xC, 0x10);
        platform::call1(second, p32(this + 4));
    }
}

/// Inserts `this + 4` into the sorted list while the scene is open.
///
/// # Original
/// - Ghidra: `FUN_80019de0` at `0x80019DE0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019de0_FUN_80019de0.c`
///
/// # Arguments
/// - `this`: nunchuk-warning scene.
///
/// # Side effects
/// Calls the list insert `0x80163850` with `this + 4` when `+0x1E5` is set.
///
/// # Safety
/// `+0x1E5` must be readable and `this + 4` a valid list node.
///
/// # Confidence
/// high - the guard and both offsets are literal.
pub unsafe fn warning_other_draw(this: usize) {
    let warning = DWarningOther::at(this);
    if warning.unk_1e5() == 0 {
        return;
    }
    platform::call1(THUNK_80163850, p32(this + 4));
}

/// Tears down the layout at `+4` unconditionally.
///
/// # Original
/// - Ghidra: `FUN_80019e00` at `0x80019E00` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019e00_FUN_80019e00.c`
///
/// # Arguments
/// - `this`: nunchuk-warning scene.
///
/// # Side effects
/// Releases the layout children and animation lists through `0x800C9930`.
///
/// # Safety
/// `this + 4` must be a live layout.
///
/// # Confidence
/// high - one call with one literal operand.
pub unsafe fn warning_other_do_delete(this: usize) -> u32 {
    platform::call1(FN_800C9930, p32(this + 4))
}

/// Marks the nunchuk scene started, hides its layout and plays sound `0x82`.
///
/// The start byte at `+0x1E6` is set first, then the layout at `+4` is put in
/// mode `2` with value `0`, and finally the sound is requested through the
/// global audio handle at `r13 - 0x51F8`.
///
/// # Original
/// - Ghidra: `FUN_80019fc0` at `0x80019FC0` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019fc0_FUN_80019fc0.c`
///
/// # Arguments
/// - `this`: nunchuk-warning scene.
///
/// # Side effects
/// Writes `+0x1E6`, changes the layout animation mode and plays one sound.
///
/// # Safety
/// `this + 4` must be a live layout and the SDA audio handle must be valid.
///
/// # Confidence
/// high - every store, the sound id and the flag are literal.
pub unsafe fn warning_other_initialize_state_exit_anime_end_wait(this: usize) {
    let warning = DWarningOther::at(this);
    warning.set_unk_1e6(1);
    platform::call3(FN_800C92F0, p32(this + 4), 2, 0);
    platform::call3(
        FN_80195380,
        platform::read_u32(SDA_BASE - 0x51F8),
        0x82,
        1,
    );
}

/// Notifies the nunchuk scene's member object while its close animation runs.
///
/// The layout at `+4` is queried with `0x800C9610(layout, -1)`. When the query
/// returns `0`, slot `+0x18` of the member at `+0x19C` is called with
/// `(this + 0x19C, &0x803523F8)`. Unlike the error-window close
/// ([`warning_error_info_execute_state_exit_anime_end_wait`]), this body clears no flag and touches no pane: it only
/// forwards the state object.
///
/// # Original
/// - Ghidra: `FUN_8001a010` at `0x8001A010` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a010_FUN_8001a010.c`
/// - inferred: the caller at `0x8010DFE0` invokes the scene's close path and
///   then tests `+0x25A`; this body runs during that close transition.
///
/// # Arguments
/// - `this`: nunchuk-warning scene object (layout at `+4`).
///
/// # Side effects
/// One layout animation query and one virtual call with the BSS state object.
///
/// # Safety
/// `this + 4` must be a live layout and `this + 0x19C` a live member object
/// with a readable vtable.
///
/// # Confidence
/// medium - the query, guard and both operands are literal; the member/state
/// roles are inferred from the neighbouring close bodies.
pub unsafe fn warning_other_execute_state_exit_anime_end_wait(this: usize) {
    let finished = platform::call2(FN_800C9610, p32(this + 4), 0xFFFF_FFFF);
    if finished == 0 {
        let notify = vtable_method(this, 0x19C, 0x18);
        platform::call2(notify, p32(this + DWarningOther::OFFSET_STATE_MGR), p32(DAT_803523F8));
    }
}

/// Opens the nunchuk scene with a caller-supplied value and sets both markers.
///
/// Stores the value at `+0x1E8`, then sets the open byte `+0x1E5` and the
/// start byte `+0x1E6` to `1`. The caller at `0x8010DA20` passes the low word
/// of its own argument, which is the controller/player index; the role is
/// inferred, not proven.
///
/// # Original
/// - Ghidra: `FUN_8001a080` at `0x8001A080` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a080_FUN_8001a080.c`
/// - observed: called as `0x8001A080(scene + 0x74, value)` from `0x8010DA20`.
///
/// # Arguments
/// - `this`: nunchuk scene base (its fields start at `+0x1E5`).
/// - `value`: word written to `+0x1E8`.
///
/// # Side effects
/// Writes `+0x1E8`, `+0x1E5` and `+0x1E6`.
///
/// # Safety
/// `this + 0x1E8` must be writable.
///
/// # Confidence
/// high - three literal stores.
pub unsafe fn warning_other_set_player_no(this: usize, value: u32) {
    let warning = DWarningOther::at(this);
    warning.set_unk_1e8(value);
    warning.set_unk_1e5(1);
    warning.set_unk_1e6(1);
}

/// Sets the nunchuk scene's two start markers.
///
/// Writes byte `1` at `+0x1E6` and at `+0x1E7`. The caller `0x8010DFE0` uses
/// it to re-arm the scene after the close path has run.
///
/// # Original
/// - Ghidra: `FUN_8001a0a0` at `0x8001A0A0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a0a0_FUN_8001a0a0.c`
///
/// # Arguments
/// - `this`: nunchuk scene base.
///
/// # Side effects
/// Writes `+0x1E6` and `+0x1E7`.
///
/// # Safety
/// `this + 0x1E7` must be writable.
///
/// # Confidence
/// high - two literal byte stores.
pub unsafe fn warning_other_window_close_setup(this: usize) {
    let warning = DWarningOther::at(this);
    warning.set_unk_1e6(1);
    warning.set_unk_1e7(1);
}

/// Attaches an object to the scene when the object accepts the binding.
///
/// Calls virtual slot `+0xC` of `object` with `object` as its only operand.
/// When that returns `0`, stores `object` at `this + 0xC` and returns
/// `this + 4`; otherwise returns `0`.
///
/// # Original
/// - Ghidra: `FUN_8001a0b0` at `0x8001A0B0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a0b0_FUN_8001a0b0.c`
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
pub unsafe fn s_f_state_fct_build_8001a0b0(this: usize, object: usize) -> usize {
    let this_fields = UirWarningOtherThis::at(this);
    let accept = vtable_method(object, 0, 0xC);
    if platform::call1(accept, p32(object)) == 0 {
        this_fields.set_unk_c(p32(object));
        this + 4
    } else {
        0
    }
}

/// Forwards two operands to the unresolved `0x802DCBFC` stub.
///
/// This is the first of the two factory trampolines that sit immediately
/// before the `dWarningOther_c` state table (`0x8001A280`). The export prints
/// the call as `0x802DCBFC(b, b, a)`; the stub still has an unrecovered jump
/// table and is kept by address.
///
/// # Original
/// - Ghidra: `FUN_8001a220` at `0x8001A220` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a220_FUN_8001a220.c`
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
/// medium - the twin bodies `0x800182D0`/`0x80018300` use the same order.
pub unsafe fn s_f_state_id_execute_state_8001a220(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Second factory trampoline before the `dWarningOther_c` state table.
///
/// Byte-identical to [`s_f_state_id_execute_state_8001a220`] and to the wave-28 error/nunchuk twins.
///
/// # Original
/// - Ghidra: `FUN_8001a250` at `0x8001A250` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a250_FUN_8001a250.c`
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
pub unsafe fn s_f_state_id_initialize_state_8001a250(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0xc);
}

/// Releases one `dWarningOther_c` state record.
///
/// The record is destroyed through `0x8015F800(this, 0)` and, when `flag` is
/// positive, freed through `0x802B9280(this)`. The two conditions are joined by
/// a comma expression in the original, so the destructor runs even when the
/// free test is false.
///
/// # Original
/// - Ghidra: `FUN_8001a5c0` at `0x8001A5C0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001a5c0_FUN_8001a5c0.c`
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
/// A non-null `this` must be a live record created by [`sinit_d_warning_other_cpp`].
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn s_f_state_id_dt_8001a5c0(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}
}

