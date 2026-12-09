//! `daEnSanboEl_c`: 35 functions.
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
    crate::game::layouts::DaEnSanboEl::at(actor as usize).set_unk_5d0(0);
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
    platform::in_frame(crate::platform::rel(0x80AF_D880u32), || fn_80afd880(actor));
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
    crate::game::layouts::DEn::at(actor as usize).set_unk_459(landing);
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
    crate::game::layouts::DEn::at(actor as usize).set_unk_459(landing);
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
    let landing = crate::game::layouts::DEn::at(actor as usize).unk_459() as usize;
    let same_side = crate::game::layouts::DActor::at(actor as usize).facing() as usize == landing;
    let table = platform::read_u16(crate::platform::rel(W119_DAT_80B317FC) + landing * 2) as i16;
    let (yaw_step, roll_step);
    if same_side {
        if (crate::game::layouts::DaEnSanboEl::at(actor as usize).unk_604() as i32) == 0 {
            yaw_step = -0x40i16;
            roll_step = table.wrapping_neg();
        } else {
            yaw_step = 0x700i16;
            roll_step = table.wrapping_neg();
        }
    } else if (crate::game::layouts::DaEnSanboEl::at(actor as usize).unk_604() as i32) == 0 {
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
    if (crate::game::layouts::DaEnSanboEl::at(actor as usize).unk_604() as i32) == 0 && player_index < 4 {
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
    let landing = crate::game::layouts::DEn::at(actor as usize).unk_459() as usize;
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
    let player = w141_current_player(this);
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
        crate::game::enemies::switch_state(this, crate::platform::rel(W141_MSG_80B78048) as usize);
    }
}

/// Falls onto the `+0x604` row table and banks the model.
///
/// The x position is the player's x plus `0x80AFD170`'s delta; the y target is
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
    let player = w141_current_player(this);
    let delta = call1_ret_f32(crate::platform::rel(W141_FN_80AFD170), this as u32);
    // observed: `lfs f0,0xAC(r29)`: the x follows the player's x.
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(delta + read_f32(player + 0xAC));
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


/// Registers the eight `daEnSanboEl_c` states.
///
/// States, in link order: `Move`, `Vacume`, `DamageJump` (two variants),
/// `DamageFall`, `CriticalFall`, `FreezeFall`, `Ice`. The first seven share
/// vtable `0x80B6561C` and callback `0x80AFEC20`; `Ice` uses vtable
/// `0x80B655E8`, callback `0x80AFEC80` and an extra word from `0x80AFECE0`.
///
/// Before the first registration the function copies thirty-six parameter
/// words into `0x80B77EE8`; see [`SANBO_EL_PARAM_WORDS`].
///
/// # Original
/// - Ghidra: `FUN_80afe3c0` at `0x80AFE3C0` (2,140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afe3c0_FUN_80afe3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Copies 144 bytes of parameter data, creates eight `fState` records and link
/// nodes, and pushes them onto the global state list.
///
/// # Safety
/// Writable BSS and data; the parameter block and names must be readable.
///
/// # Confidence
/// high - eight distinct `daEnSanboEl_c::StateID_*` strings.
pub unsafe fn register_sanbo_el_states() {
    for (index, &source) in SANBO_EL_PARAM_WORDS.iter().enumerate() {
        platform::write_u32(crate::platform::rel(0x80B7_7EE8) + index * 4, platform::read_u32(crate::platform::rel(source as usize)));
    }

    register_state(
        crate::platform::rel(0x80B7_7F78),
        crate::platform::rel(0x80B7_7F88),
        crate::platform::rel(0x80B6_54D8),
        crate::platform::rel(0x80B6_561C),
        crate::platform::rel(0x80B6_53B8),
        crate::platform::rel(0x80AF_EC20),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7FB8),
        crate::platform::rel(0x80B7_7FC8),
        crate::platform::rel(0x80B6_54F4),
        crate::platform::rel(0x80B6_561C),
        crate::platform::rel(0x80B6_53DC),
        crate::platform::rel(0x80AF_EC20),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7FF8),
        crate::platform::rel(0x80B7_8008),
        crate::platform::rel(0x80B6_5514),
        crate::platform::rel(0x80B6_561C),
        crate::platform::rel(0x80B6_5400),
        crate::platform::rel(0x80AF_EC20),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_8038),
        crate::platform::rel(0x80B7_8048),
        crate::platform::rel(0x80B6_5538),
        crate::platform::rel(0x80B6_561C),
        crate::platform::rel(0x80B6_5424),
        crate::platform::rel(0x80AF_EC20),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_8078),
        crate::platform::rel(0x80B7_8088),
        crate::platform::rel(0x80B6_5560),
        crate::platform::rel(0x80B6_561C),
        crate::platform::rel(0x80B6_5448),
        crate::platform::rel(0x80AF_EC20),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_80B8),
        crate::platform::rel(0x80B7_80C8),
        crate::platform::rel(0x80B6_5584),
        crate::platform::rel(0x80B6_561C),
        crate::platform::rel(0x80B6_546C),
        crate::platform::rel(0x80AF_EC20),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_80F8),
        crate::platform::rel(0x80B7_8108),
        crate::platform::rel(0x80B6_55A8),
        crate::platform::rel(0x80B6_561C),
        crate::platform::rel(0x80B6_5490),
        crate::platform::rel(0x80AF_EC20),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_8138),
        crate::platform::rel(0x80B7_8144),
        crate::platform::rel(0x80B6_55CC),
        crate::platform::rel(0x80B6_55E8),
        crate::platform::rel(0x80B6_54B4),
        crate::platform::rel(0x80AF_EC80),
        Some(call0_ret_u32(crate::platform::rel(0x80AF_ECE0))),
    );
}

/// Allocates and constructs one `0x618`-byte sanbo actor.
///
/// # Original
/// - Ghidra: `FUN_80afc990` at `0x80AFC990` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc990_FUN_80afc990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Installs the class vtable `0x80B65138`, initialises the animation holder at
/// `+0x524`, the two-slot matrix table at `+0x544` and the counters
/// `+0x540`, `+0x5C4`, `+0x5C8`, `+0x5D0`.
///
/// # Safety
/// The allocator and the base constructor must be usable.
///
/// # Confidence
/// medium - the layout is literal; the roles of `0x80069020` and `0x802DC9A0`
/// are inferred from the following binder.
pub unsafe fn fn_80afc990() -> usize {
    let actor = call1(W119_FN_801628C0, 0x618) as usize;
    if actor != 0 {
        call1(W119_FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W119_VTABLE_80B65138) as u32);
        call1(W119_FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call5(
            W119_FN_802DC9A0,
            (actor + 0x544) as u32,
            W119_FN_80169CD0 as u32,
            W119_FN_80169D20 as u32,
            0x40,
            2,
        );
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u16(actor + 0x5C8, 0);
        platform::write_u32(actor + 0x5D0, 1);
    }
    actor
}

/// Loads `g3d/sanbo.brres` and binds one of the two head clips.
///
/// The clip pair is chosen from the parity test on `+0x604`: a zero slot index
/// selects element `0` of each two-entry pointer table, a non-zero index
/// selects element `1`.
///
/// # Original
/// - Ghidra: `FUN_80afcb50` at `0x80AFCB50` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afcb50_FUN_80afcb50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Writes the model at `+0x540` and the two bound holders at `+0x544`/`+0x584`.
///
/// # Safety
/// `actor` must be writable and the asset manager usable.
///
/// # Confidence
/// medium - the loader, the two clips and the bind arguments are literal; the
/// exact meaning of the `uVar2` parity mask is `// observed:` only.
pub unsafe fn fn_80afcb50(actor: usize) {
    call5(
        W119_FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W119_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        W119_FN_800DF180,
        platform::read_u32(W119_DAT_8042A038) + 4,
        crate::platform::rel(W119_STR_SANBO) as u32,
        crate::platform::rel(W119_STR_SANBO_BRRES) as u32,
    );
    platform::write_u32(actor + 0x540, model);

    // observed: `(-slot | slot) >> 29 & 4` is 0 for slot 0 and 4 otherwise,
    // i.e. the byte offset of the second pointer-table entry.
    let variant = if platform::read_i32(actor + 0x604) == 0 {
        0usize
    } else {
        4usize
    };

    let mut head = crate::platform::GuestLocal::new( [0u32; 1]);
    head[0] = call2(
        W119_FN_80239E30,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(W119_PTR_SANBO_HEAD) + variant),
    );
    call6(
        W119_FN_80169D90,
        (actor + 0x544) as u32,
        head.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x128,
        1,
        0,
    );
    call1(W119_FN_80064BD0, (actor + 0x544) as u32);

    let mut head_orange = crate::platform::GuestLocal::new( [0u32; 1]);
    head_orange[0] = call2(
        W119_FN_80239E30,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(W119_PTR_SANBO_HEAD_ORANGE) + variant),
    );
    call6(
        W119_FN_80169D90,
        (actor + 0x584) as u32,
        head_orange.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x128,
        1,
        0,
    );
    call1(W119_FN_80064BD0, (actor + 0x584) as u32);
    call1(W119_FN_800690E0, (actor + 0x524) as u32);
}

/// Per-frame state step: runs the sub-object update and the scale ramp.
///
/// While `+0x60C` is still positive the timer is decremented and
/// [`fn_80afcdd0`] recomputes the `+0x5E0..+0x5E8` triple; otherwise the three
/// words are reset to the rest value. The render block at `+0x148` and the
/// alive flag at `+0x5D0` are then updated.
///
/// # Original
/// - Ghidra: `FUN_80afcc50` at `0x80AFCC50` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afcc50_FUN_80afcc50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual call on `actor + 0x394`, [`fn_80afd210`], [`fn_80afcdd0`],
/// `0x8008C2C0` and possibly `0x80064F50(actor, 0)`.
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// medium - the branch and the stores are literal; the `+0x10` virtual slot
/// role is inferred.
pub unsafe fn fn_80afcc50(actor: usize) -> u32 {
    let sub = actor + 0x394;
    let sub_vtable = platform::read_u32(sub) as usize;
    call1(platform::read_u32(sub_vtable + 0x10) as usize, sub as u32);
    platform::in_frame(crate::platform::rel(0x80AF_D210u32), || fn_80afd210(actor));
    let rest = platform::read_u32(crate::platform::rel(W119_DAT_80B317A8));
    if crate::game::layouts::DaEnSanboEl::at(actor as usize).unk_60c() < 1 {
        crate::game::layouts::DaEnSanboEl::at(actor as usize).set_unk_5e0(rest);
        crate::game::layouts::DaEnSanboEl::at(actor as usize).set_unk_5e4(rest);
        crate::game::layouts::DaEnSanboEl::at(actor as usize).set_unk_5e8(rest);
    } else {
        crate::game::layouts::DaEnSanboEl::at(actor as usize).set_unk_60c(crate::game::layouts::DaEnSanboEl::at(actor as usize).unk_60c() - 1);
        fn_80afcdd0(actor);
    }
    call1(W119_FN_8008C2C0, (actor + 0x148) as u32);
    if (crate::game::layouts::DaEnSanboEl::at(actor as usize).unk_5d0() as i32) == 0 {
        call2(W119_FN_80064F50, actor as u32, 0);
    }
    1
}

/// Recomputes the three-word scale ramp from the `+0x60C`/`+0x610` counters.
///
/// The up-ramp and down-ramp are linear blends between the rest value and the
/// plateau value. Crossing the plateau flips the `+0x5C4` matrix slot exactly
/// once through the `+0x614` latch.
///
/// # Original
/// - Ghidra: `FUN_80afcdd0` at `0x80AFCDD0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afcdd0_FUN_80afcdd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Writes the `f32` triple at `+0x5E0`, and the `+0x5C4`/`+0x614` pair.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// medium - the two blends are literal; `(double)CONCAT44(0x43300000, x ^
/// 0x80000000) - 0x80B317B8` is the Metrowerks unsigned-int-to-double idiom,
/// so it is written as `x as f64`.
pub unsafe fn fn_80afcdd0(actor: usize) {
    let rest = read_f32(crate::platform::rel(W119_DAT_80B317B0));
    // observed 0x80AFCDE8/0x80AFCE20: both conversions are the signed
    // `xoris 0x8000` idiom, and `ramp` is a single-precision product truncated
    // by `fctiwz` (`0x80AFCE10/14`).
    let total = platform::read_i32(actor + 0x610);
    let elapsed = total.wrapping_sub(platform::read_i32(actor + 0x60C));
    let ramp = (read_f32(crate::platform::rel(W119_DAT_80B317AC)) * total as f32) as i32;

    let value = if elapsed < ramp {
        (rest / ramp as f32) * elapsed as f32
    } else {
        if platform::read_i32(actor + 0x614) == 0 {
            platform::write_i32(actor + 0x614, 1);
            let slot = platform::read_u32(actor + 0x5C4).wrapping_add(1) & 1;
            platform::write_u32(actor + 0x5C4, slot);
        }
        rest - (rest / (total - ramp) as f32) * (elapsed - ramp) as f32
    };
    write_f32(actor + 0x5E0, value);
    write_f32(actor + 0x5E4, value);
    write_f32(actor + 0x5E8, value);
}

/// Places the active matrix slot from the pose and adds the accumulated offset.
///
/// # Original
/// - Ghidra: `FUN_80afced0` at `0x80AFCED0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afced0_FUN_80afced0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Rebuilds `+0x7C` through `0x8016A170`/`0x8016A150`/`0x8016A1A0` on the
/// matrix entry selected by `+0x5C4`.
///
/// # Safety
/// `actor` must be writable and the slot index `0` or `1`.
///
/// # Confidence
/// medium - the offset arithmetic is literal; `0x8016A170`'s exact role is
/// inferred from the two matrix writers that follow it.
pub unsafe fn fn_80afced0(actor: usize) {
    if platform::read_i32(actor + 0x5C4) == 0 || platform::read_i32(actor + 0x604) == 0 {
        platform::in_frame(crate::platform::rel(0x80AF_CFA0u32), || fn_80afcfa0(actor));
    } else {
        platform::in_frame(crate::platform::rel(0x80AF_D060u32), || fn_80afd060(actor));
    }
    let slot = platform::read_i32(actor + 0x5C4) as isize;
    let holder = (actor as isize + slot * 0x40 + 0x544) as usize;
    call2(W119_FN_8016A170, holder as u32, (actor + 0x7C) as u32);

    let velocity = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xDC) + read_f32(actor + 0x5E0),
        read_f32(actor + 0xE0) + read_f32(actor + 0x5E4),
        read_f32(actor + 0xE4) + read_f32(actor + 0x5E8),
    ]);
    call2(
        W119_FN_8016A150,
        holder as u32,
        velocity.as_ptr() as u32,
    );
    call2(W119_FN_8016A1A0, holder as u32, 0);
}

/// Builds the base matrix from the actor position and angle triple.
///
/// # Original
/// - Ghidra: `FUN_80afcfa0` at `0x80AFCFA0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afcfa0_FUN_80afcfa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and its three angle words.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// medium - the copy and the three angle writers are literal; the roles of the
/// axis words are inferred from their offsets.
pub unsafe fn fn_80afcfa0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    call3(
        W119_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        W119_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    let mut middle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        W119_FN_8016EDD0,
        (actor + 0x7C) as u32,
        middle.as_mut_ptr() as u32,
    );
    let mut first = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        W119_FN_8016ECB0,
        (actor + 0x7C) as u32,
        first.as_mut_ptr() as u32,
    );
    let mut third = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        W119_FN_8016EEF0,
        (actor + 0x7C) as u32,
        third.as_mut_ptr() as u32,
    );
}

/// Builds the base matrix with three lazily initialised angle offsets.
///
/// The offsets at `0x80B7817C..0x80B78180` are seeded on the first call:
/// `(0x1333, 0, -0xE38)`, then added to the actor's angle triple.
///
/// # Original
/// - Ghidra: `FUN_80afd060` at `0x80AFD060` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd060_FUN_80afd060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Initialises the three global offsets once and writes the matrix at `+0x7C`.
///
/// # Safety
/// `actor` must be writable; the globals are process-wide.
///
/// # Confidence
/// medium - the lazy seed and the three adds are literal; the offset roles are
/// `// inferred:` from their use as angle deltas.
pub unsafe fn fn_80afd060(actor: usize) {
    if platform::read_u8(crate::platform::rel(W119_DAT_80B78178)) == 0 {
        platform::write_u16(crate::platform::rel(W119_DAT_80B7817C), 0x1333);
        platform::write_u16(crate::platform::rel(W119_DAT_80B7817E), 0);
        platform::write_u16(crate::platform::rel(W119_DAT_80B78180), (-0xE38i16) as u16);
        platform::write_u8(crate::platform::rel(W119_DAT_80B78178), 1);
    }

    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (platform::read_u16(actor + 0x100) as i16)
            .wrapping_add(platform::read_u16(crate::platform::rel(W119_DAT_80B7817C)) as i16)
            as u16,
        (platform::read_u16(actor + 0x102) as i16)
            .wrapping_add(platform::read_u16(crate::platform::rel(W119_DAT_80B7817E)) as i16)
            as u16,
        (platform::read_u16(actor + 0x104) as i16)
            .wrapping_add(platform::read_u16(crate::platform::rel(W119_DAT_80B78180)) as i16)
            as u16,
    ]);
    call3(
        W119_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        W119_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    let mut third = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        W119_FN_8016EEF0,
        (actor + 0x7C) as u32,
        third.as_mut_ptr() as u32,
    );
    let mut first = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        W119_FN_8016ECB0,
        (actor + 0x7C) as u32,
        first.as_mut_ptr() as u32,
    );
    let mut middle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        W119_FN_8016EDD0,
        (actor + 0x7C) as u32,
        middle.as_mut_ptr() as u32,
    );
}

/// Stores the offset from the first player into the two-word relative pair.
///
/// # Original
/// - Ghidra: `FUN_80afd210` at `0x80AFD210` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd210_FUN_80afd210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// When a first player exists, writes `+0x164`, `+0x168`, `+0x16C`, `+0x170`.
///
/// # Safety
/// `actor` must be writable and the player list readable.
///
/// # Confidence
/// medium - the subtraction is literal; the two stored words have no proven
/// meaning and are `// unknown:` beyond being a direction pair.
pub unsafe fn fn_80afd210(actor: usize) {
    // observed 0x80AFD224: `r3` still holds the actor when `0x80162590` runs,
    // and that body reads `+0x10(r3)`.
    let player = call1(W119_FN_80162590, actor as u32) as usize;
    if player != 0 {
        let player_x = read_f32(player + 0xAC);
        write_f32(actor + 0x168, read_f32(actor + 0xB0) - read_f32(player + 0xB0));
        write_f32(actor + 0x164, read_f32(actor + 0xAC) - player_x);
        platform::write_u32(actor + 0x16C, platform::read_u32(crate::platform::rel(W119_DAT_80B317CC)));
        platform::write_u32(actor + 0x170, platform::read_u32(crate::platform::rel(W119_DAT_80B317D0)));
    }
}

/// Seeds the type-specific scale pair and enters the next state.
///
/// # Original
/// - Ghidra: `FUN_80afd280` at `0x80AFD280` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd280_FUN_80afd280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
/// - `side`: stored into the `+0x348` side byte.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF0`, sets one of the `+0x120` bits `0x10`/`0x20`,
/// clears `+0x5D0` and switches state through vtable slot `+0xD4`.
///
/// # Safety
/// `actor` must be live with a valid vtable.
///
/// # Confidence
/// medium - the table indices and the two flag bits are literal; the state
/// descriptor `0x80B78144` is untranslated.
pub unsafe fn fn_80afd280(actor: usize, side: u8) {
    if platform::read_i32(actor + 0x490) == 0 {
        // observed 0x80AFD2A8: `r3` is still the actor when `0x80162590` runs.
        call1(W119_FN_80162590, actor as u32);
        platform::write_u8(actor + 0x348, side);
        let index = platform::read_i32(actor + 0x608) as usize;
        platform::write_u32(
            actor + 0xE8,
            platform::read_u32(crate::platform::rel(W119_DAT_80B77F30) + index * 8),
        );
        platform::write_u32(
            actor + 0xEC,
            platform::read_u32(crate::platform::rel(W119_DAT_80B77F34) + index * 8),
        );
        platform::write_u32(actor + 0xF0, platform::read_u32(crate::platform::rel(W119_DAT_80B317A8)));
        if platform::read_i32(actor + 0x604) == 0 {
            platform::write_u32(actor + 0x120, platform::read_u32(actor + 0x120) | 0x10);
        } else {
            platform::write_u32(actor + 0x120, platform::read_u32(actor + 0x120) | 0x20);
        }
        platform::write_u32(actor + 0x5D0, 0);
        switch_state(actor, crate::platform::rel(W119_STATE_80B78144));
    }
}

/// Seeds the `+0xE8`/`+0xEC` scale pair from a rate and enters a state.
///
/// # Original
/// - Ghidra: `FUN_80afd500` at `0x80AFD500` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd500_FUN_80afd500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: `f64` blend rate, truncated to `f32` for `+0xEC`.
/// - `actor`: the sanbo actor.
/// - `code`: stored at `+0x5D4`.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0x5D4`, `+0x5D8` and switches through `+0xD4`.
///
/// # Safety
/// `actor` must be live with a valid vtable.
///
/// # Confidence
/// medium - the comparison and stores are literal; the callee's jump table was
/// not recovered, so the state descriptor role is from the call site only.
pub unsafe fn fn_80afd500(rate: f64, actor: usize, code: u32) {
    let rest = read_f32(crate::platform::rel(W119_DAT_80B317A8));
    write_f32(actor + 0xE8, rest);
    write_f32(actor + 0xEC, rate as f32);
    platform::write_u32(actor + 0x5D4, code);
    if (rate as f32) <= rest {
        platform::write_u32(actor + 0x5D8, 1);
    } else {
        platform::write_u32(actor + 0x5D8, 0);
    }
    switch_state(actor, crate::platform::rel(W119_STATE_80B78008));
}

/// Seeds the scale pair from the per-type table and retires the alive flag.
///
/// # Original
/// - Ghidra: `FUN_80afd550` at `0x80AFD550` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd550_FUN_80afd550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
/// - `index`: selects one word of the `0x8042C1B0` table.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, clears `+0x5D0` and switches through `+0xD4`.
///
/// # Safety
/// `actor` must be live with a valid vtable.
///
/// # Confidence
/// medium - the table base is the folded literal `-0x7FBD3E50`; the state
/// descriptor is untranslated.
pub unsafe fn fn_80afd550(actor: usize, index: u32) {
    platform::write_u32(
        actor + 0xE8,
        platform::read_u32(W119_DAT_8042C1B0 + index as usize * 4),
    );
    platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(W119_DAT_80B317E4)));
    platform::write_u32(actor + 0x5D0, 0);
    switch_state(actor, crate::platform::rel(W119_STATE_80B78088));
}

/// Seeds a scaled per-type pair and retires the alive flag.
///
/// # Original
/// - Ghidra: `FUN_80afd590` at `0x80AFD590` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd590_FUN_80afd590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
/// - `index`: selects one pair of the `0x80B77EE8`/`0x80B77EEC` tables.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, clears `+0x5D0` and switches through `+0xD4`.
///
/// # Safety
/// `actor` must be live with a valid vtable.
///
/// # Confidence
/// medium - the stride-8 indexing and the multiply are literal; the state
/// descriptor is untranslated.
pub unsafe fn fn_80afd590(actor: usize, index: u32) {
    let offset = index as usize * 8;
    platform::write_u32(
        actor + 0xE8,
        platform::read_u32(crate::platform::rel(W119_DAT_80B77EE8) + offset),
    );
    let scaled = read_f32(crate::platform::rel(W119_DAT_80B317E8)) * read_f32(crate::platform::rel(W119_DAT_80B77EEC) + offset);
    platform::write_u32(actor + 0x5D0, 0);
    write_f32(actor + 0xEC, read_f32(crate::platform::rel(W119_DAT_80B317E4)) + scaled);
    switch_state(actor, crate::platform::rel(W119_STATE_80B780C8));
}

/// Seeds the interpolation counters from a source point and enters a state.
///
/// `+0x5F4`/`+0x5F0` hold the full count and its remaining ticks; `+0x5FC`/
/// `+0x5F8` hold the same for the vertical component, scaled by `3/4` with
/// truncation toward zero.
///
/// # Original
/// - Ghidra: `FUN_80afd670` at `0x80AFD670` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd670_FUN_80afd670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
/// - `source`: readable block; its word `0` goes to `+0x368` and its `+0xAC`
///   is compared with the actor's x.
/// - `count`: tick count stored in the two counters.
///
/// # Side effects
/// Writes `+0x600`, the four counters, `+0x368`, and calls the `+0x394`
/// sub-object's `+0x1C` slot.
///
/// # Safety
/// Both pointers must be readable and `actor` writable.
///
/// # Confidence
/// medium - the arithmetic is literal; the virtual slot `+0x1C` role is
/// inferred.
pub unsafe fn fn_80afd670(actor: usize, source: usize, count: u32) {
    if read_f32(source + 0xAC) < read_f32(actor + 0xAC) {
        platform::write_u32(actor + 0x600, 1);
    } else {
        platform::write_u32(actor + 0x600, 0);
    }
    platform::write_u32(actor + 0x5F4, count);
    platform::write_u32(actor + 0x5F0, count);
    let quarter = (count as i32).wrapping_mul(3) / 4;
    platform::write_i32(actor + 0x5FC, quarter);
    platform::write_i32(actor + 0x5F8, quarter);
    platform::write_u32(actor + 0x368, platform::read_u32(source));
    switch_state(actor, crate::platform::rel(W119_STATE_80B77FC8));

    let sub = actor + 0x394;
    let sub_vtable = platform::read_u32(sub) as usize;
    call1(platform::read_u32(sub_vtable + 0x1C) as usize, sub as u32);
}

/// Interpolates the actor position toward a sampled matrix point.
///
/// # Original
/// - Ghidra: `FUN_80afd720` at `0x80AFD720` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd720_FUN_80afd720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Decrements the two counter pairs (clamped at `0`), samples the object
/// resolved from `+0x368`, and writes the blended `+0xAC..+0xB4` triple.
///
/// # Safety
/// `actor` must be live and the handle at `+0x368` resolvable.
///
/// # Confidence
/// medium - the blend is literal; `0x80152480`/`0x8016F130` are inferred to
/// sample and extract the target point from the way they are paired.
pub unsafe fn fn_80afd720(actor: usize) {
    let handle = platform::read_u32(actor + 0x368);
    let object = call1(W119_FN_80162D00, handle) as usize;
    let mut matrix = crate::platform::GuestLocal::new( [0u8; 0x30]);
    call2(
        W119_FN_80152480,
        object as u32,
        matrix.as_mut_ptr() as u32,
    );
    let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        W119_FN_8016F130,
        matrix.as_mut_ptr() as u32,
        target.as_mut_ptr() as u32,
    );

    let mut remaining = platform::read_i32(actor + 0x5F0) - 1;
    if remaining < 1 {
        remaining = 0;
    }
    platform::write_i32(actor + 0x5F0, remaining);
    let mut remaining_y = platform::read_i32(actor + 0x5F8) - 1;
    if remaining_y < 1 {
        remaining_y = 0;
    }
    platform::write_i32(actor + 0x5F8, remaining_y);

    let horizontal = remaining as f32 / platform::read_i32(actor + 0x5F4) as f32;
    let horizontal_rest = read_f32(crate::platform::rel(W119_DAT_80B317A4)) - horizontal;
    let vertical = remaining_y as f32 / platform::read_i32(actor + 0x5FC) as f32;
    let vertical_rest = read_f32(crate::platform::rel(W119_DAT_80B317A4)) - vertical;

    write_f32(
        actor + 0xAC,
        horizontal * read_f32(actor + 0xAC) + horizontal_rest * target[0],
    );
    write_f32(
        actor + 0xB0,
        vertical * read_f32(actor + 0xB0) + vertical_rest * target[1],
    );
    write_f32(
        actor + 0xB4,
        horizontal * read_f32(actor + 0xB4) + horizontal_rest * target[2],
    );
}

/// Subtracts the per-frame yaw step from the offset triple at `+0xDC..+0xE4`.
///
/// # Original
/// - Ghidra: `FUN_80afd860` at `0x80AFD860` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd860_FUN_80afd860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Writes the same reduced value to all three words.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// high - one subtract and three stores are the whole body.
pub unsafe fn fn_80afd860(actor: usize) {
    let value = crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - read_f32(crate::platform::rel(W119_DAT_80B317EC));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(value);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(value);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(value);
}

/// Adds the sanbo slot angle offset to the two angle words.
///
/// # Original
/// - Ghidra: `FUN_80afd880` at `0x80AFD880` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd880_FUN_80afd880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo actor.
///
/// # Side effects
/// Adds words `0` and `2` of the [`fn_80afa570`] triple to `+0x100`/`+0x104`.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// medium - the adds are literal; the export passes the player into
/// `0x80AFA570` although its body ignores every argument but the output.
pub unsafe fn fn_80afd880(actor: usize) {
    // observed: `bl 0x80162590` first; its result goes to 0x80AFA570 in r4,
    // which that body overwrites (`li r4,0`) without reading, so the Rust
    // body keeps its one argument.
    let _ = call1(0x8016_2590, actor as u32);
    let mut delta = crate::platform::GuestLocal::new( [0i16; 3]);
    fn_80afa570(delta.as_mut_ptr() as usize);
    platform::write_u16(
        actor + 0x100,
        (platform::read_u16(actor + 0x100) as i16).wrapping_add(delta[0]) as u16,
    );
    platform::write_u16(
        actor + 0x104,
        (platform::read_u16(actor + 0x104) as i16).wrapping_add(delta[2]) as u16,
    );
}

/// Constant producer for the `daEnSanboEl_c` state registration.
///
/// # Original
/// - Ghidra: `FUN_80afece0` at `0x80AFECE0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afece0_FUN_80afece0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The `main.dol` descriptor word `0x80358004`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only returns a constant.
///
/// # Confidence
/// high - the single literal return is the whole body.
pub unsafe fn fn_80afece0() -> u32 {
    W119_CONST_80358004
}

/// Byte-identical twin of [`fn_80a2f830`].
///
/// # Original
/// - Ghidra: `FUN_80afedd0` at `0x80AFEDD0` (224 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80afedd0_FUN_80afedd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the head of a `+0x30` child chain.
///
/// # Returns
/// The same node [`fn_80a2f830`] would return.
///
/// # Side effects
/// Five vtable slot `+0xC` dispatches per level.
///
/// # Safety
/// Every `+0x30` link must be a live object with a valid vtable.
///
/// # Confidence
/// high - all 56 words are identical to [`fn_80a2f830`] except the two branch
/// displacements, which the relative `bl` re-encodes identically; the row is a
/// separate function and recurses into itself.
pub unsafe fn fn_80afedd0(this: usize) -> usize {
    let mut node = this;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    platform::in_frame(crate::platform::rel(0x80AF_EDD0u32), || fn_80afedd0(platform::read_u32(node + 0x30) as usize))
}

/// Compares the text after the last `:` on both sides and returns `1` on a
/// match.
///
/// # Original
/// - Ghidra: `FUN_80afeeb0` at `0x80AFEEB0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afeeb0_FUN_80afeeb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object whose vtable (at offset `0`) slot `+0x20` returns its own
///   qualified name as a `char *`.
/// - `name`: candidate name, for example `g3d/sanbo.brres:sanbo_body`.
///
/// # Returns
/// `1` when the two suffixes after the last `:` compare equal, else `0`.
///
/// # Side effects
/// None; three helper calls.
///
/// # Safety
/// `name` must be a NUL-terminated string and the vtable slot must be live.
///
/// # Confidence
/// high - the two `strrchr` calls, both `+1` skips and the `strcmp` are literal.
/// The second `+1` is unconditional, exactly as in the shipped stream.
pub unsafe fn fn_80afeeb0(this: usize, name: *const u8) -> u32 {
    let mut candidate = name as u32;
    let first = call2(W136_FN_802E1C40, candidate, 0x3A);
    if first != 0 {
        candidate = first.wrapping_add(1);
    }

    // observed: the dispatch is slot `+0x20` of the vtable stored at offset 0,
    // not of the class vtable at `+0x60`.
    let vtable = platform::read_u32(this) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, this as u32);
    let last = call2(W136_FN_802E1C40, own, 0x3A);
    u32::from(call2(W136_FN_802E1AB4, last.wrapping_add(1), candidate) == 0)
}

/// `daEnSanboEl_c` state callback: clears the record and optionally frees it.
///
/// This is the callback of the seven non-`Ice` states registered by
/// [`register_sanbo_el_states`].
///
/// # Original
/// - Ghidra: `FUN_80afec20` at `0x80AFEC20` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afec20_FUN_80afec20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: registered state record; zero is returned untouched.
/// - `mode`: positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// `0x8015F800(state, 0)` and, for a positive `mode`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the guard, both calls and the `> 0` test are explicit.
pub unsafe fn fn_80afec20(state: usize, mode: i32) -> usize {
    if state != 0 {
        let _ = call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            let _ = call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// `daEnSanboEl_c` `Ice` state callback.
///
/// This is the callback of the eighth (`Ice`) state registered by
/// [`register_sanbo_el_states`]; it is byte-identical to [`fn_80afec20`] apart from one
/// duplicated zero test.
///
/// # Original
/// - Ghidra: `FUN_80afec80` at `0x80AFEC80` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afec80_FUN_80afec80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: registered state record; zero is returned untouched.
/// - `mode`: positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// `0x8015F800(state, 0)` and, for a positive `mode`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the second `beq` at `0x80AFECA4` tests the same `CR0` as the first and
/// is therefore unreachable; the observable behaviour matches the sibling.
pub unsafe fn fn_80afec80(state: usize, mode: i32) -> usize {
    if state != 0 {
        // observed: the second `beq` on the same compare is dead code; only the
        // live path is modelled.
        let _ = call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            let _ = call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80afef70` at `0x80AFEF70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afef70_FUN_80afef70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`; also the first two call arguments.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80afef70(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` state trampoline, `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80afefa0` at `0x80AFEFA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afefa0_FUN_80afefa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80afefa0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 126b.9 `0x80AFD170` mode-driven heading step ----------------------------

/// Steps a per-mode heading phase and returns the `0.7`/`1.34` sine term.
///
/// `+0x604` selects the step: `0x600` for mode 0, otherwise one of four `s16`
/// entries at `0x80B31778` indexed by `(mode - 1) & 3`. `+0x608` selects the
/// amplitude, `0.7` when zero and `1.34` otherwise. The phase `+0x5C8` is
/// advanced by the step and the product is returned; nothing is stored, so the
/// caller owns the position update.
///
/// # Original
/// - Ghidra: `FUN_80afd170` at `0x80AFD170` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afd170_FUN_80afd170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x604` the step mode, `+0x608` the amplitude
///   selector, `+0x5C8` the `s16` phase.
///
/// # Returns
/// `amplitude * sin(phase)`, in `f1`.
///
/// # Side effects
/// Writes `+0x5C8` only; calls `0x80237BD0`.
///
/// # Safety
/// None beyond the `this` pointer: the table is file-backed and four entries
/// long, and a larger mode masks into it.
///
/// # Confidence
/// high - the `lhax` with its `rlwinm` mask, both amplitude words, the `0x600`
/// default and the return path are literal.
pub unsafe fn fn_80afd170(this: usize) -> f32 {
    let mode = crate::game::layouts::DaEnSanboEl::at(this as usize).unk_604();
    let step = if mode == 0 {
        0x600
    } else {
        read_i16(crate::platform::rel(W144_TABLE_80B31778) + ((mode.wrapping_sub(1) << 1) & 6) as usize) as i32
    };

    let amplitude = if crate::game::layouts::DaEnSanboEl::at(this as usize).unk_608() == 0 {
        read_f32(crate::platform::rel(W144_F32_80B317C0))
    } else {
        read_f32(crate::platform::rel(W144_F32_80B317C4))
    };

    let phase = ((crate::game::layouts::DaEnSanboEl::at(this as usize).unk_5c8() as i16) as i32).wrapping_add(step);
    crate::game::layouts::DaEnSanboEl::at(this as usize).set_unk_5c8(phase as u16);
    amplitude * w141_sin16((phase as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B317C8)))
}
