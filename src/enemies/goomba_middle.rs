//! `daEnMiddleKuribo_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaEnLkuriboBase, DaEnMiddleKuribo, FBase};

/// Module data at `0x80B7_5E08`.
const SPLIT_READY: usize = 0x80B7_5E08;
/// Module data at `0x80B7_5E10`.
const SPLIT_TABLE: usize = 0x80B7_5E10;
/// Module data at `0x80B3_04D0`.
const DATA_80B304D0: usize = 0x80B3_04D0;
/// Module data at `0x80B3_04D4`.
const DATA_80B304D4: usize = 0x80B3_04D4;
/// Module data at `0x80B3_04D8`.
const DATA_80B304D8: usize = 0x80B3_04D8;
/// Module data at `0x80B3_0470`.
const DATA_80B30470: usize = 0x80B3_0470;
/// Module data at `0x80B5_98BC`.
const STR_80B598BC: usize = 0x80B5_98BC;
/// Module data at `0x80B3_04DC`.
const DATA_80B304DC: usize = 0x80B3_04DC;
/// Module data at `0x80B3_04E0`.
const DATA_80B304E0: usize = 0x80B3_04E0;
/// Module data at `0x8042_C1A4`.
const SIDE_ANGLE_LARGE: usize = 0x8042_C1A4;
/// Module data at `0x80B5_98A8`.
const STR_80B598A8: usize = 0x80B5_98A8;
/// Module data at `0x80B3_04E4`.
const DATA_80B304E4: usize = 0x80B3_04E4;
/// Module data at `0x80B3_04E8`.
const DATA_80B304E8: usize = 0x80B3_04E8;
/// Module data at `0x80B3_04A8`.
const DATA_80B304A8: usize = 0x80B3_04A8;
/// Module data at `0x8035_362C`.
const STATE_8035362C: u32 = 0x8035_362C;
/// Module data at `0x8042_9D5C`.
const DATA_80429D5C: usize = 0x8042_9D5C;
/// Module data at `0x8032_9958`.
const WORD_80329958: u32 = 0x8032_9958;


/// Initialises the split-container actor and posts its split effect.
///
/// On first use it seeds the two-record BSS offset table at
/// [`SPLIT_TABLE`] from `0x80B304D0..0x80B304D8`. It then starts the
/// `split` clip on the `+0x584` animator, stores the four-bit variant's speed
/// pair into `+0xE8`/`+0xEC` and its height lift into `+0xB4`, picks the
/// `+-45` degree facing from the large per-side table, spawns
/// `Wm_en_kuribosplit` at the actor's position and enters state `1`.
///
/// # Original
/// - Ghidra: `FUN_80ac7790` at `0x80AC7790` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7790_FUN_80ac7790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x04` carries the four-bit variant field.
///
/// # Side effects
/// Seeds the BSS table once, writes `+0x114`, `+0xB4`, `+0xE8..+0xF4`,
/// `+0x11C`, `+0x348`, `+0x102` and `+0x360`, starts a clip and spawns one
/// effect.
///
/// # Safety
/// `this` must be a live actor and the effect manager must be initialised.
///
/// # Confidence
/// medium - the clip, the effect name and every store are literal; the
/// `+0x04` bit field is inferred to be the variant, and the table only holds
/// two records while the field is four bits wide.
pub unsafe fn da_en_middle_kuribo_initialize_state_born(this: usize) {
    let fbase = FBase::at(this);
    if platform::read_u8(crate::platform::rel(SPLIT_READY)) == 0 {
        platform::write_u32(crate::platform::rel(SPLIT_TABLE), platform::read_u32(crate::platform::rel(DATA_80B304D0)));
        crate::game::layouts::AgTblSplitTable::at(crate::platform::rel(SPLIT_TABLE)).set_word_4(platform::read_u32(crate::platform::rel(DATA_80B304D4)));
        crate::game::layouts::AgTblSplitTable::at(crate::platform::rel(SPLIT_TABLE)).set_word_8(platform::read_u32(crate::platform::rel(DATA_80B304D8)));
        crate::game::layouts::AgTblSplitTable::at(crate::platform::rel(SPLIT_TABLE)).set_word_c(platform::read_u32(crate::platform::rel(DATA_80B304D4)));
        platform::write_u8(crate::platform::rel(SPLIT_READY), 1);
    }

    call4_f64(
        DA_EN_LKURIBO_BASE_SET_ANM,
        read_f32(crate::platform::rel(DATA_80B30470)) as f64,
        this as u32,
        crate::platform::rel(STR_80B598BC) as u32,
        0,
    );

    let variant = fbase.params() >> 0x18 & 0xF;
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B304DC))));
    if variant != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() + read_f32(crate::platform::rel(DATA_80B304E0)));
    }

    let zero = read_f32(crate::platform::rel(DATA_80B30470));
    let offset = variant as usize * 8;
    let side_speed = read_f32(crate::platform::rel(SPLIT_TABLE) + offset);
    let forward_speed = platform::read_u32(crate::platform::rel(SPLIT_TABLE) + offset + 4);

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(side_speed);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(forward_speed));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(side_speed);
    crate::game::layouts::DActor::at(this as usize).set_facing(!(side_speed >= zero) as u8);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::AgTblSideAngleLarge::at(SIDE_ANGLE_LARGE).item_0_u16(((side ^ 1)) as usize)) as i16);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(D_BASE_ACTOR_GET_CENTER_POS, position.as_mut_ptr() as u32, this as u32);
    call5(
        M_EF_CREATE_EFFECT,
        crate::platform::rel(STR_80B598A8) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    call1(vmethod(this, VPTR, 0x98), this as u32);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Per-frame step of the split-container actor.
///
/// Runs the three base steps, then the two controller predicates that flip
/// `+0xEC` and clear `+0xE8`. State `1` blends `0.8` and scales `+0xEC` by
/// `-0.5` once the actor has stopped and the stick is released, state `2`
/// blends `0.6`, sets `+0x178 |= 7` and a `10`-frame `+0x500` timer, and
/// state `3` stops the motion and switches to the `0x8035362C` state when
/// the timer expires.
///
/// # Original
/// - Ghidra: `FUN_80ac7900` at `0x80AC7900` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7900_FUN_80ac7900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x360` holds the sub-state.
///
/// # Side effects
/// Advances the animator, may call `vtable + 0x9C`/`+ 0x2CC`/`+ 0xD4`, and
/// writes `+0xE8`, `+0xEC`, `+0x178`, `+0x500` and `+0x360`.
///
/// # Safety
/// `this` must be live with the `+0x544` animator and `+0x1EC` controller
/// already constructed.
///
/// # Confidence
/// medium - every call and store is literal; the sub-state roles are inferred
/// from the branch guards.
pub unsafe fn da_en_middle_kuribo_execute_state_born(this: usize) {
    let act = DActor::at(this);
    let middle_kuribo = DaEnMiddleKuribo::at(this);
    let holder = middle_kuribo.unk_544_addr() as usize;
    let holder_vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(holder_vtable + 0x1C) as usize, holder as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if call2(D_BC_CHECK_HEAD, act.bc().addr, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    }
    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(DATA_80B30470)));
    }

    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(DATA_80B30470))
                && call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0
            {
                call1(vmethod(this, VPTR, 0x9C), this as u32);
                call2_f64(
                    BANM_SET_RATE,
                    read_f32(crate::platform::rel(DATA_80B304E4)) as f64,
                    (this + DaEnMiddleKuribo::OFFSET_UNK_584) as u32,
                );
                let scale = read_f32(crate::platform::rel(DATA_80B304E8));
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(scale * crate::game::layouts::DBaseActor::at(this as usize).speed().y());
            }
        }
        2 => {
            if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
                call2_f64(
                    BANM_SET_RATE,
                    read_f32(crate::platform::rel(DATA_80B304A8)) as f64,
                    (this + DaEnMiddleKuribo::OFFSET_UNK_584) as u32,
                );
                let zero = read_f32(crate::platform::rel(DATA_80B30470));
                crate::game::layouts::DActor::at(this as usize).cc().set_unk_30(crate::game::layouts::DActor::at(this as usize).cc().unk_30() | 7);
                crate::game::layouts::DEn::at(this as usize).set_timer_0(10);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
                crate::game::layouts::DActor::at(this as usize).set_action_state(3);
            }
        }
        3 => {
            if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DATA_80B30470)));
            }
            if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
                let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
                call1(platform::read_u32(vtable + 0x2CC) as usize, this as u32);
                call2(
                    platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
                    this as u32,
                    STATE_8035362C,
                );
            }
        }
        _ => {}
    }
}


/// Allocates and constructs the `0x770`-byte `g3d/huhu.brres` actor.
///
/// The export uses the usual base constructor `0x80094E80`, a temporary vtable
/// `0x80304E10` that is rewritten to the final `0x80B598C8`, and initialises
/// the holders at `+0x524`, `+0x544` (with a `0x80B330E0` holder at `+0x584`),
/// plus four helper objects: a `0x803295D8`/`0x80329548` pair at `+0x5C0`, an
/// `0x80329958` helper at `+0x5F0`, and the flag/counter block at
/// `+0x704..+0x714`.
///
/// The model binder at `0x80AC82B0` loads `g3d/huhu.brres` into `+0x540`,
/// `+0x544`, the `+0x584` holder, and a `dead_02` clip holder at `+0x5BC`,
/// which fixes this constructor to the huhu actor.
///
/// # Original
/// - Ghidra: `FUN_80ac6f80` at `0x80AC6F80` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6f80_FUN_80ac6f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 when the allocator failed.
///
/// # Side effects
/// Allocates `0x770` bytes and runs the base constructor plus five holder
/// initialisers; several vtable words are written twice.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// medium - every size, offset and store is literal; the base constructor's
/// receiver is inferred (Ghidra shows no visible argument), and the class name
/// comes from the `g3d/huhu.brres` string in the neighbouring binder.
pub unsafe fn da_en_middle_kuribo_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x770) as usize;
    let middle_kuribo = DaEnMiddleKuribo::at(base as usize);
    let base_sup = DaEnLkuriboBase::at(base as usize);
    if base != 0 {
        // inferred: base-actor constructor, receiver in r3 (no visible args).
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, 0x8030_4E10);
        call1(D_HEAP_ALLOCATOR_CT, middle_kuribo.unk_524_addr());
        base_sup.set_unk_540(0);
        call1(MDL_CT, middle_kuribo.unk_544_addr());
        call1(FANM_CT, (base + DaEnMiddleKuribo::OFFSET_UNK_584) as u32);
        // observed: the holder constructor's vtable word is immediately
        // replaced, the same pattern as `da_en_big_met_c_class_init`.
        middle_kuribo.set_unk_584(crate::platform::rel(0x80B3_30E0));
        base_sup.set_unk_5bc(0);
        middle_kuribo.set_unk_5c0(0x8032_95D8);
        middle_kuribo.set_unk_5c4(0);
        middle_kuribo.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, middle_kuribo.unk_5cc_addr());
        middle_kuribo.set_unk_5c0(0x8032_9548);
        middle_kuribo.set_unk_5e8(0);
        call1(EFFECT_CT, (base + DaEnMiddleKuribo::OFFSET_UNK_5F0) as u32);
        middle_kuribo.set_unk_5f0(0x8032_9958);
        middle_kuribo.set_unk_704(0);
        middle_kuribo.set_unk_708(0);
        middle_kuribo.set_unk_70c(0);
        middle_kuribo.set_unk_70d(0);
        middle_kuribo.set_unk_710(0);
        middle_kuribo.set_unk_714(0);
        platform::write_u32(base + VPTR, crate::platform::rel(0x80B5_98C8));
    }
    base
}

/// Posts effect `0x1FE` at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80ac7b70` at `0x80AC7B70` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7b70_FUN_80ac7b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0xAC..+0xB4` position is used.
///
/// # Side effects
/// Spawns one effect through `0x80197F00` with the sound-manager global.
///
/// # Safety
/// `this` must be live and the effect manager at `0x80429D5C` valid.
///
/// # Confidence
/// high - the position copy, the id and the call are literal.
pub unsafe fn goomba_middle_play_sound_1fe_80ac7b70(this: usize) {
    let body = DBaseActor::at(this);
    // observed: `bl 0x8006A4B0` with `r1 + 8` and `this + 0xAC`: the effect
    // gets the 8-byte projected record, not the actor's 3-float position.
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(DATA_80429D5C),
        0x1FE,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Posts effect `0x1FF` at the actor's position; the twin of [`goomba_middle_play_sound_1fe_80ac7b70`].
///
/// # Original
/// - Ghidra: `FUN_80ac7bc0` at `0x80AC7BC0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7bc0_FUN_80ac7bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0xAC..+0xB4` position is used.
///
/// # Side effects
/// Spawns one effect through `0x80197F00`.
///
/// # Safety
/// `this` must be live and the effect manager at `0x80429D5C` valid.
///
/// # Confidence
/// high - byte for byte identical to [`goomba_middle_play_sound_1fe_80ac7b70`] except for the id.
pub unsafe fn goomba_middle_play_sound_1ff_80ac7bc0(this: usize) {
    let body = DBaseActor::at(this);
    // observed: `bl 0x8006A4B0` with `r1 + 8` and `this + 0xAC`: the effect
    // gets the 8-byte projected record, not the actor's 3-float position.
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(DATA_80429D5C),
        0x1FF,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Destructor of the `0x770`-byte huhu sibling.
///
/// It rewrites the `+0x5F0` helper vtable before releasing it, then releases
/// the `+0x5C0`/`+0x584` animation pair, the `+0x544` holder and the `+0x524`
/// model, releases the base actor and, when `mode > 0`, frees the block.
///
/// # Original
/// - Ghidra: `FUN_80ac7c70` at `0x80AC7C70` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7c70_FUN_80ac7c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor to tear down; `0` is accepted and returned unchanged.
/// - `mode`: `> 0` also frees the allocation.
///
/// # Returns
/// `this`, so the call can be chained.
///
/// # Side effects
/// Releases five sub-objects and optionally frees `this`.
///
/// # Safety
/// `this` must be a live actor built by the matching constructor.
///
/// # Confidence
/// medium - the call sequence is literal; the class attribution comes from
/// the `+0x5F0`/`+0x5C0` layout of `0x80AC6F80`.
pub unsafe fn da_en_middle_kuribo_destruct(this: usize, mode: i32) -> usize {
    let middle_kuribo = DaEnMiddleKuribo::at(this);
    if this != 0 {
        if crate::platform::member_addr_nonzero(this, DaEnMiddleKuribo::OFFSET_UNK_5F0) {
            middle_kuribo.set_unk_5f0(WORD_80329958);
            call1(LEVEL_EFFECT_CLEANUP, (this + DaEnMiddleKuribo::OFFSET_UNK_5F0) as u32);
            call2(EFFECT_DT, (this + DaEnMiddleKuribo::OFFSET_UNK_5F0) as u32, 0);
        }
        call2(ANM_TEX_PAT_DT, (this + DaEnMiddleKuribo::OFFSET_UNK_5C0) as u32, 0xFFFF_FFFF);
        if crate::platform::member_addr_nonzero(this, DaEnMiddleKuribo::OFFSET_UNK_584) {
            call2(FANM_DT, (this + DaEnMiddleKuribo::OFFSET_UNK_584) as u32, 0);
        }
        call2(MDL_DT, middle_kuribo.unk_544_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, middle_kuribo.unk_524_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}

/// State-descriptor normaliser: resets the descriptor and frees it on `mode`.
///
/// The same three-entry shape as the other skeletons of this bucket
/// (`0x80AC4410`, `0x80AC6BA0`, `0x80ACD5E0`): `0x8015F800` on the object,
/// then `0x802B9280` when `mode > 0`.
///
/// # Original
/// - Ghidra: `FUN_80ac7e50` at `0x80AC7E50` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7e50_FUN_80ac7e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the descriptor object; `0` is accepted and returned unchanged.
/// - `mode`: `> 0` also releases the object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F800` and, for `mode > 0`, `0x802B9280`.
///
/// # Safety
/// `this` must be a descriptor object of this module.
///
/// # Confidence
/// high - both calls and the guard are literal.
pub unsafe fn goomba_middle_state_dtor_80ac7e50(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// First 48-byte deleting-destructor forwarder of the descriptor block.
///
/// # Original
/// - Ghidra: `FUN_80ac7f70` at `0x80AC7F70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7f70_FUN_80ac7f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - `interface_call` models the `r12` this-adjust pointer for every
/// `0x802DCBFC` forwarder in this file.
pub unsafe fn s_f_state_id_da_en_middle_kuribo_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second 48-byte deleting-destructor forwarder; the twin of
/// [`s_f_state_id_da_en_middle_kuribo_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80ac7fa0` at `0x80AC7FA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7fa0_FUN_80ac7fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`s_f_state_id_da_en_middle_kuribo_execute_state`]; the hidden `r12` operand is not
/// modelled.
pub unsafe fn s_f_state_id_da_en_middle_kuribo_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
