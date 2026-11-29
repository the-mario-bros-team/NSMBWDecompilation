//! `daEnWaterPakkun_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `Wm_en_pakkun` frame handler: wait for the target above the actor, then
/// time out into state `0x80B79678`.
///
/// The contact test runs once, while `+0x5EC` is clear and the target exists:
/// the target must be at or above `actor.y + 88.0` (`40.0 + 48.0`), and the
/// `0x801690E0` query on the animation holder must succeed. The common tail
/// then advances the animation, the sway and the effect, decrements `+0x5C4`
/// and switches state when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80b23960` at `0x80B23960` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23960_FUN_80b23960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes `+0x5EC`, `+0x5C4`; invokes the `+0x544` and `+0x394` frame slots;
/// may call [`fn_80b23610`] and switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard, the height test and the countdown are literal; the
/// state record at `0x80B79678` and the two untranslated helpers are named by
/// address only.
pub unsafe fn fn_80b23960(actor: usize) {
    let target = call1(FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;

    if platform::read_u32(actor + 0x5EC) == 0 && target != 0 {
        if read_f32(crate::platform::rel(W110_NEAR_BAND)) + read_f32(crate::platform::rel(W110_HEIGHT_OFFSET)) + read_f32(actor + 0xB0)
            <= read_f32(target + 0xB0)
        {
            if call2_f64(FN_801690E0, 0.0, (actor + 0x584) as u32) != 0 {
                call3_f64(
                    crate::platform::rel(W110_FN_80B23890),
                    crate::platform::rel(W110_STATE_HOLD) as f32 as f64,
                    actor as u32,
                    1,
                );
                platform::write_u32(actor + 0x5EC, 1);
            }
        }
    }

    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);
    fn_80b23650(actor, target);

    let left = platform::read_i32(actor + 0x5C4) - 1;
    platform::write_i32(actor + 0x5C4, left);
    if left < 1 {
        fn_80b23610(actor);
        w110_switch_state(actor, crate::platform::rel(W110_PAKKUN_STATE_B));
        invoke_slot(actor + 0x394, 0x1C);
    }
}

/// `Wm_en_pakkun` frame handler: hold for `+0x5E0` frames, then select state
/// `0x80B796B8`.
///
/// The tail is the same as [`fn_80b23960`]; the only extra test is the name of
/// the target, compared against `0x8082AA30`, which suppresses the state
/// switch.
///
/// # Original
/// - Ghidra: `FUN_80b23ab0` at `0x80B23AB0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23ab0_FUN_80b23ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Decrements `+0x5E0`, advances the animation and may switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard and the name test are literal; the state record and the
/// two untranslated helpers are named by address only.
pub unsafe fn fn_80b23ab0(actor: usize) {
    let target = call1(FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;

    if platform::read_i32(actor + 0x5E0) > 0 {
        let left = platform::read_i32(actor + 0x5E0) - 1;
        platform::write_i32(actor + 0x5E0, left);
        if left == 0 {
            call3_f64(
                crate::platform::rel(W110_FN_80B23890),
                crate::platform::rel(W110_STATE_HOLD) as f32 as f64,
                actor as u32,
                2,
            );
        }
    }

    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);
    fn_80b23650(actor, target);

    if !w110_name_is(w110_name_object(target), crate::platform::rel(0x8082_AA30)) {
        w110_switch_state(actor, crate::platform::rel(W110_PAKKUN_STATE_C));
    }
}

/// `Wm_en_pakkun` frame handler: wait for a target descending into the actor,
/// then time out into state `0x80B796F8`.
///
/// Mirror of [`fn_80b23960`] with the comparison reversed (`target.y <=
/// actor.y + 88.0`) and a different countdown (`+0x5C8`).
///
/// # Original
/// - Ghidra: `FUN_80b23be0` at `0x80B23BE0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23be0_FUN_80b23be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes `+0x5EC`, `+0x5C8`; may call [`fn_80b235d0`] and switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard and the reversed height test are literal; the state
/// record and the two untranslated helpers are named by address only.
pub unsafe fn fn_80b23be0(actor: usize) {
    let target = call1(FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;

    if platform::read_u32(actor + 0x5EC) == 0 && target != 0 {
        if read_f32(target + 0xB0)
            <= read_f32(crate::platform::rel(W110_NEAR_BAND)) + read_f32(crate::platform::rel(W110_HEIGHT_OFFSET)) + read_f32(actor + 0xB0)
        {
            if call2_f64(FN_801690E0, 0.0, (actor + 0x584) as u32) != 0 {
                call3_f64(
                    crate::platform::rel(W110_FN_80B23890),
                    crate::platform::rel(W110_STATE_HOLD) as f32 as f64,
                    actor as u32,
                    0,
                );
                platform::write_u32(actor + 0x5EC, 1);
            }
        }
    }

    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);
    fn_80b23650(actor, target);

    let left = platform::read_i32(actor + 0x5C8) - 1;
    platform::write_i32(actor + 0x5C8, left);
    if left < 1 {
        fn_80b235d0(actor);
        w110_switch_state(actor, crate::platform::rel(W110_PAKKUN_STATE_D));
        invoke_slot(actor + 0x394, 0x1C);
    }
}

/// `Wm_en_pakkun` frame handler: hold for `+0x5E0` frames, then select state
/// `0x80B79638` unless the target is `0x8082A9B0`.
///
/// # Original
/// - Ghidra: `FUN_80b23d30` at `0x80B23D30` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23d30_FUN_80b23d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Decrements `+0x5E0`, advances the animation and may switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard and the name test are literal; the state record and the
/// two untranslated helpers are named by address only.
pub unsafe fn fn_80b23d30(actor: usize) {
    let target = call1(FN_80162D00, platform::read_u32(actor + 0x5F0)) as usize;

    if platform::read_i32(actor + 0x5E0) > 0 {
        let left = platform::read_i32(actor + 0x5E0) - 1;
        platform::write_i32(actor + 0x5E0, left);
        if left == 0 {
            call3_f64(
                crate::platform::rel(W110_FN_80B23890),
                crate::platform::rel(W110_STATE_HOLD) as f32 as f64,
                actor as u32,
                2,
            );
        }
    }

    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);
    fn_80b23650(actor, target);

    if !w110_name_is(w110_name_object(target), crate::platform::rel(0x8082_A9B0)) {
        w110_switch_state(actor, crate::platform::rel(W110_PAKKUN_STATE_A));
    }
}

/// `Wm_en_pakkun` entry initialiser: selects state `3` and clears `+0x5D8`.
///
/// # Original
/// - Ghidra: `FUN_80b23e30` at `0x80B23E30` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23e30_FUN_80b23e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Calls the state selector with state `3` and writes `+0x5D8`.
///
/// # Safety
/// The actor and its animation holder must be live.
///
/// # Confidence
/// high - the two operations are literal; only the selector body is
/// untranslated.
pub unsafe fn fn_80b23e30(actor: usize) {
    call3_f64(
        crate::platform::rel(W110_FN_80B23890),
        read_f32(crate::platform::rel(W110_ZERO)) as f64,
        actor as u32,
        3,
    );
    platform::write_u32(actor + 0x5D8, 0);
}

/// `Wm_en_pakkun` frame handler that keeps the `Wm_en_pakkunsweat` effect on
/// the actor's `+0x5F4` slot.
///
/// The common animation/sway tail runs first, then the `+0xA0` virtual of the
/// `+0x728` sub-object re-arms the effect at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80b23e80` at `0x80B23E80` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23e80_FUN_80b23e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Advances the animation and re-arms one effect.
///
/// # Safety
/// The actor, both holders and the `+0x728` sub-object must be live.
///
/// # Confidence
/// medium - the call sequence and the effect name are literal; the sway helper
/// at `0x80B23480` is untranslated.
pub unsafe fn fn_80b23e80(actor: usize) {
    invoke_slot(actor + 0x544, 0x1C);
    call1(FN_8006CD90, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(W110_FN_80B23480), actor as u32);

    let sub = actor + 0x728;
    let vtable = platform::read_u32(sub) as usize;
    let raise = platform::read_u32(vtable + 0xA0) as usize;
    call6(
        raise,
        sub as u32,
        crate::platform::rel(W110_PAKKUN_SWEAT) as u32,
        0,
        (actor + 0x5F4) as u32,
        0,
        0,
    );
}

/// `Wm_en_pakkun` state entry: ensures state `2`, resets the horizontal speed
/// pair and seeds the side-dependent motion values.
///
/// The `+0x430` byte selects one of the four `0x80B32930` words for `+0xE8`;
/// `+0x114` and `+0xF8` take the fixed `-0.075` and `-2.0` entries. When the
/// attack record at `+0x428` is owned and its `+0x431` flag is below 4, the
/// two-offset effect `0x800E20A0` is raised. The body finishes with the
/// `+0x1EC` physics setup, the `+0x500` timer and sound `0x1B1`.
///
/// # Original
/// - Ghidra: `FUN_80b23f00` at `0x80B23F00` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23f00_FUN_80b23f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes `+0x274`, `+0x348`, `+0x459`, `+0xE8..+0x11C`, `+0x500`, `+0x5E8`;
/// calls the `+0x98` class virtual, the physics setup and one effect.
///
/// # Safety
/// The actor, its class vtable and the effect/sound managers must be live.
///
/// # Confidence
/// medium - every store is literal; the two `0x8042CCxx` operands are `f32`
/// values promoted to `f64`, following the identical wave-15 call site of
/// `0x800E20A0`.
pub unsafe fn fn_80b23f00(actor: usize) {
    if platform::read_u32(actor + 0x5E4) != 2 {
        call3_f64(
            crate::platform::rel(W110_FN_80B23890),
            read_f32(crate::platform::rel(W110_ZERO)) as f64,
            actor as u32,
            2,
        );
    }

    let vtable = platform::read_u32(actor + 0x60) as usize;
    call1(platform::read_u32(vtable + 0x98) as usize, actor as u32);

    let side = platform::read_u8(actor + 0x430);
    platform::write_u32(actor + 0x274, 0);
    platform::write_u8(actor + 0x459, side);
    platform::write_u8(actor + 0x348, side);
    write_f32(actor + 0x11C, 0.0);
    platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(W110_SIDE_TABLE) + 8));
    platform::write_u32(
        actor + 0xE8,
        platform::read_u32(crate::platform::rel(W110_SIDE_TABLE) + side as usize * 4),
    );
    write_f32(actor + 0xEC, 0.0);
    write_f32(actor + 0xF0, 0.0);
    write_f32(actor + 0xF4, 0.0);
    platform::write_u32(actor + 0xF8, platform::read_u32(crate::platform::rel(W110_SIDE_TABLE) + 12));
    write_f32(actor + 0xFC, 0.0);

    if platform::read_u32(actor + 0x428) != 0xFFFF_FFFF
        && platform::read_u8(actor + 0x431) < 4
    {
        call4_f64x2(
            FN_800E20A0,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
        );
    }

    platform::write_u32(actor + 0x5E8, 1);
    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        0,
        0,
        crate::platform::rel(W110_PHYSICS_ARGS) as u32,
    );
    platform::write_u16(actor + 0x500, 0x2D0);

    let sound = platform::read_u32(DAT_80429D60);
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(FN_80198C30, sound, 0x1B1, point.as_ptr() as u32, 0);
}
