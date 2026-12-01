//! `daEnCrasher_c`: 13 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `Walk` entry: bind the `walk` clip and seed the wander timer.
///
/// # Original
/// - Ghidra: `FUN_80a48b20` at `0x80A48B20` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48b20_FUN_80a48b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip, writes `+0xE8`, `+0x688` and `+0x696`, and draws one
/// random number.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the guard, the per-side speed and the random timer are literal.
pub unsafe fn fn_80a48b20(actor: usize) {
    if platform::read_u32(actor + 0x658) != 0 {
        fn_80a48520(actor, 0);
    }

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W109_SPEED_SIDES) + w109_side(actor) * 4));

    let random = call1(FN_800B2EE0, 0x40);
    platform::write_u16(actor + 0x688, ((random & 0x3F) + 0x60) as u16);
    platform::write_u16(actor + 0x696, 0);
}

/// `Walk` frame: steer along the side angle, clamp laterally and pick the next
/// state.
///
/// The base motion runs, the side angle is stepped, a ground contact zeroes the
/// vertical speed and switches to `Turn`. A target that is in `AttackWalk`
/// inside the `240.0`/`80.0` proximity also turns. The actor is clamped to
/// `+0x678 +/- 48.0`; reaching either bound turns as well. When the `+0x688`
/// wander timer expires and the target is in `AttackWalk`, a fresh `0x20..0x5F`
/// timer is drawn and the actor waits; otherwise the timer is decremented. The
/// model slot steps last.
///
/// # Original
/// - Ghidra: `FUN_80a48ba0` at `0x80A48BA0` (596 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48ba0_FUN_80a48ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0xAC`, `+0xEC`, `+0x688`, `+0x102`; may switch state.
///
/// # Safety
/// The physics body, the animation holder and the class vtable must be live.
///
/// # Confidence
/// medium - every branch and constant is literal; the `+0x394` query's role is
/// inferred from [`fn_80a487e0`], which uses the same shape.
pub unsafe fn fn_80a48ba0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    fn_80a48a20(
        actor,
        read_i16(W109_MAIN_SIDE_ANGLES + w109_side(actor) * 2) as i32,
        0x400,
    );

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_ZERO)));
    }
    if call2(FN_8006FA40, (actor + 0x1EC) as u32, 0) != 0 {
        w109_set_state(actor, crate::platform::rel(W109_STATE_TURN));
    }

    if call3_f64_f64(
        FN_800978C0,
        read_f32(crate::platform::rel(W109_PROXIMITY)) as f64,
        read_f32(crate::platform::rel(W109_EIGHTY)) as f64,
        actor as u32,
    ) != 0
    {
        if w109_matches(actor, crate::platform::rel(W109_STATE_ATTACK_WALK)) != 0 {
            w109_set_state(actor, crate::platform::rel(W109_STATE_TURN));
        }
    }

    let clamp = read_f32(crate::platform::rel(W109_LATERAL_CLAMP));
    let center = read_f32(actor + 0x678);
    let low = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() <= center - clamp;
    if low {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(center - clamp);
    }
    let high = center + clamp <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    if high {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(center + clamp);
    }
    if low || high {
        if w109_matches(actor, crate::platform::rel(W109_STATE_ATTACK_WALK)) != 0 {
            w109_set_state(actor, crate::platform::rel(W109_STATE_TURN));
        }
    }

    if platform::read_u16(actor + 0x688) == 0 {
        if w109_matches(actor, crate::platform::rel(W109_STATE_ATTACK_WALK)) != 0 {
            let random = call1(FN_800B2EE0, 0x40);
            platform::write_u16(actor + 0x688, ((random & 0x3F) + 0x20) as u16);
            w109_set_state(actor, crate::platform::rel(W109_STATE_WAIT));
        }
    } else {
        let left = platform::read_u16(actor + 0x688).wrapping_sub(1);
        platform::write_u16(actor + 0x688, left);
    }

    invoke_slot(actor + 0x544, 0x1C);
}

/// `Turn` frame: aim to the side angle or fall back to `Walk`.
///
/// With `+0x65C` clear, the `main.dol` side pair is tested and a hit switches to
/// `Walk`; otherwise the side angle is stepped with `0x800`. The model slot
/// steps last.
///
/// # Original
/// - Ghidra: `FUN_80a48e40` at `0x80A48E40` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48e40_FUN_80a48e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0xEC`/`+0x102`; may switch state.
///
/// # Safety
/// The physics body and the class vtable must be live.
///
/// # Confidence
/// medium - both branches are literal; the angle helper's extra arguments are
/// restored from its other call sites.
pub unsafe fn fn_80a48e40(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_ZERO)));
    }
    call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);

    if platform::read_u32(actor + 0x65C) == 0 {
        if call3(
            FN_80097B30,
            actor as u32,
            W109_MAIN_SIDE_ANGLES as u32,
            (W109_MAIN_SIDE_ANGLES + 4) as u32,
        ) != 0
        {
            w109_set_state(actor, crate::platform::rel(W109_STATE_WALK));
        }
    } else {
        fn_80a48a20(
            actor,
            read_i16(W109_MAIN_SIDE_ANGLES + w109_side(actor) * 2) as i32,
            0x800,
        );
    }

    invoke_slot(actor + 0x544, 0x1C);
}

/// `Wait` entry: bind the `wait` clip and clear the wait phase.
///
/// # Original
/// - Ghidra: `FUN_80a48f20` at `0x80A48F20` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48f20_FUN_80a48f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and clears `+0x68A`, `+0x68C`, `+0x696`, `+0xE8`, `+0xEC`.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder call and every store are literal.
pub unsafe fn fn_80a48f20(actor: usize) {
    platform::write_u16(actor + 0x696, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W109_ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_ZERO)));
    fn_80a48520(actor, 1);
    platform::write_u16(actor + 0x68C, 0);
    platform::write_u16(actor + 0x68A, 0);
}

/// `Wait` frame: a four-phase look-around before returning to `Turn` or
/// `AttackJump`.
///
/// Phase `0` steps the tilt back to `0`. Phase `1` sweeps `+0x682` up in
/// `0x400` steps and drives `+0x680`; past `0x4000` it may arm `AttackJump`
/// (`+0x68C = 3`) when the target is inside the proximity and on the other
/// side, and `+0x680` follows the negative mirror. Phase `2` is the mirror
/// sweep. Phase `3` raises `+0x686`, clears `+0x6A1`/`+0x680` and switches to
/// `AttackJump`; any other phase clears the same pair and switches to `Turn`,
/// restoring the side byte afterwards. `+0x68A` gates the whole block and is
/// decremented while non-zero. The model slot steps last.
///
/// # Original
/// - Ghidra: `FUN_80a48f90` at `0x80A48F90` (672 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a48f90_FUN_80a48f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes the tilt, `+0x680..+0x68C`, `+0x6A1`; may switch state.
///
/// # Safety
/// The physics body, the animation holder and the class vtable must be live.
///
/// # Confidence
/// medium - the four phases and every constant are literal; the yaw
/// accumulator names and the `0x800978C0` proximity role are inferred.
pub unsafe fn fn_80a48f90(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_ZERO)));
    }
    call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);

    if platform::read_u16(actor + 0x68A) == 0 {
        let phase = platform::read_u16(actor + 0x68C);
        if phase == 0 {
            let mut angle = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16); 8]);
            let reached = call3(FN_8015F4F0, angle.as_mut_ptr() as u32, 0, 0x400);
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle[0]) as i16);
            if reached != 0 {
                platform::write_u16(actor + 0x68C, 1);
                platform::write_u16(actor + 0x682, 0);
                platform::write_u16(actor + 0x68A, 8);
                platform::write_u8(actor + 0x6A1, 1);
            }
        } else if phase == 1 {
            let sweep = platform::read_u16(actor + 0x682).wrapping_add(0x400);
            platform::write_u16(actor + 0x682, sweep);
            if sweep < 0x8000 {
                if sweep < 0x4001 {
                    platform::write_u16(actor + 0x680, sweep);
                } else {
                    if call3_f64_f64(
                        FN_800978C0,
                        read_f32(crate::platform::rel(W109_PROXIMITY)) as f64,
                        read_f32(crate::platform::rel(W109_EIGHTY)) as f64,
                        actor as u32,
                    ) != 0
                        && call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) == 0
                    {
                        platform::write_u16(actor + 0x68C, 3);
                        platform::write_u16(actor + 0x68A, 0x20);
                    }
                    let mirror = (0x8000i32 + sweep as i32).wrapping_neg() as u16;
                    platform::write_u16(actor + 0x680, mirror);
                }
            } else {
                platform::write_u16(actor + 0x680, 0);
                platform::write_u16(actor + 0x682, 0);
                platform::write_u16(actor + 0x68A, 0x10);
                platform::write_u16(actor + 0x68C, 2);
            }
        } else if phase == 2 {
            let sweep = platform::read_u16(actor + 0x682).wrapping_add(0x400);
            platform::write_u16(actor + 0x682, sweep);
            if sweep < 0x8000 {
                if sweep < 0x4001 {
                    platform::write_u16(actor + 0x680, sweep.wrapping_neg());
                } else {
                    if call3_f64_f64(
                        FN_800978C0,
                        read_f32(crate::platform::rel(W109_PROXIMITY)) as f64,
                        read_f32(crate::platform::rel(W109_EIGHTY)) as f64,
                        actor as u32,
                    ) != 0
                        && call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) != 0
                    {
                        platform::write_u16(actor + 0x68C, 3);
                        platform::write_u16(actor + 0x68A, 0x20);
                    }
                    platform::write_u16(actor + 0x680, 0x8000u16.wrapping_add(sweep));
                }
            } else {
                platform::write_u16(actor + 0x680, 0);
                platform::write_u16(actor + 0x68A, 0x10);
                platform::write_u16(actor + 0x68C, 4);
            }
        } else if phase == 3 {
            platform::write_u16(actor + 0x686, 1);
            platform::write_u8(actor + 0x6A1, 0);
            platform::write_u16(actor + 0x680, 0);
            w109_set_state(actor, crate::platform::rel(W109_STATE_ATTACK_JUMP));
        } else {
            platform::write_u8(actor + 0x6A1, 0);
            platform::write_u16(actor + 0x680, 0);
            let side = crate::game::layouts::DActor::at(actor as usize).facing();
            w109_set_state(actor, crate::platform::rel(W109_STATE_TURN));
            crate::game::layouts::DActor::at(actor as usize).set_facing(side);
        }
    } else {
        let left = platform::read_u16(actor + 0x68A).wrapping_sub(1);
        platform::write_u16(actor + 0x68A, left);
    }

    invoke_slot(actor + 0x544, 0x1C);
}

/// `AttackJump` entry: bind the `run` clip and arm the jump.
///
/// # Original
/// - Ghidra: `FUN_80a49230` at `0x80A49230` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a49230_FUN_80a49230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and writes `+0xE8`, `+0xEC`, `+0x638`, `+0x644`, `+0x670`,
/// `+0x696` and possibly `+0x65C`.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder, the two speeds and the record words are literal.
pub unsafe fn fn_80a49230(actor: usize) {
    platform::write_u16(actor + 0x696, 1);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W109_ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_TWO)));
    fn_80a48520(actor, 2);
    platform::write_u32(actor + 0x670, 0);
    platform::write_u32(actor + 0x638, 4);
    platform::write_u32(actor + 0x644, 5);

    let side = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
    if crate::game::layouts::DActor::at(actor as usize).facing() == side {
        platform::write_u32(actor + 0x65C, 1);
    }
}

/// `AttackJump` frame: track the side, land into `AttackWalk` and recoil on a
/// forward hit.
///
/// A side change sets `+0x686` and clears `+0x65C`. A ground contact zeroes the
/// vertical speed and switches to `AttackWalk`; a positive `0x8006EF40` answer
/// sets `-2.0`. The side angle is then stepped, the pending side test is
/// consumed, the model slot steps and the strike-frame sound tick runs.
///
/// # Original
/// - Ghidra: `FUN_80a492d0` at `0x80A492D0` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a492d0_FUN_80a492d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0x348`, `+0x686`, `+0x65C`, `+0xEC`, `+0x102`; may switch state and
/// play a sound.
///
/// # Safety
/// The physics body, the animation holder and the class vtable must be live.
///
/// # Confidence
/// high - the side test, the ground/recoil branches and the two helper calls
/// are literal.
pub unsafe fn fn_80a492d0(actor: usize) {
    let previous = crate::game::layouts::DActor::at(actor as usize).facing();
    let side = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    if previous != side {
        platform::write_u16(actor + 0x686, 1);
        platform::write_u32(actor + 0x65C, 0);
    }

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let grounded = call1(FN_80072BC0, (actor + 0x1EC) as u32);
    if grounded != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_ZERO)));
        w109_set_state(actor, crate::platform::rel(W109_STATE_ATTACK_WALK));
    }
    if call2(FN_8006EF40, (actor + 0x1EC) as u32, grounded) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_RECOIL)));
    }
    call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);

    fn_80a48a20(
        actor,
        read_i16(crate::platform::rel(W109_ANGLE_SIDES) + w109_side(actor) * 2) as i32,
        0x400,
    );
    fn_80a48970(actor, 1);
    invoke_slot(actor + 0x544, 0x1C);
    fn_80a48730(actor);
}

/// `AttackWalk` entry: bind the `run` clip and seed the attack timers.
///
/// # Original
/// - Ghidra: `FUN_80a493f0` at `0x80A493F0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a493f0_FUN_80a493f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and writes eight actor fields plus the animation clock.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder, the timers and the clock store are literal.
pub unsafe fn fn_80a493f0(actor: usize) {
    platform::write_u16(actor + 0x696, 1);
    write_f32(actor + 0x674, read_f32(crate::platform::rel(W109_ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W109_ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_ZERO)));
    platform::write_u16(actor + 0x690, 0);
    platform::write_u16(actor + 0x69A, 0x60);
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(read_f32(crate::platform::rel(W109_ATTACK_RATE)));
    fn_80a48520(actor, 2);
    platform::write_u32(actor + 0x670, 0);
    call2_f64(
        FN_801680E0,
        read_f32(actor + 0x674) as f64,
        (actor + 0x584) as u32,
    );
}

/// `AttackWalk` frame: the main attack step of `daEnCrasher_c`.
///
/// The actor is the incoming `r3` (`stw r0,0x644(r3)` before the save helper's
/// register is reused), and
/// `+0x644` receives the packed record id `0x11804101`. A side change arms the
/// `+0x69C` debounce, whose expiry flips `+0x348` and raises `+0x686`. The
/// `+0x690` and `+0x69A` clocks tick, the `+0x674` clamp step runs at zero
/// `+0x690`, `+0xF4` follows the side table and the base motion runs. Input
/// bit `0x100` reloads `+0x690 = 8`, clears `+0x674` and writes `+0xE8 = 0`,
/// `+0x69A = 0x30`. With `+0x686` clear, a target in `AttackWalk` that is
/// outside the proximity sets `+0x65C` and switches to `Walk` (no ground
/// contact) or `ChangeWalkWait` (contacted), latches `+0x678` and skips the
/// aim/test tail. The model slot steps, and the sound tick runs only when the
/// state did not change.
///
/// # Original
/// - Ghidra: `FUN_80a49490` at `0x80A49490` (692 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a49490_FUN_80a49490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair.
///
/// # Arguments
/// * `actor` - the live `daEnCrasher_c` object (`r3`).
///
/// # Side effects
/// Writes about fifteen actor fields, may switch state, and requests sounds.
///
/// # Safety
/// `actor`, the physics body and the class vtable must be live.
///
/// # Confidence
/// medium - every branch and constant is literal; the input-bit role is
/// inferred from the `0x100` test.
pub unsafe fn fn_80a49490(actor: usize) {
    platform::write_u32(actor + 0x644, 0x1180_4101);

    let side = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
    if side != platform::read_u8(actor + 0x348) && platform::read_u16(actor + 0x69C) == 0 {
        if fn_80a488b0(actor) == 0 {
            platform::write_u16(actor + 0x69C, 0x20);
        } else {
            platform::write_u16(actor + 0x69C, 1);
        }
    }

    if platform::read_u16(actor + 0x69C) != 0 {
        let left = platform::read_u16(actor + 0x69C).wrapping_sub(1);
        platform::write_u16(actor + 0x69C, left);
        if left == 0 {
            let previous = platform::read_u8(actor + 0x348);
            let now = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
            platform::write_u8(actor + 0x348, now);
            if previous != now {
                platform::write_u16(actor + 0x686, 1);
            }
        }
    }

    if platform::read_u16(actor + 0x690) != 0 {
        let left = platform::read_u16(actor + 0x690).wrapping_sub(1);
        platform::write_u16(actor + 0x690, left);
    }
    if platform::read_u16(actor + 0x69A) == 0 {
        platform::write_u16(actor + 0x69A, 0x60);
    } else {
        let left = platform::read_u16(actor + 0x69A).wrapping_sub(1);
        platform::write_u16(actor + 0x69A, left);
    }

    if platform::read_u16(actor + 0x690) == 0 {
        // observed: `lfs f1,0x164(r31)` loads the `0.125f` step as a single;
        // wave 155 passes it at f32 width because `fn_80a48940` consumes it
        // with `fadds`.
        let delta = read_f32(crate::platform::rel(W109_DAMAGE_STEP));
        let _ = w155_call_fu(crate::platform::rel(W109_FN_80A48940), delta, actor as u32);
    }

    write_f32(
        actor + 0xF4,
        read_f32(crate::platform::rel(W109_TURN_SPEEDS) + w109_side(actor) * 4),
    );
    if platform::read_u16(actor + 0x690) == 0 {
        call1(FN_8006CD90, actor as u32);
    }

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(W109_ZERO)));
    }

    let flags = call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);
    if flags != 0 {
        if flags & 0x100 != 0 {
            platform::write_u16(actor + 0x690, 8);
            write_f32(actor + 0x674, read_f32(crate::platform::rel(W109_ZERO)));
        }
        write_f32(actor + 0xE8, read_f32(crate::platform::rel(W109_ZERO)));
        platform::write_u16(actor + 0x69A, 0x30);
    }

    let mut switched = false;
    if platform::read_u16(actor + 0x686) == 0
        && call3_f64_f64(
            FN_800978C0,
            read_f32(crate::platform::rel(W109_PROXIMITY)) as f64,
            read_f32(crate::platform::rel(W109_EIGHTY)) as f64,
            actor as u32,
        ) == 0
        && w109_matches(actor, crate::platform::rel(W109_STATE_ATTACK_WALK)) != 0
    {
        platform::write_u32(actor + 0x65C, 1);
        if flags == 0 {
            w109_set_state(actor, crate::platform::rel(W109_STATE_WALK));
        } else {
            w109_set_state(actor, crate::platform::rel(W109_STATE_CHANGE_WALK_WAIT));
        }
        switched = true;
        write_f32(actor + 0x678, read_f32(actor + 0xAC));
    }

    if !switched {
        fn_80a48a20(
            actor,
            read_i16(crate::platform::rel(W109_ANGLE_SIDES) + w109_side(actor) * 2) as i32,
            0x400,
        );
        fn_80a48970(actor, 1);
    }

    invoke_slot(actor + 0x544, 0x1C);
    if !switched {
        fn_80a48730(actor);
    }
}

/// `ChangeWalkWait` entry: bind the `walk` clip and hold it for four frames.
///
/// # Original
/// - Ghidra: `FUN_80a49750` at `0x80A49750` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a49750_FUN_80a49750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and writes `+0x660`.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder call and the timer store are literal.
pub unsafe fn fn_80a49750(actor: usize) {
    fn_80a48520(actor, 0);
    platform::write_u32(actor + 0x660, 4);
}

/// `ChangeWalkWait` frame: hold the walk clip, then resume `Walk`.
///
/// # Original
/// - Ghidra: `FUN_80a497a0` at `0x80A497A0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a497a0_FUN_80a497a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0x660`, `+0xEC`, `+0x102`; may switch state.
///
/// # Safety
/// The physics body, the animation holder and the class vtable must be live.
///
/// # Confidence
/// high - the timer, the ground probe and the switch are literal.
pub unsafe fn fn_80a497a0(actor: usize) {
    invoke_slot(actor + 0x544, 0x1C);

    if platform::read_u32(actor + 0x660) != 0 {
        let left = platform::read_u32(actor + 0x660) - 1;
        platform::write_u32(actor + 0x660, left);
    }

    fn_80a48a20(
        actor,
        read_i16(W109_MAIN_SIDE_ANGLES + w109_side(actor) * 2) as i32,
        0x400,
    );
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_ZERO)));
    }
    call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);

    if platform::read_u32(actor + 0x660) == 0 {
        w109_set_state(actor, crate::platform::rel(W109_STATE_WALK));
    }
}

/// `Damege` entry: bind the `damage` clip and queue an eight-frame tail.
///
/// # Original
/// - Ghidra: `FUN_80a49860` at `0x80A49860` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a49860_FUN_80a49860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Rebinds the clip and writes `+0x102`, `+0x69E`, `+0xE8`, `+0xEC`.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - the binder, the angle reset and the two speeds are literal.
pub unsafe fn fn_80a49860(actor: usize) {
    fn_80a48520(actor, 3);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    platform::write_u16(actor + 0x69E, 8);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W109_ZERO)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_ZERO)));
}

/// `Damege` frame: wait out the damage tail, then attack back.
///
/// The base motion and the ground probe run (`+0xEC = 0` on contact). While the
/// animation holder and the owner pair still report a finished clip, `+0x69E`
/// ticks down; at zero the trail is cleared, `+0x65C` is set and the actor
/// switches to `AttackWalk`. The owner pair's `+0x14` slot and the model slot
/// step last.
///
/// # Original
/// - Ghidra: `FUN_80a498c0` at `0x80A498C0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a498c0_FUN_80a498c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `daEnCrasher_c` actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x69E`, `+0x65C`; may switch state.
///
/// # Safety
/// Both animation objects and the class vtable must be live.
///
/// # Confidence
/// high - the three-part guard, the tail countdown and the switch are literal.
pub unsafe fn fn_80a498c0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W109_ZERO)));
    }

    if call1(FN_80169020, (actor + 0x584) as u32) != 0
        && call2(W109_FN_80166320, (actor + 0x5BC) as u32, 0) != 0
    {
        if platform::read_u16(actor + 0x69E) != 0 {
            let left = platform::read_u16(actor + 0x69E).wrapping_sub(1);
            platform::write_u16(actor + 0x69E, left);
        }
        if platform::read_u16(actor + 0x69E) == 0 {
            call1(FN_8008C330, (actor + 0x148) as u32);
            platform::write_u32(actor + 0x65C, 1);
            w109_set_state(actor, crate::platform::rel(W109_STATE_ATTACK_WALK));
        }
    }

    invoke_slot(actor + 0x5BC, 0x14);
    invoke_slot(actor + 0x544, 0x1C);
}
