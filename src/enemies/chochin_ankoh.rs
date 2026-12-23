//! `daEnChochinAnkoh_c`: 25 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgContactRecord, AnkouFog, DActor, DBaseActor, DaEnChochinAnkoh, FBase};

/// Float 0.0.
const ZERO: usize = 0x80B2_BF50;
/// Clip name 'swim' bound to the model resource (chochin_ankoh_set_chr_clip_with_blend_80a33ab0 callers).
const CLIP_SWIM: usize = 0x80B3_D538;
/// Clip name 'wait' bound by da_en_chochin_ankoh_initialize_state_wait.
const CLIP_WAIT: usize = 0x80B3_D540;
/// Node name 'ankou' looked up in the model bundle (chochin_ankoh_bind_model_clip_and_fog_80a33230, chochin_ankoh_build_fog_animator_80a34240).
const NODE_ANKOU: usize = 0x80B3_D530;
/// Resource path 'g3d/ankou.brres' (chochin_ankoh_bind_model_clip_and_fog_80a33230, chochin_ankoh_build_fog_animator_80a34240).
const BUNDLE_ANKOU: usize = 0x80B3_D520;
/// Node name 'ankou_fog' used by the fog animator (chochin_ankoh_build_fog_animator_80a34240).
const NODE_ANKOU_FOG: usize = 0x80B3_D548;
/// Class vtable installed at +0x60 by da_en_chochin_ankoh_c_class_init.
const CLASS_VT: usize = 0x80B3_D558;
/// Vtable re-stamped into the animation holder at +0x584 (da_en_chochin_ankoh_c_class_init).
const ANIM_HOLDER_VT: usize = 0x80B3_30E0;
/// First of three BSS words copied into the jitter triple at construction (da_en_chochin_ankoh_c_class_init).
const JITTER_SEED: usize = 0x80B7_01C0;
/// Float 96.0: the height lift of the probe (da_en_chochin_ankoh_final_update) and the base leash reach (chochin_ankoh_delete_when_far_from_screen_center_80a339f0).
const BASE_96: usize = 0x80B2_BFD0;
/// daEnChochinAnkoh_c::LrSwim (states.txt).
const STATE_LR_SWIM: usize = 0x80B7_0218;
/// daEnChochinAnkoh_c::LrTurnSwim (states.txt).
const STATE_LR_TURN_SWIM: usize = 0x80B7_0258;
/// Two i16 values {0x0400, 0xFC00} (+1024, -1024) passed as range bounds (chochin_ankoh_step_turn_within_angle_band_80a33920).
const RANGE_PAIR: usize = 0x80B2_BF90;
/// Float 185.0, the cap of the counter at +0x6C8 (da_en_chochin_ankoh_final_update).
const TIMER_CAP: usize = 0x80B2_BF60;
/// Float added to the counter at +0x6C8 each frame (da_en_chochin_ankoh_final_update).
const TIMER_STEP: usize = 0x80B2_BF64;
/// Float added to the anchor X to form the lane record (da_en_chochin_ankoh_final_update).
const LANE_OFFSET_X: usize = 0x80B2_BF68;
/// Float added to the anchor Z to form the lane record (da_en_chochin_ankoh_final_update).
const LANE_OFFSET_Z: usize = 0x80B2_BF6C;
/// Module data at `0x80B2_BF50`.
const F32_80B2BF50: usize = 0x80B2_BF50;
/// Module data at `0x80B3_D510`.
const TABLE_80B3D510: usize = 0x80B3_D510;
/// Module data at `0x80B3_D518`.
const TABLE_80B3D518: usize = 0x80B3_D518;
/// Module data at `0x80B2_C018`.
const F32_80B2C018: usize = 0x80B2_C018;
/// Module data at `0x80B2_BFCC`.
const F32_80B2BFCC: usize = 0x80B2_BFCC;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: u32 = 0x8032_95D8;
/// Module data at `0x8032_9578`.
const VTABLE_80329578: u32 = 0x8032_9578;
/// Module data at `0x8032_9518`.
const VTABLE_80329518: u32 = 0x8032_9518;
/// Module data at `0x8031_7860`.
const VTABLE_80317860: u32 = 0x8031_7860;
/// Module data at `0x80B2_BFD4`.
const F32_80B2BFD4: usize = 0x80B2_BFD4;
/// Module data at `0x80B2_BF58`.
const F32_80B2BF58: usize = 0x80B2_BF58;
/// Module data at `0x80B2_BF5C`.
const F32_80B2BF5C: usize = 0x80B2_BF5C;
/// Module data at `0x80B2_BFD0`.
const F32_80B2BFD0: usize = 0x80B2_BFD0;
/// Module data at `0x80B2_C014`.
const F32_80B2C014: usize = 0x80B2_C014;
/// Module data at `0x8042_9E00`.
const DATA_80429E00: usize = 0x8042_9E00;
/// Module data at `0x80B2_BFD8`.
const DATA_80B2BFD8: usize = 0x80B2_BFD8;
/// Module data at `0x80B2_BFDC`.
const DATA_80B2BFDC: usize = 0x80B2_BFDC;
/// Module data at `0x8042_9DD0`.
const PTR_80429DD0: usize = 0x8042_9DD0;


/// Places the walk clip and stores the per-side offset pair.
///
/// # Original
/// - Ghidra: `FUN_80a33b20` at `0x80A33B20` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33b20_FUN_80a33b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Rebinds the `swim` clip at rate `0.0`, writes `+0xE8..+0xF0`. The
/// `+0x678` selector chooses the `0.5` or the `0.25` side table.
///
/// # Safety
/// The model resource and the `+0x348` side byte must be valid.
///
/// # Confidence
/// high - the two table bases, the selector and the three stores are literal.
pub unsafe fn da_en_chochin_ankoh_initialize_state_swim(this: usize) {
    platform::in_frame(crate::platform::rel(0x80A3_3AB0u32), || chochin_ankoh_set_chr_clip_with_blend_80a33ab0(read_f32(crate::platform::rel(F32_80B2BF50)) as f64, this, crate::platform::rel(CLIP_SWIM)));

    let zero = read_f32(crate::platform::rel(F32_80B2BF50));
    let table = if crate::game::layouts::DaEnChochinAnkoh::at(this as usize).table_select() == 0 {
        crate::platform::rel(TABLE_80B3D510)
    } else {
        crate::platform::rel(TABLE_80B3D518)
    };
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(table + side * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Steps the holders and points the actor at the recorded direction.
///
/// # Original
/// - Ghidra: `FUN_80a33bd0` at `0x80A33BD0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33bd0_FUN_80a33bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Three virtual steps, the base call `0x8006CD40`, one normalisation and the
/// `+0x100` angle write.
///
/// # Safety
/// The `+0x544`/`+0x604`/`+0x630` holders and the `0x80170A00` normaliser must
/// be valid.
///
/// # Confidence
/// medium - the slots and stores are literal; the normaliser is identified by
/// its single-vector call shape.
pub unsafe fn da_en_chochin_ankoh_execute_state_swim(this: usize) {
    let ankou = DaEnChochinAnkoh::at(this);
    invoke_slot(ankou.model_addr() as usize, 0x1C);
    invoke_slot(ankou.controller_a_addr() as usize, 0x14);
    invoke_slot(ankou.controller_b_addr() as usize, 0x14);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    let mut direction = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).speed().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).speed().y().to_bits(),
        platform::read_u32(crate::platform::rel(F32_80B2BF50)),
    ]);
    call1(
        W99_FN_80170A00,
        direction.as_mut_ptr() as usize as u32,
    );
    platform::in_frame(crate::platform::rel(0x80A3_3970u32), || chochin_ankoh_chase_angle_x_toward_direction_80a33970(this, direction.as_ptr() as usize, 0x100));
}

/// Steps the holders, rechecks the target and refreshes the offset pair.
///
/// The `+0x394` holder is asked for its embedded object (slot `+0x2C`), and
/// that object's slot `+0x18` is called with the `0x80B70218` state
/// descriptor. A non-zero answer re-runs [`chochin_ankoh_set_chr_clip_with_blend_80a33ab0`] with the `swim` clip.
/// The `+0xE8..+0xF0` pair, the `+0xF4` copy, `+0x11C = 0.03125` and the two
/// angle speeds follow from the `0x678` selector and the `(word >> 8) & 0xF`
/// nibble (plus one) of the spawn word.
///
/// # Original
/// - Ghidra: `FUN_80a33c70` at `0x80A33C70` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33c70_FUN_80a33c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Rebinds the clip, writes `+0xE8..+0xF4`, `+0x11C`, `+0x668` and `+0x66C`.
///
/// # Safety
/// The `+0x394` holder and its embedded object's vtable must be readable.
///
/// # Confidence
/// medium - all offsets and the nibble are literal; the name test is a
/// virtual call whose receiver is inferred, and the two speed products use the
/// compiler's `2^52` conversion.
pub unsafe fn da_en_chochin_ankoh_initialize_state_lr_swim(this: usize) {
    let fbase = FBase::at(this);
    let holder = invoke_slot(this + STATE_MGR, 0x2C) as usize;
    let holder_vtable = platform::read_u32(holder) as usize;
    let matched = call2(
        platform::read_u32(holder_vtable + 0x18) as usize,
        holder as u32,
        crate::platform::rel(STATE_LR_SWIM) as u32,
    );
    if matched != 0 {
        platform::in_frame(crate::platform::rel(0x80A3_3AB0u32), || chochin_ankoh_set_chr_clip_with_blend_80a33ab0(read_f32(crate::platform::rel(F32_80B2BF50)) as f64, this, crate::platform::rel(CLIP_SWIM)));
    }

    let zero = read_f32(crate::platform::rel(F32_80B2BF50));
    let table = if crate::game::layouts::DaEnChochinAnkoh::at(this as usize).table_select() == 0 {
        crate::platform::rel(TABLE_80B3D510)
    } else {
        crate::platform::rel(TABLE_80B3D518)
    };
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(table + side * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);

    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).speed().x().to_bits()));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(F32_80B2C018))));

    let steps = (((fbase.params() >> 8) & 0xF) as i32 + 1) as f32;
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_turn_offset_pos(read_f32(crate::platform::rel(F32_80B2BFCC)) * steps);
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_turn_offset_neg(read_f32(crate::platform::rel(F32_80B2BFCC)) * -steps);
}

/// Steps the holders and turns around when the position crosses either bound.
///
/// With side `1` the actor turns when `+0xAC` is left of
/// `+0x670 + +0x66C`; otherwise it turns when `+0xAC` is right of
/// `+0x670 + +0x668`. The target state is `0x80B70258`.
///
/// # Original
/// - Ghidra: `FUN_80a33dc0` at `0x80A33DC0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33dc0_FUN_80a33dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Three virtual steps, two base calls and a possible state change.
///
/// # Safety
/// The three holders and the class vtable must be valid.
///
/// # Confidence
/// high - both comparisons, the two offsets and the state descriptor are
/// literal.
pub unsafe fn da_en_chochin_ankoh_execute_state_lr_swim(this: usize) {
    let ankou = DaEnChochinAnkoh::at(this);
    invoke_slot(ankou.model_addr() as usize, 0x1C);
    invoke_slot(ankou.controller_a_addr() as usize, 0x14);
    invoke_slot(ankou.controller_b_addr() as usize, 0x14);
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let position = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    if crate::game::layouts::DActor::at(this as usize).facing() == 1 {
        if position < crate::game::layouts::DaEnChochinAnkoh::at(this as usize).turn_center() + crate::game::layouts::DaEnChochinAnkoh::at(this as usize).turn_offset_neg() {
            switch_state(this, crate::platform::rel(STATE_LR_TURN_SWIM));
        }
    } else if crate::game::layouts::DaEnChochinAnkoh::at(this as usize).turn_center() + crate::game::layouts::DaEnChochinAnkoh::at(this as usize).turn_offset_pos() < position {
        switch_state(this, crate::platform::rel(STATE_LR_TURN_SWIM));
    }
}

/// Steps the holders and hands the range test its chance to advance.
///
/// # Original
/// - Ghidra: `FUN_80a33ef0` at `0x80A33EF0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33ef0_FUN_80a33ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Three virtual steps, two base calls and a possible switch to the
/// `0x80B70218` state.
///
/// # Safety
/// The three holders and the class vtable must be valid.
///
/// # Confidence
/// high - the call order, the test and the state descriptor are literal.
pub unsafe fn da_en_chochin_ankoh_execute_state_lr_turn_swim(this: usize) {
    let ankou = DaEnChochinAnkoh::at(this);
    invoke_slot(ankou.model_addr() as usize, 0x1C);
    invoke_slot(ankou.controller_a_addr() as usize, 0x14);
    invoke_slot(ankou.controller_b_addr() as usize, 0x14);
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    if platform::in_frame(crate::platform::rel(0x80A3_3920u32), || chochin_ankoh_step_turn_within_angle_band_80a33920(this)) != 0 {
        switch_state(this, crate::platform::rel(STATE_LR_SWIM));
    }
}

/// Places the `wait` clip and clears the offset triple.
///
/// # Original
/// - Ghidra: `FUN_80a33f90` at `0x80A33F90` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33f90_FUN_80a33f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Rebinds the `wait` clip at rate `0.0` and clears `+0xE8..+0xF0`.
///
/// # Safety
/// The model resource and the `+0x584` holder must be valid.
///
/// # Confidence
/// high - the clip address, the rate and the three stores are literal.
pub unsafe fn da_en_chochin_ankoh_initialize_state_wait(this: usize) {
    platform::in_frame(crate::platform::rel(0x80A3_3AB0u32), || chochin_ankoh_set_chr_clip_with_blend_80a33ab0(read_f32(crate::platform::rel(F32_80B2BF50)) as f64, this, crate::platform::rel(CLIP_WAIT)));
    let zero = read_f32(crate::platform::rel(F32_80B2BF50));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Runs the three holder steps without touching the actor.
///
/// # Original
/// - Ghidra: `FUN_80a34000` at `0x80A34000` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a34000_FUN_80a34000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Slots `+0x1C` of `+0x544` and `+0x14` of `+0x604`/`+0x630`.
///
/// # Safety
/// All three holders must be constructed.
///
/// # Confidence
/// high - three virtual calls and nothing else.
pub unsafe fn da_en_chochin_ankoh_execute_state_wait(this: usize) {
    let ankou = DaEnChochinAnkoh::at(this);
    invoke_slot(ankou.model_addr() as usize, 0x1C);
    invoke_slot(ankou.controller_a_addr() as usize, 0x14);
    invoke_slot(ankou.controller_b_addr() as usize, 0x14);
}


/// Allocates and constructs one `ankou` actor (`0x6E0` bytes).
///
/// The observed layout is: class vtable `0x80B3D558` at `+0x60`, the model
/// block `0x80069020` at `+0x524`, a null `+0x540` model resource, an
/// `0x80169CD0` model holder at `+0x544`, the `0x80168D10` holder at `+0x584`
/// re-stamped with `0x80B330E0`, a null `+0x5BC` second animator with an
/// `0x80169CD0` owner at `+0x5C0`, and two `0x803295D8`/`0x80329578` and
/// `0x803295D8`/`0x80329518` controller pairs at `+0x604` and `+0x630`.
/// Three BSS words fill `+0x65C..+0x664`, `+0x6A0` receives `0x80317860`,
/// and `+0x6B0..+0x6B8` start at zero.
///
/// # Original
/// - Ghidra: `FUN_80a32f10` at `0x80A32F10` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32f10_FUN_80a32f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor. The export declares the function `void`, but its final
/// epilogue fragment receives the pointer in `r3` and the identical
/// `chorobon` allocator at `0x80A34A40` is typed `int`; the pointer is
/// therefore returned here.
///
/// # Side effects
/// Allocates `0x6E0` bytes and initialises the model, animation and
/// controller sub-objects.
///
/// # Safety
/// The allocator, the base constructors and the holder initialisers must be
/// callable.
///
/// # Confidence
/// medium - every store and call is literal; only the return value is
/// inferred from the epilogue fragment and the sibling allocator.
pub unsafe fn da_en_chochin_ankoh_c_class_init() -> usize {
    // observed: 0x802DCD74 is the compiler prologue-save fragment, not a call.
    let actor = call1(F_BASE_NW, 0x6E0) as usize;
    let ankou = DaEnChochinAnkoh::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(CLASS_VT as u32));

        call1(D_HEAP_ALLOCATOR_CT, ankou.heap_allocator_addr());
        ankou.set_model_resource(0);
        call1(MDL_CT, ankou.model_addr());
        call1(FANM_CT, ankou.anm_chr_addr());
        platform::write_u32(ankou.anm_chr_addr() as usize, crate::platform::rel(ANIM_HOLDER_VT as u32));

        platform::write_u32(ankou.fog_addr() as usize, 0);
        call1(MDL_CT, ankou.unk_5c0_addr());

        ankou.set_unk_600(0);
        platform::write_u32(ankou.controller_a_addr() as usize, VTABLE_803295D8);
        ankou.set_unk_608(0);
        ankou.set_unk_60c(0);
        call1(M_ALLOCATOR_CT, ankou.unk_610_addr());
        platform::write_u32(ankou.controller_a_addr() as usize, VTABLE_80329578);
        ankou.set_unk_62c(0);

        platform::write_u32(ankou.controller_b_addr() as usize, VTABLE_803295D8);
        ankou.set_unk_634(0);
        ankou.set_unk_638(0);
        call1(M_ALLOCATOR_CT, ankou.unk_63c_addr());
        platform::write_u32(ankou.controller_b_addr() as usize, VTABLE_80329518);
        ankou.set_unk_658(0);

        ankou.set_jitter_x(f32::from_bits(platform::read_u32(crate::platform::rel(JITTER_SEED))));
        ankou.set_jitter_y(f32::from_bits(crate::game::layouts::AgTblJitterSeed::at(crate::platform::rel(JITTER_SEED)).word_4()));
        ankou.set_jitter_z(f32::from_bits(crate::game::layouts::AgTblJitterSeed::at(crate::platform::rel(JITTER_SEED)).word_8()));

        call1(M_HEAP_ALLOCATOR_CT, ankou.unk_684_addr());
        ankou.set_step_object(VTABLE_80317860);
        ankou.set_lane_cap(read_f32(crate::platform::rel(F32_80B2BF50)));
        ankou.set_unk_6b4(0);
        ankou.set_unk_6b8(0);
    }
    // observed: the epilogue save fragment 0x802DCDC0 is not a real call.
    actor
}

/// Binds `g3d/ankou.brres`, the `ankou` node and its `swim` clip.
///
/// The `+0x524` model block is reset first, the bundle is resolved through
/// `0x800DF180`, the `ankou` node is looked up (`0x80239E30`) and bound to the
/// `+0x544` holder (`0x80169D90`). The `swim` clip then goes through the
/// `+0x584` animation holder (`0x801650D0`/`0x801651F0`), the blend is set to
/// `1.0` and [`chochin_ankoh_build_fog_animator_80a34240`] builds the `+0x5BC` fog animator.
///
/// # Original
/// - Ghidra: `FUN_80a33230` at `0x80A33230` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33230_FUN_80a33230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Loads one model bundle, fills `+0x540`, `+0x544`, `+0x584` and the
/// `+0x5BC` fog animator.
///
/// # Safety
/// The model block `+0x524` must be constructible and the bundle must exist
/// in the resource archive.
///
/// # Confidence
/// medium - the call order and every offset are literal; the two model/clip
/// roles follow the `ankou`/`swim` strings and the shared binder shape.
pub unsafe fn chochin_ankoh_bind_model_clip_and_fog_80a33230(this: usize) {
    let ankou = DaEnChochinAnkoh::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        ankou.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        (platform::read_u32(DAT_8042A038) as usize + 4) as u32,
        crate::platform::rel(NODE_ANKOU) as u32,
        crate::platform::rel(BUNDLE_ANKOU) as u32,
    );
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_model_resource(model);

    let mut node = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_MDL, (this + DaEnChochinAnkoh::OFFSET_MODEL_RESOURCE) as u32, crate::platform::rel(NODE_ANKOU) as u32));
    call6(
        MDL_CREATE,
        ankou.model_addr(),
        ((node.as_mut_ptr() as *mut u32)) as usize as u32,
        ankou.heap_allocator_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, ankou.model_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnChochinAnkoh::OFFSET_MODEL_RESOURCE) as u32, crate::platform::rel(CLIP_SWIM) as u32);
    let mut node_arg = crate::platform::GuestLocal::new( *node);
    let mut clip_arg = crate::platform::GuestLocal::new( clip);
    call5(
        ANM_CHR_CREATE,
        ankou.anm_chr_addr(),
        ((node_arg.as_mut_ptr() as *mut u32)) as usize as u32,
        ((clip_arg.as_mut_ptr() as *mut u32)) as usize as u32,
        ankou.heap_allocator_addr(),
        0,
    );
    let mut attach = crate::platform::GuestLocal::new( clip);
    call4(
        ANM_CHR_SET_ANM,
        ankou.anm_chr_addr(),
        ankou.model_addr(),
        ((attach.as_mut_ptr() as *mut u32)) as usize as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(F32_80B2BFD4)) as f64,
        ankou.model_addr(),
        ankou.anm_chr_addr(),
    );

    platform::in_frame(crate::platform::rel(0x80A3_4240u32), || chochin_ankoh_build_fog_animator_80a34240(ankou.fog_addr() as usize, ankou.heap_allocator_addr() as usize));
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, ankou.heap_allocator_addr());
}

/// Rewrites the two side tables and runs the class's first state step.
///
/// The `0x80B3D510` pair becomes `{0.5, -0.5}` and `0x80B3D518` becomes
/// `{0.25, -0.25}`. Slot `+0x10` of the `+0x394` holder then runs. Bit 28 of
/// the spawn word `+4` selects the plain base step `0x80064F50(this, 0)` or
/// the leash test [`chochin_ankoh_delete_when_far_from_screen_center_80a339f0`]; the body always reports `1`.
///
/// # Original
/// - Ghidra: `FUN_80a33350` at `0x80A33350` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33350_FUN_80a33350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Four data stores, one virtual call and one branch into the base step.
///
/// # Safety
/// The `+0x394` holder's vtable must be readable.
///
/// # Confidence
/// medium - the stores and the bit test are literal; the receiver of the
/// `+0x10` slot is `// inferred:` as the holder itself because the export
/// prints the call with no arguments.
pub unsafe fn da_en_chochin_ankoh_execute(this: usize) -> u32 {
    let fbase = FBase::at(this);
    write_f32(crate::platform::rel(TABLE_80B3D510), read_f32(crate::platform::rel(F32_80B2BF58)));
    crate::game::layouts::AgTblTable80b3d510::at(crate::platform::rel(TABLE_80B3D510)).set_word_4_f32(-read_f32(crate::platform::rel(F32_80B2BF58)));
    write_f32(crate::platform::rel(TABLE_80B3D518), read_f32(crate::platform::rel(F32_80B2BF5C)));
    crate::game::layouts::AgTblTable80b3d518::at(crate::platform::rel(TABLE_80B3D518)).set_word_4_f32(-read_f32(crate::platform::rel(F32_80B2BF5C)));

    invoke_slot(this + STATE_MGR, 0x10);

    if (fbase.params() >> 0x1C) & 1 == 0 {
        call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, this as u32, 0);
    } else {
        platform::in_frame(crate::platform::rel(0x80A3_39F0u32), || chochin_ankoh_delete_when_far_from_screen_center_80a339f0(this));
    }
    1
}

/// Copies the joint-3 and joint-6 matrices into the `+0x6BC`/`+0x6CC` blocks.
///
/// `0x80168180` reads one 52-byte joint matrix from the `+0x544` holder and
/// `0x8016F130` stores it at the destination.
///
/// # Original
/// - Ghidra: `FUN_80a33470` at `0x80A33470` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33470_FUN_80a33470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Writes 48 bytes at `+0x6BC` and 48 bytes at `+0x6CC`.
///
/// # Safety
/// The model holder at `+0x544` must be bound and carry those joints.
///
/// # Confidence
/// high - both joint indices, both destinations and the scratch size are
/// literal.
pub unsafe fn chochin_ankoh_copy_joint3_and_joint6_positions_80a33470(this: usize) {
    let ankou = DaEnChochinAnkoh::at(this);
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        ankou.model_addr(),
        3,
        matrix.as_mut_ptr() as usize as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_mut_ptr() as usize as u32,
        (this + DaEnChochinAnkoh::OFFSET_UNK_6BC) as u32,
    );
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        ankou.model_addr(),
        6,
        matrix.as_mut_ptr() as usize as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_mut_ptr() as usize as u32,
        (this + DaEnChochinAnkoh::OFFSET_EFFECT_X) as u32,
    );
}

/// Rearms the `+0x67C` timer when it has run out.
///
/// # Original
/// - Ghidra: `FUN_80a337e0` at `0x80A337E0` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a337e0_FUN_80a337e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Writes `0x1A` (`26`) to `+0x67C` while the old value is `<= 0`.
///
/// # Safety
/// None beyond a valid `this`.
///
/// # Confidence
/// high - the guard and the single store are literal.
pub unsafe fn chochin_ankoh_rearm_timer_80a337e0(this: usize) {
    if (crate::game::layouts::DaEnChochinAnkoh::at(this as usize).rearm_timer() as i32) > 0 {
        return;
    }
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_rearm_timer(0x1A);
}

/// Range test around the actor's position (`// inferred:` from the two limit
/// pairs).
///
/// The two halfwords `10000` and `0xD8F0` (as `i16`, `-10000`) form the local
/// limit pair and `0x80B2BF90` holds `{0x0400, 0xFC00}` (`Ã‚±1024`). Both are
/// handed to `0x80097B30`, whose answer is normalised to `0`/`1`.
///
/// # Original
/// - Ghidra: `FUN_80a33920` at `0x80A33920` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33920_FUN_80a33920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor being tested.
///
/// # Returns
/// `1` when `0x80097B30` reports a hit, `0` otherwise.
///
/// # Side effects
/// None; the two descriptors are read-only.
///
/// # Safety
/// `0x80097B30` must accept the three arguments printed at the call site.
///
/// # Confidence
/// medium - the constants and the normalisation are literal; the callee's
/// exact meaning is not established, so it stays an address.
pub unsafe fn chochin_ankoh_step_turn_within_angle_band_80a33920(this: usize) -> u32 {
    let mut bounds = crate::platform::GuestLocal::new( [10_000u16, 0xD8F0u16]);
    let hit = call3(
        FN_80097B30,
        this as u32,
        bounds.as_mut_ptr() as usize as u32,
        crate::platform::rel(RANGE_PAIR) as u32,
    );
    if hit != 0 {
        1
    } else {
        0
    }
}

/// Points the `+0x100` angle at a horizontal direction, offset by side.
///
/// When `+0x348` is `0` the angle is `0x801611C0(x, z) - 0x4000`; otherwise it
/// is `0x801611C0(x, -z) + 0x4000`. `0x8015F4F0` then writes the angle to
/// `+0x100` with the requested blend step. The first helper is an
/// angle-from-two-floats helper; its exact identity is not established in this
/// lane, so it stays an address call.
///
/// # Original
/// - Ghidra: `FUN_80a33970` at `0x80A33970` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33970_FUN_80a33970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
/// - `direction`: address of two `f32` values `{x, z}`.
/// - `blend`: maximum step handed to `0x8015F4F0` (`0x100` in both callers).
///
/// # Side effects
/// Writes the `+0x100` halfword angle.
///
/// # Safety
/// `direction` must point at two readable floats and the angle helper must be
/// callable.
///
/// # Confidence
/// medium - both angle offsets and the two two-double argument lists are
/// literal; the helper at `0x801611C0` is identified only by its shape.
pub unsafe fn chochin_ankoh_chase_angle_x_toward_direction_80a33970(this: usize, direction: usize, blend: u32) {
    let body = DBaseActor::at(this);
    let x = read_f32(direction);
    let z = read_f32(direction + 4);
    let angle = if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        (call2_f64_f64(C_M_ATAN2S, x as f64, z as f64) as i16).wrapping_sub(0x4000)
    } else {
        (call2_f64_f64(C_M_ATAN2S, x as f64, -(z as f64)) as i16).wrapping_add(0x4000)
    };
    call3(
        S_LIB_CHASE_ANGLE,
        body.angle().addr,
        angle as i16 as i32 as u32,
        blend,
    );
}

/// Retires the actor once the target has run outside its leash.
///
/// `0x800B30C0` returns the per-frame world step; the actor's `+0xAC` offset
/// minus that step is the distance term. The reach is
/// `96.0 + 0.5 * *(f32*)(0x80429E00 + 0x40)`. When the absolute distance
/// reaches it, the per-side sign from `0x8042C1A0` is multiplied by the signed
/// distance and `0x80162510` retires the actor when the product is `>= 0`.
///
/// # Original
/// - Ghidra: `FUN_80a339f0` at `0x80A339F0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a339f0_FUN_80a339f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// May call the retire helper on itself; nothing local is written.
///
/// # Safety
/// The `main.dol` globals `0x80429E00` and `0x8042C1A0` must be readable.
///
/// # Confidence
/// low - the shape is literal, but `CONCAT44(0x43300000, x) - 2^52` is the
/// compiler's integer-to-double conversion and the export prints only half of
/// the `f64` constant, so the sign values are reconstructed from the bit
/// pattern rather than read from prose.
pub unsafe fn chochin_ankoh_delete_when_far_from_screen_center_80a339f0(this: usize) {
    let step = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X);
    let distance = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - step;
    // observed: `fmuls` then `fadds`, each rounded to single.
    let reach = read_f32(crate::platform::rel(F32_80B2BFD0))
        + read_f32(crate::platform::rel(F32_80B2C014)) * read_f32(platform::read_u32(DATA_80429E00) as usize + 0x40);
    if reach <= distance.abs() {
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let sign = crate::game::layouts::AgTblDat8042c1a0::at(DAT_8042C1A0).item_0_u8((side) as usize) as i8 as f32;
        if 0.0 <= sign * distance {
            call1(F_BASE_DELETE_REQUEST, this as u32);
        }
    }
}

/// Re-applies a clip to the `+0x584` holder and sets its blend.
///
/// The clip is looked up by name on the `+0x540` model resource, attached to
/// the `+0x544` model holder through `0x801651F0`, and `0x80169F80` applies
/// the rate.
///
/// # Original
/// - Ghidra: `FUN_80a33ab0` at `0x80A33AB0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33ab0_FUN_80a33ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: the blend value handed to `0x80169F80` (a promoted `f32`).
/// - `this`: the `ankou` actor.
/// - `clip_name`: the clip requested by the caller (`swim` or `wait`). The
///   export prints the prototype without this parameter even though all three
///   call sites pass it in `r5`; the lookup call below shows the missing slot.
///
/// # Side effects
/// Rebinds the `+0x584` animation and its blend.
///
/// # Safety
/// The model resource `+0x540` must carry the named clip.
///
/// # Confidence
/// medium - the offsets and the three calls are literal; the third parameter
/// is recovered from the call sites, not from the prototype.
pub unsafe fn chochin_ankoh_set_chr_clip_with_blend_80a33ab0(rate: f64, this: usize, clip_name: usize) {
    let ankou = DaEnChochinAnkoh::at(this);
    let mut animation = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnChochinAnkoh::OFFSET_MODEL_RESOURCE) as u32, clip_name as u32));
    call4(
        ANM_CHR_SET_ANM,
        ankou.anm_chr_addr(),
        ankou.model_addr(),
        ((animation.as_mut_ptr() as *mut u32)) as usize as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        rate,
        ankou.model_addr(),
        ankou.anm_chr_addr(),
    );
}

/// Builds the `ankou_fog` animator inside the `+0x5BC` sub-object.
///
/// `+0x0` receives the `g3d/ankou.brres` bundle, `+0x4` a `0x32C`-byte model
/// holder bound to the `ankou_fog` node, `+0x44`/`+0x48` the first fog clip
/// pair and `+0x74` the second pair. The `+0x18` slot of the holder is invoked
/// with the second pair before `0x80166310` sets its weight to `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80a34240` at `0x80A34240` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a34240_FUN_80a34240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `sub`: the `+0x5BC` fog sub-object.
/// - `model_block`: the actor's `+0x524` model block, passed on to every
///   holder constructor.
///
/// # Side effects
/// Allocates one model holder and four clip records inside `sub`.
///
/// # Safety
/// `sub` must be `0xA4` writable bytes and the bundle must be loadable.
///
/// # Confidence
/// medium - the export prints `void FUN_80a34240(void)` because both arguments
/// were consumed by the prologue-save fragment, but the single call site
/// passes `(this + 0x5BC, this + 0x524)` and the body uses exactly those two
/// receivers.
pub unsafe fn chochin_ankoh_build_fog_animator_80a34240(sub: usize, model_block: usize) {
    let sub_record = AgContactRecord::at(sub);
    let fog_obj = AnkouFog::at(sub);
    // observed: 0x802DCD74 is the compiler prologue-save fragment; its two
    // printed results are the two arguments above.
    let model = call3(
        D_RES_GET_RES,
        (platform::read_u32(DAT_8042A038) as usize + 4) as u32,
        crate::platform::rel(NODE_ANKOU) as u32,
        crate::platform::rel(BUNDLE_ANKOU) as u32,
    );
    platform::write_u32(sub, model);

    let mut node = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_MDL, sub as u32, crate::platform::rel(NODE_ANKOU_FOG) as u32));
    call6(
        MDL_CREATE,
        (sub + 4) as u32,
        ((node.as_mut_ptr() as *mut u32)) as usize as u32,
        model_block as u32,
        0x32C,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (sub + 4) as u32);

    let mut first_clip = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_ANM_TEX_SRT, sub as u32, crate::platform::rel(NODE_ANKOU_FOG) as u32));
    fog_obj.set_fog_clip(*first_clip);
    let mut node_word = crate::platform::GuestLocal::new( *node);
    call6(
        ANM_TEX_SRT_CREATE,
        fog_obj.fog_node_a_addr(),
        ((node_word.as_mut_ptr() as *mut u32)) as usize as u32,
        ((first_clip.as_mut_ptr() as *mut u32)) as usize as u32,
        model_block as u32,
        0,
        1,
    );
    let mut attach = crate::platform::GuestLocal::new( fog_obj.fog_clip());
    call5(
        ANM_TEX_SRT_SET_ANM,
        fog_obj.fog_node_a_addr(),
        (sub + 4) as u32,
        ((attach.as_mut_ptr() as *mut u32)) as usize as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(F32_80B2BFD4)) as f64,
        (sub + 4) as u32,
        fog_obj.fog_node_a_addr(),
    );

    let second_clip = call2(RES_FILE_GET_RES_ANM_CLR, sub as u32, crate::platform::rel(NODE_ANKOU_FOG) as u32);
    let mut second_word = crate::platform::GuestLocal::new( second_clip);
    let mut node_word = crate::platform::GuestLocal::new( *node);
    call6(
        ANM_MAT_CLR_CREATE,
        fog_obj.fog_node_b_addr(),
        ((node_word.as_mut_ptr() as *mut u32)) as usize as u32,
        ((second_word.as_mut_ptr() as *mut u32)) as usize as u32,
        model_block as u32,
        0,
        1,
    );
    let mut attach = crate::platform::GuestLocal::new( second_clip);
    call5(
        ANM_MAT_CLR_SET_ANM,
        fog_obj.fog_node_b_addr(),
        (sub + 4) as u32,
        ((attach.as_mut_ptr() as *mut u32)) as usize as u32,
        0,
        0,
    );

    let holder_vtable = sub_record.owner() as usize;
    call2(
        platform::read_u32(holder_vtable + 0x18) as usize,
        (sub + 4) as u32,
        fog_obj.fog_node_b_addr(),
    );
    call3_f64(
        ANM_MAT_CLR_SET_RATE,
        read_f32(crate::platform::rel(F32_80B2BFD4)) as f64,
        fog_obj.fog_node_b_addr(),
        0,
    );
}

/// Rebuilds the `+0x4` transform of the `+0x5BC` fog object from a position.
///
/// The three floats are rotated by `0x80064AF0` with no angle triples,
/// converted into a matrix by `0x801C0BD0`, and committed to the holder at
/// `+0x4` with the stored offset at `+0xA0`.
///
/// # Original
/// - Ghidra: `FUN_80a343b0` at `0x80A343B0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a343b0_FUN_80a343b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `+0x5BC` fog sub-object.
/// - `position`: address of the three `f32` world coordinates.
///
/// # Side effects
/// Writes the sub-object's transform matrix.
///
/// # Safety
/// `position` must point at three readable floats and the holder at `+0x4`
/// must be constructed.
///
/// # Confidence
/// high - the scratch matrix, the three helper calls and the offset source
/// are literal.
pub unsafe fn chochin_ankoh_fog_set_position_matrix_80a343b0(this: usize, position: usize) {
    let mut direction = crate::platform::GuestLocal::new( [
        read_f32(position),
        read_f32(position + 4),
        read_f32(position + 8),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        direction.as_mut_ptr() as usize as u32,
        0,
        1,
    );
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        direction[0] as f64,
        direction[1] as f64,
        direction[2] as f64,
        matrix.as_mut_ptr() as usize as u32,
    );
    call2(
        SCN_LEAF_SET_LOCAL_MTX,
        (this + 4) as u32,
        matrix.as_mut_ptr() as usize as u32,
    );
    call2(SCN_LEAF_SET_SCALE, (this + 4) as u32, (this + DBaseActor::OFFSET_MATRIX + 36) as u32);
    call2(SCN_LEAF_CALC, (this + 4) as u32, 0);
}

/// Second deleting destructor of the `ankou` class.
///
/// # Original
/// - Ghidra: `FUN_80a348c0` at `0x80A348C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a348c0_FUN_80a348c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the actor being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed `0x6E0`-byte actor.
///
/// # Confidence
/// high - the body is byte-identical to [`chikuwa_release_state_object_80a32d90`].
pub unsafe fn chochin_ankoh_release_state_object_80a348c0(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// Second copy of the `0x802DCBFC` forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a349e0` at `0x80A349E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a349e0_FUN_80a349e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn s_f_state_id_da_en_chochin_ankoh_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Third copy of the `0x802DCBFC` forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a34a10` at `0x80A34A10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a34a10_FUN_80a34a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_chikuwa_execute_state`].
pub unsafe fn s_f_state_id_da_en_chochin_ankoh_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Matrix refresh with the two `(0, +10, -4)` / `(0, -10, +4)` translates.
///
/// # Original
/// - Ghidra: `FUN_80a33630` at `0x80A33630` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33630_FUN_80a33630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` position, `+0x100..+0x104` angles,
///   `+0x7C` scratch matrix, `+0x544` render holder and `+0x464..+0x46C` the
///   offset vector.
///
/// # Side effects
/// Applies yaw, the `(0, +10, -4)` translate, pitch, roll, the `(0, -10, +4)`
/// translate, then copies the matrix into `+0x544` and runs `0x80A33470`.
///
/// # Safety
/// The actor and its render holder must be live.
///
/// # Confidence
/// medium - the instruction order is literal; the field roles are inferred from
/// the sibling matrix builders.
pub unsafe fn chochin_ankoh_build_body_matrix_with_offsets_80a33630(this: usize) {
    let ankou = DaEnChochinAnkoh::at(this);
    let body = DBaseActor::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    // 0x80A336B8: rotation order is Y, translate, X, Z, translate.
    call4_f64_f64_f64(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        body.matrix_addr(),
    );
    w130_rotate(body.matrix_addr() as usize, M_MTX_YROT_M, angles[1]);

    let mut offset_forward = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        read_f32(crate::platform::rel(ZERO)) as f64,
        read_f32(crate::platform::rel(DATA_80B2BFD8)) as f64,
        read_f32(crate::platform::rel(DATA_80B2BFDC)) as f64,
        offset_forward.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        offset_forward.as_ptr() as u32,
        body.matrix_addr(),
    );

    w130_rotate(body.matrix_addr() as usize, M_MTX_XROT_M, angles[0]);
    w130_rotate(body.matrix_addr() as usize, M_MTX_ZROT_M, angles[2]);

    let mut offset_back = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        PSMTX_TRANS,
        read_f32(crate::platform::rel(ZERO)) as f64,
        -read_f32(crate::platform::rel(DATA_80B2BFD8)) as f64,
        -read_f32(crate::platform::rel(DATA_80B2BFDC)) as f64,
        offset_back.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        offset_back.as_ptr() as u32,
        body.matrix_addr(),
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, ankou.model_addr(), body.matrix_addr());
    let mut offset = crate::platform::GuestLocal::new( [
        crate::game::layouts::DEn::at(this as usize).boyo_scale().x().to_bits(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().y().to_bits(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().z().to_bits(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        ankou.model_addr(),
        offset.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, ankou.model_addr(), 0);
    call1(crate::platform::rel(W131_FN_80A33470), this as u32);
}

/// Effect emitter with layer `2` and count `4`.
///
/// # Original
/// - Ghidra: `FUN_80a337c0` at `0x80A337C0` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a337c0_FUN_80a337c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6CC`/`+0x6D0` are the effect position.
///
/// # Side effects
/// Tail-branches to `0x80078470` with `r3 = *(u32*)0x80429DD0`, `r4 = 2` and
/// `r5 = 4`.
///
/// # Safety
/// The actor and the effect manager must be live.
///
/// # Confidence
/// high - `mr r6,r3` keeps the actor, and both literals and both `lfs` offsets
/// are decoded from the ELF. The entry is also reached through the 4-byte
/// `b 0x80A337C0` thunk at `0x80A337B0`, translated as [`forward_80a337b0`].
pub unsafe fn chochin_ankoh_call_80078470_at_effect_position_80a337c0(this: usize) {
    let x = crate::game::layouts::DaEnChochinAnkoh::at(this as usize).effect_x();
    let y = crate::game::layouts::DaEnChochinAnkoh::at(this as usize).effect_y();
    let manager = platform::read_u32(PTR_80429DD0);
    let _ = w139_call5_f32x2(W139_FN_80078470, x, y, manager, 2, 4);
}

// --- 132b.3 `0x80A334D0` `ankou` per-frame step -----------------------------

/// Per-frame step of the `ankou` actor built by `da_en_chochin_ankoh_c_class_init`.
///
/// The model matrix is refreshed by [`chochin_ankoh_build_body_matrix_with_offsets_80a33630`]. While `+0x390` is clear and
/// the SDA flag byte allows it, the spawn thunk `0x80A337B0` (a tail call to
/// `0x80078470` with the two `+0x6CC`/`+0x6D0` radii) arms the spawn and
/// [`chochin_ankoh_rearm_timer_80a337e0`] resets the timer. The `+0x6C8` counter then advances toward
/// `185.0` and is clamped, the derived lane record `+0x6A4..+0x6B0` is rebuilt
/// from the authoritative `+0x6BC..+0x6C4` triple, the `+0x6A0` sub-object is
/// stepped through its `+0x0C` slot, the jitter triple is re-derived from the
/// BSS block, and the `+0x5BC` direction write receives the position lifted by
/// `96.0`.
///
/// # Original
/// - Ghidra: `FUN_80a334d0` at `0x80A334D0` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a334d0_FUN_80a334d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x6E0`-byte `ankou` actor; `+0x390` spawn gate, `+0x6A0`
///   sub-object, `+0x6A4..+0x6B0` lane record, `+0x6BC..+0x6C4` position,
///   `+0x6C8` timer, `+0x65C..+0x664` jitter offsets.
///
/// # Side effects
/// Steps the model and the `+0x6A0` sub-object, rewrites the lane record, the
/// timer, the jitter triple and the `+0x5BC` direction target, and may play the
/// spawn sound.
///
/// # Safety
/// `this` and both sub-object vtables must be live; `0x80B701C0..C8` is BSS
/// written by the class constructor.
///
/// # Confidence
/// high - both clamp edges, the two lane offsets, the `96.0` probe and the three
/// BSS reads are literal; the jitter copy is an identity (`+0.0`) kept as-is.
pub unsafe fn da_en_chochin_ankoh_final_update(this: usize) {
    let act = DActor::at(this);
    let ankou = DaEnChochinAnkoh::at(this);
    platform::in_frame(crate::platform::rel(0x80A3_3630u32), || chochin_ankoh_build_body_matrix_with_offsets_80a33630(this));
    if !act.unk_390() && call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 1) != 0 {
        // 0x80A337B0 is a 4-byte `b` thunk to 0x80A337C0, which tail-calls
        // 0x80078470(*(0x80429DD0), 2, +0x6CC, +0x6D0, 4).
        call1(crate::platform::rel(0x80A3_37B0), this as u32);
        chochin_ankoh_rearm_timer_80a337e0(this);
    }

    let cap = read_f32(crate::platform::rel(TIMER_CAP));
    let timer = crate::game::layouts::DaEnChochinAnkoh::at(this as usize).counter();
    if timer < cap {
        let next = timer + read_f32(crate::platform::rel(TIMER_STEP));
        crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_counter(next);
        if next > cap {
            crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_counter(cap);
        }
    }

    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_lane_x(crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_6bc() + read_f32(crate::platform::rel(LANE_OFFSET_X)));
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_lane_y(crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_6c0() + read_f32(crate::platform::rel(LANE_OFFSET_Z)));
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_lane_z(crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_6c4());
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_lane_cap(cap);

    let sub_vtable = crate::game::layouts::DaEnChochinAnkoh::at(this as usize).step_object() as usize;
    call1(platform::read_u32(sub_vtable + 0xC) as usize, (this + DaEnChochinAnkoh::OFFSET_STEP_OBJECT) as u32);

    let zero = read_f32(crate::platform::rel(ZERO));
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_jitter_x((read_f32(crate::platform::rel(JITTER_SEED)) as f64 + zero as f64) as f32);
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_jitter_y((read_f32(crate::platform::rel(0x80B7_01C4)) as f64 + zero as f64) as f32);
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_jitter_z((read_f32(crate::platform::rel(0x80B7_01C8)) as f64 + zero as f64) as f32);

    let mut probe = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_6bc().to_bits(),
        crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_6c0().to_bits(),
        (crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_6c4() + read_f32(crate::platform::rel(BASE_96))).to_bits(),
    ]);
    platform::in_frame(crate::platform::rel(0x80A3_43B0u32), || chochin_ankoh_fog_set_position_matrix_80a343b0(ankou.fog_addr() as usize, probe.as_mut_ptr() as usize));
}

// --- 137f.3 `0x80A337B0` four-byte alias of `0x80A337C0` --------------------

/// Four-byte alias: `b 0x80A337C0`, the layer-`2`/count-`4` effect emitter.
///
/// The target is translated as [`chochin_ankoh_call_80078470_at_effect_position_80a337c0`], so the alias is exactly a tail
/// call with the incoming `r3`.
///
/// # Original
/// - Ghidra: `thunk_FUN_80a337c0` at `0x80A337B0` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a337b0_thunk_FUN_80a337c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor, forwarded unchanged.
///
/// # Side effects
/// Identical to [`chochin_ankoh_call_80078470_at_effect_position_80a337c0`]: one `0x80078470` effect request.
///
/// # Safety
/// Same requirement as [`chochin_ankoh_call_80078470_at_effect_position_80a337c0`].
///
/// # Confidence
/// high - the whole body is the single `b 0x80A337C0` word `0x48000010`.
pub unsafe fn forward_80a337b0(this: usize) {
    chochin_ankoh_call_80078470_at_effect_position_80a337c0(this);
}
