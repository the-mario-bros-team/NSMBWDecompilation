//! `dEnBossKoopaJrBase_c`: 29 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{RecDEnBossKoopaJrBasePartner, RecSFStateVirtualIdDEnBossKoopaJrBaseSuperIdNode};
use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEnBoss, DEnBossKoopaJrBase};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8009B980
// ---------------------------------------------------------------------------

/// Converts the present step through the `+0x408` slot and applies it to the
/// `+0x102` animation channel.
///
/// # Original
/// - Ghidra: `FUN_8009b980` at `0x8009B980` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009b980_FUN_8009b980.c`
/// - observed: `sVar1 = (**(code **)(*(int *)(param_1 + 0x60) + 0x408))();` and
///   `FUN_8015f4f0(param_1 + 0x102,(int)sVar1,param_2);`.
///
/// # Arguments
/// - `this`: actor; `+0x60` is its vtable and `+0x102` the animation state.
/// - `value`: forwarded unchanged as the third argument.
///
/// # Side effects
/// One virtual call and one `0x8015F4F0` update of the animation channel.
///
/// # Safety
/// `this + 0x60` must hold a live vtable; `this + 0x102` must be a live
/// animation record.
///
/// # Confidence
/// high - both the slot and the `(int)` cast of the returned `short` are
/// literal; the export prints the receiver dropped, so the body restores
/// `r3 = this`.
pub unsafe fn d_en_boss_koopa_jr_base_calc_dir_angle(this: usize, value: u32) -> u32 {
    let raw = platform::call1(actor_method(this, 0x408), this as u32) as u16;
    platform::call3(
        0x8015_F4F0,
        (this + DBaseActor::OFFSET_ANGLE + 0x2) as u32,
        (raw as i16 as i32) as u32,
        value,
    )
}

// ---------------------------------------------------------------------------
// 0x8009BA50
// ---------------------------------------------------------------------------

/// Clears the six `u16` slots at `+0x758..+0x762`.
///
/// # Original
/// - Ghidra: `FUN_8009ba50` at `0x8009BA50` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009ba50_FUN_8009ba50.c`
/// - observed: six consecutive `*(undefined2 *)(param_1 + 0x758 + 2*n) = 0;`
///   stores, stride `2`, last one at `+0x762`.
///
/// # Arguments
/// - `this`: actor whose six halfword slots are reset.
///
/// # Side effects
/// Writes `+0x758`, `+0x75A`, `+0x75C`, `+0x75E`, `+0x760`, `+0x762`.
///
/// # Safety
/// `this` must be writable through `+0x764`.
///
/// # Confidence
/// high - six literal stores with no arithmetic or branches.
pub unsafe fn d_en_boss_koopa_jr_base_clear_neck_angle(this: usize) {
    for step in 0..6usize {
        write_u16(this + DEnBossKoopaJrBase::OFFSET_NECK_ANGLES + step * 2, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x8009BC90
// ---------------------------------------------------------------------------

/// Publishes the `+0x604` transform of a source object into an output matrix.
///
/// # Original
/// - Ghidra: `FUN_8009bc90` at `0x8009BC90` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009bc90_FUN_8009bc90.c`
/// - observed: `FUN_80168180(param_2 + 0x604,0x1e,auStack_38);` then
///   `FUN_8016f130(auStack_38,param_1);` with a `52`-byte stack block.
///
/// # Arguments
/// - `out`: destination matrix pointer.
/// - `this`: source object; `+0x604` is its transform block.
///
/// # Side effects
/// Builds the transform in a `0x34`-byte stack buffer and copies it to `out`.
///
/// # Safety
/// `out` must be writable for `0x34` bytes; `this + 0x604` must be a live
/// transform.
///
/// # Confidence
/// high - the two calls, the mode literal `0x1E` and the `52`-byte buffer are
/// literal.
pub unsafe fn d_en_boss_koopa_jr_base_calc_face_pos(out: u32, this: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32;
 13]);
    platform::call3(
        0x8016_8180,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        0x1E,
        matrix.as_mut_ptr() as u32,
    );
    platform::call2(0x8016_F130, matrix.as_mut_ptr() as u32, out);
}

// ---------------------------------------------------------------------------
// 0x8009BD10
// ---------------------------------------------------------------------------

/// Tests whether the actor's linked player is behind it on the x axis.
///
/// # Original
/// - Ghidra: `FUN_8009bd10` at `0x8009BD10` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009bd10_FUN_8009bd10.c`
/// - observed: the `*(int *)(param_1 + 0x7a4) < 0` early return, the
///   `FUN_8005f900(*(int *)(param_1 + 0x7a4))` lookup, its null test, and
///   `*(float *)(iVar2 + 0xac) <= *(float *)(param_1 + 0xac)`.
///
/// # Arguments
/// - `this`: actor; `+0x7A4` is a player index (`-1` when none) and `+0xAC` its
///   world x.
///
/// # Returns
/// `1` when the player's x is not greater than the actor's, else `0`.
///
/// # Side effects
/// One `0x8005F900` player lookup.
///
/// # Safety
/// `this` must be readable at `+0x7A4`; the returned player at `+0xAC`.
///
/// # Confidence
/// high - the index guard, the lookup and the comparison are literal; the field
/// roles are inferred from the comparison itself.
pub unsafe fn d_en_boss_koopa_jr_base_get_dir_for_atk_target(this: usize) -> u32 {
    let index = DEnBossKoopaJrBase::at(this).player_no();
    if index < 0 {
        return 0;
    }
    let player = platform::call1(0x8005_F900, index as u32) as usize;
    if player == 0 {
        return 0;
    }
    if !(DBaseActor::at(this).pos().x() < DBaseActor::at(player).pos().x()) {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8009BD80
// ---------------------------------------------------------------------------

/// Re-selects one of two motion ids and submits the damage effect.
///
/// # Original
/// - Ghidra: `FUN_8009bd80` at `0x8009BD80` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009bd80_FUN_8009bd80.c`
/// - observed: the `+0x5F8` vtable `+0x18` query, the
///   `(**(code **)(*(int *)(param_1 + 0x544) + 0x24))(param_1 + 0x544, id, 0)`
///   call with `0x4ea`/`0x4eb` selected by that query, the second identical
///   query, and the
///   `FUN_8016c890(s_Wm_jr_damage_80312660,0,param_1 + 0xac,0,0)` submit.
///
/// # Arguments
/// - `this`: actor; `+0x544` is the motion sub-object and `+0x5F8` the state
///   source.
///
/// # Side effects
/// Two state queries, one motion-id publish and (on a non-zero query) the
/// `Wm_jr_damage` effect.
///
/// # Safety
/// `+0x544` and `+0x5F8` must hold live vtable-bearing objects; the effect name
/// at `0x80312660` must be readable.
///
/// # Confidence
/// high - both ids, the three slots and the string argument are literal.
pub unsafe fn d_en_boss_koopa_jr_base_damage_proc(this: usize) {
    let motion = this + DEnBoss::OFFSET_SOUND;
    let motion_vtable = read_u32(motion) as usize;
    let source = DEnBoss::at(this).hit_points() as usize;
    let source_vtable = read_u32(source) as usize;
    let state = platform::call1(read_u32(source_vtable + 0x18) as usize, source as u32);
    let id = if state == 0 { 0x4EA } else { 0x4EB };
    platform::call3(read_u32(motion_vtable + 0x24) as usize, motion as u32, id, 0);
    let state = platform::call1(read_u32(source_vtable + 0x18) as usize, source as u32);
    if state != 0 {
        platform::call5(
            0x8016_C890,
            W84_S_WM_JR_DAMAGE as u32,
            0,
            (this + DBaseActor::OFFSET_POS) as u32,
            0,
            0,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x8009BEB0
// ---------------------------------------------------------------------------

/// Clears the `+0x794` state through the `+0x604` motion channel.
///
/// # Original
/// - Ghidra: `FUN_8009beb0` at `0x8009BEB0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009beb0_FUN_8009beb0.c`
/// - observed: `FUN_80168230(param_1 + 0x604,1,param_1 + 0x794);`.
///
/// # Arguments
/// - `this`: actor; `+0x604` is its motion block and `+0x794` the argument.
///
/// # Side effects
/// One three-argument call to `0x80168230` with mode `1`.
///
/// # Safety
/// `this` must be a live actor readable through `+0x794`.
///
/// # Confidence
/// high - the whole body is the single literal call.
pub unsafe fn d_en_boss_koopa_jr_base_update_root_jnt_pos(this: usize) {
    platform::call3(
        0x8016_8230,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        1,
        (this + DEnBossKoopaJrBase::OFFSET_ROOT_POINT_X) as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x8009BF60
// ---------------------------------------------------------------------------

/// Resets the two `+0x700`/`+0x72C` effect channels, one entry at a time.
///
/// # Original
/// - Ghidra: `FUN_8009bf60` at `0x8009BF60` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009bf60_FUN_8009bf60.c`
/// - observed: the `iVar1 = 0` seed, the `do { ... } while (iVar1 < 2)` loop, the
///   `+0x6b4` guard around `FUN_80166280(param_1 + 0x72c,iVar1)` and the
///   `+0x6b0` guard around `FUN_80167ab0(param_1 + 0x700,iVar1)`.
///
/// # Arguments
/// - `this`: actor; `+0x6B0`/`+0x6B4` are the "channel present" words and
///   `+0x700`/`+0x72C` the two channel objects.
///
/// # Side effects
/// Up to four release calls, two per index.
///
/// # Safety
/// `this` must be readable at `+0x6B4` and `+0x6B0`; the two channel objects
/// must be live when their guard is non-zero.
///
/// # Confidence
/// high - the loop bound and both guards are literal; the channel roles are
/// inferred from the release helpers they are handed to.
pub unsafe fn d_en_boss_koopa_jr_base_update_anm(this: usize) {
    for index in 0..2u32 {
        if DEnBossKoopaJrBase::at(this).clr_anim_name() != 0 {
            platform::call2(0x8016_6280, (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_72C) as u32, index);
        }
        if DEnBossKoopaJrBase::at(this).tex_srt_name() != 0 {
            platform::call2(0x8016_7AB0, (this + DEnBossKoopaJrBase::OFFSET_TEX_SRT_ANIM) as u32, index);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8009BFE0
// ---------------------------------------------------------------------------

/// Stores one byte at `+0x7B6`.
///
/// # Original
/// - Ghidra: `FUN_8009bfe0` at `0x8009BFE0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009bfe0_FUN_8009bfe0.c`
/// - observed: `*(undefined1 *)(param_1 + 0x7b6) = param_2;`.
///
/// # Arguments
/// - `this`: actor.
/// - `value`: byte written to `+0x7B6`.
///
/// # Side effects
/// One byte store.
///
/// # Safety
/// `this + 0x7B6` must be writable.
///
/// # Confidence
/// high - the body is a single literal store.
pub unsafe fn d_en_boss_koopa_jr_base_set_root_visibility(this: usize, value: u8) {
    DEnBossKoopaJrBase::at(this).set_root_visible(value);
}

// ---------------------------------------------------------------------------
// 0x8009BA70
// ---------------------------------------------------------------------------

/// Binds the six `+0x758..+0x762` animation ids to their three channels.
///
/// # Original
/// - Ghidra: `FUN_8009ba70` at `0x8009BA70` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009ba70_FUN_8009ba70.c`
/// - observed: three `FUN_8015f4f0(dest, (int)*(short *)(param_1 + src), mask)`
///   calls: `+0x75C` from `+0x762` with `0x200`, `+0x75A` from `+0x760` with
///   `0x400`, and `+0x758` from `+0x75E` with `0x300`.
///
/// # Arguments
/// - `this`: `Wm_jr` actor; the three id pairs live at `+0x758..+0x762`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three animation-channel binds through `0x8015F4F0`.
///
/// # Safety
/// `this + 0x758 .. this + 0x764` must be readable and writable.
///
/// # Confidence
/// high - the three id/offset/mask triples are literal and in this order.
pub unsafe fn d_en_boss_koopa_jr_base_calc_face_angle(this: usize) {
    platform::call3(
        0x8015_F4F0,
        (this + DEnBossKoopaJrBase::OFFSET_UNK_75C) as u32,
        DEnBossKoopaJrBase::at(this).look_pitch() as i32 as u32,
        0x200,
    );
    platform::call3(
        0x8015_F4F0,
        (this + DEnBossKoopaJrBase::OFFSET_UNK_75A) as u32,
        DEnBossKoopaJrBase::at(this).look_yaw() as i32 as u32,
        0x400,
    );
    platform::call3(
        0x8015_F4F0,
        (this + DEnBossKoopaJrBase::OFFSET_NECK_ANGLES) as u32,
        DEnBossKoopaJrBase::at(this).unk_75e() as i16 as i32 as u32,
        0x300,
    );
}

// ---------------------------------------------------------------------------
// 0x8009BCE0
// ---------------------------------------------------------------------------

/// Folds the `u16` at `+8` into a `0`/`1` result.
///
/// The shifted value `v = (u16_at_8 + 0xFECF) & 0xFFFF` is run through
/// `(!v | 2) - ((2 - v) >> 1)` and only its sign bit is returned, so the
/// function is a predicate on `v`. `// unknown:` the caller that gives `+8` its

/// meaning is outside this lane.
///
/// # Original
/// - Ghidra: `FUN_8009bce0` at `0x8009BCE0` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009bce0_FUN_8009bce0.c`
/// - observed: `uVar1 = *(ushort *)(param_1 + 8) + 0xfecf & 0xffff;` then
///   `return (~uVar1 | 2) - (2 - uVar1 >> 1) >> 0x1f;`.
///
/// # Arguments
/// - `this`: record whose `+8` halfword is tested.
///
/// # Returns
/// `0` or `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 8` must be readable.
///
/// # Confidence
/// high - the whole body is the literal expression; only the field role is
/// unknown.
pub unsafe fn d_en_boss_koopa_jr_base_is_battle_jr(this: usize) -> u32 {
    let value = (read_u16(this + 8) as u32).wrapping_add(0xFECF) & 0xFFFF;
    let half = (2u32.wrapping_sub(value)) >> 1;
    ((!value) | 2).wrapping_sub(half) >> 31
}

// ---------------------------------------------------------------------------
// 0x8009C350
// ---------------------------------------------------------------------------

/// Ends the spin move and reports the result through the `+0x3F4` slot.
///
/// # Original
/// - Ghidra: `FUN_8009c350` at `0x8009C350` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009c350_FUN_8009c350.c`
/// - observed: `FUN_8008c380(param_1 + 0x148);`, the `+0x60` vtable `+0x6C`
///   query that yields the player slot byte, the `uVar7 < 4` guard around
///   `FUN_800e20a0(...,6,uVar7)` and `FUN_800cea20(...,uVar7)`, the `+0x7B0`
///   conditional `FUN_80162d00`/`FUN_80162510` pair, the `+0x120` bit-3 clear,
///   and `FUN_800a4c40(uVar6, fVar3 <= fVar1 - fVar2, 2)`.
///
/// # Arguments
/// - `this`: spinning actor.
/// - `other`: object whose `+0x60` vtable `+0x6C` slot returns the player-slot
///   byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object refresh, up to two notice calls, one player-stat update, the
/// `+0x120` flag clear and one `0x800A4C40` report. The two `r2` floats are
/// read from `0x8042CC88`/`0x8042CC8C`.
///
/// # Safety
/// `this + 0x148`, `this + 0x7B0` and `other + 0x60` must be readable; the
/// vtable slots `+0x6C` and `+0x3F4` must be callable.
///
/// # Confidence
/// medium - every call and store is literal, but the two `r2` floats and the
/// meaning of the `+0x7B0` object are inferred.
pub unsafe fn d_en_boss_koopa_jr_base_set_star_dead(this: usize, other: usize) {
    platform::call1(0x8008_C380, (this + DActor::OFFSET_CC) as u32);
    let kind_ptr = platform::call1(actor_method(other, 0x6C), other as u32) as usize;
    let slot = read_u8(kind_ptr) as u32;
    if slot < 4 {
        call2_f64_ptr4(
            0x800E_20A0,
            read_f32(W92_F_SAMPLE_X) as f64,
            read_f32(W69_F_SAMPLE_Y) as f64,
            read_u32(W69_G_NOTICE_OWNER),
            this as u32,
            6,
            slot,
        );
        platform::call2(0x800C_EA20, read_u32(W48_G_PLAYER_STATS), slot);
    }
    let active = if DEnBossKoopaJrBase::at(this).base_id() == 0 {
        0
    } else {
        platform::call1(0x8016_2D00, DEnBossKoopaJrBase::at(this).base_id())
    };
    if active != 0 {
        // observed: `r3` still holds the `0x80162D00` result.
        platform::call1(0x8016_2510, active);
    }
    let x = DBaseActor::at(this as usize).pos().x();
    let offset = DEnBossKoopaJrBase::at(this).spawn_x();
    let threshold = read_f32(W92_F_FALL_STEP);
    DBaseActor::at(this as usize)
        .set_flags_120(DBaseActor::at(this as usize).flags_120() & 0xFFFF_FFF7);
    let target = platform::call1(actor_method(this, 0x3F4), this as u32);
    platform::call3(0x800A_4C40, target, (!(x - offset < threshold)) as u32, 2);
}

// ---------------------------------------------------------------------------
// 0x8009C530
// ---------------------------------------------------------------------------

/// Sibling of [`d_en_boss_koopa_jr_base_set_star_dead`] that reports the spin state as `0`.
///
/// # Original
/// - Ghidra: `FUN_8009c530` at `0x8009C530` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009c530_FUN_8009c530.c`
/// - observed: the same body as `0x8009C350` down to the final
///   `FUN_800a4c40(uVar6, fVar3 <= fVar1 - fVar2, 0);`, i.e. only the last
///   literal differs (`0` instead of `2`).
///
/// # Arguments
/// - `this`: spinning actor.
/// - `other`: object whose `+0x60` vtable `+0x6C` slot returns the player-slot
///   byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`d_en_boss_koopa_jr_base_set_star_dead`], with state `0` in the final report.
///
/// # Safety
/// Same contract as [`d_en_boss_koopa_jr_base_set_star_dead`].
///
/// # Confidence
/// medium - the body is the literal sibling of `0x8009C350`; the same two
/// inferred `r2` floats are involved.
pub unsafe fn d_en_boss_koopa_jr_base_set_fumi_dead(this: usize, other: usize) {
    platform::call1(0x8008_C380, (this + DActor::OFFSET_CC) as u32);
    let kind_ptr = platform::call1(actor_method(other, 0x6C), other as u32) as usize;
    let slot = read_u8(kind_ptr) as u32;
    if slot < 4 {
        call2_f64_ptr4(
            0x800E_20A0,
            read_f32(W92_F_SAMPLE_X) as f64,
            read_f32(W69_F_SAMPLE_Y) as f64,
            read_u32(W69_G_NOTICE_OWNER),
            this as u32,
            6,
            slot,
        );
        platform::call2(0x800C_EA20, read_u32(W48_G_PLAYER_STATS), slot);
    }
    let active = if DEnBossKoopaJrBase::at(this).base_id() == 0 {
        0
    } else {
        platform::call1(0x8016_2D00, DEnBossKoopaJrBase::at(this).base_id())
    };
    if active != 0 {
        // observed: `r3` still holds the `0x80162D00` result.
        platform::call1(0x8016_2510, active);
    }
    let x = DBaseActor::at(this as usize).pos().x();
    let offset = DEnBossKoopaJrBase::at(this).spawn_x();
    let threshold = read_f32(W92_F_FALL_STEP);
    DBaseActor::at(this as usize).set_flags_120(DBaseActor::at(this as usize).flags_120() & 0xFFFF_FFF7);
    let target = platform::call1(actor_method(this, 0x3F4), this as u32);
    platform::call3(0x800A_4C40, target, (threshold <= x - offset) as u32, 0);
}

// ---------------------------------------------------------------------------
// 0x8009C650
// ---------------------------------------------------------------------------

/// Submits the two damage-spin effects at the actor position.
///
/// # Original
/// - Ghidra: `FUN_8009c650` at `0x8009C650` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009c650_FUN_8009c650.c`
/// - observed: the stack point built from `+0xAC`/`+0xB0`/`+0xB4`, the
///   three-word vector at `r2-0x6E4C`, the
///   `+0xB1C` vtable `+0xA0` call with
///   `s_Wm_jr_damagespin02_80312670` and both pointers, the
///   `local_18 + DAT_802f04d8` rise, and the `+0xA08` vtable `+0xA0` call with
///   `s_Wm_jr_damagespin01_80312684`.
///
/// # Arguments
/// - `this`: `Wm_jr` actor; `+0xB1C` and `+0xA08` are its two effect channels.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two six-argument virtual effect submissions; the second one sees the raised
/// y.
///
/// # Safety
/// `this + 0xAC .. this + 0xB8` must be readable and both vtable-bearing
/// objects must be live.
///
/// # Confidence
/// medium - every argument is literal; the two stack vectors' roles are
/// inferred from their position in the call list.
pub unsafe fn d_en_boss_koopa_jr_base_create_damage_spin_effect(this: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32;
 3]);
    point[0] = DBaseActor::at(this as usize).pos().x().to_bits();
    point[1] = DBaseActor::at(this as usize).pos().y().to_bits();
    point[2] = DBaseActor::at(this as usize).pos().z().to_bits();
    let scale_word = read_u32(W92_W_SPIN_SCALE);
    let mut scale = crate::platform::GuestLocal::new( [scale_word;
 3]);
    let vtable = DEnBossKoopaJrBase::at(this).damage_spin_b() as usize;
    platform::call6(
        read_u32(vtable + 0xA0) as usize,
        (this + DEnBossKoopaJrBase::OFFSET_DAMAGE_SPIN_B) as u32,
        W92_S_DAMAGESPIN02 as u32,
        0,
        point.as_mut_ptr() as u32,
        0,
        scale.as_mut_ptr() as u32,
    );
    // observed 0x8009C6C0: y comes from the local point after the first call, as in 0x8009C710.
    point[1] = (f32::from_bits(point[1]) + read_f32(W92_W_SPIN_RISE)).to_bits();
    let vtable = DEnBossKoopaJrBase::at(this).damage_spin_a() as usize;
    platform::call6(
        read_u32(vtable + vslot::D_EF_FOLLOW_EFFECT_CREATE_EFFECT) as usize,
        (this + DEnBossKoopaJrBase::OFFSET_DAMAGE_SPIN_A) as u32,
        W92_S_DAMAGESPIN01 as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x8009C710
// ---------------------------------------------------------------------------

/// Submits the two spin effects through the four-argument `+0xB0` slots.
///
/// # Original
/// - Ghidra: `FUN_8009c710` at `0x8009C710` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009c710_FUN_8009c710.c`
/// - observed: the same point/scale build as `0x8009C650`, then
///   `(**(code **)(*(int *)(param_1 + 0xb1c) + 0xb0))(...,&local_1c,0,&local_28)`
///   and `(**(code **)(*(int *)(param_1 + 0xa08) + 0xb0))(...,&local_1c,0,0)`,
///   with the same `DAT_802f04d8` y rise between them.
///
/// # Arguments
/// - `this`: `Wm_jr` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two four-argument virtual effect submissions.
///
/// # Safety
/// `this + 0xAC .. this + 0xB8` and both vtable-bearing objects must be valid.
///
/// # Confidence
/// medium - the slots, the argument order and the y rise are literal; the two
/// stack vectors are inferred to be position and scale.
pub unsafe fn d_en_boss_koopa_jr_base_follow_damage_spin_effect(this: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32;
 3]);
    point[0] = DBaseActor::at(this as usize).pos().x().to_bits();
    point[1] = DBaseActor::at(this as usize).pos().y().to_bits();
    point[2] = DBaseActor::at(this as usize).pos().z().to_bits();
    let scale_word = read_u32(W92_W_SPIN_SCALE);
    let mut scale = crate::platform::GuestLocal::new( [scale_word;
 3]);
    let vtable = DEnBossKoopaJrBase::at(this).damage_spin_b() as usize;
    platform::call4(
        read_u32(vtable + 0xB0) as usize,
        (this + DEnBossKoopaJrBase::OFFSET_DAMAGE_SPIN_B) as u32,
        point.as_mut_ptr() as u32,
        0,
        scale.as_mut_ptr() as u32,
    );
    // 0x8009C76C reads the local point, which the first call got by address.
    point[1] = (f32::from_bits(point[1]) + read_f32(W92_W_SPIN_RISE)).to_bits();
    let vtable = DEnBossKoopaJrBase::at(this).damage_spin_a() as usize;
    platform::call4(
        read_u32(vtable + vslot::D_EF_FOLLOW_EFFECT_FOLLOW) as usize,
        (this + DEnBossKoopaJrBase::OFFSET_DAMAGE_SPIN_A) as u32,
        point.as_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x8009C810
// ---------------------------------------------------------------------------

/// Submits the `Wm_jr_landsmoke` effect at the actor position.
///
/// # Original
/// - Ghidra: `FUN_8009c810` at `0x8009C810` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009c810_FUN_8009c810.c`
/// - observed: `local_18 = *(undefined4 *)(param_1 + 0xac);`,
///   `local_14 = *(undefined4 *)(param_1 + 0xb0);`,
///   `local_10 = *(undefined4 *)(unaff_r2 + -0x6e34);`, then
///   `FUN_8016c890(s_Wm_jr_landsmoke_80312698,0,&local_18,0,0);`.
///
/// # Arguments
/// - `this`: `Wm_jr` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One five-argument effect submit through `0x8016C890`.
///
/// # Safety
/// `this + 0xAC .. this + 0xB4` must be readable; the name at `0x80312698`
/// must be a NUL-terminated string.
///
/// # Confidence
/// high - the three point words and the five call arguments are literal.
pub unsafe fn d_en_boss_koopa_jr_base_jump_effect(this: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32;
 3]);
    point[0] = DBaseActor::at(this as usize).pos().x().to_bits();
    point[1] = DBaseActor::at(this as usize).pos().y().to_bits();
    point[2] = read_u32(W92_F_LANDSMOKE_Z);
    platform::call5(
        0x8016_C890,
        W92_S_LANDSMOKE as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x8009C860
// ---------------------------------------------------------------------------

/// Submits the jump-start smoke from the `+0x794`/`+0x798` pair.
///
/// # Original
/// - Ghidra: `FUN_8009c860` at `0x8009C860` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009c860_FUN_8009c860.c`
/// - observed: `local_18 = *(undefined4 *)(param_1 + 0x794);`,
///   `local_14 = *(undefined4 *)(param_1 + 0x798);`,
///   `local_10 = *(float *)(param_1 + 0xb4) - *(float *)(unaff_r2 + -0x6e30);`
///   and the `+0x7B8` vtable `+0xA0` call with
///   `s_Wm_jr_jumpstart_803126a8`.
///
/// # Arguments
/// - `this`: `Wm_jr` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One six-argument virtual effect submission on the `+0x7B8` channel.
///
/// # Safety
/// `this + 0x794`, `this + 0x79C` and the vtable at `+0x7B8` must be readable.
///
/// # Confidence
/// high - the three point words, the name and the six arguments are literal.
pub unsafe fn d_en_boss_koopa_jr_base_jump_root_effect(this: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32;
 3]);
    point[0] = DEnBossKoopaJrBase::at(this).root_point_x();
    point[1] = DEnBossKoopaJrBase::at(this).root_point_y();
    point[2] = (DBaseActor::at(this as usize).pos().z() - read_f32(W92_F_JUMP_OFFSET)).to_bits();
    let vtable = DEnBossKoopaJrBase::at(this).root_effect() as usize;
    platform::call6(
        read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        (this + DEnBossKoopaJrBase::OFFSET_ROOT_EFFECT) as u32,
        W92_S_JUMPSTART as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x8009CA30
// ---------------------------------------------------------------------------

/// Submits the break smoke and the break angle on the `+0x7B8` channel.
///
/// # Original
/// - Ghidra: `FUN_8009ca30` at `0x8009CA30` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009ca30_FUN_8009ca30.c`
/// - observed: the same point build as `0x8009C860`, the `+0xA0` submit with
///   `s_Wm_jr_breaksmoke_803126c4`, then
///   `(**(code **)(*(int *)(param_1 + 0x7b8) + 0x2c))((double)*(float *)(unaff_r2 + -0x6e1c),param_1 + 0x7b8,3);`.
///
/// # Arguments
/// - `this`: `Wm_jr` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One six-argument effect submit and one three-argument virtual call whose
/// first argument is a widened `f32`.
///
/// # Safety
/// `this + 0x794`, `this + 0x79C` and the vtable at `+0x7B8` must be readable,
/// and both slots must be callable.
///
/// # Confidence
/// medium - all arguments are literal; the break-angle float and the role of
/// the `3` are inferred.
pub unsafe fn d_en_boss_koopa_jr_base_down_fall_effect(this: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32;
 3]);
    point[0] = DEnBossKoopaJrBase::at(this).root_point_x();
    point[1] = DEnBossKoopaJrBase::at(this).root_point_y();
    point[2] = (DBaseActor::at(this as usize).pos().z() - read_f32(W92_F_JUMP_OFFSET)).to_bits();
    let vtable = DEnBossKoopaJrBase::at(this).root_effect() as usize;
    platform::call6(
        read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        (this + DEnBossKoopaJrBase::OFFSET_ROOT_EFFECT) as u32,
        W92_S_BREAKSMOKE as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
    let vtable = DEnBossKoopaJrBase::at(this).root_effect() as usize;
    call1_f64_ptr2(
        read_u32(vtable + 0x2C) as usize,
        read_f32(W92_F_BREAK_ANGLE) as f64,
        (this + DEnBossKoopaJrBase::OFFSET_ROOT_EFFECT) as u32,
        3,
    );
}

// ---------------------------------------------------------------------------
// 0x8009D010
// ---------------------------------------------------------------------------

/// Plays the clown "damage down" animation.
///
/// # Original
/// - Ghidra: `FUN_8009d010` at `0x8009D010` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009d010_FUN_8009d010.c`
/// - observed: `local_18[0] = FUN_8023a0b0(param_1 + 0x600,
///   s_clown_damage_down_803126e8);`, the `0x801651F0` bind of the `+0x644`
///   channel from `+0x604`, the two `0x80169F80`/`0x801680E0` calls with the
///   `r2-0x6E18`/`r2-0x6E4C` floats, `FUN_8009ba50(param_1)` and `+0x360 = 1`.
///
/// # Arguments
/// - `this`: `Wm_clown` actor; `+0x600` names the animation source, `+0x604`
///   and `+0x644` are the two animation blocks.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one animation entry, binds it, sets its two rates, re-binds the six
/// ids through [`d_en_boss_koopa_jr_base_clear_neck_angle`] and sets the `+0x360` state word.
///
/// # Safety
/// `this + 0x600 .. this + 0x650` must be readable/writable and the name at
/// `0x803126E8` must be NUL-terminated.
///
/// # Confidence
/// medium - every call and offset is literal; the animation entry's extra words
/// are left uninitialised in the original and are zeroed here.
pub unsafe fn d_en_boss_koopa_jr_base_initialize_state_fumi_hit_rot_damp(this: usize) {
    let mut entry = crate::platform::GuestLocal::new( [0u32;
 5]);
    entry[0] = platform::call2(
        0x8023_A0B0,
        (this + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32,
        W92_S_CLOWN_DAMAGE_DOWN as u32,
    );
    platform::call4(
        0x8016_51F0,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        entry.as_mut_ptr() as u32,
        1,
    );
    call1_f64_ptr2(
        0x8016_9F80,
        read_f32(W92_F_LAUNCH_SCALE) as f64,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );
    call1_f64_ptr(
        0x8016_80E0,
        read_f32(W92_W_SPIN_SCALE) as f64,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );
    platform::call1(0x8009_BA50, this as u32);
    DActor::at(this as usize).set_action_state(1);
}

// ---------------------------------------------------------------------------
// 0x8009D450
// ---------------------------------------------------------------------------

/// Plays the clown "squat" animation.
///
/// # Original
/// - Ghidra: `FUN_8009d450` at `0x8009D450` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009d450_FUN_8009d450.c`
/// - observed: the same five calls as `0x8009D010` with the name
///   `s_clown_squat_80312710` and without the final `+0x360` store.
///
/// # Arguments
/// - `this`: `Wm_clown` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One animation build/bind, two rate stores and the six-id reset.
///
/// # Safety
/// Same contract as [`d_en_boss_koopa_jr_base_initialize_state_fumi_hit_rot_damp`].
///
/// # Confidence
/// high - the body is the literal sibling of `0x8009D010` with one name and
/// the trailing store removed.
pub unsafe fn d_en_boss_koopa_jr_base_initialize_state_stoop(this: usize) {
    let mut entry = crate::platform::GuestLocal::new( [0u32;
 5]);
    entry[0] = platform::call2(
        0x8023_A0B0,
        (this + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32,
        W92_S_CLOWN_SQUAT as u32,
    );
    platform::call4(
        0x8016_51F0,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        entry.as_mut_ptr() as u32,
        1,
    );
    call1_f64_ptr2(
        0x8016_9F80,
        read_f32(W92_F_LAUNCH_SCALE) as f64,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );
    call1_f64_ptr(
        0x8016_80E0,
        read_f32(W92_W_SPIN_SCALE) as f64,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );
    platform::call1(0x8009_BA50, this as u32);
}

// ---------------------------------------------------------------------------
// 0x8009D540
// ---------------------------------------------------------------------------

/// Plays the clown "fire" animation and re-selects the side byte.
///
/// # Original
/// - Ghidra: `FUN_8009d540` at `0x8009D540` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009d540_FUN_8009d540.c`
/// - observed: the same animation build as `0x8009D010` with
///   `s_clown_fire_8031271c`, then the `+0x544` vtable `+0x24` call with
///   `0x4EF`, `+0x7AC = 1`, `+0x348 = FUN_8009bd10(param_1)`, `+0x360 = 1` and
///   `+0x7B7 = 0`.
///
/// # Arguments
/// - `this`: `Wm_clown` actor; `+0x544` is its motion object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One animation build/bind with two rates, one motion-id publish, the
/// [`d_en_boss_koopa_jr_base_get_dir_for_atk_target`] side selection and three state stores.
///
/// # Safety
/// `this + 0x600 .. this + 0x650`, `this + 0x7AC` and the vtable at `+0x544`
/// must be valid; the name at `0x8031271C` must be NUL-terminated.
///
/// # Confidence
/// high - every call, offset and literal is printed; only the animation entry's
/// extra words are uninitialised in the original.
pub unsafe fn d_en_boss_koopa_jr_base_initialize_state_fire(this: usize) {
    let mut entry = crate::platform::GuestLocal::new( [0u32;
 4]);
    entry[0] = platform::call2(
        0x8023_A0B0,
        (this + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32,
        W92_S_CLOWN_FIRE as u32,
    );
    platform::call4(
        0x8016_51F0,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        entry.as_mut_ptr() as u32,
        1,
    );
    call1_f64_ptr2(
        0x8016_9F80,
        read_f32(W92_F_LAUNCH_SCALE) as f64,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );
    call1_f64_ptr(
        0x8016_80E0,
        read_f32(W92_W_SPIN_SCALE) as f64,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );
    platform::call3(
        object_method(this + DEnBoss::OFFSET_SOUND, 0x24),
        (this + DEnBoss::OFFSET_SOUND) as u32,
        0x4EF,
        0,
    );
    DEnBossKoopaJrBase::at(this).set_unk_7ac(1);
    let side = platform::call1(0x8009_BD10, this as u32);
    DActor::at(this as usize).set_facing(side as u8);
    DActor::at(this as usize).set_action_state(1);
    DEnBossKoopaJrBase::at(this).set_unk_7b7(0);
}

// ---------------------------------------------------------------------------
// 0x8009E6D0
// ---------------------------------------------------------------------------

/// Releases one `+0x30`-chain node and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8009e6d0` at `0x8009E6D0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009e6d0_FUN_8009e6d0.c`
/// - observed: `if ((param_1 != 0) && (FUN_8015f800(param_1,0), 0 < param_2))`
///   then `FUN_802b9280(param_1); return param_1;`.
///
/// # Arguments
/// - `this`: node to release, or `0`.
/// - `size`: allocation size; the free only runs when it is positive.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// One `0x8015F800` release and, for a positive size, one `0x802B9280` free.
///
/// # Safety
/// `this` must be a live object whose destructor is `0x8015F800`.
///
/// # Confidence
/// high - the null guard, the comma-sequenced call and the free condition are
/// literal; this is the same body as [`s_f_state_virtual_id_d_en_boss_destruct`].
pub unsafe fn s_f_state_virtual_id_d_en_boss_koopa_jr_base_destruct(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if size > 0 {
            platform::call2(0x802B_9280, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009E830
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` links looking for a positive child query.
///
/// # Original
/// - Ghidra: `FUN_8009e830` at `0x8009E830` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009e830_FUN_8009e830.c`
/// - observed: five copies of
///   `iVar1 = (**(code **)(**(int **)(param_1 + 0x30) + 0xc))();` each followed
///   by `param_1 = *(int *)(param_1 + 0x30);` when the result is zero, then
///   `param_1 = FUN_8009e830(*(undefined4 *)(param_1 + 0x30));`
///
/// # Arguments
/// - `this`: node whose parent chain is scanned.
///
/// # Returns
/// The last node whose parent's `+0x0C` slot returned non-zero, or the
/// recursive continuation after five links.
///
/// # Side effects
/// Calls vtable slot `+0x0C` on each visited parent.
///
/// # Safety
/// Every `+0x30` link must be null-or-readable with a readable vtable; the
/// recursion is unbounded in the original and is unbounded here.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are literal; this is
/// the same body as [`s_f_state_virtual_id_d_en_boss_super_id`].
pub unsafe fn s_f_state_virtual_id_d_en_boss_koopa_jr_base_super_id(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let parent = RecSFStateVirtualIdDEnBossKoopaJrBaseSuperIdNode::at(node).unk_30() as usize;
        if platform::call1(object_method(parent, 0x0C), parent as u32) != 0 {
            return node;
        }
        node = RecSFStateVirtualIdDEnBossKoopaJrBaseSuperIdNode::at(node).unk_30() as usize;
    }
    platform::in_frame(0x8009_E830u32, || s_f_state_virtual_id_d_en_boss_koopa_jr_base_super_id(node))
}

// ---------------------------------------------------------------------------
// 0x8009E910
// ---------------------------------------------------------------------------

/// Compares the tail of one path against the object's own path.
///
/// Both strings are cut after their last `:` (`0x3A`) and the two tails are
/// compared with `0x802E1AB4`; equal tails yield `true`.
///
/// # Original
/// - Ghidra: `FUN_8009e910` at `0x8009E910` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009e910_FUN_8009e910.c`
/// - observed: `FUN_802e1c40(param_2,0x3a)`, the virtual
///   `(**(code **)(*param_1 + 0x20))(param_1)`, a second `FUN_802e1c40`, then
///   `FUN_802e1ab4(iVar1 + 1,param_2)` and `return iVar1 == 0;`.
///
/// # Arguments
/// - `this`: object whose vtable `+0x20` slot returns its path string.
/// - `path`: candidate path.
///
/// # Returns
/// `true` when both tails are equal.
///
/// # Side effects
/// Calls the virtual path getter and the two string helpers.
///
/// # Safety
/// `this` must carry a readable vtable and `path` must be a NUL-terminated
/// string.
///
/// # Confidence
/// high - the same body as [`s_f_state_id_d_en_boss_is_same_name`] at a different address.
pub unsafe fn s_f_state_id_d_en_boss_koopa_jr_base_is_same_name(this: usize, path: usize) -> bool {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path as u32, 0x3A);
    if colon != 0 {
        rhs = colon as usize + 1;
    }
    let object_path = platform::call1(object_method(this, 0x20), this as u32);
    let object_colon = platform::call2(0x802E_1C40, object_path, 0x3A);
    platform::call2(0x802E_1AB4, object_colon + 1, rhs as u32) == 0
}

// ---------------------------------------------------------------------------
// 0x8009E9D0
// ---------------------------------------------------------------------------

/// Forwards `(second, second, first)` to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_8009e9d0` at `0x8009E9D0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009e9d0_FUN_8009e9d0.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: value passed in the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// The callee must accept the three integer arguments.
///
/// # Confidence
/// high - the single call and its argument order are literal.
pub unsafe fn s_f_state_id_d_en_boss_koopa_jr_base_execute_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

// ---------------------------------------------------------------------------
// 0x8009EA00
// ---------------------------------------------------------------------------

/// Identical sibling of [`s_f_state_id_d_en_boss_koopa_jr_base_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_8009ea00` at `0x8009EA00` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009ea00_FUN_8009ea00.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: value passed in the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// Same contract as [`s_f_state_id_d_en_boss_koopa_jr_base_execute_state`].
///
/// # Confidence
/// high - the export is byte-for-byte the same call.
pub unsafe fn s_f_state_id_d_en_boss_koopa_jr_base_finalize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// ---------------------------------------------------------------------------
// 0x8009AF40
// ---------------------------------------------------------------------------

/// Tears down a course-actor object: one array, two interface sub-objects, six
/// node resets, then an optional free.
///
/// The `0x114`-byte array at `+0xA08` is destroyed with the element destructor
/// `0x80046410`; the two interface sub-objects at `+0x8E0` and `+0x7B8` are
/// re-pointed at vtable `0x80329958`, released and deleted; the `+0x72C`,
/// `+0x700`, `+0x6C0`, `+0x67C`, `+0x644` and `+0x604` nodes are reset; the
/// `+0x544`/`+0x524` block goes through `0x800985B0`; and a positive `count`
/// finally releases the object itself.
///
/// # Original
/// - Ghidra: `FUN_8009af40` at `0x8009AF40` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009af40_FUN_8009af40.c`
/// - observed: `FUN_802dca98(param_1 + 0xa08,FUN_80046410,0x114,2);`, the two
///   `*puVar1 = &DAT_80329958; FUN_8016d4b0(puVar1); FUN_802d7b20(puVar1,0);`
///   blocks at `+0x8e0` and `+0x7b8`, the resets
///   `FUN_80165e70(+0x72c,-1)`, `FUN_801676a0(+0x700,-1)`,
///   `FUN_80169d20(+0x6c0,-1)`, `FUN_80165e70(+0x67c,-1)`,
///   `FUN_80168d80(+0x644,0)`, `FUN_80169d20(+0x604,-1)`,
///   `FUN_800985b0(param_1,0)` and `if (0 < param_2) FUN_80162920(param_1);`.
///
/// # Arguments
/// - `this`: course actor to tear down; `0` is accepted and returned.
/// - `count`: when positive the object is also freed.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Destroys an array, releases two interface sub-objects and resets six nodes;
/// may free the object itself.
///
/// # Safety
/// A non-zero `this` must be a live object with this layout, and the two
/// `+0x8E0`/`+0x7B8` sub-objects must hold live vtables.
///
/// # Confidence
/// high - every offset, argument and ordering is literal; the callee roles are
/// read from their own exports.
pub unsafe fn d_en_boss_koopa_jr_base_destruct(this: usize, count: i32) -> usize {
    if this != 0 {
        platform::call4(
            DESTROY_ARRAY,
            (this + DEnBossKoopaJrBase::OFFSET_DAMAGE_SPIN_A) as u32,
            W99_ELEM_DTOR_80046410 as u32,
            0x114,
            2,
        );
        for offset in [0x8E0usize, 0x7B8] {
            let sub = this + offset;
            // observed: the export tests `param_1 + offset != 0`, which always
            // holds for a non-null `this`; the test is kept for shape.
            if sub != 0 {
                write_u32(sub, W88_VT_80329958 as u32);
                platform::call1(W88_SUB_2B0_RELEASE, sub as u32);
                platform::call2(W88_SUB_2B0_DELETE, sub as u32, 0);
            }
        }
        platform::call2(STAGE_BLOCK_DTOR_2, (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_72C) as u32, 0xffff_ffff);
        platform::call2(W99_NODE_80329578, (this + DEnBossKoopaJrBase::OFFSET_TEX_SRT_ANIM) as u32, 0xffff_ffff);
        platform::call2(STAGE_BLOCK_DTOR_3, (this + DEnBossKoopaJrBase::OFFSET_MODEL_6C0) as u32, 0xffff_ffff);
        platform::call2(STAGE_BLOCK_DTOR_2, (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_67C) as u32, 0xffff_ffff);
        if this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM != 0 {
            platform::call2(W88_INTERFACE_DETACH, (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32, 0);
        }
        platform::call2(STAGE_BLOCK_DTOR_3, (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32, 0xffff_ffff);
        platform::call2(W99_COURSE_ACTOR_TEARDOWN, this as u32, 0);
        if count > 0 {
            platform::call1(W99_DEALLOC, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009B540
// ---------------------------------------------------------------------------

/// Resets the `+0x394` interface and the state vtable of one course actor.
///
/// # Original
/// - Ghidra: `FUN_8009b540` at `0x8009B540` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009b540_FUN_8009b540.c`
/// - observed: `(**(code **)(*(int *)(param_1 + 0x394) + 0x10))(param_1 + 0x394);`
///   then `(**(code **)(*(int *)(param_1 + 0x60) + 0x3fc))(param_1);` and
///   `return 1;`.
///
/// # Arguments
/// - `this`: course actor; `+0x394` is an interface object and `+0x60` the
///   state vtable.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Two virtual calls; the first passes the interface object itself, the second
/// the actor.
///
/// # Safety
/// `this+0x394` must hold its own vtable and `this+0x60` a vtable with a
/// `+0x3FC` entry.
///
/// # Confidence
/// high - both slots, both receivers and the constant return are literal.
pub unsafe fn d_en_boss_koopa_jr_base_execute(this: usize) -> u32 {
    call_vtable_slot1(this + DActorMultiState::OFFSET_STATE_MGR, 0x10);
    platform::call1(actor_method(this, 0x3FC), this as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x8009B070
// ---------------------------------------------------------------------------

/// Builds the `Wm_jr` model set, its damage texture and the two optional
/// animation blocks.
///
/// The `"g3d/koopaJr.brres"` resource is loaded into `+0x600` and its model is
/// created through `0x80239E30`; `0x80169D90` builds the `+0x604` node with
/// animation id `0x16B`, the node's `+8` vtable slot is asked whether the
/// `0x802F8FF0` record matches (a failed test leaves a null holder), the
/// `0x30001` flag is set, and the model is initialised through
/// `0x8000D660`/`0x80064C00`/`0x8016A000`. The `"damage_s"` texture becomes the
/// `+0x644`/`+0x67C` animation entry, the `+0x18` virtual of `+0x604` is run,
/// and the `0x2E0` virtual of the actor follows. When [`d_en_boss_koopa_jr_base_is_battle_jr`] answers
/// non-zero, a second model (`+0x6B8`, id `0x60`) is built with the two optional
/// blocks `+0x72C` (flag `+0x6B4`) and `+0x700` (flag `+0x6B0`).
///
/// # Original
/// - Ghidra: `FUN_8009b070` at `0x8009B070` (864 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009b070_FUN_8009b070.c`
/// - observed: `FUN_800df180(*(int *)(r13 - 0x5648) + 4, r13 - 0x7c40,
///   s_g3d_koopaJr_brres_80312640)`, the `+0x600`/`+0x604`/`+0x608` triple, the
///   `*piVar5 + 8` test against `&DAT_802f8ff0`, `FUN_8000d660(...,3,0)`,
///   `FUN_801650d0`/`FUN_80165c30`/`FUN_80165fd0`/`FUN_80166310`, the two
///   `+0x18` virtuals, `FUN_8009bce0(param_1)`, and the `+0x6b0`/`+0x6b4` gated
///   blocks with `FUN_80167420`/`FUN_80167800`/`FUN_80167b40`.
/// - unknown: the second half calls `FUN_8023a190`/`FUN_8023a270` with only the
///   model argument; the name/record word the original passed in `r4` is not in
///   the export, so those two calls are issued with one word exactly as printed.
///
/// # Arguments
/// - `this`: `Wm_jr` actor; `+0x600` model set, `+0x604` animation node,
///   `+0x644`/`+0x67C` texture channels, `+0x6A8`/`+0x6AC` second model names.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads two resources, builds up to three animation nodes and runs one actor
/// virtual.
///
/// # Safety
/// `this + 0x524 .. this + 0x730` must be writable, `+0x60`/`+0x604`/`+0x6C0`
/// must hold live vtables, and the two names at `0x80312640`/`0x80312654` must
/// stay readable.
///
/// # Confidence
/// medium - every offset, call and flag is literal; the two one-argument
/// texture calls and the 0x30-byte node blocks are marked unknown/inferred
/// above.
pub unsafe fn d_en_boss_koopa_jr_base_create_model(this: usize) {
    let archive = read_u32(G_ARC_MANAGER) as usize;
    let set = platform::call3(
        0x800D_F180,
        (archive + 4) as u32,
        W105_SCRATCH_A as u32,
        W105_S_KOOPAJR_BRRES as u32,
    );
    DEnBossKoopaJrBase::at(this).set_res_file_600(set);
    let model = platform::call2(0x8023_9E30, (this + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32, W105_SCRATCH_A as u32);
    let mut handle = crate::platform::GuestLocal::new( [model]);
    platform::call6(
        0x8016_9D90,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        handle.as_mut_ptr() as u32,
        (this + DEnBoss::OFFSET_ALLOCATOR) as u32,
        0x16B,
        1,
        0,
    );
    let mut holder = DEnBossKoopaJrBase::at(this).unk_608() as usize;
    let mut matched = false;
    if holder != 0 {
        let mut record = crate::platform::GuestLocal::new( [W105_T_MODEL_PARENT as u32]);
        if platform::call2(
            object_method(holder, 8),
            holder as u32,
            record.as_mut_ptr() as u32,
        ) != 0
        {
            matched = true;
        }
    }
    if !matched {
        holder = 0;
    }
    platform::call3(
        object_method(holder, 0x20),
        holder as u32,
        0x30001,
        0,
    );
    platform::call3(0x8000_D660, (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32, 3, 0);
    platform::call1(0x8006_4C00, (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32);
    platform::call2(0x8016_A000, (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32, (this + DEnBossKoopaJrBase::OFFSET_MODEL_CALLBACK) as u32);
    let mut pair = crate::platform::GuestLocal::new( [0u32; 2]);
    pair[0] = platform::call2(0x8023_A0B0, (this + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32, W105_SCRATCH_B as u32);
    pair[1] = model;
    platform::call5(
        0x8016_50D0,
        (this + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
        (pair.as_ptr() as usize + 4) as u32,
        pair.as_ptr() as u32,
        (this + DEnBoss::OFFSET_ALLOCATOR) as u32,
        0,
    );
    let mut entry = crate::platform::GuestLocal::new( [0u32; 2]);
    entry[0] = platform::call2(
        0x8023_A190,
        (this + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32,
        W105_S_DAMAGE_S as u32,
    );
    entry[1] = model;
    platform::call6(
        0x8016_5C30,
        (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_67C) as u32,
        (entry.as_ptr() as usize + 4) as u32,
        entry.as_ptr() as u32,
        (this + DEnBoss::OFFSET_ALLOCATOR) as u32,
        0,
        1,
    );
    let mut single = crate::platform::GuestLocal::new( [entry[0]]);
    platform::call5(
        0x8016_5FD0,
        (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_67C) as u32,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        single.as_mut_ptr() as u32,
        0,
        0,
    );
    let node_vtable = DEnBossKoopaJrBase::at(this).model_604() as usize;
    platform::call2(
        read_u32(node_vtable + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize,
        (this + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_67C) as u32,
    );
    call1_f64_ptr2(
        0x8016_6310,
        read_f32(W92_W_SPIN_SCALE) as f64,
        (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_67C) as u32,
        0,
    );
    platform::call1(actor_method(this, 0x2E0), this as u32);
    if d_en_boss_koopa_jr_base_is_battle_jr(this) != 0 {
        let archive = read_u32(G_ARC_MANAGER) as usize;
        let model = platform::call3(
            0x800D_F180,
            (archive + 4) as u32,
            DEnBossKoopaJrBase::at(this).unk_6ac(),
            DEnBossKoopaJrBase::at(this).unk_6a8(),
        );
        DEnBossKoopaJrBase::at(this).set_res_file_6b8(model);
        let texture = platform::call2(
            0x8023_9E30,
            (this + DEnBossKoopaJrBase::OFFSET_RES_FILE_6B8) as u32,
            DEnBossKoopaJrBase::at(this).unk_6ac(),
        );
        let mut handle = crate::platform::GuestLocal::new( [texture]);
        platform::call6(
            0x8016_9D90,
            (this + DEnBossKoopaJrBase::OFFSET_MODEL_6C0) as u32,
            handle.as_mut_ptr() as u32,
            (this + DEnBoss::OFFSET_ALLOCATOR) as u32,
            0x60,
            1,
            0,
        );
        platform::call1(0x8006_4BE0, (this + DEnBossKoopaJrBase::OFFSET_MODEL_6C0) as u32);
        if DEnBossKoopaJrBase::at(this).clr_anim_name() != 0 {
            // unknown: the name word of this call is absent from the export.
            let anim = platform::call2(0x8023_A190, (this + DEnBossKoopaJrBase::OFFSET_RES_FILE_6B8) as u32, DEnBossKoopaJrBase::at(this).clr_anim_name());
            let mut pair = crate::platform::GuestLocal::new( [anim, texture]);
            platform::call6(
                0x8016_5C30,
                (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_72C) as u32,
                (pair.as_ptr() as usize + 4) as u32,
                pair.as_ptr() as u32,
                (this + DEnBoss::OFFSET_ALLOCATOR) as u32,
                0,
                2,
            );
            let mut slot = 0u32;
            while slot < 2 {
                let mut single = crate::platform::GuestLocal::new( [anim]);
                platform::call5(
                    0x8016_5FD0,
                    (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_72C) as u32,
                    (this + DEnBossKoopaJrBase::OFFSET_MODEL_6C0) as u32,
                    single.as_mut_ptr() as u32,
                    slot,
                    0,
                );
                slot += 1;
            }
            let node_vtable = DEnBossKoopaJrBase::at(this).model_6c0() as usize;
            platform::call2(
                read_u32(node_vtable + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize,
                (this + DEnBossKoopaJrBase::OFFSET_MODEL_6C0) as u32,
                (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_72C) as u32,
            );
            call1_f64_ptr2(
                0x8016_6310,
                read_f32(W92_W_SPIN_SCALE) as f64,
                (this + DEnBossKoopaJrBase::OFFSET_MAT_CLR_ANIM_72C) as u32,
                0,
            );
        }
        if DEnBossKoopaJrBase::at(this).tex_srt_name() != 0 {
            // unknown: the record word of this call is absent from the export.
            let anim = platform::call2(0x8023_A270, (this + DEnBossKoopaJrBase::OFFSET_RES_FILE_6B8) as u32, DEnBossKoopaJrBase::at(this).tex_srt_name());
            DEnBossKoopaJrBase::at(this).set_tex_srt_clip(anim);
            let mut pair = crate::platform::GuestLocal::new( [anim, texture]);
            platform::call6(
                0x8016_7420,
                (this + DEnBossKoopaJrBase::OFFSET_TEX_SRT_ANIM) as u32,
                (pair.as_ptr() as usize + 4) as u32,
                pair.as_ptr() as u32,
                (this + DEnBoss::OFFSET_ALLOCATOR) as u32,
                0,
                2,
            );
            let mut slot = 0u32;
            while slot < 2 {
                let mut single = crate::platform::GuestLocal::new( [DEnBossKoopaJrBase::at(this).tex_srt_clip()]);
                platform::call5(
                    0x8016_7800,
                    (this + DEnBossKoopaJrBase::OFFSET_TEX_SRT_ANIM) as u32,
                    (this + DEnBossKoopaJrBase::OFFSET_MODEL_6C0) as u32,
                    single.as_mut_ptr() as u32,
                    slot,
                    0,
                );
                slot += 1;
            }
            let node_vtable = DEnBossKoopaJrBase::at(this).model_6c0() as usize;
            platform::call2(
                read_u32(node_vtable + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize,
                (this + DEnBossKoopaJrBase::OFFSET_MODEL_6C0) as u32,
                (this + DEnBossKoopaJrBase::OFFSET_TEX_SRT_ANIM) as u32,
            );
            call1_f64_ptr2(
                0x8016_7B40,
                read_f32(W92_W_SPIN_SCALE) as f64,
                (this + DEnBossKoopaJrBase::OFFSET_TEX_SRT_ANIM) as u32,
                0,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8009BAD0
// ---------------------------------------------------------------------------

/// Clamps the actor's two aim angles against the partner's bone angles.
///
/// `0x8005F900` resolves the player named by `+0x7A4`; its `+0x70` virtual
/// supplies the two-float position twice. The vertical angle is
/// `atan2(+0x764 offset, sqrt(dx² + r2-0x6E48²))` through `0x801611C0`, the
/// horizontal angle is `atan2(dx, r2-0x6E48)`. Both are reduced by the sum of
/// the actor's and the `+0x7A8` partner's `+0x104`/`+0x102` bone angles. The
/// vertical angle is clamped to `[virtual +0x400, 0x2000]`, the horizontal one
/// to the `{+0x348}`-selected pair of `{r2-0x6EE0[1], 0x3000, -0x3000,
/// r2-0x6EE0[0]}`.
///
/// # Original
/// - Ghidra: `FUN_8009bad0` at `0x8009BAD0` (444 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009bad0_FUN_8009bad0.c`
/// - observed: the two `*(param_1 + 0x60) + 0x70` virtuals,
///   `FUN_802be470(dx*dx + r2-0x6E48²)`, the two `FUN_801611c0` calls, the two
///   `- (*(short *)(param_1 + 0x104) + *(short *)(*(int *)(param_1 + 0x7a8) +
///   0x104))` reductions, the `+0x400` virtual, the `0x2000` bound and the
///   four-entry `local_38` table with `0xd000`/`0x3000` and the two
///   `DAT_8042c1a0`/`DAT_8042c1a1` bytes.
///
/// # Arguments
/// - `this`: `Wm_jr` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `u16` angles at `+0x760` and `+0x762`.
///
/// # Safety
/// `this + 0x60`, `+0x348`, `+0x760`, `+0x7A4`, `+0x7A8` must be live, and the
/// player's `+0x70` virtual must write two floats.
///
/// # Confidence
/// medium - every call, offset and clamp is literal; the `-0x3000` reading of
/// `0xd000` and the `{0,2}`/`{1,3}` table split follow the `+0x348` side-byte
/// convention used by the rest of this family.
pub unsafe fn d_en_boss_koopa_jr_base_calc_look_angle(this: usize) {
    let player =
        platform::call1(0x8005_F900, DEnBossKoopaJrBase::at(this).player_no() as u32) as usize;
    let mut first = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0f32; 2]);
    let mut second = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0f32; 2]);
    platform::call2(
        actor_method(player, 0x70),
        first.as_mut_ptr() as u32,
        player as u32,
    );
    platform::call2(
        actor_method(player, 0x70),
        second.as_mut_ptr() as u32,
        player as u32,
    );
    let constant = read_f32(W92_F_FALL_STEP);
    let dx = first[0] - DEnBossKoopaJrBase::at(this).look_ref_x();
    let dz = second[1] - DEnBossKoopaJrBase::at(this).look_ref_z();
    let length = call1_f64(0x802B_E470, (dx * dx + constant * constant) as f64);
    let partner = DEnBossKoopaJrBase::at(this).partner() as usize;
    // `add r4,r5,r4; extsh r4,r4`, then `subf` and `extsh r30,r0`: the sum and
    // the difference both wrap to 16 bits before the clamps compare them.
    let pitch = call2_f64_i16(0x8016_11C0, dz as f64, length).wrapping_sub(
        ((DBaseActor::at(this as usize).angle().z() as u16) as i16)
            .wrapping_add(RecDEnBossKoopaJrBasePartner::at(partner).unk_104() as i16),
    ) as i32;
    DEnBossKoopaJrBase::at(this).set_look_pitch(pitch as i16);
    let lowest = platform::call1(actor_method(this, 0x400), this as u32) as i16 as i32;
    if pitch < lowest {
        let clamped = platform::call1(actor_method(this, 0x400), this as u32) as i16;
        DEnBossKoopaJrBase::at(this).set_look_pitch(clamped as i16);
    } else if pitch > 0x2000 {
        DEnBossKoopaJrBase::at(this).set_look_pitch(0x2000);
    }
    let mut yaw = call2_f64_i16(0x8016_11C0, dx as f64, constant as f64) as i32;
    DEnBossKoopaJrBase::at(this).set_look_yaw(yaw as i16);
    let partner = DEnBossKoopaJrBase::at(this).partner() as usize;
    let side = DActor::at(this as usize).facing() as usize;
    let table = [
        // `extsb` of both bytes.
        read_u8(W69_SIDE_TABLE + 1) as i8 as i16,
        0x3000i16,
        -0x3000i16,
        read_u8(W69_SIDE_TABLE) as i8 as i16,
    ];
    // `add r7,r9,r8; extsh r5,r7`, `subf`, `extsh r6,r5`: 16-bit wraps as above.
    yaw = (yaw as i16).wrapping_sub(
        ((DBaseActor::at(this as usize).angle().y() as u16) as i16)
            .wrapping_add(RecDEnBossKoopaJrBasePartner::at(partner).unk_102() as i16),
    ) as i32;
    DEnBossKoopaJrBase::at(this).set_look_yaw(yaw as i16);
    let limits = crate::platform::GuestLocal::at_frame(8, table);
    let limit = |index: usize| -> i32 {
        #[cfg(feature = "guest-memory")]
        {
            platform::read_u16(limits.as_ptr() as usize + index * 2) as i16 as i32
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            limits.get(index).copied().unwrap_or(0) as i32
        }
    };
    let low = limit(side + 2);
    if yaw < low {
        DEnBossKoopaJrBase::at(this).set_look_yaw(low as i16);
    } else {
        let high = limit(side);
        if high < yaw {
            DEnBossKoopaJrBase::at(this).set_look_yaw(high as i16);
        }
    }
}
