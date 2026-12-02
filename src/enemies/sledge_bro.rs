//! `daEnHimanBros_c`: 25 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// ---------------------------------------------------------------------------
// 18a. `daEnHimanBros_c` per-state handlers (`0x80A746E0..0x80A75520`)
// ---------------------------------------------------------------------------
//
// These nine functions all begin with the `+0x544` holder step
// (`vtable +0x1C`), and most continue with the shared base update
// `0x8006CDE0`, the second base step `0x800955F0` and the `+0x1EC` ground
// probe `0x80072BC0`. That trio is identical in the `daEnHanachan_c` handlers
// translated in wave 15; only the state machine that follows differs.

/// `daEnHimanBros_c` walk handler: faces the actor, then picks `Turn` or the
/// next attack.
///
/// `// inferred:` this is the `Walk` state's handler. The evidence is the flow:
/// a facing mismatch enters `Turn`, and the countdown ends in `Attack` or
/// `Jump_St`.
///
/// The visible flow is:
///
/// 1. step the `+0x544` holder and run both base updates;
/// 2. when the `+0x1EC` probe reports ground contact, reload the vertical
///    field `+0xEC` with `0.0` (`0x80B2DC48`);
/// 3. if the second probe `0x8006FA40(+0x1EC, 0)` fails and the x position
///    `+0xAC` is still within `10.0` of `+0x6D4`, keep the facing sign at
///    `+0xE8`; otherwise negate it;
/// 4. at clip frames `12.0` and `29.0` emit the ground smoke through
///    [`fn_80a74410`] at `+0x698` or `+0x6A4`;
/// 5. compare the live direction `0x80096240(actor, +0xAC)` with the side byte
///    `+0x348`. A mismatch enters `StateID_Turn` and steps the `+0x394`
///    holder. A match runs the stage-bounds test [`fn_80a73e20`]; when it
///    passes, `+0x67C` is decremented and, at zero, [`fn_80a73fd0`] chooses
///    `Attack` or `Jump_St`.
///
/// # Original
/// - Ghidra: `FUN_80a746e0` at `0x80A746E0` (416 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a746e0_FUN_80a746e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnHimanBros_c` instance with the holders at `+0x544` and
///   `+0x584`, the physics object at `+0x1EC` and the countdown at `+0x67C`.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC` and `+0x67C`; may spawn one smoke effect and change
/// state once.
///
/// # Safety
/// The two holders, the physics object and the class vtable must be valid.
///
/// # Confidence
/// high - every guard, store and call is explicit; the state label comes from
/// the `Walk`/`Turn` registrations in the `0x80A75800` table.
pub unsafe fn fn_80a746e0(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let grounded = call1(FN_80072BC0, (actor + 0x1EC) as u32);
    if grounded != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2DC48))));
    }

    let contact = call2(FN_8006FA40, (actor + 0x1EC) as u32, 0);
    let inside_tolerance = contact == 0
        && (crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - read_f32(actor + 0x6D4)).abs()
            < read_f32(crate::platform::rel(DAT_80B2DCB4));
    if !inside_tolerance {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
    }

    let at_12 = call2_f64(
        FN_801690E0,
        read_f32(crate::platform::rel(DAT_80B2DCB8)) as f64,
        (actor + 0x584) as u32,
    );
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    if at_12 != 0 {
        point[0] = platform::read_u32(actor + 0x698);
        point[1] = platform::read_u32(actor + 0x69C);
        platform::in_frame(crate::platform::rel(0x80A7_4410u32), || fn_80a74410(actor, point.as_mut_ptr() as usize));
    } else {
        let at_29 = call2_f64(
            FN_801690E0,
            read_f32(crate::platform::rel(DAT_80B2DCBC)) as f64,
            (actor + 0x584) as u32,
        );
        if at_29 != 0 {
            point[0] = platform::read_u32(actor + 0x6A4);
            point[1] = platform::read_u32(actor + 0x6A8);
            platform::in_frame(crate::platform::rel(0x80A7_4410u32), || fn_80a74410(actor, point.as_mut_ptr() as usize));
        }
    }

    let direction = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
    if crate::game::layouts::DActor::at(actor as usize).facing() == direction {
        if fn_80a73e20(actor) != 0 {
            let remaining = platform::read_i32(actor + 0x67C) - 1;
            platform::write_i32(actor + 0x67C, remaining);
            if remaining < 1 {
                platform::in_frame(crate::platform::rel(0x80A7_3FD0u32), || fn_80a73fd0(actor));
            }
        }
    } else {
        switch_state(actor, crate::platform::rel(DESC_HIMAN_TURN));
        let holder = platform::read_u32(actor + 0x394) as usize;
        call1(
            platform::read_u32(holder + 0x1C) as usize,
            (actor + 0x394) as u32,
        );
    }
}

/// `daEnHimanBros_c` turn handler: clamps the `+0x102` angle and enters
/// `Walk`.
///
/// The per-side limit is the `i16` at `0x8042C1A4 + 2 * side`; the angle is
/// advanced by the `i16` delta at `0x8042C1A8 + 2 * side` and clamped to the
/// limit when its magnitude reaches it (`0x802DE514` is the integer absolute
/// value). As in [`fn_80a746e0`], clip frames `12.0` and `29.0` emit the two
/// ground smokes.
///
/// # Original
/// - Ghidra: `FUN_80a748c0` at `0x80A748C0` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a748c0_FUN_80a748c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the turn angle at `+0x102` and the side byte at
///   `+0x348`.
///
/// # Side effects
/// Advances and clamps `+0x102`; may emit a smoke and enter `StateID_Walk`.
///
/// # Safety
/// The `+0x544` holder and the two `main.dol` tables must be readable.
///
/// # Confidence
/// high - the clamp and both table reads are explicit.
pub unsafe fn fn_80a748c0(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2DC48))));
    }

    let at_12 = call2_f64(
        FN_801690E0,
        read_f32(crate::platform::rel(DAT_80B2DCB8)) as f64,
        (actor + 0x584) as u32,
    );
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    if at_12 != 0 {
        point[0] = platform::read_u32(actor + 0x698);
        point[1] = platform::read_u32(actor + 0x69C);
        platform::in_frame(crate::platform::rel(0x80A7_4410u32), || fn_80a74410(actor, point.as_mut_ptr() as usize));
    } else {
        let at_29 = call2_f64(
            FN_801690E0,
            read_f32(crate::platform::rel(DAT_80B2DCBC)) as f64,
            (actor + 0x584) as u32,
        );
        if at_29 != 0 {
            point[0] = platform::read_u32(actor + 0x6A4);
            point[1] = platform::read_u32(actor + 0x6A8);
            platform::in_frame(crate::platform::rel(0x80A7_4410u32), || fn_80a74410(actor, point.as_mut_ptr() as usize));
        }
    }

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let limit = read_i16(DAT_8042C1A4 + side * 2);
    let angle = crate::game::layouts::DBaseActor::at(actor as usize).angle().y().wrapping_add(read_i16(DAT_8042C1A8 + side * 2));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);

    if call1(FN_802DE514, limit as i32 as u32) <= call1(FN_802DE514, angle as i32 as u32) {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((limit as u16) as i16);
        switch_state(actor, crate::platform::rel(DESC_HIMAN_WALK));
    }
}

/// `daEnHimanBros_c` attack handler: three phases over `+0x360`.
///
/// Phase 1 waits for clip frame `4.0`, then asks [`fn_80a73f20`] for the
/// per-side hit object. A null answer falls through to phase 3; otherwise the
/// actor is linked into the effect (`effect+0x410 = *actor`, `+0x740 =
/// *effect`) and the phase becomes 2. Phase 2 resolves the latched target with
/// [`fn_80a73ed0`]; a missing target or the `29.0` clip frame marks it
/// (`target+0x414 = 1`) and moves to phase 3. Phase 3 waits until the clip
/// frame reaches `40.0` and enters `StateID_AttackEd`.
///
/// # Original
/// - Ghidra: `FUN_80a74ac0` at `0x80A74AC0` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74ac0_FUN_80a74ac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the phase at `+0x360`, the latch at `+0x68C` and the
///   target id at `+0x740`.
///
/// # Side effects
/// Advances and clamps `+0x102`; writes the phase, the latch, the effect link
/// and the target's claim word.
///
/// # Safety
/// The holder, the target actor and the effect object must all be valid.
///
/// # Confidence
/// high - the three phases and every link word are explicit; the state label
/// comes from the `Attack`/`AttackEd` registrations.
pub unsafe fn fn_80a74ac0(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let limit = read_i16(crate::platform::rel(DAT_80B2DC34) + side * 2);
    let angle = crate::game::layouts::DBaseActor::at(actor as usize).angle().y()
        .wrapping_add(read_i16(DAT_8042C1A8 + side * 2) >> 3);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
    if call1(FN_802DE514, limit as i32 as u32) <= call1(FN_802DE514, angle as i32 as u32) {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((limit as u16) as i16);
    }

    let phase = crate::game::layouts::DActor::at(actor as usize).action_state() as i32;
    if phase == 1 {
        let at_attack = call2_f64(
            FN_801690E0,
            read_f32(crate::platform::rel(DAT_80B2DCB0)) as f64,
            (actor + 0x584) as u32,
        );
        if at_attack != 0 && platform::read_i32(actor + 0x68C) == 0 {
            let effect = platform::in_frame(crate::platform::rel(0x80A7_3F20u32), || fn_80a73f20(actor));
            if effect == 0 {
                platform::write_i32(actor + 0x740, 0);
                platform::write_i32(actor + 0x68C, 0);
                crate::game::layouts::DActor::at(actor as usize).set_action_state((3) as u32);
            } else {
                platform::write_u32(effect + 0x410, platform::read_u32(actor));
                platform::write_u32(actor + 0x740, platform::read_u32(effect));
                platform::write_i32(actor + 0x68C, 1);
                crate::game::layouts::DActor::at(actor as usize).set_action_state((2) as u32);
            }
        }
    } else if phase == 2 {
        let target = platform::in_frame(crate::platform::rel(0x80A7_3ED0u32), || fn_80a73ed0(actor));
        if target == 0 {
            platform::write_i32(actor + 0x740, 0);
            platform::write_i32(actor + 0x68C, 0);
            crate::game::layouts::DActor::at(actor as usize).set_action_state((3) as u32);
        } else {
            let at_hit = call2_f64(
                FN_801690E0,
                read_f32(crate::platform::rel(DAT_80B2DCBC)) as f64,
                (actor + 0x584) as u32,
            );
            if at_hit != 0 {
                platform::write_u32(target + 0x414, 1);
                platform::write_i32(actor + 0x68C, 0);
                crate::game::layouts::DActor::at(actor as usize).set_action_state((3) as u32);
            }
        }
    } else if phase == 3 {
        let frame = call1_ret_f32(FN_80168080, (actor + 0x584) as u32);
        if (read_f32(crate::platform::rel(DAT_80B2DCC8)) as f64) <= (frame as f64) {
            switch_state(actor, crate::platform::rel(DESC_HIMAN_ATTACK_ED));
        }
    }
}

/// `daEnHimanBros_c` turn step: moves `+0x102` by `0x200` per frame and
/// enters `Walk` at the bound.
///
/// Side `0` subtracts and clamps to the lower bound `0x8042C1A4`; every other
/// side adds and clamps to the upper bound `0x8042C1A6`. The state change only
/// happens when the clip has finished (`0x80169020`) *and* the bound was
/// reached.
///
/// # Original
/// - Ghidra: `FUN_80a74cb0` at `0x80A74CB0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74cb0_FUN_80a74cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the turn angle at `+0x102` and the side byte at
///   `+0x348`.
///
/// # Side effects
/// Writes `+0x102`; may enter `StateID_Walk`.
///
/// # Safety
/// The `+0x544` and `+0x584` holders must be valid.
///
/// # Confidence
/// high - both branches and the clamp constants are explicit.
pub unsafe fn fn_80a74cb0(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);

    let upper = read_i16(DAT_8042C1A6);
    let lower = read_i16(DAT_8042C1A4);
    let mut reached = false;

    if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        let angle = crate::game::layouts::DBaseActor::at(actor as usize).angle().y().wrapping_sub(0x200);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
        if angle <= lower {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((lower as u16) as i16);
            reached = true;
        }
    } else {
        let angle = crate::game::layouts::DBaseActor::at(actor as usize).angle().y().wrapping_add(0x200);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
        if upper <= angle {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((upper as u16) as i16);
            reached = true;
        }
    }

    if call1(FN_80169020, (actor + 0x584) as u32) != 0 && reached {
        switch_state(actor, crate::platform::rel(DESC_HIMAN_WALK));
    }
}

/// `daEnHimanBros_c` jump/quake handler: spawns the landing effect and
/// chooses `Quake` or `JumpAttack`.
///
/// At clip frame `11.0` it calls the ground smoke [`fn_80a744d0`]. While
/// `+0x684 == 1`, the `5.5` frame spawns the per-side hit object and links it
/// into `+0x740`/`+0x68C`. When the clip finishes, phase 2 enters
/// `StateID_Quake` and every other phase enters `StateID_JumpAttack`.
///
/// # Original
/// - Ghidra: `FUN_80a74e20` at `0x80A74E20` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74e20_FUN_80a74e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the phase at `+0x684` and the effect link at
///   `+0x68C`/`+0x740`.
///
/// # Side effects
/// May emit one smoke and one hit object; may enter `Quake` or `JumpAttack`.
///
/// # Safety
/// The `+0x544` holder and the effect factory must be valid.
///
/// # Confidence
/// high - the two frame tests and both descriptors are explicit.
pub unsafe fn fn_80a74e20(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);

    let at_smoke = call2_f64(
        FN_801690E0,
        read_f32(crate::platform::rel(DAT_80B2DCCC)) as f64,
        (actor + 0x584) as u32,
    );
    if at_smoke != 0 {
        platform::in_frame(crate::platform::rel(0x80A7_44D0u32), || fn_80a744d0(actor));
    }

    if platform::read_i32(actor + 0x684) == 1 {
        let at_hit = call2_f64(
            FN_801690E0,
            read_f32(crate::platform::rel(DAT_80B2DC4C)) as f64,
            (actor + 0x584) as u32,
        );
        if at_hit != 0 {
            let effect = platform::in_frame(crate::platform::rel(0x80A7_3F20u32), || fn_80a73f20(actor));
            if effect != 0 {
                platform::write_u32(effect + 0x410, platform::read_u32(actor));
                platform::write_u32(actor + 0x740, platform::read_u32(effect));
                platform::write_i32(actor + 0x68C, 1);
            }
        }
    }

    if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        if platform::read_i32(actor + 0x684) == 2 {
            switch_state(actor, crate::platform::rel(DESC_HIMAN_QUAKE));
        } else {
            switch_state(actor, crate::platform::rel(DESC_HIMAN_JUMP_ATTACK));
        }
    }
}

/// `daEnHimanBros_c` `JumpAttack_Ed` handler: two phases with a per-side
/// clamp and the target hit at frame `28.0`.
///
/// Observed: `iVar1` in the second phase is the `+0x1EC` probe result read at
/// the top of the function. The Rust keeps that reuse literally (the decompiler
/// may have dropped a repeated call, but the visible test is the probe).
///
/// # Original
/// - Ghidra: `FUN_80a74fc0` at `0x80A74FC0` (460 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74fc0_FUN_80a74fc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the phase at `+0x360`, the target latch at `+0x68C`
///   and the angle at `+0x102`.
///
/// # Side effects
/// Writes `+0x102`, `+0x68C`, `+0x360` and the target claim word.
///
/// # Safety
/// The holders, the angle tables and the resolved target must be valid.
///
/// # Confidence
/// medium - all stores are explicit, but the second phase's guard reuses a
/// value the decompiler does not re-load; see the note above.
pub unsafe fn fn_80a74fc0(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let grounded = call1(FN_80072BC0, (actor + 0x1EC) as u32);
    if grounded != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2DC48))));
    }

    let state = crate::game::layouts::DActor::at(actor as usize).action_state() as i32;
    if state == 1 {
        let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        let limit = read_i16(crate::platform::rel(DAT_80B2DC34) + side * 2);
        let angle = crate::game::layouts::DBaseActor::at(actor as usize).angle().y()
            .wrapping_add(read_i16(DAT_8042C1A8 + side * 2) >> 3);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
        if call1(FN_802DE514, limit as i32 as u32) <= call1(FN_802DE514, angle as i32 as u32) {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((limit as u16) as i16);
        }

        let target = platform::in_frame(crate::platform::rel(0x80A7_3ED0u32), || fn_80a73ed0(actor));
        if target == 0 {
            platform::write_i32(actor + 0x68C, 0);
            crate::game::layouts::DActor::at(actor as usize).set_action_state((2) as u32);
        } else {
            let at_hit = call2_f64(
                FN_801690E0,
                read_f32(crate::platform::rel(DAT_80B2DCD4)) as f64,
                (actor + 0x584) as u32,
            );
            if at_hit != 0 {
                platform::write_u32(target + 0x414, 1);
                platform::write_i32(actor + 0x68C, 0);
                crate::game::layouts::DActor::at(actor as usize).set_action_state((2) as u32);
            }
        }
    } else if state == 2 {
        if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
            let angle = crate::game::layouts::DBaseActor::at(actor as usize).angle().y().wrapping_sub(0x200);
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
            if angle <= read_i16(DAT_8042C1A4) {
                crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(DAT_8042C1A4)) as i16);
            }
        } else {
            let angle = crate::game::layouts::DBaseActor::at(actor as usize).angle().y().wrapping_add(0x200);
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
            if read_i16(DAT_8042C1A6) <= angle {
                crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(DAT_8042C1A6)) as i16);
            }
        }

        if grounded != 0 {
            switch_state(actor, crate::platform::rel(DESC_HIMAN_JUMP_ATTACK_ED));
        }
    }
}

/// `daEnHimanBros_c` landing step: smoke at frame `3.0`, then `Walk`.
///
/// The effect position is `(+0x6B0, +0xB0, 5500.0)` and the scale triple is
/// `0.5` (`0x80B2DCA0`). The state change waits for the clip to finish.
///
/// # Original
/// - Ghidra: `FUN_80a75210` at `0x80A75210` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75210_FUN_80a75210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose saved landing point is `+0x6B0`/`+0xB0`.
///
/// # Side effects
/// May spawn one effect; may enter `StateID_Walk`.
///
/// # Safety
/// The `+0x544`/`+0x584` holders and the effect name must be valid.
///
/// # Confidence
/// high - the frame, position and scale are explicit.
pub unsafe fn fn_80a75210(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);

    let at_smoke = call2_f64(
        FN_801690E0,
        read_f32(crate::platform::rel(DAT_80B2DCD8)) as f64,
        (actor + 0x584) as u32,
    );
    if at_smoke != 0 {
        let position = crate::platform::GuestLocal::new( [
            platform::read_u32(actor + 0x6B0),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits(),
            platform::read_u32(crate::platform::rel(DAT_80B2DC98)),
        ]);
        let scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(DAT_80B2DCA0)); 3]);
        call5(
            FN_8016C890,
            crate::platform::rel(STR_WM_EN_LANDSMOKE) as u32,
            0,
            position.as_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
    }

    if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        switch_state(actor, crate::platform::rel(DESC_HIMAN_WALK));
    }
}

/// `daEnHimanBros_c` `Quake_Ed` handler: plays the stop clip, latches the
/// players and counts `0x3C` frames.
///
/// When the ground probe reports contact in phase 1, the handler plays
/// `jump_attack_stop` through [`FN_80A74570`], emits the ground smoke, requests
/// sound `0x1EE`, calls the camera/rumble helper `0x800D8C60`, latches the
/// four player slots ([`fn_80a740a0`]) and sets the `0x3C` timer at `+0x500`
/// before moving to phase 2. Phase 2 waits for that timer to reach zero and
/// enters `StateID_Quake_Ed`.
///
/// # Original
/// - Ghidra: `FUN_80a75360` at `0x80A75360` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75360_FUN_80a75360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the phase at `+0x360` and the timer at `+0x500`.
///
/// # Side effects
/// Plays a clip, spawns smoke, requests sound and rumble, latches up to four
/// players and writes `+0xEC`, `+0x500` and `+0x360`.
///
/// # Safety
/// The holders, the sound/camera managers and the player table must be valid.
///
/// # Confidence
/// high - every call and store is explicit; only the `0x1EE` sound id's name is
/// unknown.
pub unsafe fn fn_80a75360(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let grounded = call1(FN_80072BC0, (actor + 0x1EC) as u32);
    if grounded != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2DC48)));
    }

    let phase = crate::game::layouts::DActor::at(actor as usize).action_state() as i32;
    if phase == 1 {
        if grounded != 0 {
            call4_f64(
                crate::platform::rel(FN_80A74570),
                read_f32(crate::platform::rel(DAT_80B2DC48)) as f64,
                actor as u32,
                crate::platform::rel(STR_JUMP_ATTACK_STOP) as u32,
                0,
            );
            platform::in_frame(crate::platform::rel(0x80A7_44D0u32), || fn_80a744d0(actor));

            let sound = platform::read_u32(DAT_80429D5C);
            let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call4(FN_80197F00, sound, 0x1EE, point.as_ptr() as u32, 0);
            call5(
                FN_800D8C60,
                platform::read_u32(DAT_8042A008),
                0,
                1,
                0,
                0,
            );

            platform::in_frame(crate::platform::rel(0x80A7_40A0u32), || fn_80a740a0(actor));
            platform::write_u16(actor + 0x500, 0x3C);
            crate::game::layouts::DActor::at(actor as usize).set_action_state((2) as u32);
        }
    } else if phase == 2 && platform::read_u16(actor + 0x500) == 0 {
        switch_state(actor, crate::platform::rel(DESC_HIMAN_QUAKE_ED));
    }
}

/// `daEnHimanBros_c` wait step: enters `Walk` when the clip finishes.
///
/// # Original
/// - Ghidra: `FUN_80a75520` at `0x80A75520` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75520_FUN_80a75520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the animation holder at `+0x584`.
///
/// # Side effects
/// May enter `StateID_Walk`.
///
/// # Safety
/// The `+0x544` and `+0x584` holders must be valid.
///
/// # Confidence
/// high - the single guard is explicit.
pub unsafe fn fn_80a75520(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);

    if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        switch_state(actor, crate::platform::rel(DESC_HIMAN_WALK));
    }
}

/// `daEnHimanBros_c` turn/walk step: restarts `walk` and arms the turn timer.
///
/// When the `+0x394` controller's list carries the `Turn` descriptor
/// `0x80B72D68`, the body plays `walk` from frame `4.0` and stores
/// `0x800B2EE0(0xF) + 0x30` at `+0x67C`. It then zeroes the vertical speed
/// `+0xEC` and writes the per-variant horizontal speed `0x80B2DCA8[+0x688]`.
///
/// # Original
/// - Ghidra: `FUN_80a74600` at `0x80A74600` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74600_FUN_80a74600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the controller at `+0x394`, the variant at `+0x688`
///   and the timer at `+0x67C`.
///
/// # Side effects
/// Plays one clip, writes `+0x67C`, `+0xEC` and `+0xE8`.
///
/// # Safety
/// The controller, its list vtable and the model holder must be valid.
///
/// # Confidence
/// medium - the list query, the clip and the three stores are literal; the
/// `Turn` descriptor identity comes from the section 18 state table, and the
/// per-variant speed's gameplay meaning is `// inferred:`.
pub unsafe fn fn_80a74600(actor: usize) {
    let controller = (actor + 0x394) as usize;
    let controller_vtable = platform::read_u32(controller) as usize;
    let list = call1(
        platform::read_u32(controller_vtable + 0x2C) as usize,
        controller as u32,
    ) as usize;
    let list_vtable = platform::read_u32(list) as usize;

    if call2(
        platform::read_u32(list_vtable + 0x18) as usize,
        list as u32,
        crate::platform::rel(W121_DESC_80B72D68) as u32,
    ) != 0
    {
        platform::in_frame(crate::platform::rel(0x80A7_4570u32), || fn_80a74570(read_f32(crate::platform::rel(DAT_80B2DCB0)) as f64, actor, crate::platform::rel(STR_WALK), 0));
        let base = call1(FN_800B2EE0, 0xF) as i32;
        platform::write_i32(actor + 0x67C, base + 0x30);
    }

    write_f32(actor + 0xEC, read_f32(crate::platform::rel(DAT_80B2DC48)));
    let variant = platform::read_u8(actor + 0x688) as usize;
    write_f32(
        actor + 0xE8,
        read_f32(crate::platform::rel(W121_TBL_80B2DCA8) + variant * 4),
    );
}

/// `daEnHimanBros_c` throw entry: plays the per-side `throw` clip.
///
/// The clip name is the `+0x348`-selected entry of the `{throw_L, throw_R}`
/// pointer table, played from frame `4.0`. All three speed words are set to
/// `0.0` and the phase word becomes 1.
///
/// # Original
/// - Ghidra: `FUN_80a74a20` at `0x80A74A20` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74a20_FUN_80a74a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the side byte at `+0x348` and the phase at `+0x360`.
///
/// # Side effects
/// Plays one clip and writes four actor fields.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the pointer table, the `4.0` frame and the four stores are explicit.
pub unsafe fn fn_80a74a20(actor: usize) {
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let clip = platform::read_u32(crate::platform::rel(W121_TBL_THROW) + side * 4) as usize;

    // observed: `4503601774854148.0 - 0x80B2DCC0`, where the subtrahend is the
    // 2^52 + 2^31 integer bias, i.e. exactly 4.0.
    platform::in_frame(crate::platform::rel(0x80A7_4570u32), || fn_80a74570(4.0, actor, clip, 1));

    let zero = read_f32(crate::platform::rel(DAT_80B2DC48));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
    crate::game::layouts::DActor::at(actor as usize).set_action_state((1) as u32);
}

/// `daEnHimanBros_c` `jump_st` entry: plays the `jump_st` clip.
///
/// Same shape as [`fn_80a74a20`] with the inline name `jump_st` and the `4.0`
/// frame; the three speed words become `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80a74da0` at `0x80A74DA0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74da0_FUN_80a74da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor carrying the model and animation holders.
///
/// # Side effects
/// Plays one clip and writes three speed words.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the name and every store are explicit.
pub unsafe fn fn_80a74da0(actor: usize) {
    // observed: the same 4.0 bias expression as fn_80a74a20.
    platform::in_frame(crate::platform::rel(0x80A7_4570u32), || fn_80a74570(4.0, actor, crate::platform::rel(W121_STR_JUMP_ST), 1));

    let zero = read_f32(crate::platform::rel(DAT_80B2DC48));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
}

/// `daEnHimanBros_c` jump-throw entry: the per-side `jump_throw` clip with an
/// upward kick.
///
/// The clip is the `+0x348`-selected entry of `{jump_throw_L, jump_throw_R}`,
/// played from frame `0.0`; `+0xE8`/`+0xF0` become `0.0`, `+0xEC` becomes
/// `5.5` (`0x80B2DCD0`) and the phase word becomes 1.
///
/// # Original
/// - Ghidra: `FUN_80a74f20` at `0x80A74F20` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a74f20_FUN_80a74f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the side byte at `+0x348`.
///
/// # Side effects
/// Plays one clip and writes four actor fields.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - table, frame, constants and stores are all explicit.
pub unsafe fn fn_80a74f20(actor: usize) {
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let clip = platform::read_u32(crate::platform::rel(W121_TBL_JUMP_THROW) + side * 4) as usize;

    // observed: `4503601774854144.0 - 0x80B2DCC0` is exactly 0.0.
    platform::in_frame(crate::platform::rel(0x80A7_4570u32), || fn_80a74570(0.0, actor, clip, 1));

    let zero = read_f32(crate::platform::rel(DAT_80B2DC48));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W121_DAT_80B2DCD0)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
    crate::game::layouts::DActor::at(actor as usize).set_action_state((1) as u32);
}

/// `daEnHimanBros_c` `jump_ed` entry: plays the `jump_ed` clip.
///
/// Byte-for-byte the sibling of [`fn_80a74da0`] with the other name.
///
/// # Original
/// - Ghidra: `FUN_80a75190` at `0x80A75190` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75190_FUN_80a75190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Plays one clip and writes three speed words.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - identical flow to [`fn_80a74da0`].
pub unsafe fn fn_80a75190(actor: usize) {
    // observed: `4503601774854144.0 - 0x80B2DCC0` is exactly 0.0.
    platform::in_frame(crate::platform::rel(0x80A7_4570u32), || fn_80a74570(0.0, actor, crate::platform::rel(W121_STR_JUMP_ED), 1));

    let zero = read_f32(crate::platform::rel(DAT_80B2DC48));
    write_f32(actor + 0xE8, zero);
    write_f32(actor + 0xEC, zero);
    write_f32(actor + 0xF0, zero);
}

/// `daEnHimanBros_c` `jump_attack` entry: plays the `jump_attack` clip.
///
/// The clip starts at frame `0.0`; the horizontal speeds become `0.0`, the
/// vertical speed `+0xEC` becomes `5.75` (`0x80B2DCDC`) and the phase word
/// becomes 1.
///
/// # Original
/// - Ghidra: `FUN_80a752e0` at `0x80A752E0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a752e0_FUN_80a752e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Plays one clip and writes four actor fields.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the name, the constant and every store are explicit.
pub unsafe fn fn_80a752e0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A7_4570u32), || fn_80a74570(read_f32(crate::platform::rel(DAT_80B2DC48)) as f64, actor, crate::platform::rel(W121_STR_JUMP_ATTACK), 1));

    write_f32(actor + 0xE8, read_f32(crate::platform::rel(DAT_80B2DC48)));
    write_f32(actor + 0xEC, read_f32(crate::platform::rel(W121_DAT_80B2DCDC)));
    write_f32(actor + 0xF0, read_f32(crate::platform::rel(DAT_80B2DC48)));
    platform::write_i32(actor + 0x360, 1);
}

/// `daEnHimanBros_c` `jump_attack_ed` entry: plays the closing attack clip.
///
/// The clip is `jump_attack_ed` from frame `0.0`; all three speed words become
/// `0.0`. Unlike the other entries it does not touch the phase word.
///
/// # Original
/// - Ghidra: `FUN_80a754b0` at `0x80A754B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a754b0_FUN_80a754b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Plays one clip and writes three speed words.
///
/// # Safety
/// The model and animation holders must be constructed.
///
/// # Confidence
/// high - the four operations are literal.
pub unsafe fn fn_80a754b0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A7_4570u32), || fn_80a74570(
        read_f32(crate::platform::rel(DAT_80B2DC48)) as f64,
        actor,
        crate::platform::rel(W121_STR_JUMP_ATTACK_ED),
        1,
    ));

    let zero = read_f32(crate::platform::rel(DAT_80B2DC48));
    write_f32(actor + 0xE8, zero);
    write_f32(actor + 0xEC, zero);
    write_f32(actor + 0xF0, zero);
}


/// Registers the eleven `daEnHimanBros_c` states.
///
/// States, in link order: `Attack`, `AttackE`, `Jump_Start`, `JumpAttack`
/// (two variants), `Quake`, `Quake_End`, `Walk`, `Turn`, `DieFumi`, `DieFall`.
/// The first nine share vtable `0x80B4BE54` and callback `0x80A76090`; the two
/// death states use vtable `0x80B4BE20`, callback `0x80A760F0` and an extra
/// callback word from `0x80A76160` / `0x80A76150`.
///
/// # Original
/// - Ghidra: `FUN_80a75800` at `0x80A75800` (2,184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a75800_FUN_80a75800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates eleven `fState` records and link nodes; pushes each onto the global
/// state list.
///
/// # Safety
/// Writable BSS and data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - eleven distinct `daEnHimanBros_c::StateID_*` strings.
pub unsafe fn register_himan_bros_states() {
    register_state(
        crate::platform::rel(0x80B7_2B58),
        crate::platform::rel(0x80B7_2B68),
        crate::platform::rel(0x80B4_BCA0),
        crate::platform::rel(0x80B4_BE54),
        crate::platform::rel(0x80B4_BB10),
        crate::platform::rel(0x80A7_6090),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2B98),
        crate::platform::rel(0x80B7_2BA8),
        crate::platform::rel(0x80B4_BCC0),
        crate::platform::rel(0x80B4_BE54),
        crate::platform::rel(0x80B4_BB34),
        crate::platform::rel(0x80A7_6090),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2BD8),
        crate::platform::rel(0x80B7_2BE8),
        crate::platform::rel(0x80B4_BCE4),
        crate::platform::rel(0x80B4_BE54),
        crate::platform::rel(0x80B4_BB58),
        crate::platform::rel(0x80A7_6090),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2C18),
        crate::platform::rel(0x80B7_2C28),
        crate::platform::rel(0x80B4_BD08),
        crate::platform::rel(0x80B4_BE54),
        crate::platform::rel(0x80B4_BB7C),
        crate::platform::rel(0x80A7_6090),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2C58),
        crate::platform::rel(0x80B7_2C68),
        crate::platform::rel(0x80B4_BD2C),
        crate::platform::rel(0x80B4_BE54),
        crate::platform::rel(0x80B4_BBA0),
        crate::platform::rel(0x80A7_6090),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2C98),
        crate::platform::rel(0x80B7_2CA8),
        crate::platform::rel(0x80B4_BD54),
        crate::platform::rel(0x80B4_BE54),
        crate::platform::rel(0x80B4_BBC4),
        crate::platform::rel(0x80A7_6090),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2CD8),
        crate::platform::rel(0x80B7_2CE8),
        crate::platform::rel(0x80B4_BD74),
        crate::platform::rel(0x80B4_BE54),
        crate::platform::rel(0x80B4_BBE8),
        crate::platform::rel(0x80A7_6090),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2D18),
        crate::platform::rel(0x80B7_2D28),
        crate::platform::rel(0x80B4_BD98),
        crate::platform::rel(0x80B4_BE54),
        crate::platform::rel(0x80B4_BC0C),
        crate::platform::rel(0x80A7_6090),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2D58),
        crate::platform::rel(0x80B7_2D68),
        crate::platform::rel(0x80B4_BDB8),
        crate::platform::rel(0x80B4_BE54),
        crate::platform::rel(0x80B4_BC30),
        crate::platform::rel(0x80A7_6090),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2D98),
        crate::platform::rel(0x80B7_2DA4),
        crate::platform::rel(0x80B4_BDD8),
        crate::platform::rel(0x80B4_BE20),
        crate::platform::rel(0x80B4_BC54),
        crate::platform::rel(0x80A7_60F0),
        Some(call0_ret_u32(crate::platform::rel(0x80A7_6160))),
    );
    register_state(
        crate::platform::rel(0x80B7_2DD8),
        crate::platform::rel(0x80B7_2DE4),
        crate::platform::rel(0x80B4_BDFC),
        crate::platform::rel(0x80B4_BE20),
        crate::platform::rel(0x80B4_BC78),
        crate::platform::rel(0x80A7_60F0),
        Some(call0_ret_u32(crate::platform::rel(0x80A7_6150))),
    );
}

// ---------------------------------------------------------------------------
// 18b. `daEnHimanBros_c` state callbacks and class helpers
//      (`0x80A76090..0x80A76420`)
// ---------------------------------------------------------------------------

/// First `daEnHimanBros_c` state callback: forwards the state to the engine.
///
/// Calls `0x8015F800(state, 0)` and, when `flag > 0`, `0x802B9280(state)`, then
/// returns the state it was given. The `0x80A75800` table installs this
/// callback for ten of its eleven states.
///
/// # Original
/// - Ghidra: `FUN_80a76090` at `0x80A76090` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76090_FUN_80a76090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record passed through to the engine.
/// * `flag` - positive values run the second engine callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record.
///
/// # Confidence
/// high - the visible body is complete and identical to the other class
/// callbacks in this file.
pub unsafe fn fn_80a76090(state: usize, flag: u32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if (flag as i32) > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Second `daEnHimanBros_c` state callback (same body as [`fn_80a76090`]).
///
/// # Original
/// - Ghidra: `FUN_80a760f0` at `0x80A760F0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a760f0_FUN_80a760f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record passed through to the engine.
/// * `flag` - positive values run the second engine callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record.
///
/// # Confidence
/// high - byte-for-byte the same flow as [`fn_80a76090`].
pub unsafe fn fn_80a760f0(state: usize, flag: u32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if (flag as i32) > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Returns the extra-word constant `0x80357BF4`.
///
/// The `0x80A75800` table calls this factory for its `DieFumi`/`DieFall`
/// states; the returned word is stored at `desc + 0x30`. `// unknown:` the
/// object at `0x80357BF4` is outside this lane.
///
/// # Original
/// - Ghidra: `FUN_80a76150` at `0x80A76150` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76150_FUN_80a76150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80a76150() -> u32 {
    0x8035_7BF4
}

/// Returns the extra-word constant `0x80357BB4`.
///
/// # Original
/// - Ghidra: `FUN_80a76160` at `0x80A76160` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76160_FUN_80a76160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80a76160() -> u32 {
    0x8035_7BB4
}

/// Walks up to five `+0x30` child links and returns the first parent whose
/// child passes the `+0x0C` virtual test.
///
/// The export unrolls five levels, then recurses on the **fifth** child (the
/// one already tested at the last level). The loop below reproduces that
/// exactly: after five tests it recurses with `child`, not with `child`'s
/// child.
///
/// # Original
/// - Ghidra: `FUN_80a76250` at `0x80A76250` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76250_FUN_80a76250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - first object in the `+0x30` chain.
///
/// # Returns
/// The parent of the first child whose `vtable +0x0C` returns non-zero.
///
/// # Side effects
/// One virtual call per tested child.
///
/// # Safety
/// Every `+0x30` link must point at a live object with a readable vtable.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are explicit.
pub unsafe fn fn_80a76250(object: usize) -> usize {
    let mut current = object;
    let mut level = 0;
    while level < 5 {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        // inferred: the child is still in r3 at the call site.
        if call1(platform::read_u32(vtable + 0x0C) as usize, child as u32) != 0 {
            return current;
        }
        if level == 4 {
            // observed: the recursive call receives the fifth child itself.
            return platform::in_frame(crate::platform::rel(0x80A7_6250u32), || fn_80a76250(child));
        }
        current = child;
        level += 1;
    }
    current
}

/// Compares the object's `:`-suffix name with a caller-supplied name.
///
/// Both strings are split with `strrchr(..., ':')` (`0x802E1C40`); a present
/// separator is skipped, then `strcmp` (`0x802E1AB4`) decides equality. The
/// result is inverted, so the function returns `true` on a match.
///
/// # Original
/// - Ghidra: `FUN_80a76330` at `0x80A76330` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76330_FUN_80a76330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose virtual slot `+0x20` returns its class name.
/// * `name` - candidate name; its `:`-suffix is compared.
///
/// # Returns
/// `true` when the suffixes are equal.
///
/// # Side effects
/// Two string scans and one comparison.
///
/// # Safety
/// Both strings must be NUL-terminated; the object's vtable must be valid.
///
/// # Confidence
/// high - the body matches [`fn_80a73140`] exactly. `// observed:` the second
/// `strrchr` result is used unchecked, so a name without `:` compares from
/// address `1`; the Rust keeps that.
pub unsafe fn fn_80a76330(object: usize, name: usize) -> bool {
    let mut candidate = name;
    let colon = call2(FN_802E1C40, candidate as u32, 0x3A);
    if colon != 0 {
        candidate = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_colon = call2(FN_802E1C40, own as u32, 0x3A);
    call2(FN_802E1AB4, (own_colon as usize + 1) as u32, candidate as u32) == 0
}

/// First `0x802DCBFC` state-destructor forwarder of the HimanBros block.
///
/// The visible body forwards `(object, object, state)` to `0x802DCBFC`, the
/// hidden-`r12` indirect jump used by every 48-byte forwarder in this REL.
///
/// # Original
/// - Ghidra: `FUN_80a763f0` at `0x80A763F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a763f0_FUN_80a763f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80a6ee30`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn fn_80a763f0(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    interface_call(state as usize, object, 0x18);
}

/// Second `0x802DCBFC` state-destructor forwarder of the HimanBros block.
///
/// # Original
/// - Ghidra: `FUN_80a76420` at `0x80A76420` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76420_FUN_80a76420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80a763f0`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn fn_80a76420(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    interface_call(state as usize, object, 0x24);
}
