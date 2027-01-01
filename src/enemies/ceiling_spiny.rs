//! `daEnSakasaTogezo_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DActor, DBaseActor, DaEnSakasaTogezo, FBase, SakasaManager};

/// daEnSakasaTogezo_c Sakasa_Walk state record (states.txt).
const STATE_SAKASA_WALK: usize = 0x80B7_7CB0;
/// daEnSakasaTogezo_c Sakasa_Turn state record (states.txt).
const STATE_SAKASA_TURN: usize = 0x80B7_7CF0;
/// Clip name bound to the clip holder when entering the upside-down walk (da_en_sakasa_togezo_initialize_state_sakasa_walk).
const CLIP_NAME: usize = 0x80B6_47F4;
/// u16 angle.y per facing side (da_en_sakasa_togezo_initialize_state_sakasa_walk).
const ANGLE_Y_BY_SIDE: usize = 0x80B3_1570;
/// f32 x offset added to pos.x for the ground probe point, per facing side (da_en_sakasa_togezo_execute_state_sakasa_walk).
const PROBE_X_OFFSET_BY_SIDE: usize = 0x80B3_15A8;
/// daEnSakasaTogezo_c class vtable installed by da_en_sakasa_togezo_c_class_init.
const SAKA_VTABLE: usize = 0x80B6_47FC;
/// Module data at `0x80B3_1598`.
const FLOAT_80B31598: usize = 0x80B3_1598;
/// Module data at `0x80B3_159C`.
const FLOAT_80B3159C: usize = 0x80B3_159C;
/// Module data at `0x8042_B6B0`.
const TBL_8042B6B0: usize = 0x8042_B6B0;
/// Module data at `0x80B3_158C`.
const FLOAT_80B3158C: usize = 0x80B3_158C;
/// Module data at `0x80B3_15A0`.
const FLOAT_80B315A0: usize = 0x80B3_15A0;
/// Module data at `0x80B3_15B0`.
const FLOAT_80B315B0: usize = 0x80B3_15B0;
/// Module data at `0x80B3_15B4`.
const FLOAT_80B315B4: usize = 0x80B3_15B4;
/// Module data at `0x8030_63F8`.
const WORD_803063F8: usize = 0x8030_63F8;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: usize = 0x80B3_30E0;
/// Module data at `0x8032_989C`.
const WORD_8032989C: usize = 0x8032_989C;
/// Module data at `0x80B3_1584`.
const FLOAT_80B31584: usize = 0x80B3_1584;
/// Module data at `0x80B3_1588`.
const FLOAT_80B31588: usize = 0x80B3_1588;
/// Module data at `0x80B3_1590`.
const FLOAT_80B31590: usize = 0x80B3_1590;
/// Module data at `0x8035_3A64`.
const WORD_80353A64: usize = 0x8035_3A64;
/// Module data at `0x80B3_1594`.
const FLOAT_80B31594: usize = 0x80B3_1594;


/// Enters the upside-down `walk` state: rebinds the clip when the object
/// belongs to the `0x80B77CF0` group, then seeds the side speed and angle.
///
/// # Original
/// - Ghidra: `FUN_80af9290` at `0x80AF9290` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9290_FUN_80af9290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// May rebind the `walk` clip on `+0x83C`, and writes `+0x102`, `+0x100`,
/// `+0xE8`, `+0xEC`, `+0xF0`, `+0x9D4`, `+0x77C` and `+0x114`.
///
/// # Safety
/// The owner object at `+0x394` and its `+0x2C` resolve slot must be live.
///
/// # Confidence
/// medium - every value and call is literal; the state identity is inferred
/// from the clip name and the two halfword angle writes.
pub unsafe fn da_en_sakasa_togezo_initialize_state_sakasa_walk(this: usize) {
    let fbase = FBase::at(this);
    let saka = DaEnSakasaTogezo::at(this);
    let owner_vtable = platform::read_u32(this + STATE_MGR) as usize;
    let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
    let object = call1(get_object, (this + STATE_MGR) as u32) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let contains = platform::read_u32(object_vtable + 0x18) as usize;
    if call2(contains, object as u32, crate::platform::rel(STATE_SAKASA_TURN) as u32) != 0 {
        let clip = call2(
            RES_FILE_GET_RES_ANM_CHR,
            (this + DaEnSakasaTogezo::OFFSET_MODEL_PTR) as u32,
            crate::platform::rel(CLIP_NAME) as u32,
        );
        let mut clip_word = crate::platform::GuestLocal::new( [clip]);
        call4(
            ANM_CHR_SET_ANM,
            saka.clip_holder_addr(),
            saka.anim_holder_addr(),
            clip_word.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            read_f32(crate::platform::rel(FLOAT_80B31598)) as f64,
            saka.anim_holder_addr(),
            saka.clip_holder_addr(),
        );
        call2_f64(
            BANM_SET_RATE,
            read_f32(crate::platform::rel(FLOAT_80B3159C)) as f64,
            saka.clip_holder_addr(),
        );
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::AgTblAngleYBySide::at(crate::platform::rel(ANGLE_Y_BY_SIDE)).item_0_u16((side) as usize)) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0x8000 as u16) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(crate::game::layouts::AgTblTbl8042b6b0::at(TBL_8042B6B0).item_0((side) as usize)));
    let zero = platform::read_u32(crate::platform::rel(FLOAT_80B3158C));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    let alternate = if (fbase.params() >> 0x10) & 1 == 0 {
        1
    } else {
        0
    };
    saka.set_unk_9d4(alternate);
    saka.set_phase(3);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(FLOAT_80B315A0))));
}

/// Frame step of the upside-down walk state: tracks the contact/ground state
/// and either enters the slide or returns to `0x80B77CF0`.
///
/// # Original
/// - Ghidra: `FUN_80af93c0` at `0x80AF93C0` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af93c0_FUN_80af93c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Runs the base updates and the holder step, reads the `0x80064740` probe,
/// may call [`ceiling_spiny_enter_state_80353a64_from_target_80af8cd0`], and dispatches `0x80B77CF0`.
///
/// # Safety
/// The holder at `+0x7FC`, the `+0x1EC` controller and the probe layer must
/// be valid.
///
/// # Confidence
/// medium - every call and comparison is literal; `0x80075CA0`'s output is
/// used only as a ground height, which is inferred from the two-float
/// signature.
pub unsafe fn da_en_sakasa_togezo_execute_state_sakasa_walk(this: usize) {
    let act = DActor::at(this);
    let saka = DaEnSakasaTogezo::at(this);
    if saka.unk_9d4() == 0 {
        let manager = platform::read_u32(DAT_80429D40) as usize;
        let mgr = SakasaManager::at(manager as usize);
        if mgr.unk_3c() != 0 {
            return;
        }
        saka.set_unk_9d4(1);
    }
    release_via_slot(saka.anim_holder_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let mut surface = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0.0f32; 2]);
    let probe = call2(
        D_ACTOR_SEARCH_NEAR_PLAYER,
        this as u32,
        surface.as_mut_ptr() as u32,
    ) as usize;
    if probe == 0 || !(surface[0].abs() < read_f32(crate::platform::rel(FLOAT_80B315B0))) {
        let grounded = call2(D_BC_CHECK_HEAD, act.bc().addr, 0);
        if grounded != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(FLOAT_80B3158C))));
        }
        let hit = call1(D_EN_EN_BG_CHECK_WALL, this as u32);
        if hit == 0 {
            if grounded == 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(FLOAT_80B3158C))));
                switch_state(this, crate::platform::rel(STATE_SAKASA_TURN));
            } else {
                let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
                let mut point = crate::platform::GuestLocal::at_frame(0x18, [
                    crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::AgTblProbeXOffsetBySide::at(crate::platform::rel(PROBE_X_OFFSET_BY_SIDE)).item_0_f32((side) as usize),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(FLOAT_80B315B4)),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
                ]);
                let mut ground = crate::platform::GuestLocal::at_frame_unwritten(8, [0.0f32; 2]);
                let found = call4(
                    D_BC_CHECK_TENJOU,
                    point.as_mut_ptr() as u32,
                    ground.as_mut_ptr() as u32,
                    crate::game::layouts::DActor::at(this as usize).layer() as u32,
                    1,
                );
                if found == 0
                    || read_f32(crate::platform::rel(FLOAT_80B315B4)) < ground[0] - point[1]
                {
                    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(FLOAT_80B3158C))));
                    switch_state(this, crate::platform::rel(STATE_SAKASA_TURN));
                }
            }
        } else {
            switch_state(this, crate::platform::rel(STATE_SAKASA_TURN));
        }
    } else {
        platform::in_frame(crate::platform::rel(0x80AF_8CD0u32), || ceiling_spiny_enter_state_80353a64_from_target_80af8cd0(this, probe));
    }
}

/// Frame step of the upside-down turn state: runs the base updates, then
/// returns to `0x80B77CB0` when the `+0x2E4` test reports the turn is done.
///
/// # Original
/// - Ghidra: `FUN_80af95d0` at `0x80AF95D0` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af95d0_FUN_80af95d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Steps the `+0x7FC` holder, runs the three base updates, writes `+0xE8`
/// and dispatches `0x80B77CB0`.
///
/// # Safety
/// The `+0x7FC` holder, `+0x1EC` controller and `+0x60` vtable must be valid.
///
/// # Confidence
/// medium - every call and offset is literal; the `+0x2E4` slot's meaning is
/// inferred from the state change it guards.
pub unsafe fn da_en_sakasa_togezo_execute_state_sakasa_turn(this: usize) {
    let act = DActor::at(this);
    let saka = DaEnSakasaTogezo::at(this);
    release_via_slot(saka.anim_holder_addr() as usize, 0x1C);
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    call2(D_BC_CHECK_HEAD, act.bc().addr, crate::game::layouts::DActor::at(this as usize).bc().unk_88());
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);
    let finished = call1(vmethod(this, VPTR, 0x2E4), this as u32);
    if finished != 0 {
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(crate::game::layouts::AgTblTbl8042b6b0::at(TBL_8042B6B0).item_0((side) as usize)));
        switch_state(this, crate::platform::rel(STATE_SAKASA_WALK));
    }
}


/// Registers the three `daEnSakasaTogezo_c` states.
///
/// States: `Saka_` (truncated upside-down wait), `Saka_` (second truncated
/// variant) and `Slid_` (truncated slide). The first two share vtable
/// `0x80B64C38` and callback `0x80AF9B40`; `Slid_` uses vtable `0x80B64C04`,
/// callback `0x80AF9BA0` and extra callback `0x80AF9C00`.
///
/// # Original
/// - Ghidra: `FUN_80af98a0` at `0x80AF98A0` (664 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af98a0_FUN_80af98a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates three `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - three distinct `daEnSakasaTogezo_c::StateID_*` strings.
pub unsafe fn register_sakasa_togezo_states() {
    register_state(
        crate::platform::rel(0x80B7_7CA0),
        crate::platform::rel(STATE_SAKASA_WALK),
        crate::platform::rel(0x80B6_4B90), // StateID_Saka_ (truncated)
        crate::platform::rel(0x80B6_4C38),
        crate::platform::rel(0x80B6_4B20),
        crate::platform::rel(0x80AF_9B40),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7CE0),
        crate::platform::rel(STATE_SAKASA_TURN),
        crate::platform::rel(0x80B6_4BB8), // StateID_Saka_ (second truncated)
        crate::platform::rel(0x80B6_4C38),
        crate::platform::rel(0x80B6_4B44),
        crate::platform::rel(0x80AF_9B40),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7D20),
        crate::platform::rel(0x80B7_7D2C),
        crate::platform::rel(0x80B6_4BE0), // StateID_Slid_ (truncated)
        crate::platform::rel(0x80B6_4C04),
        crate::platform::rel(0x80B6_4B68),
        crate::platform::rel(0x80AF_9BA0),
        Some(call0_ret_u32(crate::platform::rel(0x80AF_9C00))),
    );
}

/// Allocating constructor of the `0x9D8`-byte `daEnSakasaTogezo_c` actor.
///
/// The body installs the intermediate vtable `0x803063F8`, builds the
/// embedded `+0x7DC` holder, the `+0x7FC` animation holder and the `+0x83C`
/// colour holder (vtable `0x80B330E0`), arms the `+0x89C` helper through its
/// `+0x98` slot, then installs the final class vtable `0x80B647FC`.
///
/// # Original
/// - Ghidra: `FUN_80af8a00` at `0x80AF8A00` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8a00_FUN_80af8a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - none.
///
/// # Returns
/// The new actor, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0x9D8` bytes and initialises every embedded holder.
///
/// # Safety
/// Must run with the allocator (`0x801628C0`) available.
///
/// # Confidence
/// high - the allocation size, all offsets and both vtables are literal.
pub unsafe fn da_en_sakasa_togezo_c_class_init() -> usize {
    let this = call1(F_BASE_NW, 0x9D8) as usize;
    let saka = DaEnSakasaTogezo::at(this as usize);
    if this != 0 {
        call1(FN_80037EF0, this as u32);
        platform::write_u32(this + VPTR, WORD_803063F8 as u32);
        call1(D_HEAP_ALLOCATOR_CT, saka.model_holder_addr());
        saka.set_model_ptr(0);
        call1(MDL_CT, saka.anim_holder_addr());
        call1(FANM_CT, saka.clip_holder_addr());
        platform::write_u32(saka.clip_holder_addr() as usize, crate::platform::rel(VTABLE_80B330E0) as u32);
        saka.set_unk_874(0);
        call1(SMDL_CT, saka.unk_878_addr());
        saka.set_unk_88c(0);
        call1(EFFECT_CT, saka.helper_addr());
        saka.set_unk_9b0(0);
        saka.set_unk_9b4(0);
        saka.set_unk_9b8(0);
        saka.set_unk_9b9(0);
        saka.set_unk_9bc(0);
        saka.set_unk_9c0(0);
        platform::write_u32(saka.helper_addr() as usize, WORD_8032989C as u32);
        let helper_vtable = platform::read_u32(saka.helper_addr() as usize) as usize;
        let helper_init = platform::read_u32(helper_vtable + vslot::EGG_EFFECT_RESET) as usize;
        call1(helper_init, saka.helper_addr());
        platform::write_u32(this + VPTR, crate::platform::rel(SAKA_VTABLE) as u32);
    }
    this
}

/// Enters the `Slid_` state: seeds the slide speed, the side byte, the
/// `+0x614`/`+0x630` attack blocks and the sound, then dispatches
/// `0x80353A64`.
///
/// # Original
/// - Ghidra: `FUN_80af8cd0` at `0x80AF8CD0` (396 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8cd0_FUN_80af8cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
/// - `target`: object whose `+0xAC` x position decides the side byte.
///
/// # Side effects
/// Writes `+0x7C4`, `+0x77C`, `+0xB0`, `+0x100`, `+0x348`, `+0x114`,
/// `+0xE8..+0xFC`, `+0x38D`, `+0x178`, `+0x175`, `+0x284`, the `+0x614`
/// attack block, plays sound `0x1BC`, arms `0x800B86F0` and switches to
/// `0x80353A64`.
///
/// # Safety
/// `this` and `target` must be live; the `target` vtable `+0x6C` slot is
/// called.
///
/// # Confidence
/// medium - every value and call is literal; the roles of `+0x38D` and
/// `+0x284` are inferred from their use as a colour/type transfer.
pub unsafe fn ceiling_spiny_enter_state_80353a64_from_target_80af8cd0(this: usize, target: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let saka = DaEnSakasaTogezo::at(this);
    let target_body = DBaseActor::at(target);
    saka.set_unk_7c4(1);
    saka.set_phase(0);
    body.pos().set_y(body.pos().y() - read_f32(crate::platform::rel(FLOAT_80B31584)));
    body.angle().set_x(0x8000u16 as i16);
    // cror combines greater and equal. Unordered takes the mirrored branch.
    let mirrored = !(target_body.pos().x() >= body.pos().x());
    act.set_facing(mirrored as u8);
    let zero = platform::read_u32(crate::platform::rel(FLOAT_80B3158C));
    body.set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(FLOAT_80B31588))));
    body.speed().set_x(f32::from_bits(zero));
    body.speed().set_y(f32::from_bits(zero));
    body.speed().set_z(f32::from_bits(zero));
    body.speed_target().set_x(f32::from_bits(zero));
    body.speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(FLOAT_80B31590))));
    body.speed_target().set_z(f32::from_bits(zero));

    let get_type = vmethod(target, VPTR, 0x6C);
    let type_ptr = call1(get_type, target as u32) as usize;
    act.set_owner_player((platform::read_u8(type_ptr)) as i8);
    act.cc().set_unk_30(act.cc().unk_30() | 0xA0);
    act.cc().set_unk_2d(9);
    call5(
        D_BC_SET,
        act.bc().addr,
        this as u32,
        EN88_FN_802EE7D0 as u32,
        (this + DaEnSakasaTogezo::OFFSET_UNK_614) as u32,
        (this + DaEnSakasaTogezo::OFFSET_UNK_630) as u32,
    );
    act.bc().set_unk_98(act.owner_player() as u8);

    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(DAT_80429D5C),
        0x1BC,
        position.as_mut_ptr() as u32,
        0,
    );
    call4(D_ICE_MNG_SET_ICE_STATUS, saka.unk_484_addr(), 0, 0, 4);
    switch_state(this, WORD_80353A64);
    act.set_owner_player(0xFFu8 as i8);
    saka.set_unk_614(saka.unk_614() & 0xFFF3_FFFF);
    saka.set_unk_620(saka.unk_620() & 0xFFF3_FFFF);
    saka.set_unk_630(saka.unk_630() & 0xFFF3_FFFF);
    saka.set_unk_640(saka.unk_640() & 0xFFF3_FFFF);
}

/// Reports whether the slide attack is still running; once `+0x77C` reaches
/// three it registers the hit record instead.
///
/// # Original
/// - Ghidra: `FUN_80af9170` at `0x80AF9170` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9170_FUN_80af9170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; phase at `+0x77C`.
///
/// # Returns
/// `0x8003E6E0()` while the phase is below three, otherwise the
/// `0x800B8700` word.
///
/// # Side effects
/// In the late branch, registers and arms a fifteen-word record
/// (`{0, x, y - 4.0, z, 1.15 x 3, 0.0 x 8}`).
///
/// # Safety
/// `this` and the `+0x484` layer must be valid.
///
/// # Confidence
/// high - the phase test, every record value and the `0x3C` lifetime are
/// literal.
pub unsafe fn ceiling_spiny_create_ice_record_or_actor_80af9170(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let saka = DaEnSakasaTogezo::at(this);
    // observed: `cmpwi r0,3` (signed); r3 is still `this` at the `bl`, and
    // `0x8003E6E0` reads it.
    if saka.phase() < 3 {
        return call1(DA_EN_TOGEZO_BASE_CREATE_ICE_ACTOR, this as u32);
    }
    let mut record = crate::platform::GuestLocal::new( [0u32; 15]);
    record[0] = 0;
    record[1] = body.pos().x().to_bits();
    record[2] = (body.pos().y() - read_f32(crate::platform::rel(FLOAT_80B31584))).to_bits();
    record[3] = body.pos().z().to_bits();
    for word in record.iter_mut().take(7).skip(4) {
        *word = platform::read_u32(crate::platform::rel(FLOAT_80B31594));
    }
    for word in record.iter_mut().skip(7) {
        *word = platform::read_u32(crate::platform::rel(FLOAT_80B3158C));
    }
    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        saka.unk_484_addr(),
        record.as_mut_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        record.as_mut_ptr() as u32,
        crate::platform::rel(EN88_FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}

/// State-descriptor normaliser of the following `0x800`-byte sibling; the
/// callback registered for the two `Saka_` records of
/// [`register_sakasa_togezo_states`].
///
/// # Original
/// - Ghidra: `FUN_80af9b40` at `0x80AF9B40` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9b40_FUN_80af9b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object; `0` is accepted and returned unchanged.
/// - `count`: positive selects the second-stage initialiser.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live state object when non-zero.
///
/// # Confidence
/// high - the guard, the calls and the return are literal.
pub unsafe fn ceiling_spiny_release_state_descriptor_80af9b40(this: u32, count: u32) -> u32 {
    if this != 0 {
        call2(S_STATE_ID_DT, this, 0);
        if (count as i32) > 0 {
            call1(DL, this);
        }
    }
    this
}

/// Second normaliser copy, registered for the `Slid_` record of
/// [`register_sakasa_togezo_states`].
///
/// # Original
/// - Ghidra: `FUN_80af9ba0` at `0x80AF9BA0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9ba0_FUN_80af9ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object; `0` is accepted and returned unchanged.
/// - `count`: positive selects the second-stage initialiser.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live state object when non-zero.
///
/// # Confidence
/// high - byte-identical to [`ceiling_spiny_release_state_descriptor_80af9b40`]; the 4-byte size difference is
/// alignment padding only.
pub unsafe fn s_f_state_virtual_id_da_en_sakasa_togezo_destruct(this: u32, count: u32) -> u32 {
    if this != 0 {
        call2(S_STATE_ID_DT, this, 0);
        if (count as i32) > 0 {
            call1(DL, this);
        }
    }
    this
}

/// Returns the extra word installed on the `Slid_` state record.
///
/// # Original
/// - Ghidra: `FUN_80af9c00` at `0x80AF9C00` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9c00_FUN_80af9c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353A64`, the state word [`ceiling_spiny_enter_state_80353a64_from_target_80af8cd0`] dispatches.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only returns a constant.
///
/// # Confidence
/// high - the return value is literal.
pub unsafe fn get_word_80af9c00() -> u32 {
    WORD_80353A64 as u32
}

/// Second `+0x30` chain walker, identical in shape to [`s_f_state_virtual_id_da_en_roulet_block_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80af9cf0` at `0x80AF9CF0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9cf0_FUN_80af9cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: node to start from; the first tested node is `+0x30`.
///
/// # Returns
/// The node at which the `vtable[+0x0C]` test returned non-zero.
///
/// # Side effects
/// Calls the `+0x0C` slot of each visited node's vtable.
///
/// # Safety
/// Every `+0x30` chain entry must be a live object with a readable vtable.
///
/// # Confidence
/// high - the five unrolled tests and the recursive tail are literal.
pub unsafe fn s_f_state_virtual_id_da_en_sakasa_togezo_super_id(this: usize) -> usize {
    let mut current = this;
    for _ in 0..5 {
        let node = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(node) as usize;
        let test = platform::read_u32(vtable + 0xC) as usize;
        if call1(test, node as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
    platform::in_frame(crate::platform::rel(0x80AF_9CF0u32), || s_f_state_virtual_id_da_en_sakasa_togezo_super_id(current))
}

/// Second `:`-suffix name predicate, identical in shape to
/// [`s_f_state_id_da_en_roulet_block_is_same_name`].
///
/// # Original
/// - Ghidra: `FUN_80af9dd0` at `0x80AF9DD0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9dd0_FUN_80af9dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object with a `+0x00` vtable whose `+0x20` slot returns its name.
/// - `name`: C string to compare against.
///
/// # Returns
/// `true` when both suffixes are equal.
///
/// # Side effects
/// Two `strchr` and one `strcmp` call; no memory writes.
///
/// # Safety
/// Both names must be valid NUL-terminated strings.
///
/// # Confidence
/// high - the two scans and the comparison are literal.
pub unsafe fn s_f_state_id_da_en_sakasa_togezo_is_same_name(this: usize, name: u32) -> bool {
    let colon = call2(STRRCHR, name, 0x3A);
    let expected = if colon != 0 { colon + 1 } else { name };
    let vtable = platform::read_u32(this) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own = call1(get_name, this as u32);
    let own_colon = call2(STRRCHR, own, 0x3A);
    call2(STRCMP, own_colon + 1, expected) == 0
}

/// Deleting-destructor forwarder; the first 48-byte thunk of the sibling
/// skeleton.
///
/// # Original
/// - Ghidra: `FUN_80af9e90` at `0x80AF9E90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9e90_FUN_80af9e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_sakasa_togezo_execute_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`s_f_state_id_da_en_sakasa_togezo_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80af9ec0` at `0x80AF9EC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9ec0_FUN_80af9ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_da_en_sakasa_togezo_execute_state`]; the hidden operand is not
/// modelled.
pub unsafe fn s_f_state_id_da_en_sakasa_togezo_finalize_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
