//! `daEnKopone_c`: 38 functions.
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
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x18);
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
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x24);
}


/// Caches the actor's initial facing angle from the player's displacement.
///
/// The player returned by the spatial query `0x80064740` is accepted only when
/// `0x80056CF0` reports state `0x3A`. The displacement produced by
/// [`fn_80ab1a80`] must then point away from the actor (side `0`) or toward it
/// (side `1`), stay within `128.0` units and within `+-0x2000` of the
/// `0x801611C0` aim angle. On success the three displacement words are stored
/// at `+0x8B4..+0x8BC` and the player's character byte is copied into `+0x99C`.
///
/// # Original
/// - Ghidra: `FUN_80ab1b10` at `0x80AB1B10` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1b10_FUN_80ab1b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `Wm_en_burst_water` actor.
///
/// # Returns
/// `1` when a player passed every gate and the snapshot was stored, else `0`.
///
/// # Side effects
/// Writes `+0x8B4..+0x8BC` and `+0x99C`.
///
/// # Safety
/// `this` must be live; the player object returned by `0x80064740` must still
/// be valid when its character byte is read through vtable slot `+0x6C`.
///
/// # Confidence
/// medium - every gate and store is literal. The export prints the angle limit
/// as `(int)DAT_80b54bb8 ^ 0x80000000`; the REL bytes are `lha` of the signed
/// halfword `0x4000` followed by `oris r6,r6,0x8000` and the `1.5 * 2^52`
/// subtraction, i.e. the signed-int-to-double idiom, so the limit is
/// `16384 * 0.5 = 8192`. The field roles are inferred from the callers.
pub unsafe fn fn_80ab1b10(this: usize) -> u32 {
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let player = call2(FN_80064740, this as u32, scratch.as_mut_ptr() as u32) as usize;
    if player == 0 {
        return 0;
    }
    if call2(FN_80056CF0, player as u32, 0x3A) == 0 {
        return 0;
    }
    let mut delta = crate::platform::GuestLocal::new( [0f32; 3]);
    fn_80ab1a80(this, player, delta.as_mut_ptr() as usize);
    let mut aim = call2_f64_f64(FN_801611C0, delta[0].abs() as f64, -(delta[1] as f64)) as i16;
    aim = (aim as i32 - 0x4000) as i16;
    // observed: signed halfword 0x4000 scaled by 0.5 -> 8192 (45 degrees).
    let limit = (platform::read_u16(crate::platform::rel(EN86_HALF_80B54BB8)) as i16 as f64
        * read_f32(crate::platform::rel(EN86_FLOAT_80B2FB4C)) as f64) as i32;
    let limit = limit as i16 as i32;
    let dx = delta[0];
    let zero = read_f32(crate::platform::rel(EN86_FLOAT_80B2FAE4));
    if platform::read_u8(this + 0x348) == 0 {
        if dx < zero {
            return 0;
        }
    } else if zero < dx {
        return 0;
    }
    if dx.abs() > read_f32(crate::platform::rel(EN86_FLOAT_80B54BAC)) || (aim as i32) < -limit || limit < (aim as i32) {
        return 0;
    }
    write_f32(this + 0x8B4, delta[0]);
    write_f32(this + 0x8B8, delta[1]);
    write_f32(this + 0x8BC, delta[2]);
    let vtable = platform::read_u32(player + 0x60) as usize;
    let getter = platform::read_u32(vtable + 0x6C) as usize;
    let kind = call1(getter, player as u32) as usize;
    platform::write_u8(this + 0x99C, platform::read_u8(kind));
    1
}

/// Stores the displacement from `this` to `other`'s probe point.
///
/// # Original
/// - Ghidra: `FUN_80ab1a80` at `0x80AB1A80` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1a80_FUN_80ab1a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
/// - `other`: the player. Its probe offset block is at `+0xD0..+0xD8`.
/// - `out`: three `f32` words to receive the difference.
///
/// # Returns
/// Nothing; the result is written through `out`.
///
/// # Side effects
/// Writes `out[0..3]`.
///
/// # Safety
/// `out` must point at 12 writable bytes.
///
/// # Confidence
/// high - the twelve loads, six subtractions and three stores are literal; the
/// `+0xD0` block is the player's probe offset, inferred from the callers.
pub unsafe fn fn_80ab1a80(this: usize, other: usize, out: usize) {
    let x = (read_f32(other + 0xAC) + read_f32(other + 0xD0)) - read_f32(this + 0xAC);
    let y = (read_f32(other + 0xB0) + read_f32(other + 0xD4)) - read_f32(this + 0xB0);
    let z = (read_f32(other + 0xB4) + read_f32(other + 0xD8)) - read_f32(this + 0xB4);
    write_f32(out, x);
    write_f32(out + 4, y);
    write_f32(out + 8, z);
}

/// Clears `+0x99A` when the actor reports contact with its probe.
///
/// # Original
/// - Ghidra: `FUN_80ab1a10` at `0x80AB1A10` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1a10_FUN_80ab1a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Returns
/// `1` when the flag was still set and the probe reported contact, else `0`.
///
/// # Side effects
/// Clears the byte at `+0x99A`.
///
/// # Safety
/// `this` must be live; the probe `0x80097B30` takes the two static argument
/// blocks at `0x80B2FA74`/`0x80B2FA78`.
///
/// # Confidence
/// high - the guard order, the three-argument probe and the flag clear are
/// literal.
pub unsafe fn fn_80ab1a10(this: usize) -> u32 {
    if platform::read_u8(this + 0x99A) == 0 {
        return 0;
    }
    let contact = call3(
        FN_80097B30,
        this as u32,
        crate::platform::rel(EN86_F32_80B2FA74) as u32,
        crate::platform::rel(EN86_DAT_80B2FA78) as u32,
    );
    if contact == 0 {
        return 0;
    }
    platform::write_u8(this + 0x99A, 0);
    1
}

/// Clamps the actor's height to the stage ceiling minus `16.0`.
///
/// # Original
/// - Ghidra: `FUN_80ab1ca0` at `0x80AB1CA0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1ca0_FUN_80ab1ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Returns
/// `1` when the height was clamped, `0` when it already sat below the ceiling.
///
/// # Side effects
/// Writes `+0xB0`.
///
/// # Safety
/// The stage object at `0x80429DD0` and its `+0x8FEC4` ground word must be
/// live.
///
/// # Confidence
/// high - the compare, the store and the `16.0` subtraction are literal; the
/// `+0x8FEC4` stage field is the one already recorded by waves 51 and 84.
pub unsafe fn fn_80ab1ca0(this: usize) -> u32 {
    let stage = platform::read_u32(DAT_80429DD0) as usize;
    let ceiling = read_f32(stage + 0x8FEC4) - read_f32(crate::platform::rel(EN86_FLOAT_80B2FADC));
    if ceiling <= read_f32(this + 0xB0) {
        write_f32(this + 0xB0, ceiling);
        return 1;
    }
    0
}

/// Keeps the cached player valid: replays the contact test and the character
/// byte, and invalidates `+0x99C` as soon as either fails.
///
/// # Original
/// - Ghidra: `FUN_80ab1ce0` at `0x80AB1CE0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1ce0_FUN_80ab1ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Returns
/// `1` while the cached player still reports state `0x3A`, else `0`.
///
/// # Side effects
/// Writes `0xFF` into `+0x99C` on failure.
///
/// # Safety
/// `this` must be live and `+0x99C` must hold a valid player index when it is
/// not `0xFF`.
///
/// # Confidence
/// medium - the structure is literal. The export prints the player lookup
/// `0x8005F900` without an argument; the preceding `lbz`/`extsb` of `+0x99C`
/// leaves that index in `r3`, so the index is passed explicitly here.
pub unsafe fn fn_80ab1ce0(this: usize) -> u32 {
    if fn_80ab1ca0(this) != 0 {
        platform::write_u8(this + 0x99C, 0xFF);
        return 0;
    }
    if platform::read_u8(this + 0x99C) != 0xFF {
        let index = platform::read_u8(this + 0x99C) as i8 as i32;
        let player = call1(FN_8005F900, index as u32);
        if call2(FN_80056CF0, player, 0x3A) != 0 {
            return 1;
        }
        platform::write_u8(this + 0x99C, 0xFF);
    }
    0
}

/// Turns the actor toward a direction vector, mirroring the test when the
/// actor faces left.
///
/// # Original
/// - Ghidra: `FUN_80ab1d60` at `0x80AB1D60` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1d60_FUN_80ab1d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy (`+0x100` heading, `+0x348` side byte).
/// - `direction`: two `f32` words, `x` then `y`.
/// - `rate`: step handed to the angle interpolator, `128` at both call sites.
///
/// # Returns
/// What `0x8015F4F0` returns: non-zero once the heading has arrived. The original leaves it in
/// `r3` (`bl 0x8015f4f0` at `0x80AB1DC8`, then an epilogue that does not write `r3`) and both
/// callers test it (`cmpi cr0,3,r3,0` at `0x80AB234C` and `0x80AB2748`).
///
/// # Side effects
/// Advances the halfword at `+0x100` through `0x8015F4F0`.
///
/// # Safety
/// `direction` must point at 8 readable bytes.
///
/// # Confidence
/// medium - the aim call, the `0x4000` quarter-turn offset and the
/// interpolator call are literal; `rate` is the caller's constant.
pub unsafe fn fn_80ab1d60(this: usize, direction: usize, rate: i32) -> u32 {
    let dx = read_f32(direction) as f64;
    let dy = read_f32(direction + 4) as f64;
    let aim = if platform::read_u8(this + 0x348) == 0 {
        call2_f64_f64(FN_801611C0, dx, dy) as i16 as i32 - 0x4000
    } else {
        call2_f64_f64(FN_801611C0, dx, -dy) as i16 as i32 + 0x4000
    };
    let mut heading = crate::platform::GuestLocal::new( platform::read_u16(this + 0x100) as i16);
    let target = aim as i16 as i32;
    let arrived = call3(
        FN_8015F4F0,
        ((heading.as_mut_ptr() as *mut i16)) as u32,
        target as u32,
        rate as u32,
    );
    platform::write_u16(this + 0x100, *heading as u16);
    arrived
}

/// Tail-calls vtable slot `+0x1C` of the holder embedded at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80ab1df0` at `0x80AB1DF0` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1df0_FUN_80ab1df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy; its holder vtable pointer is at `+0x544`.
///
/// # Returns
/// Whatever the holder method returns; the export types the body `void`.
///
/// # Side effects
/// One indirect call with `this` as the receiver.
///
/// # Safety
/// `[+0x544]` must be a valid vtable whose slot `+0x1C` is a code address.
///
/// # Confidence
/// medium - the REL bytes are `lwz r12,0x544(r3); lwz r12,0x1c(r12); bctr`,
/// so the slot is exact, but Ghidra could not recover the callee's body and
/// types the call with no arguments.
pub unsafe fn fn_80ab1df0(this: usize) {
    let holder = platform::read_u32(this + 0x544) as usize;
    let slot = platform::read_u32(holder + 0x1C) as usize;
    // observed: `lwzu r12,0x544(r3)`: r3 = this + 0x544 at the `bctr`.
    call1(slot, (this + 0x544) as u32);
}

/// Makes the actor visible: one splash sound, the two named water effects and
/// a state dispatch.
///
/// # Original
/// - Ghidra: `FUN_80ab1e00` at `0x80AB1E00` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1e00_FUN_80ab1e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Side effects
/// Sets `+0x99B`, requests sound `0x209` at the actor position, spawns
/// `Wm_en_burst_water01` and `Wm_en_burst_water02` at `+0x8A8`, and dispatches
/// the state at `0x80B75110`.
///
/// # Safety
/// The sound manager at `0x80429D5C` and the effect manager must be live.
///
/// # Confidence
/// high - the sound id, both effect names and the dispatch argument are
/// literal; `+0x8A8` is the effect origin record filled by the two spawns.
pub unsafe fn fn_80ab1e00(this: usize) {
    platform::write_u8(this + 0x99B, 1);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    let sound = platform::read_u32(DAT_80429D5C);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call4(FN_80197F00, sound, 0x209, position.as_mut_ptr() as u32, 0);
    call5(
        FN_8016C890,
        crate::platform::rel(EN86_STR_80B54C9C) as u32,
        0,
        (this + 0x8A8) as u32,
        0,
        0,
    );
    call5(
        FN_8016C890,
        crate::platform::rel(EN86_STR_80B54CB0) as u32,
        0,
        (this + 0x8A8) as u32,
        0,
        0,
    );
    let vtable = platform::read_u32(this + 0x60) as usize;
    let dispatch = platform::read_u32(vtable + 0xD4) as usize;
    call2(dispatch, this as u32, crate::platform::rel(EN86_DAT_80B75110) as u32);
}

/// Shows the actor when its visibility query turns positive.
///
/// # Original
/// - Ghidra: `FUN_80ab1ec0` at `0x80AB1EC0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1ec0_FUN_80ab1ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy.
///
/// # Returns
/// `1` when the query was non-zero, else `0`.
///
/// # Side effects
/// On a positive query, runs [`fn_80ab1e00`].
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the guard, the call and the returned predicate are literal. The
/// export prints `0x80096E60` without an argument; `r3` still holds `this`.
pub unsafe fn fn_80ab1ec0(this: usize) -> u32 {
    let visible = call1(FN_80096E60, this as u32);
    if visible != 0 {
        platform::in_frame(crate::platform::rel(0x80AB_1E00u32), || fn_80ab1e00(this));
    }
    (visible != 0) as u32
}

/// Steps one of the actor's three speed axes toward its target.
///
/// # Original
/// - Ghidra: `FUN_80ab1f10` at `0x80AB1F10` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1f10_FUN_80ab1f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy. `+0x964 + axis*4` holds the target,
///   `+0x95C` the step, and `+0x8FC + axis*0xC` the current value.
/// - `axis`: `0..3`.
///
/// # Side effects
/// Writes the stepped value back.
///
/// # Safety
/// `axis` must be below `4`; the blocks at `+0x8FC` and `+0x964` must be live
/// arrays.
///
/// # Confidence
/// high - the two branches, the step word and the clamp are literal.
pub unsafe fn fn_80ab1f10(this: usize, axis: usize) {
    let element = this + axis * 0xC;
    let target = read_f32(this + axis * 4 + 0x964);
    let step = read_f32(this + 0x95C);
    let mut current = read_f32(element + 0x8FC);
    if target <= current {
        if target < current {
            current -= step;
            if current < target {
                current = target;
            }
        }
    } else {
        current += step;
        if target < current {
            current = target;
        }
    }
    write_f32(element + 0x8FC, current);
}

/// Integrates one velocity axis and clamps it to a lower bound.
///
/// # Original
/// - Ghidra: `FUN_80ab1f70` at `0x80AB1F70` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1f70_FUN_80ab1f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy. `+0x960` is the acceleration and `+0x978`
///   the floor.
/// - `axis`: `0..3`; the value lives at `+0x900 + axis*0xC`.
///
/// # Side effects
/// Writes the integrated value back.
///
/// # Safety
/// `axis` must be below `4`.
///
/// # Confidence
/// high - the add, the floor compare and the store are literal.
pub unsafe fn fn_80ab1f70(this: usize, axis: usize) {
    let element = this + axis * 0xC;
    let mut value = read_f32(this + 0x960) + read_f32(element + 0x900);
    let floor = read_f32(this + 0x978);
    if value < floor {
        value = floor;
    }
    write_f32(element + 0x900, value);
}

/// Sweeps the actor's `+0x104` angle back and forth between `+-0x18E1` and
/// advances the four-value variant byte at each end.
///
/// # Original
/// - Ghidra: `FUN_80ab1fa0` at `0x80AB1FA0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1fa0_FUN_80ab1fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the world-map enemy. `+0x990` is the sweep direction, `+0x104`
///   the swept angle and `+0x99D` the four-value variant byte.
///
/// # Side effects
/// Writes `+0x104`, `+0x990` at each reversal and `+0x99D` on reversal.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both directions, the two clamps (`0x18E2` and `0xE71E`, the
/// two's-complement form of `-0x18E2`) and the masked increment are literal.
pub unsafe fn fn_80ab1fa0(this: usize) {
    let mut reversed = false;
    let mut angle = platform::read_u16(this + 0x104) as i16;
    if platform::read_i32(this + 0x990) == 0 {
        angle = angle.wrapping_add(0xD4);
        platform::write_u16(this + 0x104, angle as u16);
        if angle > 0x18E1 {
            platform::write_u16(this + 0x104, 0x18E2);
            reversed = true;
            platform::write_u32(this + 0x990, 1);
        }
    } else {
        angle = angle.wrapping_sub(0xD4);
        platform::write_u16(this + 0x104, angle as u16);
        if angle < -0x18E1 {
            platform::write_u16(this + 0x104, 0xE71E);
            reversed = true;
            platform::write_u32(this + 0x990, 0);
        }
    }
    if !reversed {
        return;
    }
    let variant = platform::read_u8(this + 0x99D).wrapping_add(1) & 3;
    platform::write_u8(this + 0x99D, variant);
}

/// `fishbone` actor constructor.
///
/// # Original
/// - Ghidra: `FUN_80ab1510` at `0x80AB1510` (624 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1510_FUN_80ab1510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor being constructed; the model holder is `+0x540`, the
///   animation holder `+0x544`, the swim/attack holders `+0x704`/`+0x73C`,
///   and the optional eye-light nodes `+0x6C4`/`+0x684`.
///
/// # Side effects
/// Loads `g3d/fishbone.brres`, binds `swim` and `attack_st`, and when
/// `+0x988 == 1` adds `fish_bone_eye_light` and its mask.
///
/// # Safety
/// The archive handle at `0x8042A038` and the model/archive managers must be
/// live.
///
/// # Confidence
/// high - every name is an in-REL string and each call's register order is
/// literal; `0x80377C48` is the only external operand.
pub unsafe fn fn_80ab1510(this: usize) {
    call5(
        W129_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W129_PTR_80377C48),
        0,
        0x20,
    );

    let archive = platform::read_u32(W129_PTR_8042A038);
    let model = call3(
        W129_FN_800DF180,
        archive + 4,
        crate::platform::rel(W129_STR_FISHBONE),
        crate::platform::rel(W129_STR_FISHBONE_BRRES),
    );
    platform::write_u32(this + 0x540, model);

    let mut node = crate::platform::GuestLocal::new(call2(W129_FN_80239E30, (this + 0x540) as u32, crate::platform::rel(W129_STR_FISHBONE)));
    call6(
        W129_FN_80169D90,
        (this + 0x544) as u32,
        node.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x128,
        1,
        0,
    );
    call1(W129_FN_80064BD0, (this + 0x544) as u32);
    call1(crate::platform::rel(W129_FN_80AB13E0), this as u32);

    let mut anim = crate::platform::GuestLocal::new(call2(W129_FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(W129_STR_SWIM)));
    call5(
        W129_FN_801650D0,
        (this + 0x704) as u32,
        node.as_ptr() as u32,
        anim.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
    );
    call4(
        W129_FN_801651F0,
        (this + 0x704) as u32,
        (this + 0x544) as u32,
        anim.as_ptr() as u32,
        0,
    );
    call3_f64(
        W129_FN_80169F80,
        read_f32(crate::platform::rel(W129_DAT_80B2FAF0)) as f64,
        (this + 0x544) as u32,
        (this + 0x704) as u32,
    );

    let mut clip = crate::platform::GuestLocal::new(call2(W129_FN_8023A190, (this + 0x540) as u32, crate::platform::rel(W129_STR_ATTACK_ST)));
    call6(
        W129_FN_80165C30,
        (this + 0x73C) as u32,
        node.as_ptr() as u32,
        clip.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    let vtable = platform::read_u32(this + 0x544) as usize;
    let _ = call2(
        platform::read_u32(vtable + 0x18) as usize,
        (this + 0x544) as u32,
        (this + 0x73C) as u32,
    );
    call3(W129_FN_80166340, (this + 0x73C) as u32, 1, 0);
    call3_f64(
        W129_FN_801662F0,
        read_f32(crate::platform::rel(W129_DAT_80B2FAE4)) as f64,
        (this + 0x73C) as u32,
        0,
    );

    if platform::read_u32(this + 0x988) == 1 {
        let mut eye = crate::platform::GuestLocal::new(call2(
            W129_FN_80239E30,
            (this + 0x540) as u32,
            crate::platform::rel(W129_STR_FISH_BONE_EYE_LIGHT),
        ));
        call6(
            W129_FN_80169D90,
            (this + 0x6C4) as u32,
            eye.as_mut_ptr() as u32,
            (this + 0x524) as u32,
            0x128,
            1,
            0,
        );
        let mut eye_clip = crate::platform::GuestLocal::new(call2(
            W129_FN_8023A190,
            (this + 0x540) as u32,
            crate::platform::rel(W129_STR_FISH_BONE_EYE_LIGHT),
        ));
        call6(
            W129_FN_80165C30,
            (this + 0x794) as u32,
            eye.as_ptr() as u32,
            eye_clip.as_mut_ptr() as u32,
            (this + 0x524) as u32,
            0,
            1,
        );
        let vtable = platform::read_u32(this + 0x6C4) as usize;
        let _ = call2(
            platform::read_u32(vtable + 0x18) as usize,
            (this + 0x6C4) as u32,
            (this + 0x794) as u32,
        );
        call3(W129_FN_80166340, (this + 0x794) as u32, 1, 0);
        call3_f64(
            W129_FN_801662F0,
            read_f32(crate::platform::rel(W129_DAT_80B2FAE4)) as f64,
            (this + 0x794) as u32,
            0,
        );

        let mut mask = crate::platform::GuestLocal::new(call2(
            W129_FN_80239E30,
            (this + 0x540) as u32,
            crate::platform::rel(W129_STR_FISH_BONE_EYE_LIGHT_MASK),
        ));
        call6(
            W129_FN_80169D90,
            (this + 0x684) as u32,
            mask.as_mut_ptr() as u32,
            (this + 0x524) as u32,
            0x120,
            1,
            0,
        );
        call3(W129_FN_8016A2A0, (this + 0x684) as u32, 0xFFFF_FFFF, 0x88);
    }

    call1(W129_FN_800690E0, (this + 0x524) as u32);
}

/// Builds the 60-byte particle record of the state-selected effect arm.
///
/// # Original
/// - Ghidra: `FUN_80ab0c00` at `0x80AB0C00` (440 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0c00_FUN_80ab0c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the emitter; `+0x98C` selects the arm, `+0xAC..+0xB4` is the
///   position and `+0x484` the owning effect slot.
///
/// # Returns
/// The word returned by `0x800B8700` for the committed record.
///
/// # Side effects
/// Writes the 15-word record (type `2`, position, the scale triplet, eight zero
/// words), commits it at `+0x484`, and registers the callback block
/// `0x80A0B5A0` for `0x3C` bytes / one record.
///
/// # Safety
/// The effect slot at `+0x484` must be live.
///
/// # Confidence
/// high - all three state arms are byte-identical (verified word for word), so
/// the empty guard is exact; every store and both calls are literal.
pub unsafe fn fn_80ab0c00(this: usize) -> u32 {
    // 0x80AB0C18: every arm (`+0x98C` 0, 1 or anything else) executes the same
    // 13 stores, so the switch only contributes its read.
    let _state = platform::read_u32(this + 0x98C);

    let mut record = crate::platform::GuestLocal::new( [0u32; 15]);
    record[0] = 2; // record type/count
    record[1] = platform::read_u32(this + 0xAC);
    record[2] = (read_f32(this + 0xB0) - read_f32(crate::platform::rel(W131_DAT_80B2FB00))).to_bits();
    record[3] = platform::read_u32(this + 0xB4);
    record[4] = platform::read_u32(crate::platform::rel(W131_DAT_80B2FAF0));
    record[5] = platform::read_u32(crate::platform::rel(W131_DAT_80B2FB04));
    record[6] = platform::read_u32(crate::platform::rel(W131_DAT_80B2FAF0));
    // 0x80AB0D60: the eight trailing words are zeroed in a loop; in the
    // original they are written before the type and position words.
    for word in record.iter_mut().skip(7) {
        *word = platform::read_u32(crate::platform::rel(W131_DAT_80B2FAE4));
    }

    let result = call3(
        W131_FN_800B8700,
        (this + 0x484) as u32,
        record.as_ptr() as u32,
        1,
    );
    call4(
        W131_FN_802DCA98,
        record.as_ptr() as u32,
        crate::platform::rel(W131_DAT_80A0B5A0),
        0x3C,
        1,
    );
    result
}

/// Builds the two mirrored render matrices at `z + 32` and `z + 64`.
///
/// # Original
/// - Ghidra: `FUN_80ab1160` at `0x80AB1160` (384 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1160_FUN_80ab1160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x89C..+0x8A4` is the source position, `+0x7C` the
///   scratch matrix, `+0xDC` the offset vector, `+0x6C4`/`+0x684` the two
///   render holders and `+0x9A0` the variant word.
///
/// # Side effects
/// Rebuilds `+0x7C` twice (the second pass adds another `32.0` to z only) and
/// copies it into both holders, then calls `0x80AB12E0(this, 1, 0, variant)`.
///
/// # Safety
/// The actor and both holders must be live.
///
/// # Confidence
/// high - the `+32.0` operand is the third component only and all nine rotation
/// arguments are literal zeros.
pub unsafe fn fn_80ab1160(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(this + 0x89C),
        platform::read_u32(this + 0x8A0),
        (read_f32(this + 0x8A4) + read_f32(crate::platform::rel(W131_DAT_80B2FB0C))).to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    call3(
        W131_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    // --- first holder: `+0x6C4`, at z + 32.
    call4_f64_f64_f64(
        W131_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (this + 0x7C) as u32,
    );
    w130_rotate(this + 0x7C, W131_FN_8016EDD0, angles[1]);
    w130_rotate(this + 0x7C, W131_FN_8016ECB0, angles[0]);
    w130_rotate(this + 0x7C, W131_FN_8016EEF0, angles[2]);
    call2(W131_FN_8016A170, (this + 0x6C4) as u32, (this + 0x7C) as u32);
    call2(W131_FN_8016A150, (this + 0x6C4) as u32, (this + 0xDC) as u32);
    call2(W131_FN_8016A1A0, (this + 0x6C4) as u32, 0);

    // --- second holder: `+0x684`, at z + 64.
    position[2] = (f32::from_bits(position[2]) + read_f32(crate::platform::rel(W131_DAT_80B2FB0C))).to_bits();
    call4_f64_f64_f64(
        W131_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (this + 0x7C) as u32,
    );
    // observed: the second pass re-reads the angle words from fresh zero slots
    // (`r1+0x10/0x0C/0x08`); the values are the same three zeros.
    w130_rotate(this + 0x7C, W131_FN_8016EDD0, angles[1]);
    w130_rotate(this + 0x7C, W131_FN_8016ECB0, angles[0]);
    w130_rotate(this + 0x7C, W131_FN_8016EEF0, angles[2]);
    call2(W131_FN_8016A170, (this + 0x684) as u32, (this + 0x7C) as u32);
    call2(W131_FN_8016A150, (this + 0x684) as u32, (this + 0xDC) as u32);
    call2(W131_FN_8016A1A0, (this + 0x684) as u32, 0);

    call4(
        crate::platform::rel(W131_FN_80AB12E0),
        this as u32,
        1,
        0,
        // observed: `lwz r0,0x9A0` / `clrlwi r6,r0,24`: the word's low byte.
        platform::read_u32(this + 0x9A0) & 0xFF,
    );
}

/// Converts the `s16` angle at `+0x102` into the two speed fields.
///
/// # Original
/// - Ghidra: `FUN_80ab1890` at `0x80AB1890` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1890_FUN_80ab1890.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x102` is the signed halfword angle.
///
/// # Side effects
/// `+0x164 = v / 4096.0` and `+0x7DC = -3v / 4096.0`, both rounded to `f32` by
/// the shipped `stfs`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the `xoris` bias pair, both `lfs` constants and both stores are
/// literal; the `s16` conversion is exact, so the two products round only once.
pub unsafe fn fn_80ab1890(this: usize) {
    let value = platform::read_u16(this + 0x102) as i16 as i32;
    // observed: `lis 0x4330` + `xoris` + the stacked word form the exact
    // integer-to-double conversion `2^52 + (v ^ 0x80000000) - (2^52 + 2^31)`.
    let biased = (0x4330_0000u64 << 32) | (((value as u32) ^ 0x8000_0000) as u64);
    let converted = (f64::from_bits(biased) - read_f64(crate::platform::rel(W137_DAT_80B2FB40))) as f32;

    write_f32(this + 0x164, -(read_f32(crate::platform::rel(W137_DAT_80B2FB38)) * converted));
    write_f32(this + 0x7DC, -(read_f32(crate::platform::rel(W137_DAT_80B2FB3C)) * converted));
}

// --- 121a. `docs/SPEC_WAVE138_ENEMIES.md` ranks 1-12 ------------------------

/// Fishbone 64-frame effect timer.
///
/// Decrements the `+0x984` counter; when the stored value has just reached
/// zero it is reloaded with `64` and a stage effect is requested at
/// `(+0x884 + side-table[side], +0x888)` with layer `1` and count `1`.
///
/// # Original
/// - Ghidra: `FUN_80ab1830` at `0x80AB1830` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1830_FUN_80ab1830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the fishbone actor; `+0x984` is the countdown, `+0x348` the side
///   byte and `+0x884`/`+0x888` the effect position.
///
/// # Side effects
/// Writes `+0x984`, then tail-branches to `0x80078470` with
/// `f1 = +0x884 + f32[0x80B2FB30 + 4*side]`, `f2 = +0x888`,
/// `r3 = *(u32*)0x80429DD0`, `r4 = 1` and `r5 = 1`.
///
/// # Safety
/// The actor and the effect manager must be live. The side byte is not
/// bounds-checked: the shipped `rlwinm r0,r0,2,0,29` allows `0..255`, so
/// indices `>= 4` read past the table and the port keeps that behaviour.
///
/// # Confidence
/// high - the countdown, the `li r6,64` reload and the tail call are literal in
/// the ELF (the Ghidra export truncates at the tail with `halt_baddata`).
pub unsafe fn fn_80ab1830(this: usize) {
    let timer = platform::read_u32(this + 0x984);
    if timer != 0 {
        platform::write_u32(this + 0x984, timer - 1);
    }
    // observed: the second test reads the *new* value, so the effect fires on the
    // call that finds the field at zero and reloads it.
    if platform::read_u32(this + 0x984) != 0 {
        return;
    }

    let side = platform::read_u8(this + 0x348) as usize;
    platform::write_u32(this + 0x984, 64);
    let x = read_f32(this + 0x884) + read_f32(crate::platform::rel(W139_TABLE_80B2FB30) + side * 4);
    let y = read_f32(this + 0x888);
    let manager = platform::read_u32(W139_PTR_80429DD0);
    // observed: `li r4,1` / `li r5,1` are literals, not field-derived.
    let _ = w139_call5_f32x2(W139_FN_80078470, x, y, manager, 1, 1);
}

/// Unregisters the `+0x7C0` collision area.
///
/// # Original
/// - Ghidra: `FUN_80ab1a00` at `0x80AB1A00` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1a00_FUN_80ab1a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x7C0` is the area word.
///
/// # Side effects
/// Calls the ledgered `collision_area_unregister(this + 0x7C0)`.
///
/// # Safety
/// The area must currently be registered (the helper unlinks it).
///
/// # Confidence
/// high - the offset and the import addend `0x8008C380` are literal, and
/// `0x8008C380` is the ledgered unregister in `game::stage`.
pub unsafe fn fn_80ab1a00(this: usize) {
    let _ = call1(W140_FN_8008C380, (this + 0x7C0) as u32);
}

// --- 125c. `0x80AB1900` mirrored direction pair ------------------------------

/// Publishes the `-4` and `+12` direction pairs from one mirrored base angle.
///
/// The angle is the `s16` heading `+0x100` minus a quarter turn, negated when
/// the `+0x348` side byte is set. Both pairs use `(sin, cos)` of that one angle;
/// the `-4` pair is the backwards fast direction (`+0x164`/`+0x168`) and the
/// `+12` pair the slow one (`+0x7DC`/`+0x7E0`).
///
/// # Original
/// - Ghidra: `FUN_80ab1900` at `0x80AB1900` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1900_FUN_80ab1900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x100` the `s16` heading, `+0x348` the side byte.
///
/// # Side effects
/// Writes `+0x164`, `+0x168`, `+0x7DC` and `+0x7E0`.
///
/// # Safety
/// None beyond the `this` pointer: the body reads and writes only its own
/// fields and calls the two global trig helpers.
///
/// # Confidence
/// high - the `-0x4000` and the `-4.0`/`12.0` amplitudes are literal, and the
/// export's four `qr3` loads all widen the same re-staged halfword.
pub unsafe fn fn_80ab1900(this: usize) {
    let mut angle16 = read_i16(this + 0x100).wrapping_sub(0x4000);
    if platform::read_u8(this + 0x348) != 0 {
        angle16 = angle16.wrapping_neg();
    }

    let angle = (angle16 as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2FB48));
    let sin = w141_sin16(angle);
    let cos = w141_cos16(angle);

    write_f32(this + 0x164, read_f32(crate::platform::rel(W143_F32_80B2FAE0)) * sin);
    write_f32(this + 0x168, read_f32(crate::platform::rel(W143_F32_80B2FAE0)) * cos);
    write_f32(this + 0x7DC, read_f32(crate::platform::rel(W143_F32_80B2FAEC)) * sin);
    write_f32(this + 0x7E0, read_f32(crate::platform::rel(W143_F32_80B2FAEC)) * cos);
}

// --- 129b.4 `0x80AB0570` lane-ladder actor initialiser ----------------------

/// Initialises the `0x80AB0000` actor's side, lane and two animation holders.
///
/// The `+4` descriptor supplies three nibbles: `side = (w >> 4) & 0xF`,
/// `lane = (w >> 8) & 0xF` and `n = (w & 0xF) + 1`. The body places the actor
/// on the `1532.0 - 16.0*lane` lane, seeds the two `16.0*n` spans, copies the
/// position to `+0x890`, builds the `-4.0/0.0/8.0/8.0` and
/// `12.0/0.0/8.0/8.0` holder blocks, sets the lateral tilt to `+/-0.3`, and
/// enters the initial state through the class vtable slot `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_80ab0570` at `0x80AB0570` (664 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0570_FUN_80ab0570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+4` descriptor, `+0xAC`/`+0xB0`/`+0xB4` position,
///   `+0x148` and `+0x7C0` holders, `+0x1EC` matrix block.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the lane/span/side fields, both holder blocks, the colour triple
/// and the state through `+0xD4`.
///
/// # Safety
/// `this` must be the fully allocated actor and the `+0x60` class vtable
/// must be constructed.
///
/// # Confidence
/// high - every store, nibble, table and local callee is literal;
/// `0x80B74FD0` is a BSS state descriptor passed by address.
pub unsafe fn fn_80ab0570(this: usize) -> u32 {
    platform::write_u32(this + 0x988, 0);
    if call0_ret_u32(0x800C_D250) != 0 {
        platform::write_u32(this + 0x988, 1);
        platform::write_u32(this + 0x9A0, 0xFF);
    }

    let word = platform::read_u32(this + 4);
    let lane = (word >> 8) & 0xF;
    let count = (word & 0xF) + 1;
    let origin = read_f32(crate::platform::rel(0x80B2_FAD8));
    let spacing = read_f32(crate::platform::rel(0x80B2_FADC));
    let y = origin - spacing * lane as f32;
    write_f32(this + 0xB4, y);
    platform::write_u8(this + 0x348, ((word >> 4) & 0xF) as u8);
    write_f32(this + 0x97C, spacing * -(count as f32));
    write_f32(this + 0x980, spacing * count as f32);
    platform::write_u32(this + 0x890, platform::read_u32(this + 0xAC));
    platform::write_u32(this + 0x894, platform::read_u32(this + 0xB0));
    write_f32(this + 0x898, y);
    platform::write_u8(this + 0x99C, 0xFF);

    platform::in_frame(crate::platform::rel(0x80AB_1510u32), || fn_80ab1510(this));
    platform::write_u16(
        this + 0x102,
        platform::read_u16(crate::platform::rel(0x80B2_FA74) + platform::read_u8(this + 0x348) as usize * 2),
    );

    let colour = read_f32(crate::platform::rel(0x80B5_4B9C));
    write_f32(this + 0xDC, colour);
    write_f32(this + 0xE0, colour);
    write_f32(this + 0xE4, colour);

    call3(
        0x8008_C3E0,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(0x80B2_FA90),
    );
    let minus_four = read_f32(crate::platform::rel(0x80B2_FAE0));
    let zero = read_f32(crate::platform::rel(0x80B2_FAE4));
    let eight = read_f32(crate::platform::rel(0x80B2_FAE8));
    write_f32(this + 0x864, minus_four);
    write_f32(this + 0x868, zero);
    write_f32(this + 0x86C, eight);
    write_f32(this + 0x870, eight);
    write_f32(this + 0x164, minus_four);
    write_f32(this + 0x168, zero);
    write_f32(this + 0x16C, eight);
    write_f32(this + 0x170, eight);
    platform::write_u8(this + 0x1E6, 1);
    call1(0x8008_C330, (this + 0x148) as u32);

    call3(
        0x8008_C3E0,
        (this + 0x7C0) as u32,
        this as u32,
        crate::platform::rel(0x80B2_FA90),
    );
    let twelve = read_f32(crate::platform::rel(0x80B2_FAEC));
    write_f32(this + 0x874, twelve);
    write_f32(this + 0x878, zero);
    write_f32(this + 0x87C, eight);
    write_f32(this + 0x880, eight);
    write_f32(this + 0x7DC, twelve);
    write_f32(this + 0x7E0, zero);
    write_f32(this + 0x7E4, eight);
    write_f32(this + 0x7E8, eight);
    platform::write_u8(this + 0x85E, 1);
    platform::write_u8(this + 0x860, platform::read_u8(0x8042_9D28));
    call1(0x8008_C330, (this + 0x7C0) as u32);

    fn_80ab1890(this);
    platform::write_u8(this + 0x36D, 0);
    call5(
        0x8006_D090,
        (this + 0x1EC) as u32,
        this as u32,
        crate::platform::rel(0x80B2_FAB4),
        crate::platform::rel(0x80B2_FAC0),
        crate::platform::rel(0x80B2_FACC),
    );

    write_f32(this + 0x320, read_f32(crate::platform::rel(0x80B2_FA80)));
    write_f32(this + 0x324, read_f32(crate::platform::rel(0x80B2_FA84)));
    write_f32(this + 0x318, read_f32(crate::platform::rel(0x80B2_FA88)));
    write_f32(this + 0x31C, read_f32(crate::platform::rel(0x80B2_FA8C)));
    call3_f64(
        crate::platform::rel(0x80AB_1780),
        read_f32(crate::platform::rel(0x80B2_FAF0)) as f64,
        this as u32,
        0,
    );

    let tilt = read_f32(crate::platform::rel(0x80B5_4BA0));
    if platform::read_u8(this + 0x348) == 0 {
        write_f32(this + 0xE8, tilt);
        write_f32(this + 0xEC, zero);
        write_f32(this + 0xF0, zero);
    } else {
        write_f32(this + 0xE8, -tilt);
        write_f32(this + 0xEC, zero);
        write_f32(this + 0xF0, zero);
    }

    write_f32(this + 0xF4, read_f32(this + 0xE8));
    write_f32(this + 0x11C, read_f32(crate::platform::rel(0x80B2_FAF4)));
    switch_state(this, crate::platform::rel(0x80B7_4FD0));
    1
}

// --- 129b.5 `0x80AB0EE0` five-slot world-matrix refresh ---------------------

/// Rebuilds the actor's world matrix and publishes it to one or five holders.
///
/// With `+0x99B == 0` the body composes the `+0x7C` matrix from the position
/// `+0xAC..+0xB4` and rotation `+0x100/0x102/0x104`, publishes it to the
/// `+0x544` holder and copies three bone translations into `+0x884..0x8B0`.
/// Otherwise it repeats the same composition for four 12-byte records at
/// `+0x8CC` and angle triples at `+0x93E` into the five `+0x584` holders
/// (stride `0x40`); only the first slot publishes a bone.
///
/// # Original
/// - Ghidra: `FUN_80ab0ee0` at `0x80AB0EE0` (640 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0ee0_FUN_80ab0ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x99B` mode byte, `+0x7C` matrix, `+0x544` holder,
///   `+0x8CC` record array, `+0x93E` angle array.
///
/// # Side effects
/// Rewrites `+0x7C`, publishes it into one or four holders and writes the
/// bone translations.
///
/// # Safety
/// `this` and every holder must be constructed.
///
/// # Confidence
/// high - both modes, the record/angle strides and the `i == 1` bone publish
/// are literal. The export's stack-slot names for the bone buffer are a
/// Ghidra artefact: the raw stream passes `r1+0x78` (mode A) and `r1+0x48`
/// (mode B) and reads the translation column at `+0xC/+0x1C/+0x2C`.
pub unsafe fn fn_80ab0ee0(this: usize) {
    let mut bone = crate::platform::GuestLocal::new( [0u32; 12]);

    if platform::read_u8(this + 0x99B) == 0 {
        let mut pos = crate::platform::GuestLocal::new( [
            platform::read_u32(this + 0xAC),
            platform::read_u32(this + 0xB0),
            platform::read_u32(this + 0xB4),
        ]);
        let mut rot = crate::platform::GuestLocal::new( [
            platform::read_u16(this + 0x100),
            platform::read_u16(this + 0x102),
            platform::read_u16(this + 0x104),
        ]);
        call3(
            0x8006_4AF0,
            pos.as_mut_ptr() as u32,
            rot.as_mut_ptr() as u32,
            1,
        );
        call4_f64x3(
            0x801C_0BD0,
            f32::from_bits(pos[0]) as f64,
            f32::from_bits(pos[1]) as f64,
            f32::from_bits(pos[2]) as f64,
            (this + 0x7C) as u32,
        );
        let mut ry = crate::platform::GuestLocal::new( rot[1]);
        call2(0x8016_EDD0, (this + 0x7C) as u32, ((ry.as_mut_ptr() as *mut u16)) as u32);
        let mut rx = crate::platform::GuestLocal::new( rot[0]);
        call2(0x8016_ECB0, (this + 0x7C) as u32, ((rx.as_mut_ptr() as *mut u16)) as u32);
        let mut rz = crate::platform::GuestLocal::new( rot[2]);
        call2(0x8016_EEF0, (this + 0x7C) as u32, ((rz.as_mut_ptr() as *mut u16)) as u32);

        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x544) as u32, 0);

        call3(
            0x8016_8180,
            (this + 0x544) as u32,
            4,
            bone.as_mut_ptr() as u32,
        );
        platform::write_u32(this + 0x89C, bone[3]);
        platform::write_u32(this + 0x8A0, bone[7]);
        platform::write_u32(this + 0x8A4, bone[11]);
        call3(
            0x8016_8180,
            (this + 0x544) as u32,
            0,
            bone.as_mut_ptr() as u32,
        );
        platform::write_u32(this + 0x8A8, bone[3]);
        platform::write_u32(this + 0x8AC, bone[7]);
        platform::write_u32(this + 0x8B0, bone[11]);
        call3(
            0x8016_8180,
            (this + 0x544) as u32,
            5,
            bone.as_mut_ptr() as u32,
        );
        platform::write_u32(this + 0x884, bone[3]);
        platform::write_u32(this + 0x888, bone[7]);
        platform::write_u32(this + 0x88C, bone[11]);
    } else {
        for i in 1..5 {
            let record = this + 0x8CC + (i - 1) * 0xC;
            let angles = this + 0x93E + (i - 1) * 6;
            let mut pos = crate::platform::GuestLocal::new( [
                platform::read_u32(record),
                platform::read_u32(record + 4),
                platform::read_u32(record + 8),
            ]);
            let mut rot = crate::platform::GuestLocal::new( [
                platform::read_u16(angles),
                platform::read_u16(angles + 2),
                platform::read_u16(angles + 4),
            ]);
            call3(
                0x8006_4AF0,
                pos.as_mut_ptr() as u32,
                rot.as_mut_ptr() as u32,
                1,
            );
            call4_f64x3(
                0x801C_0BD0,
                f32::from_bits(pos[0]) as f64,
                f32::from_bits(pos[1]) as f64,
                f32::from_bits(pos[2]) as f64,
                (this + 0x7C) as u32,
            );
            let mut ry = crate::platform::GuestLocal::new( rot[1]);
            call2(0x8016_EDD0, (this + 0x7C) as u32, ((ry.as_mut_ptr() as *mut u16)) as u32);
            let mut rx = crate::platform::GuestLocal::new( rot[0]);
            call2(0x8016_ECB0, (this + 0x7C) as u32, ((rx.as_mut_ptr() as *mut u16)) as u32);
            let mut rz = crate::platform::GuestLocal::new( rot[2]);
            call2(0x8016_EEF0, (this + 0x7C) as u32, ((rz.as_mut_ptr() as *mut u16)) as u32);

            let holder = this + 0x584 + (i - 1) * 0x40;
            call2(0x8016_A170, holder as u32, (this + 0x7C) as u32);
            call2(0x8016_A150, holder as u32, (this + 0xDC) as u32);
            call2(0x8016_A1A0, holder as u32, 0);

            if i == 1 {
                call3(
                    0x8016_8180,
                    holder as u32,
                    1,
                    bone.as_mut_ptr() as u32,
                );
                platform::write_u32(this + 0x89C, bone[3]);
                platform::write_u32(this + 0x8A0, bone[7]);
                platform::write_u32(this + 0x8A4, bone[11]);
            }
        }
    }
}

// --- 133b.12 `0x80AB13E0` `fishbone` four-node binder ------------------------

/// Binds the four `fishbone_break` nodes and starts the `attack_st` animation.
///
/// For each of the four name pointers at `0x80B54C00` the body resolves the node
/// under `+0x540`, initialises the matrix node at `+0x584 + 0x40*i` with the
/// descriptor word from `0x80B2FB10 + 4*i` and commits it. On the first
/// iteration only, `attack_st` is resolved, the animation group at `+0x768` is
/// built from the two node words, that group is attached through the matrix
/// node's `+0x18` virtual, and the four-call animation sequence
/// `0x80166340/60/F0/10` runs with `3`, `0`, `0` and `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80ab13e0` at `0x80AB13E0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab13e0_FUN_80ab13e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` owner record, `+0x540` model, `+0x584` the four
///   `0x40`-byte matrix nodes, `+0x768` the animation group holder.
///
/// # Side effects
/// Initialises and commits four matrix nodes and binds one animation group.
///
/// # Safety
/// The model at `+0x540` must contain the four named nodes and `+0x584` must be
/// `0x100` writable bytes.
///
/// # Confidence
/// high - the loop, the two constant tables, the descriptor words and the five
/// animation calls are literal in the export.
pub unsafe fn fn_80ab13e0(this: usize) {
    for index in 0..4usize {
        let node = call2(
            FN_80239E30,
            (this + 0x540) as u32,
            platform::read_u32(crate::platform::rel(0x80B5_4C00) + index * 4),
        );
        let mut node_word = crate::platform::GuestLocal::new( [node]);
        call6(
            FN_80169D90,
            (this + 0x584 + 0x40 * index) as u32,
            node_word.as_mut_ptr() as u32,
            (this + 0x524) as u32,
            platform::read_u32(crate::platform::rel(0x80B2_FB10) + index * 4),
            1,
            0,
        );
        call1(FN_80064BD0, (this + 0x584 + 0x40 * index) as u32);

        if index == 0 {
            let attack = call2(FN_8023A190, (this + 0x540) as u32, crate::platform::rel(0x80B5_4C10));
            let mut attack_word = crate::platform::GuestLocal::new( [attack]);
            call6(
                FN_80165C30,
                (this + 0x768) as u32,
                node_word.as_mut_ptr() as u32,
                attack_word.as_mut_ptr() as u32,
                (this + 0x524) as u32,
                0,
                1,
            );
            let vtable = platform::read_u32(this + 0x584) as usize;
            call2(
                platform::read_u32(vtable + 0x18) as usize,
                (this + 0x584) as u32,
                (this + 0x768) as u32,
            );
            call3(FN_80166340, (this + 0x768) as u32, 3, 0);
            // observed: 0x80166360 returns a frame in f1 and 0x801662F0 takes it.
            let end = crate::platform::guest_fn!(W150_FN_80166360, fn(u32, u32) -> f32)((this + 0x768) as u32, 0);
            crate::platform::guest_fn!(FN_801662F0, fn(u32, u32, f32) -> u32)((this + 0x768) as u32, 0, end);
            call3_f64(FN_80166310, read_f32(crate::platform::rel(0x80B2_FAF0)) as f64, (this + 0x768) as u32, 0);
        }
    }
}

// --- 135b.12 `0x80AB12E0` per-section texcoord/colour override ---------------

/// Patches the low byte of every section's texcoord word with `mode` and
/// submits both the texcoord and the colour.
///
/// The section dictionary is `+0x684`. For each section the body reads the
/// self-relative payload offset at `+0x3C` (a zero offset collapses the base to
/// `0`, so the attribute pointer becomes `0x20`, exactly like the original),
/// adds `0x20` and fetches the texcoord through `0x8023D300`. The fetched
/// word's least significant byte is replaced by `mode` before `0x801685E0`;
/// the colour goes through `0x8023D460` and `0x80168880` unchanged.
///
/// # Original
/// - Ghidra: `FUN_80ab12e0` at `0x80AB12E0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab12e0_FUN_80ab12e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x684` its section dictionary.
/// - `tex_res`: texcoord resource word.
/// - `color_res`: colour resource word.
/// - `mode`: byte written over the texcoord word's low byte.
///
/// # Side effects
/// One texcoord and one colour submit per section.
///
/// # Safety
/// The dictionary must be built and each section's payload must be readable.
///
/// # Confidence
/// high - nine direct calls, the `+0x3C`/`+0x20` pair and the byte patch
/// (`stb r30,19(r1)` over the word at `16(r1)`) are literal.
pub unsafe fn fn_80ab12e0(this: usize, tex_res: u32, color_res: u32, mode: u8) {
    let mut dictionary = crate::platform::GuestLocal::new( [call1(FN_80168400, (this + 0x684) as u32)]);
    let mut index = 0u32;
    while index < call1(EN58_FN_8023B8C0, dictionary.as_mut_ptr() as u32) {
        let section = call2(EN58_FN_80168480, (this + 0x684) as u32, index) as usize;
        let payload = platform::read_u32(section + 0x3C);
        // observed: a zero offset writes `0` and then adds `0x20`, so the
        // attribute pointer is `0x20` rather than a null.
        let base = if payload != 0 {
            section.wrapping_add(payload as usize)
        } else {
            0
        };
        let mut attribute = crate::platform::GuestLocal::new( (base + 0x20) as u32);

        let mut texcoord = crate::platform::GuestLocal::new( [0u32; 1]);
        call3(
            EN58_FN_8023D300,
            (attribute.as_mut_ptr() as *mut u32) as u32,
            tex_res,
            texcoord.as_mut_ptr() as u32,
        );
        // observed: `stw r0,16(r1)`, `stb r30,19(r1)`, `lwz r0,16(r1)`.
        let patched = crate::platform::GuestLocal::new( (texcoord[0] & 0xFFFF_FF00) | mode as u32);
        call5(
            FN_801685E0,
            (this + 0x684) as u32,
            index,
            tex_res,
            (patched.as_ptr() as *const u32) as u32,
            0,
        );

        let mut color = crate::platform::GuestLocal::new( [0u32; 1]);
        call3(
            W153_FN_8023D460,
            (attribute.as_mut_ptr() as *mut u32) as u32,
            color_res,
            color.as_mut_ptr() as u32,
        );
        call5(
            W153_FN_80168880,
            (this + 0x684) as u32,
            index,
            color_res,
            color.as_ptr() as u32,
            0,
        );
        index += 1;
    }
}

// --- 135c.1 `0x80AB0870` per-mode holder release -----------------------------

/// Runs the actor's frame update and releases the holders of the active mode.
///
/// [`fn_80ab0ee0`] composes the matrices first. With `+0x99B == 0` the single
/// `+0x544` holder is released through slot `+0x14`; otherwise four holders
/// starting at `+0x584` (stride `0x40`) are released. When `+0x988 == 1` the
/// two render matrices are rebuilt by [`fn_80ab1160`] and the `+0x6C4` and
/// `+0x684` holders are released as well. The body always answers `1`.
///
/// # Original
/// - Ghidra: `FUN_80ab0870` at `0x80AB0870` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0870_FUN_80ab0870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x99B` the mode byte, `+0x988` the two-matrix gate.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Releases one or four holders and, in the `+0x988 == 1` mode, two more; the
/// frame update rewrites the actor's matrices.
///
/// # Safety
/// Every holder released must be constructed.
///
/// # Confidence
/// medium - the mode branches, the four-iteration stride and the four slot
/// `+0x14` dispatches are literal; the role of each holder comes from the
/// sibling [`fn_80ab0ee0`] / [`fn_80ab1160`] translations.
pub unsafe fn fn_80ab0870(this: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x80AB_0EE0u32), || fn_80ab0ee0(this));

    if platform::read_u8(this + 0x99B) == 0 {
        w131_vt(this + 0x544, 0x14);
    } else {
        let mut holder = this + 0x584;
        for _ in 1..5 {
            w131_vt(holder, 0x14);
            holder += 0x40;
        }
    }

    if platform::read_u32(this + 0x988) == 1 {
        platform::in_frame(crate::platform::rel(0x80AB_1160u32), || fn_80ab1160(this));
        w131_vt(this + 0x6C4, 0x14);
        w131_vt(this + 0x684, 0x14);
    }

    1
}

// --- 135c.2 `0x80AB1780` three-clip binder -----------------------------------

/// Binds one of the three clip names into the `+0x704` holder.
///
/// `index` selects one of `swim`, `attack_st` and `attack` from the table at
/// `0x80B54C90`, with the matching loop flag from `0x80B2FB20` (all three are
/// `0`). `0x8023A0B0` resolves the name in the `+0x540` bank, `0x801651F0`
/// binds it into `+0x704` over the shared `+0x544` holder, `0x80169F80`
/// applies `rate` and `0x801680E0` sets the frame to the `1.0f` at
/// `0x80B2FAF0`. The selected index is stored at `+0x98C`.
///
/// # Original
/// - Ghidra: `FUN_80ab1780` at `0x80AB1780` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab1780_FUN_80ab1780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540` the animation bank, `+0x544` the shared
///   holder, `+0x704` the clip element and `+0x98C` the selected index.
/// - `index`: `0..2`, the entry of both tables.
/// - `rate`: blend rate in `f1` (Ghidra prints it as `param_1`).
///
/// # Side effects
/// Rebinds `+0x704`, sets its blend rate and frame, and stores `+0x98C`.
///
/// # Safety
/// The bank and both holders must be constructed.
///
/// # Confidence
/// medium - the three names, the zero loop flags, the `1.0f` frame and the
/// `+0x98C` store are literal; the clip roles are inferred from the actor
/// family that [`fn_80ab2620`] belongs to.
pub unsafe fn fn_80ab1780(this: usize, index: u32, rate: f32) {
    let name = platform::read_u32(crate::platform::rel(W153_U32_80B54C90) + index as usize * 4);
    let mut animation = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (this + 0x540) as u32, name)]);
    let loop_flag = platform::read_u32(crate::platform::rel(W153_U32_80B2FB20) + index as usize * 4);
    call4(
        FN_801651F0,
        (this + 0x704) as u32,
        (this + 0x544) as u32,
        animation.as_mut_ptr() as u32,
        loop_flag,
    );
    call3_f64(
        FN_80169F80,
        rate as f64,
        (this + 0x544) as u32,
        (this + 0x704) as u32,
    );
    w142_set_anim_rate((this + 0x704) as u32, read_f32(crate::platform::rel(EN86_FLOAT_80B2FAF0)));
    platform::write_u32(this + 0x98C, index);
}
