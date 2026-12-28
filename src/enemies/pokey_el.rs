//! Unit pokey_el: class daEnSanboEl_c (src/enemies/pokey_el.rs), derived from dEn_c (layouts/actor/daEnSanboEl_c.json), 0x618 bytes, constructed by da_en_sanbo_el_c_class_init.
//! One segment of the sanbo column (the Pokey-like body of daEnSanbo_c, layouts/enemies-hz/daEnSanbo_c.json); each segment is connected to its parent and reads the parent's position.
//! States, in link order: Move, Vacume, DamageJump, DamageJump_Fin, DamageFall, CriticalFall, FreezeFall, Ice; registered by register_sanbo_el_states.
//! Per-state update functions: Move da_en_sanbo_el_execute_state_move, Vacume da_en_sanbo_el_execute_state_vacume, DamageJump da_en_sanbo_el_execute_state_damage_jump, DamageJump_Fin da_en_sanbo_el_execute_state_damage_jump_fin, CriticalFall da_en_sanbo_el_execute_state_critical_fall, FreezeFall da_en_sanbo_el_execute_state_freeze_fall.
//! Start with da_en_sanbo_el_c_class_init (construction) and register_sanbo_el_states, then da_en_sanbo_el_execute (per-frame execute), then the state functions above.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl8042C1B0, Tbl80B31750, Tbl80B317FC, Tbl80B31820, Tbl80B77EE8, Tbl80B77F30, Tbl80B77F34};
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DEn};
use crate::game::layouts::{DActor, DaEnSanboEl};
use crate::game::layouts::{DActorMultiState, DBaseActor, SourceRecord};

/// `dCc_c::clear( void )`.
const D_CC_CLEAR: usize = 0x8008_C2C0;
/// `DoStuffAndMarkDead`.
const DO_STUFF_AND_MARK_DEAD: usize = 0x8009_7170;
/// `sLib::chase( float*, float, float )`.
const S_LIB_CHASE: usize = 0x8015_F470;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = W119_DAT_80B317A8;
const F_1: usize = W119_DAT_80B317A4;
const F_1_2: usize = W119_DAT_80B31800;
const F_2_5: usize = W119_DAT_80B31810;
const F_1_5: usize = W119_DAT_80B317E4;
const F_NEG_4: usize = W119_DAT_80B31814;
const F_NEG_0_1875: usize = W119_DAT_80B31818;
const F_0_025: usize = W119_DAT_80B3181C;
const STATE_DAMAGE_JUMP_FIN: u32 = W141_MSG_80B78048;
const F_8: usize = W143_F32_80B317CC;
const F_16: usize = W143_F32_80B317F0;
const F_0_003906: usize = W143_F32_80B317C8;
const F_1536: usize = W143_F32_80B317F4;
const STATE_MOVE: u32 = 0x80B7_7F88;
const STR_DA_EN_SANBO_EL_C_STATE_ID_MOVE: u32 = 0x80B6_54D8;
const STATE_VACUME: u32 = 0x80B7_7FC8;
const STR_DA_EN_SANBO_EL_C_STATE_ID_VACUME: u32 = 0x80B6_54F4;
const STATE_DAMAGE_JUMP: u32 = 0x80B7_8008;
const STR_DA_EN_SANBO_EL_C_STATE_ID_DAMAGE_JUMP: u32 = 0x80B6_5514;
const STATE_DAMAGE_JUMP_FIN_2: u32 = 0x80B7_8048;
const STR_DA_EN_SANBO_EL_C_STATE_ID_DAMAGE_JUMP_FI: u32 = 0x80B6_5538;
const STATE_DAMAGE_FALL: u32 = 0x80B7_8088;
const STR_DA_EN_SANBO_EL_C_STATE_ID_DAMAGE_FALL: u32 = 0x80B6_5560;
const STATE_CRITICAL_FALL: u32 = 0x80B7_80C8;
const STR_DA_EN_SANBO_EL_C_STATE_ID_CRITICAL_FALL: u32 = 0x80B6_5584;
const STATE_FREEZE_FALL: u32 = 0x80B7_8108;
const STR_DA_EN_SANBO_EL_C_STATE_ID_FREEZE_FALL: u32 = 0x80B6_55A8;
const STR_DA_EN_SANBO_EL_C_STATE_ID_ICE: u32 = 0x80B6_55CC;
const STR_SANBO: usize = W119_STR_SANBO;
const STR_G3D_SANBO_BRRES: usize = W119_STR_SANBO_BRRES;
const F_0_3: usize = W119_DAT_80B317B0;
const F_0_6: usize = W119_DAT_80B317AC;
const F_6: usize = W119_DAT_80B317D0;
const STATE_DAMAGE_JUMP_2: usize = W119_STATE_80B78008;
const STATE_DAMAGE_FALL_2: usize = W119_STATE_80B78088;
const F_0_333: usize = W119_DAT_80B317E8;
const STATE_CRITICAL_FALL_2: usize = W119_STATE_80B780C8;
const STATE_VACUME_2: usize = W119_STATE_80B77FC8;
const F_0_0235: usize = W119_DAT_80B317EC;
const F_0_7: usize = W144_F32_80B317C0;
const F_1_34: usize = W144_F32_80B317C4;


/// Initialises the Vacume state: releases the render block and clears the alive flag.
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
pub unsafe fn da_en_sanbo_el_initialize_state_vacume(actor: usize) {
    let segment = DaEnSanboEl::at(actor);
    let act = DActor::at(actor);
    call1(D_CC_RELEASE, act.cc().addr);
    segment.set_alive(0);
}

/// Per-frame Vacume update: shrinks the uniform scale by a fixed step, then adds an offset from the
/// helper in the pokey unit to the x and z angles.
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
/// Calls [`pokey_el_shrink_uniform_scale_80afd860`] and [`pokey_el_add_angle_delta_xz_80afd880`].
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// medium - both calls are literal; the export drops the argument of
/// `0x80AFD860` even though that body reads `param_1`.
pub unsafe fn da_en_sanbo_el_execute_state_vacume(actor: usize) {
    pokey_el_shrink_uniform_scale_80afd860(actor);
    platform::in_frame(rel(0x80AF_D880u32), || pokey_el_add_angle_delta_xz_80afd880(actor));
}

/// Initialises the DamageFall state: releases the render block, sets facing from the sign of the y
/// angle, and sets unk_459 when the x speed is negative.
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
pub unsafe fn da_en_sanbo_el_initialize_state_damage_fall(actor: usize) {
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_CC_RELEASE, act.cc().addr);
    let side = if ((body.angle().y() as u16) as i16) < 0 {
        1
    } else {
        0
    };
    act.set_facing(side);
    let landing = if !(body.speed().x() >= ro_f32(F_0)) {
        1
    } else {
        0
    };
    en.set_unk_459(landing);
}

/// Initialises the CriticalFall state with the same body as the DamageFall initialiser: releases
/// the render block, sets facing from the y angle sign, and sets unk_459 from the x speed sign.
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
/// Identical to [`da_en_sanbo_el_initialize_state_damage_fall`]: releases `+0x148`, writes `+0x348` and `+0x459`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - byte-for-byte the same body as [`da_en_sanbo_el_initialize_state_damage_fall`].
pub unsafe fn da_en_sanbo_el_initialize_state_critical_fall(actor: usize) {
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_CC_RELEASE, act.cc().addr);
    let side = if ((body.angle().y() as u16) as i16) < 0 {
        1
    } else {
        0
    };
    act.set_facing(side);
    let landing = if !(body.speed().x() >= ro_f32(F_0)) {
        1
    } else {
        0
    };
    en.set_unk_459(landing);
}

/// Per-frame CriticalFall update: steps the yaw and roll by per-side amounts chosen by mode and
/// unk_459, then integrates the position.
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
pub unsafe fn da_en_sanbo_el_execute_state_critical_fall(actor: usize) {
    let segment = DaEnSanboEl::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let landing = en.unk_459() as usize;
    let same_side = act.facing() as usize == landing;
    let table = Tbl80B317FC::at(rel(W119_DAT_80B317FC)).arr_0(landing) as i16;
    let (yaw_step, roll_step);
    if same_side {
        if (segment.slot() as i32) == 0 {
            yaw_step = -0x40i16;
            roll_step = table.wrapping_neg();
        } else {
            yaw_step = 0x700i16;
            roll_step = table.wrapping_neg();
        }
    } else if (segment.slot() as i32) == 0 {
        yaw_step = -0x40i16;
        roll_step = table;
    } else {
        yaw_step = -0x700i16;
        roll_step = table;
    }
    body.angle().set_x((((body.angle().x() as u16) as i16).wrapping_add(yaw_step) as u16) as i16);
    body.angle().set_y((((body.angle().y() as u16) as i16).wrapping_add(roll_step) as u16) as i16);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        ro_f32(F_1) as f64,
        actor as u32,
        body.pos().addr,
    );
}

/// Initialises the FreezeFall state: sets speed, target speed, gravity and acceleration from
/// per-side constants, raises a sparkle effect when mode is zero and the owner player index is
/// below four, and clears the two flag bits.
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
pub unsafe fn da_en_sanbo_el_initialize_state_freeze_fall(actor: usize) {
    let segment = DaEnSanboEl::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_CC_RELEASE, act.cc().addr);
    let side = act.facing() as usize * 4;
    let high = platform::read_u32(rel(W119_DAT_80B31808) + side);
    body.speed().set_x(f32::from_bits(platform::read_u32(rel(F_1_2) + side)));
    body.speed().set_y(ro_f32(F_2_5));
    body.speed().set_z(ro_f32(F_1_5));
    body.speed_target().set_x(f32::from_bits(high));
    body.speed_target().set_y(ro_f32(F_NEG_4));
    body.speed_target().set_z(ro_f32(F_0));

    let player_index = act.owner_player() as u8;
    if (segment.slot() as i32) == 0 && player_index < 4 {
        call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            read_f32(W119_DAT_8042CC88) as f64,
            read_f32(W119_DAT_8042CC8C) as f64,
            platform::read_u32(W119_DAT_8042A050),
            actor as u32,
            1,
            (player_index as i8 as i32) as u32,
        );
    }
    body.set_gravity(ro_f32(F_NEG_0_1875));
    body.set_accel(ro_f32(F_0_025));
    body.set_flags_120(body.flags_120() & 0xFFFF_FFCF);
}

/// Per-frame FreezeFall update: steps the yaw forward and the roll back by per-side amounts, then
/// integrates the position.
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
pub unsafe fn da_en_sanbo_el_execute_state_freeze_fall(actor: usize) {
    let en = DEn::at(actor);
    let body = DBaseActor::at(actor);
    let landing = en.unk_459() as usize;
    let roll = Tbl80B31820::at(rel(W119_DAT_80B31820)).arr_0(landing) as i16;
    body.angle().set_x((((body.angle().x() as u16) as i16).wrapping_add(0x700) as u16) as i16);
    body.angle().set_y((((body.angle().y() as u16) as i16).wrapping_sub(roll) as u16) as i16);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        ro_f32(F_1) as f64,
        actor as u32,
        body.pos().addr,
    );
}

/// Per-frame DamageJump update: seeks the height given by the connect parent's y plus the row
/// offset, fires the one-time effect event with event_index on arrival and snaps to the target, and
/// while still above it banks and sways the lean. When the horizontal chase reports arrival after
/// the snap, it switches to DamageJump_Fin.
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
pub unsafe fn da_en_sanbo_el_execute_state_damage_jump(this: usize) {
    let segment = DaEnSanboEl::at(this);
    let body = DBaseActor::at(this);
    let player = w141_current_player(this);
    let arrived = call3_f64_f64(
        S_LIB_CHASE,
        DBaseActor::at(player).pos().x() as f64,
        0.5,
        body.pos().addr,
    );
    let _ = call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    let _ = call1(D_EN_POS_MOVE, this as u32);

    // observed: `0x80B317CC` = 8.0 and `0x80B317F0` = 16.0; the `+0x608` word is
    // converted through the `2^52 + 2^31` bias.
    let offset = (segment.above_count() as u32) as i32 as f32;
    let y_target = 8.0 + DBaseActor::at(player).pos().y() + 16.0 * offset;

    if body.pos().y() < y_target {
        if segment.arrived() == 0 {
            let index = segment.event_index() as i32;
            if index >= 0 {
                let mut pos = GuestLocal::new([0.0f32; 3]);
                let _ = call2(
                    D_AUDIO_CVT_SND_OBJCT_POS,
                    pos.as_mut_ptr() as u32,
                    body.pos().addr,
                );
                let manager = platform::read_u32(W141_PTR_80429D5C);
                let _ = call5(
                    W141_FN_80198290,
                    manager,
                    0x1B5,
                    pos.as_mut_ptr() as u32,
                    index as i16 as u32,
                    0,
                );
            }
        }
        body.pos().set_y(y_target);
        segment.set_arrived(1);
    } else {
        // observed: bit 0 of `+0x608` selects the bank direction.
        let bank = segment.bank() as i16;
        let bank = if (segment.above_count() as u32) & 1 == 0 {
            bank.wrapping_sub(0xE00)
        } else {
            bank.wrapping_add(0xE00)
        };
        segment.set_bank((bank as u16) as i16);
        let sway = w141_sin16(bank as u16 as f32 * (1.0 / 256.0));
        let x = segment.lean() as f32 + 3072.0 * sway;
        body.angle().set_y((x as i32 as i16 as u16) as i16);
    }

    if arrived != 0 && segment.arrived() != 0 {
        crate::game::enemies::switch_state(this, rel(STATE_DAMAGE_JUMP_FIN) as usize);
    }
}

/// Per-frame Move update: follows the connect parent's x with the heading offset from pokey_el_step_phase_sine_80afd170,
/// keeps the actor at or above the target height, steers the lean toward a side-dependent table
/// value, and sways the bank.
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
pub unsafe fn da_en_sanbo_el_execute_state_move(this: usize) {
    let segment = DaEnSanboEl::at(this);
    let body = DBaseActor::at(this);
    let player = w141_current_player(this);
    let delta = call1_ret_f32(rel(W141_FN_80AFD170), this as u32);
    // observed: `lfs f0,0xAC(r29)`: the x follows the player's x.
    body.pos().set_x(delta + DBaseActor::at(player).pos().x());
    let _ = call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    let _ = call1(D_EN_POS_MOVE, this as u32);

    let offset = (segment.above_count() as u32) as i32 as f32;
    let y_target = 8.0 + DBaseActor::at(player).pos().y() + 16.0 * offset;
    if body.pos().y() < y_target {
        body.pos().set_y(y_target);
    }

    // observed: `player+0x52C` is doubled for the `i16` table; a non-zero
    // `+0x604` selects the second table and clips `(+0x604 - 1) & 3` to a row.
    let side = platform::read_u32(player + 0x52C) as usize;
    let target = if segment.slot() == 0 {
        Tbl80B31750::at(rel(W141_TABLE_80B31750)).arr_0(side) as i32
    } else {
        let row = (segment.slot() - 1) & 3;
        read_i16(rel(W141_TABLE_80B31758) + row as usize * 4 + side * 2) as i32
    };
    let _ = call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x5CC) as u32,
        target as u32,
        0x100,
    );

    let bank = segment.bank() as i16;
    let bank = if (segment.above_count() as u32) & 1 != 0 {
        bank.wrapping_add(0x800)
    } else {
        bank.wrapping_sub(0x800)
    };
    segment.set_bank((bank as u16) as i16);

    let sway = w141_sin16(bank as u16 as f32 * (1.0 / 256.0));
    let x = segment.lean() as f32 + 1536.0 * sway;
    body.angle().set_y((x as i32 as i16 as u16) as i16);
}

// --- 125b. `0x80AFDD50` sanbo lean/pitch step --------------------------------

/// Per-frame DamageJump_Fin update: sets the height from the connect parent's y and row, steers the
/// lean toward a table value, advances the bank as a spin, and sways the pitch.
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
pub unsafe fn da_en_sanbo_el_execute_state_damage_jump_fin(this: usize) {
    let segment = DaEnSanboEl::at(this);
    let body = DBaseActor::at(this);
    let child = call1(F_BASE_GET_CONNECT_PARENT, this as u32) as usize;
    let height = ro_f32(F_8)
        + DBaseActor::at(child).pos().y()
        + ro_f32(F_16)
            * ((segment.above_count() as u32) as i32 as f32);
    body.pos().set_y(height);

    let index = platform::read_u32(child + 0x52C) as usize;
    let mode = segment.slot();
    let target = if mode == 0 {
        Tbl80B31750::at(rel(W141_TABLE_80B31750)).arr_0(index) as i32
    } else {
        let row = ((mode.wrapping_sub(1) * 4) & 0xC) as usize;
        read_i16(rel(W141_TABLE_80B31758) + row + index * 2) as i32
    };
    let _ = call3(S_LIB_CHASE_ANGLE, (this + 0x5CC) as u32, target as u32, 0x100);

    let spin = (segment.bank() as i16).wrapping_add(0x800);
    segment.set_bank((spin as u16) as i16);
    let angle = (spin as u16) as f32 * ro_f32(F_0_003906);
    let pitch = (segment.lean() as f32)
        + ro_f32(F_1536) * w141_sin16(angle);
    body.angle().set_y((pitch as i32 as u16) as i16);
}


/// Copies the shared parameter words, then registers the eight element states (Move, Vacume,
/// DamageJump, DamageJump_Fin, DamageFall, CriticalFall, FreezeFall, Ice) onto the global state
/// list.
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
        Tbl80B77EE8::at(rel(0x80B7_7EE8)).set_arr_0(index, platform::read_u32(rel(source as usize)));
    }

    register_state(
        rel(0x80B7_7F78),
        rel(STATE_MOVE as usize),
        rel(STR_DA_EN_SANBO_EL_C_STATE_ID_MOVE as usize),
        rel(0x80B6_561C),
        rel(0x80B6_53B8),
        rel(0x80AF_EC20),
        None,
    );
    register_state(
        rel(0x80B7_7FB8),
        rel(STATE_VACUME as usize),
        rel(STR_DA_EN_SANBO_EL_C_STATE_ID_VACUME as usize),
        rel(0x80B6_561C),
        rel(0x80B6_53DC),
        rel(0x80AF_EC20),
        None,
    );
    register_state(
        rel(0x80B7_7FF8),
        rel(STATE_DAMAGE_JUMP as usize),
        rel(STR_DA_EN_SANBO_EL_C_STATE_ID_DAMAGE_JUMP as usize),
        rel(0x80B6_561C),
        rel(0x80B6_5400),
        rel(0x80AF_EC20),
        None,
    );
    register_state(
        rel(0x80B7_8038),
        rel(STATE_DAMAGE_JUMP_FIN_2 as usize),
        rel(STR_DA_EN_SANBO_EL_C_STATE_ID_DAMAGE_JUMP_FI as usize),
        rel(0x80B6_561C),
        rel(0x80B6_5424),
        rel(0x80AF_EC20),
        None,
    );
    register_state(
        rel(0x80B7_8078),
        rel(STATE_DAMAGE_FALL as usize),
        rel(STR_DA_EN_SANBO_EL_C_STATE_ID_DAMAGE_FALL as usize),
        rel(0x80B6_561C),
        rel(0x80B6_5448),
        rel(0x80AF_EC20),
        None,
    );
    register_state(
        rel(0x80B7_80B8),
        rel(STATE_CRITICAL_FALL as usize),
        rel(STR_DA_EN_SANBO_EL_C_STATE_ID_CRITICAL_FALL as usize),
        rel(0x80B6_561C),
        rel(0x80B6_546C),
        rel(0x80AF_EC20),
        None,
    );
    register_state(
        rel(0x80B7_80F8),
        rel(STATE_FREEZE_FALL as usize),
        rel(STR_DA_EN_SANBO_EL_C_STATE_ID_FREEZE_FALL as usize),
        rel(0x80B6_561C),
        rel(0x80B6_5490),
        rel(0x80AF_EC20),
        None,
    );
    register_state(
        rel(0x80B7_8138),
        rel(0x80B7_8144),
        rel(STR_DA_EN_SANBO_EL_C_STATE_ID_ICE as usize),
        rel(0x80B6_55E8),
        rel(0x80B6_54B4),
        rel(0x80AF_EC80),
        Some(call0_ret_u32(rel(0x80AF_ECE0))),
    );
}

/// Constructs one sanbo segment: allocates the object, installs the class vtable, sets up the heap,
/// the two model slots and the counters, and marks it alive.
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
pub unsafe fn da_en_sanbo_el_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x618) as usize;
    let segment = DaEnSanboEl::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(W119_VTABLE_80B65138) as u32);
        call1(D_HEAP_ALLOCATOR_CT, segment.heap_addr());
        platform::write_u32(segment.res_file_addr() as usize, 0);
        call5(
            CONSTRUCT_ARRAY,
            segment.models_addr(),
            MDL_CT as u32,
            MDL_DT as u32,
            0x40,
            2,
        );
        segment.set_model_index(0);
        segment.set_phase(0);
        segment.set_alive(1);
    }
    actor
}

/// Loads the sanbo model resource and creates the two head models in the heap, choosing the head
/// variant from mode.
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
pub unsafe fn pokey_el_create_head_models_80afcb50(actor: usize) {
    let segment = DaEnSanboEl::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        segment.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_SANBO) as u32,
        rel(STR_G3D_SANBO_BRRES) as u32,
    );
    platform::write_u32(segment.res_file_addr() as usize, model);

    // observed: `(-slot | slot) >> 29 & 4` is 0 for slot 0 and 4 otherwise,
    // i.e. the byte offset of the second pointer-table entry.
    let variant = if (segment.slot() as i32) == 0 {
        0usize
    } else {
        4usize
    };

    let mut head = GuestLocal::new([0u32; 1]);
    head[0] = call2(
        RES_FILE_GET_RES_MDL,
        segment.res_file_addr(),
        platform::read_u32(rel(W119_PTR_SANBO_HEAD) + variant),
    );
    call6(
        MDL_CREATE,
        segment.models_addr(),
        head.as_mut_ptr() as u32,
        segment.heap_addr(),
        0x128,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, segment.models_addr());

    let mut head_orange = GuestLocal::new([0u32; 1]);
    head_orange[0] = call2(
        RES_FILE_GET_RES_MDL,
        segment.res_file_addr(),
        platform::read_u32(rel(W119_PTR_SANBO_HEAD_ORANGE) + variant),
    );
    call6(
        MDL_CREATE,
        (actor + 0x584) as u32,
        head_orange.as_mut_ptr() as u32,
        segment.heap_addr(),
        0x128,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (actor + 0x584) as u32);
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, segment.heap_addr());
}

/// Per-frame execute: updates the connect-parent sub-object, places the segment against its parent,
/// counts the timer and refreshes the scale ramp (or zeroes it when the timer has run out), clears
/// the render block, and runs the scroll-out check when the alive flag is clear.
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
/// One virtual call on `actor + 0x394`, [`pokey_el_record_parent_offset_80afd210`], [`pokey_el_update_scale_ramp_80afcdd0`],
/// `0x8008C2C0` and possibly `0x80064F50(actor, 0)`.
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// medium - the branch and the stores are literal; the `+0x10` virtual slot
/// role is inferred.
pub unsafe fn da_en_sanbo_el_execute(actor: usize) -> u32 {
    let segment = DaEnSanboEl::at(actor);
    let multi = DActorMultiState::at(actor);
    let act = DActor::at(actor);
    let sub = multi.state_mgr_addr() as usize;
    call1(vmethod(sub, 0, 0x10), sub as u32);
    platform::in_frame(rel(0x80AF_D210u32), || pokey_el_record_parent_offset_80afd210(actor));
    let rest = ro_f32(F_0);
    if segment.timer() < 1 {
        segment.set_scale_ramp_x(rest);
        segment.set_scale_ramp_y(rest);
        segment.set_scale_ramp_z(rest);
    } else {
        segment.set_timer(segment.timer() - 1);
        pokey_el_update_scale_ramp_80afcdd0(actor);
    }
    call1(D_CC_CLEAR, act.cc().addr);
    if (segment.alive() as i32) == 0 {
        call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, actor as u32, 0);
    }
    1
}

/// Recomputes the three scale-ramp components from the timer: rises linearly to a fixed peak over
/// the first part of the total, falls back to zero at the end, and flips the active model slot once
/// at the peak.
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
pub unsafe fn pokey_el_update_scale_ramp_80afcdd0(actor: usize) {
    let segment = DaEnSanboEl::at(actor);
    let rest = ro_f32(F_0_3);
    // observed 0x80AFCDE8/0x80AFCE20: both conversions are the signed
    // `xoris 0x8000` idiom, and `ramp` is a single-precision product truncated
    // by `fctiwz` (`0x80AFCE10/14`).
    let total = segment.timer_total();
    let elapsed = total.wrapping_sub(segment.timer());
    let ramp = (ro_f32(F_0_6) * total as f32) as i32;

    let value = if elapsed < ramp {
        (rest / ramp as f32) * elapsed as f32
    } else {
        if (segment.slot_latch() as i32) == 0 {
            segment.set_slot_latch(1 as u32);
            let slot = segment.model_index().wrapping_add(1) & 1;
            segment.set_model_index(slot);
        }
        rest - (rest / (total - ramp) as f32) * (elapsed - ramp) as f32
    };
    segment.set_scale_ramp_x(value);
    segment.set_scale_ramp_y(value);
    segment.set_scale_ramp_z(value);
}

/// Rebuilds the model matrix of the active slot from the pose, sets the model scale to the base
/// scale plus the ramp, and calls the model's calc step.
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
pub unsafe fn pokey_el_update_model_matrix_80afced0(actor: usize) {
    let segment = DaEnSanboEl::at(actor);
    let body = DBaseActor::at(actor);
    if (segment.model_index() as i32) == 0 || (segment.slot() as i32) == 0 {
        platform::in_frame(rel(0x80AF_CFA0u32), || pokey_el_build_pose_matrix_80afcfa0(actor));
    } else {
        platform::in_frame(rel(0x80AF_D060u32), || pokey_el_build_pose_matrix_offset_80afd060(actor));
    }
    // 0x80AFCF0C, 0x80AFCF58, 0x80AFCF6C: the index is loaded again for each call.
    let holder = || {
        (actor as u32).wrapping_add(segment.model_index() << 6).wrapping_add(0x544)
    };
    call2(SCN_LEAF_SET_LOCAL_MTX, holder(), body.matrix_addr());

    let velocity = GuestLocal::new([
        body.scale().x() + segment.scale_ramp_x(),
        body.scale().y() + segment.scale_ramp_y(),
        body.scale().z() + segment.scale_ramp_z(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        holder(),
        velocity.as_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, holder(), 0);
}

/// Builds the pose matrix from the segment's position and angles: translation, then the y, x and z
/// rotations.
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
pub unsafe fn pokey_el_build_pose_matrix_80afcfa0(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    let mut middle = GuestLocal::new([angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle.as_mut_ptr() as u32,
    );
    let mut first = GuestLocal::new([angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first.as_mut_ptr() as u32,
    );
    let mut third = GuestLocal::new([angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third.as_mut_ptr() as u32,
    );
}

/// Builds the pose matrix like pokey_el_build_pose_matrix_80afcfa0, after adding three angle offsets that are seeded once
/// on first use.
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
pub unsafe fn pokey_el_build_pose_matrix_offset_80afd060(actor: usize) {
    let body = DBaseActor::at(actor);
    if platform::read_u8(rel(W119_DAT_80B78178)) == 0 {
        platform::write_u16(rel(W119_DAT_80B7817C), 0x1333);
        platform::write_u16(rel(W119_DAT_80B7817E), 0);
        platform::write_u16(rel(W119_DAT_80B78180), (-0xE38i16) as u16);
        platform::write_u8(rel(W119_DAT_80B78178), 1);
    }

    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = GuestLocal::new([
        (body.angle().x())
            .wrapping_add(platform::read_u16(rel(W119_DAT_80B7817C)) as i16)
            as u16,
        (body.angle().y())
            .wrapping_add(platform::read_u16(rel(W119_DAT_80B7817E)) as i16)
            as u16,
        (body.angle().z())
            .wrapping_add(platform::read_u16(rel(W119_DAT_80B78180)) as i16)
            as u16,
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    let mut third = GuestLocal::new([angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third.as_mut_ptr() as u32,
    );
    let mut first = GuestLocal::new([angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first.as_mut_ptr() as u32,
    );
    let mut middle = GuestLocal::new([angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle.as_mut_ptr() as u32,
    );
}

/// Records the segment's offset from its connect parent (x and y difference) and stores two fixed
/// constants, 8.0 and 6.0, beside it.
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
pub unsafe fn pokey_el_record_parent_offset_80afd210(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    // observed 0x80AFD224: `r3` still holds the actor when `0x80162590` runs,
    // and that body reads `+0x10(r3)`.
    let player = call1(F_BASE_GET_CONNECT_PARENT, actor as u32) as usize;
    if player != 0 {
        let player_x = DBaseActor::at(player).pos().x();
        act.cc().set_unk_20(body.pos().y() - DBaseActor::at(player).pos().y());
        act.cc().set_unk_1c(body.pos().x() - player_x);
        act.cc().set_unk_24(ro_f32(F_8));
        act.cc().set_unk_28(ro_f32(F_6));
    }
}

/// Enters the Ice state: stores the side flag, seeds the speed pair from the row table, sets the
/// flag bit chosen by mode, clears alive, and switches state.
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
pub unsafe fn pokey_el_enter_state_if_flag_clear_80afd280(actor: usize, side: u8) {
    let segment = DaEnSanboEl::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if (DEn::at(actor).unk_490() as i32) == 0 {
        // observed 0x80AFD2A8: `r3` is still the actor when `0x80162590` runs.
        call1(F_BASE_GET_CONNECT_PARENT, actor as u32);
        act.set_facing(side);
        let index = segment.above_count() as usize;
        body.speed().set_x(f32::from_bits(Tbl80B77F30::at(rel(W119_DAT_80B77F30)).arr_0(index)));
        body.speed().set_y(f32::from_bits(Tbl80B77F34::at(rel(W119_DAT_80B77F34)).arr_0(index)));
        body.speed().set_z(ro_f32(F_0));
        if (segment.slot() as i32) == 0 {
            body.set_flags_120(body.flags_120() | 0x10);
        } else {
            body.set_flags_120(body.flags_120() | 0x20);
        }
        segment.set_alive(0);
        switch_state(actor, rel(W119_STATE_80B78144));
    }
}

/// Enters the DamageJump state with a rate and an event index: seeds the speed from the rate and
/// the rest value, stores the event index, sets arrived when the rate is not positive, and switches
/// state.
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
pub unsafe fn pokey_el_enter_damage_jump_80afd500(rate: f64, actor: usize, code: u32) {
    let segment = DaEnSanboEl::at(actor);
    let body = DBaseActor::at(actor);
    let rest = ro_f32(F_0);
    body.speed().set_x(rest);
    body.speed().set_y(rate as f32);
    segment.set_event_index(code as i32);
    if !(rate as f32 > rest) {
        segment.set_arrived(1);
    } else {
        segment.set_arrived(0);
    }
    switch_state(actor, rel(STATE_DAMAGE_JUMP_2));
}

/// Enters the DamageFall state: seeds the first speed value from a per-index table, sets the second
/// to 1.5, clears alive, and switches state.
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
pub unsafe fn pokey_el_enter_damage_fall_80afd550(actor: usize, index: u32) {
    let segment = DaEnSanboEl::at(actor);
    let body = DBaseActor::at(actor);
    body.speed().set_x(f32::from_bits(Tbl8042C1B0::at(W119_DAT_8042C1B0).arr_0(index as usize)));
    body.speed().set_y(ro_f32(F_1_5));
    segment.set_alive(0);
    switch_state(actor, rel(STATE_DAMAGE_FALL_2));
}

/// Enters the CriticalFall state: seeds the speed from a per-index pair scaled by 0.333 and adds
/// 1.5, clears alive, and switches state.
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
pub unsafe fn pokey_el_enter_critical_fall_80afd590(actor: usize, index: u32) {
    let segment = DaEnSanboEl::at(actor);
    let body = DBaseActor::at(actor);
    let offset = index as usize * 8;
    body.speed().set_x(f32::from_bits(platform::read_u32(rel(W119_DAT_80B77EE8) + offset)));
    let scaled = ro_f32(F_0_333) * read_f32(rel(W119_DAT_80B77EEC) + offset);
    segment.set_alive(0);
    body.speed().set_y(ro_f32(F_1_5) + scaled);
    switch_state(actor, rel(STATE_CRITICAL_FALL_2));
}

/// Enters the Vacume state from a source record: records whether the source is to the left, sets
/// the horizontal and vertical counters (vertical at three quarters of the count), stores the
/// source handle, switches state, and calls the sub-object's start slot.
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
pub unsafe fn pokey_el_enter_vacume_state_80afd670(actor: usize, source: usize, count: u32) {
    let segment = DaEnSanboEl::at(actor);
    let multi = DActorMultiState::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if !(SourceRecord::at(source).x() >= body.pos().x()) {
        segment.set_source_left(1);
    } else {
        segment.set_source_left(0);
    }
    segment.set_hor_total(count as i32);
    segment.set_hor_left(count as i32);
    let quarter = (count as i32).wrapping_mul(3) / 4;
    segment.set_ver_total(quarter);
    segment.set_ver_left(quarter);
    act.set_unk_368(SourceRecord::at(source).handle());
    switch_state(actor, rel(STATE_VACUME_2));

    let sub = multi.state_mgr_addr() as usize;
    call1(vmethod(sub, 0, 0x1C), sub as u32);
}

/// Vacume update: moves the segment toward a target point sampled from the object found by the
/// stored handle, through its tongue-tip matrix helper, and blends the position by the remaining
/// horizontal and vertical counts.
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
pub unsafe fn pokey_el_step_vacume_blend_pos_80afd720(actor: usize) {
    let segment = DaEnSanboEl::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let handle = act.unk_368();
    let object = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) as usize;
    let mut matrix = GuestLocal::new([0u8; 0x30]);
    call2(
        DA_YOSHI_GET_TONGUE_TIP_MTX,
        object as u32,
        matrix.as_mut_ptr() as u32,
    );
    let mut target = GuestLocal::new([0f32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_mut_ptr() as u32,
        target.as_mut_ptr() as u32,
    );

    let mut remaining = segment.hor_left() - 1;
    if remaining < 1 {
        remaining = 0;
    }
    segment.set_hor_left(remaining);
    let mut remaining_y = segment.ver_left() - 1;
    if remaining_y < 1 {
        remaining_y = 0;
    }
    segment.set_ver_left(remaining_y);

    let horizontal = remaining as f32 / segment.hor_total() as f32;
    let horizontal_rest = ro_f32(F_1) - horizontal;
    let vertical = remaining_y as f32 / segment.ver_total() as f32;
    let vertical_rest = ro_f32(F_1) - vertical;

    body.pos().set_x(horizontal * body.pos().x() + horizontal_rest * target[0]);
    body.pos().set_y(vertical * body.pos().y() + vertical_rest * target[1]);
    body.pos().set_z(horizontal * body.pos().z() + horizontal_rest * target[2]);
}

/// Shrinks the uniform scale by a fixed step and writes the result to all three components.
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
pub unsafe fn pokey_el_shrink_uniform_scale_80afd860(actor: usize) {
    let body = DBaseActor::at(actor);
    let value = body.scale().x() - ro_f32(F_0_0235);
    body.scale().set_x(value);
    body.scale().set_y(value);
    body.scale().set_z(value);
}

/// Adds an offset from the pokey unit's helper to the x and z angles.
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
/// Adds words `0` and `2` of the [`pokey_fill_fixed_angles_80afa570`] triple to `+0x100`/`+0x104`.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// medium - the adds are literal; the export passes the player into
/// `0x80AFA570` although its body ignores every argument but the output.
pub unsafe fn pokey_el_add_angle_delta_xz_80afd880(actor: usize) {
    let body = DBaseActor::at(actor);
    // observed: `bl 0x80162590` first; its result goes to 0x80AFA570 in r4,
    // which that body overwrites (`li r4,0`) without reading, so the Rust
    // body keeps its one argument.
    let _ = call1(F_BASE_GET_CONNECT_PARENT, actor as u32);
    let mut delta = GuestLocal::new([0i16; 3]);
    pokey_fill_fixed_angles_80afa570(delta.as_mut_ptr() as usize);
    body.angle().set_x(((body.angle().x()).wrapping_add(delta[0])) as i16);
    body.angle().set_z(((body.angle().z()).wrapping_add(delta[2])) as i16);
}

/// Returns a fixed descriptor word, used as the extra value of the Ice state.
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
pub unsafe fn get_w119_const_80afece0() -> u32 {
    W119_CONST_80358004
}

/// Walks down a chain of child links, testing each link's slot, and returns the first node whose
/// test passes; the test is repeated on a deeper link when the first five do not pass.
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
/// The same node [`podoboo_find_chain_node_80a2f830`] would return.
///
/// # Side effects
/// Five vtable slot `+0xC` dispatches per level.
///
/// # Safety
/// Every `+0x30` link must be a live object with a valid vtable.
///
/// # Confidence
/// high - all 56 words are identical to [`podoboo_find_chain_node_80a2f830`] except the two branch
/// displacements, which the relative `bl` re-encodes identically; the row is a
/// separate function and recurses into itself.
pub unsafe fn pokey_el_find_chain_node_80afedd0(this: usize) -> usize {
    let mut node = this;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    node = ChainNode::at(node).child() as usize;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    node = ChainNode::at(node).child() as usize;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    node = ChainNode::at(node).child() as usize;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    node = ChainNode::at(node).child() as usize;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    platform::in_frame(rel(0x80AF_EDD0u32), || pokey_el_find_chain_node_80afedd0(ChainNode::at(node).child() as usize))
}

/// Returns 1 when the text after the last colon of this object's own name matches the text after
/// the last colon of the candidate name.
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
pub unsafe fn s_f_state_id_da_en_sanbo_el_is_same_name(this: usize, name: *const u8) -> u32 {
    let mut candidate = name as u32;
    let first = call2(STRRCHR, candidate, 0x3A);
    if first != 0 {
        candidate = first.wrapping_add(1);
    }

    // observed: the dispatch is slot `+0x20` of the vtable stored at offset 0,
    // not of the class vtable at `+0x60`.
    let own = call1(vmethod(this, 0, 0x20), this as u32);
    let last = call2(STRRCHR, own, 0x3A);
    u32::from(call2(STRCMP, last.wrapping_add(1), candidate) == 0)
}

/// State callback for seven states: when given a non-null state record, releases it, and frees it
/// when mode is positive.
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
pub unsafe fn s_f_state_id_da_en_sanbo_el_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        let _ = call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            let _ = call1(DL, state as u32);
        }
    }
    state
}

/// Callback for the Ice state, with the same behaviour as s_f_state_id_da_en_sanbo_el_destruct.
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
pub unsafe fn s_f_state_virtual_id_da_en_sanbo_el_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        // observed: the second `beq` on the same compare is dead code; only the
        // live path is modelled.
        let _ = call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            let _ = call1(DL, state as u32);
        }
    }
    state
}

/// Forwards a draw call on the state object's draw slot through a this-adjusted call.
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
pub unsafe fn s_f_state_id_da_en_sanbo_el_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a pre-draw call on the state object's pre-draw slot through a this-adjusted call.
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
pub unsafe fn s_f_state_id_da_en_sanbo_el_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 126b.9 `0x80AFD170` mode-driven heading step ----------------------------

/// Advances the heading phase by a mode-dependent step (a fixed step for mode zero, otherwise one
/// of four table values) and returns the amplitude times the sine of the phase, with amplitude 0.7
/// for row zero and 1.34 otherwise.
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
pub unsafe fn pokey_el_step_phase_sine_80afd170(this: usize) -> f32 {
    let segment = DaEnSanboEl::at(this);
    let mode = segment.slot();
    let step = if mode == 0 {
        0x600
    } else {
        read_i16(rel(W144_TABLE_80B31778) + ((mode.wrapping_sub(1) << 1) & 6) as usize) as i32
    };

    let amplitude = if (segment.above_count() as u32) == 0 {
        ro_f32(F_0_7)
    } else {
        ro_f32(F_1_34)
    };

    let phase = ((segment.phase() as i16) as i32).wrapping_add(step);
    segment.set_phase((phase as u16) as i16);
    amplitude * w141_sin16((phase as u16) as f32 * ro_f32(F_0_003906))
}
