//! `dWarningNunchuk_c`: 17 functions.
//!
//! Moved from `src/game/actor.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::actor::*;
    use crate::game::layouts::{DWarningNunchuk};
    use crate::game::layouts::{UirWarningNunchukThis};


// ===========================================================================
// 6. Scene-node list registration (0x800190F0..0x80019380)
// ===========================================================================

/// Inserts a scene node into the global sorted list when its enable byte is
/// set.
///
/// The enable byte is `+0x1E5`; the list link sits at `+0x04`. The callee
/// `0x80163850` inserts by the sort key at `link + 0x0C`.
///
/// # Original
/// - Ghidra: `FUN_800190F0` at `0x800190F0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800190f0_FUN_800190f0.c`
///
/// # Arguments
/// * `this` - scene node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80163850(this + 4)` when `+0x1E5` is non-zero.
///
/// # Safety
/// `this + 4` must be a valid list link when the byte is set.
///
/// # Confidence
/// high for the guard and call; medium for the exact enable/disable meaning
/// of `+0x1E5`.
pub unsafe fn warning_nunchuk_draw(this: usize) {
    let warning = DWarningNunchuk::at(this);
    // observed 0x800190F0..0x80019100: `lbz +0x1E5; beqlr`.
    if warning.unk_1e5() == 0 {
        return;
    }
    // observed: `addi r3, r3, 4; b 0x80006EA0` (thunk to 0x80163850).
    let _ = call1(FN_80163850, warning.layout().addr);
}

/// Marks a scene node as registered and stores its list link value.
///
/// # Original
/// - Ghidra: `FUN_80019360` at `0x80019360` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019360_FUN_80019360.c`
///
/// # Arguments
/// * `this` - scene node.
/// * `link` - word stored at `+0x1E8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `u32 +0x1E8 = link`, byte `+0x1E5 = 1`, byte `+0x1E6 = 1`.
///
/// # Safety
/// `this` must be writable through `+0x1EB`.
///
/// # Confidence
/// high.
pub unsafe fn warning_nunchuk_set_player_no(this: usize, link: u32) {
    let warning = DWarningNunchuk::at(this);
    warning.set_unk_1e8(link);
    warning.set_unk_1e5(1);
    warning.set_unk_1e6(1);
}

/// Sets the two pending-update bytes of a scene node.
///
/// # Original
/// - Ghidra: `FUN_80019380` at `0x80019380` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019380_FUN_80019380.c`
///
/// # Arguments
/// * `this` - scene node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Byte `+0x1E6 = 1`, byte `+0x1E7 = 1`.
///
/// # Safety
/// `this` must be writable through `+0x1E7`.
///
/// # Confidence
/// high.
pub unsafe fn warning_nunchuk_window_close_setup(this: usize) {
    let warning = DWarningNunchuk::at(this);
    warning.set_unk_1e6(1);
    warning.set_unk_1e7(1);
}

/// Releases a warning object when the signed release flag is positive.
///
/// This is the minimal form used by the nunchuk scene; it has no sub-object
/// teardown step.
///
/// # Original
/// - Ghidra: `FUN_80018D50` at `0x80018D50` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80018d50_FUN_80018d50.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Frees `this` when `this != 0 && release > 0`.
///
/// # Safety
/// `this` must be a live allocation when non-null.
///
/// # Confidence
/// high.
pub unsafe fn s_f_state_dt_80018d50(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        // observed 0x80018D74: r3 still holds `this`.
        let _ = call1(FN_802B9280, this as u32);
    }
    this
}

/// Releases a warning object: guarded `+0x1B4` sub-object, pane-group cleanup
/// at `+0x04`, then the optional free.
///
/// # Original
/// - Ghidra: `FUN_80018EA0` at `0x80018EA0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80018ea0_FUN_80018ea0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x1B4, 0)`, `0x800C89A0(this + 4, -1)`, and
/// frees `this` when `release > 0`.
///
/// # Safety
/// `this` must be valid through `+0x1B8` when non-null.
///
/// # Confidence
/// high for the flow; medium for the pane-group role.
pub unsafe fn warning_nunchuk_dt(this: usize, release: i32) -> usize {
    let warning = DWarningNunchuk::at(this);
    if this != 0 {
        // observed 0x80018EC4: `addic. r0, r3, 0x19C` (guard on this + 0x19C).
        let guard = warning.state_mgr_addr() as usize;
        if guard != 0 {
            let sub = this + DWarningNunchuk::OFFSET_STATE_MGR + 0x18;
            if sub != 0 {
                let _ = call2(FN_8015F9F0, sub as u32, 0);
            }
        }
        // observed 0x80018EE0: `addi r3, r30, 4; li r4, -1`.
        let _ = call2(FN_800C89A0, warning.layout().addr, 0xFFFF_FFFF);
        if release > 0 {
            let _ = call1(FN_802B9280, this as u32);
        }
    }
    this
}

// ===========================================================================
// 10. Scene-node list and pane helpers (0x80019080..0x80019390)
// ===========================================================================

/// Removes a registered scene node from its pane group and both lists.
///
/// The body runs only when the enable byte `+0x1E5` is set. It calls the
/// scene vtable slot `+0x10` with `this`, detaches the pane group at
/// `this + 4` through `0x800C9560`, then calls the pane vtable slot `+0x10`
/// with `this + 4`.
///
/// # Original
/// - Ghidra: `FUN_80019080` at `0x80019080` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019080_FUN_80019080.c`
///
/// # Arguments
/// * `this` - scene node; vtable at `+0x19C`, pane vtable at `+0x0C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls plus `0x800C9560(this + 4)`.
///
/// # Safety
/// `this + 4`, `+0x0C` and `+0x19C` must be valid when the byte is set.
///
/// # Confidence
/// medium - the virtual slot roles are inferred; `r3` for the first call is
/// `this` (Ghidra omits the argument).
pub unsafe fn warning_nunchuk_execute(this: usize) {
    let warning = DWarningNunchuk::at(this);
    // observed 0x80019094: `lbz +0x1E5; beq`.
    if warning.unk_1e5() != 0 {
        let scene_vtable = platform::read_u32(warning.state_mgr_addr() as usize) as usize;
        let detach_scene = platform::read_u32(scene_vtable + crate::game::vslot::S_STATE_MGR_PUMP_STATE_MANAGER_WHILE_IDLE) as usize;
        // observed 0x800190A0: `lwzu r12,0x19c(r3)` leaves r3 = this + 0x19C
        // at the `bctrl`.
        let _ = call1(detach_scene, warning.state_mgr_addr());

        let _ = call1(FN_800C9560, warning.layout().addr);

        let pane_vtable = warning.layout().sub_vtable() as usize;
        let detach_pane = platform::read_u32(pane_vtable + crate::game::vslot::D2D_MULTI_COPY_TRANSLATED_MATRIX) as usize;
        let _ = call1(detach_pane, warning.layout().addr);
    }
}

/// Registers a scene node with the pane manager and sends the pane event.
///
/// # Original
/// - Ghidra: `FUN_80019140` at `0x80019140` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019140_FUN_80019140.c`
///
/// # Arguments
/// * `this` - scene node; pane owner at `+0x1DC`, link word at `+0x1E8`,
///   scene vtable at `+0x19C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800CDC60`, `0x800C9A60(owner, time, 0x68, link + 4, 0)` and the
/// scene vtable slot `+0x18` with event `0x80352338`.
///
/// # Safety
/// `this + 0x1E8` and the pane owner must be valid.
///
/// # Confidence
/// medium - the `0x68` selector and event object are recorded but not named.
pub unsafe fn warning_nunchuk_execute_state_start_wait(this: usize) {
    let warning = DWarningNunchuk::at(this);
    // observed 0x80019154: `bl 0x800CDC60`.
    let time = call0_r(FN_800CDC60);
    let link = warning.unk_1e8() as usize;
    // observed 0x80019158..0x80019174: five integer arguments.
    let _ = call5(
        FN_800C9A60,
        warning.unk_1dc(),
        time,
        0x68,
        (link + 4) as u32,
        0,
    );

    let vtable = platform::read_u32(warning.state_mgr_addr() as usize) as usize;
    let notify = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
    let _ = call2(notify, warning.state_mgr_addr(), EVENT_80352338);
}

/// Sends the nunchuk close event once the pane animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80019200` at `0x80019200` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019200_FUN_80019200.c`
///
/// # Arguments
/// * `this` - warning object; pane group at `+0x04`, event target at `+0x19C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0x18` with event `0x80352378` when
/// `0x800C9610(this + 4, -1)` returns zero.
///
/// # Safety
/// The pane group and event target must be valid.
///
/// # Confidence
/// high.
pub unsafe fn warning_nunchuk_execute_state_open_anime_end_wait(this: usize) {
    let warning = DWarningNunchuk::at(this);
    if call2(FN_800C9610, warning.layout().addr, 0xFFFF_FFFF) != 0 {
        return;
    }
    let vtable = platform::read_u32(warning.state_mgr_addr() as usize) as usize;
    let notify = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
    let _ = call2(notify, warning.state_mgr_addr(), EVENT_80352378);
}

/// Sends the nunchuk start event once the pane animation has finished.
///
/// # Original
/// - Ghidra: `FUN_800192F0` at `0x800192F0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800192f0_FUN_800192f0.c`
///
/// # Arguments
/// * `this` - warning object; pane group at `+0x04`, event target at `+0x19C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0x18` with event `0x803522F8` when
/// `0x800C9610(this + 4, -1)` returns zero.
///
/// # Safety
/// The pane group and event target must be valid.
///
/// # Confidence
/// high.
pub unsafe fn warning_nunchuk_execute_state_exit_anime_end_wait(this: usize) {
    let warning = DWarningNunchuk::at(this);
    if call2(FN_800C9610, warning.layout().addr, 0xFFFF_FFFF) != 0 {
        return;
    }
    let vtable = platform::read_u32(warning.state_mgr_addr() as usize) as usize;
    let notify = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
    let _ = call2(notify, warning.state_mgr_addr(), EVENT_803522F8);
}

/// Attaches an interface object to a scene node when the interface accepts
/// the request.
///
/// The virtual slot `+0x0C` of `interface` is called with `interface`; when it
/// returns zero the interface is stored at `this + 0x0C` and `this + 4` is
/// returned, otherwise the function returns null.
///
/// # Original
/// - Ghidra: `FUN_80019390` at `0x80019390` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019390_FUN_80019390.c`
///
/// # Arguments
/// * `this` - scene node.
/// * `interface` - candidate interface object with a vtable at `+0x00`.
///
/// # Returns
/// `this + 4` on success, `0` when the interface rejects.
///
/// # Side effects
/// Writes the interface pointer at `this + 0x0C`; one virtual call.
///
/// # Safety
/// `interface` must have a valid vtable with a callable slot `+0x0C`.
///
/// # Confidence
/// medium - the interface role is inferred from the call ordering.
pub unsafe fn s_f_state_fct_build_80019390(this: usize, interface: usize) -> usize {
    let this_fields = UirWarningNunchukThis::at(this);
    let vtable = platform::read_u32(interface) as usize;
    let accept = platform::read_u32(vtable + 0x0C) as usize;
    if call1(accept, interface as u32) == 0 {
        this_fields.set_unk_c(interface as u32);
        this + 4
    } else {
        0
    }
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::game::layouts::UiStateMgr;
    use crate::ui::hud::*;
    use crate::game::layouts::{DWarningNunchuk, LytPane};


/// Constructs the `extensionControllerNunchuk` warning scene.
///
/// Installs the scene vtable at `+0`, constructs the embedded layout at `+4`,
/// installs four member vtables and the embedded base sub-object at `+0x1B4`,
/// clears the build flag at `+0x1E4`, and installs the final member vtable.
///
/// # Original
/// - Ghidra: `FUN_80018ca0` at `0x80018CA0` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80018ca0_FUN_80018ca0.c`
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
pub unsafe fn warning_nunchuk_ct(this: usize) -> usize {
    let warning = DWarningNunchuk::at(this);
    platform::write_u32(this, VT_NUNCHUK_SCENE);
    platform::call1(FN_800C8950, p32(this + 4));

    platform::write_u32(warning.state_mgr_addr() as usize, VT_NUNCHUK_MEMBER_19C_FIRST);
    UiStateMgr::at(this + DWarningNunchuk::OFFSET_STATE_MGR).set_unk_4( VT_SHARED_MEMBER_1A4);
    UiStateMgr::at(this + DWarningNunchuk::OFFSET_STATE_MGR).set_unk_8( VT_NUNCHUK_MEMBER_A4);
    UiStateMgr::at(this + DWarningNunchuk::OFFSET_STATE_MGR).set_unk_c( VT_NUNCHUK_MEMBER_A8);
    UiStateMgr::at(this + DWarningNunchuk::OFFSET_STATE_MGR).set_unk_10( p32(this));
    UiStateMgr::at(this + DWarningNunchuk::OFFSET_STATE_MGR).set_unk_14( 0);

    call4(
        FN_8015FC90,
        p32(this + DWarningNunchuk::OFFSET_STATE_MGR + 0x18),
        p32(this + DWarningNunchuk::OFFSET_STATE_MGR + 0x4),
        p32(this + DWarningNunchuk::OFFSET_STATE_MGR + 0x8),
        p32(DAT_803522F8),
    );

    warning.set_unk_1e4(0);
    platform::write_u32(warning.state_mgr_addr() as usize, VT_NUNCHUK_MEMBER_19C);
    warning.set_unk_1e8(0);

    this
}

/// Builds the nunchuk-extension warning layout on first use.
///
/// Loads `extensionControllerNunchuk_...`, binds `extensionControllerNunchuk_09`
/// and three window animations, resolves the animation handle at `+0x1D8` and
/// the `"T_player"` pane at `+0x1DC`, binds five `"T_nunchukS_00"` texts and one
/// nunchuk pane, then advances/hides the layout and marks the scene built.
///
/// # Original
/// - Ghidra: `FUN_80018f20` at `0x80018F20` (352 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80018f20_FUN_80018f20.c`
///
/// # Arguments
/// - `this`: `extensionControllerNunchuk` scene.
///
/// # Returns
/// `1` when built (or already built), `0` when the archive load fails.
///
/// # Side effects
/// Loads an archive and a layout, resolves panes and animations, writes
/// `+0x1D8..+0x1E7`, and sets `+0x10 = 0x97`.
///
/// # Safety
/// `this + 4` must be a live layout and the pane/name tables must be valid.
///
/// # Confidence
/// medium - the flow and every call argument are observed; the string/table
/// constants are used by address and their full contents are not interpreted.
pub unsafe fn warning_nunchuk_create_layout(this: usize) -> u32 {
    let warning = DWarningNunchuk::at(this);
    if warning.unk_1e4() != 0 {
        return 1;
    }

    let loaded = platform::call3(
        FN_800C8CB0,
        p32(this + 4),
        p32(S_EXTENSION_CONTROLLER_ARC),
        0,
    );
    if loaded == 0 {
        return 0;
    }

    let load = vtable_method(this, 0x0C, 0x14);
    platform::call3(load, p32(this + 4), p32(S_EXTENSION_CONTROLLER_BRLYT), 0);

    platform::call3(
        FN_800C8FB0,
        p32(this + 4),
        p32(TABLE_EXTENSION_CONTROLLER_ANIMS),
        3,
    );
    call4(
        FN_800C90F0,
        p32(this + 4),
        p32(TABLE_EXTENSION_CONTROLLER_PANES),
        p32(TABLE_EXTENSION_CONTROLLER_PANE_INDEX),
        3,
    );

    let animation = platform::call1(FN_80007220, p32(this + 4));
    warning.set_unk_1d8(animation);

    let player = platform::call2(THUNK_80007320, p32(this + 4), p32(S_T_PLAYER));
    warning.set_unk_1dc(player);

    call5(
        FN_800C8F20,
        p32(this + 4),
        p32(TABLE_T_NUNCHUKS),
        p32(TABLE_T_NUNCHUKS_FRAMES),
        0x68,
        5,
    );
    call4(
        FN_800C8DD0,
        p32(this + 4),
        p32(SDA_TABLE_NUNCHUK_PANE),
        p32(this + 0x1E0),
        1,
    );

    platform::call3(FN_800C93D0, p32(this + 4), 0, 0);
    platform::call1(FN_800C9560, p32(this + 4));

    let close = vtable_method(this, 0x0C, 0x10);
    platform::call1(close, p32(this + 4));
    platform::call1(FN_800C9500, p32(this + 4));

    platform::write_u8(this + DWarningNunchuk::OFFSET_LAYOUT + 0xC, 0x97);
    let pane = warning.unk_1d8() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    warning.set_unk_1e5(0);
    warning.set_unk_1e7(0);
    warning.set_unk_1e4(1);

    1
}

/// Releases one nunchuk-warning record.
///
/// # Original
/// - Ghidra: `FUN_80018d90` at `0x80018D90` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80018d90_FUN_80018d90.c`
///
/// # Arguments
/// - `this`: record pointer; may be null.
/// - `flag`: when greater than zero, releases the record.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May free `this`.
///
/// # Safety
/// A non-null `this` must be a record allocated by the matching constructor.
///
/// # Confidence
/// medium - the guard and free branch are literal; the export prints the
/// release call without operands, so passing `this` is inferred from the twin
/// destructors `0x80018bb0`/`0x80018dd0`.
pub unsafe fn s_f_state_fct_dt_80018d90(this: usize, flag: i32) -> usize {
    if this != 0 && flag > 0 {
        platform::call1(FN_802B9280, p32(this));
    }
    this
}

/// Destroys the nunchuk-warning layout at `+4`.
///
/// # Original
/// - Ghidra: `FUN_80019110` at `0x80019110` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019110_FUN_80019110.c`
///
/// # Arguments
/// - `this`: `extensionControllerNunchuk` scene.
///
/// # Side effects
/// Releases the embedded NW4R layout.
///
/// # Safety
/// `this + 4` must be a live layout object.
///
/// # Confidence
/// high - one observed teardown call.
pub unsafe fn warning_nunchuk_do_delete(this: usize) -> u32 {
    platform::call1(FN_800C9930, p32(this + 4))
}

/// Releases one nunchuk-warning state record.
///
/// The record is destroyed through `0x8015F800(this, 0)` and, when `flag` is
/// positive, freed. The two conditions are combined with a comma expression in
/// the original, so the destructor always runs before the free test.
///
/// # Original
/// - Ghidra: `FUN_800198a0` at `0x800198A0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800198a0_FUN_800198a0.c`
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
/// A non-null `this` must be a live record allocated by the nunchuk
/// constructor.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn s_f_state_id_dt_800198a0(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Third copy of the `0x802DCBFC` forwarding thunk, in the nunchuk cluster.
///
/// # Original
/// - Ghidra: `FUN_80019500` at `0x80019500` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019500_FUN_80019500.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_execute_state_800182d0`].
pub unsafe fn s_f_state_id_execute_state_80019500(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Fourth copy of the `0x802DCBFC` forwarding thunk, immediately before the
/// `dWarningNunchuk_c` state-table builder `0x80019560`.
///
/// # Original
/// - Ghidra: `FUN_80019530` at `0x80019530` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80019530_FUN_80019530.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_execute_state_800182d0`].
pub unsafe fn s_f_state_id_initialize_state_80019530(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0xc);
}
}

