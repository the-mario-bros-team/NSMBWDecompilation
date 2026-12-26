//! `daEnKuribo_c`: 15 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DEn, DaEnKuribo, FBase, KuriboReference};

/// Clip name walk, looked up on the model (da_en_kuribo_initialize_state_born_split1, da_en_kuribo_initialize_state_born_split2, da_en_kuribo_initialize_state_dokan_down, da_en_kuribo_initialize_state_auto_walk).
const WALK_CLIP_NAME: usize = 0x80B5_513C;
/// daEnKuribo_c Dokan_Down state record (states.txt).
const STATE_DOKAN_DOWN: usize = 0x80B7_5290;
/// daEnKuribo_c class vtable installed by da_en_kuribo_c_class_init.
const KURIBO_VTABLE: usize = 0x80B5_5148;
/// Module data at `0x8042_9CA0`.
const DATA_80429CA0: usize = 0x8042_9CA0;
/// Module data at `0x80B7_5300`.
const DATA_80B75300: usize = 0x80B7_5300;
/// Module data at `0x80B7_5308`.
const TABLE_80B75308: usize = 0x80B7_5308;
/// Module data at `0x80B2_FC00`.
const FLOAT_80B2FC00: usize = 0x80B2_FC00;
/// Module data at `0x80B2_FC04`.
const FLOAT_80B2FC04: usize = 0x80B2_FC04;
/// Module data at `0x80B2_FC08`.
const FLOAT_80B2FC08: usize = 0x80B2_FC08;
/// Module data at `0x80B2_FBF8`.
const FLOAT_80B2FBF8: usize = 0x80B2_FBF8;
/// Module data at `0x80B2_FC0C`.
const FLOAT_80B2FC0C: usize = 0x80B2_FC0C;
/// Module data at `0x80B2_FBDC`.
const FLOAT_80B2FBDC: usize = 0x80B2_FBDC;
/// Module data at `0x8042_C1A4`.
const DATA_8042C1A4: usize = 0x8042_C1A4;
/// Module data at `0x80B7_5318`.
const DATA_80B75318: usize = 0x80B7_5318;
/// Module data at `0x80B7_5320`.
const TABLE_80B75320: usize = 0x80B7_5320;
/// Module data at `0x80B2_FC10`.
const FLOAT_80B2FC10: usize = 0x80B2_FC10;
/// Module data at `0x80B2_FBD8`.
const FLOAT_80B2FBD8: usize = 0x80B2_FBD8;
/// Module data at `0x80B2_FC14`.
const FLOAT_80B2FC14: usize = 0x80B2_FC14;
/// Module data at `0x80B2_FC18`.
const FLOAT_80B2FC18: usize = 0x80B2_FC18;
/// Module data at `0x80B2_FC1C`.
const FLOAT_80B2FC1C: usize = 0x80B2_FC1C;
/// Module data at `0x8035_34EC`.
const WORD_803534EC: usize = 0x8035_34EC;
/// Module data at `0x8035_8104`.
const WORD_80358104: usize = 0x8035_8104;
/// Module data at `0x8042_B4D0`.
const WORD_8042B4D0: usize = 0x8042_B4D0;
/// Module data at `0x80B2_FC20`.
const FLOAT_80B2FC20: usize = 0x80B2_FC20;
/// Module data at `0x80B2_FC48`.
const TABLE_80B2FC48: usize = 0x80B2_FC48;
/// Module data at `0x80B2_FC58`.
const TABLE_80B2FC58: usize = 0x80B2_FC58;
/// Module data at `0x80B2_FC38`.
const TABLE_80B2FC38: usize = 0x80B2_FC38;
/// Module data at `0x80B2_FC28`.
const TABLE_80B2FC28: usize = 0x80B2_FC28;
/// Module data at `0x80B2_FBE4`.
const FLOAT_80B2FBE4: usize = 0x80B2_FBE4;
/// Module data at `0x8030_4938`.
const WORD_80304938: usize = 0x8030_4938;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: usize = 0x80B3_30E0;
/// Module data at `0x8032_95D8`.
const WORD_803295D8: usize = 0x8032_95D8;
/// Module data at `0x8032_9548`.
const WORD_80329548: usize = 0x8032_9548;
/// Module data at `0x8032_9958`.
const WORD_80329958: usize = 0x8032_9958;
/// Module data at `0x8032_989C`.
const WORD_8032989C: usize = 0x8032_989C;


/// Advances the actor's heading and runs the base frame steps.
///
/// # Original
/// - Ghidra: `FUN_80ab3ae0` at `0x80AB3AE0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3ae0_FUN_80ab3ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x878`-byte actor.
///
/// # Side effects
/// Adds `0x800` (45 degrees) to `+0x100`, runs `0x8006CDE0` and `0x800955F0`,
/// and calls [`goomba_step_touch_down_phase_80ab4510`] when the global mode word at `0x80429CA0` is `1`.
///
/// # Safety
/// `this` must be live and its physics object at `+0x1EC` initialised.
///
/// # Confidence
/// high - the angle add, both base calls and the global test are literal.
pub unsafe fn da_en_kuribo_execute_state_down(this: usize) {
    let heading = ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16).wrapping_add(0x800);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((heading as u16) as i16);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    if platform::read_u32(DATA_80429CA0) == 1 {
        platform::in_frame(crate::platform::rel(0x80AB_4510u32), || goomba_step_touch_down_phase_80ab4510(this));
    }
}

/// First variant binder: builds the two-entry speed table and binds `walk`.
///
/// # Original
/// - Ghidra: `FUN_80ab3b40` at `0x80AB3B40` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3b40_FUN_80ab3b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; spawn flags are at `+0x4`.
///
/// # Side effects
/// Lazily fills the four-word table at `0x80B75308` (`0.5`, `3.0`, `-0.5`,
/// `3.0`), looks up the clip `walk` on the model at `+0x540`, attaches it to
/// `+0x584`, blends `2.0` and `4.0`, then selects the speed pair from bits
/// `21..24` of the spawn flags and seeds the heading table.
///
/// # Safety
/// `this` and its model holder must be valid; the lookup and attach helpers
/// expect a live animation node.
///
/// # Confidence
/// medium - every call, offset and table value is literal; the `&DAT_80b75308
/// + (flags >> 21 & 0x78)` index means the export addresses a sixteen-entry
/// table while only the first two entries are ever written, which is recorded
/// rather than "fixed".
pub unsafe fn da_en_kuribo_initialize_state_born_split1(this: usize) {
    let fbase = FBase::at(this);
    let kuribo = DaEnKuribo::at(this);
    if platform::read_u8(crate::platform::rel(DATA_80B75300)) == 0 {
        write_f32(crate::platform::rel(TABLE_80B75308), read_f32(crate::platform::rel(FLOAT_80B2FC00)));
        crate::game::layouts::AgTblTable80b75308::at(crate::platform::rel(TABLE_80B75308)).set_word_4_f32(read_f32(crate::platform::rel(FLOAT_80B2FC04)));
        crate::game::layouts::AgTblTable80b75308::at(crate::platform::rel(TABLE_80B75308)).set_word_8_f32(read_f32(crate::platform::rel(FLOAT_80B2FC08)));
        crate::game::layouts::AgTblTable80b75308::at(crate::platform::rel(TABLE_80B75308)).set_word_c_f32(read_f32(crate::platform::rel(FLOAT_80B2FC04)));
        platform::write_u8(crate::platform::rel(DATA_80B75300), 1);
    }
    let mut record = crate::platform::GuestLocal::at_frame(8, [0u32; 1]);
    record[0] = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnKuribo::OFFSET_BRRES) as u32, crate::platform::rel(WALK_CLIP_NAME) as u32);
    call4(
        ANM_CHR_SET_ANM,
        kuribo.clip_holder_addr(),
        kuribo.anim_holder_addr(),
        record.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(FLOAT_80B2FBF8)) as f64,
        kuribo.anim_holder_addr(),
        kuribo.clip_holder_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B2FC0C)) as f64,
        kuribo.clip_holder_addr(),
    );
    let zero = read_f32(crate::platform::rel(FLOAT_80B2FBDC));
    let index = (fbase.params() >> 0x15 & 0x78) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    let speed_x = read_f32(crate::platform::rel(TABLE_80B75308) + index);
    let speed_y = platform::read_u32(crate::platform::rel(TABLE_80B75308) + index + 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed_x);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(speed_y));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed_x);
    crate::game::layouts::DActor::at(this as usize).set_facing(if speed_x >= zero { 0 } else { 1 });
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    let side = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::AgTblData8042c1a4::at(DATA_8042C1A4).item_0_u16(side as usize)) as i16);
}

/// Second variant binder: the eight-word speed table variant.
///
/// # Original
/// - Ghidra: `FUN_80ab3c90` at `0x80AB3C90` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3c90_FUN_80ab3c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Lazily fills the eight-word table at `0x80B75320`, binds `walk`, blends
/// `2.0` and `4.0`, selects the speed pair from the same spawn bits, sets
/// `+0x871`, seeds the heading, resets the `+0x148` animation record and sets
/// the `+0x360` state to `1`.
///
/// # Safety
/// `this` and its model holder must be valid.
///
/// # Confidence
/// medium - as [`da_en_kuribo_initialize_state_born_split1`]: the literal stores and calls are exact, the
/// table's nominal sixteen-entry indexing is recorded, not corrected.
pub unsafe fn da_en_kuribo_initialize_state_born_split2(this: usize) {
    let act = DActor::at(this);
    let fbase = FBase::at(this);
    let kuribo = DaEnKuribo::at(this);
    if platform::read_u8(crate::platform::rel(DATA_80B75318)) == 0 {
        write_f32(crate::platform::rel(TABLE_80B75320), read_f32(crate::platform::rel(FLOAT_80B2FC00)));
        crate::game::layouts::AgTblTable80b75320::at(crate::platform::rel(TABLE_80B75320)).set_word_4_f32(read_f32(crate::platform::rel(FLOAT_80B2FC10)));
        crate::game::layouts::AgTblTable80b75320::at(crate::platform::rel(TABLE_80B75320)).set_word_8_f32(read_f32(crate::platform::rel(FLOAT_80B2FC08)));
        crate::game::layouts::AgTblTable80b75320::at(crate::platform::rel(TABLE_80B75320)).set_word_c_f32(read_f32(crate::platform::rel(FLOAT_80B2FC10)));
        crate::game::layouts::AgTblTable80b75320::at(crate::platform::rel(TABLE_80B75320)).set_word_10_f32(read_f32(crate::platform::rel(FLOAT_80B2FBD8)));
        crate::game::layouts::AgTblTable80b75320::at(crate::platform::rel(TABLE_80B75320)).set_word_14_f32(read_f32(crate::platform::rel(FLOAT_80B2FC0C)));
        crate::game::layouts::AgTblTable80b75320::at(crate::platform::rel(TABLE_80B75320)).set_word_18_f32(read_f32(crate::platform::rel(FLOAT_80B2FC14)));
        crate::game::layouts::AgTblTable80b75320::at(crate::platform::rel(TABLE_80B75320)).set_word_1c_f32(read_f32(crate::platform::rel(FLOAT_80B2FC0C)));
        platform::write_u8(crate::platform::rel(DATA_80B75318), 1);
    }
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnKuribo::OFFSET_BRRES) as u32, crate::platform::rel(WALK_CLIP_NAME) as u32);
    call4(
        ANM_CHR_SET_ANM,
        kuribo.clip_holder_addr(),
        kuribo.anim_holder_addr(),
        record.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(FLOAT_80B2FBF8)) as f64,
        kuribo.anim_holder_addr(),
        kuribo.clip_holder_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B2FC0C)) as f64,
        kuribo.clip_holder_addr(),
    );
    let zero = read_f32(crate::platform::rel(FLOAT_80B2FBDC));
    let index = (fbase.params() >> 0x15 & 0x78) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    let speed_x = read_f32(crate::platform::rel(TABLE_80B75320) + index);
    let speed_y = platform::read_u32(crate::platform::rel(TABLE_80B75320) + index + 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed_x);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(speed_y));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed_x);
    crate::game::layouts::DActor::at(this as usize).set_facing((speed_x < zero) as u8);
    kuribo.set_unk_871(1);
    let side = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::AgTblData8042c1a4::at(DATA_8042C1A4).item_0_u16(side as usize)) as i16);
    call1(D_CC_RELEASE, act.cc().addr);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Runs the actor's four-state fall-and-bounce machine.
///
/// # Original
/// - Ghidra: `FUN_80ab3e00` at `0x80AB3E00` (504 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3e00_FUN_80ab3e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x878`-byte actor (`+0x360` state, `+0xEC` vertical speed).
///
/// # Side effects
/// Runs the holder slot `+0x1C`, the three base steps, the two `+0x1EC`
/// contact responders (each of which may mirror a speed component), then one
/// state step. State `1` damps the fall by `-0.75`; state `2` zeroes the
/// vertical speed and derives `+0x11C` from `|X speed| / 10.0`; state `3`
/// swaps the side byte once `+0x500` expires; state `4` turns the heading back
/// to the side table and dispatches `0x803534EC` on arrival.
///
/// # Safety
/// `this`, its holder at `+0x544` and its physics object at `+0x1EC` must be
/// live.
///
/// # Confidence
/// medium - every branch, constant and call is literal; the state numbering
/// and the `+0x11C` role are inferred from this body alone.
pub unsafe fn da_en_kuribo_execute_state_born_split2(this: usize) {
    let act = DActor::at(this);
    let kuribo = DaEnKuribo::at(this);
    let holder = kuribo.anim_holder_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    let slot = platform::read_u32(vtable + 0x1C) as usize;
    call1(slot, holder as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    if call2(D_BC_CHECK_HEAD, act.bc().addr, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    }
    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
    let zero = read_f32(crate::platform::rel(FLOAT_80B2FBDC));
    let state = crate::game::layouts::DActor::at(this as usize).action_state() as i32;
    if state == 1 {
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < zero {
            call1(D_CC_ENTRY, act.cc().addr);
            kuribo.set_unk_871(0);
            if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(FLOAT_80B2FC18)) * crate::game::layouts::DBaseActor::at(this as usize).speed().y());
            }
        }
    } else if state == 2 {
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            crate::game::layouts::DEn::at(this as usize).set_timer_0(10);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(zero);
            crate::game::layouts::DActor::at(this as usize).set_action_state(3);
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(crate::game::layouts::DBaseActor::at(this as usize).speed().x().abs() / read_f32(crate::platform::rel(FLOAT_80B2FC1C)));
        }
    } else if state == 3 {
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
        }
        if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
            crate::game::layouts::DActor::at(this as usize).set_action_state(4);
            let side = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
            crate::game::layouts::DActor::at(this as usize).set_facing(side);
        }
    } else if state == 4 {
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
        }
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let target = crate::game::layouts::AgTblData8042c1a4::at(DATA_8042C1A4).item_0_u16((side) as usize) as i16 as i32;
        let arrived = call3(
            S_LIB_CHASE_ANGLE,
            (this + DBaseActor::OFFSET_ANGLE + 2) as u32,
            target as u32,
            0x400,
        );
        if arrived != 0 {
            let dispatch = vmethod(this, VPTR, 0xD4);
            call2(dispatch, this as u32, WORD_803534EC as u32);
        }
    }
}

/// Switches to the `+0x36C = 4` state and dispatches `0x80358104` when the
/// actor carries a live push record at `+0x368`.
///
/// # Original
/// - Ghidra: `FUN_80ab4070` at `0x80AB4070` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab4070_FUN_80ab4070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0x36C`, resets the `+0x148` animation record, zeroes one of the
/// two `+0x504`/`+0x50A` counters and dispatches `0x80358104`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the guard, the store and the dispatch are literal; the counter
/// selected by bits `19..20` of the spawn flags is inferred to be the per-side
/// timer that [`da_en_kuribo_execute_state_born_split2`] reads at `+0x500`.
pub unsafe fn da_en_kuribo_execute_state_eat_out_ready(this: usize) {
    let act = DActor::at(this);
    let fbase = FBase::at(this);
    if (crate::game::layouts::DActor::at(this as usize).unk_368() as i32) == 0 {
        return;
    }
    crate::game::layouts::DActor::at(this as usize).set_unk_36c(4);
    call1(D_CC_ENTRY, act.cc().addr);
    let index = (fbase.params() >> 0x13 & 6) as usize;
    platform::write_u16(this + DEn::OFFSET_TIMER_2 + index, 0x10);
    let dispatch = vmethod(this, VPTR, 0xD4);
    call2(dispatch, this as u32, WORD_80358104 as u32);
}

/// Clears the five speed words and immediately rebinds the `walk` clip.
///
/// # Original
/// - Ghidra: `FUN_80ab40f0` at `0x80AB40F0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab40f0_FUN_80ab40f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF4` and `+0xFC` with `0.0`, copies the word at
/// `0x8042B4D0` into `+0xF8`, then performs the same lookup/attach/blend as
/// [`da_en_kuribo_initialize_state_born_split1`] with rate `2.0`.
///
/// # Safety
/// `this` and its model holder must be valid.
///
/// # Confidence
/// high - all six stores, the lookup, the attach and both blends are literal.
pub unsafe fn da_en_kuribo_initialize_state_dokan_down(this: usize) {
    let kuribo = DaEnKuribo::at(this);
    let zero = read_f32(crate::platform::rel(FLOAT_80B2FBDC));
    let extra = platform::read_u32(WORD_8042B4D0);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(extra));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(zero);
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnKuribo::OFFSET_BRRES) as u32, crate::platform::rel(WALK_CLIP_NAME) as u32);
    call4(
        ANM_CHR_SET_ANM,
        kuribo.clip_holder_addr(),
        kuribo.anim_holder_addr(),
        record.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(FLOAT_80B2FBF8)) as f64,
        kuribo.anim_holder_addr(),
        kuribo.clip_holder_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B2FBF8)) as f64,
        kuribo.clip_holder_addr(),
    );
}

/// Lifts the actor to `1500.0` and dispatches the touch-down state when the
/// contact query sets bit 0.
///
/// # Original
/// - Ghidra: `FUN_80ab41a0` at `0x80AB41A0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab41a0_FUN_80ab41a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Runs the holder slot `+0x1C`, `0x8006CDE0` and `0x800955F0`; when
/// `0x80096E60` returns an odd value it writes `+0xB4`, clears bit 16 of
/// `+0x4FC` and dispatches `0x803534EC`. Finally applies the `1.0` ground
/// step through `0x80097170`.
///
/// # Safety
/// `this` and its physics object must be live.
///
/// # Confidence
/// high - the bit test, the constant, the mask and the three calls are
/// literal; `0x80096E60` is used as a contact/status query here and in
/// [`kopone_try_break_on_bg_check_80ab1ec0`].
pub unsafe fn da_en_kuribo_execute_state_dokan_down(this: usize) {
    let body = DBaseActor::at(this);
    let en = DEn::at(this);
    let kuribo = DaEnKuribo::at(this);
    let holder = kuribo.anim_holder_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    let slot = platform::read_u32(vtable + 0x1C) as usize;
    call1(slot, holder as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    if call1(D_EN_EN_BG_CHECK, this as u32) & 1 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(crate::platform::rel(FLOAT_80B2FC20)));
        en.set_unk_4fc(en.unk_4fc() & 0xFFFE_FFFF);
        let dispatch = vmethod(this, VPTR, 0xD4);
        call2(dispatch, this as u32, WORD_803534EC as u32);
    }
    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        read_f32(crate::platform::rel(FLOAT_80B2FBD8)) as f64,
        this as u32,
        body.pos().addr,
    );
}

/// Binds `walk` and seeds the four variant limit/speed pairs.
///
/// # Original
/// - Ghidra: `FUN_80ab4250` at `0x80AB4250` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab4250_FUN_80ab4250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the variant index is the halfword at `+0x872`.
///
/// # Side effects
/// Binds `walk`, then for variants `0..3` stores the horizontal/vertical
/// speed from the `0x80B2FC28`/`0x80B2FC38` tables, the two travel limits from
/// `0x80B2FC48`/`0x80B2FC58` at `+0x868`/`+0x86C`, the side byte (`1` for
/// variant 2, `0` for 3, otherwise `0x80096240`) and the matching heading
/// halfword.
///
/// # Safety
/// `this` and its model holder must be valid; the variant index must be below
/// `4`.
///
/// # Confidence
/// high - the four table reads, the two limit stores and the side selection
/// are literal. The tables were read from the REL image: they are
/// `{0, 0, -0.5, 0.5}`, `{0.5, -0.5, 0, 0}`, `{0, 0, -16, 16}` and
/// `{16, -16, 0, 0}`.
pub unsafe fn da_en_kuribo_initialize_state_auto_walk(this: usize) {
    let body = DBaseActor::at(this);
    let kuribo = DaEnKuribo::at(this);
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnKuribo::OFFSET_BRRES) as u32, crate::platform::rel(WALK_CLIP_NAME) as u32);
    call4(
        ANM_CHR_SET_ANM,
        kuribo.clip_holder_addr(),
        kuribo.anim_holder_addr(),
        record.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(FLOAT_80B2FBF8)) as f64,
        kuribo.anim_holder_addr(),
        kuribo.clip_holder_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B2FBF8)) as f64,
        kuribo.clip_holder_addr(),
    );
    let zero = read_f32(crate::platform::rel(FLOAT_80B2FBDC));
    let variant = kuribo.variant() as usize;
    let offset = variant * 4;
    let bound_x = read_f32(crate::platform::rel(TABLE_80B2FC48) + offset);
    let bound_y = read_f32(crate::platform::rel(TABLE_80B2FC58) + offset);
    let speed_y = platform::read_u32(crate::platform::rel(TABLE_80B2FC38) + offset);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(TABLE_80B2FC28) + offset)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(speed_y));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    kuribo.set_travel_limit_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + bound_x);
    kuribo.set_travel_limit_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + bound_y);
    let side = if variant == 2 {
        1
    } else if variant == 3 {
        0
    } else {
        call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8
    };
    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(DATA_8042C1A4 + side as usize * 2)) as i16);
}

/// Snaps the actor to its variant's travel limit when it has reached it.
///
/// # Original
/// - Ghidra: `FUN_80ab4380` at `0x80AB4380` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab4380_FUN_80ab4380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the variant index is the halfword at `+0x872`.
///
/// # Side effects
/// Runs the holder slot `+0x1C` and `0x800955F0`, then for variants `0`/`1`
/// compares the height against `+0x86C` and for `2`/`3` the X coordinate
/// against `+0x868`. On a hit it sets bit 3 of `+0x178`, raises `+0xB4` by
/// `1500.0 + 16.0 * ((flags >> 24) & 0xF)` and dispatches `0x80B75290` for
/// variant 1 or `0x803534EC` otherwise (also clearing bit 16 of `+0x4FC`).
///
/// # Safety
/// `this` and its holder at `+0x544` must be live; the variant index must be
/// below `4`.
///
/// # Confidence
/// high - the four limit tests, the flag update, the height formula and both
/// dispatches are literal.
pub unsafe fn da_en_kuribo_execute_state_auto_walk(this: usize) {
    let en = DEn::at(this);
    let fbase = FBase::at(this);
    let kuribo = DaEnKuribo::at(this);
    let holder = kuribo.anim_holder_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    let slot = platform::read_u32(vtable + 0x1C) as usize;
    call1(slot, holder as u32);
    call1(D_EN_POS_MOVE, this as u32);
    let variant = kuribo.variant() as i16;
    let mut hit = false;
    if variant == 0 {
        if kuribo.travel_limit_y() <= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(kuribo.travel_limit_y());
            hit = true;
        }
    } else if variant == 1 {
        if crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= kuribo.travel_limit_y() {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(kuribo.travel_limit_y());
            hit = true;
        }
    } else if variant == 2 {
        if crate::game::layouts::DBaseActor::at(this as usize).pos().x() <= kuribo.travel_limit_x() {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(kuribo.travel_limit_x());
            hit = true;
        }
    } else if kuribo.travel_limit_x() <= crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(kuribo.travel_limit_x());
        hit = true;
    }
    if !hit {
        return;
    }
    let steps = (fbase.params() >> 0x18 & 0xF) as f32;
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_30(crate::game::layouts::DActor::at(this as usize).cc().unk_30() | 8);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(crate::platform::rel(FLOAT_80B2FC20)) + read_f32(crate::platform::rel(FLOAT_80B2FBE4)) * steps);
    let dispatch = {
        vmethod(this, VPTR, 0xD4)
    };
    if kuribo.variant() == 1 {
        call2(dispatch, this as u32, crate::platform::rel(STATE_DOKAN_DOWN) as u32);
    } else {
        en.set_unk_4fc(en.unk_4fc() & 0xFFFE_FFFF);
        call2(dispatch, this as u32, WORD_803534EC as u32);
    }
}


/// Registers the seven `daEnKuribo_c` (Goomba) states.
///
/// States, in link order: `Born_Split` (two entries Ã¢-- the export truncates the
/// two symbol names to 16 characters, so the differing suffixes are not
/// visible), `BlockAppea` (block appear), `Down`, `Auto_Walk`, `Dokan_Down`
/// (pipe down) and `EatOut_Rea`. All seven share one state vtable
/// (`0x80B55640`) and the callback [`goomba_state_dtor_80ab4fc0`].
///
/// # Original
/// - Ghidra: `FUN_80ab4a50` at `0x80AB4A50` (1,388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab4a50_FUN_80ab4a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates seven `fState` records and link nodes, then pushes them onto the
/// global state list.
///
/// # Safety
/// Writable BSS/data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - seven `daEnKuribo_c::StateID_*` strings (two truncated).
pub unsafe fn register_kuribo_states() {
    register_state(
        crate::platform::rel(0x80B7_5140),
        crate::platform::rel(0x80B7_5150),
        crate::platform::rel(0x80B5_554C),
        crate::platform::rel(0x80B5_5640),
        crate::platform::rel(0x80B5_5450),
        crate::platform::rel(0x80AB_4FC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5180),
        crate::platform::rel(0x80B7_5190),
        crate::platform::rel(0x80B5_5570),
        crate::platform::rel(0x80B5_5640),
        crate::platform::rel(0x80B5_5474),
        crate::platform::rel(0x80AB_4FC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_51C0),
        crate::platform::rel(0x80B7_51D0),
        crate::platform::rel(0x80B5_5594),
        crate::platform::rel(0x80B5_5640),
        crate::platform::rel(0x80B5_5498),
        crate::platform::rel(0x80AB_4FC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5200),
        crate::platform::rel(0x80B7_5210),
        crate::platform::rel(0x80B5_55B8),
        crate::platform::rel(0x80B5_5640),
        crate::platform::rel(0x80B5_54BC),
        crate::platform::rel(0x80AB_4FC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5240),
        crate::platform::rel(0x80B7_5250),
        crate::platform::rel(0x80B5_55D8),
        crate::platform::rel(0x80B5_5640),
        crate::platform::rel(0x80B5_54E0),
        crate::platform::rel(0x80AB_4FC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5280),
        crate::platform::rel(STATE_DOKAN_DOWN),
        crate::platform::rel(0x80B5_55F8),
        crate::platform::rel(0x80B5_5640),
        crate::platform::rel(0x80B5_5504),
        crate::platform::rel(0x80AB_4FC0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_52C0),
        crate::platform::rel(0x80B7_52D0),
        crate::platform::rel(0x80B5_561C),
        crate::platform::rel(0x80B5_5640),
        crate::platform::rel(0x80B5_5528),
        crate::platform::rel(0x80AB_4FC0),
        None,
    );
}

// ===========================================================================
// 4. Kuribo per-frame state handlers
//
// The exact StateID each handler implements is not recoverable from the
// export: the state records hold their handlers indirectly through the state
// vtable. These functions therefore keep `fn_<address>` names. Their shared
// shape (base actor update, animation query, state-vtable switch at +0xD4)
// places them in the daEnKuribo_c cluster that starts at 0x80AB4A50.
// ===========================================================================

/// Common state-machine callback installed by every `daEnKuribo_c` state.
///
/// Calls `0x8015F800(state, 0)`, then, only when the second argument is
/// positive, `0x802B9280(state)`. Returns the state pointer unchanged.
///
/// # Original
/// - Ghidra: `FUN_80ab4fc0` at `0x80AB4FC0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab4fc0_FUN_80ab4fc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` Ã¢-- registered `fState` object (may be null).
/// * `mode` Ã¢-- positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls two engine helpers; the second only for a positive `mode`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - the two-call sequence and the `> 0` guard are explicit.
pub unsafe fn goomba_state_dtor_80ab4fc0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// First `0x802DCBFC` deleting-destructor forwarder of the `lift_taru` block.
///
/// # Original
/// - Ghidra: `FUN_80ab50e0` at `0x80AB50E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab50e0_FUN_80ab50e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - enclosing object (`param_1`).
/// * `state` - state record passed twice to the stub (`param_2`).
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand of `0x802DCBFC` is modelled by `interface_call`.
///
/// # Confidence
/// medium - the visible call is exact, the hidden operand is not.
pub unsafe fn s_f_state_id_da_en_kuribo_execute_state(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as call_interface_slot_24_80a6c810.
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x18);
}

/// Second `0x802DCBFC` deleting-destructor forwarder of the `lift_taru` block.
///
/// # Original
/// - Ghidra: `FUN_80ab5110` at `0x80AB5110` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5110_FUN_80ab5110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - enclosing object.
/// * `state` - state record forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_kuribo_execute_state`].
///
/// # Confidence
/// medium - byte-for-byte identical to [`s_f_state_id_da_en_kuribo_execute_state`].
pub unsafe fn s_f_state_id_da_en_kuribo_finalize_state(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as call_interface_slot_24_80a6c810.
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x24);
}

/// Allocating constructor of the `0x878`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_80ab3280` at `0x80AB3280` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3280_FUN_80ab3280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x878` bytes, builds the `+0x524`/`+0x544`/`+0x584` holder
/// layers, two `0x802D7AA0` sub-objects at `+0x5F8` and `+0x720`, installs the
/// owner interfaces `0x803295D8`/`0x80329548`/`0x80329958`, invokes the
/// `+0x720` virtual slot `+0x98`, and finally overwrites the class vtable at
/// `+0x60` with `0x80B55148`.
///
/// # Safety
/// The heap and the base constructor `0x80094E80` must be usable.
///
/// # Confidence
/// high - the size, every holder offset, both vtable writes and the virtual
/// slot call are literal. The only inferred part is which layer is which,
/// inherited from the neighbouring constructors of this bucket.
pub unsafe fn da_en_kuribo_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x878) as usize;
    let base_kuribo = DaEnKuribo::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, WORD_80304938 as u32);
        call1(D_HEAP_ALLOCATOR_CT, base_kuribo.model_loader_addr());
        base_kuribo.set_brres(0);
        call1(MDL_CT, base_kuribo.anim_holder_addr());
        call1(FANM_CT, base_kuribo.clip_holder_addr());
        platform::write_u32(base_kuribo.clip_holder_addr() as usize, crate::platform::rel(VTABLE_80B330E0) as u32);
        base_kuribo.set_unk_5bc(0);
        base_kuribo.set_unk_5c0(WORD_803295D8 as u32);
        base_kuribo.set_unk_5c4(0);
        base_kuribo.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, base_kuribo.unk_5cc_addr());
        base_kuribo.set_unk_5c0(WORD_80329548 as u32);
        base_kuribo.set_unk_5e8(0);
        call1(EFFECT_CT, (base + DaEnKuribo::OFFSET_UNK_5F8) as u32);
        base_kuribo.set_unk_5f8(WORD_80329958 as u32);
        base_kuribo.set_unk_70c(0);
        base_kuribo.set_unk_710(0);
        base_kuribo.set_unk_714(0);
        base_kuribo.set_unk_715(0);
        base_kuribo.set_unk_718(0);
        base_kuribo.set_unk_71c(0);
        let holder = base + DaEnKuribo::OFFSET_UNK_720;
        call1(EFFECT_CT, holder as u32);
        base_kuribo.set_unk_834(0);
        base_kuribo.set_unk_838(0);
        base_kuribo.set_unk_83c(0);
        base_kuribo.set_unk_83d(0);
        base_kuribo.set_unk_840(0);
        base_kuribo.set_unk_844(0);
        base_kuribo.set_unk_720(WORD_8032989C as u32);
        let prepare = crate::game::layouts::AgTblWord8032989c::at(WORD_8032989C).word_98() as usize;
        call1(prepare, holder as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(KURIBO_VTABLE) as u32);
        base_kuribo.set_unk_871(0);
    }
    base
}

/// Four-state touch-down sequence driven by the `+0x870` byte.
///
/// # Original
/// - Ghidra: `FUN_80ab4510` at `0x80AB4510` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab4510_FUN_80ab4510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor (`+0x870` phase, `+0x1EC` physics object).
///
/// # Side effects
/// State `0` waits until the height is within `16.0` of the reference object
/// at `0x80429E00 + 0x3C`; state `1` polls the physics flags and splits into
/// state `2` (any flag set) or state `3`; state `2` and state `3` re-poll, and
/// state `3` clears `+0xEC`/`+0x100` and dispatches `0x803534EC` on contact.
/// Every state runs the `0x800976B0` collision update.
///
/// # Safety
/// `this` and its physics object must be live; the reference object at
/// `0x80429E00` must be initialised.
///
/// # Confidence
/// medium - every branch and call is literal; the export folds the
/// `countLeadingZeros(v) >> 5` test into `v == 0`, which is reproduced without
/// the count-leader intrinsic. The state roles are inferred from the
/// transitions.
pub unsafe fn goomba_step_touch_down_phase_80ab4510(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let kuribo = DaEnKuribo::at(this);
    let phase = kuribo.touch_phase();
    if phase == 0 {
        let reference = platform::read_u32(0x8042_9E00) as usize;
        let ref_view = KuriboReference::at(reference as usize);
        let floor = ref_view.reference_height();
        if body.pos().y() - read_f32(crate::platform::rel(FLOAT_80B2FBE4)) <= floor {
            kuribo.set_touch_phase(1);
        }
    } else if phase == 1 {
        let flags = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
        call2(D_EN_EN_WATER_CHECK, this as u32, body.pos().addr);
        // observed: `countLeadingZeros(v) >> 5`, i.e. the test `v == 0`, and
        // the `& 0x18000` pre-test that clears the flag word first.
        let zero = if flags & 0x18000 == 0 {
            (flags == 0) as u32
        } else {
            0
        };
        if zero == 0 {
            kuribo.set_touch_phase(2);
        } else {
            kuribo.set_touch_phase(3);
            kuribo.set_unk_85c(0);
        }
    } else if phase == 2 {
        let flags = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
        call2(D_EN_EN_WATER_CHECK, this as u32, body.pos().addr);
        if flags == 0 {
            kuribo.set_touch_phase(3);
            kuribo.set_unk_85c(0);
        }
    } else if phase == 3 {
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            body.speed().set_y(read_f32(crate::platform::rel(FLOAT_80B2FBDC)));
            body.angle().set_x(0);
            let dispatch = vmethod(this, VPTR, 0xD4);
            call2(dispatch, this as u32, WORD_803534EC as u32);
        }
        call2(D_EN_EN_WATER_CHECK, this as u32, body.pos().addr);
    }
}
