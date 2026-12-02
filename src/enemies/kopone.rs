//! `daEnKopone_c`: 13 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main per-frame handler of the `Wm_en_burst_water` actor.
///
/// # Original
/// - Ghidra: `FUN_80ab2050` at `0x80AB2050` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2050_FUN_80ab2050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Side effects
/// Runs the base per-frame step `0x800955F0`, recentres the `+0x100` heading
/// toward `0` at rate `0x200`, dispatches `0x80B75010` when the actor has
/// passed its X limit, asks the owner object at `+0x394` whether the actor is
/// still relevant (dispatch `0x80B75050` when it is not), then runs
/// [`fn_80ab1df0`] and the `0x40`-frame countdown.
///
/// # Safety
/// `this` must be live, and the two holder vtable chains (`+0x394` and
/// `+0x544`) must be valid.
///
/// # Confidence
/// medium - every call and offset is literal; the `result == 0` test is the
/// export's `(-result | result) >> 31 == 0`, and the roles of the two
/// dispatched state records come from their use as virtual-call arguments.
pub unsafe fn fn_80ab2050(this: usize) {
    call1(FN_800955F0, this as u32);
    if platform::in_frame(crate::platform::rel(0x80AB_1EC0u32), || fn_80ab1ec0(this)) != 0 {
        return;
    }
    let mut heading = crate::platform::GuestLocal::new( (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16);
    call3(FN_8015F4F0, ((heading.as_mut_ptr() as *mut i16)) as u32, 0, 0x200);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((*heading as u16) as i16);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let dispatch = platform::read_u32(vtable + 0xD4) as usize;
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        if read_f32(this + 0x890) + read_f32(this + 0x980) < crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
            call2(dispatch, this as u32, crate::platform::rel(EN86_DAT_80B75010) as u32);
        }
    } else if crate::game::layouts::DBaseActor::at(this as usize).pos().x() < read_f32(this + 0x890) + read_f32(this + 0x97C) {
        call2(dispatch, this as u32, crate::platform::rel(EN86_DAT_80B75010) as u32);
    }
    let outer = this + 0x394;
    let outer_vtable = platform::read_u32(outer) as usize;
    let getter = platform::read_u32(outer_vtable + 0x28) as usize;
    let owner = call1(getter, outer as u32) as usize;
    let owner_vtable = platform::read_u32(owner) as usize;
    let query = platform::read_u32(owner_vtable + 0x14) as usize;
    let result = call2(query, owner as u32, crate::platform::rel(EN86_DAT_80B75010) as u32);
    if result == 0 && platform::in_frame(crate::platform::rel(0x80AB_1B10u32), || fn_80ab1b10(this)) != 0 {
        call2(dispatch, this as u32, crate::platform::rel(EN86_DAT_80B75050) as u32);
    }
    fn_80ab1df0(this);
    call1(crate::platform::rel(EN86_FN_80AB1830), this as u32);
}

/// Variant-1 entry point of the `Wm_en_burst_water` actor.
///
/// # Original
/// - Ghidra: `FUN_80ab2280` at `0x80AB2280` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2280_FUN_80ab2280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Side effects
/// Rebinds the variant clip through `0x80AB1780` with blend rate `1.0` and
/// arms the `0x28`-frame timer at `+0x998`.
///
/// # Safety
/// `this` and its model holder must be valid.
///
/// # Confidence
/// medium - the variant index, the blend rate and the timer are literal; the
/// callee itself is not translated (its export carries GQR artefacts).
pub unsafe fn fn_80ab2280(this: usize) {
    call3_f64(
        crate::platform::rel(EN86_FN_80AB1780),
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FAF0)) as f64,
        this as u32,
        1,
    );
    platform::write_u16(this + 0x998, 0x28);
}

/// Variant-2 entry point of the `Wm_en_burst_water` actor.
///
/// # Original
/// - Ghidra: `FUN_80ab23f0` at `0x80AB23F0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab23f0_FUN_80ab23f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Side effects
/// Rebinds the variant clip through `0x80AB1780` with blend rate `1.0`, stores
/// `2.0` at `+0x958`, `1` at `+0x994` and arms the `10`-frame timer at
/// `+0x998`.
///
/// # Safety
/// `this` and its model holder must be valid.
///
/// # Confidence
/// medium - the three stores and the variant index are literal; the `+0x958`
/// and `+0x994` roles are inferred from [`fn_80ab3e00`]'s consumers.
pub unsafe fn fn_80ab23f0(this: usize) {
    call3_f64(
        crate::platform::rel(EN86_FN_80AB1780),
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FAF0)) as f64,
        this as u32,
        2,
    );
    write_f32(this + 0x958, read_f32(crate::platform::rel(EN86_FLOAT_80B54BA4)));
    platform::write_u32(this + 0x994, 1);
    platform::write_u16(this + 0x998, 10);
}

/// Per-frame step of `Wm_en_burst_water`: timer, rate ramp, sound and holder
/// updates.
///
/// # Original
/// - Ghidra: `FUN_80ab2460` at `0x80AB2460` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2460_FUN_80ab2460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the water-burst actor; `+0x998` is the `u16` frame timer,
///   `+0x8B4/+0x8B8` the two cached displacement floats, `+0x958` the rate,
///   `+0xE8..+0xF0` the velocity, `+0x73C`/`+0x794` the two effect holders,
///   `+0x988` the second-holder gate and `+0xAC` the position.
///
/// # Side effects
/// Decrements the timer, may dispatch the hidden state at `+0x60` slot `+0xD4`,
/// normalises the displacement, ramps the rate down to `1.2`, writes the
/// velocity, runs the base update with `(0, vy, vx)`, and on the active path
/// emits sound cue `0x208`, the two holder slot-`0x14` calls, the angle sweep
/// and the `0x40`-frame countdown.
///
/// # Safety
/// The actor, its `+0x60` vtable, both holders and the sound manager at
/// `0x80429D5C` must be live.
///
/// # Confidence
/// high - every field, constant and call is literal in the export; the `f1`
/// operand of `0x8006CD40` is the literal `0.0` (not `v[2]*rate`).
pub unsafe fn fn_80ab2460(this: usize) {
    // 0x80AB247C: tick the `u16` frame timer.
    if platform::read_u16(this + 0x998) != 0 {
        platform::write_u16(this + 0x998, platform::read_u16(this + 0x998) - 1);
    }

    // 0x80AB2498: the expired timer gates the hidden-state path.
    if platform::read_u16(this + 0x998) == 0 && call1(crate::platform::rel(W131_FN_80AB1CE0), this as u32) == 0 {
        w130_state_call(this, crate::platform::rel(W131_TOKEN_80B750D0));
        return;
    }

    // 0x80AB24CC: three-float direction from the two cached displacements.
    let mut direction = crate::platform::GuestLocal::new( [
        platform::read_u32(this + 0x8B4),
        platform::read_u32(this + 0x8B8),
        platform::read_u32(crate::platform::rel(W131_DAT_80B2FAE4)),
    ]);
    call1(W131_FN_80170A00, direction.as_mut_ptr() as u32);

    // 0x80AB24F0: decrement the rate and clamp it to the floor.
    let mut rate = read_f32(this + 0x958) - read_f32(crate::platform::rel(W131_DAT_80B54BB0));
    write_f32(this + 0x958, rate);
    if rate <= read_f32(crate::platform::rel(W131_DAT_80B54BA8)) {
        rate = read_f32(crate::platform::rel(W131_DAT_80B54BA8));
        write_f32(this + 0x958, rate);
    }

    // 0x80AB251C: scale the unit vector; the z slot is a literal zero.
    let vx = f32::from_bits(direction[0]) * rate;
    let vy = f32::from_bits(direction[1]) * rate;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(vx);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(vy);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W131_DAT_80B2FAE4)));

    // 0x80AB255C: note the argument order - `f1` is the zero z slot.
    call4_f64_f64_f64(
        W131_FN_8006CD40,
        read_f32(crate::platform::rel(W131_DAT_80B2FAE4)) as f64,
        vy as f64,
        vx as f64,
        this as u32,
    );

    if call1(crate::platform::rel(W131_FN_80AB1EC0), this as u32) != 0 {
        return;
    }

    // 0x80AB2580: height clamp only while the timer still runs.
    if platform::read_u16(this + 0x998) != 0 {
        call1(crate::platform::rel(W131_FN_80AB1CA0), this as u32);
    }

    // 0x80AB2598: sound position record and cue `0x208`.
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(
        W131_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call5(
        W131_FN_80198660,
        platform::read_u32(W131_PTR_80429D5C),
        0x208,
        platform::read_u32(this),
        position.as_ptr() as u32,
        0,
    );

    call1(crate::platform::rel(W131_FN_80AB1FA0), this as u32);

    // 0x80AB25CC: refresh both effect holders.
    w131_vt(this + 0x73C, 0x14);
    if platform::read_u32(this + 0x988) == 1 {
        w131_vt(this + 0x794, 0x14);
    }

    call1(crate::platform::rel(W131_FN_80AB1DF0), this as u32);
    call1(crate::platform::rel(W131_FN_80AB1830), this as u32);
}

/// Initialises the four-sample motion trail: four 12-byte position samples, two
/// `u`/`v`/`w` triplets and a four-word copy of the `u` values.
///
/// # Original
/// - Ghidra: `FUN_80ab2840` at `0x80AB2840` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2840_FUN_80ab2840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the trail owner; `+0xAC..+0xB4` is the current position, `+0x8CC`
///   the four samples, `+0x908`/`+0x968` the `u` copies with `v` at `+0x90C`
///   and `w` at `+0x910`, `+0x93E` the four three-halfword blocks, `+0x95C` the
///   sample rate, `+0x960`/`+0x978` the two ext seeds, `+0x988` the gate for the
///   last helper.
///
/// # Side effects
/// Writes 4 x 12 position bytes, 4 x 3 texture coordinates, 4 x 3 halfwords,
/// the two `+0x968` copies and the six scalar fields at `+0xF8`, `+0xEC`,
/// `+0x114`, `+0x978`, `+0x960` and `+0x95C`, then calls `0x8008C380`,
/// `0x80AB1A00` and, when `+0x988 == 1`, `0x80166340`.
///
/// # Safety
/// The actor and the two holders reached by the calls must be live.
///
/// # Confidence
/// high - the loop body, the four tables, the ext words and all three calls are
/// literal; only the `u`/`v`/`w` field *names* are inferred from the sibling
/// four-sample writers.
pub unsafe fn fn_80ab2840(this: usize) {
    let eight = read_f32(crate::platform::rel(W132_DAT_80B2FAE8));
    let zero = read_f32(crate::platform::rel(W132_DAT_80B2FAE4));

    for k in 0..4 {
        let mut sample = this + 0x8CC + k * 0x0C;
        let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
        let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
        let z = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();

        platform::write_u32(sample, x);
        // observed: the raw y is stored first, then overwritten by `y + 8.0`.
        write_f32(sample + 4, y);
        platform::write_u32(sample + 8, z);
        write_f32(sample + 4, y + eight);

        let u = read_f32(crate::platform::rel(W132_TABLE_80B2FB5C) + k * 4);
        let v = read_f32(crate::platform::rel(W132_TABLE_80B2FB74) + k * 4);
        sample = this + 0x908 + k * 0x0C;
        write_f32(sample, u);
        write_f32(this + 0x968 + k * 4, u);
        write_f32(sample + 4, v);
        write_f32(sample + 8, zero);

        platform::write_u16(this + 0x93E + k * 6, 0);
        platform::write_u16(this + 0x93E + k * 6 + 2, 0x4000);
        platform::write_u16(this + 0x93E + k * 6 + 4, 0);
    }

    // 0x80AB2940: the six scalar seeds, in the original store order.
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(W132_DAT_8042C1C0));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(W132_DAT_8042C1BC));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(W132_DAT_8042C1B8));
    write_f32(this + 0x978, read_f32(W132_DAT_8042C1C0));
    write_f32(this + 0x960, read_f32(W132_DAT_8042C1B8));
    write_f32(this + 0x95C, read_f32(crate::platform::rel(W132_DAT_80B2FB88)));

    call1(W132_FN_8008C380, (this + 0x148) as u32);
    call1(crate::platform::rel(W132_FN_80AB1A00), this as u32);
    if platform::read_u32(this + 0x988) == 1 {
        call3(W132_FN_80166340, (this + 0x794) as u32, 3, 0);
    }
}

/// Per-frame step of the `fishbone` actor: sound, aim test, two pad dispatches
/// and the chain tail.
///
/// # Original
/// - Ghidra: `FUN_80ab22d0` at `0x80AB22D0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab22d0_FUN_80ab22d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the fishbone actor; `+0x998` is a frame countdown, `+0x8B4` the
///   aim block, `+0x73C`/`+0x794` the two pad sub-objects and `+0x988` the pad
///   selector.
///
/// # Side effects
/// Decrements the countdown (never below zero), plays cue `519` at the actor
/// position, dispatches `+0xD4` with `0x80B75090` when the aim succeeds with a
/// zero timer, updates both pad sub-objects and runs the two chain tails.
///
/// # Safety
/// The sound system at `0x80429D5C`, the actor's class vtable and both pad
/// sub-objects must be live.
///
/// # Confidence
/// medium - every store, branch and call site is literal; the roles of the aim
/// block and the two pad sub-objects are inferred from the sibling chain steps.
pub unsafe fn fn_80ab22d0(this: usize) {
    // observed: a load/compare/store triple, not `addic.`.
    let timer = platform::read_u16(this + 0x998);
    if timer != 0 {
        platform::write_u16(this + 0x998, timer - 1);
    }

    call1(crate::platform::rel(W133_FN_80AB1B10), this as u32);

    let id = platform::read_u32(this);
    let system = platform::read_u32(W132_PTR_80429D5C);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(W132_FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call5(
        W133_FN_80198660,
        system,
        0x207,
        id,
        position.as_mut_ptr() as u32,
        0,
    );

    let angle = (platform::read_u16(crate::platform::rel(W133_DAT_80B54BBA)) as i16) as i32 as u32;
    let aimed = call3(crate::platform::rel(W133_FN_80AB1D60), this as u32, (this + 0x8B4) as u32, angle);
    if aimed != 0 && platform::read_u16(this + 0x998) == 0 {
        w130_state_call(this, crate::platform::rel(W133_TOKEN_80B75090));
    }

    call1(crate::platform::rel(W133_FN_80AB1900), this as u32);
    w131_vt(this + 0x73C, 0x14);
    if platform::read_u32(this + 0x988) == 1 {
        w131_vt(this + 0x794, 0x14);
    }
    call1(crate::platform::rel(W133_FN_80AB1DF0), this as u32);
    call1(crate::platform::rel(W133_FN_80AB1830), this as u32);
}

/// Resets two pad sub-objects and rebinds the `+0x704` model matrix.
///
/// # Original
/// - Ghidra: `FUN_80ab2620` at `0x80AB2620` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab2620_FUN_80ab2620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x73C` and `+0x794` are pad sub-objects.
///
/// # Side effects
/// Two `0x80166340(record, 3, 0)` stores, one conditional on `+0x988 == 1`,
/// then `0x80AB1780(1.0f, this, 1)` and `+0x104 = 0`.
///
/// # Safety
/// `this` and the two pad records must be live.
///
/// # Confidence
/// high - the `0x988` guard, both calls and both stores are literal.
pub unsafe fn fn_80ab2620(this: usize) {
    let _ = call3(W137_FN_80166340, (this + 0x73C) as u32, 3, 0);
    if platform::read_u32(this + 0x988) == 1 {
        let _ = call3(W137_FN_80166340, (this + 0x794) as u32, 3, 0);
    }
    let _ = call3_f64(
        crate::platform::rel(W137_FN_80AB1780),
        read_f32(crate::platform::rel(W137_DAT_80B2FAF0)) as f64,
        this as u32,
        1,
    );
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
}

// --- 126b.5 `0x80AB21D0` `daEnKopone_c` state step ---------------------------

/// Sends the contact message, republishes the yaw speed and runs the three
/// visible-actor sub-steps.
///
/// `fn_80ab1a10` probes the contact first; a non-zero answer dispatches the
/// `+0xD4` vtable slot with the `main.dol` record at `0x80B74FD0`. The yaw
/// speed `+0xE8` is then `0.3 * sin(heading)`, the orbit update
/// `0x800955F0` runs, and when the visibility query `fn_80ab1ec0` reports the
/// actor is on screen the three sub-steps `fn_80ab1890`, `fn_80ab1df0` and
/// `fn_80ab1830` follow.
///
/// # Original
/// - Ghidra: `FUN_80ab21d0` at `0x80AB21D0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab21d0_FUN_80ab21d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnKopone_c` actor; `+0x60` the vtable, `+0x102` the `s16`
///   yaw (read only), `+0x0E8` the yaw speed.
///
/// # Side effects
/// Writes `+0x0E8`; may call the `+0xD4` vtable slot with `0x80B74FD0`, plus
/// `0x800955F0`, `0x80AB1890`, `0x80AB1DF0` and `0x80AB1830`.
///
/// # Safety
/// The actor and its vtable must be live; `0x80B74FD0` is a `main.dol` record
/// the callee expects.
///
/// # Confidence
/// high - the probe gate, the `0.3` gain, the `0x80B74FD0` argument and the
/// three-way sub-step branch are literal; the `qr3` load is the pinned widen.
pub unsafe fn fn_80ab21d0(this: usize) {
    if platform::in_frame(crate::platform::rel(0x80AB_1A10u32), || fn_80ab1a10(this)) != 0 {
        let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W144_DAT_80B74FD0) as u32);
    }

    let yaw = crate::game::layouts::DBaseActor::at(this as usize).angle().y();
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W144_F32_80B54BA0))
            * w141_sin16((yaw as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2FB48))));

    let _ = call1(0x8009_55F0, this as u32);
    if platform::in_frame(crate::platform::rel(0x80AB_1EC0u32), || fn_80ab1ec0(this)) == 0 {
        fn_80ab1890(this);
        fn_80ab1df0(this);
        fn_80ab1830(this);
    }
}

// --- 131b.7 `0x80AB26A0` two-clause arrival gate into the dash state --------

/// Latches the dash state when the `+0x73C` element is in range *and* the
/// heading has arrived.
///
/// `+0x73C` (and `+0x794` when `+0x988 == 1`) is finalised, the `+0x73C`
/// element range test `0x80166320(..., 0)` contributes the first clause, and
/// [`w149_aim`] on the `+0x348`-selected direction word contributes the second.
/// With both clauses, `+0xE8` is latched to `+-0.3`, `+0xF4` copies it, `+0xEC`
/// is zeroed, the position is snapshotted into `+0x890..+0x898`, both holders
/// are committed, animation index `0` is rebound through `0x80AB1780` at rate
/// `8.0` and the state switches to `0x80B74FD0`.
///
/// # Original
/// - Ghidra: `FUN_80ab26a0` at `0x80AB26A0` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab26a0_FUN_80ab26a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy; `+0x100` heading, `+0x348` side byte,
///   `+0x73C`/`+0x794` element holders, `+0x988` variant flag, `+0x890` snapshot.
///
/// # Side effects
/// Two holder methods, one range test, the aim step, two holder commits, the
/// `+0x890..+0x898` snapshot and possibly a state dispatch.
///
/// # Safety
/// Both holders, their vtables and the `+0x73C` element table must be live.
///
/// # Confidence
/// high - the two clauses, the `+-0.3` latch, the three-word snapshot and the
/// `8.0` rebind are literal; `fn_80ab1d60`'s dropped return is recovered by
/// [`w149_aim`].
pub unsafe fn fn_80ab26a0(this: usize) {
    if platform::read_u32(this + 0x988) == 1 {
        let vtable = platform::read_u32(this + 0x794) as usize;
        call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x794) as u32);
    }
    let vtable = platform::read_u32(this + 0x73C) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x73C) as u32);

    let mut arrived: i32 = if call2(0x8016_6320, (this + 0x73C) as u32, 0) != 0 {
        1
    } else {
        0
    };
    fn_80ab1df0(this);

    let mut direction = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = direction.as_mut_ptr() as usize;
    platform::write_u32(
        base,
        platform::read_u32(crate::platform::rel(0x80B2_FB50) + crate::game::layouts::DActor::at(this as usize).facing() as usize * 4),
    );
    platform::write_u32(base + 4, platform::read_u32(crate::platform::rel(0x80B2_FAE4)));
    platform::write_u32(base + 8, platform::read_u32(crate::platform::rel(0x80B2_FAE4)));

    // observed: `bl 0x80AB1D60`; `w149_aim` is its body, so its calls run in
    // that function's frame.
    let rate = read_i16(crate::platform::rel(0x80B5_4BBA)) as i32;
    if crate::platform::in_frame(crate::platform::rel(0x80AB_1D60u32), || w149_aim(this, base, rate)) != 0 {
        arrived += 1;
    }
    platform::in_frame(crate::platform::rel(0x80AB_1900u32), || fn_80ab1900(this));

    if arrived == 2 {
        if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(0x80B5_4BA0)));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-read_f32(crate::platform::rel(0x80B5_4BA0)));
        }
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).speed().x().to_bits()));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_FAE4))));
        platform::write_u32(this + 0x890, crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
        platform::write_u32(this + 0x894, crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
        platform::write_u32(this + 0x898, crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
        call3(0x8016_6340, (this + 0x73C) as u32, 1, 0);
        if platform::read_u32(this + 0x988) == 1 {
            call3(0x8016_6340, (this + 0x794) as u32, 1, 0);
        }
        call3_f64(crate::platform::rel(0x80AB_1780), read_f32(crate::platform::rel(0x80B2_FAE8)) as f64, this as u32, 0);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(platform::read_u32(vtable + 0xD4) as usize, this as u32, crate::platform::rel(0x80B7_4FD0));
    }
    fn_80ab1830(this);
}

// --- 131b.10 `0x80AB29C0` 5-link chain integrator ---------------------------

/// Integrates the four moving links of the world-map chain.
///
/// For links `1..4` the link's yaw halfword at `+0x93E + (i-1)*6` advances by
/// `0x400` and its roll at `+0x940 + (i-1)*6` by `0x200`, then
/// [`fn_80ab1f70`] and [`fn_80ab1f10`] step the axis; a negative vertical
/// velocity clamps that link's target to `0.0` and the three position words at
/// `+0x8CC/+0x8D0/+0x8D4` integrate the `+0x908..+0x910` velocities. `+0x768`
/// is finalised next, and when `+0x988 == 1` so is `+0x794` and the `+0x9A0`
/// frame timer is decremented by `5.0` and clamped to `0`.
///
/// # Original
/// - Ghidra: `FUN_80ab29c0` at `0x80AB29C0` (376 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab29c0_FUN_80ab29c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain actor; `+0x8C0` link positions, `+0x900` velocities,
///   `+0x938` angle triples, `+0x964` per-axis targets, `+0x768`/`+0x794`
///   holders, `+0x988` variant flag, `+0x9A0` timer.
///
/// # Side effects
/// Advances every moving link and may finalise both holders.
///
/// # Safety
/// Both holders and their vtables must be valid; the link arrays must hold four
/// entries past their base.
///
/// # Confidence
/// high - the biased pointer bases are de-biased to `+0x8CC`, `+0x93E` and
/// `+0x968`, only the second and third halfword of each triple move, and the
/// timer is an exact `-5` with a `0` floor.
pub unsafe fn fn_80ab29c0(this: usize) {
    call1(0x8006_CDE0, this as u32);
    call1(0x8006_CD40, this as u32);

    let zero = read_f32(crate::platform::rel(0x80B2_FAE4));
    for axis in 1..5usize {
        let link = axis - 1;
        let yaw = read_i16(this + 0x93E + link * 6);
        platform::write_u16(this + 0x93E + link * 6, yaw.wrapping_add(0x400) as u16);
        let roll = read_i16(this + 0x940 + link * 6);
        platform::write_u16(this + 0x940 + link * 6, roll.wrapping_add(0x200) as u16);

        fn_80ab1f70(this, axis);
        fn_80ab1f10(this, axis);

        if read_f32(this + 0x90C + link * 0xC) < zero {
            write_f32(this + 0x968 + link * 4, zero);
        }
        for lane in 0..3usize {
            let target = this + 0x8CC + link * 0xC + lane * 4;
            write_f32(target, read_f32(target) + read_f32(this + 0x908 + link * 0xC + lane * 4));
        }
    }

    let vtable = platform::read_u32(this + 0x768) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x768) as u32);

    if platform::read_u32(this + 0x988) == 1 {
        let vtable = platform::read_u32(this + 0x794) as usize;
        call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x794) as u32);
        let timer = platform::read_u32(this + 0x9A0);
        if timer != 0 {
            // observed: the `2^52+2^31` fold then `fctiw`; the value is integral
            // so the truncating cast is exact.
            let next = (timer as f32 - read_f32(crate::platform::rel(0x80B5_4BB4))) as i32;
            platform::write_i32(this + 0x9A0, next);
            if next < 1 {
                platform::write_u32(this + 0x9A0, 0);
            }
        }
    }
}


/// Releases the actor: finalises the state object and, for a positive flag,
/// frees the allocation.
///
/// # Original
/// - Ghidra: `FUN_80ab3100` at `0x80AB3100` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3100_FUN_80ab3100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to release; zero is accepted.
/// - `free_flag`: positive values free the block through `0x802B9280`.
///
/// # Returns
/// `this`, so a caller can chain the release.
///
/// # Side effects
/// Calls the destructor `0x8015F800` and possibly the heap release.
///
/// # Safety
/// `this` must be a live instance of this class or zero.
///
/// # Confidence
/// high - both guards and both calls are literal; the comma operator in the
/// export means the destructor always runs before the flag test.
pub unsafe fn fn_80ab3100(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if free_flag > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// First `0x802DCBFC` deleting-destructor forwarder of the run.
///
/// # Original
/// - Ghidra: `FUN_80ab3220` at `0x80AB3220` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3220_FUN_80ab3220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: enclosing object (`param_1`).
/// - `state`: state record forwarded twice (`param_2`).
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand of `0x802DCBFC` is modelled by `interface_call`.
///
/// # Confidence
/// medium - the visible call is exact, the hidden operand is not.
pub unsafe fn fn_80ab3220(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as fn_80a6c810.
    interface_call(object as usize, state, 0x18);
}

/// Second `0x802DCBFC` deleting-destructor forwarder of the run.
///
/// # Original
/// - Ghidra: `FUN_80ab3250` at `0x80AB3250` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3250_FUN_80ab3250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: enclosing object.
/// - `state`: state record forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80ab3220`].
///
/// # Confidence
/// medium - byte-for-byte identical to [`fn_80ab3220`].
pub unsafe fn fn_80ab3250(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as fn_80a6c810.
    interface_call(object as usize, state, 0x24);
}
