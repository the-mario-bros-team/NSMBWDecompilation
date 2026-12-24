//! `daEnFireSnake_c`, the Fire Snake: a head of fire that hops over the
//! ground, trailing body segments that follow the positions it passed.
//!
//! Start at [`da_en_fire_snake_c_class_init`] (`classInit`). `+0x638` is the ring of past
//! head positions the body follows and `+0x7B8` the four segment records.
//! The states are `Move`, `LargeWait`, `LargeMove`, `SmallMove`,
//! `SmallMove_Ed` and `Vanish_Ed` among others. The class layout is
//! `layouts/enemies-ag/daEnFireSnake_c.json`.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use crate::game::layouts::{AgListNode, AgOwnerChainNode, DActor, DActorMultiState, DBaseActor, DEn, DaEnFireSnake, FBase, FireSnakeFirst, FireSnakeSecond, FireSnakeSegment};

/// f32 0.0; zero speed, scale and flag words, and the zero used for 0x790 and 0x164
const ZERO_F32: usize = 0x80B2_CF08;
/// dCc_c::set (0x8008C3E0) block for the body, ELF words 0, 6.0, 4.0, 6.0
const CC_DAT_CF0C: usize = 0x80B2_CF0C;
/// dCc_c::set block for chain element placement, ELF words 0, 4.0, 4.0, 4.0
const CC_DAT_CF30: usize = 0x80B2_CF30;
/// dBc_c::set (0x8006D090) sensor block for spawn and fall; ELF words all 0 (relocated data)
const BC_SENSOR_CF54: usize = 0x80B2_CF54;
/// dBc_c::set sensor block for spawn and fall; ELF words 0, 0, 0xC000, 0
const BC_SENSOR_CF60: usize = 0x80B2_CF60;
/// dBc_c::set sensor block for spawn and fall; ELF words 0, 0x6000, 0x6000, 0
const BC_SENSOR_CF6C: usize = 0x80B2_CF6C;
/// dBc_c::set sensor block for jump entry; ELF words all 0
const BC_SENSOR_CF78: usize = 0x80B2_CF78;
/// dBc_c::set sensor block for jump entry; ELF words 0, 0, 0xC000, 0
const BC_SENSOR_CF84: usize = 0x80B2_CF84;
/// dBc_c::set sensor block for jump entry; ELF words 0, 0x6000, 0x6000, 292.0
const BC_SENSOR_CF90: usize = 0x80B2_CF90;
/// f32 292.0; multiplier on the head-bob scale in fire_snake_update_unk79c_position_and_size_80a581e0
const HEAD_BOB_MUL_F32: usize = 0x80B2_CF9C;
/// f32 3.0; target scale.x (steering numerator)
const SCALE_TARGET_X_F32: usize = 0x80B2_CFA0;
/// f32 3.0; target scale.y (steering numerator)
const SCALE_TARGET_Y_F32: usize = 0x80B2_CFA4;
/// f32 16.0; vertical step per chain element index in fire_snake_init_element_behind_owner_80a576a0
const ELEM_Y_STEP_F32: usize = 0x80B2_CFB8;
/// f32 1.0; animation rate/blend and colour word; source of the 0x80B716E0 defaults
const ONE_F32: usize = 0x80B2_CFBC;
/// f64 2^52+2^31; (magic + n) - this gives n for the u32-to-float divisor idiom (25.0 in da_en_fire_snake_initialize_state_large_move, 45.0 in da_en_fire_snake_initialize_state_small_move)
const U32_TO_F64_MAGIC: usize = 0x80B2_CFC0;
/// f32 -0.0625; base-actor gravity written in spawn
const GRAVITY_F32: usize = 0x80B2_CFC8;
/// f32 96.0; spawn x base and the player x band in fire_snake_is_player_within_x96_80a589a0
const RANGE_X_F32: usize = 0x80B2_CFCC;
/// f32 160.0; spawn y base (plus the runtime offset at 0x8042BB08)
const SPAWN_Y_BASE_F32: usize = 0x80B2_CFD0;
/// f32 128.0 bit pattern copied into the visible offset and size words
const SEED_F32: usize = 0x80B2_CFD4;
/// f32 2.0; wobble amplitude cap, blend weight, and the tail word of the visible/center offsets
const TWO_F32: usize = 0x80B2_CFD8;
/// f32 4.0; fireball emit y offset, head-bob rise rate and the z factor in fire_snake_set_cc_offset_and_size_from_scale_80a58610
const FOUR_F32: usize = 0x80B2_CFDC;
/// f32 0.15; blend weight for the head-bob rate
const HEAD_BOB_RATE_F32: usize = 0x80B2_CFE0;
/// f32 0.5; floor fraction of the base for the head-bob scale
const HEAD_BOB_FLOOR_F32: usize = 0x80B2_CFE4;
/// f32 1/256; scale from u16 angle to sin16 phase
const ANGLE_TO_PHASE_F32: usize = 0x80B2_CFE8;
/// f32 4544.0; facing halo radius (cos term) in fire_snake_aim_halo_at_player_80a584e0
const HALO_RADIUS_F32: usize = 0x80B2_CFEC;
/// f32 -4544.0; facing halo radius (sin term) in fire_snake_aim_halo_at_player_80a584e0
const HALO_RADIUS_NEG_F32: usize = 0x80B2_CFF0;
/// f32 6.0; multiplier on the y value in fire_snake_set_cc_offset_and_size_from_scale_80a58610
const SIX_F32: usize = 0x80B2_CFF4;
/// f32 3.0; initial speed.y and a blend weight
const THREE_F32: usize = 0x80B2_CFFC;
/// f32 -4.0; speed target y in the reset
const SPEED_TARGET_Y_F32: usize = 0x80B2_D000;
/// f32 24.0; speed y for kill kind 0x32 in the reset
const KILL_SPEED_Y_F32: usize = 0x80B2_D004;
/// f32 -384.0; pos.z when the facing byte is 1 (listing stores to +0xB4)
const Z_FACING1_F32: usize = 0x80B2_D008;
/// f32 4500.0; pos.z when the facing byte is not 1
const Z_FACING0_F32: usize = 0x80B2_D00C;
/// f32 12.0; divisor for the steering values at +0x788/+0x78C
const STEER_DIV_F32: usize = 0x80B2_D010;
/// f32 0.125; wobble amplitude increment per frame
const AMP_STEP_F32: usize = 0x80B2_D018;
/// f32 0.035; scale.y decrement per wobble frame
const SCALE_Y_STEP_F32: usize = 0x80B2_D01C;
/// f32 0.65; scale.y floor in the wobble
const SCALE_Y_MIN_F32: usize = 0x80B2_D020;
/// f32 0.0125; scale.x increment per wobble frame
const SCALE_X_STEP_F32: usize = 0x80B2_D024;
/// f32 1.25; scale.x cap in the wobble
const SCALE_X_MAX_F32: usize = 0x80B2_D028;
/// f32[2] {0.5, -0.5}; x speed indexed by the facing byte
const JUMP_SPEED_X_TABLE: usize = 0x80B2_D030;
/// f32[2] {2.2, 2.6}; y speed indexed by the timer value 0 or 1 from 0x800B2EE0(2)
const JUMP_SPEED_Y_TABLE: usize = 0x80B2_D038;
/// f32 -0.2; speed.y damping on landing
const BOUNCE_F32: usize = 0x80B2_D040;
/// runtime copy of 1.0 written by register_fire_snake_states (BSS, zero in ELF)
const DEFAULT_SCALE_X: usize = 0x80B7_16E0;
/// runtime copy of 1.0 (BSS)
const DEFAULT_SCALE_Y: usize = 0x80B7_16E4;
/// runtime copy of 1.0 (BSS)
const DEFAULT_SCALE_Z: usize = 0x80B7_16E8;
/// runtime copy of 1.0; chain element scale vector (+0x250)
const ELEM_SCALE_X: usize = 0x80B7_16EC;
/// runtime copy of 1.0; chain element scale vector (+0x254)
const ELEM_SCALE_Y: usize = 0x80B7_16F0;
/// runtime copy of 1.0; chain element scale vector (+0x258)
const ELEM_SCALE_Z: usize = 0x80B7_16F4;
/// "eye" texture-pattern animation name (idle)
const STR_EYE: usize = 0x80B4_68C4;
/// "daEnFireSnake_c::StateID_Wait"
const STATE_NAME_WAIT: usize = 0x80B4_6E18;
/// "daEnFireSnake_c::StateID_Move_St"
const STATE_NAME_MOVE_ST: usize = 0x80B4_6E38;
/// "daEnFireSnake_c::StateID_Move"
const STATE_NAME_MOVE: usize = 0x80B4_6E5C;
/// "daEnFireSnake_c::StateID_Move_Ed"
const STATE_NAME_MOVE_ED: usize = 0x80B4_6E7C;
/// "daEnFireSnake_c::StateID_Shake"
const STATE_NAME_SHAKE: usize = 0x80B4_6EA0;
/// "daEnFireSnake_c::StateID_LargeWait"
const STATE_NAME_LARGEWAIT: usize = 0x80B4_6EC0;
/// "daEnFireSnake_c::StateID_LargeMove"
const STATE_NAME_LARGEMOVE: usize = 0x80B4_6EE4;
/// "daEnFireSnake_c::StateID_SmallMove"
const STATE_NAME_SMALLMOVE: usize = 0x80B4_6F08;
/// "daEnFireSnake_c::StateID_SmallMove_Ed"
const STATE_NAME_SMALLMOVE_ED: usize = 0x80B4_6F2C;
/// "daEnFireSnake_c::StateID_Hide"
const STATE_NAME_HIDE: usize = 0x80B4_6F54;
/// "daEnFireSnake_c::StateID_Appear"
const STATE_NAME_APPEAR: usize = 0x80B4_6F78;
/// "daEnFireSnake_c::StateID_Vanish"
const STATE_NAME_VANISH: usize = 0x80B4_6F98;
/// "daEnFireSnake_c::StateID_Vanish_Ed"
const STATE_NAME_VANISH_ED: usize = 0x80B4_6FB8;
/// "daEnFireSnake_c::StateID_DieFall"
const STATE_NAME_DIEFALL: usize = 0x80B4_6FDC;
/// fState record (BSS, filled by register_fire_snake_states)
const STATE_REC_WAIT: usize = 0x80B7_16F8;
/// link node; the address the code passes as the state id
const STATE_ID_WAIT: usize = 0x80B7_1708;
/// fState record
const STATE_REC_MOVE_ST: usize = 0x80B7_1738;
/// link node; state id passed to the +0xD4 change-state slot
const STATE_ID_MOVE_ST: usize = 0x80B7_1748;
/// fState record
const STATE_REC_MOVE: usize = 0x80B7_1778;
/// link node; state id
const STATE_ID_MOVE: usize = 0x80B7_1788;
/// fState record
const STATE_REC_MOVE_ED: usize = 0x80B7_17B8;
/// link node; state id
const STATE_ID_MOVE_ED: usize = 0x80B7_17C8;
/// fState record
const STATE_REC_SHAKE: usize = 0x80B7_17F8;
/// link node; state id
const STATE_ID_SHAKE: usize = 0x80B7_1808;
/// fState record
const STATE_REC_LARGEWAIT: usize = 0x80B7_1838;
/// link node; state id (also the has-target flag argument in da_en_fire_snake_execute_state_move_st)
const STATE_ID_LARGEWAIT: usize = 0x80B7_1848;
/// fState record
const STATE_REC_LARGEMOVE: usize = 0x80B7_1878;
/// link node; state id
const STATE_ID_LARGEMOVE: usize = 0x80B7_1888;
/// fState record
const STATE_REC_SMALLMOVE: usize = 0x80B7_18B8;
/// link node; state id
const STATE_ID_SMALLMOVE: usize = 0x80B7_18C8;
/// fState record
const STATE_REC_SMALLMOVE_ED: usize = 0x80B7_18F8;
/// link node; state id
const STATE_ID_SMALLMOVE_ED: usize = 0x80B7_1908;
/// fState record
const STATE_REC_HIDE: usize = 0x80B7_1938;
/// link node; state id (spawn picks it when bit 0 of the spawn word is set)
const STATE_ID_HIDE: usize = 0x80B7_1948;
/// fState record
const STATE_REC_APPEAR: usize = 0x80B7_1978;
/// link node; state id
const STATE_ID_APPEAR: usize = 0x80B7_1988;
/// fState record
const STATE_REC_VANISH: usize = 0x80B7_19B8;
/// link node; state id
const STATE_ID_VANISH: usize = 0x80B7_19C8;
/// fState record
const STATE_REC_VANISH_ED: usize = 0x80B7_19F8;
/// link node; state id
const STATE_ID_VANISH_ED: usize = 0x80B7_1A08;
/// fState record
const STATE_REC_DIEFALL: usize = 0x80B7_1A38;
/// link node; state id
const STATE_ID_DIEFALL: usize = 0x80B7_1A44;
/// fState param block (+8 step pointer 0x80A58C70, see section 4)
const STATE_PARAM_WAIT: usize = 0x80B4_6C20;
/// fState param block (+8 step pointer 0x80A594E0)
const STATE_PARAM_MOVE_ST: usize = 0x80B4_6C44;
/// fState param block (+8 step pointer 0x80A59790)
const STATE_PARAM_MOVE: usize = 0x80B4_6C68;
/// fState param block (+8 step pointer 0x80A59930)
const STATE_PARAM_MOVE_ED: usize = 0x80B4_6C8C;
/// fState param block (+8 step pointer 0x80A58D60)
const STATE_PARAM_SHAKE: usize = 0x80B4_6CB0;
/// fState param block (+8 step pointer 0x80A58F60)
const STATE_PARAM_LARGEWAIT: usize = 0x80B4_6CD4;
/// fState param block (+8 step pointer 0x80A59AD0)
const STATE_PARAM_LARGEMOVE: usize = 0x80B4_6CF8;
/// fState param block (+8 step pointer 0x80A59D30)
const STATE_PARAM_SMALLMOVE: usize = 0x80B4_6D1C;
/// fState param block (+8 step pointer 0x80A59EF0)
const STATE_PARAM_SMALLMOVE_ED: usize = 0x80B4_6D40;
/// fState param block (+8 step pointer 0x80A59220)
const STATE_PARAM_HIDE: usize = 0x80B4_6D64;
/// fState param block (+8 step pointer 0x80A59320)
const STATE_PARAM_APPEAR: usize = 0x80B4_6D88;
/// fState param block (+8 step pointer 0x80A590B0)
const STATE_PARAM_VANISH: usize = 0x80B4_6DAC;
/// fState param block (+8 step pointer 0x80A591D0, a blr; real function 0x80A591E0)
const STATE_PARAM_VANISH_ED: usize = 0x80B4_6DD0;
/// fState param block, ELF words 0, 0x180, 0x60, 0 (no step pointer)
const STATE_PARAM_DIEFALL: usize = 0x80B4_6DF4;
/// callback param block; +8 = 0x80A5AE90, +0xC = 0x8015F840
const STATE_CB_PARAM_DIEFALL: usize = 0x80B4_7000;
/// callback param block for 13 states; +8 = 0x80A5AE30, +0xC = 0x8015F840
const STATE_CB_PARAM: usize = 0x80B4_7034;
/// daEnFireSnake_c vtable (vptr at actor+0x60); slot +0x98 = 0x80A58300 (release), slot +0xD4 = 0x800A7DF0 (change-state, base)
const CLASS_VTABLE: usize = 0x80B4_6940;
/// vtable of the +0x14D0 interface (no symbol)
const IFACE_14D0_VTABLE: usize = 0x80B4_6BC0;
/// m3d::fanm_c vtable (words are relocated; zero in ELF)
const FANM_VTABLE: usize = 0x80B3_30E0;
/// vtable of the +0x79C interface (not in this ELF)
const IFACE_79C_VTABLE: usize = 0x8031_7860;
/// vtable word for +0x5DC (tex_pat) after its allocator is built (not in this ELF)
const ALLOC_VTABLE_A: usize = 0x8032_9548;
/// vtable word for +0x60C (tex_srt) after its allocator is built (not in this ELF)
const ALLOC_VTABLE_B: usize = 0x8032_9578;
/// vtable word for tex_pat and tex_srt during construction (not in this ELF)
const ANM_VTABLE: usize = 0x8032_95D8;
/// EGG::Effect vtable for +0x1158/+0x1280/+0x13A8/+0x74 (not in this ELF)
const EFFECT_VTABLE: usize = 0x8032_9958;
/// runtime global; resource manager (its +4 object is the dRes_c for getRes) (not in this ELF)
const RES_MGR_PTR: usize = 0x8042_A038;
/// runtime f32 added to 0x80B2CFD0 at spawn (not in this ELF)
const SPAWN_OFFSET_Y_F32: usize = 0x8042_BB08;
/// runtime f32 added to 0x80B2CFCC at spawn (not in this ELF)
const SPAWN_OFFSET_X_F32: usize = 0x8042_BB0C;
/// runtime global; its value is the EGG heap pointer passed to dHeapAllocator_c::createFrmHeap (not in this ELF)
const HEAP_PTR_PTR: usize = 0x8037_7C48;
/// Module data at `0x80B4_6920`.
const STR_WAIT_80B46920: usize = 0x80B4_6920;
/// Module data at `0x80B4_6928`.
const STR_WM_EN_PAKKUNFIRE: usize = 0x80B4_6928;
/// Module data at `0x80B4_6800`.
const PTR_R_JUMP_ST: usize = 0x80B4_6800;
/// Module data at `0x80B4_6818`.
const PTR_R_JUMP: usize = 0x80B4_6818;
/// Module data at `0x80B4_6838`.
const PTR_R_JUMP_ED: usize = 0x80B4_6838;
/// Module data at `0x80B4_6858`.
const STR_FIRE_SNAKE: usize = 0x80B4_6858;
/// Module data at `0x80B4_683E`.
const STR_FIRE_SNAKE_BRRES: usize = 0x80B4_683E;
/// Module data at `0x80B4_6868`.
const STR_FIRE_SNAKE_BODY: usize = 0x80B4_6868;
/// Module data at `0x80B4_6878`.
const STR_FIRE_SNAKE_BODY_MODEL: usize = 0x80B4_6878;
/// Module data at `0x80B4_6890`.
const STR_SPARK02: usize = 0x80B4_6890;
/// Module data at `0x80B7_1948`.
const DATA_80B71948: usize = 0x80B7_1948;
/// Module data at `0x80B7_1748`.
const DATA_80B71748: usize = 0x80B7_1748;
/// Module data at `0x80B4_68A8`.
const STR_FIRE_SNAKE_HEAD: usize = 0x80B4_68A8;
/// Module data at `0x80B4_68B8`.
const STR_R_JUMP_ST: usize = 0x80B4_68B8;
/// Module data at `0x80B4_68C8`.
const STR_SKL_ROOT: usize = 0x80B4_68C8;
/// Module data at `0x80B4_68D4`.
const STR_SPARK01: usize = 0x80B4_68D4;
/// Module data at `0x80B4_68EC`.
const STR_WM_EN_FIRESNK_ICEHIT_H: usize = 0x80B4_68EC;
/// Module data at `0x80B4_6904`.
const STR_WM_EN_FIRESNK_ICEHITSMK_H: usize = 0x80B4_6904;
/// Module data at `0x80B4_7084`.
const STR_WM_EN_FIRESNK_ICEHIT_B: usize = 0x80B4_7084;
/// Module data at `0x80B4_7068`.
const STR_WM_EN_FIRESNK_ICEHITSMK_B: usize = 0x80B4_7068;
use super::common_ag::*;


/// Resets the fire-snake state: velocities, class effect, gravity and the
/// three steering divisors.
///
/// The body id at `+0x428` and the class byte `+0x431` choose between the
/// `0x800E20A0` offset pair and the `0x800E23C0` `24.0` variant. The facing
/// byte `+0x391` selects gravity `-384.0` or `4500.0`. Finally
/// `+0x788`/`+0x78C` are `(3.0 - +0x716E0)/12.0` and
/// `(3.0 - +0x716E4)/12.0`, and `+0x790` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a58a30` at `0x80A58A30` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58a30_FUN_80a58a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs virtual slot `+0x98`, clears eight words, may spawn one effect and
/// writes the three steering divisors.
///
/// # Safety
/// The class vtable and the effect constants must be valid.
///
/// # Confidence
/// medium - the `0x800E20A0`/`0x800E23C0` calls take two promoted `f32`
/// values while the export types the siblings as overlapping `f64` words; the
/// `f32` reading follows the wave-96 sibling at `0x80A72500`.
pub unsafe fn da_en_fire_snake_initialize_state_die_fall(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(
        vmethod(actor, 0x60, 0x98),
        actor as u32,
    );

    let zero = read_f32(crate::platform::rel(ZERO_F32));
    act.bc().set_unk_88((0) as u32);
    body.speed().set_x(zero);
    body.speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(THREE_F32))));
    body.speed().set_z(zero);
    body.speed_target().set_x(zero);
    body.speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(SPEED_TARGET_Y_F32))));
    body.speed_target().set_z(zero);
    body.set_accel(zero);

    if (en.death_unk_428() as i32) >= 0 {
        let kind = en.death_killer_slot();
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set for
        // both callees; `0x800E20A0` reads both, `0x800E23C0` passes r5 on.
        let killer = en.death_unk_428();
        if kind < 4 {
            call6_f64x2(
                D_SCORE_MNG_SCORE_SET,
                read_f32(DAT_8042CC88) as f64,
                read_f32(DAT_8042CC8C) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
                killer,
                kind as i8 as i32 as u32,
            );
        } else if kind == 0x32 {
            call6_f64x2(
                D_SCORE_MNG_UN_KNOWN_SCORE_SET,
                zero as f64,
                read_f32(crate::platform::rel(KILL_SPEED_Y_F32)) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
                killer,
                kind as i8 as i32 as u32,
            );
        }
    }

    if platform::read_u8(actor + DActor::OFFSET_UNK_391) == 1 {
        body.pos().set_z(read_f32(crate::platform::rel(Z_FACING1_F32)));
    } else {
        body.pos().set_z(read_f32(crate::platform::rel(Z_FACING0_F32)));
    }

    let divisor = read_f32(crate::platform::rel(STEER_DIV_F32));
    snake.set_unk_788((read_f32(crate::platform::rel(SCALE_TARGET_X_F32)) - read_f32(crate::platform::rel(DEFAULT_SCALE_X))) / divisor);
    snake.set_unk_790(read_f32(crate::platform::rel(ZERO_F32)));
    snake.set_unk_78c((read_f32(crate::platform::rel(SCALE_TARGET_Y_F32)) - read_f32(crate::platform::rel(DEFAULT_SCALE_Y))) / divisor);
}

/// `daEnFireSnake_c` wait step: refresh contacts and return to the wait state.
///
/// # Original
/// - Ghidra: `FUN_80a58c80` at `0x80A58C80` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58c80_FUN_80a58c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// May clear `+0xEC`, writes the facing byte `+0x348` and switches state
/// through virtual slot `+0xD4` to `0x80B71748`.
///
/// # Safety
/// The contact helper, the class vtable and `+0x500` must be valid.
///
/// # Confidence
/// high - the contact query, the facing store and the state switch are literal.
pub unsafe fn da_en_fire_snake_execute_state_wait(actor: usize) {
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }

    if en.timer_0() == 0 {
        let facing = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
        act.set_facing(facing);
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_MOVE_ST as u32),
        );
    }
}

/// `jump_st` entry: binds the `wait` clip and seeds the ten-frame hold.
///
/// # Original
/// - Ghidra: `FUN_80a58eb0` at `0x80A58EB0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58eb0_FUN_80a58eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds the `wait` clip, installs blend weights, writes `+0xE8..+0xF0`,
/// `+0x500`, `+0x1150` and `+0x360`.
///
/// # Safety
/// The `+0x55C`/`+0x560`/`+0x5A0` holders must be live.
///
/// # Confidence
/// high - the clip name, the three weights and every store are literal.
pub unsafe fn da_en_fire_snake_initialize_state_large_wait(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(
        RES_FILE_GET_RES_ANM_CHR,
        snake.res_file_addr(),
        crate::platform::rel(STR_WAIT_80B46920) as u32,
    );
    call4(
        ANM_CHR_SET_ANM,
        snake.anm_chr_addr(),
        snake.model_addr(),
        clip.as_ptr() as u32,
        0,
    );
    w91_call_f64_2(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(THREE_F32)) as f64,
        snake.model_addr(),
        snake.anm_chr_addr(),
    );
    w91_call_f64_1(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(TWO_F32)) as f64,
        snake.anm_chr_addr(),
    );
    w91_call_f64_2(
        ANM_TEX_SRT_SET_RATE,
        read_f32(crate::platform::rel(TWO_F32)) as f64,
        snake.tex_srt_addr(),
        0,
    );

    let zero = platform::read_u32(crate::platform::rel(ZERO_F32));
    body.speed().set_x(f32::from_bits(zero));
    body.speed().set_y(f32::from_bits(zero));
    body.speed().set_z(f32::from_bits(zero));
    en.set_timer_0(10);
    snake.set_unk_1150(1);
    act.set_action_state(1);
}

/// `daEnFireSnake_c` wait frame step.
///
/// # Original
/// - Ghidra: `FUN_80a58f80` at `0x80A58F80` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58f80_FUN_80a58f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, two contact steps, the `0x1B6` sound and
/// the wait-state switch.
///
/// # Safety
/// The `+0x560` state object and the class vtable must be valid.
///
/// # Confidence
/// high - the slot, the sound id and the guarded switch are literal.
pub unsafe fn da_en_fire_snake_execute_state_large_wait(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let sub = snake.model_addr() as usize;
    call1(vmethod(sub, 0, 0x1C), sub as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call5(
        SND_OBJCT_CMN_EMY_HOLD_SOUND,
        platform::read_u32(DAT_80429D5C),
        0x1B6,
        platform::read_u32(actor),
        position.as_ptr() as u32,
        0,
    );

    if en.timer_0() == 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_MOVE_ST as u32),
        );
    }
}

/// `daEnFireSnake_c` jump step: integrate the three velocity words and land
/// when the floor is reached.
///
/// # Original
/// - Ghidra: `FUN_80a590c0` at `0x80A590C0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a590c0_FUN_80a590c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs virtual slot `+0x98`, subtracts `+0x788..+0x790` from
/// `+0xDC..+0xE4`, and enters `0x80B71A08` on the floor.
///
/// # Safety
/// The class vtable and the three divisors must be readable.
///
/// # Confidence
/// high - the two comparisons, the three subtractions and the switch are
/// literal.
pub unsafe fn da_en_fire_snake_execute_state_vanish(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let body = DBaseActor::at(actor);
    call1(
        vmethod(actor, 0x60, 0x98),
        actor as u32,
    );

    let x = body.scale().x() - snake.unk_788();
    let y = body.scale().y() - snake.unk_78c();
    body.scale().set_x(x);
    body.scale().set_y(y);
    body.scale().set_z(body.scale().z() - snake.unk_790());

    if x <= read_f32(crate::platform::rel(DEFAULT_SCALE_X)) || y <= read_f32(crate::platform::rel(DEFAULT_SCALE_Y)) {
        body.scale().set_x(read_f32(crate::platform::rel(DEFAULT_SCALE_X)));
        body.scale().set_y(read_f32(crate::platform::rel(DEFAULT_SCALE_Y)));
        body.scale().set_z(read_f32(crate::platform::rel(DEFAULT_SCALE_Z)));
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_VANISH_ED as u32),
        );
    }
}

/// `jump_ed` entry: enters the ice state and sets the thirty-frame hold.
///
/// # Original
/// - Ghidra: `FUN_80a59190` at `0x80A59190` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59190_FUN_80a59190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Calls [`fire_snake_delete_with_ice_hit_effects_80a58800`] and writes `+0x500 = 0x1E`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the call and the constant store are literal.
pub unsafe fn da_en_fire_snake_initialize_state_vanish_ed(actor: usize) {
    let en = DEn::at(actor);
    platform::in_frame(crate::platform::rel(0x80A5_8800u32), || fire_snake_delete_with_ice_hit_effects_80a58800(actor));
    en.set_timer_0(0x1E);
}

/// `jump_ed` step: emit `Wm_en_pakkunfire` and leave when the target is near.
///
/// # Original
/// - Ghidra: `FUN_80a59230` at `0x80A59230` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59230_FUN_80a59230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Emits one fireball effect at `+0xB0 + 4.0` and may switch to
/// `0x80B71988`.
///
/// # Safety
/// The `+0x1280` holder and the class vtable must be valid.
///
/// # Confidence
/// medium - the `Wm_en_pakkunfire` emitter and the state switch are literal,
/// but the distance predicate is the GQR-damaged `0x80A589A0`, whose exact
/// arithmetic is not recoverable.
pub unsafe fn da_en_fire_snake_execute_state_hide(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }

    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        (body.pos().y() + read_f32(crate::platform::rel(FOUR_F32))).to_bits(),
        body.pos().z().to_bits(),
    ]);
    call6(
        vmethod(snake.effect_1280_addr() as usize, 0, 0xA0),
        snake.effect_1280_addr(),
        crate::platform::rel(STR_WM_EN_PAKKUNFIRE) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    if call1(crate::platform::rel(W127_FN_80A589A0), actor as u32) as i32 != 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_APPEAR as u32),
        );
    }
}

/// `jump_ed` timer step: advance `+0x102` by `0x400` and leave on the wrap test.
///
/// # Original
/// - Ghidra: `FUN_80a59330` at `0x80A59330` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59330_FUN_80a59330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Emits `Wm_en_pakkunfire`, advances the `+0x102` angle, and switches to
/// `0x80B71748` when the `0x802DE514` distance is below `0x400`.
///
/// # Safety
/// The `+0x1280` holder, the class vtable and the angle helper must be valid.
///
/// # Confidence
/// high - the angle add, the distance test and the two stores are literal.
pub unsafe fn da_en_fire_snake_execute_state_appear(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }

    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        (body.pos().y() + read_f32(crate::platform::rel(FOUR_F32))).to_bits(),
        body.pos().z().to_bits(),
    ]);
    call6(
        vmethod(snake.effect_1280_addr() as usize, 0, 0xA0),
        snake.effect_1280_addr(),
        crate::platform::rel(STR_WM_EN_PAKKUNFIRE) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let angle = (body.angle().y() as u16) as i16;
    let angle = angle.wrapping_add(0x400);
    body.angle().set_y((angle as u16) as i16);
    if (call1(ABS, angle as i32 as u32) as i32) < 0x400 {
        body.angle().set_y((0) as i16);
        let facing = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
        act.set_facing(facing);
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_MOVE_ST as u32),
        );
    }
}

/// `jump` entry: binds the `R_jump`/`L_jump` clip and decrements the jump
/// budget.
///
/// # Original
/// - Ghidra: `FUN_80a59420` at `0x80A59420` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59420_FUN_80a59420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds one of the two `R_jump_st` clips, writes the facing byte, decrements
/// `+0x1154` and clears `+0xE8..+0xF0`.
///
/// # Safety
/// The clip table and the three holders must be live.
///
/// # Confidence
/// high - the facing-indexed clip, the three weights and the decrement are
/// literal.
pub unsafe fn da_en_fire_snake_initialize_state_move_st(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let facing = act.facing() as usize;
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(
        RES_FILE_GET_RES_ANM_CHR,
        snake.res_file_addr(),
        crate::game::layouts::AgTblPtrRJumpSt::at(crate::platform::rel(PTR_R_JUMP_ST)).item_0((facing) as usize),
    );
    call4(
        ANM_CHR_SET_ANM,
        snake.anm_chr_addr(),
        snake.model_addr(),
        clip.as_ptr() as u32,
        1,
    );
    w91_call_f64_2(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(THREE_F32)) as f64,
        snake.model_addr(),
        snake.anm_chr_addr(),
    );
    w91_call_f64_1(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ONE_F32)) as f64,
        snake.anm_chr_addr(),
    );

    let facing = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
    act.set_facing(facing);
    snake.set_unk_1154(snake.unk_1154() - 1);

    let zero = platform::read_u32(crate::platform::rel(ZERO_F32));
    body.speed().set_x(f32::from_bits(zero));
    body.speed().set_y(f32::from_bits(zero));
    body.speed().set_z(f32::from_bits(zero));
}

/// `jump` step: choose `wait`, `turn` or a fresh jump from the target probe.
///
/// # Original
/// - Ghidra: `FUN_80a594f0` at `0x80A594F0` (396 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a594f0_FUN_80a594f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, the `0x1B6` sound, and selects one of
/// `0x80B71788`, `0x80B71888`, `0x80B718C8` or the target state.
///
/// # Safety
/// The `+0x560` and `+0x394` objects and the class vtable must be valid.
///
/// # Confidence
/// medium - the slot ids and state descriptors are literal, but the target
/// object returned by slot `+0x2C` has no printed layout.
pub unsafe fn da_en_fire_snake_execute_state_move_st(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let multi = DActorMultiState::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let sub = snake.model_addr() as usize;
    call1(vmethod(sub, 0, 0x1C), sub as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }

    let target = call1(
        platform::read_u32(platform::read_u32(multi.state_mgr_addr() as usize) as usize + 0x2C) as usize,
        multi.state_mgr_addr(),
    ) as usize;
    let has_target = call2(
        platform::read_u32(platform::read_u32(target) as usize + 0x14) as usize,
        target as u32,
        crate::platform::rel(STATE_ID_LARGEWAIT as u32),
    ) as i32;

    if has_target != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call5(
            SND_OBJCT_CMN_EMY_HOLD_SOUND,
            platform::read_u32(DAT_80429D5C),
            0x1B6,
            platform::read_u32(actor),
            position.as_ptr() as u32,
            0,
        );
    }

    if call1(FANM_IS_STOP, snake.anm_chr_addr()) != 0 {
        if snake.unk_1154() < 1 {
            platform::in_frame(crate::platform::rel(0x80A5_8960u32), || fire_snake_seed_countdown_80a58960(actor));
            call2(
                vmethod(actor, 0x60, 0xD4),
                actor as u32,
                crate::platform::rel(STATE_ID_LARGEMOVE as u32),
            );
        } else {
            let target = call1(
                platform::read_u32(platform::read_u32(multi.state_mgr_addr() as usize) as usize + 0x2C) as usize,
                multi.state_mgr_addr(),
            ) as usize;
            let has_target = call2(
                platform::read_u32(platform::read_u32(target) as usize + 0x14) as usize,
                target as u32,
                crate::platform::rel(STATE_ID_LARGEWAIT as u32),
            ) as i32;
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            let state = if has_target == 0 {
                crate::platform::rel(STATE_ID_MOVE)
            } else {
                crate::platform::rel(STATE_ID_SMALLMOVE)
            };
            call2(
                platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
                actor as u32,
                state as u32,
            );
        }
    }
}

/// `jump` entry variant: bind the `R_jump` clip, select the start speed and
/// seed the countdown.
///
/// # Original
/// - Ghidra: `FUN_80a59680` at `0x80A59680` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59680_FUN_80a59680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds one of the two `R_jump` clips, writes `+0x794`/`+0x798`, selects
/// `+0xE8` from `0x80B2D030` and `+0xEC` from `0x80B2D038` or `2.0`.
///
/// # Safety
/// The clip tables and the class vtable must be valid.
///
/// # Confidence
/// high - the bit test, the two speed tables and the branch are literal.
pub unsafe fn da_en_fire_snake_initialize_state_move(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let facing = act.facing() as usize;
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(
        RES_FILE_GET_RES_ANM_CHR,
        snake.res_file_addr(),
        crate::game::layouts::AgTblPtrRJump::at(crate::platform::rel(PTR_R_JUMP)).item_0((facing) as usize),
    );
    call4(
        ANM_CHR_SET_ANM,
        snake.anm_chr_addr(),
        snake.model_addr(),
        clip.as_ptr() as u32,
        1,
    );
    w91_call_f64_2(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(THREE_F32)) as f64,
        snake.model_addr(),
        snake.anm_chr_addr(),
    );
    w91_call_f64_1(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ONE_F32)) as f64,
        snake.anm_chr_addr(),
    );

    snake.set_unk_794(0);
    snake.set_unk_798(body.pos().y());
    call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    if (act.bc().unk_88() & 0x20_0000) != 0 {
        snake.set_unk_794(platform::in_frame(crate::platform::rel(0x80A5_85D0u32), || roll_one_in_three_80a585d0(actor)) as u32);
    }

    let speed = crate::game::layouts::AgTblJumpSpeedXTable::at(crate::platform::rel(JUMP_SPEED_X_TABLE)).item_0((facing) as usize);
    body.speed().set_x(f32::from_bits(speed));
    body.speed_target().set_x(f32::from_bits(speed));
    body.speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(SPEED_TARGET_Y_F32))));
    body.speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(ZERO_F32))));

    if snake.unk_794() == 0 {
        let timer = call1(D_GAME_COM_RND_INT, 2) as usize;
        body.speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(JUMP_SPEED_Y_TABLE) + timer * 4)));
    } else {
        body.speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(TWO_F32))));
    }
}

/// `jump` frame step: damp the air speed and detect the landing/leave events.
///
/// # Original
/// - Ghidra: `FUN_80a597a0` at `0x80A597A0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a597a0_FUN_80a597a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, scales `+0xEC` by `-0.2`, and may switch
/// to `0x80B717C8`.
///
/// # Safety
/// The `+0x560` state object and the class vtable must be valid.
///
/// # Confidence
/// high - the three guard calls, the multiply and the switch are literal.
pub unsafe fn da_en_fire_snake_execute_state_move(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let sub = snake.model_addr() as usize;
    call1(vmethod(sub, 0, 0x1C), sub as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if call2(D_BC_CHECK_HEAD, act.bc().addr, 0) != 0
        && read_f32(crate::platform::rel(ZERO_F32)) < body.speed().y()
    {
        body.speed().set_y(body.speed().y() * read_f32(crate::platform::rel(BOUNCE_F32)));
    }
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }
    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        body.speed().set_x(read_f32(crate::platform::rel(ZERO_F32)));
    }
    if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_MOVE_ED as u32),
        );
    }
}

/// `jump_ed` entry: bind the `R_jump_ed` clip and clear the velocities.
///
/// # Original
/// - Ghidra: `FUN_80a59890` at `0x80A59890` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59890_FUN_80a59890.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds one of the two `R_jump_ed` clips and clears `+0xE8..+0xF0`.
///
/// # Safety
/// The clip table and the three holders must be live.
///
/// # Confidence
/// high - the facing-indexed clip and the three stores are literal.
pub unsafe fn da_en_fire_snake_initialize_state_move_ed(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let facing = act.facing() as usize;
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(
        RES_FILE_GET_RES_ANM_CHR,
        snake.res_file_addr(),
        crate::game::layouts::AgTblPtrRJumpEd::at(crate::platform::rel(PTR_R_JUMP_ED)).item_0((facing) as usize),
    );
    call4(
        ANM_CHR_SET_ANM,
        snake.anm_chr_addr(),
        snake.model_addr(),
        clip.as_ptr() as u32,
        1,
    );
    w91_call_f64_2(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(THREE_F32)) as f64,
        snake.model_addr(),
        snake.anm_chr_addr(),
    );
    w91_call_f64_1(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ONE_F32)) as f64,
        snake.anm_chr_addr(),
    );

    let zero = platform::read_u32(crate::platform::rel(ZERO_F32));
    body.speed().set_x(f32::from_bits(zero));
    body.speed().set_y(f32::from_bits(zero));
    body.speed().set_z(f32::from_bits(zero));
}

/// `jump_ed` frame step: hold the animation while the clip plays.
///
/// # Original
/// - Ghidra: `FUN_80a59940` at `0x80A59940` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59940_FUN_80a59940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C` and switches to `0x80B71748` when the clip
/// at `+0x5A0` finished.
///
/// # Safety
/// The state object and the class vtable must be valid.
///
/// # Confidence
/// high - the clip test and the guarded switch are literal.
pub unsafe fn da_en_fire_snake_execute_state_move_ed(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let sub = snake.model_addr() as usize;
    call1(vmethod(sub, 0, 0x1C), sub as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }
    if call1(FANM_IS_STOP, snake.anm_chr_addr()) != 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_MOVE_ST as u32),
        );
    }
}

/// State entry that re-runs the `jump` binder and seeds the `0x19` hold.
///
/// # Original
/// - Ghidra: `FUN_80a599e0` at `0x80A599E0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a599e0_FUN_80a599e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds `R_jump`, computes the two descent divisors from the `2^52` idiom,
/// writes `+0x500 = 0x19` and starts the jump animation.
///
/// # Safety
/// The holders and the `0x8006D090` state object must be live.
///
/// # Confidence
/// high - the three clip-time calls, the double constants and the stores are
/// literal.
pub unsafe fn da_en_fire_snake_initialize_state_large_move(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    platform::in_frame(crate::platform::rel(0x80A5_9680u32), || da_en_fire_snake_initialize_state_move(actor));

    w91_call_f64_1(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ONE_F32)) as f64,
        snake.anm_chr_addr(),
    );
    w91_call_f64_2(
        ANM_TEX_SRT_SET_RATE,
        read_f32(crate::platform::rel(TWO_F32)) as f64,
        snake.tex_srt_addr(),
        0,
    );
    w91_call_f64_2(
        ANM_TEX_PAT_SET_FRAME,
        read_f32(crate::platform::rel(ONE_F32)) as f64,
        snake.tex_pat_addr(),
        0,
    );

    let x = read_f32(crate::platform::rel(SCALE_TARGET_X_F32)) - body.scale().x();
    let y = read_f32(crate::platform::rel(SCALE_TARGET_Y_F32)) - body.scale().y();
    let divisor = (4503601774854169.0f64 - read_f64(crate::platform::rel(U32_TO_F64_MAGIC))) as f32;

    snake.set_unk_790(read_f32(crate::platform::rel(ZERO_F32)));
    en.set_timer_0(0x19);
    snake.set_unk_788(x / divisor);
    snake.set_unk_78c(y / divisor);
    call5(
        D_BC_SET,
        act.bc().addr,
        actor as u32,
        crate::platform::rel(BC_SENSOR_CF78) as u32,
        crate::platform::rel(BC_SENSOR_CF84) as u32,
        crate::platform::rel(BC_SENSOR_CF90) as u32,
    );
}

/// Per-frame step that integrates the three velocity words and follows the
/// floor defaults.
///
/// # Original
/// - Ghidra: `FUN_80a59ae0` at `0x80A59AE0` (376 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59ae0_FUN_80a59ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, integrates `+0xDC..+0xE4`, plays the
/// `0x1B6` sound and may switch to `0x80B71848`.
///
/// # Safety
/// The state object, the class vtable and the sound manager must be valid.
///
/// # Confidence
/// high - the two branches, the three adds and the guarded switch are literal.
pub unsafe fn da_en_fire_snake_execute_state_large_move(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let sub = snake.model_addr() as usize;
    call1(vmethod(sub, 0, 0x1C), sub as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if en.timer_0() == 0 {
        body.scale().set_x(read_f32(crate::platform::rel(SCALE_TARGET_X_F32)));
        body.scale().set_y(read_f32(crate::platform::rel(SCALE_TARGET_Y_F32)));
    } else {
        body.scale().set_x(body.scale().x() + snake.unk_788());
        body.scale().set_y(body.scale().y() + snake.unk_78c());
        body.scale().set_z(body.scale().z() + snake.unk_790());
    }

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }
    if call2(D_BC_CHECK_HEAD, act.bc().addr, 0) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }
    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        body.speed().set_x(read_f32(crate::platform::rel(ZERO_F32)));
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call5(
        SND_OBJCT_CMN_EMY_HOLD_SOUND,
        platform::read_u32(DAT_80429D5C),
        0x1B6,
        platform::read_u32(actor),
        position.as_ptr() as u32,
        0,
    );

    if call1(D_BC_IS_FOOT, act.bc().addr) != 0
        && en.timer_0() == 0
    {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_LARGEWAIT as u32),
        );
    }
}

/// State entry that seeds the `0x2D` hold and the two descent divisors.
///
/// # Original
/// - Ghidra: `FUN_80a59c60` at `0x80A59C60` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59c60_FUN_80a59c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds `R_jump`, writes `+0x500 = 0x2D`, and computes `+0x788`/`+0x78C`
/// over the `29.0` idiom divisor.
///
/// # Safety
/// The holders and the `0x8006D090` state object must be live.
///
/// # Confidence
/// high - the double constant, the two divisions and the stores are literal.
pub unsafe fn da_en_fire_snake_initialize_state_small_move(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    platform::in_frame(crate::platform::rel(0x80A5_9680u32), || da_en_fire_snake_initialize_state_move(actor));
    en.set_timer_0(0x2D);

    let divisor = (4503601774854189.0f64 - read_f64(crate::platform::rel(U32_TO_F64_MAGIC))) as f32;
    snake.set_unk_788((read_f32(crate::platform::rel(SCALE_TARGET_X_F32)) - read_f32(crate::platform::rel(DEFAULT_SCALE_X))) / divisor);
    snake.set_unk_790(read_f32(crate::platform::rel(ZERO_F32)));
    snake.set_unk_78c((read_f32(crate::platform::rel(SCALE_TARGET_Y_F32)) - read_f32(crate::platform::rel(DEFAULT_SCALE_Y))) / divisor);
    call5(
        D_BC_SET,
        act.bc().addr,
        actor as u32,
        crate::platform::rel(BC_SENSOR_CF54) as u32,
        crate::platform::rel(BC_SENSOR_CF60) as u32,
        crate::platform::rel(BC_SENSOR_CF6C) as u32,
    );
}

/// Fall step: subtract the three descent divisors and enter the floor state.
///
/// # Original
/// - Ghidra: `FUN_80a59d40` at `0x80A59D40` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59d40_FUN_80a59d40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, integrates `+0xDC..+0xE4`, damps `+0xEC`
/// by `-0.2`, plays the `0x1B6` sound and may switch to `0x80B717C8`.
///
/// # Safety
/// The state object, the class vtable and the sound manager must be valid.
///
/// # Confidence
/// high - the two branches, the three subtractions and the guards are literal.
pub unsafe fn da_en_fire_snake_execute_state_small_move(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let sub = snake.model_addr() as usize;
    call1(vmethod(sub, 0, 0x1C), sub as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if en.timer_0() == 0 {
        w91_call_f64_2(
            ANM_TEX_PAT_SET_FRAME,
            read_f32(crate::platform::rel(ZERO_F32)) as f64,
            snake.tex_pat_addr(),
            0,
        );
        body.scale().set_x(read_f32(crate::platform::rel(DEFAULT_SCALE_X)));
        body.scale().set_y(read_f32(crate::platform::rel(DEFAULT_SCALE_Y)));
    } else {
        body.scale().set_x(body.scale().x() - snake.unk_788());
        body.scale().set_y(body.scale().y() - snake.unk_78c());
        body.scale().set_z(body.scale().z() - snake.unk_790());
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call5(
        SND_OBJCT_CMN_EMY_HOLD_SOUND,
        platform::read_u32(DAT_80429D5C),
        0x1B6,
        platform::read_u32(actor),
        position.as_ptr() as u32,
        0,
    );

    if call2(D_BC_CHECK_HEAD, act.bc().addr, 0) != 0
        && read_f32(crate::platform::rel(ZERO_F32)) < body.speed().y()
    {
        body.speed().set_y(body.speed().y() * read_f32(crate::platform::rel(BOUNCE_F32)));
    }
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }
    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        body.speed().set_x(read_f32(crate::platform::rel(ZERO_F32)));
    }
    if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_MOVE_ED as u32),
        );
    }
}

/// Fall step variant: reset the two floor words and return to the wait state.
///
/// # Original
/// - Ghidra: `FUN_80a59f00` at `0x80A59F00` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59f00_FUN_80a59f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, integrates `+0xDC..+0xE4`, and switches to
/// `0x80B71748` when the clip at `+0x5A0` finished and `+0x500` is zero.
///
/// # Safety
/// The state object, the class vtable and the clip holder must be valid.
///
/// # Confidence
/// high - the branch, the three subtractions and the guarded switch are
/// literal.
pub unsafe fn da_en_fire_snake_execute_state_small_move_ed(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let sub = snake.model_addr() as usize;
    call1(vmethod(sub, 0, 0x1C), sub as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if en.timer_0() == 0 {
        w91_call_f64_2(
            ANM_TEX_PAT_SET_FRAME,
            read_f32(crate::platform::rel(ZERO_F32)) as f64,
            snake.tex_pat_addr(),
            0,
        );
        body.scale().set_x(read_f32(crate::platform::rel(DEFAULT_SCALE_X)));
        body.scale().set_y(read_f32(crate::platform::rel(DEFAULT_SCALE_Y)));
    } else {
        body.scale().set_x(body.scale().x() - snake.unk_788());
        body.scale().set_y(body.scale().y() - snake.unk_78c());
        body.scale().set_z(body.scale().z() - snake.unk_790());
    }

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }
    if call1(FANM_IS_STOP, snake.anm_chr_addr()) != 0
        && en.timer_0() == 0
    {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_ID_MOVE_ST as u32),
        );
    }
}

// --- 129c.4 `0x80A58D70` `+0x1146` wobble step ------------------------------

/// Advances the actor's wobble angle, amplitude and three damped words.
///
/// The body always clears `+0xEC` and then either runs the wobble (when the
/// `+0x1EC` ground probe fails or `+0x500` is non-zero) or pins `+0xAC` to
/// the `+0x114C` base. The wobble adds `0x200` to `+0x1146` up to `0x1800`,
/// integrates the amplitude `+0x1148` by `0.125` up to `2.0`, and writes
/// `+0xAC = +0x114C + amplitude*sin(angle)`. The `+0xE0` and `+0xDC` ramps
/// step by `0.035` and `0.0125` and clamp at `0.65`/`1.25`.
///
/// # Original
/// - Ghidra: `FUN_80a58d70` at `0x80A58D70` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58d70_FUN_80a58d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x1144` angle sum, `+0x1146` step, `+0x1148`
///   amplitude, `+0x114C` base x, `+0x500` state word.
///
/// # Side effects
/// Writes `+0xEC`, `+0xAC`, `+0xE0`, `+0xDC` and the two angle words.
///
/// # Safety
/// `0x80072BC0`, `0x8006CDE0` and `0x800955F0` must be live.
///
/// # Confidence
/// medium - every constant and store is literal; the raw stream writes
/// `+0xEC = 0.0` on both branches of the ground test (the export's comma
/// expression hides the second store).
pub unsafe fn da_en_fire_snake_execute_state_shake(this: usize) {
    let snake = DaEnFireSnake::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    let grounded = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    if grounded != 0 {
        body.speed().set_y(read_f32(crate::platform::rel(ZERO_F32)));
    }

    if grounded == 0 || en.timer_0() != 0 {
        let mut step = (snake.unk_1146() as i16).wrapping_add(0x200);
        if step > 0x1800 {
            step = 0x1800;
        }
        snake.set_unk_1146(step as i16);

        let mut amplitude = snake.unk_1148() + read_f32(crate::platform::rel(AMP_STEP_F32));
        if amplitude > read_f32(crate::platform::rel(TWO_F32)) {
            amplitude = read_f32(crate::platform::rel(TWO_F32));
        }
        snake.set_unk_1148(amplitude);
        snake.set_unk_1144(snake.unk_1144().wrapping_add(snake.unk_1146()));

        let phase = ((snake.unk_1144() as i16) as u16) as f32 * read_f32(crate::platform::rel(ANGLE_TO_PHASE_F32));
        let sine = w147_sin16(phase);
        let mut tilt = body.scale().y() - read_f32(crate::platform::rel(SCALE_Y_STEP_F32));
        body.scale().set_y(tilt);
        body.pos().set_x(snake.unk_114c() + snake.unk_1148() * sine);
        if tilt < read_f32(crate::platform::rel(SCALE_Y_MIN_F32)) {
            tilt = read_f32(crate::platform::rel(SCALE_Y_MIN_F32));
            body.scale().set_y(tilt);
        }

        let mut scale = body.scale().x() + read_f32(crate::platform::rel(SCALE_X_STEP_F32));
        if scale > read_f32(crate::platform::rel(SCALE_X_MAX_F32)) {
            scale = read_f32(crate::platform::rel(SCALE_X_MAX_F32));
        }
        body.scale().set_x(scale);
    } else {
        body.pos().set_x(snake.unk_114c());
    }
}


/// Registers the fourteen `daEnFireSnake_c` states.
///
/// States in link order: `Wait`, `Move_St` (move start), `Move`, `Move_Ed`
/// (move end), `Shake`, `LargeWa` (large wait), `LargeMo` (large move),
/// `SmallMo` (small move), `SmallMo` (second variant), `Hide`, `Appear`,
/// `Vanish`, `Vanish_` (truncated second vanish), `DieFall`.
///
/// Before the first registration the function seeds six words at
/// `+0x80B716E0..+0x80B716F4` from `0x80B2CFBC`; those are class defaults, not
/// a state object.
///
/// # Original
/// - Ghidra: `FUN_80a5a350` at `0x80A5A350` (2,772 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5a350_FUN_80a5a350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes six class-default words, then creates fourteen `fState` records and
/// link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - fourteen distinct `daEnFireSnake_c::StateID_*` strings.
pub unsafe fn register_fire_snake_states() {
    // Class defaults at 0x80B716E0..0x80B716F4.
    platform::write_u32(crate::platform::rel(DEFAULT_SCALE_X), platform::read_u32(crate::platform::rel(ONE_F32)));
    platform::write_u32(crate::platform::rel(DEFAULT_SCALE_Y), platform::read_u32(crate::platform::rel(ONE_F32)));
    platform::write_u32(crate::platform::rel(DEFAULT_SCALE_Z), platform::read_u32(crate::platform::rel(ONE_F32)));
    platform::write_u32(crate::platform::rel(ELEM_SCALE_X), platform::read_u32(crate::platform::rel(ONE_F32)));
    platform::write_u32(crate::platform::rel(ELEM_SCALE_Y), platform::read_u32(crate::platform::rel(ONE_F32)));
    platform::write_u32(crate::platform::rel(ELEM_SCALE_Z), platform::read_u32(crate::platform::rel(ONE_F32)));

    register_state(
        crate::platform::rel(STATE_REC_WAIT),
        crate::platform::rel(STATE_ID_WAIT),
        crate::platform::rel(STATE_NAME_WAIT), // s__daEnFireSnake_c__StateID_Wait_ + 1
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_WAIT),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_MOVE_ST),
        crate::platform::rel(STATE_ID_MOVE_ST),
        crate::platform::rel(STATE_NAME_MOVE_ST), // StateID_Move_St
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_MOVE_ST),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_MOVE),
        crate::platform::rel(STATE_ID_MOVE),
        crate::platform::rel(STATE_NAME_MOVE), // StateID_Move
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_MOVE),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_MOVE_ED),
        crate::platform::rel(STATE_ID_MOVE_ED),
        crate::platform::rel(STATE_NAME_MOVE_ED), // StateID_Move_Ed
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_MOVE_ED),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_SHAKE),
        crate::platform::rel(STATE_ID_SHAKE),
        crate::platform::rel(STATE_NAME_SHAKE), // StateID_Shake
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_SHAKE),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_LARGEWAIT),
        crate::platform::rel(STATE_ID_LARGEWAIT),
        crate::platform::rel(STATE_NAME_LARGEWAIT), // StateID_LargeWa
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_LARGEWAIT),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_LARGEMOVE),
        crate::platform::rel(STATE_ID_LARGEMOVE),
        crate::platform::rel(STATE_NAME_LARGEMOVE), // StateID_LargeMo
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_LARGEMOVE),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_SMALLMOVE),
        crate::platform::rel(STATE_ID_SMALLMOVE),
        crate::platform::rel(STATE_NAME_SMALLMOVE), // StateID_SmallMo
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_SMALLMOVE),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_SMALLMOVE_ED),
        crate::platform::rel(STATE_ID_SMALLMOVE_ED),
        crate::platform::rel(STATE_NAME_SMALLMOVE_ED), // StateID_SmallMo (second variant)
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_SMALLMOVE_ED),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_HIDE),
        crate::platform::rel(STATE_ID_HIDE),
        crate::platform::rel(STATE_NAME_HIDE), // StateID_Hide
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_HIDE),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_APPEAR),
        crate::platform::rel(STATE_ID_APPEAR),
        crate::platform::rel(STATE_NAME_APPEAR), // StateID_Appear
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_APPEAR),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_VANISH),
        crate::platform::rel(STATE_ID_VANISH),
        crate::platform::rel(STATE_NAME_VANISH), // StateID_Vanish
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_VANISH),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_VANISH_ED),
        crate::platform::rel(STATE_ID_VANISH_ED),
        crate::platform::rel(STATE_NAME_VANISH_ED), // StateID_Vanish_ (truncated)
        crate::platform::rel(STATE_CB_PARAM as u32),
        crate::platform::rel(STATE_PARAM_VANISH_ED),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(STATE_REC_DIEFALL),
        crate::platform::rel(STATE_ID_DIEFALL),
        crate::platform::rel(STATE_NAME_DIEFALL), // StateID_DieFall
        crate::platform::rel(STATE_CB_PARAM_DIEFALL as u32),
        crate::platform::rel(STATE_PARAM_DIEFALL),
        crate::platform::rel(0x80A5_AE90),
        Some(call0_ret_u32(crate::platform::rel(0x80A5_AEF0))),
    );
}

/// Compares the state-name suffix after the last `:` with a supplied name.
///
/// The body calls `strrchr` (`0x802E1C40`) on the input name and on the
/// object's own name obtained through vtable `+0x20`, then compares the two
/// suffixes with `strcmp` (`0x802E1AB4`).
///
/// # Original
/// - Ghidra: `FUN_80a5b0c0` at `0x80A5B0C0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b0c0_FUN_80a5b0c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - state/actor object whose first word is a vtable.
/// * `state_name` - NUL-terminated state name, with or without a `:` prefix.
///
/// # Returns
/// `true` when the suffixes match.
///
/// # Side effects
/// None; both helpers only read the strings.
///
/// # Safety
/// Both names must be valid NUL-terminated strings and the vtable slot must
/// return a valid string pointer.
///
/// # Confidence
/// medium - the flow and both string helpers are explicit; the state-name
/// role is inferred from the FireSnake state table.
pub unsafe fn s_f_state_id_da_en_fire_snake_is_same_name(object: usize, state_name: usize) -> bool {
    let mut suffix = state_name as u32;
    let colon = call2(STRRCHR, state_name as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = (colon + 1) as u32;
    }

    let own_name = call1(vmethod(object, 0, 0x20), object as u32) as usize;
    let own_colon = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, suffix) == 0
}

/// FireSnake registration callback for the twelve normal states.
///
/// Clears the registered state through `0x8015F800`, then - only for a
/// positive `mode` - runs the extra dispose call `0x802B9280`. The state
/// pointer is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a5ae30` at `0x80A5AE30` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ae30_FUN_80a5ae30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the guard, comma-evaluated call and `> 0` test are explicit.
pub unsafe fn fire_snake_state_dtor_80a5ae30(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// FireSnake `DieFall` registration callback.
///
/// Byte-for-byte the same flow as [`fire_snake_state_dtor_80a5ae30`]; the state table uses it on
/// the final `DieFall` entry.
///
/// # Original
/// - Ghidra: `FUN_80a5ae90` at `0x80A5AE90` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ae90_FUN_80a5ae90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the body is identical to [`fire_snake_state_dtor_80a5ae30`].
pub unsafe fn s_f_state_virtual_id_da_en_fire_snake_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Walks up to five `+0x30` child links while a vtable predicate returns zero.
///
/// Each step reads the child at `+0x30`, calls vtable slot `+0x0C` on it, and
/// stops when that predicate is non-zero. If five consecutive children fail,
/// the search recurses on the next child.
///
/// # Original
/// - Ghidra: `FUN_80a5afe0` at `0x80A5AFE0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5afe0_FUN_80a5afe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - first node of the chain.
///
/// # Returns
/// The last node whose child failed the predicate, or the recursive result.
///
/// # Side effects
/// Up to six virtual predicate calls per level.
///
/// # Safety
/// Every reachable child and its vtable must be valid.
///
/// # Confidence
/// medium - the five-step unrolling is explicit; the predicate's owner is
/// outside this lane.
pub unsafe fn s_f_state_virtual_id_da_en_fire_snake_super_id(node: usize) -> usize {
    let mut current = node;
    for _ in 0..4 {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        if call1(vmethod(child, 0, 0xC), child as u32) != 0 {
            return current;
        }
        current = child;
    }

    let child = AgOwnerChainNode::at(current as usize).owner() as usize;
    if call1(vmethod(child, 0, 0xC), child as u32) != 0 {
        return current;
    }
    platform::in_frame(crate::platform::rel(0x80A5_AFE0u32), || s_f_state_virtual_id_da_en_fire_snake_super_id(AgOwnerChainNode::at(current as usize).owner() as usize))
}

/// Allocates and constructs the `0x14E0`-byte `daEnFireSnake_c` actor.
///
/// `0x801628C0(0x14E0)`, the base constructor `0x80094E80`, then the class
/// vtable `0x80B46940` at `+0x60` and a chain of embedded sub-objects:
/// the model holders at `+0x524`/`+0x540`, the owner pair at `+0x560`, the
/// animation holder at `+0x5A0` (vtable `0x80B330E0`), the two interface
/// holders at `+0x5E8`/`+0x618` (`0x803295D8`/`0x80329548`/`0x80329578`),
/// the `8 x 0x29` node container at `+0x638`, the `+0x79C` interface
/// (`0x80317860`), the four `0x260`-byte chain elements at `+0x7B8`
/// (constructor [`fire_snake_construct_segment_80a57400`], destructor [`fire_snake_destroy_segment_80a574c0`]), the three
/// `0x80329958` holders at `+0x1158`/`+0x1280`/`+0x13A8`, and the
/// `0x80B46BC0` interface at `+0x14D0` whose `+0x14D4` word points back at
/// the actor.
///
/// # Original
/// - Ghidra: `FUN_80a57220` at `0x80A57220` (480 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57220_FUN_80a57220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair and never allocate or
///   register anything.
///
/// # Returns
/// The new actor, or `0` when the allocation failed. `mr r3,r29` before
/// `_restgpr_27` publishes the allocation; the export prints it as the exit
/// call's argument.
///
/// # Side effects
/// Allocates `0x14E0` bytes, initialises eleven holders, two containers and
/// three interface blocks, and writes a back-pointer at `+0x14D4`.
///
/// # Safety
/// The allocator, both container constructors and every holder initialiser
/// must be callable on fresh memory.
///
/// # Confidence
/// high - every size, vtable, offset and store value is literal.
pub unsafe fn da_en_fire_snake_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x14E0) as usize;
    let snake = DaEnFireSnake::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DaEnFireSnake::OFFSET_VPTR, crate::platform::rel(CLASS_VTABLE) as u32);

        call1(D_HEAP_ALLOCATOR_CT, snake.heap_allocator_addr());
        call1(D_HEAP_ALLOCATOR_CT, snake.heap_allocator_b_addr());
        platform::write_u32(snake.res_file_addr() as usize, 0);
        call1(MDL_CT, snake.model_addr());

        call1(FANM_CT, snake.anm_chr_addr());
        platform::write_u32(snake.anm_chr_addr() as usize, crate::platform::rel(FANM_VTABLE as u32));
        snake.set_idle_anm(0);
        platform::write_u32(snake.tex_pat_addr() as usize, ANM_VTABLE as u32);
        snake.set_unk_5e0(0);
        snake.set_unk_5e4(0);
        call1(M_ALLOCATOR_CT, snake.tex_pat_allocator().addr);
        platform::write_u32(snake.tex_pat_addr() as usize, ALLOC_VTABLE_A as u32);

        snake.set_unk_604(0);
        snake.set_head_anm(0);
        platform::write_u32(snake.tex_srt_addr() as usize, ANM_VTABLE as u32);
        snake.set_unk_610(0);
        snake.set_unk_614(0);
        call1(M_ALLOCATOR_CT, snake.tex_srt_allocator().addr);
        platform::write_u32(snake.tex_srt_addr() as usize, ALLOC_VTABLE_B as u32);
        snake.set_unk_634(0);

        // 8-element node array, element size 0x29 words.
        call5(
            CONSTRUCT_ARRAY,
            snake.pos_ring_addr(),
            crate::platform::rel(W106_FN_80A2FC30) as u32,
            crate::platform::rel(W106_FN_80A00240) as u32,
            8,
            0x29,
        );

        snake.set_unk_794(0);
        platform::write_u32(snake.unk_79c_addr() as usize, IFACE_79C_VTABLE as u32);
        snake.set_unk_7ac(f32::from_bits(platform::read_u32(crate::platform::rel(ZERO_F32))));
        snake.set_unk_7b0(0);
        snake.set_unk_7b4(0);

        // Four chain elements of 0x260 bytes.
        call5(
            CONSTRUCT_ARRAY,
            snake.chain_addr(),
            crate::platform::rel(W106_FN_80A57400) as u32,
            crate::platform::rel(W106_FN_80A574C0) as u32,
            0x260,
            4,
        );

        snake.set_unk_1150(1);
        call1(EFFECT_CT, snake.effect_1158_addr());
        platform::write_u32(snake.effect_1158_addr() as usize, EFFECT_VTABLE as u32);
        snake.set_unk_126c(0);
        snake.set_unk_1270(0);
        snake.set_unk_1274(0);
        snake.set_unk_1275(0);
        snake.set_unk_1278(0);
        snake.set_unk_127c(0);

        call1(EFFECT_CT, snake.effect_1280_addr());
        platform::write_u32(snake.effect_1280_addr() as usize, EFFECT_VTABLE as u32);
        snake.set_unk_1394(0);
        snake.set_unk_1398(0);
        snake.set_unk_139c(0);
        snake.set_unk_139d(0);
        snake.set_unk_13a0(0);
        snake.set_unk_13a4(0);

        call1(EFFECT_CT, snake.effect_13a8_addr());
        platform::write_u32(snake.effect_13a8_addr() as usize, EFFECT_VTABLE as u32);
        snake.set_unk_14bc(0);
        snake.set_unk_14c0(0);
        snake.set_unk_14c4(0);
        snake.set_unk_14c5(0);
        snake.set_unk_14c8(0);
        snake.set_unk_14cc(0);

        platform::write_u32(snake.unk_14d0_addr() as usize, crate::platform::rel(IFACE_14D0_VTABLE as u32));
        snake.set_self_ptr(actor as u32);
    }
    actor
}

/// Constructs one `0x260`-byte chain element of `daEnFireSnake_c`.
///
/// Clears the head word, initialises the owner at `+0x04`, the interface and
/// animation holders at `+0x44..+0x74`, then the `0x8008C200` block at
/// `+0x1AC`. Fields already zeroed by the allocation are still written
/// explicitly, matching the export.
///
/// # Original
/// - Ghidra: `FUN_80a57400` at `0x80A57400` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57400_FUN_80a57400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: fresh `0x260`-byte element block.
///
/// # Returns
/// `element`, unchanged, so the container can chain it.
///
/// # Side effects
/// Writes the head word, four holder blocks and one vtable.
///
/// # Safety
/// `element` must point at `0x260` writable bytes.
///
/// # Confidence
/// high - every store and offset is literal; the `undefined4*` word indices
/// are converted to byte offsets.
pub unsafe fn fire_snake_construct_segment_80a57400(element: usize) -> usize {
    let segment = FireSnakeSegment::at(element);
    platform::write_u32(element, 0);
    call1(MDL_CT, (element + 4) as u32);
    segment.set_unk_44(0);
    segment.set_unk_48(ANM_VTABLE as u32);
    segment.set_unk_4c(0);
    segment.set_unk_50(0);
    call1(M_ALLOCATOR_CT, segment.unk_54_addr());
    segment.set_unk_48(ALLOC_VTABLE_B as u32);
    segment.set_unk_70(0);

    call1(EFFECT_CT, (element + FireSnakeSegment::OFFSET_UNK_74) as u32);
    segment.set_unk_188(0);
    segment.set_unk_74(EFFECT_VTABLE as u32);
    segment.set_unk_18c(0);
    segment.set_unk_190(0);
    segment.set_unk_191(0);
    segment.set_unk_194(0);
    segment.set_unk_198(0);

    call1(D_CC_CT, segment.unk_1ac_addr());
    element
}

/// Destroys one `0x260`-byte chain element of `daEnFireSnake_c`.
///
/// Releases the `+0x1AC` block, then the interface holder at `+0x74` (vtable
/// `0x80329958` plus `0x8016D4B0`/`0x802D7B20`), the animation holder at
/// `+0x48` and the owner at `+0x04`. The mode test frees the storage last.
///
/// # Original
/// - Ghidra: `FUN_80a574c0` at `0x80A574C0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a574c0_FUN_80a574c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: element being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `element`, unchanged.
///
/// # Safety
/// `element` must be null or a live element of this container.
///
/// # Confidence
/// high - the teardown order and both mode tests are literal. The two
/// redundant non-null tests in the export are kept as comments.
pub unsafe fn fire_snake_destroy_segment_80a574c0(element: usize, mode: i32) -> usize {
    let segment = FireSnakeSegment::at(element);
    if element != 0 {
        call1(D_CC_RELEASE, segment.unk_1ac_addr());
        call2(D_CC_DT, segment.unk_1ac_addr(), 0xFFFF_FFFF);

        // observed: the export re-tests the address of `+0x74` twice; the
        // value is a fixed sub-object, so both guards always pass.
        segment.set_unk_74(EFFECT_VTABLE as u32);
        call1(LEVEL_EFFECT_CLEANUP, (element + FireSnakeSegment::OFFSET_UNK_74) as u32);
        call2(EFFECT_DT, (element + FireSnakeSegment::OFFSET_UNK_74) as u32, 0);

        call2(ANM_TEX_SRT_DT, (element + FireSnakeSegment::OFFSET_UNK_48) as u32, 0xFFFF_FFFF);
        call2(MDL_DT, (element + 4) as u32, 0xFFFF_FFFF);

        if mode > 0 {
            call1(DL, element as u32);
        }
    }
    element
}

/// Binds the `fire_snake` model, body node and body animation to one element.
///
/// Loads `g3d/fire_snake.brres`, looks up the node `fire_snake_body`, binds it
/// into the element holder at `+0x04` with size `0x224`, then looks up the
/// second animation record and binds it into the `+0x48` holder.
///
/// # Original
/// - Ghidra: `FUN_80a575c0` at `0x80A575C0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a575c0_FUN_80a575c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element receiving the model.
/// - `holder`: parent model holder (`+0x524` of the actor).
///
/// # Side effects
/// Opens the archive once per element, writes `+0x00`, `+0x04..`, `+0x44`
/// and the `+0x48` animation holder.
///
/// # Safety
/// The resource manager, the archive and both holders must be valid.
///
/// # Confidence
/// high - the two names, the archive path, the sizes and the bind order are
/// literal.
pub unsafe fn fire_snake_bind_body_model_and_anim_80a575c0(element: usize, holder: usize) {
    let segment = FireSnakeSegment::at(element);
    let resource = call3(
        D_RES_GET_RES,
        (platform::read_u32(RES_MGR_PTR) as usize + 4) as u32,
        crate::platform::rel(STR_FIRE_SNAKE) as u32,
        (crate::platform::rel(STR_FIRE_SNAKE_BRRES) + 2) as u32,
    );
    platform::write_u32(element, resource);

    let model = call2(
        RES_FILE_GET_RES_MDL,
        element as u32,
        crate::platform::rel(STR_FIRE_SNAKE_BODY) as u32,
    );
    let model_word = crate::platform::GuestLocal::new(model);
    call6(
        MDL_CREATE,
        (element + 4) as u32,
        model_word.as_ptr() as *const u32 as u32,
        holder as u32,
        0x224,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (element + 4) as u32);

    let animation = call2(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        element as u32,
        crate::platform::rel(STR_FIRE_SNAKE_BODY) as u32,
    );
    let animation_word = crate::platform::GuestLocal::new(animation);
    segment.set_unk_44(animation);
    call6(
        ANM_TEX_SRT_CREATE,
        (element + FireSnakeSegment::OFFSET_UNK_48) as u32,
        model_word.as_ptr() as *const u32 as u32,
        animation_word.as_ptr() as *const u32 as u32,
        holder as u32,
        0,
        1,
    );
}

/// Places one chain element behind the actor and seeds its timers.
///
/// Copies the actor position into `+0x1A0..+0x1A8` with a `0x80B2CFB8`-scaled
/// vertical step per element index (the export converts `index + 1` with the
/// `2^52` magic constant), copies three class defaults into `+0x250`, runs the
/// `+0x1AC` block and applies the `0x80B2CFBC` animation blend.
///
/// # Original
/// - Ghidra: `FUN_80a576a0` at `0x80A576A0` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a576a0_FUN_80a576a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element being placed.
/// - `owner`: the `daEnFireSnake_c` actor supplying the position.
/// - `index`: element index, `0..3`.
///
/// # Side effects
/// Writes `+0x19C`, `+0x25C`, `+0x1A0..+0x1A8`, `+0x250..+0x258` and the two
/// sub-objects at `+0x1AC`/`+0x48`.
///
/// # Safety
/// Both objects must be live and the `+0x1AC` block must be constructed.
///
/// # Confidence
/// medium - the stores are literal; the floating-point index conversion is
/// modelled as the equivalent `index + 1` value.
pub unsafe fn fire_snake_init_element_behind_owner_80a576a0(element: usize, owner: usize, index: i32) {
    let owner_body = DBaseActor::at(owner);
    let segment = FireSnakeSegment::at(element);
    segment.set_unk_19c(index);
    segment.set_unk_25c(owner as u32);

    segment.set_unk_1a0(owner_body.pos().x());
    segment.set_unk_1a4(owner_body.pos().y());
    segment.set_unk_1a8(owner_body.pos().z() - read_f32(crate::platform::rel(ELEM_Y_STEP_F32)) * ((index + 1) as f32));

    segment.set_unk_250(platform::read_u32(crate::platform::rel(ELEM_SCALE_X)));
    segment.set_unk_254(platform::read_u32(crate::platform::rel(ELEM_SCALE_Y)));
    segment.set_unk_258(platform::read_u32(crate::platform::rel(ELEM_SCALE_Z)));

    call3(
        D_CC_SET,
        segment.unk_1ac_addr(),
        owner as u32,
        crate::platform::rel(CC_DAT_CF30) as u32,
    );
    call1(D_CC_ENTRY, segment.unk_1ac_addr());

    call3(ANM_TEX_SRT_SET_PLAY_MODE, (element + FireSnakeSegment::OFFSET_UNK_48) as u32, 0, 0);
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(ONE_F32)) as f64,
        (element + 4) as u32,
        (element + FireSnakeSegment::OFFSET_UNK_48) as u32,
    );
}

/// Rebuilds the element matrix from its `+0x1A0` position.
///
/// Rotates the copied position with `0x80064AF0`, builds a matrix with
/// `0x801C0BD0`, commits it into the holder at `+0x04`, then applies the
/// `+0x250` scale vector and the pending transform.
///
/// # Original
/// - Ghidra: `FUN_80a57780` at `0x80A57780` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57780_FUN_80a57780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element whose matrix is rebuilt.
///
/// # Side effects
/// Writes the element matrix and the holder's committed transform.
///
/// # Safety
/// The holder at `+0x04` must be initialised; the matrix scratch is local.
///
/// # Confidence
/// high - the helper sequence and the three offsets are literal.
pub unsafe fn fire_snake_rebuild_element_matrix_80a57780(element: usize) {
    let segment = FireSnakeSegment::at(element);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = segment.unk_1a0().to_bits();
    position[1] = segment.unk_1a4().to_bits();
    position[2] = segment.unk_1a8().to_bits();

    call3(D_ACTOR_CHANGE_POS_ANGLE, position.as_mut_ptr() as u32, 0, 1);

    let mut matrix = crate::platform::GuestLocal::new( [0u8; 52]);
    call4_f64x3(
        PSMTX_TRANS,
        read_f32(position.as_ptr() as usize) as f64,
        read_f32(position.as_ptr() as usize + 4) as f64,
        read_f32(position.as_ptr() as usize + 8) as f64,
        matrix.as_mut_ptr() as u32,
    );

    call2(
        SCN_LEAF_SET_LOCAL_MTX,
        (element + 4) as u32,
        matrix.as_ptr() as u32,
    );
    call2(SCN_LEAF_SET_SCALE, (element + 4) as u32, (element + FireSnakeSegment::OFFSET_UNK_250) as u32);
    call2(SCN_LEAF_CALC, (element + 4) as u32, 0);
}

/// Emits the `Wm_en_firesnkspark02` effect at one element.
///
/// Reads the element's `+0x04` render matrix, looks up the node
/// `fire_snake_body_model`, converts its matrix into a 16-byte point and
/// forwards that point to the `+0x74` effect interface, slot `+0xA0`.
///
/// # Original
/// - Ghidra: `FUN_80a57810` at `0x80A57810` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57810_FUN_80a57810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element whose spark is emitted.
///
/// # Side effects
/// One model query, one matrix read and one six-argument virtual call.
///
/// # Safety
/// The holder, the effect interface and the model resource must be live.
///
/// # Confidence
/// medium - the call shape is literal; `0x8023B200`'s record type is not
/// printed by the export.
pub unsafe fn fire_snake_emit_spark02_at_element_80a57810(element: usize) {
    let resource = crate::platform::GuestLocal::new( call1(BMDL_GET_RES_MDL, (element + 4) as u32));
    let node = call2(
        RES_MDL_GET_RES_NODE,
        (resource.as_ptr() as *const u32) as u32,
        crate::platform::rel(STR_FIRE_SNAKE_BODY_MODEL) as u32,
    );
    let list_node = AgListNode::at(node as usize);
    let model = if node == 0 {
        0
    } else {
        list_node.next()
    };

    let mut matrix = crate::platform::GuestLocal::new( [0u8; 52]);
    let mut point = crate::platform::GuestLocal::new( [0u8; 16]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (element + 4) as u32,
        model,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_ptr() as u32,
        point.as_mut_ptr() as u32,
    );

    call6(
        vmethod(element + FireSnakeSegment::OFFSET_UNK_74, 0, 0xA0),
        (element + FireSnakeSegment::OFFSET_UNK_74) as u32,
        crate::platform::rel(STR_SPARK02) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
}

/// Forwards the element's `+0x04` owner to its `+0x14` virtual slot.
///
/// The export prints the indirect jump with no arguments, so the receiver is
/// inferred: `+0x04` holds the object whose first word is the vtable, exactly
/// as in [`fire_snake_destroy_segment_80a574c0`] and [`fire_snake_emit_spark02_at_element_80a57810`].
///
/// # Original
/// - Ghidra: `FUN_80a578b0` at `0x80A578B0` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a578b0_FUN_80a578b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element whose owner is notified.
///
/// # Side effects
/// Whatever the `+0x14` slot does.
///
/// # Safety
/// The owner and its vtable must be live.
///
/// # Confidence
/// low - the jump is literal; the slot's arguments are not printed.
pub unsafe fn fire_snake_call_element_vslot14_80a578b0(element: usize) {
    call1(
        vmethod(element + 4, 0, 0x14),
        (element + 4) as u32,
    );
}

/// Spawn initialiser of `daEnFireSnake_c`.
///
/// Runs the model binders via [`fire_snake_bind_head_and_chain_models_80a57b50`], attaches the `+0x14D0`
/// interface, copies the spawn facing into `+0x348`, seeds six class defaults,
/// builds the `+0x148`/`+0x1EC`/`+0x60C` sub-objects, fills the 41-sample
/// position ring at `+0x638` with the spawn position, places the four chain
/// elements and finally switches to the state record selected by bit 0 of the
/// spawn word (`+0x04`).
///
/// # Original
/// - Ghidra: `FUN_80a578c0` at `0x80A578C0` (648 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a578c0_FUN_80a578c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair.
///
/// # Arguments
/// * `actor` - the live `daEnFireSnake_c` object (`r3`, `mr r27,r3`).
///
/// # Returns
/// `1`, the value `li r3,1` leaves before `_restgpr_27`; the export prints it
/// as the exit call's argument.
///
/// # Side effects
/// Writes the facing byte, twelve sub-object words, the 0x148-byte ring, all
/// four chain elements, and switches state through the `+0xD4` slot.
///
/// # Safety
/// The actor and every sub-object created by [`da_en_fire_snake_c_class_init`] must be live.
///
/// # Confidence
/// medium - every store is literal; the receiver of `0x80A57B50` is the
/// incoming `r3`.
pub unsafe fn da_en_fire_snake_create_80a578c0(actor: usize) -> u32 {
    let snake = DaEnFireSnake::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    platform::in_frame(crate::platform::rel(0x80A5_7B50u32), || fire_snake_bind_head_and_chain_models_80a57b50(actor));
    call2(
        MDL_SET_CALLBACK,
        snake.model_addr(),
        snake.unk_14d0_addr(),
    );
    act.set_facing(call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8);

    body.scale().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DEFAULT_SCALE_X))));
    body.scale().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DEFAULT_SCALE_Y))));
    body.scale().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DEFAULT_SCALE_Z))));

    call3(
        D_CC_SET,
        act.cc().addr,
        actor as u32,
        crate::platform::rel(CC_DAT_CF0C) as u32,
    );
    call1(D_CC_ENTRY, act.cc().addr);
    call5(
        D_BC_SET,
        act.bc().addr,
        actor as u32,
        crate::platform::rel(BC_SENSOR_CF54) as u32,
        crate::platform::rel(BC_SENSOR_CF60) as u32,
        crate::platform::rel(BC_SENSOR_CF6C) as u32,
    );
    body.set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(GRAVITY_F32))));

    call3(ANM_TEX_SRT_SET_PLAY_MODE, snake.tex_srt_addr(), 0, 0);
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(ONE_F32)) as f64,
        snake.model_addr(),
        snake.tex_srt_addr(),
    );

    let seed = platform::read_u32(crate::platform::rel(SEED_F32));
    let x = read_f32(crate::platform::rel(RANGE_X_F32)) + read_f32(SPAWN_OFFSET_X_F32);
    let y = read_f32(crate::platform::rel(SPAWN_Y_BASE_F32)) + read_f32(SPAWN_OFFSET_Y_F32);
    act.visible_offset().set_x(f32::from_bits(seed));
    act.visible_offset().set_y(f32::from_bits(seed));
    act.visible_size().set_x(f32::from_bits(seed));
    act.visible_size().set_y(f32::from_bits(seed));
    act.set_unk_338(x);
    act.set_unk_33c(x);
    act.set_unk_340(y);
    act.set_unk_344(y);

    // observed: five unrolled blocks of eight position pairs fill
    // +0x638..+0x777, then one final pair at +0x778.
    let px = body.pos().x().to_bits();
    let py = body.pos().y().to_bits();
    let mut block = 0;
    while block < 5 {
        let mut pair = 0;
        while pair < 8 {
            let offset = block * 0x40 + pair * 8;
            platform::write_u32(snake.pos_ring_addr() as usize + offset, px);
            platform::write_u32(snake.pos_ring_addr() as usize + 4 + offset, py);
            pair += 1;
        }
        block += 1;
    }
    snake.set_unk_778(px);
    snake.set_unk_77c(py);

    let mut index = 0;
    while index < 4 {
        platform::in_frame(crate::platform::rel(0x80A5_76A0u32), || fire_snake_init_element_behind_owner_80a576a0(snake.chain_addr() as usize + index * 0x260, actor, index as i32));
        index += 1;
    }

    let zero = platform::read_u32(crate::platform::rel(ZERO_F32));
    let tail = platform::read_u32(crate::platform::rel(TWO_F32));
    act.visible_offset().set_x(f32::from_bits(zero));
    act.visible_offset().set_y(f32::from_bits(tail));
    body.center_offset().set_x(f32::from_bits(zero));
    body.center_offset().set_y(f32::from_bits(tail));
    body.center_offset().set_z(f32::from_bits(zero));
    act.set_unk_36d(4);
    snake.set_unk_1138(0xFFFF_FFFF);
    snake.set_unk_113c(0xFFFF_FFFF);
    snake.set_unk_1140(0xFFFF_FFFF);

    platform::in_frame(crate::platform::rel(0x80A5_8960u32), || fire_snake_seed_countdown_80a58960(actor));

    // the `changeState` slot's table is read before the parameter test.
    let vtable = platform::read_u32(actor + DaEnFireSnake::OFFSET_VPTR) as usize;
    let state = if (fbase.params() & 1) == 1 {
        crate::platform::rel(DATA_80B71948)
    } else {
        crate::platform::rel(DATA_80B71748)
    };
    call2(
        platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
        actor as u32,
        state as u32,
    );
    1
}

/// Binds the `fire_snake` model, its head node, three animations and the four
/// chain elements of `daEnFireSnake_c`.
///
/// Resets the `+0x524` render block, loads `g3d/fire_snake.brres`, binds the
/// `fire_snake_head` node (size `0x237`), the `R_jump_st` animation pair, the
/// second head node and the `0x80B468C4` animation, links them through
/// `0x80166BD0`, applies the `0x80B2CF08` blend twice, binds all four elements
/// and finally refreshes the `+0x540` interface.
///
/// # Original
/// - Ghidra: `FUN_80a57b50` at `0x80A57B50` (472 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57b50_FUN_80a57b50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance being bound.
///
/// # Side effects
/// Opens the archive, writes `+0x55C`, `+0x560`, `+0x5A0`, `+0x5D8`,
/// `+0x5DC`, `+0x608` and `+0x60C`, and binds four elements.
///
/// # Safety
/// The render block and every holder must be initialised; the archive and the
/// named nodes must exist in the resource manager.
///
/// # Confidence
/// high - the names, the sizes and the bind order are literal.
pub unsafe fn fire_snake_bind_head_and_chain_models_80a57b50(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        snake.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(HEAP_PTR_PTR as usize),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        (platform::read_u32(RES_MGR_PTR) as usize + 4) as u32,
        crate::platform::rel(STR_FIRE_SNAKE) as u32,
        (crate::platform::rel(STR_FIRE_SNAKE_BRRES) + 2) as u32,
    );
    platform::write_u32(snake.res_file_addr() as usize, resource);

    let head = call2(
        RES_FILE_GET_RES_MDL,
        snake.res_file_addr(),
        crate::platform::rel(STR_FIRE_SNAKE_HEAD) as u32,
    );
    let head_word = crate::platform::GuestLocal::new(head);
    call6(
        MDL_CREATE,
        snake.model_addr(),
        head_word.as_ptr() as *const u32 as u32,
        snake.heap_allocator_addr(),
        0x237,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, snake.model_addr());

    let jump = call2(
        RES_FILE_GET_RES_ANM_CHR,
        snake.res_file_addr(),
        crate::platform::rel(STR_R_JUMP_ST) as u32,
    );
    let jump_word = crate::platform::GuestLocal::new(jump);
    call5(
        ANM_CHR_CREATE,
        snake.anm_chr_addr(),
        head_word.as_ptr() as *const u32 as u32,
        jump_word.as_ptr() as *const u32 as u32,
        snake.heap_allocator_addr(),
        0,
    );

    let head_node = call2(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        snake.res_file_addr(),
        crate::platform::rel(STR_FIRE_SNAKE_HEAD) as u32,
    );
    let head_node_word = crate::platform::GuestLocal::new(head_node);
    snake.set_head_anm(head_node);
    call6(
        ANM_TEX_SRT_CREATE,
        snake.tex_srt_addr(),
        head_word.as_ptr() as *const u32 as u32,
        head_node_word.as_ptr() as *const u32 as u32,
        snake.heap_allocator_addr(),
        0,
        1,
    );

    let idle = call2(
        RES_FILE_GET_RES_ANM_TEX_PAT,
        snake.res_file_addr(),
        crate::platform::rel(STR_EYE) as u32,
    );
    let idle_word = crate::platform::GuestLocal::new(idle);
    snake.set_idle_anm(idle);
    call6(
        ANM_TEX_PAT_CREATE,
        snake.tex_pat_addr(),
        head_word.as_ptr() as *const u32 as u32,
        idle_word.as_ptr() as *const u32 as u32,
        snake.heap_allocator_addr(),
        0,
        1,
    );

    call5(
        ANM_TEX_PAT_SET_ANM,
        snake.tex_pat_addr(),
        snake.model_addr(),
        (actor + DaEnFireSnake::OFFSET_IDLE_ANM) as u32,
        0,
        1,
    );

    call2(
        vmethod(snake.model_addr() as usize, 0, 0x18),
        snake.model_addr(),
        snake.tex_pat_addr(),
    );
    let blend = read_f32(crate::platform::rel(ZERO_F32)) as f64;
    call3_f64(ANM_TEX_PAT_SET_FRAME, blend, snake.tex_pat_addr(), 0);
    call3_f64(ANM_TEX_PAT_SET_RATE, blend, snake.tex_pat_addr(), 0);

    let mut index = 0;
    while index < 4 {
        platform::in_frame(crate::platform::rel(0x80A5_75C0u32), || fire_snake_bind_body_model_and_anim_80a575c0(snake.chain_addr() as usize + index * 0x260, snake.heap_allocator_addr() as usize));
        index += 1;
    }

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, snake.heap_allocator_addr());
    fire_snake_dispatch_unk79c_vslot8_80a57d30(actor, snake.heap_allocator_b_addr() as usize);
}

/// Dispatches the `+0x79C` interface slot `+0x08` with `(this, arg, 2)`.
///
/// # Original
/// - Ghidra: `FUN_80a57d30` at `0x80A57D30` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57d30_FUN_80a57d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
/// - `arg`: opaque word forwarded unchanged.
///
/// # Side effects
/// Whatever the interface slot does.
///
/// # Safety
/// The interface at `+0x79C` and its vtable must be live.
///
/// # Confidence
/// medium - the three arguments are printed; the callee is only an address.
pub unsafe fn fire_snake_dispatch_unk79c_vslot8_80a57d30(actor: usize, arg: usize) {
    let snake = DaEnFireSnake::at(actor);
    let vtable = platform::read_u32(snake.unk_79c_addr() as usize) as usize;
    call3(
        platform::read_u32(vtable + 8) as usize,
        snake.unk_79c_addr(),
        arg as u32,
        2,
    );
}

/// Rebuilds the actor matrix and every element matrix in one step.
///
/// # Original
/// - Ghidra: `FUN_80a57f60` at `0x80A57F60` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57f60_FUN_80a57f60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Everything [`fire_snake_rebuild_body_matrix_and_elements_80a57fa0`] and [`fire_snake_emit_spark01_and_element_sparks_80a580b0`] do.
///
/// # Safety
/// The actor and its holders must be live.
///
/// # Confidence
/// medium - both calls are literal; the export drops the argument on the
/// first one, which is restored from `r3`.
pub unsafe fn da_en_fire_snake_final_update(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A5_7FA0u32), || fire_snake_rebuild_body_matrix_and_elements_80a57fa0(actor));
    platform::in_frame(crate::platform::rel(0x80A5_80B0u32), || fire_snake_emit_spark01_and_element_sparks_80a580b0(actor));
}

/// Builds the actor matrix and rebuilds the four element matrices.
///
/// Copies the `+0xAC` position, rotates it with the three `+0x100` angles,
/// builds the matrix at `+0x7C`, writes the three angles back with
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, commits the matrix into the
/// `+0x560` holder and walks the four elements.
///
/// # Original
/// - Ghidra: `FUN_80a57fa0` at `0x80A57FA0` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57fa0_FUN_80a57fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Writes the `+0x7C` matrix and the `+0x560` holder transform.
///
/// # Safety
/// The holder and each element must be initialised.
///
/// # Confidence
/// medium - the call order is literal; the export passes the angle triple by
/// address, so the values are kept in a local buffer.
pub unsafe fn fire_snake_rebuild_body_matrix_and_elements_80a57fa0(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = body.pos().x().to_bits();
    position[1] = body.pos().y().to_bits();
    position[2] = body.pos().z().to_bits();

    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[0] = body.angle().x() as u16;
    angles[1] = body.angle().y() as u16;
    angles[2] = body.angle().z() as u16;

    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    call4_f64x3(
        PSMTX_TRANS,
        read_f32(position.as_ptr() as usize) as f64,
        read_f32(position.as_ptr() as usize + 4) as f64,
        read_f32(position.as_ptr() as usize + 8) as f64,
        body.matrix_addr(),
    );

    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        (angles.as_ptr().add(1) as *const u16) as u32,
    );
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        (angles.as_ptr().add(0) as *const u16) as u32,
    );
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        (angles.as_ptr().add(2) as *const u16) as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, snake.model_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, snake.model_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, snake.model_addr(), 0);

    let mut index = 0;
    while index < 4 {
        platform::in_frame(crate::platform::rel(0x80A5_7780u32), || fire_snake_rebuild_element_matrix_80a57780(snake.chain_addr() as usize + index * 0x260));
        index += 1;
    }
}

/// Emits the `Wm_en_firesnkspark01` effect and the per-element sparks.
///
/// Reads the `skl_root` node matrix of the `+0x560` holder, converts it into a
/// 16-byte point, queries the `+0x394` interface for the `0x80B71848` flag and
/// forwards the point plus a three-word colour block to the `+0x13A8` effect
/// interface. Then emits one spark per chain element.
///
/// # Original
/// - Ghidra: `FUN_80a580b0` at `0x80A580B0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a580b0_FUN_80a580b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Two virtual queries and five effect spawns.
///
/// # Safety
/// The interface at `+0x394`, the effect interface at `+0x13A8` and every
/// chain element must be live.
///
/// # Confidence
/// medium - the call shapes and strings are literal; the meaning of the
/// `0x80B71848` flag is not printed. Both branches write the same colour
/// words, so the test is kept only to preserve the query.
pub unsafe fn fire_snake_emit_spark01_and_element_sparks_80a580b0(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let multi = DActorMultiState::at(actor);
    let resource = crate::platform::GuestLocal::new( call1(BMDL_GET_RES_MDL, snake.model_addr()));
    let node = call2(
        RES_MDL_GET_RES_NODE,
        (resource.as_ptr() as *const u32) as u32,
        crate::platform::rel(STR_SKL_ROOT) as u32,
    );
    let list_node = AgListNode::at(node as usize);
    let root = if node == 0 {
        0
    } else {
        list_node.next()
    };

    let mut matrix = crate::platform::GuestLocal::new( [0u8; 52]);
    let mut point = crate::platform::GuestLocal::new( [0u8; 16]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        snake.model_addr(),
        root,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_ptr() as u32,
        point.as_mut_ptr() as u32,
    );

    let mut colour = crate::platform::GuestLocal::new( [0u32; 3]);
    colour[0] = platform::read_u32(crate::platform::rel(ONE_F32));
    colour[1] = platform::read_u32(crate::platform::rel(ONE_F32));
    colour[2] = platform::read_u32(crate::platform::rel(ONE_F32));

    let queried = call1(
        platform::read_u32(platform::read_u32(multi.state_mgr_addr() as usize) as usize + 0x28) as usize,
        multi.state_mgr_addr(),
    ) as usize;
    let flag = call2(
        platform::read_u32(platform::read_u32(queried) as usize + 0x14) as usize,
        queried as u32,
        crate::platform::rel(STATE_ID_LARGEWAIT) as u32,
    );
    if flag != 0 {
        // observed: the export rewrites the same three colour words here.
        colour[0] = platform::read_u32(crate::platform::rel(ONE_F32));
        colour[1] = platform::read_u32(crate::platform::rel(ONE_F32));
        colour[2] = platform::read_u32(crate::platform::rel(ONE_F32));
    }

    call6(
        vmethod(snake.effect_13a8_addr() as usize, 0, 0xA0),
        snake.effect_13a8_addr(),
        crate::platform::rel(STR_SPARK01) as u32,
        0,
        point.as_ptr() as u32,
        0,
        colour.as_ptr() as u32,
    );

    let mut index = 0;
    while index < 4 {
        platform::in_frame(crate::platform::rel(0x80A5_7810u32), || fire_snake_emit_spark02_at_element_80a57810(snake.chain_addr() as usize + index * 0x260));
        index += 1;
    }
}

/// Steps the head bob and pushes the `+0x79C` interface.
///
/// Derives the rise from the `+0xE0` rate, clamps the scaled value against
/// `0x80B2CFE4 * 0x80B716E4`, writes the `+0x7A0..+0x7AC` sample and updates
/// the interface.
///
/// # Original
/// - Ghidra: `FUN_80a581e0` at `0x80A581E0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a581e0_FUN_80a581e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Writes `+0x7A0`, `+0x7A4`, `+0x7A8`, `+0x7AC` and calls the `+0x0C` slot
/// of the `+0x79C` interface.
///
/// # Safety
/// The interface at `+0x79C` must be live.
///
/// # Confidence
/// medium - the arithmetic is literal; the slot's arguments are not printed.
pub unsafe fn fire_snake_update_unk79c_position_and_size_80a581e0(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let body = DBaseActor::at(actor);
    let rate = body.scale().y();
    let rise = read_f32(crate::platform::rel(FOUR_F32)) * rate;
    let base = read_f32(crate::platform::rel(DEFAULT_SCALE_Y));
    let mut scale = base + read_f32(crate::platform::rel(HEAD_BOB_RATE_F32)) * (rate - base);
    let floor = read_f32(crate::platform::rel(HEAD_BOB_FLOOR_F32)) * base;
    if scale < floor {
        scale = floor;
    }
    scale *= read_f32(crate::platform::rel(HEAD_BOB_MUL_F32));

    snake.set_unk_7a0(body.pos().x().to_bits());
    snake.set_unk_7a4(body.pos().y() + rise);
    snake.set_unk_7a8(body.pos().z().to_bits());
    snake.set_unk_7ac(scale);

    call1(
        vmethod(snake.unk_79c_addr() as usize, 0, 0xC),
        snake.unk_79c_addr(),
    );
}

/// Resets the head holder and the four element holders.
///
/// # Original
/// - Ghidra: `FUN_80a58290` at `0x80A58290` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58290_FUN_80a58290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Five virtual `+0x14` calls.
///
/// # Safety
/// Every holder and its vtable must be live.
///
/// # Confidence
/// medium - the loop bound and both offsets are literal; the slot's receiver
/// is inferred.
pub unsafe fn fire_snake_call_vslot14_on_head_and_element_anims_80a58290(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    call1(
        vmethod(snake.tex_srt_addr() as usize, 0, 0x14),
        snake.tex_srt_addr(),
    );

    let mut index = 0;
    while index < 4 {
        let element = snake.chain_addr() as usize + index * 0x260;
        call1(
            vmethod(element + FireSnakeSegment::OFFSET_UNK_48, 0, 0x14),
            (element + FireSnakeSegment::OFFSET_UNK_48) as u32,
        );
        index += 1;
    }
}

/// Releases the `+0x148` block and the four element blocks.
///
/// # Original
/// - Ghidra: `FUN_80a58300` at `0x80A58300` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58300_FUN_80a58300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Five `0x8008C380` releases.
///
/// # Safety
/// Each block must be a constructed `0x8008C2C0`-family object.
///
/// # Confidence
/// high - the offsets and the loop bound are literal.
pub unsafe fn fire_snake_release_cc_blocks_80a58300(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let act = DActor::at(actor);
    call1(D_CC_RELEASE, act.cc().addr);
    let mut index = 0;
    while index < 4 {
        call1(
            D_CC_RELEASE,
            (snake.chain_addr() as usize + index * 0x260 + 0x1AC) as u32,
        );
        index += 1;
    }
}

/// Shifts the 41-sample position ring at `+0x638..+0x77C` by one sample.
///
/// The export copies five `0x40`-byte blocks in descending word order; that is
/// exactly a 0x140-byte downward copy, after which the newest x/y pair is
/// written at `+0x638`/`+0x63C`.
///
/// # Original
/// - Ghidra: `FUN_80a58360` at `0x80A58360` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58360_FUN_80a58360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Rewrites `+0x638..+0x77F`.
///
/// # Safety
/// The ring must be writable and the position readable.
///
/// # Confidence
/// high - the five-block shape reduces exactly to the descending 0x140-byte
/// copy implemented here.
pub unsafe fn fire_snake_shift_pos_ring_80a58360(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let body = DBaseActor::at(actor);
    let mut offset = 0x140usize;
    while offset > 0 {
        offset -= 4;
        let src = snake.pos_ring_addr() as usize + offset;
        let dst = snake.pos_ring_addr() as usize + 8 + offset;
        platform::write_u32(dst, platform::read_u32(src));
    }
    platform::write_u32(snake.pos_ring_addr() as usize, body.pos().x().to_bits());
    platform::write_u32(snake.pos_ring_addr() as usize + 4, body.pos().y().to_bits());
}

/// Copies the ring samples into the four chain elements.
///
/// For each of the two element pairs, the sample at ring slot `2i+1` seeds the
/// element's `+0x1A0` position and the sample at `2i+2` seeds the second node
/// at `+0x400`; when `+0x390` is clear the deltas against the owners at
/// `+0x25C`/`+0x4BC` are recomputed.
///
/// # Original
/// - Ghidra: `FUN_80a58410` at `0x80A58410` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58410_FUN_80a58410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Writes `+0x1A0`/`+0x1A4`, `+0x400`/`+0x404` and, conditionally,
/// `+0x1C8`/`+0x1CC` and `+0x428`/`+0x42C` of both elements.
///
/// # Safety
/// The ring, the four elements and the owner pointers must be live.
///
/// # Confidence
/// high - the two unrolled pairs and every offset are literal.
pub unsafe fn fire_snake_copy_ring_samples_to_elements_80a58410(actor: usize) {
    let act = DActor::at(actor);
    let mut pair = 0;
    while pair < 2 {
        let element = actor + crate::game::layouts::DaEnFireSnake::OFFSET_CHAIN + pair * 0x4C0;
        let segment = FireSnakeSegment::at(element as usize);

        let first = actor + (pair * 2 + 1) * 0x40;
        let first_obj = FireSnakeFirst::at(first as usize);
        segment.set_unk_1a0(f32::from_bits(platform::read_u32(first + DaEnFireSnake::OFFSET_POS_RING)));
        segment.set_unk_1a4(f32::from_bits(first_obj.unk_63c()));
        if !act.unk_390() {
            let owner = segment.unk_25c() as usize;
            segment.set_unk_1c8(segment.unk_1a0() - DBaseActor::at(owner as usize).pos().x());
            segment.set_unk_1cc(segment.unk_1a4() - DBaseActor::at(owner as usize).pos().y());
        }

        let second = actor + (pair * 2 + 2) * 0x40;
        let second_obj = FireSnakeSecond::at(second as usize);
        segment.set_unk_400(f32::from_bits(platform::read_u32(second + DaEnFireSnake::OFFSET_POS_RING)));
        segment.set_unk_404(f32::from_bits(second_obj.unk_63c()));
        if !act.unk_390() {
            let owner = segment.unk_4bc() as usize;
            segment.set_unk_428(segment.unk_400() - DBaseActor::at(owner as usize).pos().x());
            segment.set_unk_42c(segment.unk_404() - DBaseActor::at(owner as usize).pos().y());
        }

        pair += 1;
    }
}

/// Seeds the `+0x1154` countdown from the `0x800B2EE0(2)` timer plus three.
///
/// # Original
/// - Ghidra: `FUN_80a58960` at `0x80A58960` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58960_FUN_80a58960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Returns
/// Nothing; the value is stored.
///
/// # Side effects
/// Writes `+0x1154`.
///
/// # Safety
/// The actor must be live and the timer helper callable.
///
/// # Confidence
/// high - the single call, the constant and the store are literal.
pub unsafe fn fire_snake_seed_countdown_80a58960(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let timer = call1(D_GAME_COM_RND_INT, 2) as i32;
    snake.set_unk_1154(timer + 3);
}

/// Reports whether the `0x800B2EE0(3)` timer has expired.
///
/// # Original
/// - Ghidra: `FUN_80a585d0` at `0x80A585D0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a585d0_FUN_80a585d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `_actor`: unused in the export; the timer id is the literal `3`.
///
/// # Returns
/// `true` when the timer value is zero.
///
/// # Side effects
/// None.
///
/// # Safety
/// The timer helper must be callable.
///
/// # Confidence
/// high - the single call and the `== 0` test are literal.
pub unsafe fn roll_one_in_three_80a585d0(_actor: usize) -> bool {
    call1(D_GAME_COM_RND_INT, 3) == 0
}

/// Writes the four-word scale/velocity quad at `+0x164..+0x170`.
///
/// `+0x168` and `+0x170` become `6.0 * +0xE0`, `+0x16C` becomes
/// `4.0 * +0xDC`, and `+0x164` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a58610` at `0x80A58610` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58610_FUN_80a58610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Writes `+0x164`, `+0x168`, `+0x16C` and `+0x170`.
///
/// # Safety
/// The four words must be writable.
///
/// # Confidence
/// high - the two products and the four stores are literal.
pub unsafe fn fire_snake_set_cc_offset_and_size_from_scale_80a58610(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let y = read_f32(crate::platform::rel(SIX_F32)) * body.scale().y();
    let z = read_f32(crate::platform::rel(FOUR_F32)) * body.scale().x();

    act.cc().set_unk_1c(f32::from_bits(platform::read_u32(crate::platform::rel(ZERO_F32))));
    act.cc().set_unk_20(y);
    act.cc().set_unk_24(z);
    act.cc().set_unk_28(y);
}

/// Enters the fire-snake ice state: emits the ice effects, plays sound
/// `0x1B7`, sets `+0x390` and tells the actor to release.
///
/// # Original
/// - Ghidra: `FUN_80a58800` at `0x80A58800` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58800_FUN_80a58800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Spawns the ice-hit effects, plays a sound, writes `+0x390` and calls
/// `0x80064D10(actor, 1)`.
///
/// # Safety
/// The actor, its effect holders and the sound manager must be valid.
///
/// # Confidence
/// high - the effect binder call, the sound id and both stores are literal.
pub unsafe fn fire_snake_delete_with_ice_hit_effects_80a58800(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    platform::in_frame(crate::platform::rel(0x80A5_8870u32), || fire_snake_emit_ice_hit_effects_80a58870(actor));

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(DAT_80429D5C),
        0x1B7,
        position.as_ptr() as u32,
        0,
    );
    act.set_unk_390(true);
    call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
}

/// Emits the head and body ice-hit effects of `daEnFireSnake_c`.
///
/// Two head effects are raised at `+0xAC` through the holder at `+0x1158`,
/// then the four `0x260`-byte body elements at `+0x7B8` each raise the
/// `icehit_b`/`icehitsmk_b` pair at element `+0x1A0`.
///
/// # Original
/// - Ghidra: `FUN_80a58870` at `0x80A58870` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58870_FUN_80a58870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Spawns ten effects in total (two head, eight body).
///
/// # Safety
/// The `+0x1158` holder and the four body elements must be live.
///
/// # Confidence
/// high - the holder slot, the four-iteration loop and every name are literal.
pub unsafe fn fire_snake_emit_ice_hit_effects_80a58870(actor: usize) {
    let snake = DaEnFireSnake::at(actor);
    let body = DBaseActor::at(actor);
    let holder = snake.effect_1158_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    let emit = platform::read_u32(vtable + 0xA0) as usize;
    call6(
        emit,
        holder as u32,
        crate::platform::rel(STR_WM_EN_FIRESNK_ICEHIT_H) as u32,
        0,
        body.pos().addr,
        0,
        0,
    );
    call6(
        emit,
        holder as u32,
        crate::platform::rel(STR_WM_EN_FIRESNK_ICEHITSMK_H) as u32,
        0,
        body.pos().addr,
        0,
        0,
    );

    let mut element = snake.chain_addr() as usize;
    let mut index = 0;
    while index < 4 {
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(STR_WM_EN_FIRESNK_ICEHIT_B) as u32,
            0,
            (element + FireSnakeSegment::OFFSET_UNK_1A0) as u32,
            0,
            0,
        );
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(STR_WM_EN_FIRESNK_ICEHITSMK_B) as u32,
            0,
            (element + FireSnakeSegment::OFFSET_UNK_1A0) as u32,
            0,
            0,
        );
        element += 0x260;
        index += 1;
    }
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5b180` at `0x80A5B180` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b180_FUN_80a5b180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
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
pub unsafe fn s_f_state_id_da_en_fire_snake_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5b1b0` at `0x80A5B1B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b1b0_FUN_80a5b1b0.c`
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
pub unsafe fn s_f_state_id_da_en_fire_snake_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 129c.2 `0x80A5AEF0` constant producer ----------------------------------

/// Returns the `0x80357BF4` class descriptor word.
///
/// # Original
/// - Ghidra: `FUN_80a5aef0` at `0x80A5AEF0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5aef0_FUN_80a5aef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The literal pointer `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body only materialises an immediate.
///
/// # Confidence
/// high - `lis 0x8035` + `addi 0x7BF4` are the only two instructions.
pub unsafe fn return_data_80357bf4_80a5aef0() -> u32 {
    0x8035_7BF4
}

// --- 129c.3 `0x80A589A0` four-player distance test --------------------------

/// Reports whether any player is closer than `96.0` on the x axis.
///
/// The four-player loop skips null slots and stops on the first
/// `|player.x - this.x| < 96.0`; it returns `0` when every slot is null or
/// farther away.
///
/// # Original
/// - Ghidra: `FUN_80a589a0` at `0x80A589A0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a589a0_FUN_80a589a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0xAC` x is the reference.
///
/// # Returns
/// `1` when a player is within the `96.0` band, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x8005F900` and the player actors must be live.
///
/// # Confidence
/// high - the loop bound, the `96.0` word and the strict comparison are
/// literal; this resolves the "GQR-damaged" note in `da_en_fire_snake_execute_state_hide`.
pub unsafe fn fire_snake_is_player_within_x96_80a589a0(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let limit = read_f32(crate::platform::rel(RANGE_X_F32));
    let x = body.pos().x();
    for i in 0..4 {
        let player = call1(DA_PY_MNG_GET_PLAYER, i as u32) as usize;
        let player_body = DBaseActor::at(player as usize);
        if player != 0 && (player_body.pos().x() - x).abs() < limit {
            return 1;
        }
    }
    0
}

// --- 129c.5 `0x80A584E0` `+0x780` facing step -------------------------------

/// Turns the actor's `+0x780` facing pair toward the target from
/// `0x80064740`.
///
/// The target vector is either the returned point or `(0,0)` when the query
/// fails. Its `atan2(y, x)` becomes the angle, and the halo writes
/// `+0x782 = (s16)(4544.0*cos)` and `+0x780 = (s16)(-4544.0*sin)`; `+0x784`
/// is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a584e0` at `0x80A584E0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a584e0_FUN_80a584e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose three facing words at `+0x780..0x784` are set.
///
/// # Side effects
/// Writes the three facing words.
///
/// # Safety
/// `0x80064740` and `0x801611C0` must be live.
///
/// # Confidence
/// medium - the call order and both scaled stores are literal; the
/// `4544.0` radius is a read value whose role is inferred from the
/// `+0x780` pair.
pub unsafe fn fire_snake_aim_halo_at_player_80a584e0(this: usize) {
    let snake = DaEnFireSnake::at(this);
    let mut target = crate::platform::GuestLocal::new( [0u32; 2]);
    let found = call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, target.as_mut_ptr() as u32);
    if found == 0 {
        let zero = read_f32(crate::platform::rel(ZERO_F32));
        write_f32(target.as_mut_ptr() as usize, zero);
        write_f32(target.as_mut_ptr() as usize + 4, zero);
    }

    let yaw = call2_f64_f64(
        C_M_ATAN2S,
        f32::from_bits(target[1]) as f64,
        f32::from_bits(target[0]) as f64,
    ) as i16;
    let phase = (yaw as u16) as f32 * read_f32(crate::platform::rel(ANGLE_TO_PHASE_F32));
    let sine = w147_sin16(phase);
    let cosine = w147_cos16(phase);

    snake.set_unk_784(0);
    snake.set_unk_782((read_f32(crate::platform::rel(HALO_RADIUS_F32)) * cosine) as i32 as i16);
    snake.set_unk_780((read_f32(crate::platform::rel(HALO_RADIUS_NEG_F32)) * sine) as i32 as i16);
}

/// State `SmallMoveEd`, entry: tail call of `0x80A59890`.
///
/// # Original
/// - Address: `0x80A59EE0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_fire_snake_initialize_state_small_move_ed(this: usize) {
    da_en_fire_snake_initialize_state_move_ed(this);
}
