//! `daEnTogeMet_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Re-attaches the `walk` node when the actor still reports both parent state
/// names, then reloads its per-side velocity.
///
/// The `+0x394` holder's object is asked for the names `0x80B78B28` and
/// `0x80B78B68`; when both match, the `0x8023A0B0` node lookup for `walk` is
/// bound to the `+0x584` placement against the `+0x544` source with scale
/// `2.0` and committed with scale `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80b11bf0` at `0x80B11BF0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11bf0_FUN_80b11bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x584` placement and `+0xE8`/`+0xEC`; calls four callees.
///
/// # Safety
/// Both holders must be initialised and the node name must exist in the model.
///
/// # Confidence
/// medium - the two tests, the node name and all four calls are literal; the
/// meaning of a non-zero `+0x18` slot result is inferred as "name matches".
pub unsafe fn fn_80b11bf0(this: usize) {
    let object = invoke_slot(this + 0x394, 0x28) as usize;
    if w96_slot2(object, 0x18, crate::platform::rel(W96_NAME_80B78B28) as u32) != 0 {
        let object = invoke_slot(this + 0x394, 0x28) as usize;
        if w96_slot2(object, 0x18, crate::platform::rel(W96_NAME_80B78B68) as u32) != 0 {
            let node = crate::platform::GuestLocal::new( [call2(
                W96_FN_8023A0B0,
                (this + 0x540) as u32,
                crate::platform::rel(W96_STR_80B68BDC) as u32,
            )]);
            call4(
                W96_FN_801651F0,
                (this + 0x584) as u32,
                (this + 0x544) as u32,
                node.as_ptr() as u32,
                0,
            );
            call3_f64(
                W96_FN_80169F80,
                2.0,
                (this + 0x544) as u32,
                (this + 0x584) as u32,
            );
            call2_f64(W96_FN_801680E0, 1.0, (this + 0x584) as u32);
        }
    }
    fn_80b10ce0(this);
}

/// Main frame step of the trail actor.
///
/// The `+0x544` holder advances, the previous position is restored from
/// `+0x6EC`/`+0x6F0`, the heading and tangent are refreshed, and then one of
/// three paths runs:
///
/// * the contact search ([`fn_80b10440`]) succeeds: the hit reaction
///   [`fn_80b11a70`];
/// * the forward probe ([`fn_80b10be0`]) fails: the death step
///   [`fn_80b10940`];
/// * otherwise a new trail point is pushed ([`fn_80b110f0`] then
///   [`fn_80b11300`]) and `0x80076630` decides whether the actor enters the
///   `0x80B78B28` state.
///
/// A `+0x7EC` speed magnitude above `0.525` switches to the fast path, which
/// enters `0x80B78B68` when the actor moved in the direction of the speed.
///
/// # Original
/// - Ghidra: `FUN_80b11cf0` at `0x80B11CF0` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11cf0_FUN_80b11cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, the trail and possibly the `+0x394` holder; enters
/// a state on two paths.
///
/// # Safety
/// The whole actor must be initialised and its holders must carry vtables.
///
/// # Confidence
/// medium - the branch order, both thresholds and every call are literal; the
/// `+0x7EC` word is a speed only by its use.
pub unsafe fn fn_80b11cf0(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    let previous_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaEnTogeMet::at(this as usize).unk_6ec());
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaEnTogeMet::at(this as usize).unk_6f0());
    fn_80b10f80(this);
    fn_80b11020(this);
    let speed = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_7ec();
    if w96_abs(speed) <= 0.525 {
        let mut hit = crate::platform::GuestLocal::new( [0u32; 1]);
        if fn_80b10440(this, hit.as_mut_ptr() as usize) != 0 {
            fn_80b11a70(this, hit[0] as usize);
        } else if fn_80b10be0(this) {
            fn_80b10940(this);
        } else {
            let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
            fn_80b110f0(this, point.as_mut_ptr() as usize);
            fn_80b11300(this, point.as_ptr() as usize);
            let lane = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5ca() as usize;
            let entry = this + W96_TRAIL_LANE[lane] as usize * 8;
            let inside = call4_f64x2(
                W96_FN_80076630,
                read_f32(entry + 0x5EC) as f64,
                read_f32(entry + 0x5F0) as f64,
                1,
                0,
            );
            if inside != 0 {
                switch_state(this, crate::platform::rel(W96_NAME_80B78B28));
            }
        }
    } else if 0.0 < speed * (crate::game::layouts::DBaseActor::at(this as usize).pos().x() - previous_x) {
        switch_state(this, crate::platform::rel(W96_NAME_80B78B68));
        invoke_slot(this + 0x394, 0x1C);
    }
}

/// First wind-up step: turns toward the actor's own side and enters the wind
/// state when the turn reaches the target band.
///
/// The `0x8042C1A4` table holds one signed step per side; the index is
/// `+0x348 ^ 1`, so the actor turns toward the side it is not on.
///
/// # Original
/// - Ghidra: `FUN_80b11ec0` at `0x80B11EC0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11ec0_FUN_80b11ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Turns `+0x102` and may enter the `0x80B78AE8` state.
///
/// # Safety
/// The angle step table must be readable and the `+0x394` holder valid.
///
/// # Confidence
/// medium - the index, the turn call and the state entry are literal; the
/// table's signed entries are `main.dol` data whose values are not in this REL.
pub unsafe fn fn_80b11ec0(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    let index = (crate::game::layouts::DActor::at(this as usize).facing() ^ 1) as usize;
    let step = read_i16(W96_DATA_8042C1A4 + index * 2) as i32;
    if call3(
        W96_FN_8015F4F0,
        (this + 0x102) as u32,
        step as u32,
        0x400,
    ) != 0
    {
        switch_state(this, crate::platform::rel(W96_NAME_80B78AE8));
        invoke_slot(this + 0x394, 0x1C);
    }
}

/// Two-step wind-up: turns one way in phase `1`, then the other way in phase
/// `2` and enters the wind state when that turn completes.
///
/// Phase `1` also latches phase `2` as soon as the `+0x7EC` speed magnitude
/// drops below `0.25`.
///
/// # Original
/// - Ghidra: `FUN_80b11f80` at `0x80B11F80` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11f80_FUN_80b11f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x360`, turns `+0x102` and may enter the `0x80B78AE8` state.
///
/// # Safety
/// The angle step table must be readable and the `+0x394` holder valid.
///
/// # Confidence
/// high - the phase word, both indices and all three stores are literal.
pub unsafe fn fn_80b11f80(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    let phase = crate::game::layouts::DActor::at(this as usize).action_state();
    if phase == 1 {
        let index = (crate::game::layouts::DActor::at(this as usize).facing() ^ 1) as usize;
        let step = read_i16(W96_DATA_8042C1A4 + index * 2) as i32;
        call3(
            W96_FN_8015F4F0,
            (this + 0x102) as u32,
            step as u32,
            0x400,
        );
        if w96_abs(crate::game::layouts::DaEnTogeMet::at(this as usize).unk_7ec()) < 0.25 {
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
    } else if phase == 2 {
        let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let step = read_i16(W96_DATA_8042C1A4 + index * 2) as i32;
        if call3(
            W96_FN_8015F4F0,
            (this + 0x102) as u32,
            step as u32,
            0x400,
        ) != 0
        {
            switch_state(this, crate::platform::rel(W96_NAME_80B78AE8));
            invoke_slot(this + 0x394, 0x1C);
        }
    }
}

/// Resets the post-hit fields of the bucket actor.
///
/// # Original
/// - Ghidra: `FUN_80b123d0` at `0x80B123D0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b123d0_FUN_80b123d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x148` is a slot object, `+0x391` the variant byte
///   and `+0x274` a node handle.
///
/// # Side effects
/// Refreshes `+0x148`, clears `+0x274` and `+0x5CC`, writes the six float
/// constants (`0x80B32008` three times, `0x80B3208C`, `0x80B32090`) and sets
/// `+0xB4` from `0x80B32080` or `0x80B32084` depending on `+0x391 == 1`.
///
/// # Safety
/// The `+0x148` slot object must be live.
///
/// # Confidence
/// high - the eight stores in address order and the two-way select are literal.
pub unsafe fn fn_80b123d0(this: usize) {
    call1(W131_FN_8008C380, (this + 0x148) as u32);

    crate::game::layouts::DActor::at(this as usize).bc().set_unk_88(0);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(W131_DAT_80B32008)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(crate::platform::rel(W131_DAT_80B3208C)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(crate::platform::rel(W131_DAT_80B32008)));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W131_DAT_80B32008)));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W131_DAT_80B32090)));
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5cc(0);
    if platform::read_u8(this + 0x391) == 1 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(crate::platform::rel(W131_DAT_80B32080)));
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(crate::platform::rel(W131_DAT_80B32084)));
    }
}

// --- 125m. `0x80B12470` side-dependent sidestep and frame tail ----------------

/// Steps the `+0x5CC` sidestep toward the actor's open side and runs the frame.
///
/// The sign of the step is chosen by comparing the `+0x348` side byte with the
/// `+0x459` state byte: equal sides add the `main.dol` word `0x8042C2DC`
/// (`s16 0x0C00`), different sides subtract it. The two base frame calls run
/// next, then `+0x102` is stepped by the `s16` table at `0x80B32094` indexed by
/// `+0x459`, and `0x80097170(1.0, this, this+0xAC)` applies the frame.
///
/// # Original
/// - Ghidra: `FUN_80b12470` at `0x80B12470` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12470_FUN_80b12470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` the side byte, `+0x459` the state/side index,
///   `+0x5CC` the `s16` sidestep and `+0x102` the `s16` pitch.
///
/// # Side effects
/// Writes `+0x5CC` and `+0x102`; calls `0x8006CDE0`, `0x800955F0` and
/// `0x80097170`.
///
/// # Safety
/// The actor must be live for the two frame calls and the placement call.
///
/// # Confidence
/// medium - the side test, both `lha`/`sth` pairs and the table displacement
/// are literal in the raw stream, but the `+0x459` role (side/state index) is
/// inferred from its two uses; `0x8042C2DC` reads `0x0C00` and the table's two
/// used entries are `0x0100`/`0xFF00`.
pub unsafe fn fn_80b12470(this: usize) {
    if crate::game::layouts::DActor::at(this as usize).facing() == crate::game::layouts::DEn::at(this as usize).unk_459() {
        let next = (crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5cc() as i16).wrapping_add(read_i16(W143_I16_8042C2DC));
        crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5cc(next as u16);
    } else {
        let next = (crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5cc() as i16).wrapping_sub(read_i16(W143_I16_8042C2DC));
        crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5cc(next as u16);
    }

    let _ = call1(W141_FN_8006CDE0, this as u32);
    let _ = call1(W141_FN_800955F0, this as u32);

    let index = crate::game::layouts::DEn::at(this as usize).unk_459() as usize;
    let step = read_i16(crate::platform::rel(W143_TABLE_80B32094) + index * 2);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::DBaseActor::at(this as usize).angle().y().wrapping_add(step) as u16) as i16);
    let _ = call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(W143_F32_80B32004)) as f64,
        this as u32,
        (this + 0xAC) as u32,
    );
}
