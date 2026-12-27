//! `daEnWaterBubbleBullet_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DaEnWaterBubbleBullet};

/// Module data at `0x80B6_C368`.
const VTABLE_80B6C368: usize = 0x80B6_C368;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: usize = 0x80B3_30E0;
/// Module data at `0x80B3_2830`.
const F32_80B32830: usize = 0x80B3_2830;
/// Module data at `0x80B3_2820`.
const F32_80B32820: usize = 0x80B3_2820;
/// Module data at `0x80B3_2814`.
const F32_80B32814: usize = 0x80B3_2814;
/// Module data at `0x8037_7C48`.
const DATA_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const DATA_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B6_C35C`.
const STR_WATERBUBBLE: u32 = 0x80B6_C35C;
/// Module data at `0x80B6_C344`.
const STR_G3D_WATERBUBBLE_BRRES: u32 = 0x80B6_C344;


/// Per-frame step that saves the velocity triple, moves, and restores it.
///
/// The holder's `+0x1C` slot runs first, then `0x8006CD40(actor)`. The
/// `+0xE8`..`+0xF0` triple is copied to `+0x5E0`..`+0x5E8`, the ground test
/// `0x80096E60(actor)` runs, and the triple is copied back. A zero `+0x5F8`
/// latch is set when the test answered zero and clears `+0x5BC`, `+0x5C8` and
/// `+0x5D4`; an already-set latch instead ends the actor with
/// `0x80064D10(actor, 1)` when the test answered non-zero.
///
/// # Original
/// - Ghidra: `FUN_80b21df0` at `0x80B21DF0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b21df0_FUN_80b21df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x600`-byte `waterbubble` actor.
///
/// # Side effects
/// Moves the actor, writes `+0x5E0..+0x5E8`, `+0x5F8`, `+0x5BC`, `+0x5C8` and
/// `+0x5D4`, and may end the actor.
///
/// # Safety
/// The holder must be constructed and `actor` live.
///
/// # Confidence
/// medium - the save/restore pairs and both latch branches are literal; the
/// meaning of `0x80096E60`'s answer is `// inferred:` from the branch.
pub unsafe fn da_en_water_bubble_bullet_execute_state_move(actor: usize) {
    let water_bubble_bullet = DaEnWaterBubbleBullet::at(actor);
    let holder_vtable = water_bubble_bullet.unk_544() as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32,
    );
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    water_bubble_bullet.set_unk_5e0(crate::game::layouts::DBaseActor::at(actor as usize).speed().x().to_bits());
    water_bubble_bullet.set_unk_5e4(crate::game::layouts::DBaseActor::at(actor as usize).speed().y().to_bits());
    water_bubble_bullet.set_unk_5e8(crate::game::layouts::DBaseActor::at(actor as usize).speed().z().to_bits());
    let grounded = call1(D_EN_EN_BG_CHECK, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(water_bubble_bullet.unk_5e0()));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(water_bubble_bullet.unk_5e4()));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(water_bubble_bullet.unk_5e8()));

    if water_bubble_bullet.unk_5f8() == 0 {
        if grounded == 0 {
            water_bubble_bullet.set_unk_5f8(1);
            water_bubble_bullet.set_unk_5bc(0);
            water_bubble_bullet.set_unk_5c8(0);
            water_bubble_bullet.set_unk_5d4(0);
        }
    } else if grounded != 0 {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
    }
}


/// Allocates the `0x600`-byte `waterbubble` sibling actor.
///
/// `0x801628C0(0x600)`, the base constructor `0x80094E80`, the class vtable
/// `0x80B6C368` at `+0x60`, then the `+0x524` model block, the cleared
/// `+0x540`, the `+0x544` holder and the `+0x584` animation holder whose
/// vtable is replaced by `0x80B330E0`.
///
/// # Original
/// - Ghidra: `FUN_80b21660` at `0x80B21660` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b21660_FUN_80b21660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x600` bytes and initialises two holders.
///
/// # Safety
/// The allocator, the base constructor and both holder initialisers must be
/// callable.
///
/// # Confidence
/// high - the size, the vtable and every store are literal.
pub unsafe fn da_en_water_bubble_bullet_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x600) as usize;
    let water_bubble_bullet = DaEnWaterBubbleBullet::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B6C368) as u32);
        call1(D_HEAP_ALLOCATOR_CT, water_bubble_bullet.unk_524_addr());
        water_bubble_bullet.set_unk_540(0);
        call1(MDL_CT, (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32);
        call1(FANM_CT, (actor + DaEnWaterBubbleBullet::OFFSET_UNK_584) as u32);
        water_bubble_bullet.set_unk_584(crate::platform::rel(VTABLE_80B330E0) as u32);
    }
    actor
}

/// Tilts the `waterbubble` sub-object towards its `+0xE8`/`+0xEC` velocity.
///
/// The `+0x6C` slot of the second object runs first. The divisor is `4.0`
/// when the actor's `+0x5F4` word exceeds `9`, otherwise `10.0`. A zero `+0xEC`
/// falls back to `+0xE8` through the `0x8012F8E0` setter; a non-zero `+0xEC`
/// goes through `0x8012F810`. Both pass `abs(value) / divisor` with the sign of
/// the original value.
///
/// # Original
/// - Ghidra: `FUN_80b21ac0` at `0x80B21AC0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b21ac0_FUN_80b21ac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x600`-byte `waterbubble` actor.
/// - `target`: the sub-object whose `+0x6C` slot runs first.
///
/// # Side effects
/// One slot call and one rotation setter.
///
/// # Safety
/// Both objects must be live and both vtables valid.
///
/// # Confidence
/// medium - the two branches and the sign handling are literal; the two
/// setters' exact axis is `// inferred:` from their pair of call sites.
pub unsafe fn water_bubble_bullet_set_player_uzu_speed_80b21ac0(actor: usize, target: usize) {
    let water_bubble_bullet = DaEnWaterBubbleBullet::at(actor);
    call1(
        vmethod(target, VPTR, 0x6C),
        target as u32,
    );

    let divisor = if water_bubble_bullet.unk_5f4() > 9 {
        read_f32(crate::platform::rel(F32_80B32830))
    } else {
        read_f32(crate::platform::rel(F32_80B32820))
    };
    let vertical = water_bubble_bullet.unk_ec();
    if vertical == read_f32(crate::platform::rel(F32_80B32814)) {
        let lateral = water_bubble_bullet.unk_e8();
        if lateral != read_f32(crate::platform::rel(F32_80B32814)) {
            let mut amount = (lateral.abs() / divisor) as f64;
            if lateral < read_f32(crate::platform::rel(F32_80B32814)) {
                amount = -amount;
            }
            call2_f64(D_AC_PY_SET_UZU_SPEED_F, amount, target as u32);
        }
    } else {
        let mut amount = (vertical.abs() / divisor) as f64;
        if vertical < read_f32(crate::platform::rel(F32_80B32814)) {
            amount = -amount;
        }
        call2_f64(D_AC_PY_SET_UZU_SPEED_Y, amount, target as u32);
    }
}

/// Binds `g3d/waterbubble.brres` and the `waterbubble` clip.
///
/// The `+0x524` model block is configured, `g3d/waterbubble.brres` loads into
/// `+0x540`, the model goes to the `+0x544` holder with element size `0x20`,
/// and the `waterbubble` clip pair is attached to the `+0x584` animation
/// holder through `0x801650D0`/`0x801651F0` with a `1.0` blend.
///
/// # Original
/// - Ghidra: `FUN_80b21bd0` at `0x80B21BD0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b21bd0_FUN_80b21bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x600`-byte `waterbubble` actor.
///
/// # Side effects
/// Loads a BRRES archive, creates both holders and attaches an animation.
///
/// # Safety
/// The archive manager, the model block and both holders must be valid.
///
/// # Confidence
/// high - both clip lookups, the element size and every call are literal, and
/// the body matches the other translated water-bubble binders.
pub unsafe fn water_bubble_bullet_load_model_and_clip_80b21bd0(actor: usize) {
    let water_bubble_bullet = DaEnWaterBubbleBullet::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        water_bubble_bullet.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DATA_80377C48),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DATA_8042A038) + 4,
        crate::platform::rel(STR_WATERBUBBLE),
        crate::platform::rel(STR_G3D_WATERBUBBLE_BRRES),
    );
    water_bubble_bullet.set_unk_540(model);

    let clip = call2(RES_FILE_GET_RES_MDL, (actor + DaEnWaterBubbleBullet::OFFSET_UNK_540) as u32, crate::platform::rel(STR_WATERBUBBLE));
    let mut body_ref = crate::platform::GuestLocal::new( [clip]);
    call6(
        MDL_CREATE,
        (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32,
        body_ref.as_mut_ptr() as u32,
        water_bubble_bullet.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32);

    let anim = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnWaterBubbleBullet::OFFSET_UNK_540) as u32, crate::platform::rel(STR_WATERBUBBLE));
    let mut body_pair = crate::platform::GuestLocal::new( [clip]);
    let mut anim_pair = crate::platform::GuestLocal::new( [anim]);
    call5(
        ANM_CHR_CREATE,
        (actor + DaEnWaterBubbleBullet::OFFSET_UNK_584) as u32,
        body_pair.as_mut_ptr() as u32,
        anim_pair.as_mut_ptr() as u32,
        water_bubble_bullet.unk_524_addr(),
        0,
    );
    let mut anim_ref = crate::platform::GuestLocal::new( [anim]);
    call4(
        ANM_CHR_SET_ANM,
        (actor + DaEnWaterBubbleBullet::OFFSET_UNK_584) as u32,
        (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32,
        anim_ref.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        1.0,
        (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32,
        (actor + DaEnWaterBubbleBullet::OFFSET_UNK_584) as u32,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, water_bubble_bullet.unk_524_addr());
}

/// Rebuilds the `waterbubble` `+0x7C` matrix from the actor pose.
///
/// Same shape as [`rebuild_help_matrix_80b20e90`] with the `+0x544` holder instead of `+0x6B8`,
/// and without the trailing sub-object call.
///
/// # Original
/// - Ghidra: `FUN_80b21cf0` at `0x80B21CF0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b21cf0_FUN_80b21cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x600`-byte `waterbubble` actor.
///
/// # Side effects
/// Rewrites `+0x7C` and attaches it to the `+0x544` holder.
///
/// # Safety
/// The position, angle triple and holder must be readable and constructed.
///
/// # Confidence
/// medium - every call and formula is literal; the three matrix setters are
/// addressed but not named.
pub unsafe fn water_bubble_bullet_rebuild_model_matrix_80b21cf0(actor: usize) {
    let water_bubble_bullet = DaEnWaterBubbleBullet::at(actor);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = water_bubble_bullet.unk_ac();
    position[1] = water_bubble_bullet.unk_b0();
    position[2] = water_bubble_bullet.unk_b4();
    let angles = crate::platform::GuestLocal::new( [
        water_bubble_bullet.unk_100(),
        water_bubble_bullet.unk_102(),
        water_bubble_bullet.unk_104(),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        water_bubble_bullet.unk_7c_addr(),
    );

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        M_MTX_YROT_M,
        water_bubble_bullet.unk_7c_addr(),
        angle_y.as_mut_ptr() as u32,
    );
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        M_MTX_XROT_M,
        water_bubble_bullet.unk_7c_addr(),
        angle_x.as_mut_ptr() as u32,
    );
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        M_MTX_ZROT_M,
        water_bubble_bullet.unk_7c_addr(),
        angle_z.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32, water_bubble_bullet.unk_7c_addr());
    call2(SCN_LEAF_SET_SCALE, (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32, water_bubble_bullet.unk_dc_addr());
    call2(SCN_LEAF_CALC, (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32, 0);
}

/// Full destructor of the `waterbubble` actor.
///
/// Releases the `+0x584` animation holder, the `+0x544` holder, the `+0x524`
/// model block and the base actor; a positive mode then frees the storage.
///
/// # Original
/// - Ghidra: `FUN_80b21eb0` at `0x80B21EB0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b21eb0_FUN_80b21eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Safety
/// `actor` must be null or a fully constructed object of this class.
///
/// # Confidence
/// high - every release call, its sentinel and the mode test are literal.
pub unsafe fn water_bubble_bullet_destruct_80b21eb0(actor: usize, mode: i32) -> usize {
    let water_bubble_bullet = DaEnWaterBubbleBullet::at(actor);
    if actor != 0 {
        // observed: the export tests `actor + 0x584 != 0`, which is only false
        // when the actor is null; the check is kept for shape.
        if (actor as u32).wrapping_add(0x584) != 0 {
            call2(
                FANM_DT,
                (actor + DaEnWaterBubbleBullet::OFFSET_UNK_584) as u32,
                0,
            );
        }
        call2(
            MDL_DT,
            (actor + DaEnWaterBubbleBullet::OFFSET_UNK_544) as u32,
            0xFFFF_FFFF,
        );
        call2(
            D_HEAP_ALLOCATOR_DT,
            water_bubble_bullet.unk_524_addr(),
            0xFFFF_FFFF,
        );
        call2(D_EN_DT, actor as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// Deleting destructor of the `waterbubble` actor.
///
/// # Original
/// - Ghidra: `FUN_80b22050` at `0x80B22050` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22050_FUN_80b22050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the object being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Safety
/// `actor` must be null or a fully constructed object of this class.
///
/// # Confidence
/// high - identical to [`delete_help_state_80b214e0`]; the guard, teardown and mode test are
/// literal.
pub unsafe fn s_f_state_virtual_id_da_en_water_bubble_bullet_destruct(actor: usize, mode: i32) -> usize {
    if actor != 0 {
        call2(S_STATE_ID_DT, actor as u32, 0);
        if mode > 0 {
            call1(DL, actor as u32);
        }
    }
    actor
}

/// First argument-swapping forwarder of the `0x80B22170` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80b22170` at `0x80B22170` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22170_FUN_80b22170.c`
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
/// low - the reshuffle is literal; the target and the words' roles are not
/// established.
pub unsafe fn s_f_state_id_da_en_water_bubble_bullet_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, identical to [`s_f_state_id_da_en_water_bubble_bullet_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80b221a0` at `0x80B221A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b221a0_FUN_80b221a0.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_water_bubble_bullet_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_water_bubble_bullet_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
