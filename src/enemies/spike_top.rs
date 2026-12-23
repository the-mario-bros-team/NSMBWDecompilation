//! `daEnTogeMet_c`: 35 functions.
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
pub unsafe fn da_en_toge_met_initialize_state_walk(this: usize) {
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
pub unsafe fn da_en_toge_met_execute_state_walk(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    let previous_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaEnTogeMet::at(this as usize).unk_6ec());
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaEnTogeMet::at(this as usize).unk_6f0());
    platform::in_frame(crate::platform::rel(0x80B1_0F80u32), || fn_80b10f80(this));
    platform::in_frame(crate::platform::rel(0x80B1_1020u32), || fn_80b11020(this));
    let speed = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_7ec();
    if w96_abs(speed) <= 0.525 {
        let mut hit = crate::platform::GuestLocal::new( [0u32; 1]);
        if platform::in_frame(crate::platform::rel(0x80B1_0440u32), || fn_80b10440(this, hit.as_mut_ptr() as usize)) != 0 {
            platform::in_frame(crate::platform::rel(0x80B1_1A70u32), || fn_80b11a70(this, hit[0] as usize));
        } else if platform::in_frame(crate::platform::rel(0x80B1_0BE0u32), || fn_80b10be0(this)) {
            platform::in_frame(crate::platform::rel(0x80B1_0940u32), || fn_80b10940(this));
        } else {
            let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
            platform::in_frame(crate::platform::rel(0x80B1_10F0u32), || fn_80b110f0(point.as_mut_ptr() as usize, this));
            platform::in_frame(crate::platform::rel(0x80B1_1300u32), || fn_80b11300(this, point.as_ptr() as usize));
            let lane = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5ca() as usize;
            // observed: `lwzx` from the word table at `0x80B32070` (also
            // `{0, 63}`) by `lane * 4`, unchecked, then `<< 3` and `add`.
            let entry = (this as u32)
                .wrapping_add(platform::read_u32(crate::platform::rel(0x80B3_2070usize) + lane * 4) << 3)
                as usize;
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
pub unsafe fn da_en_toge_met_execute_state_turn(this: usize) {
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
pub unsafe fn da_en_toge_met_execute_state_wind_turn(this: usize) {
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
pub unsafe fn da_en_toge_met_initialize_state_die_break(this: usize) {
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
pub unsafe fn da_en_toge_met_execute_state_die_break(this: usize) {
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


/// `iron_ball` registration/dispose callback (first copy).
///
/// The shape is the module-wide callback pair: a non-null state object is
/// cleared through `0x8015F800`, and a positive `mode` additionally runs the
/// extra dispose call `0x802B9280`. The export does not show which table
/// installs this particular copy.
///
/// # Original
/// - Ghidra: `FUN_80b12bc0` at `0x80B12BC0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12bc0_FUN_80b12bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the callback shape is identical to the other translated pairs.
pub unsafe fn fn_80b12bc0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// `iron_ball` registration/dispose callback (second copy).
///
/// Byte-identical to [`fn_80b12bc0`]: the export contains the same four
/// instructions and the same two engine calls.
///
/// # Original
/// - Ghidra: `FUN_80b12c20` at `0x80B12C20` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12c20_FUN_80b12c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the instruction sequence matches [`fn_80b12bc0`] exactly.
pub unsafe fn fn_80b12c20(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Constant producer: returns the fixed data pointer `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80b12c80` at `0x80B12C80` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12c80_FUN_80b12c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80b12c80() -> u32 {
    0x8035_7BF4
}

/// Constant producer: returns the fixed data pointer `0x80358004`.
///
/// # Original
/// - Ghidra: `FUN_80b12c90` at `0x80B12C90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12c90_FUN_80b12c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358004`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80b12c90() -> u32 {
    0x8035_8004
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready", and returns the parent of the first ready child.
///
/// The export unrolls five checks and then recurses on the next link; that is
/// the compiler's form of the plain loop below.
///
/// # Original
/// - Ghidra: `FUN_80b12d80` at `0x80B12D80` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12d80_FUN_80b12d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and the dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn fn_80b12d80(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Tests whether this object's name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// The engine stores names as `Class::StateID_<Name>`; comparing the tail
/// after the final colon makes the predicate independent of the class prefix.
///
/// # Original
/// - Ghidra: `FUN_80b12e60` at `0x80B12E60` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12e60_FUN_80b12e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `name_object` - object whose vtable slot `+0x20` returns its `char*` name.
/// * `other` - candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export does not
/// check the `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established
/// `strrchr`/`strcmp`, but the `+0x20` name accessor is inferred from the
/// call shape.
pub unsafe fn fn_80b12e60(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(FN_802E1C40, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, tail) == 0
}

/// Deleting-destructor forwarder; the first of the block's two 48-byte thunks.
///
/// # Original
/// - Ghidra: `FUN_80b12f20` at `0x80B12F20` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12f20_FUN_80b12f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b12f20(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80b12f20`].
///
/// # Original
/// - Ghidra: `FUN_80b12f50` at `0x80B12F50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12f50_FUN_80b12f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b12f50(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Registers the two-slot `+0x544` holder step.
///
/// The export reaches the method through the holder's vtable but leaves `r3`
/// pointing at the actor, so the actor - not the holder - is the argument.
///
/// # Original
/// - Ghidra: `FUN_80b10110` at `0x80B10110` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10110_FUN_80b10110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Tail-calls the `+0x544` holder's vtable slot `+0x14`.
///
/// # Safety
/// `this + 0x544` must hold a vtable pointer whose slot `+0x14` is callable.
///
/// # Confidence
/// medium - the loads and the tail call are literal; the argument is the actor
/// only because `r3` is never reloaded before `bctr`.
pub unsafe fn fn_80b10110(this: usize) {
    let holder = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_544() as usize;
    let slot = platform::read_u32(holder + 0x14) as usize;
    // observed: `lwzu r12,0x544(r3)`: r3 = this + 0x544 at the `bctr`.
    call1(slot, (this + 0x544) as u32);
}

/// Same holder step as [`fn_80b10110`], through `+0x5BC`.
///
/// # Original
/// - Ghidra: `FUN_80b10120` at `0x80B10120` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10120_FUN_80b10120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Tail-calls the `+0x5BC` holder's vtable slot `+0x14`.
///
/// # Safety
/// `this + 0x5BC` must hold a vtable pointer whose slot `+0x14` is callable.
///
/// # Confidence
/// medium - the two loads and the tail call are literal; the argument rests on
/// the same `r3` observation as [`fn_80b10110`].
pub unsafe fn fn_80b10120(this: usize) {
    let holder = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5bc() as usize;
    let slot = platform::read_u32(holder + 0x14) as usize;
    // observed: `lwzu r12,0x5bc(r3)`: r3 = this + 0x5BC at the `bctr`.
    call1(slot, (this + 0x5BC) as u32);
}

/// Contact dispatcher: bounces off the shell, or starts a fall when the actor
/// and the other body are on opposite sides of a probe plane.
///
/// A hit record whose kind halfword is `0x3B` takes the shell path (class slot
/// `0x12C`). Otherwise the actor's `+0x394` holder is asked for an object, that
/// object is tested for the parent state name `0x80B78B28` and then for
/// `0x80B78BE4`, and only when both match does the body compare positions. The
/// side byte `+0x5C9` picks the plane: nodes `1`/`3` use `+0xEC` against the
/// other actor's `+0x7C`, every other node uses `+0xE8` against `+0x5C`.
///
/// # Original
/// - Ghidra: `FUN_80b102a0` at `0x80B102A0` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b102a0_FUN_80b102a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `other` - the other actor in the contact.
/// * `hit` - hit record; `+4` points at the record body and `body + 8` is the
///   kind halfword.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May enter a state through class slot `+0xD4`; calls two virtual methods of
/// the `+0x394` holder's object.
///
/// # Safety
/// `hit + 4` must be a readable pointer, and both holders must carry valid
/// vtables.
///
/// # Confidence
/// medium - the control flow and both constants are literal; the two name
/// tests are `== 0` comparisons on a `strcmp`-shaped slot, which is inferred.
pub unsafe fn fn_80b102a0(this: usize, other: usize, hit: usize) {
    if platform::read_u16(platform::read_u32(hit + 4) as usize + 8) == 0x3B {
        let vtable = platform::read_u32(this + crate::game::layouts::DaEnTogeMet::OFFSET_VPTR) as usize;
        call1(platform::read_u32(vtable + 0x12C) as usize, this as u32);
        return;
    }
    let object = invoke_slot(this + 0x394, 0x28) as usize;
    if w96_slot2(object, 0x14, crate::platform::rel(W96_NAME_80B78B28) as u32) != 0 {
        return;
    }
    let object = invoke_slot(this + 0x394, 0x28) as usize;
    if w96_slot2(object, 0x14, crate::platform::rel(W96_NAME_80B78BE4) as u32) != 0 {
        return;
    }
    let node = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5c9();
    if node == 1 || node == 3 {
        if w96_opposite(this + 0xEC, other + 0x7C) {
            switch_state(this, crate::platform::rel(W96_NAME_80B78B28));
        }
    } else if w96_opposite(this + 0xE8, other + 0x5C) {
        switch_state(this, crate::platform::rel(W96_NAME_80B78B28));
    }
}

/// Searches actors of kind `0x3B`, then of kind `0x47`, for one whose collision
/// box overlaps the actor's unit probe rectangle.
///
/// The probe rectangle is built from four components of the `+0x148` transform
/// (`0x8008C4F0`, `0x8008C550`, `0x8008C4D0`, `0x8008C530`), each shifted by
/// `1.0`; the candidate box is `(x - 8, y)` to `(x + 8, y + 16)`. The `0x3B`
/// pass skips candidates whose `+0xB` byte is set or whose `+0xEC` float is
/// zero; the `0x47` pass skips only the byte.
///
/// # Original
/// - Ghidra: `FUN_80b10440` at `0x80B10440` (560 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10440_FUN_80b10440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor; its `+0x148` transform builds the probe.
/// * `out` - optional `u32*`; receives the matching actor when non-zero.
///
/// # Returns
/// `1` when a candidate was found, `0` otherwise.
///
/// # Side effects
/// Writes `*out` on success; calls one virtual method per candidate through
/// `0x80162D50`'s returned objects.
///
/// # Safety
/// `out` must be null or a writable word. Every actor returned by `0x80162D50`
/// must have readable `+0xB`, `+0xAC..+0xB4` and `+0xEC`.
///
/// # Confidence
/// medium - the two-pass scan, both filters and the box are literal; the four
/// `+0x148` accessors are not identified, so the probe corners are named only
/// by the order they are read in.
pub unsafe fn fn_80b10440(this: usize, out: usize) -> u32 {
    let first = call1_ret_f32(W96_FN_8008C4F0, (this + 0x148) as u32);
    let second = call1_ret_f32(W96_FN_8008C550, (this + 0x148) as u32);
    let third = call1_ret_f32(W96_FN_8008C4D0, (this + 0x148) as u32);
    let fourth = call1_ret_f32(W96_FN_8008C530, (this + 0x148) as u32);
    let corner_a = crate::platform::GuestLocal::new( [second - 1.0f32, first - 1.0f32]);
    let corner_b = crate::platform::GuestLocal::new( [fourth + 1.0f32, third + 1.0f32]);
    let mut kind = 0x3Bu32;
    loop {
        let mut actor = call2(W96_FN_80162D50, kind, 0) as usize;
        while actor != 0 {
            let hidden = platform::read_u8(actor + 0xB) != 0;
            let skip = hidden || (kind != 0x47 && read_f32(actor + 0xEC) == 0.0);
            if !skip {
                let box_a = crate::platform::GuestLocal::new( [read_f32(actor + 0xAC) - 8.0f32, read_f32(actor + 0xB0)]);
                let box_b = crate::platform::GuestLocal::new( [
                    read_f32(actor + 0xAC) + 8.0f32,
                    read_f32(actor + 0xB0) + 16.0f32,
                ]);
                let hit = call5_f64(
                    W96_FN_800B3100,
                    0.0,
                    corner_a.as_ptr() as u32,
                    corner_b.as_ptr() as u32,
                    box_a.as_ptr() as u32,
                    box_b.as_ptr() as u32,
                );
                if hit != 0 {
                    if out != 0 {
                        platform::write_u32(out, actor as u32);
                    }
                    return 1;
                }
            }
            actor = call2(W96_FN_80162D50, kind, actor as u32) as usize;
        }
        if kind == 0x47 {
            return 0;
        }
        kind = 0x47;
    }
}

/// Death step: leaves the frame trail behind, spawns the break effect and
/// enters the `DieBreak` state.
///
/// The body lazily builds the eight-word offset record at `0x80B78C60`, appends
/// the current position to the global frame manager (`+0x158` is the count,
/// clamped to `8`), requests the `24.0` effect, and then flips the actor onto
/// its side: the `+0x5CB` byte and the `+0xE8` x velocity both come from the
/// fractional part of `x / 16`, and the `+0xEC` z velocity is `3.0` only when
/// the `+0x100` angle lands in the export's wrapping range.
///
/// # Original
/// - Ghidra: `FUN_80b10940` at `0x80B10940` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10940_FUN_80b10940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C`, `+0x5CB`, `+0xE8..+0xF0` and `+0x390`, appends to the
/// global frame manager, spawns an effect and enters a state.
///
/// # Safety
/// `0x80429F10` must hold a valid manager pointer, and the `+0x394` holder
/// must carry a vtable.
///
/// # Confidence
/// medium - every store and both constants are literal; the effect's argument
/// roles and the `0x8042C1A0` table content (`main.dol`) are inferred.
pub unsafe fn fn_80b10940(this: usize) {
    if platform::read_u8(crate::platform::rel(W96_FLAG_80B78C58)) == 0 {
        write_f32(crate::platform::rel(W96_TBL_80B78C60), 0.0);
        // observed 0x80B10984 `lfs r1,0x4c(r31)` (0x80B32014 = 8.0), stored at +4/+0x18.
    write_f32(crate::platform::rel(W96_TBL_80B78C60) + 0x04, 8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C60) + 0x08, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C60) + 0x0C, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C60) + 0x10, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C60) + 0x14, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C60) + 0x18, 8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C60) + 0x1C, 0.0);
        platform::write_u8(crate::platform::rel(W96_FLAG_80B78C58), 1);
    }
    let manager = platform::read_u32(W96_DATA_80429F10) as usize;
    let count = platform::read_u32(manager + 0x158);
    call3(
        W96_FN_800A7C60,
        manager as u32,
        count,
        (this + 0xAC) as u32,
    );
    platform::write_u32(manager + 0x158, count.wrapping_add(1));
    let frames = platform::read_u32(manager + 0x158) as i32;
    let frames = if frames > 8 { 8 } else { frames };
    if frames >= 0 {
        crate::game::stage::call2_f64_3u32(
            W96_FN_800E23C0,
            0.0,
            24.0,
            platform::read_u32(W96_DATA_8042A050),
            this as u32,
            frames as u32,
        );
    }
    let cell = (crate::game::layouts::DBaseActor::at(this as usize).pos().x() * 0.0625) as i32;
    let fraction = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - 16.0 * (cell as f32);
    let side = if 8.0 <= fraction { 0u8 } else { 1u8 };
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(0.0);
    let mut velocity_x = 0.0f32;
    let mut velocity_z = 0.0f32;
    let wrapped = (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16).wrapping_add(0xDFFF);
    if 0xBFFE < wrapped {
        velocity_x =
            platform::read_u8(W96_DATA_8042C1A0 + side as usize) as i8 as f32;
        velocity_z = 3.0;
    }
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5cb(side);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(velocity_x);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(velocity_z);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(0.0);
    crate::game::layouts::DActor::at(this as usize).set_unk_390(true);
    switch_state(this, crate::platform::rel(W96_NAME_80B78BA8));
    invoke_slot(this + 0x394, 0x1C);
}

/// Probes the neighbouring cell in the direction the `+0x5C9` byte selects and
/// reports whether the probe is blocked.
///
/// The lazy table at `0x80B78C88` holds four offsets: `(0, -24)`, `(16, 0)`,
/// `(0, 16)` and `(-24, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80b10b20` at `0x80B10B20` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10b20_FUN_80b10b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// `true` when bits `0x803D` of the probe mask are set.
///
/// # Side effects
/// Initialises the `0x80B78C88` table on the first call.
///
/// # Safety
/// The probe helper must accept the two doubles and the `+0x38F` byte.
///
/// # Confidence
/// high - the offsets, the index and the mask are literal.
pub unsafe fn fn_80b10b20(this: usize) -> bool {
    if platform::read_u8(crate::platform::rel(W96_FLAG_80B78C80)) == 0 {
        write_f32(crate::platform::rel(W96_TBL_80B78C88), 0.0);
        // observed 0x80B10B50 `lfs r1,0x68(r7)` (0x80B32030 = -16.0).
    write_f32(crate::platform::rel(W96_TBL_80B78C88) + 0x04, -16.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C88) + 0x08, 16.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C88) + 0x0C, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C88) + 0x10, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C88) + 0x14, 16.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C88) + 0x18, -16.0);
        write_f32(crate::platform::rel(W96_TBL_80B78C88) + 0x1C, 0.0);
        platform::write_u8(crate::platform::rel(W96_FLAG_80B78C80), 1);
    }
    let side = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5c9() as usize;
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + read_f32(crate::platform::rel(W96_TBL_80B78C88) + side * 8);
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(W96_TBL_80B78C88) + side * 8 + 4);
    let mask = call3_f64_f64(
        W96_FN_80070BA0,
        x as f64,
        y as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    );
    (mask & 0x803D) != 0
}

/// Probes eight units forward (or backward) along the heading and reports
/// whether the space is free.
///
/// The export computes the probe direction from `+0x100 - 0x4000` through the
/// `0x80237C40`/`0x80237BD0` pair, which is the engine's sine/cosine encoding
/// in turns. The `+0x348` side byte mirrors the x component.
///
/// # Original
/// - Ghidra: `FUN_80b10be0` at `0x80B10BE0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10be0_FUN_80b10be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// `true` when the probe mask has none of the bits `0x803D` set.
///
/// # Side effects
/// None; both callees are queries.
///
/// # Safety
/// The trig helpers and the probe helper must be callable.
///
/// # Confidence
/// medium - the offsets and mask are literal; the two trigonometric callees are
/// identified only by the unit-vector use.
pub unsafe fn fn_80b10be0(this: usize) -> bool {
    // `sth` then `psq_l ..,1,3`: the halfword is widened unsigned.
    let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().x().wrapping_sub(0x4000) as u16) as f32 * W96_ANGLE_UNIT;
    let sine = call1_f64_ret_f64(W96_FN_80237C40, angle as f64) as f32;
    let cosine = call1_f64_ret_f64(W96_FN_80237BD0, angle as f64) as f32;
    let (x, y) = if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        (
            crate::game::layouts::DBaseActor::at(this as usize).pos().x() - 8.0 * sine,
            crate::game::layouts::DBaseActor::at(this as usize).pos().y() + 8.0 * cosine,
        )
    } else {
        (
            crate::game::layouts::DBaseActor::at(this as usize).pos().x() + 8.0 * sine,
            crate::game::layouts::DBaseActor::at(this as usize).pos().y() + 8.0 * cosine,
        )
    };
    let mask = call3_f64_f64(
        W96_FN_80070BA0,
        x as f64,
        y as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    );
    (mask & 0x803D) == 0
}

/// Reloads the two velocity words from the per-side direction table, mirrored
/// when the `+0x348` side byte is set.
///
/// # Original
/// - Ghidra: `FUN_80b10ce0` at `0x80B10CE0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10ce0_FUN_80b10ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8` and `+0xEC`.
///
/// # Safety
/// The `0x80B78AB8` table must hold four `(x, y)` pairs.
///
/// # Confidence
/// high - both loads, the negation and the index are literal.
pub unsafe fn fn_80b10ce0(this: usize) {
    let side = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5c9() as usize;
    let x = read_f32(crate::platform::rel(W96_TBL_80B78AB8) + side * 8);
    let y = read_f32(crate::platform::rel(W96_TBL_80B78AB8) + side * 8 + 4);
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(x);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(y);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-x);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-y);
    }
}

/// Refills the 64-record trail at `+0x5EC` with a straight line that walks away
/// from the actor along the `+0x5C8`/`+0x5C9` direction.
///
/// Two lazy tables are built first: four eight-unit direction offsets at
/// `0x80B78CB0`, and a two-row, four-column table at `0x80B78CD8` whose entries
/// are `(8, 0)`, `(0, 8)`, `(-8, 0)`, `(0, -8)` for row 0 and the mirrored row
/// 1. The start point is the actor position plus one entry of each table; the
/// step is the second table entry scaled by `0.03125`. The body then writes 64
/// consecutive points, subtracting the step before each one.
///
/// # Original
/// - Ghidra: `FUN_80b10d50` at `0x80B10D50` (556 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10d50_FUN_80b10d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC..+0x7EB` (128 floats) and initialises both lazy tables.
///
/// # Safety
/// The actor must own the whole `+0x5EC..+0x7EB` range.
///
/// # Confidence
/// high - both tables, the index arithmetic and all 128 stores are literal; the
/// four-fold unrolling only changes how the loop is written.
pub unsafe fn fn_80b10d50(this: usize) {
    if platform::read_u8(crate::platform::rel(W96_FLAG_80B78CA8)) == 0 {
        write_f32(crate::platform::rel(W96_TBL_80B78CB0), 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CB0) + 0x04, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CB0) + 0x08, 8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CB0) + 0x0C, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CB0) + 0x10, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CB0) + 0x14, 8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CB0) + 0x18, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CB0) + 0x1C, 0.0);
        platform::write_u8(crate::platform::rel(W96_FLAG_80B78CA8), 1);
    }
    if platform::read_u8(crate::platform::rel(W96_FLAG_80B78CD0)) == 0 {
        write_f32(crate::platform::rel(W96_TBL_80B78CD8), 8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x04, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x08, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x0C, 8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x10, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x14, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x18, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x1C, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x20, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x24, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x28, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x2C, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x30, 8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x34, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x38, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78CD8) + 0x3C, 8.0);
        platform::write_u8(crate::platform::rel(W96_FLAG_80B78CD0), 1);
    }
    let side = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5c9() as usize;
    let row = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5c8() as usize;
    let corner = crate::platform::rel(W96_TBL_80B78CD8) + row * 0x20 + side * 8;
    let mut x = crate::game::layouts::DBaseActor::at(this as usize).pos().x()
        + read_f32(crate::platform::rel(W96_TBL_80B78CB0) + side * 8)
        + read_f32(corner);
    let mut y = crate::game::layouts::DBaseActor::at(this as usize).pos().y()
        + read_f32(crate::platform::rel(W96_TBL_80B78CB0) + side * 8 + 4)
        + read_f32(corner + 4);
    let step_x = read_f32(corner) * 0.03125;
    let step_y = read_f32(corner + 4) * 0.03125;
    let mut dst = this + 0x5EC;
    for _ in 0..4 {
        for _ in 0..16 {
            write_f32(dst, x);
            write_f32(dst + 4, y);
            dst += 8;
            x -= step_x;
            y -= step_y;
        }
    }
}

/// Derives the actor's heading from the two ends of its trail.
///
/// Lane 0 of `0x80B31FF8` is record `0`, lane 1 is record `63`, so the function
/// measures head minus tail (or tail minus head, per `+0x5CA`), mirrors the x
/// difference for the `+0x348` side, and stores the `0x801611C0` result in
/// `+0x100`.
///
/// # Original
/// - Ghidra: `FUN_80b10f80` at `0x80B10F80` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b10f80_FUN_80b10f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x100` angle halfword.
///
/// # Safety
/// Both trail records must be inside `+0x5EC..+0x7EB`.
///
/// # Confidence
/// medium - the record selection, the negation and the store are literal; the
/// `0x801611C0` role is inferred from the atan-shaped argument order.
pub unsafe fn fn_80b10f80(this: usize) {
    let lane = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5ca() as usize;
    let other = (lane ^ 1) & 0xFF;
    // observed: `lwzx` from the word table at `0x80B31FF8` (`W96_TRAIL_LANE`)
    // by `lane * 4`, unchecked, then `<< 3` and a 32-bit `add`.
    let lane_word = |n: usize| platform::read_u32(crate::platform::rel(0x80B3_1FF8usize) + n * 4);
    let head = (this as u32).wrapping_add(lane_word(lane) << 3) as usize;
    let tail = (this as u32).wrapping_add(lane_word(other) << 3) as usize;
    let mut delta_x = read_f32(head + 0x5EC) - read_f32(tail + 0x5EC);
    if crate::game::layouts::DActor::at(this as usize).facing() != 0 {
        delta_x = -delta_x;
    }
    let delta_y = read_f32(head + 0x5F0) - read_f32(tail + 0x5F0);
    let angle = call2_f64_f64(W96_FN_801611C0, -delta_y as f64, delta_x as f64);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle as u16) as i16);
}

/// Stores the eight-unit tangent vector of the heading into `+0x164`/`+0x168`.
///
/// The angle is `+0x100 + 0x4000`, so the result is perpendicular to the
/// heading; the `+0x348` side byte mirrors the x component.
///
/// # Original
/// - Ghidra: `FUN_80b11020` at `0x80B11020` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11020_FUN_80b11020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x164` and `+0x168`.
///
/// # Safety
/// The trig helpers must be callable.
///
/// # Confidence
/// medium - both stores and the constants are literal; the sine/cosine roles
/// are inferred from the perpendicular use.
pub unsafe fn fn_80b11020(this: usize) {
    // `sth` then `psq_l ..,1,3`: the halfword is widened unsigned.
    let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().x().wrapping_add(0x4000) as u16) as f32 * W96_ANGLE_UNIT;
    let sine = call1_f64_ret_f64(W96_FN_80237C40, angle as f64) as f32;
    let cosine = call1_f64_ret_f64(W96_FN_80237BD0, angle as f64) as f32;
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(-8.0 * sine);
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(8.0 * cosine);
    } else {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(8.0 * sine);
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(8.0 * cosine);
    }
}

/// Chooses the next trail direction by probing both sides of the current one.
///
/// The `+0x5C8` row picks a `Ã‚±1` step from the two signed bytes at
/// `0x80B32040`, negated when `+0x5CA` says the trail is driven from its tail.
/// The body probes the current side of the head record, then the opposite
/// side, and advances or retreats the `+0x5C9` byte by that step; when the byte
/// changes it reloads `+0xE8`/`+0xEC` from `0x80B78AB8`. The straight-ahead
/// point is written to the two-float output.
///
/// # Original
/// - Ghidra: `FUN_80b110f0` at `0x80B110F0` (524 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b110f0_FUN_80b110f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The image reads the pair from
///   the incoming `r3`/`r4` (`mr r26,r3`, `mr r27,r4`): **`r3` is the output
///   buffer and `r4` the actor** (every field is read from `r27`, and the two
///   results are stored through `r26`). The caller `0x80B11CF0` passes
///   `addi r3,r1,16` and `mr r4,r30` at `0x80B11DFC`/`0x80B11E00` (call at
///   `0x80B11E04`).
///
/// # Arguments
/// * `out` - two-float output; `r3` at the entry.
/// * `this` - the trail actor; `r4` at the entry.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x5C9`, `+0xE8` and `+0xEC`, and writes the two output floats.
///
/// # Safety
/// `out` must address two writable floats and both trail-end records must be
/// readable.
///
/// # Confidence
/// medium - the probe sequence and every table index are literal.
pub unsafe fn fn_80b110f0(out: usize, this: usize) {
    if platform::read_u8(crate::platform::rel(W96_FLAG_80B78D18)) == 0 {
        write_f32(crate::platform::rel(W96_TBL_80B78D20), 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D20) + 0x04, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D20) + 0x08, 8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D20) + 0x0C, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D20) + 0x10, 0.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D20) + 0x14, 8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D20) + 0x18, -8.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D20) + 0x1C, 0.0);
        platform::write_u8(crate::platform::rel(W96_FLAG_80B78D18), 1);
    }
    let lane = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5ca() as usize;
    // observed: `lwzx r28,r3,r0` - a word table at `0x80B32040` indexed by
    // `+0x5C8 * 4` (negated with `neg` when the lane is set).
    let mut step = platform::read_i32(
        crate::platform::rel(W96_TBL_80B32040) + crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5c8() as usize * 4,
    );
    if lane != 0 {
        step = step.wrapping_neg();
    }
    // observed: `lwzx` from `0x80B31FF8` (`W96_TRAIL_LANE`) by `lane * 4`,
    // unchecked, then `<< 3`.
    let entry = (platform::read_u32(crate::platform::rel(0x80B3_1FF8usize) + lane * 4) << 3) as usize;
    let base_x = crate::game::layouts::DBaseActor::at(this as usize).speed().x() + read_f32(this + 0x5EC + entry);
    let base_y = crate::game::layouts::DBaseActor::at(this as usize).speed().y() + read_f32(this + 0x5F0 + entry);
    let mut side = crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5c9() as i32;
    let before = side;
    let mask = call3_f64_f64(
        W96_FN_80070BA0,
        (base_x + read_f32(crate::platform::rel(W96_TBL_80B78D20) + side as usize * 8)) as f64,
        (base_y + read_f32(crate::platform::rel(W96_TBL_80B78D20) + side as usize * 8 + 4)) as f64,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    );
    if (mask & 0x803D) == 0 {
        side = (side + step) & 3;
    } else {
        let mask = call3_f64_f64(
            W96_FN_80070BA0,
            (base_x - read_f32(crate::platform::rel(W96_TBL_80B78D20) + side as usize * 8)) as f64,
            (base_y - read_f32(crate::platform::rel(W96_TBL_80B78D20) + side as usize * 8 + 4)) as f64,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
        );
        if (mask & 0x3D) != 0 {
            side = (side - step) & 3;
        }
    }
    if side != before {
        crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5c9(side as u8);
        w96_store_side(this, side as u8);
    }
    write_f32(out, crate::game::layouts::DBaseActor::at(this as usize).speed().x() + read_f32(this + 0x5EC + entry));
    write_f32(out + 4, crate::game::layouts::DBaseActor::at(this as usize).speed().y() + read_f32(this + 0x5F0 + entry));
}

/// Pushes one trail record at the end selected by `+0x5CA`.
///
/// `+0x5CA` is the same byte that selects the head record in
/// [`fn_80b10f80`], so the new point always lands at the "current" end of the
/// fifo: front for lane 0, back for lane 1.
///
/// # Original
/// - Ghidra: `FUN_80b11300` at `0x80B11300` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11300_FUN_80b11300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `source` - two floats to insert.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Shifts the 64-record trail and writes one record, through
/// [`fn_80b11360`] or [`fn_80b11480`].
///
/// # Safety
/// `source` must address two readable floats.
///
/// # Confidence
/// high - the dispatch byte and both callees are literal.
pub unsafe fn fn_80b11300(this: usize, source: usize) {
    let pair = crate::platform::GuestLocal::new( [platform::read_u32(source), platform::read_u32(source + 4)]);
    if crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5ca() == 0 {
        fn_80b11360(this, pair.as_ptr() as usize);
    } else {
        fn_80b11480(this, pair.as_ptr() as usize);
    }
}

/// Inserts one record at the front of the 64-record trail and shifts the rest
/// toward the back.
///
/// The copy runs from record 62 down to record 0 (`0x5F4 <- 0x5EC`), which is
/// the overlapping-safe direction for a destination eight bytes higher.
///
/// # Original
/// - Ghidra: `FUN_80b11360` at `0x80B11360` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11360_FUN_80b11360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `source` - the record to insert, two words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5F4..+0x7EB` and then `+0x5EC`/`+0x5F0`.
///
/// # Safety
/// The actor must own `+0x5EC..+0x7EB`; `source` must be readable.
///
/// # Confidence
/// high - the descending 126-word copy and the final pair are literal.
pub unsafe fn fn_80b11360(this: usize, source: usize) {
    for index in (0..126usize).rev() {
        let word = platform::read_u32(this + 0x5EC + index * 4);
        platform::write_u32(this + 0x5F4 + index * 4, word);
    }
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5ec(platform::read_u32(source));
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5f0(platform::read_u32(source + 4));
}

/// Inserts one record at the back of the 64-record trail and drops the front
/// record.
///
/// The copy runs from record 1 up to record 63 (`0x5EC <- 0x5F4`), which is the
/// overlapping-safe direction for a destination eight bytes lower.
///
/// # Original
/// - Ghidra: `FUN_80b11480` at `0x80B11480` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11480_FUN_80b11480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `source` - the record to insert, two words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC..+0x7E3` and then `+0x7E4`/`+0x7E8`.
///
/// # Safety
/// The actor must own `+0x5EC..+0x7EB`; `source` must be readable.
///
/// # Confidence
/// high - the ascending 126-word copy and the final pair are literal.
pub unsafe fn fn_80b11480(this: usize, source: usize) {
    for index in 0..126usize {
        let word = platform::read_u32(this + 0x5F4 + index * 4);
        platform::write_u32(this + 0x5EC + index * 4, word);
    }
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_7e4(platform::read_u32(source));
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_7e8(platform::read_u32(source + 4));
}

/// Rebuilds the oriented bounding box at `+0x5D0..+0x5E4` from four rotated
/// corner offsets.
///
/// The lazy table at `0x80B78D48` holds the corners `(-10, 18)`, `(10, 18)`,
/// `(-10, -2)` and `(10, -2)`. Each corner is rotated by `+0x100` (negated when
/// `+0x348` is not `1`), the eight rotated components are reduced to their
/// minima and maxima, and the body stores the centre, the two extents and the
/// constant `32.0`.
///
/// # Original
/// - Ghidra: `FUN_80b11780` at `0x80B11780` (680 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11780_FUN_80b11780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5D0`, `+0x5D4`, `+0x5D8`, `+0x5DC`, `+0x5E0` and `+0x5E4`.
///
/// # Safety
/// The trig helpers must be callable and the lazy table writable.
///
/// # Confidence
/// high - the eight products, the reduction chain and all six stores are
/// literal; only the sine/cosine naming is inferred.
pub unsafe fn fn_80b11780(this: usize) {
    if platform::read_u8(crate::platform::rel(W96_FLAG_80B78D40)) == 0 {
        write_f32(crate::platform::rel(W96_TBL_80B78D48), -10.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x04, 18.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x08, 10.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x0C, 18.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x10, -10.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x14, -2.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x18, 10.0);
        write_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x1C, -2.0);
        platform::write_u8(crate::platform::rel(W96_FLAG_80B78D40), 1);
    }
    let angle = if crate::game::layouts::DActor::at(this as usize).facing() == 1 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().x()
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).angle().x().wrapping_neg()
    };
    // `sth r30` then `psq_l ..,1,3`: the halfword is widened unsigned.
    let sine = call1_f64_ret_f64(W96_FN_80237C40, ((angle as u16) as f32 * W96_ANGLE_UNIT) as f64) as f32;
    let cosine =
        call1_f64_ret_f64(W96_FN_80237BD0, ((angle as u16) as f32 * W96_ANGLE_UNIT) as f64) as f32;
    let corner_0x = read_f32(crate::platform::rel(W96_TBL_80B78D48));
    let corner_0y = read_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x04);
    let corner_1x = read_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x08);
    let corner_1y = read_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x0C);
    let corner_2x = read_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x10);
    let corner_2y = read_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x14);
    let corner_3x = read_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x18);
    let corner_3y = read_f32(crate::platform::rel(W96_TBL_80B78D48) + 0x1C);
    let x_1 = sine * corner_1x - cosine * corner_1y;
    let y_1 = cosine * corner_0x + sine * corner_0y;
    let x_0 = sine * corner_0x - cosine * corner_0y;
    let y_0 = cosine * corner_1x + sine * corner_1y;
    let x_2 = sine * corner_2x - cosine * corner_2y;
    let y_2 = cosine * corner_2x + sine * corner_2y;
    let x_3 = sine * corner_3x - cosine * corner_3y;
    let y_3 = cosine * corner_3x + sine * corner_3y;
    let mut max_x = x_0;
    if max_x < x_1 {
        max_x = x_1;
    }
    if max_x < x_2 {
        max_x = x_2;
    }
    if max_x < x_3 {
        max_x = x_3;
    }
    let mut min_x = x_0;
    if x_1 < min_x {
        min_x = x_1;
    }
    if x_2 < min_x {
        min_x = x_2;
    }
    if x_3 < min_x {
        min_x = x_3;
    }
    let mut max_y = y_0;
    if max_y < y_1 {
        max_y = y_1;
    }
    if max_y < y_2 {
        max_y = y_2;
    }
    if max_y < y_3 {
        max_y = y_3;
    }
    let mut min_y = y_0;
    if y_1 < min_y {
        min_y = y_1;
    }
    if y_2 < min_y {
        min_y = y_2;
    }
    if y_3 < min_y {
        min_y = y_3;
    }
    let centre_x = 0.5 * (max_x + min_x);
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5d8(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5d4(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + min_y);
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5d0(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + centre_x);
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5dc(max_x - min_x);
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5e0(max_y - min_y);
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5e4(32.0);
}

/// Returns the `+0x394` float of the first actor of kind `0x79`, or `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80b11a30` at `0x80B11A30` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11a30_FUN_80b11a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The word at `+0x394` of the first kind-`0x79` actor, or `0.0` when there is
/// none. The export prints a `double` return because the value is widened on
/// the way out.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80162D50` must be callable.
///
/// # Confidence
/// high - the lookup, the fallback and the load are literal.
pub unsafe fn fn_80b11a30() -> f32 {
    let actor = call2(W96_FN_80162D50, 0x79, 0) as usize;
    if actor != 0 {
        read_f32(actor + 0x394)
    } else {
        0.0
    }
}

/// Hit reaction: reports the contact, snaps the actor to the box centre, plays
/// the `0x17B` sound and enters the `DieBreak` state.
///
/// The `+0x5CB` byte and the `+0xE8` velocity come from the signed byte at
/// `0x8042C1A0` indexed by whether the other actor is to the right; `+0xEC`
/// is `3.0`. The box is refreshed first through [`fn_80b11780`], and the snap
/// position is `+0x5D0`, `+0x5D4 + 0.5 * +0x5E0`, `5500.0`.
///
/// # Original
/// - Ghidra: `FUN_80b11a70` at `0x80B11A70` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b11a70_FUN_80b11a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the trail actor.
/// * `other` - the actor that hit it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reports damage, rewrites the position and velocity, plays a sound and
/// enters a state.
///
/// # Safety
/// `0x8042CC8C` and `0x80429D5C` must be valid, and the sound call must accept
/// the converted position.
///
/// # Confidence
/// medium - every store and constant is literal; the sound call's four
/// arguments are read literally but their roles are inferred.
pub unsafe fn fn_80b11a70(this: usize, other: usize) {
    let behind = read_f32(other + 0xAC) <= crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    w90_call6_f64x2(
        W96_FN_800E20A0,
        24.0,
        read_f32(W96_DATA_8042CC8C) as f64,
        platform::read_u32(W96_DATA_8042A050),
        this as u32,
        1,
        0,
    );
    platform::in_frame(crate::platform::rel(0x80B1_1780u32), || fn_80b11780(this));
    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5d0(),
        crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5d4() + 0.5 * crate::game::layouts::DaEnTogeMet::at(this as usize).unk_5e0(),
        5500.0f32,
    ]);
    call2(
        W96_FN_800954D0,
        this as u32,
        position.as_ptr() as u32,
    );
    let sound = platform::read_u32(W96_DATA_80429D5C);
    let mut vector = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        W96_FN_8006A4B0,
        vector.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        W96_FN_80197F00,
        sound,
        0x17B,
        vector.as_mut_ptr() as u32,
        0,
    );
    let side = if behind { 0u8 } else { 1u8 };
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_5cb(side);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(platform::read_u8(W96_DATA_8042C1A0 + side as usize) as i8 as f32);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(3.0);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(0.0);
    crate::game::layouts::DActor::at(this as usize).set_unk_390(true);
    switch_state(this, crate::platform::rel(W96_NAME_80B78BA8));
    invoke_slot(this + 0x394, 0x1C);
}

/// Allocates and constructs the `0x7F8`-byte `met_toge` actor.
///
/// The class vtable is `0x80B68BF8`. After the shared `+0x524`/`+0x540`/
/// `+0x544`/`+0x584` chain the body builds the `+0x5BC` holder, clears the
/// `+0x5CA` byte and hands `+0x5EC` to `0x802DC9A0` with the `0x80A2FC30`
/// table, the `0x80A00240` callback, `8` slots of `0x40` bytes.
///
/// # Original
/// - Ghidra: `FUN_80b0fd70` at `0x80B0FD70` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fd70_FUN_80b0fd70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x7F8` bytes and writes `+0x60`, `+0x540`, `+0x584`, `+0x5CA`
/// and the `+0x5EC` pool header.
///
/// # Safety
/// The allocator, the three holder constructors and the pool builder must be
/// callable.
///
/// # Confidence
/// high - the size, the vtable, the pool parameters and every call are
/// literal.
pub unsafe fn da_en_toge_met_c_class_init() -> usize {
    let object = call1(FN_801628C0, 0x7F8) as usize;
    if object != 0 {
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(EN115_VT_80B68BF8));
        call1(FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(FN_80169CD0, (object + 0x544) as u32);
        call1(FN_80168D10, (object + 0x584) as u32);
        platform::write_u32(object + 0x584, crate::platform::rel(EN115_VT_80B330E0));
        call1(FN_8016A2F0, (object + 0x5BC) as u32);
        platform::write_u8(object + 0x5CA, 0);
        call5(
            FN_802DC9A0,
            (object + 0x5EC) as u32,
            crate::platform::rel(EN115_DAT_80A2FC30) as u32,
            crate::platform::rel(EN115_FN_80A00240) as u32,
            8,
            0x40,
        );
    }
    object
}

/// Binds `g3d/met_toge.brres` and the `met_toge_shell` node.
///
/// The loader `0x800DF180` opens the archive at `0x8042A038 + 4`; the model
/// handle goes to `+0x540`, the `met_toge` node to `+0x544` and the
/// `met_toge_shell` node to `+0x5BC`. The clip pair is attached to the
/// animator at `+0x584`.
///
/// # Original
/// - Ghidra: `FUN_80b0ff50` at `0x80B0FF50` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ff50_FUN_80b0ff50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `met_toge` actor.
///
/// # Side effects
/// Loads the archive and writes `+0x540`, `+0x544`, `+0x584` and `+0x5BC`.
///
/// # Safety
/// `this` must be the freshly constructed object.
///
/// # Confidence
/// high - both node names, the archive name, the loader and the clip pair are
/// literal.
pub unsafe fn fn_80b0ff50(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN115_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        platform::read_u32(EN115_DAT_8042A038) + 4,
        crate::platform::rel(EN115_STR_80B68BD0) as u32,
        crate::platform::rel(EN115_STR_80B68BBC) as u32,
    );
    crate::game::layouts::DaEnTogeMet::at(this as usize).set_unk_540(model);
    let node = call2(FN_80239E30, (this + 0x540) as u32, crate::platform::rel(EN115_STR_80B68BD0) as u32);
    let mut nodes = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80169D90,
        (this + 0x544) as u32,
        nodes.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (this + 0x544) as u32);

    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN115_STR_80B68BDC) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    let mut pair = crate::platform::GuestLocal::new( [node, clip]);
    call5(
        FN_801650D0,
        (this + 0x584) as u32,
        pair.as_mut_ptr() as u32,
        clip_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
    );
    let shell = call2(
        FN_80239E30,
        (this + 0x540) as u32,
        crate::platform::rel(EN115_STR_80B68BE4) as u32,
    );
    let mut shell_word = crate::platform::GuestLocal::new( [shell]);
    call6(
        FN_8016A3A0,
        (this + 0x5BC) as u32,
        shell_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (this + 0x5BC) as u32);
    call1(FN_800690E0, (this + 0x524) as u32);
}

// --- 130b.11 `0x80B115A0` yaw-pitch-yaw spawn matrix ------------------------

/// Builds this actor's spawn matrix and submits one render item.
///
/// The matrix starts as a translation to `+0xAC..+0xB4`, then receives the
/// side-relative yaw, the pitch, the inverse side yaw and the roll as four
/// in-place concats, so the net orientation is
/// `Ry(table[side]) * Rx(pitch) * Ry(yaw - table[side])`. A second matrix
/// translates by `(0.0, 10.0, 0.0)` and is concatenated in; the resulting
/// translation column is copied out, the y is dropped by `11.0`, and the point
/// plus a `1.15` scale triple is handed to `0x800B8700` on `+0x484`.
///
/// # Original
/// - Ghidra: `FUN_80b115a0` at `0x80B115A0` (480 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b115a0_FUN_80b115a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` position, `+0x100`/`+0x102`/`+0x104`
///   pitch/yaw/roll, `+0x348` side, `+0x484` render-item builder.
///
/// # Returns
/// The flag returned by `0x800B8700`.
///
/// # Side effects
/// Builds two matrices and a 60-byte descriptor, then destroys the descriptor
/// through `0x802DCA98`.
///
/// # Safety
/// `this` and the render-item builder must be live.
///
/// # Confidence
/// high - all six rotation operands, the three vectors, the `1.15` triple and
/// the `0x3C` temporary stride are literal; the rotation order is preserved.
pub unsafe fn fn_80b115a0(this: usize) -> u32 {
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        0x801C_0BD0,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() as f64,
        crate::game::layouts::DBaseActor::at(this as usize).pos().z() as f64,
        matrix.as_mut_ptr() as u32,
    );

    let yaw = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16), 0]);
    call2(0x8016_EDD0, matrix.as_mut_ptr() as u32, yaw.as_ptr() as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let side_yaw = read_i16(crate::platform::rel(0x80B3_1FF0) + side * 2);
    let relative = crate::platform::GuestLocal::new( [crate::game::layouts::DBaseActor::at(this as usize).angle().y().wrapping_sub(side_yaw) as u16, 0]);
    call2(0x8016_EDD0, matrix.as_mut_ptr() as u32, relative.as_ptr() as u32);

    let pitch = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16), 0]);
    call2(0x8016_ECB0, matrix.as_mut_ptr() as u32, pitch.as_ptr() as u32);

    let inverse = crate::platform::GuestLocal::new( [side_yaw.wrapping_sub(crate::game::layouts::DBaseActor::at(this as usize).angle().y()) as u16, 0]);
    call2(0x8016_EDD0, matrix.as_mut_ptr() as u32, inverse.as_ptr() as u32);

    let roll = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16), 0]);
    call2(0x8016_EEF0, matrix.as_mut_ptr() as u32, roll.as_ptr() as u32);

    let mut lift = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        0x801C_0BD0,
        read_f32(crate::platform::rel(0x80B3_2008)) as f64,
        read_f32(crate::platform::rel(0x80B3_2048)) as f64,
        read_f32(crate::platform::rel(0x80B3_2008)) as f64,
        lift.as_mut_ptr() as u32,
    );
    call3(
        0x801C_0540,
        matrix.as_ptr() as u32,
        lift.as_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );

    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        0x8016_F130,
        matrix.as_ptr() as u32,
        point.as_mut_ptr() as u32,
    );
    let base = point.as_mut_ptr() as usize;
    write_f32(base + 4, read_f32(base + 4) - read_f32(crate::platform::rel(0x80B3_204C)));

    let mut descriptor = crate::platform::GuestLocal::new( [0u32; 15]);
    let desc = descriptor.as_mut_ptr() as usize;
    platform::write_u32(desc, 0);
    platform::write_u32(desc + 4, point[0]);
    platform::write_u32(desc + 8, platform::read_u32(base + 4));
    platform::write_u32(desc + 0x0C, point[2]);
    let scale = platform::read_u32(crate::platform::rel(0x80B3_2050));
    descriptor[4] = scale;
    descriptor[5] = scale;
    descriptor[6] = scale;
    for entry in descriptor.iter_mut().skip(7) {
        *entry = 0;
    }

    let result = call3(0x800B_8700, (this + 0x484) as u32, desc as u32, 1);
    call4(0x802D_CA98, desc as u32, crate::platform::rel(0x80A0_B5A0), 0x3C, 1);
    result
}
