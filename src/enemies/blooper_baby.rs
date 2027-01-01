//! `daEnGessoChild_c`: 15 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, BlooperBabyHolder, DBaseActor, DaEnGessoChild};


/// Binds the `swim` clip at frame `1.0` and raises the `+0x5BD` flag.
///
/// Same shape as [`gesso_child_bind_dead_clip_80a65d40`] with the `swim` clip and frame `1.0`; the
/// body also sets the byte at `+0x5BD` to `1` after the two rate calls.
///
/// # Original
/// - Ghidra: `FUN_80a65e80` at `0x80A65E80` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65e80_FUN_80a65e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gessoMini` actor.
///
/// # Side effects
/// Rebinds `+0x584`, applies two rates and writes `+0x5BD`.
///
/// # Safety
/// The model and animation holders must be valid.
///
/// # Confidence
/// high - the clip name, both rates and the flag store are explicit.
pub unsafe fn da_en_gesso_child_initialize_state_follow(actor: usize) {
    let gesso_child = DaEnGessoChild::at(actor);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnGessoChild::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_SWIM_80B48C74) as u32,
    ) as usize;
    let mut clip_slot = crate::platform::GuestLocal::new( [clip as u32]);
    call4(
        ANM_CHR_SET_ANM,
        (actor + DaEnGessoChild::OFFSET_UNK_584) as u32,
        (actor + DaEnGessoChild::OFFSET_UNK_544) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2D4E8)) as f64,
        (actor + DaEnGessoChild::OFFSET_UNK_544) as u32,
        (actor + DaEnGessoChild::OFFSET_UNK_584) as u32,
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DAT_80B2D4E8)) as f64,
        (actor + DaEnGessoChild::OFFSET_UNK_584) as u32,
    );
    gesso_child.set_unk_5bd(1);
}

/// Main `gessoMini` frame handler.
///
/// While the engine word at `0x8042A200` has none of its low three bits set,
/// the body drifts the two speed words through the small tables at
/// `0x80B2D4B8`/`0x80B2D4C0`: the byte at `+0x5BF` selects the y direction
/// (`+/-0.0625` step to `-/+1.0`), the byte at `+0x5BE` the x direction. It
/// then integrates the speeds through `0x8006CD40`, adds the `0x800`
/// half-turn step to the `+0x102` angle (clamping a negative angle that
/// crosses zero), steps the animation holder, and counts the `+0x5C1`
/// lifetime byte down; at zero it calls the retire helper `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_80a65f90` at `0x80A65F90` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65f90_FUN_80a65f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gessoMini` actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0xE8`, `+0x102`, the two direction bytes and `+0x5C1`;
/// may retire the actor.
///
/// # Safety
/// The actor, its animation holder and the two tables must be valid.
///
/// # Confidence
/// medium - every branch and table index is explicit; the exact meaning of
/// the two direction bytes is inferred from the table contents.
pub unsafe fn da_en_gesso_child_execute_state_attack(actor: usize) {
    let gesso_child = DaEnGessoChild::at(actor);
    if (platform::read_u32(DAT_8042A200) & 7) == 0 {
        let y_index = gesso_child.unk_5bf() as usize;
        let y_limit = read_f32(crate::platform::rel(DAT_80B2D4C0) + y_index * 4);
        let y_speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() - read_f32(crate::platform::rel(DAT_80B2D4B8) + y_index * 4);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(y_speed);
        if y_speed == -y_limit {
            let next = gesso_child.unk_5bf().wrapping_add(1) & 1;
            gesso_child.set_unk_5bf(next);
        }

        let x_index = gesso_child.unk_5be() as usize;
        let x_limit = read_f32(crate::platform::rel(DAT_80B2D4C0) + x_index * 4);
        let x_speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() + read_f32(crate::platform::rel(DAT_80B2D4B8) + x_index * 4);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x_speed);
        if x_speed == x_limit {
            let next = gesso_child.unk_5be().wrapping_add(1) & 1;
            gesso_child.set_unk_5be(next);
        }
    }

    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    // observed: the export keeps the `s16` sign test and only clamps the
    // negative branch to zero after adding the half-turn step.
    let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
    if angle < 0 {
        let next = angle.wrapping_add(0x800);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((next as u16) as i16);
        if next > 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
        }
    } else if angle > 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle.wrapping_add(0x800) as u16) as i16);
    }

    let holder = gesso_child.unk_544() as usize;
    let holder_obj = BlooperBabyHolder::at(holder as usize);
    call1(
        holder_obj.unk_1c() as usize,
        (actor + DaEnGessoChild::OFFSET_UNK_544) as u32,
    );

    let next = gesso_child.unk_5c1().wrapping_sub(1);
    gesso_child.set_unk_5c1(next);
    if next == 0 {
        call1(F_BASE_DELETE_REQUEST, actor as u32);
    }
}


/// Allocates and constructs the `0x5C8`-byte `gessoMini` actor.
///
/// The body allocates `0x5C8` bytes, runs the base actor constructor
/// (`0x80094E80`), installs the class table `0x80B48C98` at `+0x60`, then
/// initialises the model holder at `+0x524`, the body holder at `+0x544` and
/// the animation holder at `+0x584`. The holder's table is replaced with
/// `0x80B330E0`, and the bytes `+0x5BC`, `+0x5BD` and `+0x5C1` are seeded with
/// `1`, `1` and `0xFF`.
///
/// # Original
/// - Ghidra: `FUN_80a65700` at `0x80A65700` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65700_FUN_80a65700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or zero on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// The allocator and base constructors must be live.
///
/// # Confidence
/// high - size, table, holder offsets and all three seeded bytes are
/// explicit; the `gessoMini` label comes from [`gesso_child_bind_model_and_swim_clip_80a65850`].
pub unsafe fn da_en_gesso_child_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x5C8) as usize;
    let gesso_child = DaEnGessoChild::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(DAT_80B48C98) as u32);
        call1(D_HEAP_ALLOCATOR_CT, gesso_child.unk_524_addr());
        gesso_child.set_unk_540(0);
        call1(MDL_CT, (actor + DaEnGessoChild::OFFSET_UNK_544) as u32);
        call1(FANM_CT, (actor + DaEnGessoChild::OFFSET_UNK_584) as u32);
        gesso_child.set_unk_584(crate::platform::rel(DAT_80B330E0) as u32);
        gesso_child.set_unk_5bc(1);
        gesso_child.set_unk_5bd(1);
        gesso_child.set_unk_5c1(0xFF);
    }
    actor
}

/// Binds the `gessoMini` model and its two clips.
///
/// The body resets the model holder at `+0x524`, loads `g3d/gessoMini.brres`
/// under the name `gessoMini`, stores the model at `+0x540`, binds the
/// `gessoMini` body clip to `+0x544`, looks up the `swim` clip, binds the body
/// and `swim` clips into `+0x584`, and finishes the holder setup. This is the
/// same sequence as [`gesso_bind_model_and_anim_holders_80a61830`].
///
/// # Original
/// - Ghidra: `FUN_80a65850` at `0x80A65850` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65850_FUN_80a65850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gessoMini` actor with the model block at `+0x524`.
///
/// # Side effects
/// Loads one model, rewrites three holders and stores the model at `+0x540`.
///
/// # Safety
/// The holders must be unbound or valid, and the resource manager at
/// `0x8042A038` must be live.
///
/// # Confidence
/// high - both asset names, the clip names and every bind call are explicit.
pub unsafe fn gesso_child_bind_model_and_swim_clip_80a65850(actor: usize) {
    let gesso_child = DaEnGessoChild::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        gesso_child.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_GESSOMINI) as u32,
        crate::platform::rel(STR_G3D_GESSOMINI_BRRES) as u32,
    ) as usize;
    gesso_child.set_unk_540(model as u32);

    let body_clip = call2(RES_FILE_GET_RES_MDL, (actor + DaEnGessoChild::OFFSET_UNK_540) as u32, crate::platform::rel(STR_GESSOMINI) as u32) as usize;
    let mut body_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    call6(
        MDL_CREATE,
        (actor + DaEnGessoChild::OFFSET_UNK_544) as u32,
        body_slot.as_mut_ptr() as u32,
        gesso_child.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (actor + DaEnGessoChild::OFFSET_UNK_544) as u32);

    let swim_clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnGessoChild::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_SWIM_80B48C74) as u32,
    ) as usize;
    let mut body_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    let mut swim_slot = crate::platform::GuestLocal::new( [swim_clip as u32]);
    call5(
        ANM_CHR_CREATE,
        (actor + DaEnGessoChild::OFFSET_UNK_584) as u32,
        body_slot.as_mut_ptr() as u32,
        swim_slot.as_mut_ptr() as u32,
        gesso_child.unk_524_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, gesso_child.unk_524_addr());
}

/// Copies a spawn position into `+0xAC..+0xB4` with a per-index z offset.
///
/// The two leading words are copied unchanged; the third word is reduced by
/// `10.0 * (index + 1)` where `index` is the byte at `+0x5C0`. The export
/// reaches the conversion through the standard `2^52` integer-to-double
/// constant, which is why the C shows a `CONCAT44` magic value.
///
/// # Original
/// - Ghidra: `FUN_80a65ce0` at `0x80A65CE0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65ce0_FUN_80a65ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gessoMini` actor with the spawn index at `+0x5C0`.
/// * `position` - three-word position; only the third word is adjusted.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0` and `+0xB4`.
///
/// # Safety
/// `position` must point to at least three readable words.
///
/// # Confidence
/// high - the copies, the index and the `10.0` scale are explicit.
pub unsafe fn gesso_child_copy_spawn_pos_with_index_z_80a65ce0(actor: usize, position: usize) {
    let body = DBaseActor::at(actor);
    let gesso_child = DaEnGessoChild::at(actor);
    body.pos().set_x(f32::from_bits(platform::read_u32(position)));
    body.pos().set_y(f32::from_bits(platform::read_u32(position + 4)));
    let index = gesso_child.unk_5c0() as f64;
    let z = read_f32(position + 8) - read_f32(crate::platform::rel(DAT_80B2D4D8)) * ((index + 1.0) as f32);
    body.pos().set_z(z);
}

/// Binds the `dead` clip at frame `0.0` and blend `1.0`.
///
/// The body attaches the `dead` clip to `+0x584`, applies frame `0.0` through
/// `0x80169F80` and blend `1.0` through `0x801680E0`.
///
/// # Original
/// - Ghidra: `FUN_80a65d40` at `0x80A65D40` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a65d40_FUN_80a65d40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gessoMini` actor.
///
/// # Side effects
/// Rebinds `+0x584` and applies two animation rates.
///
/// # Safety
/// The model and animation holders must be valid.
///
/// # Confidence
/// high - the clip name, frame, blend and both calls are explicit.
pub unsafe fn gesso_child_bind_dead_clip_80a65d40(actor: usize) {
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnGessoChild::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_DEAD_80B48C7C) as u32,
    ) as usize;
    let mut clip_slot = crate::platform::GuestLocal::new( [clip as u32]);
    call4(
        ANM_CHR_SET_ANM,
        (actor + DaEnGessoChild::OFFSET_UNK_584) as u32,
        (actor + DaEnGessoChild::OFFSET_UNK_544) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2D4C8)) as f64,
        (actor + DaEnGessoChild::OFFSET_UNK_544) as u32,
        (actor + DaEnGessoChild::OFFSET_UNK_584) as u32,
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DAT_80B2D4E8)) as f64,
        (actor + DaEnGessoChild::OFFSET_UNK_584) as u32,
    );
}

/// Releases the `gessoMini` holders and optionally frees the actor.
///
/// The body releases the animation holder `+0x584` (`0x80168D80`), the body
/// holder `+0x544` (`0x80169D20`), the model holder `+0x524` (`0x80069060`)
/// and the base actor (`0x80095130`); a positive `mode` also runs
/// `0x80162920`, the shared free wrapper.
///
/// # Original
/// - Ghidra: `FUN_80a66110` at `0x80A66110` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66110_FUN_80a66110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `gessoMini` actor, or zero.
/// * `mode` - positive values free the allocation.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Releases four holders and may free the actor.
///
/// # Safety
/// After a positive `mode` the actor must not be used.
///
/// # Confidence
/// high - the four release calls and the free guard are explicit; the
/// `+0x584` non-null test is always true for a non-null actor, as printed.
pub unsafe fn da_en_gesso_child_destruct(actor: usize, mode: i32) -> usize {
    let gesso_child = DaEnGessoChild::at(actor);
    if actor != 0 {
        if (actor as u32).wrapping_add(0x584) != 0 {
            call2(FANM_DT, (actor + DaEnGessoChild::OFFSET_UNK_584) as u32, 0);
        }
        call2(
            MDL_DT,
            (actor + DaEnGessoChild::OFFSET_UNK_544) as u32,
            0xFFFF_FFFF,
        );
        call2(D_HEAP_ALLOCATOR_DT, gesso_child.unk_524_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, actor as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// `gessoMini` registration callback (third variant).
///
/// Same flow as [`release_object_and_free_80a65350`]; the class table installs this copy on
/// another record of the `gessoMini` family.
///
/// # Original
/// - Ghidra: `FUN_80a665c0` at `0x80A665C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a665c0_FUN_80a665c0.c`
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
/// high - the body is identical to [`release_object_and_free_80a65350`].
pub unsafe fn release_object_and_free_80a665c0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// `gessoMini` registration callback (fourth variant).
///
/// Same flow as [`release_object_and_free_80a65350`]; the fourth copy of the class callback.
///
/// # Original
/// - Ghidra: `FUN_80a66620` at `0x80A66620` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66620_FUN_80a66620.c`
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
/// high - the body is identical to [`release_object_and_free_80a65350`].
pub unsafe fn s_f_state_virtual_id_da_en_gesso_child_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the constant data word `0x80357C74`.
///
/// # Original
/// - Ghidra: `FUN_80a66680` at `0x80A66680` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66680_FUN_80a66680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The data-section word `0x80357C74`.
///
/// # Side effects
/// None.
///
/// # Safety
/// This function touches no memory.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn return_data_80357c74_80a66680() -> u32 {
    0x8035_7C74
}

/// Returns the constant data word `0x80357BF4`.
///
/// This is the same word as [`return_data_80357bf4_80a65410`]; the table reuses the producer
/// for a second record.
///
/// # Original
/// - Ghidra: `FUN_80a66690` at `0x80A66690` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66690_FUN_80a66690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The data-section word `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// This function touches no memory.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn return_data_80357bf4_80a66690() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` owner chain of the next support object.
///
/// Five unrolled steps invoke the `+0x0C` slot of `owner = *(object + 0x30)`;
/// when all five report zero the function re-enters on the fifth owner. Same
/// shape as [`s_f_state_virtual_id_da_en_bounce_ball_super_id`] and [`s_f_state_virtual_id_da_en_gokubuto_big_pile_upper_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a66780` at `0x80A66780` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66780_FUN_80a66780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the recursive result.
///
/// # Side effects
/// Invokes the `+0x0C` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must stay valid for the walk.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the slot argument is
/// inferred from the live `r3`.
pub unsafe fn s_f_state_virtual_id_da_en_gesso_child_super_id(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        step += 1;
        if step == 5 {
            // observed: the export re-enters on the fifth owner itself.
            return platform::in_frame(crate::platform::rel(0x80A6_6780u32), || s_f_state_virtual_id_da_en_gesso_child_super_id(AgOwnerChainNode::at(current as usize).owner() as usize));
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
    current
}

/// Compares the support object's `:`-suffixed name with a candidate.
///
/// Both strings are trimmed at their first `:`, the object name comes from its
/// `+0x20` slot, and the suffixes are compared with `0x802E1AB4`. Same shape as
/// [`s_f_state_id_da_en_bounce_ball_is_same_name`] and [`s_f_state_id_da_en_gokubuto_big_pile_upper_is_same_name`].
///
/// # Original
/// - Ghidra: `FUN_80a66860` at `0x80A66860` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66860_FUN_80a66860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose `+0x20` slot returns its name.
/// * `name` - candidate C string.
///
/// # Returns
/// `1` when both suffixes compare equal, `0` otherwise.
///
/// # Side effects
/// None beyond the two string walks and the `+0x20` slot.
///
/// # Safety
/// Both name strings must be NUL-terminated; the object vtable must be live.
///
/// # Confidence
/// high - the two trims, the slot and the compare are literal.
pub unsafe fn s_f_state_id_da_en_gesso_child_is_same_name(object: usize, name: usize) -> u32 {
    let mut candidate = name;
    let found = call2(STRRCHR, name as u32, 0x3A) as usize;
    if found != 0 {
        candidate = found + 1;
    }
    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_suffix = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    // observed: the export adds 1 unconditionally, even when the search failed.
    let result = call2(STRCMP, (own_suffix + 1) as u32, candidate as u32);
    (result == 0) as u32
}

/// First state destroying-destructor trampoline of the seventh skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a66920` at `0x80A66920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66920_FUN_80a66920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object passed in `r3`.
/// * `param_2` - object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_gesso_child_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second state destroying-destructor trampoline; byte-identical to
/// [`s_f_state_id_da_en_gesso_child_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a66950` at `0x80A66950` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a66950_FUN_80a66950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object passed in `r3`.
/// * `param_2` - object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_gesso_child_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
