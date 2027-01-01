//! `daEnWalkPakkun_c`: 28 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgModelNode, AgOwnerChainNode, DaEnWalkPakkun, StalkingPiranhaPlantClass, StalkingPiranhaPlantHitter};

/// Module data at `0x80B7_9178`.
const NAME_80B79178: u32 = 0x80B7_9178;
/// Module data at `0x80B6_ADE8`.
const STR_80B6ADE8: u32 = 0x80B6_ADE8;
/// Module data at `0x80B3_24B4`.
const DATA_80B324B4: usize = 0x80B3_24B4;
/// Module data at `0x80B3_2498`.
const DATA_80B32498: usize = 0x80B3_2498;
/// Module data at `0x80B3_2520`.
const DATA_80B32520: usize = 0x80B3_2520;
/// Module data at `0x80B7_91B8`.
const NAME_80B791B8: u32 = 0x80B7_91B8;
/// Module data at `0x80B6_ADF8`.
const STR_80B6ADF8: u32 = 0x80B6_ADF8;
/// Module data at `0x80B3_2488`.
const DATA_80B32488: usize = 0x80B3_2488;
/// Module data at `0x8042_C1A0`.
const DATA_8042C1A0: usize = 0x8042_C1A0;
/// Module data at `0x80B3_2528`.
const DATA_80B32528: usize = 0x80B3_2528;
/// Module data at `0x8042_9D5C`.
const DATA_80429D5C: usize = 0x8042_9D5C;
/// Module data at `0x80B7_91F8`.
const NAME_80B791F8: u32 = 0x80B7_91F8;
/// Module data at `0x80B6_AE04`.
const STR_80B6AE04: u32 = 0x80B6_AE04;
/// Module data at `0x80B3_24F4`.
const DATA_80B324F4: usize = 0x80B3_24F4;
/// Module data at `0x80B7_9238`.
const NAME_80B79238: u32 = 0x80B7_9238;
/// Module data at `0x80B6_AE0C`.
const STR_80B6AE0C: u32 = 0x80B6_AE0C;
/// Module data at `0x80B3_24BC`.
const DATA_80B324BC: usize = 0x80B3_24BC;
/// Module data at `0x80B3_252C`.
const DATA_80B3252C: usize = 0x80B3_252C;
/// Module data at `0x80B7_9138`.
const NAME_80B79138: u32 = 0x80B7_9138;
/// Module data at `0x80B3_24B4`.
const DATA_80B324B4_24B4: usize = 0x80B3_24B4;
/// Module data at `0x8042_C1A0`.
const TABLE_8042C1A0: usize = 0x8042_C1A0;
/// Module data at `0x80B3_2488`.
const TABLE_80B32488: usize = 0x80B3_2488;
/// Module data at `0x80B7_9138`.
const TOKEN_80B79138: u32 = 0x80B7_9138;
/// Module data at `0x80B6_AE28`.
const VTABLE_80B6AE28: u32 = 0x80B6_AE28;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x80B6_B0A8`.
const VTABLE_80B6B0A8: u32 = 0x80B6_B0A8;
/// Module data at `0x80B3_249C`.
const DATA_80B3249C: usize = 0x80B3_249C;
/// Module data at `0x80B3_24A0`.
const DATA_80B324A0: usize = 0x80B3_24A0;
/// Module data at `0x80B3_248C`.
const DATA_80B3248C: usize = 0x80B3_248C;
/// Module data at `0x80B3_24A4`.
const DATA_80B324A4: usize = 0x80B3_24A4;
/// Module data at `0x80B3_2460`.
const DATA_80B32460: usize = 0x80B3_2460;
/// Module data at `0x80B3_2440`.
const DATA_80B32440: usize = 0x80B3_2440;
/// Module data at `0x80B3_2450`.
const DATA_80B32450: usize = 0x80B3_2450;
/// Module data at `0x8037_7C48`.
const DATA_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const DATA_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B6_ADDC`.
const STR_80B6ADDC: u32 = 0x80B6_ADDC;
/// Module data at `0x80B6_ADC4`.
const STR_80B6ADC4: u32 = 0x80B6_ADC4;
/// Module data at `0x80B3_24B0`.
const DATA_80B324B0: usize = 0x80B3_24B0;
/// Module data at `0x80B3_24C0`.
const DATA_80B324C0: usize = 0x80B3_24C0;
/// Module data at `0x80B6_ADF0`.
const STR_80B6ADF0: u32 = 0x80B6_ADF0;
/// Module data at `0x80B3_24C8`.
const DATA_80B324C8: usize = 0x80B3_24C8;
/// Module data at `0x80B3_24C4`.
const DATA_80B324C4: usize = 0x80B3_24C4;
/// Module data at `0x80B3_24CC`.
const DATA_80B324CC: usize = 0x80B3_24CC;
/// Module data at `0x80B3_24FC`.
const DATA_80B324FC: usize = 0x80B3_24FC;
/// Module data at `0x80B3_2500`.
const DATA_80B32500: usize = 0x80B3_2500;
/// Module data at `0x80B3_2488`.
const TABLE_80B32488_2488: usize = 0x80B3_2488;
/// Module data at `0x80B3_24F8`.
const DATA_80B324F8: usize = 0x80B3_24F8;


/// `Attack` state entry: binds the `attack` clip, clears the heading and arms
/// the 180-frame attack timer.
///
/// When the `+0x394` helper is already in `0x80B79178` the clip is rebound
/// first. Either way the facing speed becomes `0x80B32520[side]`, the two
/// other motion words are cleared, `+0x5E0` records whether that speed is
/// negative, and `+0x360` is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80b1b110` at `0x80B1B110` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b110_FUN_80b1b110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Binds one clip, requests no sound, writes five words and may write
/// `+0x5DC`.
///
/// # Safety
/// The model holder, the `+0x394` helper and the state word must be valid.
///
/// # Confidence
/// medium - every offset and constant is literal; the `0x800B2EE0(2)` result
/// is used as a random delay and its range is not established.
pub unsafe fn da_en_walk_pakkun_initialize_state_walk(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let holder = this + STATE_MGR;
    let state = call1(
        platform::read_u32(platform::read_u32(holder) as usize + 0x2C) as usize,
        holder as u32,
    ) as usize;
    if call2(
        platform::read_u32(platform::read_u32(state) as usize + 0x18) as usize,
        state as u32,
        crate::platform::rel(NAME_80B79178),
    ) != 0
    {
        let mut clip = crate::platform::GuestLocal::at_frame(
            8,
            [call2(
                RES_FILE_GET_RES_ANM_CHR,
                (this + DaEnWalkPakkun::OFFSET_UNK_540) as u32,
                crate::platform::rel(STR_80B6ADE8),
            )],
        );
        call4(
            ANM_CHR_SET_ANM,
            (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
            walk_pakkun.unk_544_addr(),
            clip.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            read_f32(crate::platform::rel(DATA_80B324B4)) as f64,
            walk_pakkun.unk_544_addr(),
            (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
        );
        call2_f64(
            BANM_SET_RATE,
            read_f32(crate::platform::rel(DATA_80B32498)) as f64,
            (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
        );
        let delay = call1(D_GAME_COM_RND_INT, 2) as i32;
        crate::game::layouts::DaEnWalkPakkun::at(this as usize)
            .set_unk_5dc(delay.wrapping_mul(0x80).wrapping_add(0x78) as u32);
    }

    let zero = platform::read_u32(crate::platform::rel(DATA_80B324B4));
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed()
        .set_y(f32::from_bits(zero));
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let speed = crate::game::layouts::AgTblData80b32520::at(crate::platform::rel(DATA_80B32520))
        .item_0_f32((side) as usize);
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed()
        .set_x(speed);
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed()
        .set_z(f32::from_bits(zero));
    crate::game::layouts::DaEnWalkPakkun::at(this as usize)
        .set_unk_5e0(if speed >= f32::from_bits(zero) { 0 } else { 1 });
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// `Walk` state step: runs the base updates, watches the walk gate and either
/// counts the attack timer down or re-enters `Walk` after the turn.
///
/// # Original
/// - Ghidra: `FUN_80b1b230` at `0x80B1B230` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b230_FUN_80b1b230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Advances the animation, may clear `+0xEC`, decrements `+0x5DC` and switches
/// state through the class vtable.
///
/// # Safety
/// The `+0x544` holder, the `+0x1EC` controller and the class vtable must be
/// valid.
///
/// # Confidence
/// high - the three base calls, the two gate branches and both state targets
/// are literal.
pub unsafe fn da_en_walk_pakkun_execute_state_walk(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let holder = walk_pakkun.unk_544_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5e0(
        if crate::game::layouts::DBaseActor::at(this).speed().x()
            >= read_f32(crate::platform::rel(DATA_80B324B4))
        {
            0
        } else {
            1
        });

    call2(D_BC_CHECK_WALL_ENM, walk_pakkun.unk_1ec_addr(), 0);
    call1(D_BC_CHECK_FOOT_ENM, walk_pakkun.unk_1ec_addr());
    if call1(D_BC_IS_FOOT, walk_pakkun.unk_1ec_addr()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B324B4))));
    }

    if platform::in_frame(crate::platform::rel(0x80B1_A760u32), || {
        walk_pakkun_check_range_wall_and_missing_foot_restore_pos_80b1a760(this)
    }) == 0
    {
        let state = crate::game::layouts::DActor::at(this as usize).action_state();
        if state == 1 {
            let next = (crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5dc() as i32)
                .wrapping_sub(1);
            crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5dc((next) as u32);
            if next < 1 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        } else if state == 2 {
            let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
            let start = crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5c4();
            let bound = crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x();
            let class = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            let class_obj = StalkingPiranhaPlantClass::at(class as usize);
            if (x >= start && bound < start) || (x <= start && bound > start) {
                call2(
                    class_obj.unk_d4() as usize,
                    this as u32,
                    crate::platform::rel(NAME_80B791B8),
                );
            }
        }
    } else {
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(NAME_80B79178),
        );
    }
}

/// `AttackSt` state entry: binds `attack_st`, applies its two rates and derives
/// the per-tick turn step from the side angle table.
///
/// The step is `|0x80B32488[side]| / (int)+0x5AC`, stored at `+0x5D0`. The
/// three motion words are cleared before it is stored.
///
/// # Original
/// - Ghidra: `FUN_80b1b4f0` at `0x80B1B4F0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b4f0_FUN_80b1b4f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose `+0x5AC` duration seeds the turn step.
///
/// # Side effects
/// Binds one clip, writes two rates, clears three motion words and stores
/// `+0x5D0`.
///
/// # Safety
/// The model holder and the side table must be valid; `+0x5AC` must be
/// non-zero or the original would trap on the division.
///
/// # Confidence
/// high - the clip name, both rates, the table read and the division are
/// literal.
pub unsafe fn da_en_walk_pakkun_initialize_state_attack_st(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let mut clip = crate::platform::GuestLocal::at_frame(
        8,
        [call2(
            RES_FILE_GET_RES_ANM_CHR,
            (this + DaEnWalkPakkun::OFFSET_UNK_540) as u32,
            crate::platform::rel(STR_80B6ADF8),
        )],
    );
    call4(
        ANM_CHR_SET_ANM,
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
        walk_pakkun.unk_544_addr(),
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DATA_80B324B4)) as f64,
        walk_pakkun.unk_544_addr(),
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B32498)) as f64,
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
    );

    let duration = crate::rel_fill::fctiwz(walk_pakkun.unk_5ac()) as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let angle = read_i16(crate::platform::rel(DATA_80B32488) + side * 2) as i32;
    let magnitude = call1(ABS, angle as u32) as i32;

    let zero = platform::read_u32(crate::platform::rel(DATA_80B324B4));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    // `divw` by zero gives -1 for a negative dividend, 0 otherwise (no trap).
    let step = magnitude.checked_div(duration).unwrap_or(if magnitude < 0 { -1 } else { 0 });
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5d0(step as u16);
}

/// `Attack` frame step: advance the clip, steer `+0x102` toward zero and fire
/// sound `0x1B2` when the turn starts, then enter `0x80B791F8` once both the
/// turn and the clip query complete.
///
/// # Original
/// - Ghidra: `FUN_80b1b5c0` at `0x80B1B5C0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b5c0_FUN_80b1b5c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Advances animation, may clear `+0xEC`, updates `+0x5D2`, requests a sound
/// and switches state.
///
/// # Safety
/// The holders, the class vtable and the sound manager must be valid.
///
/// # Confidence
/// high - the turn call, the mirror-angle arithmetic, the rate `0x80B32528`
/// and the sound id are literal.
pub unsafe fn da_en_walk_pakkun_execute_state_attack_st(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let holder = walk_pakkun.unk_544_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_BC_CHECK_FOOT_ENM, walk_pakkun.unk_1ec_addr());
    if call1(D_BC_IS_FOOT, walk_pakkun.unk_1ec_addr()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B324B4))));
    }

    let turning = call3(
        S_LIB_CHASE_ANGLE,
        walk_pakkun.unk_102_addr(),
        0,
        crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5d0() as i16 as i32 as u32,
    );
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let mirror = (crate::game::layouts::AgTblData8042c1a0::at(DATA_8042C1A0).item_0_u8((side) as usize) as i8 as i32) * 0x3555
        - (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i32;
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5d2(mirror as u16);

    let blended = call2_f64(
        FANM_CHECK_FRAME,
        read_f32(crate::platform::rel(DATA_80B32528)) as f64,
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
    );
    if blended != 0 {
        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            point.as_mut_ptr() as u32,
            walk_pakkun.unk_ac_addr(),
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(DATA_80429D5C),
            0x1B2,
            point.as_ptr() as u32,
            0,
        );
    }

    if turning != 0 && call1(FANM_IS_STOP, (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32) != 0 {
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(NAME_80B791F8),
        );
    }
}

/// `Attack` entry: binds the `attack` clip at rate `0x80B324F4`, clears the
/// heading and the 180-frame timer.
///
/// # Original
/// - Ghidra: `FUN_80b1b6f0` at `0x80B1B6F0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b6f0_FUN_80b1b6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Binds one clip, writes two rates, the timer `+0x5DC = 0xB4` and the zero
/// heading at `+0x102`.
///
/// # Safety
/// The model holder must be valid.
///
/// # Confidence
/// high - the clip name, both rates and the two constant stores are literal.
pub unsafe fn da_en_walk_pakkun_initialize_state_attack(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let mut clip = crate::platform::GuestLocal::new( [call2(
        RES_FILE_GET_RES_ANM_CHR,
        (this + DaEnWalkPakkun::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_80B6AE04),
    )]);
    call4(
        ANM_CHR_SET_ANM,
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
        walk_pakkun.unk_544_addr(),
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DATA_80B324F4)) as f64,
        walk_pakkun.unk_544_addr(),
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B32498)) as f64,
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
    );
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5dc(0xB4);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
}

/// `Attack` wait step: count `+0x5DC` down and enter `0x80B79238` when it
/// goes negative.
///
/// # Original
/// - Ghidra: `FUN_80b1b790` at `0x80B1B790` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b790_FUN_80b1b790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Advances animation, may clear `+0xEC`, decrements `+0x5DC` and switches
/// state.
///
/// # Safety
/// The holders and the class vtable must be valid.
///
/// # Confidence
/// high - every call and both stores are literal.
pub unsafe fn da_en_walk_pakkun_execute_state_attack(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let holder = walk_pakkun.unk_544_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_BC_CHECK_FOOT_ENM, walk_pakkun.unk_1ec_addr());
    if call1(D_BC_IS_FOOT, walk_pakkun.unk_1ec_addr()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B324B4))));
    }

    let next = (crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5dc() as i32) - 1;
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5dc((next) as u32);
    if next < 0 {
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(NAME_80B79238),
        );
    }
}

/// `AttackEd` entry: binds `attack_ed`, applies its rates and derives the turn
/// step from the side angle table.
///
/// The rates are `0x80B324BC` and `0x80B32498`; unlike
/// [`da_en_walk_pakkun_initialize_state_attack_st`] the three motion words are not cleared here.
///
/// # Original
/// - Ghidra: `FUN_80b1b830` at `0x80B1B830` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b830_FUN_80b1b830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose `+0x5AC` duration seeds the turn step.
///
/// # Side effects
/// Binds one clip, writes two rates and stores `+0x5D0`.
///
/// # Safety
/// The model holder must be valid; `+0x5AC` must be non-zero or the original
/// would trap on the division.
///
/// # Confidence
/// high - the clip name, both rates, the table read and the division are
/// literal.
pub unsafe fn da_en_walk_pakkun_initialize_state_attack_ed(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let mut clip = crate::platform::GuestLocal::at_frame(
        8,
        [call2(
            RES_FILE_GET_RES_ANM_CHR,
            (this + DaEnWalkPakkun::OFFSET_UNK_540) as u32,
            crate::platform::rel(STR_80B6AE0C),
        )],
    );
    call4(
        ANM_CHR_SET_ANM,
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
        walk_pakkun.unk_544_addr(),
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DATA_80B324BC)) as f64,
        walk_pakkun.unk_544_addr(),
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B32498)) as f64,
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
    );

    let duration = crate::rel_fill::fctiwz(walk_pakkun.unk_5ac()) as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let angle = read_i16(crate::platform::rel(DATA_80B32488) + side * 2) as i32;
    let magnitude = call1(ABS, angle as u32) as i32;
    // `divw` by zero gives -1 for a negative dividend, 0 otherwise (no trap).
    let step = magnitude.checked_div(duration).unwrap_or(if magnitude < 0 { -1 } else { 0 });
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5d0(step as u16);
}

/// `AttackEd` frame step: steer `+0x102` back to the side angle, fire sound
/// `0x1B3` while turning and enter `0x80B79138` once both the turn and the
/// clip query complete.
///
/// # Original
/// - Ghidra: `FUN_80b1b8f0` at `0x80B1B8F0` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b8f0_FUN_80b1b8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Advances animation, updates `+0x5D2`, may write `+0x102`, requests a sound
/// and switches state.
///
/// # Safety
/// The holders, the class vtable and the sound manager must be valid.
///
/// # Confidence
/// high - the target angle, the mirror arithmetic, the rate `0x80B3252C` and
/// the sound id are literal.
pub unsafe fn da_en_walk_pakkun_execute_state_attack_ed(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let holder = walk_pakkun.unk_544_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_BC_CHECK_FOOT_ENM, walk_pakkun.unk_1ec_addr());
    if call1(D_BC_IS_FOOT, walk_pakkun.unk_1ec_addr()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B324B4))));
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let target_angle = read_i16(crate::platform::rel(DATA_80B32488) + side * 2);
    let turning = call3(
        S_LIB_CHASE_ANGLE,
        walk_pakkun.unk_102_addr(),
        target_angle as i32 as u32,
        crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5d0() as i16 as i32 as u32,
    );
    let mirror = (crate::game::layouts::AgTblData8042c1a0::at(DATA_8042C1A0).item_0_u8((side) as usize) as i8 as i32) * 0x3555
        - (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i32;
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5d2(mirror as u16);

    let blended = call2_f64(
        FANM_CHECK_FRAME,
        read_f32(crate::platform::rel(DATA_80B3252C)) as f64,
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
    );
    if blended != 0 {
        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            point.as_mut_ptr() as u32,
            walk_pakkun.unk_ac_addr(),
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(DATA_80429D5C),
            0x1B3,
            point.as_ptr() as u32,
            0,
        );
    }

    if turning != 0 && call1(FANM_IS_STOP, (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((target_angle as u16) as i16);
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(NAME_80B79138),
        );
    }
}

/// Per-frame step with a fixed-point pivot target and a clamped short step.
///
/// # Original
/// - Ghidra: `FUN_80b1b3f0` at `0x80B1B3F0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b3f0_FUN_80b1b3f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` the side byte, `+0x5D2` the pivot angle,
///   `+0x1EC` the shared body object, `+0x544` the animation holder.
///
/// # Side effects
/// Updates the holder and both base objects, clears `+0xEC` when the body
/// reports motion, steps `+0x5D2` by `0x600` toward the side-dependent target
/// and dispatches `+0xD4` with `0x80B79138` when both gates pass.
///
/// # Safety
/// The `+0x544` holder and `+0x1EC` body object must be live.
///
/// # Confidence
/// medium - the arithmetic is exact, but the `main.dol` byte table at
/// `0x8042C1A0` is indexed by the side byte and consumed arithmetically
/// (sign-extended, times `13653`), so a byte-exact port still needs that table.
pub unsafe fn da_en_walk_pakkun_execute_state_turn(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    w131_vt(walk_pakkun.unk_544_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    call2(D_BC_CHECK_WALL_ENM, walk_pakkun.unk_1ec_addr(), 0);
    call1(D_BC_CHECK_FOOT_ENM, walk_pakkun.unk_1ec_addr());
    if call1(D_BC_IS_FOOT, walk_pakkun.unk_1ec_addr()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DATA_80B324B4_24B4)));
    }

    let gate = call1(crate::platform::rel(W133_FN_80B1B0E0), this as u32);

    // observed: `lbzx` + `extsb` + `mulli 13653`, minus the `lhax` halfword.
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let count = (crate::game::layouts::AgTblTable8042c1a0::at(TABLE_8042C1A0).item_0_u8((side) as usize) as i8) as i32;
    let offset = (crate::game::layouts::AgTblTable80b32488::at(crate::platform::rel(TABLE_80B32488)).item_0_u16((side) as usize) as i16) as i32;
    let target = ((count * 13653 - offset) as i16 as i32) as u32;

    let stepped = call3(S_LIB_CHASE_ANGLE, (this + DaEnWalkPakkun::OFFSET_UNK_5D2) as u32, target, 0x600);
    if gate != 0 && stepped != 0 {
        w130_state_call(this, crate::platform::rel(TOKEN_80B79138));
    }
}


/// Releases an object of the second `0x80B1C000` actor family.
///
/// # Original
/// - Ghidra: `FUN_80b1c340` at `0x80B1C340` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c340_FUN_80b1c340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: registration object; may be null.
/// - `mode`: positive values run the extra release call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, for a positive `mode`, `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object.
///
/// # Confidence
/// high - the two literal calls and the return are the whole body.
pub unsafe fn s_f_state_virtual_id_da_en_walk_pakkun_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second copy of [`s_f_state_virtual_id_da_en_walk_pakkun_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80b1c3a0` at `0x80B1C3A0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c3a0_FUN_80b1c3a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: registration object; may be null.
/// - `mode`: positive values run the extra release call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Identical to [`s_f_state_virtual_id_da_en_walk_pakkun_destruct`].
///
/// # Safety
/// `state` must be null or a live object.
///
/// # Confidence
/// high - the instruction sequence matches the sibling exactly.
pub unsafe fn s_f_state_virtual_id_da_en_walk_pakkun_destruct_80b1c3a0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Constant producer: returns the fixed data pointer `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80b1c400` at `0x80B1C400` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c400_FUN_80b1c400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4` on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the constant return is literal.
pub unsafe fn return_data_80357bf4_80b1c400() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready", returning the parent of the first ready child.
///
/// The export unrolls five checks and then recurses; that is the compiler's
/// form of the loop below.
///
/// # Original
/// - Ghidra: `FUN_80b1c4f0` at `0x80B1C4F0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c4f0_FUN_80b1c4f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// One virtual call per link; nothing is written.
///
/// # Safety
/// Every `+0x30` link must address an object with a readable vtable.
///
/// # Confidence
/// medium - the loop and dereferences are explicit; the `+0xC` role is
/// inferred from the `== 0` test.
pub unsafe fn s_f_state_virtual_id_da_en_walk_pakkun_super_id(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
}

/// Tests whether this object's name equals `other` after both are reduced to
/// the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80b1c5d0` at `0x80B1C5D0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c5d0_FUN_80b1c5d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export adds one
/// to the `strrchr` result without checking it.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are this module's established
/// `strrchr`/`strcmp`; the `+0x20` name accessor is inferred.
pub unsafe fn s_f_state_id_da_en_walk_pakkun_is_same_name(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(STRRCHR, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(STRRCHR, own_name, 0x3A);
    call2(STRCMP, own_colon + 1, tail) == 0
}

/// Deleting-destructor forwarder of the `0x528` family; one of the block's
/// 48-byte thunks.
///
/// # Original
/// - Ghidra: `FUN_80b1c690` at `0x80B1C690` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c690_FUN_80b1c690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - the visible call is exact, but the callee's role is not established.
pub unsafe fn s_f_state_id_da_en_walk_pakkun_execute_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of [`s_f_state_id_da_en_walk_pakkun_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80b1c6c0` at `0x80B1C6C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c6c0_FUN_80b1c6c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - byte-identical to the sibling, same unresolved callee role.
pub unsafe fn s_f_state_id_da_en_walk_pakkun_finalize_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Allocates and constructs the `0x5F8`-byte `pakkun_walk` actor.
///
/// The constructor runs the base enemy setup, installs class vtable
/// `0x80B6AE28` at `+0x60`, initialises the `+0x524` model block, clears
/// `+0x540`, builds the `+0x544` owner, rewrites the `+0x584` holder vtable to
/// `0x80B330E0`, installs the `+0x5E8` helper with vtable `0x80B6B0A8` and the
/// back-pointer `+0x5EC = this`.
///
/// # Original
/// - Ghidra: `FUN_80b1a340` at `0x80B1A340` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a340_FUN_80b1a340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x5F8` bytes, initialises three sub-objects and writes five
/// vtable/back-pointer words.
///
/// # Safety
/// The allocator, base constructor and all three sub-object initialisers must
/// be callable.
///
/// # Confidence
/// high - the size, the three offsets and every vtable word are literal.
pub unsafe fn da_en_walk_pakkun_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x5F8) as usize;
    let walk_pakkun = DaEnWalkPakkun::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B6AE28));
        call1(D_HEAP_ALLOCATOR_CT, walk_pakkun.unk_524_addr());
        walk_pakkun.set_unk_540(0);
        call1(MDL_CT, walk_pakkun.unk_544_addr());
        call1(FANM_CT, (actor + DaEnWalkPakkun::OFFSET_UNK_584) as u32);
        walk_pakkun.set_unk_584(crate::platform::rel(VTABLE_80B330E0));
        walk_pakkun.set_unk_5e8(crate::platform::rel(VTABLE_80B6B0A8));
        walk_pakkun.set_unk_5ec(actor as u32);
    }
    actor
}

/// Spawn initialiser of the `pakkun_walk` actor.
///
/// It binds the model first (through [`walk_pakkun_load_model_and_walk_clip_80b1a580`], whose export omits the
/// receiver), then derives the variant from the low nibble of the spawn word
/// at `+0x04`, seeds the `+0x5BC` walk speed and the three `+0xDC` scale
/// words, snaps the side from bit 8 (inverted) and copies the start position,
/// the two side angles and the `0x80B324A4` constant into the actor. Two
/// controller installers (`+0x148`, `+0x1EC`) and the `+0x544`/`+0x5E8`
/// pairing close the body, followed by the `Walk` state entry.
///
/// # Original
/// - Ghidra: `FUN_80b1a420` at `0x80B1A420` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a420_FUN_80b1a420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - freshly constructed actor.
///
/// # Returns
/// Constant `1`.
///
/// # Side effects
/// Writes most motion, side and angle fields, then switches state.
///
/// # Safety
/// The actor, the model archive and both controller installers must be valid.
///
/// # Confidence
/// medium - every store and call is literal; the bit roles in the spawn word
/// are inferred from their use, and the export prints the first call without
/// its receiver.
pub unsafe fn walk_pakkun_init_from_spawn_word_80b1a420(this: usize) -> u32 {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    // inferred: the export prints `FUN_80b1a580()` with no argument, but r3
    // still holds `this`; the rest of the module is translated that way.
    platform::in_frame(crate::platform::rel(0x80B1_A580u32), || walk_pakkun_load_model_and_walk_clip_80b1a580(this));

    let zero = platform::read_u32(crate::platform::rel(DATA_80B32498));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(zero));

    let variant = walk_pakkun.unk_4() & 0xF;
    let base = read_f32(crate::platform::rel(DATA_80B3249C));
    if variant == 0 {
        crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5bc(base);
    } else {
        // observed: `addi r3,r3,1` then the `0x4330` idiom against the double
        // 2^52 at 0x80B324A8 (`lfd`) / `fsubs`: the unsigned `variant + 1` as f32.
        let factor = (variant + 1) as f32;
        crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5bc(base * factor);
    }

    let flags = walk_pakkun.unk_4();
    if (flags >> 0xC) & 1 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() + read_f32(crate::platform::rel(DATA_80B324A0)));
    }

    let side = (((flags >> 8) & 1) ^ 1) as usize;
    let index = side * 2;
    crate::game::layouts::DActor::at(this as usize).set_facing(side as u8);
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5c4(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits()));
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5c8(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5cc(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(DATA_80B32488) + index)) as i16);
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5d2(platform::read_u16(crate::platform::rel(DATA_80B3248C) + index));
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5c0(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B324A4))));
    walk_pakkun.set_unk_4fc(walk_pakkun.unk_4fc() | 0x1_0000);

    call3(
        D_CC_SET,
        walk_pakkun.unk_148_addr(),
        this as u32,
        crate::platform::rel(DATA_80B32460) as u32,
    );
    call1(D_CC_ENTRY, walk_pakkun.unk_148_addr());
    call5(
        D_BC_SET,
        walk_pakkun.unk_1ec_addr(),
        this as u32,
        crate::platform::rel(DATA_80B32440) as u32,
        0,
        crate::platform::rel(DATA_80B32450) as u32,
    );
    call2(MDL_SET_CALLBACK, walk_pakkun.unk_544_addr(), (this + DaEnWalkPakkun::OFFSET_UNK_5E8) as u32);
    call2(
        vmethod(this, VPTR, 0xD4),
        this as u32,
        crate::platform::rel(NAME_80B791B8),
    );
    1
}

/// Loads `g3d/pakkun_walk.brres`, attaches the `pakkun_walk` model, binds the
/// `walk` clip into the `+0x584` holder and installs the `walk` animation on
/// the `+0x544` owner.
///
/// # Original
/// - Ghidra: `FUN_80b1a580` at `0x80B1A580` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a580_FUN_80b1a580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose model block is `+0x524`.
///
/// # Side effects
/// Allocates the model resource, writes `+0x540`, and configures three
/// animation holders.
///
/// # Safety
/// The model archive manager at `0x8042A038` must be open and the actor live.
///
/// # Confidence
/// high - the three strings, the holder offsets and every call argument are
/// explicit in the export.
pub unsafe fn walk_pakkun_load_model_and_walk_clip_80b1a580(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        walk_pakkun.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DATA_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DATA_8042A038) + 4,
        crate::platform::rel(STR_80B6ADDC),
        crate::platform::rel(STR_80B6ADC4),
    );
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_540(resource);

    let model = call2(RES_FILE_GET_RES_MDL, (this + DaEnWalkPakkun::OFFSET_UNK_540) as u32, crate::platform::rel(STR_80B6ADDC));
    let mut model_id = crate::platform::GuestLocal::new( [model]);
    call6(
        MDL_CREATE,
        walk_pakkun.unk_544_addr(),
        model_id.as_mut_ptr() as u32,
        walk_pakkun.unk_524_addr(),
        0x120,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, walk_pakkun.unk_544_addr());

    let walk_clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnWalkPakkun::OFFSET_UNK_540) as u32, crate::platform::rel(STR_80B6ADE8));
    let mut clip = crate::platform::GuestLocal::new( [walk_clip]);
    let mut animation = crate::platform::GuestLocal::new( [model]);
    call5(
        ANM_CHR_CREATE,
        (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32,
        animation.as_mut_ptr() as u32,
        clip.as_mut_ptr() as u32,
        walk_pakkun.unk_524_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, walk_pakkun.unk_524_addr());
}

/// Walk-side gate: reports `1` when the actor has stepped past its start
/// position in the facing direction, or when the ground/mask test retires it.
///
/// Facing `0` passes when `start_x + speed <= x`; facing `1` passes when
/// `x <= start_x - speed`. Otherwise bit `0x15 << side` of `+0x274` is tested:
/// when clear and the `+0x1EC` ground query returns zero, the saved position
/// `+0xB8..+0xC0` is restored and the result is `1`.
///
/// # Original
/// - Ghidra: `FUN_80b1a760` at `0x80B1A760` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a760_FUN_80b1a760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Returns
/// `1` when the walk limit or the fall-back condition is reached.
///
/// # Side effects
/// Restores the three position words in the fall-back branch.
///
/// # Safety
/// The actor must be live and its `+0x1EC` controller readable.
///
/// # Confidence
/// high - both side comparisons, the mask shift and the restore store are
/// literal.
pub unsafe fn walk_pakkun_check_range_wall_and_missing_foot_restore_pos_80b1a760(this: usize) -> u32 {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        if crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5c4() + crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5bc() <= x {
            return 1;
        }
    } else if x <= crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5c4() - crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5bc() {
        return 1;
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if crate::game::layouts::DActor::at(this as usize)
        .bc()
        .unk_88()
        & (0x15u32.checked_shl(side & 63).unwrap_or(0))
        == 0
    {
        if call1(D_BC_IS_FOOT, walk_pakkun.unk_1ec_addr()) == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x().to_bits()));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y().to_bits()));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().z().to_bits()));
            return 1;
        }
        0
    } else {
        1
    }
}

/// Seeds the two motion components from the measured height at `+0x5C0`.
///
/// The x and z speeds are both `0x80B324B0 * (+0x5C0)`, y is the zero word
/// `0x80B324B4`, and the heading is `0x80B324BC`.
///
/// # Original
/// - Ghidra: `FUN_80b1a830` at `0x80B1A830` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a830_FUN_80b1a830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor with a valid `+0x5C0` height offset.
///
/// # Side effects
/// Writes four words at `+0x164..+0x170`.
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// high - the multiply and the four stores are literal.
pub unsafe fn walk_pakkun_set_cc_fields_from_height_80b1a830(this: usize) {
    let speed = read_f32(crate::platform::rel(DATA_80B324B0)) * crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5c0();
    let zero = platform::read_u32(crate::platform::rel(DATA_80B324B4));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(f32::from_bits(zero));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(speed);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B324BC))));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(speed);
}

/// Rebuilds the actor's model matrix from its world position and rotation.
///
/// Rotation is first passed through `0x80064AF0`, the translation matrix is
/// built at `+0x7C`, then three rotations (yaw, then roll, then pitch) are
/// multiplied in with the constants `0x80B3249C`/`0x80B324C0`. The result is
/// committed to the `+0x544` holder together with the `+0xDC` scale, and
/// [`walk_pakkun_store_model_node_height_80b1a9a0`] re-measures the model height.
///
/// # Original
/// - Ghidra: `FUN_80b1a860` at `0x80B1A860` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a860_FUN_80b1a860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor with an initialised `+0x7C` matrix and `+0x544` holder.
///
/// # Side effects
/// Builds four 60-byte matrices and updates the model transform.
///
/// # Safety
/// The matrix block and model holder must be valid.
///
/// # Confidence
/// medium - every read, matrix call and store is literal; which of the three
/// angles is yaw, roll or pitch is inferred from the slot each helper uses.
pub unsafe fn walk_pakkun_rebuild_model_matrix_80b1a860(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    // observed: the locals are the original's stack slots: position `r1+0x1C`,
    // angle `r1+0x14`, the three single angles `r1+0x10`/`+0xC`/`+8`, the two
    // translation matrices `r1+0x58` and `r1+0x28`.
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::at_frame(0x14, [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );

    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        walk_pakkun.unk_7c_addr(),
    );
    let mut angle = crate::platform::GuestLocal::at_frame(0x10, [rotation[1]]);
    call2(
        M_MTX_YROT_M,
        walk_pakkun.unk_7c_addr(),
        angle.as_mut_ptr() as u32,
    );

    let zero = read_f32(crate::platform::rel(DATA_80B324B4));
    let mut yaw = crate::platform::GuestLocal::at_frame_unwritten(0x58, [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        zero as f64,
        read_f32(crate::platform::rel(DATA_80B3249C)) as f64,
        zero as f64,
        yaw.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        walk_pakkun.unk_7c_addr(),
        yaw.as_mut_ptr() as u32,
        walk_pakkun.unk_7c_addr(),
    );
    let mut angle = crate::platform::GuestLocal::at_frame(0xC, [rotation[0]]);
    call2(
        M_MTX_XROT_M,
        walk_pakkun.unk_7c_addr(),
        angle.as_mut_ptr() as u32,
    );

    let mut pitch = crate::platform::GuestLocal::at_frame_unwritten(0x28, [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        zero as f64,
        read_f32(crate::platform::rel(DATA_80B324C0)) as f64,
        zero as f64,
        pitch.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        walk_pakkun.unk_7c_addr(),
        pitch.as_mut_ptr() as u32,
        walk_pakkun.unk_7c_addr(),
    );
    let mut angle = crate::platform::GuestLocal::at_frame(8, [rotation[2]]);
    call2(
        M_MTX_ZROT_M,
        walk_pakkun.unk_7c_addr(),
        angle.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, walk_pakkun.unk_544_addr(), walk_pakkun.unk_7c_addr());
    call2(SCN_LEAF_SET_SCALE, walk_pakkun.unk_544_addr(), walk_pakkun.unk_dc_addr());
    call2(SCN_LEAF_CALC, walk_pakkun.unk_544_addr(), 0);
    // `bl 0x80B1A9A0`, called by address as the listing does.
    platform::call1(crate::platform::rel(0x80B1_A9A0usize), this as u32);
}

/// Reads the `check` node of the model and stores its height above the actor
/// origin at `+0x5C0`.
///
/// The node frame id is read from the animation node found by `0x8023B200`,
/// the model frame is extracted through `0x80168180`/`0x8016F130`, and the
/// second output float (the model y) minus `+0xB0` becomes the height.
///
/// # Original
/// - Ghidra: `FUN_80b1a9a0` at `0x80B1A9A0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a9a0_FUN_80b1a9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor with an initialised `+0x544` model.
///
/// # Side effects
/// Writes the single float `+0x5C0`.
///
/// # Safety
/// The model holder and the `check` node must exist.
///
/// # Confidence
/// medium - the lookup, frame read and matrix extraction are literal; the
/// node role is inferred from the `check` string and the stored value.
pub unsafe fn walk_pakkun_store_model_node_height_80b1a9a0(this: usize) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let mut name = crate::platform::GuestLocal::new( [call1(BMDL_GET_RES_MDL, walk_pakkun.unk_544_addr())]);
    let node = call2(
        RES_MDL_GET_RES_NODE,
        name.as_mut_ptr() as u32,
        crate::platform::rel(STR_80B6ADF0),
    ) as usize;
    let rec_node = AgModelNode::at(node as usize);
    let frame = if node == 0 {
        0
    } else {
        rec_node.unk_c()
    };

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        walk_pakkun.unk_544_addr(),
        frame,
        matrix.as_mut_ptr() as u32,
    );
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32,
    );
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5c0(f32::from_bits(position[1]) - crate::game::layouts::DBaseActor::at(this as usize).pos().y());
}

/// Contact responder: arms a per-slot hit cooldown and applies a one-sided
/// damage/knockback blend to the contacted actor.
///
/// The contacted actor is `*(contact + 4)`; its class virtual slot `+0x6C`
/// returns a pointer whose first byte selects one of the four `+0x504` s16
/// cooldowns. The blend rate is `0x80B324C8` normally and `0x80B324C4` when
/// this actor is left of the contacted one; the two `double` arguments and
/// the integer flags go to the contacted actor's virtual `+0x3FC` slot, the
/// same blend slot documented for `daEnKanon_c`. Sound `0x161` is requested
/// last.
///
/// # Original
/// - Ghidra: `FUN_80b1aa20` at `0x80B1AA20` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1aa20_FUN_80b1aa20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - attacking actor.
/// * `_source` - unused by the body.
/// * `contact` - hit record; its `+0x04` word is the contacted actor.
///
/// # Returns
/// Constant `1`, so the contact is consumed.
///
/// # Safety
/// The hit record, the contacted actor, its vtable and the sound manager must
/// be valid.
///
/// # Confidence
/// medium - the slot offsets, rate selection and sound id are literal; the
/// meaning of the virtual `+0x6C` return value is inferred from its use as an
/// index.
pub unsafe fn walk_pakkun_contact_call_hitter_vslot_3fc_with_cooldown_80b1aa20(this: usize, _source: u32, contact: usize) -> u32 {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let hitter = platform::read_u32(contact + 4) as usize;
    let hitter_obj = StalkingPiranhaPlantHitter::at(hitter as usize);

    let slot = vmethod(hitter, VPTR, 0x6C);
    // observed 0x80B1AA64 `extsb` + 0x80B1AA68 `rlwinm 1,0,30` + `add`:
    // the class byte indexes the halfword array signed and the add wraps in 32 bits.
    let index = platform::read_u8(call1(slot, hitter as u32) as usize) as i8 as i32 as u32;
    let slot_addr = (this as u32)
        .wrapping_add(index.wrapping_mul(2))
        .wrapping_add(0x504) as usize;
    if platform::read_u16(slot_addr) == 0 {
        let slot = vmethod(hitter, VPTR, 0x6C);
        let index = platform::read_u8(call1(slot, hitter as u32) as usize) as i8 as i32 as u32;
        let slot_addr = (this as u32)
            .wrapping_add(index.wrapping_mul(2))
            .wrapping_add(0x504) as usize;
        platform::write_u16(slot_addr, 0x10);

        let mut rate = read_f32(crate::platform::rel(DATA_80B324C8));
        if crate::game::layouts::DBaseActor::at(this as usize).pos().x() < hitter_obj.unk_ac() {
            rate = read_f32(crate::platform::rel(DATA_80B324C4));
        }
        call6_f64x2(
            vmethod(hitter, VPTR, 0x3FC),
            read_f32(crate::platform::rel(DATA_80B324CC)) as f64,
            rate as f64,
            hitter as u32,
            1,
            0,
            0,
        );

        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            point.as_mut_ptr() as u32,
            walk_pakkun.unk_ac_addr(),
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(DATA_80429D5C),
            0x161,
            point.as_ptr() as u32,
            0,
        );
    }
    1
}

/// Runs the base frame step `0x80095C80` only while the query `0x800964A0`
/// reports zero.
///
/// # Original
/// - Ghidra: `FUN_80b1acd0` at `0x80B1ACD0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1acd0_FUN_80b1acd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `a`, `b`, `c` - the three words forwarded to the base step.
///
/// # Side effects
/// Calls `0x80095C80(a, b, c)` conditionally.
///
/// # Safety
/// The three arguments must satisfy whatever the base step expects.
///
/// # Confidence
/// high - the single guard and the forwarded arguments are literal.
pub unsafe fn walk_pakkun_hit_check_unless_enfumi_80b1acd0(a: u32, b: u32, c: u32) {
    if crate::platform::call4(D_EN_ENFUMI_CHECK, a, b, c, 1) == 0 {
        call3(D_EN_NORMAL_VS_YOSHI_HIT_CHECK, a, b, c);
    }
}

/// State predicate: reports `1` for the `+0x394` helper's `0x80B791F8`
/// state, or for `0x80B791B8`/`0x80B79238` when the `+0x584` clip rate is
/// beyond its threshold.
///
/// # Original
/// - Ghidra: `FUN_80b1ae40` at `0x80B1AE40` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1ae40_FUN_80b1ae40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor with the `+0x394` helper and `+0x584` clip holder.
///
/// # Returns
/// `1` when one of the three state/rate conditions holds, else `0`.
///
/// # Side effects
/// Only virtual dispatch and two clip-rate reads.
///
/// # Safety
/// The helper, its provider and the clip holder must be valid.
///
/// # Confidence
/// medium - every slot, name word and comparison is literal; the predicate's
/// role in the state machine is inferred from its three callers.
pub unsafe fn walk_pakkun_check_state_names_and_clip_frame_80b1ae40(this: usize) -> u32 {
    let holder = this + STATE_MGR;

    let provider = call1(
        platform::read_u32(platform::read_u32(holder) as usize + 0x28) as usize,
        holder as u32,
    ) as usize;
    if call2(
        platform::read_u32(platform::read_u32(provider) as usize + 0x14) as usize,
        provider as u32,
        crate::platform::rel(NAME_80B791F8),
    ) != 0
    {
        return 1;
    }

    let provider = call1(
        platform::read_u32(platform::read_u32(holder) as usize + 0x28) as usize,
        holder as u32,
    ) as usize;
    if call2(
        platform::read_u32(platform::read_u32(provider) as usize + 0x14) as usize,
        provider as u32,
        crate::platform::rel(NAME_80B791B8),
    ) != 0
    {
        let rate = call1_ret_f32(BANM_GET_FRAME, (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32);
        if read_f32(crate::platform::rel(DATA_80B324FC)) <= rate {
            return 1;
        }
    }

    let provider = call1(
        platform::read_u32(platform::read_u32(holder) as usize + 0x28) as usize,
        holder as u32,
    ) as usize;
    if call2(
        platform::read_u32(platform::read_u32(provider) as usize + 0x14) as usize,
        provider as u32,
        crate::platform::rel(NAME_80B79238),
    ) != 0
    {
        let rate = call1_ret_f32(BANM_GET_FRAME, (this + DaEnWalkPakkun::OFFSET_UNK_584) as u32);
        if rate <= read_f32(crate::platform::rel(DATA_80B32500)) {
            return 1;
        }
    }

    0
}

/// Side-steps the `+0x102` yaw toward the side's entry of the pivot table.
///
/// `+0x348` indexes the eight-entry `0x80B32488` table; the step is `0x800`
/// (11.25Ã‚° per frame).
///
/// # Original
/// - Ghidra: `FUN_80b1b0e0` at `0x80B1B0E0` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b0e0_FUN_80b1b0e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` is the side index (`0..7` for the live
///   values) and `+0x102` the `i16` destination yaw.
///
/// # Returns
/// The callee's arrival flag: `1` when `+0x102` reached the target, else `0`.
///
/// # Side effects
/// Tail-branches to `0x8015F4F0(this + 0x102, target, 0x800)`.
///
/// # Safety
/// The actor must be live. As with [`koopa_troopa_chase_side_angle_80ad0a90`] the index is not
/// bounds-checked, so an out-of-range byte reads past the table.
///
/// # Confidence
/// high - the eight words, the table base and the import addend `0x8015F4F0`
/// are literal; `da_en_walk_pakkun_execute_state_turn` already models this entry as its `g1` gate.
pub unsafe fn walk_pakkun_chase_angle_to_side_target_80b1b0e0(this: usize) -> u32 {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let target = read_i16(crate::platform::rel(TABLE_80B32488_2488) + side * 2) as i32;
    call3(
        S_LIB_CHASE_ANGLE,
        walk_pakkun.unk_102_addr(),
        target as u32,
        0x800,
    )
}

// --- 135b.6 `0x80B1AD30` `daEnWalkPakkun_c` ground snap + ride tail ----------

/// Stores the animation-phase predicate, arms the snap bit and snaps the
/// actor onto the ground before the ride completion runs.
///
/// `+0x5E4` receives the raw `1`/`0` of [`walk_pakkun_check_state_names_and_clip_frame_80b1ae40`] and `+0x4FC` gets the
/// `0x10000` bit unconditionally. When bit 16 of `+4` is set, the body probes
/// the ground at `(x, y + 4, kind)`; a hit below `out` whose `out` is within
/// `8.0` of the actor's own `y` clears the `0x10000` bit and writes
/// `+0xB0 = out - +0xD4`. The ride completion `0x800A0A30` always runs last
/// with the actor's three incoming registers.
///
/// # Original
/// - Ghidra: `FUN_80b1ad30` at `0x80B1AD30` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1ad30_FUN_80b1ad30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x5E4` the predicate word, `+0x4FC` the flag word,
///   `+0xAC`/`+0xB0` the position, `+0x38F` the ground kind.
/// - `a1`: second register of the incoming call, forwarded to `0x800A0A30`.
/// - `a2`: third register, forwarded unchanged.
///
/// # Side effects
/// Writes `+0x5E4`, `+0x4FC`, possibly `+0xB0`, and the ride completion's own
/// fields (`+0x480`, `+0x4B4`).
///
/// # Safety
/// The actor and every holder the completion touches must be live.
///
/// # Confidence
/// high - the probe, the two compares, the bit clear and the three argument
/// registers are literal.
pub unsafe fn walk_pakkun_ice_hit_callback_with_ground_snap_80b1ad30(this: usize, a1: u32, a2: u32) {
    let walk_pakkun = DaEnWalkPakkun::at(this);
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5e4(platform::in_frame(crate::platform::rel(0x80B1_AE40u32), || walk_pakkun_check_state_names_and_clip_frame_80b1ae40(this)));
    walk_pakkun.set_unk_4fc(walk_pakkun.unk_4fc() | 0x0001_0000);

    if (walk_pakkun.unk_4() >> 16) & 1 != 0 {
        let mut out = crate::platform::GuestLocal::new( read_f32(crate::platform::rel(DATA_80B324B4)));
        let probe_y = read_f32(crate::platform::rel(DATA_80B324F4)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y();
        let hit = w143_ground_probe(
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            probe_y,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
            (out.as_mut_ptr() as *mut f32) as u32,
        );
        if hit != 0 {
            let mut snap = false;
            if probe_y < *out {
                let mut record = crate::platform::GuestLocal::new( [0f32; 3]);
                call2(
                    D_BASE_ACTOR_GET_CENTER_POS,
                    record.as_mut_ptr() as u32,
                    this as u32,
                );
                if *out <= read_f32(crate::platform::rel(DATA_80B324F8)) + record[1] {
                    snap = true;
                }
            }
            if snap {
                walk_pakkun.set_unk_4fc(walk_pakkun.unk_4fc() & !0x0001_0000);
                crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(*out - crate::game::layouts::DBaseActor::at(this as usize).center_offset().y());
            }
        }
    }

    call3(D_EN_HIT_CALLBACK_ICE, this as u32, a1, a2);
}
