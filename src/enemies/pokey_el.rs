//! `daEnSanboEl_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Releases the render block and clears the alive flag.
///
/// # Original
/// - Ghidra: `FUN_80afdca0` at `0x80AFDCA0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afdca0_FUN_80afdca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Calls `0x8008C380(actor + 0x148)` and writes `+0x5D0 = 0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the call and the store are literal.
pub unsafe fn fn_80afdca0(actor: usize) {
    call1(W119_FN_8008C380, (actor + 0x148) as u32);
    platform::write_u32(actor + 0x5D0, 0);
}

/// Runs the yaw decay and the slot-angle add in one step.
///
/// # Original
/// - Ghidra: `FUN_80afdcf0` at `0x80AFDCF0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afdcf0_FUN_80afdcf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Calls [`fn_80afd860`] and [`fn_80afd880`].
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// medium - both calls are literal; the export drops the argument of
/// `0x80AFD860` even though that body reads `param_1`.
pub unsafe fn fn_80afdcf0(actor: usize) {
    fn_80afd860(actor);
    fn_80afd880(actor);
}

/// Updates the side/landing bytes from the roll sign and the scale rest value.
///
/// # Original
/// - Ghidra: `FUN_80afde80` at `0x80AFDE80` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afde80_FUN_80afde80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Releases `+0x148`, writes `+0x348` from the sign of `+0x102`, and `+0x459`
/// from the `+0xE8` rest comparison.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two sign tests and the two byte stores are literal.
pub unsafe fn fn_80afde80(actor: usize) {
    call1(W119_FN_8008C380, (actor + 0x148) as u32);
    let side = if ((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16) < 0 {
        1
    } else {
        0
    };
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    let landing = if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() < read_f32(crate::platform::rel(W119_DAT_80B317A8)) {
        1
    } else {
        0
    };
    platform::write_u8(actor + 0x459, landing);
}

/// Second copy of the side/landing byte update.
///
/// # Original
/// - Ghidra: `FUN_80afdf20` at `0x80AFDF20` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afdf20_FUN_80afdf20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Identical to [`fn_80afde80`]: releases `+0x148`, writes `+0x348` and `+0x459`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - byte-for-byte the same body as [`fn_80afde80`].
pub unsafe fn fn_80afdf20(actor: usize) {
    call1(W119_FN_8008C380, (actor + 0x148) as u32);
    let side = if ((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16) < 0 {
        1
    } else {
        0
    };
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    let landing = if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() < read_f32(crate::platform::rel(W119_DAT_80B317A8)) {
        1
    } else {
        0
    };
    platform::write_u8(actor + 0x459, landing);
}

/// Applies the per-side roll step and integrates the actor position.
///
/// # Original
/// - Ghidra: `FUN_80afdfb0` at `0x80AFDFB0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afdfb0_FUN_80afdfb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Adds the `+0x100`/`+0x102` steps, runs two collision updates and integrates
/// the position with `0x80097170`.
///
/// # Safety
/// `actor` must be live and the collision helpers usable.
///
/// # Confidence
/// medium - the four step combinations are literal; the `0x80B317FC` table is
/// read as a signed halfword and its physical meaning is not established.
pub unsafe fn fn_80afdfb0(actor: usize) {
    let landing = platform::read_u8(actor + 0x459) as usize;
    let same_side = crate::game::layouts::DActor::at(actor as usize).facing() as usize == landing;
    let table = platform::read_u16(crate::platform::rel(W119_DAT_80B317FC) + landing * 2) as i16;
    let (yaw_step, roll_step);
    if same_side {
        if platform::read_i32(actor + 0x604) == 0 {
            yaw_step = -0x40i16;
            roll_step = table.wrapping_neg();
        } else {
            yaw_step = 0x700i16;
            roll_step = table.wrapping_neg();
        }
    } else if platform::read_i32(actor + 0x604) == 0 {
        yaw_step = -0x40i16;
        roll_step = table;
    } else {
        yaw_step = -0x700i16;
        roll_step = table;
    }
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16).wrapping_add(yaw_step) as u16) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16).wrapping_add(roll_step) as u16) as i16);
    call1(W119_FN_8006CDE0, actor as u32);
    call1(W119_FN_800955F0, actor as u32);
    call3_f64(
        W119_FN_80097170,
        read_f32(crate::platform::rel(W119_DAT_80B317A4)) as f64,
        actor as u32,
        (actor + 0xAC) as u32,
    );
}

/// Seeds the six-word scale block and spawns the slot-0 sparkle.
///
/// # Original
/// - Ghidra: `FUN_80afe1d0` at `0x80AFE1D0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afe1d0_FUN_80afe1d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Writes `+0xE8..+0xFC`, raises the `0x800E20A0` effect for slot `0` with a
/// player index below `4`, writes `+0x114`/`+0x11C` and clears the two `+0x120`
/// bits `0x10`/`0x20`.
///
/// # Safety
/// `actor` must be live and the effect manager usable.
///
/// # Confidence
/// medium - the two per-side tables and the six-argument effect call are
/// literal; the role of the effect itself is inferred from its position.
pub unsafe fn fn_80afe1d0(actor: usize) {
    call1(W119_FN_8008C380, (actor + 0x148) as u32);
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize * 4;
    let high = platform::read_u32(crate::platform::rel(W119_DAT_80B31808) + side);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W119_DAT_80B31800) + side)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W119_DAT_80B31810))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W119_DAT_80B317E4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(high));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W119_DAT_80B31814))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W119_DAT_80B317A8))));

    let player_index = crate::game::layouts::DActor::at(actor as usize).owner_player() as u8;
    if platform::read_i32(actor + 0x604) == 0 && player_index < 4 {
        call6_f64x2(
            W119_FN_800E20A0,
            read_f32(W119_DAT_8042CC88) as f64,
            read_f32(W119_DAT_8042CC8C) as f64,
            platform::read_u32(W119_DAT_8042A050),
            actor as u32,
            1,
            (player_index as i8 as i32) as u32,
        );
    }
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W119_DAT_80B31818))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(W119_DAT_80B3181C))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_flags_120(crate::game::layouts::DBaseActor::at(actor as usize).flags_120() & 0xFFFF_FFCF);
}

/// Applies the reverse roll step and integrates the actor position.
///
/// # Original
/// - Ghidra: `FUN_80afe2c0` at `0x80AFE2C0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afe2c0_FUN_80afe2c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Adds `0x700` to `+0x100`, subtracts the `0x80B31820` table word from
/// `+0x102`, and runs the two collision updates plus the position integral.
///
/// # Safety
/// `actor` must be live and the collision helpers usable.
///
/// # Confidence
/// medium - the two adds are literal; the export drops the argument of
/// `0x8006CDE0` even though the sibling body passes `param_1`.
pub unsafe fn fn_80afe2c0(actor: usize) {
    let landing = platform::read_u8(actor + 0x459) as usize;
    let roll = platform::read_u16(crate::platform::rel(W119_DAT_80B31820) + landing * 2) as i16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) as i16).wrapping_add(0x700) as u16) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16).wrapping_sub(roll) as u16) as i16);
    call1(W119_FN_8006CDE0, actor as u32);
    call1(W119_FN_800955F0, actor as u32);
    call3_f64(
        W119_FN_80097170,
        read_f32(crate::platform::rel(W119_DAT_80B317A4)) as f64,
        actor as u32,
        (actor + 0xAC) as u32,
    );
}

/// Vertical seek toward `player.y + 8 + 16 * +0x608`, with an arrival event.
///
/// The x position is stepped toward the player's x by `0.5` per frame. While
/// the actor is *below* the y target it fires the `0x1B5` event once and snaps
/// `+0xB0` to the target; while it is at or above the target it banks the model
/// by `Ã‚±0xE00` per frame and sways the `+0x102` angle by `3072.0 * sin`.
///
/// # Original
/// - Ghidra: `FUN_80afdac0` at `0x80AFDAC0` (480 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afdac0_FUN_80afdac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x608` is the row/offset word, `+0x5CA` the bank
///   angle, `+0x5CC` the sway anchor, `+0x5D4` the event index, `+0x5D8` the
///   arrival latch and `+0x60` the vtable receiver.
///
/// # Side effects
/// Writes `+0xAC`/`+0xB0`/`+0x102`/`+0x5CA`/`+0x5D8`, may emit the `0x1B5`
/// effect through `0x80198290` and, when both the x-step and the latch report
/// arrival, calls vtable `+0xD4` with payload `0x80B78048`.
///
/// # Safety
/// The player object, the effect manager and the actor vtable must be live.
///
/// # Confidence
/// high - the words and the export agree. The specification's prose
/// (`docs/SPEC_WAVE140_ENEMIES.md` rank 5) has the two y arms swapped; the
/// literal `fcmpo`/`bge` tests bank while `this.y >= target`.
pub unsafe fn fn_80afdac0(this: usize) {
    let player = w141_current_player();
    let arrived = call3_f64_f64(
        W141_FN_8015F470,
        read_f32(player + 0xAC) as f64,
        0.5,
        (this + 0xAC) as u32,
    );
    let _ = call1(W141_FN_8006CDE0, this as u32);
    let _ = call1(W141_FN_800955F0, this as u32);

    // observed: `0x80B317CC` = 8.0 and `0x80B317F0` = 16.0; the `+0x608` word is
    // converted through the `2^52 + 2^31` bias.
    let offset = crate::game::layouts::DaEnSanboEl::at(this as usize).unk_608() as i32 as f32;
    let y_target = 8.0 + read_f32(player + 0xB0) + 16.0 * offset;

    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() < y_target {
        if crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5d8() == 0 {
            let index = crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5d4() as i32;
            if index >= 0 {
                let mut pos = crate::platform::GuestLocal::new( [0.0f32; 3]);
                let _ = call2(
                    W141_FN_8006A4B0,
                    pos.as_mut_ptr() as u32,
                    (this + 0xAC) as u32,
                );
                let manager = platform::read_u32(W141_PTR_80429D5C);
                let _ = call5(
                    W141_FN_80198290,
                    manager,
                    0x1B5,
                    pos.as_mut_ptr() as u32,
                    index as u32,
                    0,
                );
            }
        }
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(y_target);
        crate::game::layouts::DaEnSanboEl::at(this as usize).set_unk_5d8(1);
    } else {
        // observed: bit 0 of `+0x608` selects the bank direction.
        let bank = crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5ca() as i16;
        let bank = if crate::game::layouts::DaEnSanboEl::at(this as usize).unk_608() & 1 == 0 {
            bank.wrapping_sub(0xE00)
        } else {
            bank.wrapping_add(0xE00)
        };
        crate::game::layouts::DaEnSanboEl::at(this as usize).set_unk_5ca(bank as u16);
        let sway = w141_sin16(bank as u16 as f32 * (1.0 / 256.0));
        let x = crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5cc() as f32 + 3072.0 * sway;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((x as i32 as i16 as u16) as i16);
    }

    if arrived != 0 && crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5d8() != 0 {
        w141_vcall((this + 0x60) as u32, 0xD4, crate::platform::rel(W141_MSG_80B78048));
    }
}

/// Falls onto the `+0x604` row table and banks the model.
///
/// The x position is advanced by `0x80AFD170`'s delta; the y target is
/// `player.y + 8 + 16 * +0x608` and is snapped to one-sidedly. The model angle
/// `+0x5CC` is stepped by `256` toward a row of the `0x80B31750`/`0x80B31758`
/// `i16` tables selected by `+0x604` and the per-side entry `player+0x52C`, and
/// `+0x102` is `+0x5CC + 1536.0*sin(+0x5CA)` after the bank steps by `Ã‚±0x800`.
///
/// # Original
/// - Ghidra: `FUN_80afd910` at `0x80AFD910` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd910_FUN_80afd910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x604` selects the row table, `+0x608` the bank
///   direction and y offset, `+0x5CA` the bank angle and `+0x5CC` the model
///   angle.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, `+0x5CA`, `+0x5CC` (through `0x8015F4F0`) and
/// `+0x102`.
///
/// # Safety
/// The player object and the actor must be live.
///
/// # Confidence
/// medium - every operand, the `(index - 1) & 3` row clip and the table values
/// are literal, but `0x80AFD170` is not translated here, so its delta is used as
/// returned with the role taken from the specification.
pub unsafe fn fn_80afd910(this: usize) {
    let player = w141_current_player();
    let delta = call1_ret_f32(crate::platform::rel(W141_FN_80AFD170), this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + delta);
    let _ = call1(W141_FN_8006CDE0, this as u32);
    let _ = call1(W141_FN_800955F0, this as u32);

    let offset = crate::game::layouts::DaEnSanboEl::at(this as usize).unk_608() as i32 as f32;
    let y_target = 8.0 + read_f32(player + 0xB0) + 16.0 * offset;
    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() < y_target {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(y_target);
    }

    // observed: `player+0x52C` is doubled for the `i16` table; a non-zero
    // `+0x604` selects the second table and clips `(+0x604 - 1) & 3` to a row.
    let side = platform::read_u32(player + 0x52C) as usize;
    let target = if crate::game::layouts::DaEnSanboEl::at(this as usize).unk_604() == 0 {
        read_i16(crate::platform::rel(W141_TABLE_80B31750) + side * 2) as i32
    } else {
        let row = (crate::game::layouts::DaEnSanboEl::at(this as usize).unk_604() - 1) & 3;
        read_i16(crate::platform::rel(W141_TABLE_80B31758) + row as usize * 4 + side * 2) as i32
    };
    let _ = call3(
        W141_FN_8015F4F0,
        (this + 0x5CC) as u32,
        target as u32,
        0x100,
    );

    let bank = crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5ca() as i16;
    let bank = if crate::game::layouts::DaEnSanboEl::at(this as usize).unk_608() & 1 != 0 {
        bank.wrapping_add(0x800)
    } else {
        bank.wrapping_sub(0x800)
    };
    crate::game::layouts::DaEnSanboEl::at(this as usize).set_unk_5ca(bank as u16);

    let sway = w141_sin16(bank as u16 as f32 * (1.0 / 256.0));
    let x = crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5cc() as f32 + 1536.0 * sway;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((x as i32 as i16 as u16) as i16);
}

// --- 125b. `0x80AFDD50` sanbo lean/pitch step --------------------------------

/// Runs the `daEnSanboEl_c` height lerp, lean table and spin-driven pitch.
///
/// The child's y plus `8.0` and `16.0 * (f32)(s32)+0x608` sets the actor's y.
/// The lean target comes from a four-entry table for `+0x604 == 0`, or from one
/// of four two-entry rows selected by `(mode - 1) & 3`, indexed by the child's
/// `+0x52C`. `0x8015F4F0` steps `+0x5CC` toward it by `0x100`. The spin phase
/// `+0x5CA` advances by `0x800` and `1536.0 * sin` displaces the lean into the
/// `s16` pitch `+0x102`.
///
/// # Original
/// - Ghidra: `FUN_80afdd50` at `0x80AFDD50` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afdd50_FUN_80afdd50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnSanboEl_c` actor; `+0x010` the child node, `+0x604` the
///   lean mode, `+0x608` the height input, `+0x5CA` the spin, `+0x5CC` the lean.
///
/// # Returns
/// Nothing; the arrival flag of `0x8015F4F0` is ignored.
///
/// # Side effects
/// Writes `+0x0B0`, `+0x5CA`, `+0x5CC` (through the stepper) and `+0x102`.
///
/// # Safety
/// The child node must resolve; the two lean tables are file-backed words.
///
/// # Confidence
/// high - the table selector, the `0x100` step, the `0x800` spin and the
/// `1536.0` amplitude are literal; the `qr3` load is the pinned u16 widen.
pub unsafe fn fn_80afdd50(this: usize) {
    let child = call1(W143_FN_80162590, this as u32) as usize;
    let height = read_f32(crate::platform::rel(W143_F32_80B317CC))
        + read_f32(child + 0xB0)
        + read_f32(crate::platform::rel(W143_F32_80B317F0))
            * (crate::game::layouts::DaEnSanboEl::at(this as usize).unk_608() as i32 as f32);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(height);

    let index = platform::read_u32(child + 0x52C) as usize;
    let mode = crate::game::layouts::DaEnSanboEl::at(this as usize).unk_604();
    let target = if mode == 0 {
        read_i16(crate::platform::rel(W141_TABLE_80B31750) + index * 2) as i32
    } else {
        let row = ((mode.wrapping_sub(1) * 4) & 0xC) as usize;
        read_i16(crate::platform::rel(W141_TABLE_80B31758) + row + index * 2) as i32
    };
    let _ = call3(W141_FN_8015F4F0, (this + 0x5CC) as u32, target as u32, 0x100);

    let spin = (crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5ca() as i16).wrapping_add(0x800);
    crate::game::layouts::DaEnSanboEl::at(this as usize).set_unk_5ca(spin as u16);
    let angle = (spin as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B317C8));
    let pitch = (crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5cc() as f32)
        + read_f32(crate::platform::rel(W143_F32_80B317F4)) * w141_sin16(angle);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((pitch as i32 as u16) as i16);
}
