//! `daEnNetNokoLR_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Counts a turntable phase down and flips the actor at its midpoint.
///
/// # Original
/// - Ghidra: `FUN_80ace000` at `0x80ACE000` (272 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ace000_FUN_80ace000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x600` is the countdown, `+0x604` the yaw step,
///   `+0x5FC >> 1` the midpoint, `+0x102` the yaw.
///
/// # Side effects
/// Decrements `+0x600` and adds `+0x604` to the yaw every call. At zero it
/// restores the per-side yaw and dispatches the `+0xD4` state slot; at the
/// midpoint it flips the two side bytes, negates `+0xE8`, writes
/// `sign << 14` to the yaw and the per-side `z`.
///
/// # Safety
/// The `+0x548` sub-object and the class dispatcher must be live.
///
/// # Confidence
/// medium - every store and both table indices are literal, but the two
/// `main.dol` tables (`0x8042C1A0` sign byte, `0x8042B540` `z` word, plus
/// `0x8042BB18` and `0x8042B540` above) are read at run time instead of being
/// transcribed, so a byte-exact comparison needs those tables.
pub unsafe fn fn_80ace000(this: usize) {
    w131_vt(this + 0x548, 0x1C);
    let _ = call1(W134_FN_8006CD40, this as u32);

    let remaining = platform::read_u32(this + 0x600).wrapping_sub(1);
    platform::write_u32(this + 0x600, remaining);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16).wrapping_add(platform::read_u16(this + 0x604))) as i16);

    if remaining == 0 {
        let side2 = platform::read_u8(this + 0x391);
        let yaw = platform::read_u16(W134_TABLE_8042B540 + 2 * side2 as usize);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((yaw) as i16);
        let _ = w134_class_slot2(this, 0xD4, crate::platform::rel(W134_TOKEN_80B761E0));
    } else if remaining == platform::read_u32(this + 0x5FC) >> 1 {
        let side = crate::game::layouts::DActor::at(this as usize).facing();
        let other = platform::read_u8(this + 0x391);
        let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        let sign = platform::read_u8(W134_TABLE_8042C1A0 + (side ^ 1) as usize) as i8;
        let yaw = (sign as i16 as u16) << 14;
        // observed: `lfsx f0,r4,r3` with `r4 = 0x8042BB20` and `r3 = 4 * side`.
        let z = read_f32(W134_TABLE_8042BB20 + 4 * (other ^ 1) as usize);

        crate::game::layouts::DActor::at(this as usize).set_facing(side ^ 1);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((yaw) as i16);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-speed);
        platform::write_u8(this + 0x391, other ^ 1);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(z);
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(platform::read_u8(W134_TABLE_8042BB18 + (other ^ 1) as usize));
        crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(platform::read_u8(W134_TABLE_8042BB18 + (other ^ 1) as usize));
    }
}

/// Side-flip and jump state step of the `class 0x88` follower family.
///
/// The `+0x548` sub-object and the hit area `+0x1EC` are reset first. If the
/// `1 << side` bit (`0x15` mask, i.e. bits 0, 2 and 4) is set in `+0x274` the
/// side byte flips, the x velocity is negated, `+0x5F4`/`+0x5F8` are re-seeded
/// and the matrix rebuild `0x80ACDB00` runs. Otherwise the per-side action record
/// at `0x80B761C0 + 8*side` is queried and a `-1` result snaps x to `+0xB8` and
/// switches state through the `+0x60`/`+0xD4` slot with payload `0x80B76220`.
///
/// # Original
/// - Ghidra: `FUN_80acde00` at `0x80ACDE00` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acde00_FUN_80acde00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` is the side byte, `+0x274` the action flags,
///   `+0xE8` the x velocity, `+0x5F4`/`+0x5F8` the jump seeds, `+0xAC`/`+0xB8`
///   the x position and its snap source.
///
/// # Side effects
/// Writes `+0x348`, `+0xE8`, `+0x5F4`, `+0x5F8`, `+0xAC` and calls
/// `0x8006CD40`, `0x8006FA40`, `0x80168080`, `0x80035BB0` and `0x80ACDB00`.
///
/// # Safety
/// Both vtables (`+0x548`, `+0x60`) and the `0x80B761C0` BSS record table must be
/// valid.
///
/// # Confidence
/// medium - the mask `0x15 << side`, the `xori` flip, the `-1` comparison built
/// as `addis r0,r3,1` / `cmpli 0xFFFF` and the payloads are literal;
/// `0x80035BB0`'s action-record semantics are inferred from the table shape.
pub unsafe fn fn_80acde00(this: usize) {
    let _ = w141_vcall0((this + 0x548) as u32, 0x1C);
    let _ = call1(W141_FN_8006CD40, this as u32);
    let _ = call2(W141_FN_8006FA40, (this + 0x1EC) as u32, 0);

    let side = crate::game::layouts::DActor::at(this as usize).facing();
    // observed: `li r0,0x15` / `slw r0,r0,side` / `and.` - bits 0, 2 and 4.
    // `slw` masks the shift count to five bits, which is `wrapping_shl` here.
    let mask = 0x15u32.wrapping_shl(side as u32);
    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & mask != 0 {
        let flipped = side ^ 1;
        crate::game::layouts::DActor::at(this as usize).set_facing(flipped);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
        write_f32(this + 0x5F4, 0.0);
        platform::write_u8(this + 0x5F8, flipped);
        // observed: `bl 0x80168080` with r3 = this+0x588 leaves the live clip
        // frame in `f1`, and `bl 0x80ACDB00` consumes it unchanged. Wave 155
        // corrected this call site from `call1` (which dropped `f1`) to the
        // f32 ABI that `fn_80acdb00` now declares.
        let frame = call1_ret_f32(W141_FN_80168080, (this + 0x588) as u32);
        let _ = w155_call_fu(crate::platform::rel(W141_FN_80ACDB00), frame, this as u32);
    } else {
        let table = crate::platform::rel(W141_TABLE_80B761C0) + side as usize * 8;
        let result = call2(W141_FN_80035BB0, this as u32, table as u32);
        // observed: `addis r0,r3,0x1` / `cmpli r0,0xFFFF` is the `r3 == -1` test.
        if result == 0xFFFF_FFFF {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x());
            w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W141_MSG_80B76220));
        }
    }
}

// --- 127b.7 `0x80ACDEF0` learner count step ---------------------------------

/// Recomputes the learner's frame divisor and per-frame angle step.
///
/// Only when both record-name probes (`0x8035418C`, `0x803541CC`) reject does
/// the body run. It divides `10.0` by `|0.8 * f32[+0xE8]|`, truncates the
/// quotient to `s16`, doubles it and stores the result to `+0x5FC` and `+0x600`
/// before writing `0x8000 / value * byte[0x8042C1A0 + u8[+0x5F8]]` as the
/// `s16` step at `+0x604`.
///
/// # Original
/// - Ghidra: `FUN_80acdef0` at `0x80ACDEF0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acdef0_FUN_80acdef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x394` the state sub-object, `+0xE8` the
///   count scale, `+0x5F8` the slot byte.
///
/// # Side effects
/// Writes `+0x5FC`, `+0x600` and `+0x604` only on the rejected-probe path.
///
/// # Safety
/// The state sub-object and its record vtables must be live.
///
/// # Confidence
/// medium - the arithmetic, the `extsh`/`<<1` pair and the two stores are
/// literal, but the `+0x14` token semantics and the `0x8042C1A0` byte table are
/// external. `divw` by zero traps on the target; the port keeps 0 there.
pub unsafe fn fn_80acdef0(this: usize) {
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, W134_TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, W145_TOKEN_803541CC) != 0 {
        return;
    }

    let scale = read_f32(crate::platform::rel(W145_F32_80B3076C)) * crate::game::layouts::DBaseActor::at(this as usize).speed().x();
    let count = read_f32(crate::platform::rel(W145_F32_80B30770)) / scale.abs();
    let doubled = (((count as i32) as i16) as i32).wrapping_shl(1) as u32 & 0xFFFF_FFFE;
    platform::write_u32(this + 0x5FC, doubled);
    platform::write_u32(this + 0x600, doubled);

    let direction =
        platform::read_u8(W145_TABLE_8042C1A0 + platform::read_u8(this + 0x5F8) as usize) as i8
            as i32;
    // unknown: the original divides with no zero guard; a zero divisor traps.
    let step = if doubled == 0 {
        0
    } else {
        0x8000i32 / doubled as i32
    };
    platform::write_u16(this + 0x604, direction.wrapping_mul(step) as u16);
}

// --- 127b.8 `0x80ACDCC0` learner walk-clip selector -------------------------

/// Selects the walk clip rate and copies the per-slot height and direction.
///
/// Only when both record-name probes reject does the body run. `+0x5F0 == 1`
/// selects the `+0xE8` entry of the `0x8042B538` table and the `2.0` rate,
/// otherwise the `0x8042B530` table and `1.5`. The slot byte `+0x391` then
/// indexes the direction table `0x8042BB18` into `+0x1E7`/`+0x2D1` and the
/// height table `0x8042BB20` into `+0xB4`; `+0x5F4` becomes `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80acdcc0` at `0x80ACDCC0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acdcc0_FUN_80acdcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x348` the facing, `+0x391` the slot,
///   `+0x5F0` the variant word.
///
/// # Side effects
/// Writes `+0xE8`, the `+0x588` clip rate, `+0x1E7`, `+0x2D1`, `+0xB4` and
/// `+0x5F4`.
///
/// # Safety
/// The state sub-object, record vtables and clip holder must be live.
///
/// # Confidence
/// high - both arms, the two four-float tables and both byte/float tables are
/// literal in the stream.
pub unsafe fn fn_80acdcc0(this: usize) {
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, W134_TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, W145_TOKEN_803541CC) != 0 {
        return;
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    if platform::read_u32(this + 0x5F0) == 1 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(W145_TABLE_8042B538 + side * 4));
        call2_f64(
            FN_801680E0,
            read_f32(crate::platform::rel(W145_F32_80B30744)) as f64,
            (this + 0x588) as u32,
        );
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(W145_TABLE_8042B530 + side * 4));
        call2_f64(
            FN_801680E0,
            read_f32(crate::platform::rel(W145_F32_80B30740)) as f64,
            (this + 0x588) as u32,
        );
    }

    let other = platform::read_u8(this + 0x391) as usize;
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(platform::read_u8(W134_TABLE_8042BB18 + other));
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(platform::read_u8(W134_TABLE_8042BB18 + other));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(W134_TABLE_8042BB20 + other * 4));
    write_f32(this + 0x5F4, read_f32(crate::platform::rel(W145_F32_80B30748)));
}
