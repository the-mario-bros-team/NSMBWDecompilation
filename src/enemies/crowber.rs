//! `daEnCrow_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Returns the crow to its body clip and seeds the facing speed.
///
/// # Original
/// - Ghidra: `FUN_80a4b230` at `0x80A4B230` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b230_FUN_80a4b230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the body clip and writes the `+0xE8`/`+0xEC`/`+0xF0` speed triple.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the clip, the table index and the three stores are literal.
pub unsafe fn fn_80a4b230(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(W126_DAT_80B2C9FC)) as f64,
        actor as u32,
        crate::platform::rel(W126_STR_CROW_BODY_80B42E28) as u32,
        0,
    );
    let zero = read_f32(crate::platform::rel(W126_DAT_80B2C9FC));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2C9E8) + face * 4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
}

/// Swoop-trigger frame step of the crow.
///
/// The `+0x544` holder is advanced, the carrier position is integrated by the
/// `0x80429E00 + 0x38` minus `0x80429DD0 + 0x8FEA8` displacement, and the
/// facing byte `+0x348` selects a lateral window: facing `0` compares the
/// `0x80B2CA38` margin above the position, facing `1` below it. Inside the
/// window the `0x80A4B140` query picks a target; on success its name byte is
/// copied to `+0x5D0` and the actor enters `0x80B71070`.
///
/// # Original
/// - Ghidra: `FUN_80a4b2b0` at `0x80A4B2B0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b2b0_FUN_80a4b2b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor in its loop state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, may write `+0x5D0` and changes state through `+0xD4`.
///
/// # Safety
/// The scene objects, the vtable and the target object must be valid.
///
/// # Confidence
/// medium - the window and the state switch are literal; the callee
/// `0x80A4B140` is untranslated and its result's role is inferred.
pub unsafe fn fn_80a4b2b0(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(FN_8006CD40, actor as u32);

    let scene = platform::read_u32(DAT_80429E00) as usize;
    let reference = platform::read_u32(DAT_80429DD0) as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
            + (read_f32(scene + 0x38) - read_f32(reference + 0x8FEA8)));

    let height = call0_ret_f32(FN_800B30C0) as f64;
    let margin = read_f32(crate::platform::rel(W126_DAT_80B2CA38)) as f64;
    let face = crate::game::layouts::DActor::at(actor as usize).facing();
    let inside = if face == 0 {
        ((margin + height) as f32) < crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
    } else if face == 1 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() < ((height - margin) as f32)
    } else {
        false
    };

    if inside {
        let target = call1(crate::platform::rel(W126_FN_80A4B140), actor as u32) as usize;
        if target != 0 {
            let target_vtable = platform::read_u32(target + 0x60) as usize;
            // inferred: the +0x6C slot returns the target's name byte string.
            let name = call0_ret_u32(platform::read_u32(target_vtable + 0x6C) as usize) as usize;
            platform::write_u8(actor + 0x5D0, platform::read_u8(name));
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(W126_STATE_80B71070),
            );
        }
    }
}

/// Enters the `attack1` clip and clears the attack counters.
///
/// # Original
/// - Ghidra: `FUN_80a4b3b0` at `0x80A4B3B0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b3b0_FUN_80a4b3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor entering its first attack.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `attack1` (`0x80B42E60`), clears `+0x5BC` and copies the facing
/// speed into `+0x10C`.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the clip name and all three stores are literal.
pub unsafe fn fn_80a4b3b0(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(W126_DAT_80B2CA3C)) as f64,
        actor as u32,
        crate::platform::rel(W126_STR_ATTACK1_80B42E60) as u32,
        0,
    );
    platform::write_u32(actor + 0x5BC, 0);
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2C9E8) + face * 4)));
}

/// Second `attack2` entry: computes the pitch step and raises sound `0x1EF`.
///
/// The vertical distance between `+0xB0` and the dive reference `+0x5D8`,
/// offset by `0x80B2CA4C` and scaled by `0x80B2CA50`, is clamped into
/// `0..7` and stored at `+0x5C8`. The position is then packaged with
/// `0x8006A4B0` and handed to the sound manager as request `0x1EF`;
/// `+0x5C0` is cleared and the re-arm timer `+0x500` is armed with `0x38`.
///
/// # Original
/// - Ghidra: `FUN_80a4b650` at `0x80A4B650` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b650_FUN_80a4b650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor in its second attack.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies a clip, writes `+0x5C8`, `+0x5C0` and `+0x500`, raises sound
/// `0x1EF` at the actor's position.
///
/// # Safety
/// The actor, its model holders and the sound manager must be valid.
///
/// # Confidence
/// high - the clamp bounds, the request id and every store are literal.
pub unsafe fn fn_80a4b650(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(W126_DAT_80B2C9FC)) as f64,
        actor as u32,
        crate::platform::rel(W126_STR_ATTACK2_80B42E58) as u32,
        0,
    );

    let level = ((crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(actor + 0x5D8))
        - read_f32(crate::platform::rel(W126_DAT_80B2CA4C)))
        * read_f32(crate::platform::rel(W126_DAT_80B2CA50));
    let level = level as i32;
    if level < 0 {
        platform::write_u16(actor + 0x5C8, 0);
    } else if level < 8 {
        platform::write_u16(actor + 0x5C8, level as u16);
    } else {
        platform::write_u16(actor + 0x5C8, 7);
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x1EF,
        position.as_mut_ptr() as u32,
        0,
    );
    platform::write_u32(actor + 0x5C0, 0);
    platform::write_u16(actor + 0x500, 0x38);
}

/// Enters the body clip and seeds the dive speeds.
///
/// # Original
/// - Ghidra: `FUN_80a4b9a0` at `0x80A4B9A0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b9a0_FUN_80a4b9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor entering its dive.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the body clip and writes `+0xF4`, `+0x114` and `+0x118`.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the table, both constants and the three stores are literal.
pub unsafe fn fn_80a4b9a0(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(W126_DAT_80B2CA3C)) as f64,
        actor as u32,
        crate::platform::rel(W126_STR_CROW_BODY_80B42E28) as u32,
        0,
    );
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2CAA8) + face * 4)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(read_f32(crate::platform::rel(W126_DAT_80B2CA3C)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2CAB0))));
}

/// Frame handler that steers the crow with the signed side table.
///
/// The `+0x544` holder and both contact records are refreshed, the position is
/// integrated by the same scene displacement as [`fn_80a4b2b0`], and
/// `0x801611C0` computes the yaw step from `-+0xEC` and the `+0xE8` speed
/// multiplied by the signed side factor at `0x8042C1A0 + +0x348`. The step is
/// applied to `+0x100` with the `8`/`0x400` limits, the facing-selected table
/// value at `0x80B2C9F0` is applied to `+0x102` with `0x10`/`0x400`, and a
/// non-zero `+0x104` is driven back to zero with the same limits. The export
/// reaches the side factor through the `2^52 + 2^31` integer-to-double idiom.
///
/// # Original
/// - Ghidra: `FUN_80a4ba20` at `0x80A4BA20` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ba20_FUN_80a4ba20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor whose yaw/pitch triple is steered.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0x100`, `+0x102` and `+0x104`; runs three blend requests.
///
/// # Safety
/// The actor, its holders and the scene objects must be valid.
///
/// # Confidence
/// medium - every store and limit is literal; the angle helper's output is a
/// signed short and the side table's role is inferred from its sign.
pub unsafe fn fn_80a4ba20(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(FN_8006CD40, actor as u32);

    let scene = platform::read_u32(DAT_80429E00) as usize;
    let reference = platform::read_u32(DAT_80429DD0) as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
            + (read_f32(scene + 0x38) - read_f32(reference + 0x8FEA8)));

    call1(W126_FN_8006CD90, actor as u32);
    call1(W126_FN_8006CE70, actor as u32);

    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    // observed: the export's CONCAT44(0x43300000, byte ^ 0x80000000) bracket
    // minus 0x80B2CA10 is the signed-byte to double idiom.
    let side = platform::read_u8(W126_DAT_8042C1A0 + face) as i8 as f32;
    let step = call2_f64_f64(
        FN_801611C0,
        -(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() - read_f32(crate::platform::rel(W126_DAT_80B2C9F8))) as f64,
        (crate::game::layouts::DBaseActor::at(actor as usize).speed().x() * side) as f64,
    );
    let step = step as u16 as i16 as i32 as u32;
    call4(FN_8015F2E0, (actor + 0x100) as u32, step, 8, 0x400);

    let target = platform::read_u16(crate::platform::rel(W126_DAT_80B2C9F0) + face * 2) as i16 as i32 as u32;
    if target != (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i32 as u32 {
        call4(FN_8015F2E0, (actor + 0x102) as u32, target, 0x10, 0x400);
    }
    if (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) != 0 {
        call4(FN_8015F2E0, (actor + 0x104) as u32, 0, 0x10, 0x400);
    }
}

/// Pre-attack speed step of the crow.
///
/// # Original
/// - Ghidra: `FUN_80a4bb60` at `0x80A4BB60` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4bb60_FUN_80a4bb60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the body clip and copies the `0x80B2C9E0` facing entry into
/// `+0x10C`.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the clip, the table and the single store are literal.
pub unsafe fn fn_80a4bb60(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(W126_DAT_80B2C9FC)) as f64,
        actor as u32,
        crate::platform::rel(W126_STR_CROW_BODY_80B42E28) as u32,
        0,
    );
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2C9E0) + face * 4)));
}

/// Pre-attack speed step, byte-identical to [`fn_80a4bb60`].
///
/// # Original
/// - Ghidra: `FUN_80a4bd00` at `0x80A4BD00` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4bd00_FUN_80a4bd00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the body clip and copies the `0x80B2C9E0` facing entry into
/// `+0x10C`.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the clip, the table and the single store are literal.
pub unsafe fn fn_80a4bd00(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(W126_DAT_80B2C9FC)) as f64,
        actor as u32,
        crate::platform::rel(W126_STR_CROW_BODY_80B42E28) as u32,
        0,
    );
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(W126_DAT_80B2C9E0) + face * 4)));
}

/// Escape frame step: restores the cached speed and lands the pitch.
///
/// The `+0x544` holder advances, `+0xE8` is restored from `+0x10C`, the
/// vertical speed is zeroed, the position is integrated by the scene
/// displacement, and a non-zero `+0x104` is driven back to zero through
/// `0x8015F2E0` with the `0x10`/`0x400` limits.
///
/// # Original
/// - Ghidra: `FUN_80a4bd70` at `0x80A4BD70` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4bd70_FUN_80a4bd70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor leaving the attack.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xAC` and `+0x104`.
///
/// # Safety
/// The holders and the scene objects must be valid.
///
/// # Confidence
/// high - every store and both calls are literal.
pub unsafe fn fn_80a4bd70(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).forward_speed().to_bits()));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W126_DAT_80B2C9FC)));
    call1(FN_8006CD40, actor as u32);

    let scene = platform::read_u32(DAT_80429E00) as usize;
    let reference = platform::read_u32(DAT_80429DD0) as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
            + (read_f32(scene + 0x38) - read_f32(reference + 0x8FEA8)));

    if (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) != 0 {
        call4(FN_8015F2E0, (actor + 0x104) as u32, 0, 0x10, 0x400);
    }
}

// --- 124e. `daEnCrow_c` circle-to-target steer -----------------------------

/// Steers the `daEnCrow_c` along a phase-driven circle toward the player.
///
/// Two fixed-point accumulators drive the motion: `+0x5BC` (advanced by the
/// per-index `0xD0` table while below a quarter turn) feeds the cosine of the
/// forward speed, and `+0x5C0` (advanced by the `0xE0` table, clamped to a half
/// turn) feeds the sine of the lateral velocity, negated and scaled by the
/// per-index `0xB0` table. The gate `+0x500` either banks the roll or approaches
/// the side-selected roll/pitch targets; the actor then rides the stage height
/// (`global y - reference`) on x, faces the world-space motion direction through
/// `atan2_16`, and gives up when it drifts more than `16.0` past the player on
/// its own side.
///
/// # Original
/// - Ghidra: `FUN_80a4b740` at `0x80A4B740` (604 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b740_FUN_80a4b740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the crow; `+0x100/0x102/0x104` the `s16` facing angles,
///   `+0x0AC/0x0B0/0x0B4` the position, `+0x0E8`/`+0x0EC` the velocity,
///   `+0x10C` the speed, `+0x348` the side byte, `+0x500` the gate,
///   `+0x544` the matrix node (slot `0x1C`), `+0x5BC`/`+0x5C0` the two phases,
///   `+0x5C8` the table index and `+0x5D0` the `s8` player slot.
///
/// # Side effects
/// Writes both phases, the two velocity words, x, the three angles and possibly
/// the give-up message through vtable `+0xD4`; calls `0x8006CD40`, `0x8015F4F0`
/// twice, `0x801611C0` and the node's `0x1C` slot.
///
/// # Safety
/// The player slot must be live and the `0x80429E00`/`0x80429DD0` globals plus
/// the `0x8042C1A0` side table must be mapped.
///
/// # Confidence
/// high - all 151 words are accounted for. Three specification details were
/// corrected from the stream: the accumulator bounds are `0x10000000`/
/// `0x8000000`, the sine argument comes from `+0x5C0` (only the cosine uses
/// `+0x5BC`), and the two `i16` side tables run `{+, -}` not `{-, +}`.
pub unsafe fn fn_80a4b740(this: usize) {
    let _ = w141_vcall0((this + 0x544) as u32, 0x1C);
    let idx = crate::game::layouts::DaEnCrow::at(this as usize).unk_5c8() as usize;

    // 1. phase accumulators (top 16 bits are the turn units).
    let mut phase = crate::game::layouts::DaEnCrow::at(this as usize).unk_5bc();
    if phase < 0x1000_0000 {
        let step = read_i16(crate::platform::rel(W142_TABLE_80B2C9B0) + 0xD0 + 2 * idx) as i32;
        phase = phase.wrapping_add(step.wrapping_mul(0x1000) as u32);
    }
    crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5bc(phase);

    let step2 = read_i16(crate::platform::rel(W142_TABLE_80B2C9B0) + 0xE0 + 2 * idx) as i32;
    let mut orbit = crate::game::layouts::DaEnCrow::at(this as usize).unk_5c0()
        .wrapping_add(step2.wrapping_mul(0x1000) as u32);
    if orbit > 0x800_0000 {
        orbit = 0x800_0000;
    }
    crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5c0(orbit);

    // 2. facing.
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    if crate::game::layouts::DEn::at(this as usize).timer_0() != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_sub(0x800) as u16) as i16);
    } else {
        let roll = read_i16(crate::platform::rel(W142_TABLE_80B2C9B0) + 0xA4 + 2 * side) as i32;
        let _ = call3(FN_8015F4F0, (this + 0x104) as u32, roll as u32, 0x200);
        let pitch = read_i16(crate::platform::rel(W142_TABLE_80B2C9B0) + 0xA8 + 2 * side) as i32;
        let _ = call3(FN_8015F4F0, (this + 0x102) as u32, pitch as u32, 0x400);
    }

    // 3. velocity from the two phases.
    let theta = (phase >> 12) as u16 as f32 * read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x94);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).forward_speed() * w141_cos16(theta));
    let lateral = read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0xB0 + 4 * idx);
    let theta2 = (orbit >> 12) as u16 as f32 * read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x94);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-lateral * w141_sin16(theta2));

    // 4. ride the translated stage on x.
    call1(FN_8006CD40, this as u32);
    let gy = read_f32(platform::read_u32(DAT_80429E00) as usize + 0x38);
    let refh = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_A8);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + (gy - refh));

    // 5. face the motion direction.
    let kv = platform::read_u8(DAT_8042C1A0 + side) as i8 as i32 as f32;
    let ang = w141_angle16(
        -crate::game::layouts::DBaseActor::at(this as usize).speed().y() as f64,
        (crate::game::layouts::DBaseActor::at(this as usize).speed().x() * kv) as f64,
    );
    let _ = call3(FN_8015F4F0, (this + 0x100) as u32, ang as i32 as u32, 0x200);

    // 6. lateral give-up test.
    let player = call1(
        FN_8005F900,
        crate::game::layouts::DaEnCrow::at(this as usize).unk_5d0() as i8 as i32 as u32,
    ) as usize;
    let px = read_f32(player + 0xAC);
    let window = read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0xF0);
    if side == 0 {
        if crate::game::layouts::DBaseActor::at(this as usize).pos().x() > px + window {
            w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B710F0));
        }
    } else if side == 1 && crate::game::layouts::DBaseActor::at(this as usize).pos().x() < px - window {
        w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B710F0));
    }
}

// --- 124f. `daEnCrow_c` dive ----------------------------------------------

/// Dives the `daEnCrow_c` toward the player with a landing probe.
///
/// The side byte selects the speed target (`{3.0, -3.0}`) and the yaw offset
/// (`{+67.5, -67.5}` degrees). The speed is stepped by `1/128` per frame, the
/// phase `+0x5BC` advances by `0x0A0000`, the yaw becomes the phase plus the
/// offset, and the pitch approaches `-90` degrees at 64 units/frame. Velocity is
/// `speed*cos` on x and `0.375*sin` on y; the actor then rides the stage height
/// on x. Once the phase passes `0xC000000` the body probes the player: a
/// height difference of at least `40.0` counts as a hit, which caches the
/// player's position at `+0x5D4` and raises the hit message; otherwise the miss
/// message fires.
///
/// # Original
/// - Ghidra: `FUN_80a4b420` at `0x80A4B420` (548 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b420_FUN_80a4b420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the crow; `+0x0AC/0x0B0/0x0B4` the position, `+0x100/0x102/0x104`
///   the facing angles, `+0x0E8`/`+0x0EC` the velocity, `+0x10C` the speed,
///   `+0x348` the side byte, `+0x544` the matrix node, `+0x5BC` the phase,
///   `+0x5D0` the `s8` player slot and `+0x5D4/0x5D8/0x5DC` the cached landing
///   position.
///
/// # Side effects
/// Writes `+0x10C` (through the clamp helper), `+0x5BC`, the angles, both
/// velocity words, x, the cached landing position and one of two messages
/// through vtable `+0xD4`.
///
/// # Safety
/// The node, the player slot and the two `main.dol` globals must be valid.
///
/// # Confidence
/// high - all 137 words are accounted for. One specification detail was
/// corrected from the stream: the landing gate is `+0x5BC > 0xBFFFFFF`
/// (`0xC000` turn units), not `0xC00`.
pub unsafe fn fn_80a4b420(this: usize) {
    let _ = w141_vcall0((this + 0x544) as u32, 0x1C);
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;

    // 1. speed toward the side target.
    let target = read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x30 + 4 * side);
    let step = read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x90);
    let _ = w142_step_f32(target as f64, step as f64, (this + 0x10C) as u32);

    // 2. phase and yaw.
    let phase = crate::game::layouts::DaEnCrow::at(this as usize).unk_5bc().wrapping_add(0x0A_0000);
    crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5bc(phase);
    let hi = (phase >> 12) as u16 as i16;
    let offset = read_i16(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x40 + 2 * side);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((hi.wrapping_add(offset) as u16) as i16);

    if crate::game::layouts::DBaseActor::at(this as usize).angle().z() != -0x4000 {
        let mut angle = crate::platform::GuestLocal::new( crate::game::layouts::DBaseActor::at(this as usize).angle().z());
        let arrived = w141_step_angle((angle.as_mut_ptr() as *mut i16) as u32, -0x4000, 0x40, 0x200, 0x40);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((if arrived == 0 { 0xC000 } else { *angle as u16 }) as i16);
    }

    // 3. velocity and the translated stage.
    let theta = hi as u16 as f32 * read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x94);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).forward_speed() * w141_cos16(theta));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x98) * w141_sin16(theta));
    call1(FN_8006CD40, this as u32);
    let gy = read_f32(platform::read_u32(DAT_80429E00) as usize + 0x38);
    let refh = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_A8);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + (gy - refh));

    // 4. landing probe once the dive is past a quarter turn.
    if crate::game::layouts::DaEnCrow::at(this as usize).unk_5bc() > 0x0BFF_FFFF {
        let player = call1(
            FN_8005F900,
            crate::game::layouts::DaEnCrow::at(this as usize).unk_5d0() as i8 as i32 as u32,
        ) as usize;
        let mut hit = false;
        let mut probe = crate::platform::GuestLocal::new( [0f32; 3]);
        if player != 0 {
            call2(FN_8006CED0, probe.as_mut_ptr() as u32, player as u32);
            if probe[1] + read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x9C) <= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
                hit = true;
            }
        }
        if hit {
            let mut landing = crate::platform::GuestLocal::new( [0f32; 3]);
            call2(FN_8006CED0, landing.as_mut_ptr() as u32, player as u32);
            crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5d4(landing[0]);
            crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5d8(landing[1]);
            crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5dc(landing[2]);
            w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B710B0));
        } else {
            w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W142_MSG_80B71130));
        }
    }
}

// --- 124k. `daEnCrow_c` climb and level-off -------------------------------

/// Climbs the `daEnCrow_c` on a clamped phase and levels the roll.
///
/// The phase `+0x5BC` advances by `0x100000` per frame and clamps at a quarter
/// turn, so the climb curve never passes its first quarter. The cosine of the
/// phase drives the forward speed and `0.375 * sin` the vertical velocity; the
/// actor then rides the stage height on x. The yaw becomes the phase plus the
/// side offset (`{+67.5, -67.5}` degrees) and the roll is levelled toward `0`
/// at 16 units/frame.
///
/// # Original
/// - Ghidra: `FUN_80a4bbd0` at `0x80A4BBD0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4bbd0_FUN_80a4bbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the crow; `+0x100/0x102/0x104` the facing angles,
///   `+0x0AC/0x0B0/0x0B4` the position, `+0x0E8`/`+0x0EC` the velocity,
///   `+0x10C` the speed, `+0x348` the side byte, `+0x544` the node and
///   `+0x5BC` the phase.
///
/// # Side effects
/// Writes the phase, both velocity words, x, the yaw and the roll.
///
/// # Safety
/// The node and the two `main.dol` globals must be valid.
///
/// # Confidence
/// high - the clamp, the `0x100000` step, the `0.375` sine scale and the `16`
/// roll step are literal. One specification detail was corrected: the clamp is
/// `0x10000000`, not `0x1000`.
pub unsafe fn fn_80a4bbd0(this: usize) {
    let _ = w141_vcall0((this + 0x544) as u32, 0x1C);

    let mut phase = crate::game::layouts::DaEnCrow::at(this as usize).unk_5bc().wrapping_add(0x10_0000);
    if phase > 0x1000_0000 {
        phase = 0x1000_0000;
    }
    crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5bc(phase);
    let hi = (phase >> 12) as u16;

    let theta = hi as f32 * read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x94);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).forward_speed() * w141_cos16(theta));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x98) * w141_sin16(theta));

    call1(FN_8006CD40, this as u32);
    let gy = read_f32(platform::read_u32(DAT_80429E00) as usize + 0x38);
    let refh = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_A8);
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let offset = read_i16(crate::platform::rel(W142_TABLE_80B2C9B0) + 0x40 + 2 * side);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((hi as i16).wrapping_add(offset) as u16) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + (gy - refh));

    if crate::game::layouts::DBaseActor::at(this as usize).angle().z() != 0 {
        call4(FN_8015F2E0, (this + 0x104) as u32, 0, 0x10, 0x400);
    }
}
