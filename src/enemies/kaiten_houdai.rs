//! daEnKaitenHoudai_c: the killer_rot_houdai rotating platform enemy (unit kaiten_houdai). Its file holds 12 functions; the own fields start at 0x524 on a dEn_c base.
//! Two body variants (_a and _b) are chosen per slot by side_mask; body_models holds the models and anims holds the shot clips.
//! Per slot a state byte (keyframe_lock, step_dir and force_hit are shared flags) runs an arm, advance and idle cycle in kaiten_houdai_step_slot_shot_cycle_80a9b3c0; the keyframe step is kaiten_houdai_step_slot_angle_80a9b870.
//! Shot handles live in shot_slots and keyframe records in keyframes; kaiten_houdai_change_slot_state_ptmf_if_different_80a9b1b0 writes a keyframe and call_indexed_interface_b04_80a9b280 forwards a slot release.
//! Start at da_en_kaiten_houdai_c_class_init_80a9a800 (the constructor), then kaiten_houdai_bind_body_models_80a9b070 (model binding), kaiten_houdai_step_slot_shot_cycle_80a9b3c0 (per-slot step) and da_en_kaiten_houdai_execute (dispose).

#![allow(unused_imports)]

use crate::game::layouts::{Tbl8042C1A8, Tbl80B2EFDC, Tbl80B51D04};
use crate::game::enemies::*;
use crate::game::layouts::{GlobalW22Scene80429e00};
use crate::game::layouts::{DActor, DaEnKaitenHoudai};
use crate::game::layouts::{DBaseActor, KaitenKeyframe};

/// `__ptmf_test`.
const PTMF_TEST: usize = 0x802D_CB90;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STR_KILLER_ROT_HOUDAI_A: usize = W118_STR_80B51C98;
const STR_KILLER_ROT_HOUDAI_B: usize = W118_STR_80B51CAC;
const STR_SHOT: usize = W118_DAT_80B51CC0;
const F_1: usize = W118_DAT_80B2EFE0;
const F_0: usize = W118_DAT_80B2EFE4;
const F_8: usize = W156_F32_80B2EFFC;
const F_16: usize = W156_F32_80B2EFF8;
const F_0_5: usize = W156_F32_80B2F010;
const F_3000: usize = W156_F32_80B2F014;


/// Constructs the platform: runs the base actor constructor, sets up the heap, builds the
/// body_models and anims containers and the bg_ctr, then two more 8-slot containers. Returns the
/// new object, or 0 when allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a9a800` at `0x80A9A800` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a800_FUN_80a9a800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0xC90` bytes and builds four slot containers plus the `+0x904`
/// holder.
///
/// # Safety
/// The allocator and every element constructor/destructor must be callable.
///
/// # Confidence
/// high - the allocation, all four container calls and the holder
/// initialisation are explicit.
pub unsafe fn da_en_kaiten_houdai_c_class_init_80a9a800() -> usize {
    let object = call1(F_BASE_NW, 0xC90) as usize;
    let kaiten = DaEnKaitenHoudai::at(object);
    if object != 0 {
        // inferred: the base constructor takes the receiver in r3; Ghidra
        // prints it without arguments.
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + DActor::OFFSET_VPTR, rel(VT_80B51D10) as u32);
        call1(D_HEAP_ALLOCATOR_CT, kaiten.heap_addr());
        platform::write_u32(kaiten.res_file_addr() as usize, 0);
        call5(
            CONSTRUCT_ARRAY,
            kaiten.body_models_addr(),
            MDL_CT as u32,
            MDL_DT as u32,
            0x40,
            8,
        );
        call5(
            CONSTRUCT_ARRAY,
            kaiten.anims_addr(),
            rel(FN_80A66C40) as u32,
            rel(FN_80A00360) as u32,
            0x38,
            8,
        );
        call1(D_BG_CTR_CT, kaiten.bg_ctr_addr());
        call5(
            CONSTRUCT_ARRAY,
            (object + 0xB64) as u32,
            rel(FN_80A2FC50) as u32,
            rel(FN_80A00200) as u32,
            0x0C,
            8,
        );
        call5(
            CONSTRUCT_ARRAY,
            (object + 0xBC4) as u32,
            rel(FN_80A2FC50) as u32,
            rel(FN_80A00200) as u32,
            0x0C,
            8,
        );
    }
    object
}

/// Dispose callback: releases every slot's shot and keyframe state, clears keyframe_lock and
/// releases the bg_ctr. It then hides the platform when its flag is zero, or retires it when its
/// two check bytes match.
///
/// # Original
/// - Ghidra: `FUN_80a9ab50` at `0x80A9AB50` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ab50_FUN_80a9ab50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `killer_rot_houdai` platform.
///
/// # Returns
/// `1`, the dispose-callback convention.
///
/// # Side effects
/// Releases every slot holder and may hide or retire the actor.
///
/// # Safety
/// The slot arrays, the `+0x904` holder and both callees must be valid.
///
/// # Confidence
/// high - the loop bounds, both releases and the three-way tail are explicit.
pub unsafe fn da_en_kaiten_houdai_execute(actor: usize) -> u32 {
    let kaiten = DaEnKaitenHoudai::at(actor);
    let mut index = 0i32;
    while index < kaiten.slot_count() as i32 {
        crate::platform::call3(
            crate::platform::rel(0x80A9_AFF0usize),
            actor as u32,
            index as u32,
            0,
        );
        crate::platform::call3(
            crate::platform::rel(0x80A9_AFF0usize),
            actor as u32,
            index as u32,
            1,
        );
        call2(rel(FN_80A9B280), actor as u32, index as u32);
        index += 1;
    }
    call1(rel(FN_80A9B310), actor as u32);
    kaiten.set_keyframe_lock(0);
    call1(D_BG_CTR_CALC, kaiten.bg_ctr_addr());

    if kaiten.unk_c24() == 0 {
        call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, actor as u32, 0);
    } else if kaiten.unk_c85() == kaiten.unk_c86() {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
    }
    1
}

/// Releases the bg_ctr and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a9af00` at `0x80A9AF00` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9af00_FUN_80a9af00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `killer_rot_houdai` platform.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs `0x8007F950` on the holder.
///
/// # Safety
/// The holder must be a live object.
///
/// # Confidence
/// high - one call and one constant return are explicit.
pub unsafe fn da_en_kaiten_houdai_do_delete(actor: usize) -> u32 {
    let kaiten = DaEnKaitenHoudai::at(actor);
    call1(D_BG_CTR_RELEASE, kaiten.bg_ctr_addr());
    1
}


/// Clears the eight words of one shot_slots record.
///
/// # Original
/// - Ghidra: `FUN_80a9af50` at `0x80A9AF50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9af50_FUN_80a9af50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - slot-array owner.
/// * `index` - slot index; multiplied by `0x20`.
///
/// # Side effects
/// Zeroes eight words.
///
/// # Safety
/// The slot must be writable.
///
/// # Confidence
/// high - the eight stores and the `0x20` stride are explicit.
pub unsafe fn kaiten_houdai_clear_shot_record_80a9af50(actor: usize, index: usize) {
    let base = actor + index * 0x20;
    platform::write_u32(base + 0xA04, 0);
    platform::write_u32(base + 0xA08, 0);
    platform::write_u32(base + 0xA0C, 0);
    platform::write_u32(base + 0xA10, 0);
    platform::write_u32(base + 0xA14, 0);
    platform::write_u32(base + 0xA18, 0);
    platform::write_u32(base + 0xA1C, 0);
    platform::write_u32(base + 0xA20, 0);
}

/// Returns the first free sub-slot of one shot record for the given side, or -1 when all four are
/// taken.
///
/// # Original
/// - Ghidra: `FUN_80a9af80` at `0x80A9AF80` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9af80_FUN_80a9af80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - slot-array owner.
/// * `index` - slot index.
/// * `side` - low byte selects the sub-column.
///
/// # Returns
/// `0..3` for the first free sub-slot, `-1` when all four are occupied.
///
/// # Side effects
/// None; only reads.
///
/// # Safety
/// The slot must be readable.
///
/// # Confidence
/// high - the four guards and the `-1` sentinel are explicit.
pub unsafe fn kaiten_houdai_find_free_shot_subslot_80a9af80(actor: usize, index: usize, side: u32) -> i32 {
    let base = actor + index * 0x20 + (side & 0xFF) as usize * 4;
    if platform::read_u32(base + 0xA04) == 0 {
        return 0;
    }
    if platform::read_u32(base + 0xA0C) == 0 {
        return 1;
    }
    if platform::read_u32(base + 0xA14) == 0 {
        return 2;
    }
    if platform::read_u32(base + 0xA1C) == 0 {
        return 3;
    }
    -1
}

/// Clears the shot handles of one record and side whose object no longer resolves.
///
/// # Original
/// - Ghidra: `FUN_80a9aff0` at `0x80A9AFF0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9aff0_FUN_80a9aff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - slot-array owner.
/// * `index` - slot index.
/// * `side` - low byte selects the sub-column.
///
/// # Side effects
/// May clear up to four handles.
///
/// # Safety
/// Every non-zero handle must be safe to pass to `0x80162D00`.
///
/// # Confidence
/// medium - the sweep is explicit, but Ghidra prints `0x80162D00` without an
/// argument; the handle at `+0xA04` is inferred as the receiver.
pub unsafe fn kaiten_houdai_clear_dead_shot_handles_80a9aff0(actor: usize, index: usize, side: u32) {
    let mut slot = actor + index * 0x20 + (side & 0xFF) as usize * 4;
    let mut count = 0;
    loop {
        let handle = platform::read_u32(slot + 0xA04);
        if handle != 0 && call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) == 0 {
            platform::write_u32(slot + 0xA04, 0);
        }
        count += 1;
        slot += 8;
        if count >= 4 {
            break;
        }
    }
}

/// Keyframe step for one slot: on the first pass it flips the slot's facing bit and arms the slot.
/// Afterwards it compares the slot's angle with its target and, when they match and keyframe_lock
/// is clear, writes the keyframe; otherwise it advances the angle by the step_dir delta.
///
/// # Original
/// - Ghidra: `FUN_80a9b870` at `0x80A9B870` (268 bytes)
/// - Extent: `0x80A9B870..0x80A9B97C` (268 bytes), closing `blr` at `0x80A9B978`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b870_FUN_80a9b870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `killer_rot_houdai` platform.
/// * `slot` - slot index (the export uses it as both a bit and a byte index).
///
/// # Returns
/// `1`, the per-slot callback convention.
///
/// # Side effects
/// Flips the side bit, writes the slot state/angle and may call
/// `0x80A9B1B0`.
///
/// # Safety
/// The slot arrays and the descriptor addresses must be valid.
///
/// # Confidence
/// high - both state arms, the angle compare and the delta table are explicit.
pub unsafe fn kaiten_houdai_step_slot_angle_80a9b870(actor: usize, slot: u32) -> u32 {
    let kaiten = DaEnKaitenHoudai::at(actor);
    let act = DActor::at(actor);
    let slot_byte = actor + slot as usize;
    let state = platform::read_u8(slot_byte + 0xC88);
    let mask = 1u8.checked_shl(slot & 63).unwrap_or(0);
    if state == 0 {
        act.set_facing(act.facing() ^ mask);
        platform::write_u8(slot_byte + 0xC88, 1);
    } else if state != 0xFF {
        let side = act.facing();
        let bit = if (side & mask) != 0 {
            1usize
        } else {
            0usize
        };
        let angle_address = actor + slot as usize * 2 + 0xC38;
        let angle = read_i16(angle_address);
        if angle == Tbl80B2EFDC::at(rel(DAT_80B2EFDC)).arr_0(bit) {
            if kaiten.keyframe_lock() == 0 {
                let mut descriptor = GuestLocal::at_frame(8, [
                    platform::read_u32(rel(DAT_80B51D04)),
                    Tbl80B51D04::at(rel(DAT_80B51D04)).unk_4(),
                    Tbl80B51D04::at(rel(DAT_80B51D04)).unk_8(),
                ]);
                call3(
                    rel(FN_80A9B1B0),
                    actor as u32,
                    descriptor.as_mut_ptr() as u32,
                    slot,
                );
            }
        } else {
            // `lbz r0,0xC82(r3)`: the step direction is the slot's bit of
            // `+0xC82`, not of `+0x348`.
            let step_bit = if (kaiten.step_dir() & mask) != 0 {
                1usize
            } else {
                0usize
            };
            let delta = Tbl8042C1A8::at(DAT_8042C1A8).arr_0(step_bit);
            platform::write_u16(angle_address, angle.wrapping_add(delta) as u16);
        }
    }
    1
}

/// Binds each slot's body model into body_models, as killer_rot_houdai_b when its side_mask bit is
/// set or _a when it is clear. For the _a variant it also loads the shot clip into anims and blends
/// it in.
///
/// # Original
/// - Ghidra: `FUN_80a9b070` at `0x80A9B070` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b070_FUN_80a9b070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`); the actor is the incoming `r3`
///   (`mr r26,r3`).
///
/// # Arguments
/// - `actor`: the platform actor, passed in `r3`.
///
/// # Side effects
/// Binds a model and (for `_a`) a clip per slot.
///
/// # Safety
/// The actor must hold a live model at `+0x540` and the slot arrays must be
/// initialised.
///
/// # Confidence
/// medium - the loop, the side mask, the two model names and the two strides
/// are literal.
pub unsafe fn kaiten_houdai_bind_body_models_80a9b070(actor: usize) {
    let kaiten = DaEnKaitenHoudai::at(actor);
    let slots = kaiten.slot_count() as u32;
    let mask = kaiten.side_mask() as u32;

    let mut model = kaiten.body_models_addr() as usize;
    let mut clip = kaiten.anims_addr() as usize;
    let mut index = 0u32;
    while index < slots {
        let side = (mask >> (index & 0x3F)) & 1;
        let handle = if side == 0 {
            call2(
                RES_FILE_GET_RES_MDL,
                kaiten.res_file_addr(),
                rel(STR_KILLER_ROT_HOUDAI_A) as u32,
            )
        } else {
            call2(
                RES_FILE_GET_RES_MDL,
                kaiten.res_file_addr(),
                rel(STR_KILLER_ROT_HOUDAI_B) as u32,
            )
        };

        let mut word = GuestLocal::new([handle]);
        call6(
            MDL_CREATE,
            model as u32,
            word.as_mut_ptr() as u32,
            kaiten.heap_addr(),
            0x20,
            1,
            0,
        );
        call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, model as u32);

        if side == 0 {
            let name = call2(
                RES_FILE_GET_RES_ANM_CHR,
                kaiten.res_file_addr(),
                rel(STR_SHOT) as u32,
            );
            // unknown: adjacent stack slots; the callee may read more than one
            // word from each pointer.
            let mut body_word = GuestLocal::new([handle]);
            let mut clip_word = GuestLocal::new([name]);
            call5(
                ANM_CHR_CREATE,
                clip as u32,
                body_word.as_mut_ptr() as u32,
                clip_word.as_mut_ptr() as u32,
                kaiten.heap_addr(),
                0,
            );
            call4(
                ANM_CHR_SET_ANM,
                clip as u32,
                model as u32,
                clip_word.as_mut_ptr() as u32,
                1,
            );
            call3_f64(
                MDL_SET_ANM,
                ro_f32(F_1) as f64,
                model as u32,
                clip as u32,
            );
        }

        model += 0x40;
        clip += 0x38;
        index += 1;
    }
}

/// Stores a three-word keyframe for one slot into keyframes. A busy record is released first, and
/// the slot's state byte is set to -1 for that release and cleared after the copy. Returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a9b1b0` at `0x80A9B1B0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b1b0_FUN_80a9b1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `killer_rot_houdai` platform.
/// - `vector`: three-word source position.
/// - `slot`: slot index.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the slot record and toggles the `+0xC88` byte.
///
/// # Safety
/// `vector` must hold three readable words and the slot record must be
/// writable.
///
/// # Confidence
/// high - the copy, the guards and the byte toggles are literal; both
/// `0x802DCBFC` calls resolve `actor + 0xB04 + 12 * slot` and forward the slot
/// index in `r4`, matching `0x80A9B218..0x80A9B254`.
pub unsafe fn kaiten_houdai_change_slot_state_ptmf_if_different_80a9b1b0(actor: usize, vector: usize, slot: usize) -> u32 {
    let kaiten = DaEnKaitenHoudai::at(actor);
    let base = actor + slot * 0xC;
    let record = base + 0xB04;

    if call1(W118_FN_802DCBC0, record as u32) != 0 {
        if call1(PTMF_TEST, record as u32) != 0 {
            DaEnKaitenHoudai::at(actor).set_arr_c88(slot, 0xFF);
            // observed: r12 = actor + 0xB04 + 12 * slot, r3 = actor, r4 = slot.
            let _ = interface_call2::<u32>(kaiten.keyframes_addr() as usize, actor as u32, (slot * 12) as u32, slot as u32);
        }
        let second = platform::read_u32(vector + 4);
        KaitenKeyframe::at(record).set_unk_0(platform::read_u32(vector));
        platform::write_u32(base + 0xB08, second);
        platform::write_u32(base + 0xB0C, platform::read_u32(vector + 8));
        DaEnKaitenHoudai::at(actor).set_arr_c88(slot, 0);
        // observed: same record dispatch as the branch above.
        let _ = interface_call2::<u32>(kaiten.keyframes_addr() as usize, actor as u32, (slot * 12) as u32, slot as u32);
    }
    1
}

/// Forwards one slot's release to its keyframe record.
///
/// # Original
/// - Ghidra: `FUN_80a9b280` at `0x80A9B280` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b280_FUN_80a9b280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `killer_rot_houdai` platform.
/// - `slot`: slot index.
///
/// # Side effects
/// Calls `0x802DCBFC` with `r12 = actor + slot * 0xC + 0xB04`.
///
/// # Safety
/// The descriptor at `actor + slot * 0xC + 0xB04` must be live.
///
/// # Confidence
/// high - `mulli r0,r4,0xC` / `add r5,r3,r0` / `addi r12,r5,0xB04` are
/// literal, and `interface_call` models the descriptor.
pub unsafe fn call_indexed_interface_b04_80a9b280(actor: u32, slot: u32) {
    // observed: `mulli r0,r4,12` / `add r5,r3,r0` / `addi r12,r5,0xB04`;
    // `r3` stays the actor and `r4` stays the slot, so the method receives
    // `(r3, r4, r5) = (actor, slot, interface)`.
    let interface = actor.wrapping_add(slot.wrapping_mul(0xC)) as usize;
    crate::game::bases::interface_call3::<u32>(interface, actor, 0xB04, slot, interface as u32);
}

/// Steps the body models and anims: calls each body model's update, and when a slot's armed
/// animation has stopped it clears the arm byte and restarts the animation at its first frame.
///
/// # Original
/// - Ghidra: `FUN_80a9b310` at `0x80A9B310` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b310_FUN_80a9b310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the actor is the incoming `r3`
///   (`mr r25,r3`).
///
/// # Arguments
/// - `actor`: the platform actor, passed in `r3`.
///
/// # Side effects
/// Releases/steps up to eight slot animations.
///
/// # Safety
/// The container at `+0x544` and the animations at `+0x744` must be live.
///
/// # Confidence
/// medium - the loop bounds, the strides, the slot call and the blend are
/// literal.
pub unsafe fn kaiten_houdai_step_armed_slot_models_and_anims_80a9b310(actor: usize) {
    let kaiten = DaEnKaitenHoudai::at(actor);

    let mut holder = kaiten.body_models_addr() as usize;
    let mut animation = kaiten.anims_addr() as usize;
    let mut index = 0;
    while index < kaiten.slot_count() as usize {
        if DaEnKaitenHoudai::at(actor).arr_c58(index) != 0 {
            call1(vmethod(holder, 0, 0x1C), holder as u32);
            if call1(FANM_IS_STOP, animation as u32) != 0 {
                DaEnKaitenHoudai::at(actor).set_arr_c58(index, 0);
                call2_f64(
                    FANM_SET_FRAME,
                    ro_f32(F_0) as f64,
                    animation as u32,
                );
            }
        }
        holder += 0x40;
        animation += 0x38;
        index += 1;
    }
}

/// Steps one slot's shot cycle. An idle slot arms its angle and countdown. A slot whose countdown
/// has run out fires a shot when the platform is inside the stage region, and otherwise hands its
/// keyframe to a free slot.
///
/// # Original
/// - Ghidra: `FUN_80a9b3c0` at `0x80A9B3C0` (1196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b3c0_FUN_80a9b3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the turret actor; `+4` parameter word (bit 28), `+0xAC/B0/B4`
///   position, `+0x318` reach, `+0x348` facing byte, `+0xC80` active mask,
///   `+0xC81` slot count, `+0xC83` forced-hit flag, `+0xC38`/`+0xC48`/
///   `+0xC50`/`+0xC58`/`+0xC88` per-slot tables, `+0xB04` keyframe records and
///   `+0xA04` shot-record words.
/// - `slot`: 0-based player slot. The four productions stage `0..3`; the body
///   uses it both as an index and as a byte offset.
///
/// # Side effects
/// Writes the per-slot tables, may allocate one shot record, plays a 3D sound
/// (`0x1BD`), resets one collider block and calls the keyframe dispatcher.
///
/// # Safety
/// `slot` must be `< 8` (the shift/mask idiom) and inside the `+0xC38`/`+0xC50`
/// tables and the four `+0xB04`/`+0x744` blocks; the stage manager pointers
/// must be live.
///
/// # Confidence
/// medium - every one of the 299 instructions decodes and the record patterns,
/// constants and offsets are literal; the `0x800B2EE0`/`0x802DCBC0`/
/// `0x80A9B1B0`/`0x80A9AF80`/`0x80AAA360` contracts are inferred from this
/// body's staging only, and the slot argument comes from an indirect caller.
pub unsafe fn kaiten_houdai_step_slot_shot_cycle_80a9b3c0(this: usize, slot: usize) -> u32 {
    let kaiten = DaEnKaitenHoudai::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    /// The five keyframe patterns are all `{0, -1, 0x80A9B870}`.
    const KEYFRAME: [u32; 3] = [0, 0xFFFF_FFFF, 0x80A9_B870];

    let per_slot = this + slot;
    // observed: `lbz r0,0xC88(r31)` / `extsb r0,r0` / `bne`.
    let state = platform::read_u8(per_slot + 0xC88) as i8;
    if state == 0 {
        // observed: `lbz r5,0x348` / `slw r8,1,slot` / `and` / `sraw` /
        // `rlwinm 1,23,30` / `lwzx` on 0x80B2EFDC / `sth 0xC38(this+slot*2)`.
        let facing = (act.facing().checked_shr(slot as u32 & 63).unwrap_or(0)) & 1;
        let angle = Tbl80B2EFDC::at(rel(W156_TABLE_80B2EFDC)).arr_0_u16x2(facing as usize);
        DaEnKaitenHoudai::at(this).set_arr_c38(slot, angle);
        // observed: `lbz r0,0xC80` / `and` / `sraw` / `bne` past the timer arm.
        if (kaiten.side_mask().checked_shr(slot as u32 & 63).unwrap_or(0)) & 1 == 0 {
            // observed: `lwz r0,4(r3)` / `rlwinm 0,4,31,31` / `beq`.
            if platform::read_u32(this + 4) & 0x1000_0000 == 0 {
                platform::write_u8(per_slot + 0xC48, 0x20);
            } else {
                // observed: `li r3,6` / `bl 0x800B2EE0` / `rlwinm r4,r3,5,0,26`
                // / `addi r0,r4,0x10` / `stb`.
                let frames = call1(D_GAME_COM_RND_INT, 6) as u8 as i8 as i32;
                platform::write_u8(per_slot + 0xC48, (frames * 0x20 + 0x10) as u8);
            }
        }
        DaEnKaitenHoudai::at(this).set_arr_c50(slot, 0x40);
        platform::write_u8(per_slot + 0xC88, state.wrapping_add(1) as u8);
        return 1;
    }
    // observed: `cmpwi r0,-1` / `beq` to the epilogue.
    if state == -1 {
        return 1;
    }

    // observed: `lbz r7,0xC80` loaded once for the slot test and both scans.
    let mask = kaiten.side_mask();
    if (mask.checked_shr(slot as u32 & 63).unwrap_or(0)) & 1 == 0 {
        let timer = platform::read_u8(per_slot + 0xC48) as i8;
        if timer == 0 {
            // observed: `lbz r4,0xC50` / `cmpwi 0` / `beq`, then the
            // decrement/store/`bne` and the 0x80B51CF8 dispatch.
            let pre = platform::read_u8(per_slot + 0xC50) as i8;
            if pre != 0 {
                let next = pre.wrapping_sub(1);
                platform::write_u8(per_slot + 0xC50, next as u8);
                if next == 0 {
                    let mut record = GuestLocal::at_frame(0x18, [KEYFRAME[0], KEYFRAME[1], rel(KEYFRAME[2])]);
                    let _ = call3(
                        rel(W156_FN_80A9B1B0),
                        this as u32,
                        record.as_mut_ptr() as u32,
                        slot as u32,
                    );
                }
            }
        } else {
            let next = timer.wrapping_sub(1);
            platform::write_u8(per_slot + 0xC48, next as u8);
            if next == 0 {
                // observed: `lfs r4,0xAC` / `stfs` (x), `lfs r1,0xB0` /
                // `fadds 8.0` / `fadds 16.0*slot` (y), `lfs r0,0x0C(r30)` = 0.0
                // (z), `lfs r0,0x20(r30)` = 16.0.
                let mut x = body.pos().x();
                let mut y = body.pos().y()
                    + (ro_f32(F_8)
                        + ro_f32(F_16) * (slot as f32));
                // observed: the shot arm first stores `0.0f` at the point's z
                // (0x80A9B660) and then overwrites it with `z - 16.0`
                // (0x80A9B74C) before the factory call; only the second store
                // is observable, so the port starts from it.
                // observed: `lwz r5,-0x62C0(r5)` (0x80429D40) / `lwz r0,0x24(r5)`
                // / `cmpwi` / `bne` to the epilogue.
                let manager = platform::read_u32(W156_PTR_80429D40) as usize;
                if platform::read_u32(manager + 0x24) == 0 {
                    // observed: `lbz r0,0xC83` / `cmpli 1` / `bne`, then the
                    // four region comparisons with `0.5 * +0x318`.
                    let mut inside = kaiten.force_hit() as i8 == 1;
                    if !inside {
                        let reach = ro_f32(F_0_5) * act.visible_size().x();
                        let region = platform::read_u32(W155_PTR_80429E00) as usize;
                        let bound_x = read_f32(region + 0x38);
                        let bound_w = GlobalW22Scene80429e00::at(region).unk_40();
                        let bound_y = read_f32(region + 0x3C);
                        let bound_h = GlobalW22Scene80429e00::at(region).unk_44();
                        inside = bound_x <= x + reach
                            && x - reach <= bound_x + bound_w
                            && y < ro_f32(F_8) + bound_y
                            && (bound_y - bound_h) - ro_f32(F_8) < y;
                    }
                    if inside {
                        // observed: `lbz r0,0x348` / `and` / `sraw` / `rlwinm`
                        // then `bl 0x80A9AF80(this,slot,side)`.
                        let side = (act.facing().checked_shr(slot as u32 & 63).unwrap_or(0)) & 1;
                        let hit = call3(rel(W156_FN_80A9AF80), this as u32, slot as u32, side as u32);
                        if hit != 0xFFFF_FFFF {
                            // observed: `lfs r1,0xB4` / `lfs r0,16.0` / `fsubs`.
                            let mut z = body.pos().z() - ro_f32(F_16);
                            // observed: `addi r5,r1,8` and `addi r3,r1,0x54`; the
                            // point reaches 0x80064610, which keeps its address
                            // in a global (`0x80429D98`).
                            let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 8]);
                            let mut point = crate::platform::GuestLocal::at_frame(0x54, [0u32; 3]);
                            write_f32(point.as_mut_ptr() as usize, x);
                            write_f32(point.as_mut_ptr() as usize + 4, y);
                            write_f32(point.as_mut_ptr() as usize + 8, z);
                            // observed: `rlwinm r0,side,4,20,27` / `ori r4,r0,2`
                            // / `rlwinm r3,hit,8,0,23`.
                            let packed = ((side as u32) << 4) | 2 | (hit << 8);
                            let object = call4(
                                rel(W156_FN_80AAA360),
                                point.as_mut_ptr() as u32,
                                packed,
                                scratch.as_mut_ptr() as u32,
                                0x20,
                            );
                            // observed: `cmpwi r26,0` / `beq` -> x = 8.0 + 0xAC,
                            // else x = 0xAC - 8.0.
                            if side == 0 {
                                x = ro_f32(F_8) + body.pos().x();
                            } else {
                                x = body.pos().x() - ro_f32(F_8);
                            }
                            z = ro_f32(F_3000);
                            write_f32(point.as_mut_ptr() as usize, x);
                            write_f32(point.as_mut_ptr() as usize + 8, z);
                            let _ = call1(W156_FN_80094490, point.as_mut_ptr() as u32);
                            if object != 0 {
                                // observed: `rlwinm r0,r28,5,0,26` /
                                // `rlwinm r3,r31,3,0,28` / `rlwinm r0,r26,2,22,29`
                                // / `stw r4,0xA04(r3)`.
                                let word = this
                                    + slot * 0x20
                                    + (hit as usize) * 8
                                    + (side as usize) * 4
                                    + 0xA04;
                                platform::write_u32(word, platform::read_u32(object as usize));
                                let sound = platform::read_u32(W156_PTR_80429D60);
                                let mut vector = GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
                                let _ = call2(
                                    D_AUDIO_CVT_SND_OBJCT_POS,
                                    vector.as_mut_ptr() as u32,
                                    body.pos().addr,
                                );
                                let _ = call4(
                                    SND_OBJCT_CMN_MAP_START_SOUND,
                                    sound,
                                    0x1BD,
                                    vector.as_mut_ptr() as u32,
                                    0,
                                );
                                DaEnKaitenHoudai::at(this).set_arr_c58(slot, 1);
                                let _ = w155_call_fu(
                                    FANM_SET_FRAME,
                                    ro_f32(F_0),
                                    (this + slot * 0x38 + 0x744) as u32,
                                );
                            }
                        }
                    }
                }
            }
        }
    } else {
        // observed: `addi r8,r4,1` / `lbz r4,0xC81` / `subf` then the upward
        // scan with `cntlzw` + `rlwinm 27,5,31` (i.e. `result == 0`).
        let count = kaiten.slot_count() as usize;
        let mut index = (slot as u32).wrapping_add(1) as usize;
        while (index as i32) < count as i32 {
            if (mask.checked_shr(index as u32 & 63).unwrap_or(0)) & 1 == 0 {
                // observed: the 0x80B51CC8 copy, the 0x802DCBC0 compare and the
                // 0x80B51CD4 fallback record.
                let mut record = GuestLocal::at_frame(0x48, [KEYFRAME[0], KEYFRAME[1], rel(KEYFRAME[2])]);
                let result = call2(
                    W156_FN_802DCBC0,
                    (this + index * 0xC + 0xB04) as u32,
                    record.as_mut_ptr() as u32,
                );
                if result == 0 {
                    let mut alternate = GuestLocal::at_frame(0x3c, [KEYFRAME[0], KEYFRAME[1], rel(KEYFRAME[2])]);
                    let _ = call3(
                        rel(W156_FN_80A9B1B0),
                        this as u32,
                        alternate.as_mut_ptr() as u32,
                        slot as u32,
                    );
                }
                return 1;
            }
            index = (index as u32).wrapping_add(1) as usize;
        }
        // observed: `addic. r5,r4,-1` / `blt` then the downward scan with the
        // 0x80B51CE0 record and the 0x80B51CEC fallback.
        let mut down = (slot as i32).wrapping_sub(1);
        while down >= 0 {
            let index = down as usize;
            if (mask.checked_shr(index as u32 & 63).unwrap_or(0)) & 1 == 0 {
                let mut record = GuestLocal::at_frame(0x30, [KEYFRAME[0], KEYFRAME[1], rel(KEYFRAME[2])]);
                let result = call2(
                    W156_FN_802DCBC0,
                    (this + index * 0xC + 0xB04) as u32,
                    record.as_mut_ptr() as u32,
                );
                if result == 0 {
                    let mut alternate = GuestLocal::at_frame(0x24, [KEYFRAME[0], KEYFRAME[1], rel(KEYFRAME[2])]);
                    let _ = call3(
                        rel(W156_FN_80A9B1B0),
                        this as u32,
                        alternate.as_mut_ptr() as u32,
                        slot as u32,
                    );
                }
                break;
            }
            down -= 1;
        }
    }
    1
}
