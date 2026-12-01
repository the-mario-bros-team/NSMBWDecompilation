//! `daEnDosun_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds `g3d/dossun.brres`, the per-variant model and the two clips.
///
/// The model holder `+0x524` is reset with `0x800690C0`, the archive is loaded
/// with `0x800DF180` and stored at `+0x540`, the per-variant name is taken from
/// the table at `0x80B454E8` (`dossun` / `dossun_big`) and bound to the model
/// record `+0x544` with id `0x60`, then the animation name from `0x80B454F0`
/// is bound through `0x80167C40`/`0x80167D60`. The two `0x80B2CD68` (`0.0f`)
/// calls install the initial blend.
///
/// # Original
/// - Ghidra: `FUN_80a53710` at `0x80A53710` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53710_FUN_80a53710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor whose variant is read from `+0x5D0`.
///
/// # Side effects
/// Loads an archive, writes `+0x540` and initialises `+0x544`/`+0x584`.
///
/// # Safety
/// The actor, the archive manager at `0x8042A038` and every holder must be
/// valid.
///
/// # Confidence
/// high - the two name tables, the two holder calls and every store are
/// literal; the variant names were dumped from the ELF.
pub unsafe fn fn_80a53710(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W91_STR_DOSSUN) as u32,
        crate::platform::rel(W91_STR_G3D_DOSSUN_BRRES) as u32,
    );
    platform::write_u32(actor + 0x540, resource);

    let variant = platform::read_u32(actor + 0x5D0) as usize;
    let model = crate::platform::GuestLocal::new( call2(
        FN_80239E30,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(W91_MDL_NAMES) + variant * 4),
    ));
    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        ((model.as_ptr() as *const u32)) as u32,
        (actor + 0x524) as u32,
        0x60,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x544) as u32);

    let anim = call2(
        FN_8023A120,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(W91_ANM_NAMES) + variant * 4),
    );

    // The export passes the model and the animation as two adjacent words; the
    // pair is laid out as [animation, model] in the frame.
    let mut pair = crate::platform::GuestLocal::new( [anim, *model]);
    call5(
        FN_80167C40,
        (actor + 0x584) as u32,
        pair.as_mut_ptr().add(1) as u32,
        pair.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    call1(FN_800690E0, (actor + 0x524) as u32);

    let mut clip = crate::platform::GuestLocal::new( [anim]);
    call4(
        FN_80167D60,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );

    let weight = read_f32(crate::platform::rel(W91_DAT_80B2CD68)) as f64;
    w91_call_f64_2(
        FN_80169F80,
        weight,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    w91_call_f64_1(FN_80168FE0, weight, (actor + 0x584) as u32);
}

/// Emits the three landing effects and the ground smoke at the actor position.
///
/// The position is `(+0xAC, +0xB0, 5500.0)`. In variant `0` the scale triple is
/// `0.6` and only `Wm_en_dossunfall01` is raised; in variant `1` the scale
/// pointer is null and all three `Wm_en_dossunfall0N` effects are raised. Both
/// paths finish with `Wm_en_sndlandsmk` when the `0x80070720` contact id is
/// `0xC`, and with `Wm_en_landsmoke` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a539c0` at `0x80A539C0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a539c0_FUN_80a539c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x5D0`, `+0xAC`, `+0xB0`, `+0x1EC`.
///
/// # Side effects
/// Spawns between two and five named effects.
///
/// # Safety
/// The actor and its `+0x1EC` contact block must be live.
///
/// # Confidence
/// high - every name, the scale choice and the branch are explicit.
pub unsafe fn fn_80a539c0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(W91_DAT_80B2CDB8)),
    ]);

    if platform::read_u32(actor + 0x5D0) == 0 {
        let scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(W91_DAT_80B2CDE8)); 3]);
        call5(
            FN_8016C890,
            crate::platform::rel(W91_STR_WM_EN_DOSSUNFALL01) as u32,
            0,
            position.as_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
        let kind = call1(FN_80070720, (actor + 0x1EC) as u32) as u16 as i16;
        let name = if kind == 0xC {
            crate::platform::rel(W91_STR_WM_EN_SNDLANDSMK)
        } else {
            crate::platform::rel(W91_STR_WM_EN_LANDSMOKE)
        };
        call5(
            FN_8016C890,
            name as u32,
            0,
            position.as_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
    } else {
        call5(
            FN_8016C890,
            crate::platform::rel(W91_STR_WM_EN_DOSSUNFALL01) as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        call5(
            FN_8016C890,
            crate::platform::rel(W91_STR_WM_EN_DOSSUNFALL02) as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        call5(
            FN_8016C890,
            crate::platform::rel(W91_STR_WM_EN_DOSSUNFALL03) as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        let kind = call1(FN_80070720, (actor + 0x1EC) as u32) as u16 as i16;
        let name = if kind == 0xC {
            crate::platform::rel(W91_STR_WM_EN_SNDLANDSMK)
        } else {
            crate::platform::rel(W91_STR_WM_EN_LANDSMOKE)
        };
        call5(
            FN_8016C890,
            name as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
    }
}

/// Counts the spin delay down and enters the spin state when it expires.
///
/// While the `+0x5DC` countdown is non-zero it is simply decremented. At zero,
/// `0x800978C0(delay[variant], 256.0)` is tested; a non-zero result enters the
/// state slot `0x80B71470` through the class vtable `+0xD4` and zeroes the
/// `+0xEC` timer.
///
/// # Original
/// - Ghidra: `FUN_80a53bd0` at `0x80A53BD0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53bd0_FUN_80a53bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x5DC`, `+0x5D0` and `+0x60`.
///
/// # Side effects
/// Decrements `+0x5DC`, may switch state and writes `+0xEC`.
///
/// # Safety
/// The actor and its class vtable must be valid.
///
/// # Confidence
/// high - the two-`f64` test, the state switch and the timer store are literal.
pub unsafe fn fn_80a53bd0(actor: usize) {
    if platform::read_u8(actor + 0x5DC) == 0 {
        let variant = platform::read_u32(actor + 0x5D0) as usize;
        if w90_call2_f64x2(
            FN_800978C0,
            read_f32(crate::platform::rel(W91_DAT_80B2CDF0) + variant * 4) as f64,
            read_f32(crate::platform::rel(W91_DAT_80B2CDF8)) as f64,
        ) != 0
        {
            w90_set_state(actor, crate::platform::rel(W91_STATE_80B71470));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W91_DAT_80B2CD68))));
        }
    } else {
        let left = platform::read_u8(actor + 0x5DC).wrapping_sub(1);
        platform::write_u8(actor + 0x5DC, left);
    }
}

/// Advances to the `0x80B714B0` state once the current clip has finished.
///
/// The `+0x584` holder is queried with `0x80169020`; a non-zero answer switches
/// state through the class vtable `+0xD4`. The holder is then released through
/// its own vtable slot `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80a53ca0` at `0x80A53CA0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53ca0_FUN_80a53ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor with the animation holder at `+0x584`.
///
/// # Side effects
/// May switch state; always advances the holder.
///
/// # Safety
/// The actor, its class vtable and the holder must be valid.
///
/// # Confidence
/// high - the finish test, the state switch and the holder call are literal.
pub unsafe fn fn_80a53ca0(actor: usize) {
    if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        w90_set_state(actor, crate::platform::rel(W91_STATE_80B714B0));
    }
    w91_holder_release(actor + 0x584);
}

/// Advances to the `0x80B71530` state once the current clip has finished.
///
/// Byte-for-byte the same shape as [`fn_80a53ca0`]; only the destination state
/// slot differs.
///
/// # Original
/// - Ghidra: `FUN_80a53de0` at `0x80A53DE0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53de0_FUN_80a53de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor with the animation holder at `+0x584`.
///
/// # Side effects
/// May switch state; always advances the holder.
///
/// # Safety
/// The actor, its class vtable and the holder must be valid.
///
/// # Confidence
/// high - same literal sequence as [`fn_80a53ca0`].
pub unsafe fn fn_80a53de0(actor: usize) {
    if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        w90_set_state(actor, crate::platform::rel(W91_STATE_80B71530));
    }
    w91_holder_release(actor + 0x584);
}

/// Resolves the wall/ground contact of the falling `dossun`.
///
/// After the base update, `0x80072BC0` reports the `+0x1EC` contact word. In
/// mode `1` a `0x8000` bit zeroes the `+0xEC` timer. In mode `2` the
/// `0x400000` bit is forced on. With that bit clear the actor enters the
/// `0x80B71570` state, arms the `0x40` countdown and requests the camera/rumble
/// effect; with the bit set it sets the `+0x5BC` flag, calls `0x8006D000` on
/// the contact block (role unknown: no export) and requests the same effect.
/// Both paths then emit the landing effects
/// through [`fn_80a539c0`] and the sound `0x211`/`0x212` (variant `0`/`1`).
///
/// # Original
/// - Ghidra: `FUN_80a53e70` at `0x80A53E70` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53e70_FUN_80a53e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x5D4`, `+0x5D0`, `+0x1EC` and `+0xAC`.
///
/// # Side effects
/// May switch state, writes `+0xEC`, `+0x5DC`, `+0x5BC`, emits effects and one
/// sound.
///
/// # Safety
/// The actor, its class vtable, the sound manager and the contact block must be
/// valid.
///
/// # Confidence
/// medium - every branch and store is literal; the base update `0x8006CDE0`
/// prints no argument, so it is called with the actor's `r3`.
pub unsafe fn fn_80a53e70(actor: usize) {
    // inferred: the export prints no argument for either base update.
    call1(FN_8006CDE0, actor as u32);
    call1(FN_8006CD40, actor as u32);

    let mut flags = call1(FN_80072BC0, (actor + 0x1EC) as u32);
    if flags != 0 {
        if platform::read_u32(actor + 0x5D4) == 1 && (flags & 0x8000) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W91_DAT_80B2CD68))));
        }
        let timer = platform::read_u32(crate::platform::rel(W91_DAT_80B2CD68));
        if platform::read_u32(actor + 0x5D4) == 2 {
            flags |= 0x40_0000;
        }
        if (flags & 0x40_0000) == 0 {
            w90_set_state(actor, crate::platform::rel(W91_STATE_80B71570));
            platform::write_u8(actor + 0x5DC, 0x40);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(timer));
            call5(FN_800D8C60, platform::read_u32(DAT_8042A008), 0, 1, 0, 0);
        } else {
            platform::write_u32(actor + 0x5BC, 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(timer));
            call5(FN_800D8C60, platform::read_u32(DAT_8042A008), 0, 1, 0, 0);
            call1(FN_8006D000, (actor + 0x1EC) as u32);
        }

        fn_80a539c0(actor);

        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        let id = if platform::read_u32(actor + 0x5D0) == 0 {
            0x211
        } else {
            0x212
        };
        call4(
            FN_80197F00,
            platform::read_u32(DAT_80429D5C),
            id,
            point.as_ptr() as u32,
            0,
        );
    }
}

/// Counts the fall countdown down and enters the wait state at `0x20`.
///
/// At zero the actor switches to `0x80B715B0` immediately. Otherwise the
/// `+0x5DC` byte is decremented and, when it reaches `0x20`, the mode byte
/// `+0x5B8` is raised to `3`. The animation holder is advanced either way.
///
/// # Original
/// - Ghidra: `FUN_80a54010` at `0x80A54010` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54010_FUN_80a54010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x5DC`, writes `+0x5B8`.
///
/// # Side effects
/// May switch state, writes `+0x5DC`/`+0x5B8` and advances the holder.
///
/// # Safety
/// The actor, its class vtable and the holder must be valid.
///
/// # Confidence
/// high - the branch, the `0x20` comparison and the holder call are literal.
pub unsafe fn fn_80a54010(actor: usize) {
    if platform::read_u8(actor + 0x5DC) == 0 {
        w90_set_state(actor, crate::platform::rel(W91_STATE_80B715B0));
    } else {
        let left = platform::read_u8(actor + 0x5DC).wrapping_sub(1);
        platform::write_u8(actor + 0x5DC, left);
        if left == 0x20 {
            platform::write_u8(actor + 0x5B8, 3);
        }
    }
    w91_holder_release(actor + 0x584);
}

/// Enters the `0x80B71430` attack state when the ground is reached.
///
/// The `+0xEC` timer is set to `0.875`, the base update runs, and
/// `0x8006EF40(+0x1EC, 0)` (the landing probe) selects the switch: on a
/// non-zero result the actor enters `0x80B71430` and arms the `0xC` countdown.
///
/// # Original
/// - Ghidra: `FUN_80a540b0` at `0x80A540B0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a540b0_FUN_80a540b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x1EC`.
///
/// # Side effects
/// Writes `+0xEC`/`+0x5DC` and may switch state.
///
/// # Safety
/// The actor, its class vtable and the physics block must be valid.
///
/// # Confidence
/// medium - the probe, the state switch and both stores are literal; the base
/// update `0x8006CD40` prints no argument in this export, so the actor is
/// passed in `r3` as in every sibling.
pub unsafe fn fn_80a540b0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W91_DAT_80B2CE08))));
    // inferred: same base update as fn_80a53e70; the export omits r3 here.
    call1(FN_8006CD40, actor as u32);
    if call2(FN_8006EF40, (actor + 0x1EC) as u32, 0) != 0 {
        w90_set_state(actor, crate::platform::rel(W91_STATE_80B71430));
        platform::write_u8(actor + 0x5DC, 0x0C);
    }
}

/// Resets the actor for the wait/fall state and fires the entry sound.
///
/// Clears both halfword angles `+0x100`/`+0x102`, requests sound `0x20F`
/// (variant `0`) or `0x210` (variant `1`), refreshes the embedded object at
/// `+0x148` with `0x8008C380`, seeds `+0xB4` (`4500.0`), `+0xF8` (`-8.0`) and
/// `+0xEC` (`2.0`), picks the per-variant speed `-0.25` (`dossun_big`) or
/// `-0.2` (`dossun`) into `+0x114`, and stores the halfword state id `0x0D` at
/// `+0x500`.
///
/// # Original
/// - Ghidra: `FUN_80a54120` at `0x80A54120` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54120_FUN_80a54120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor whose variant is read from `+0x5D0`.
///
/// # Side effects
/// Writes seven fields and emits one sound.
///
/// # Safety
/// The actor, its `+0x148` object and the sound manager must be valid.
///
/// # Confidence
/// high - all nine stores, the two sound ids and the variant branch are
/// literal; the constant values were read from the ELF.
pub unsafe fn fn_80a54120(actor: usize) {
    // unknown: 0x800A16A0 is a per-frame bookkeeping call with no visible
    // field writes of its own.
    call1(FN_800A16A0, actor as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);

    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    let id = if platform::read_u32(actor + 0x5D0) == 0 {
        0x20F
    } else {
        0x210
    };
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        id,
        point.as_ptr() as u32,
        0,
    );

    call1(FN_8008C380, (actor + 0x148) as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W91_DAT_80B2CE0C))));
    let speed = if platform::read_u32(actor + 0x5D0) == 1 {
        crate::platform::rel(W91_DAT_80B2CD88)
    } else {
        crate::platform::rel(W91_DAT_80B2CE10)
    };
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(speed)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W91_DAT_80B2CD84))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W91_DAT_80B2CE14))));
    platform::write_u16(actor + 0x500, 0x0D);
}

// --- 131b.11 `0x80A53850` rail-record snap plus surface-crossing effect -----

/// Emits the surface-crossing effect when the record height lies between the
/// actor's two heights.
///
/// The `0x50`-entry record table behind `0x8042A100` is asked for the nearest
/// record to `(this+0xAC, this+0xB0)` on the `+0x38F` layer; a matched kind of
/// `1` sets bit 0 of the flag word. The stage object at `0x80429DD0` contributes
/// bit 1 and its `+0x8FEC4` surface height when its `+0x9002C` mode byte is `3`.
/// The record height then replaces or is raised by the surface height, and when
/// the result falls inside the half-open interval spanned by `+0xBC` and `+0xB0`
/// the effect `0x80065DC0` is emitted at `x + dx` with scale `0.7` (or `1.0` and
/// `dx = 16.0` when `+0x5D0` is set), `dx` flipping with the `+0xE8` sign.
///
/// # Original
/// - Ghidra: `FUN_80a53850` at `0x80A53850` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53850_FUN_80a53850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC`/`+0xB0`/`+0xBC` the position and second height,
///   `+0xE8` x speed, `+0x38F` layer byte, `+0x5D0` variant word.
///
/// # Side effects
/// One record-table scan and at most one effect request.
///
/// # Safety
/// The record table, the stage object and the effect manager must be live.
///
/// # Confidence
/// medium - every store, branch, constant and call argument is literal, and the
/// surface offset is pinned by the raw `addis 9` + `-0x13C` pair to `+0x8FEC4`
/// (the specification's `+0x8FEF0`); only the *roles* of `+0x9002C`
/// (`// inferred: stage mode`) and `+0x8FEC4` (`// inferred: surface height`)
/// are inferred from the `== 3` gate and the max/replace arithmetic.
pub unsafe fn fn_80a53850(this: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::write_u32(point.as_mut_ptr() as usize, crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    platform::write_u32(
        point.as_mut_ptr() as usize + 4,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
    );

    let mut pair = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut height = crate::platform::GuestLocal::new( [0u32; 1]);
    let mut angle = crate::platform::GuestLocal::new( [0u32; 1]);
    let kind = call6(
        0x800E_B930,
        platform::read_u32(0x8042_A100),
        point.as_ptr() as u32,
        pair.as_mut_ptr() as u32,
        height.as_mut_ptr() as u32,
        angle.as_mut_ptr() as u32,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    ) as u8;

    let mut flags: u8 = if kind == 1 { 1 } else { 0 };
    let stage = platform::read_u32(0x8042_9DD0) as usize;
    let mut surface = 0f32;
    if platform::read_u8(stage + 0x9002C) == 3 {
        surface = read_f32(stage + 0x8FEC4);
        flags |= 2;
    }

    let mut record_height = read_f32(height.as_ptr() as usize);
    if flags == 2 {
        record_height = surface;
    } else if flags == 3 && record_height <= surface {
        record_height = surface;
    }

    let lower = crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y();
    let upper = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    if flags != 0
        && ((lower <= record_height && record_height < upper)
            || (upper <= record_height && record_height < lower))
    {
        let mut scale = read_f32(crate::platform::rel(0x80B2_CDD8));
        let mut dx = read_f32(crate::platform::rel(0x80B2_CDDC));
        if platform::read_u32(this + 0x5D0) != 0 {
            scale = read_f32(crate::platform::rel(0x80B2_CD80));
            dx = read_f32(crate::platform::rel(0x80B2_CDE0));
        }
        if crate::game::layouts::DBaseActor::at(this as usize).speed().x() < read_f32(crate::platform::rel(0x80B2_CD68)) {
            dx = -dx;
        }

        let mut emit = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = emit.as_mut_ptr() as usize;
        write_f32(base, crate::game::layouts::DBaseActor::at(this as usize).pos().x() + dx);
        write_f32(base + 4, record_height);
        write_f32(base + 8, read_f32(crate::platform::rel(0x80B2_CDE4)));
        // unknown: `0x80065DC0`'s sound id is descended from the caller's
        // `+4` word and is not printed by the export.
        call3_f64(0x8006_5DC0, scale as f64, this as u32, base as u32);
    }
}
