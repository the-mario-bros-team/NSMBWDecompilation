//! `daEnWaterBubbleBullet_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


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
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(W94_FN_8006CD40, actor as u32);

    platform::write_u32(actor + 0x5E0, crate::game::layouts::DBaseActor::at(actor as usize).speed().x().to_bits());
    platform::write_u32(actor + 0x5E4, crate::game::layouts::DBaseActor::at(actor as usize).speed().y().to_bits());
    platform::write_u32(actor + 0x5E8, crate::game::layouts::DBaseActor::at(actor as usize).speed().z().to_bits());
    let grounded = call1(W94_FN_80096E60, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(actor + 0x5E0)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(actor + 0x5E4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(actor + 0x5E8)));

    if platform::read_u32(actor + 0x5F8) == 0 {
        if grounded == 0 {
            platform::write_u32(actor + 0x5F8, 1);
            platform::write_u32(actor + 0x5BC, 0);
            platform::write_u32(actor + 0x5C8, 0);
            platform::write_u32(actor + 0x5D4, 0);
        }
    } else if grounded != 0 {
        call2(W94_FN_80064D10, actor as u32, 1);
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
    let actor = call1(W94_FN_801628C0, 0x600) as usize;
    if actor != 0 {
        call1(W94_FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W94_VT_80B6C368) as u32);
        call1(W94_FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(W94_FN_80169CD0, (actor + 0x544) as u32);
        call1(W94_FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(W94_VT_80B330E0) as u32);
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
pub unsafe fn fn_80b21ac0(actor: usize, target: usize) {
    let target_vtable = platform::read_u32(target + 0x60) as usize;
    call1(
        platform::read_u32(target_vtable + 0x6C) as usize,
        target as u32,
    );

    let divisor = if platform::read_u32(actor + 0x5F4) > 9 {
        read_f32(crate::platform::rel(W94_F32_80B32830))
    } else {
        read_f32(crate::platform::rel(W94_F32_80B32820))
    };
    let vertical = read_f32(actor + 0xEC);
    if vertical == read_f32(crate::platform::rel(W94_F32_80B32814)) {
        let lateral = read_f32(actor + 0xE8);
        if lateral != read_f32(crate::platform::rel(W94_F32_80B32814)) {
            let mut amount = (lateral.abs() / divisor) as f64;
            if lateral < read_f32(crate::platform::rel(W94_F32_80B32814)) {
                amount = -amount;
            }
            call2_f64(W94_FN_8012F8E0, amount, target as u32);
        }
    } else {
        let mut amount = (vertical.abs() / divisor) as f64;
        if vertical < read_f32(crate::platform::rel(W94_F32_80B32814)) {
            amount = -amount;
        }
        call2_f64(W94_FN_8012F810, amount, target as u32);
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
pub unsafe fn fn_80b21bd0(actor: usize) {
    call5(
        W94_FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W94_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        W94_FN_800DF180,
        platform::read_u32(W94_DAT_8042A038) + 4,
        crate::platform::rel(W94_STR_WATERBUBBLE),
        crate::platform::rel(W94_STR_G3D_WATERBUBBLE_BRRES),
    );
    platform::write_u32(actor + 0x540, model);

    let clip = call2(W94_FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(W94_STR_WATERBUBBLE));
    let mut body_ref = crate::platform::GuestLocal::new( [clip]);
    call6(
        W94_FN_80169D90,
        (actor + 0x544) as u32,
        body_ref.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(W94_FN_80064BF0, (actor + 0x544) as u32);

    let anim = call2(W94_FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(W94_STR_WATERBUBBLE));
    let mut body_pair = crate::platform::GuestLocal::new( [clip]);
    let mut anim_pair = crate::platform::GuestLocal::new( [anim]);
    call5(
        W94_FN_801650D0,
        (actor + 0x584) as u32,
        body_pair.as_mut_ptr() as u32,
        anim_pair.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    let mut anim_ref = crate::platform::GuestLocal::new( [anim]);
    call4(
        W94_FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        anim_ref.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W94_FN_80169F80,
        1.0,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call1(W94_FN_800690E0, (actor + 0x524) as u32);
}

/// Rebuilds the `waterbubble` `+0x7C` matrix from the actor pose.
///
/// Same shape as [`fn_80b20e90`] with the `+0x544` holder instead of `+0x6B8`,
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
pub unsafe fn fn_80b21cf0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = platform::read_u32(actor + 0xAC);
    position[1] = platform::read_u32(actor + 0xB0);
    position[2] = platform::read_u32(actor + 0xB4);
    let angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    call3(
        W94_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_ptr() as u32,
        1,
    );
    call4_f64x3(
        W94_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (actor + 0x7C) as u32,
    );

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        W94_FN_8016EDD0,
        (actor + 0x7C) as u32,
        angle_y.as_mut_ptr() as u32,
    );
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        W94_FN_8016ECB0,
        (actor + 0x7C) as u32,
        angle_x.as_mut_ptr() as u32,
    );
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        W94_FN_8016EEF0,
        (actor + 0x7C) as u32,
        angle_z.as_mut_ptr() as u32,
    );

    call2(W94_FN_8016A170, (actor + 0x544) as u32, (actor + 0x7C) as u32);
    call2(W94_FN_8016A150, (actor + 0x544) as u32, (actor + 0xDC) as u32);
    call2(W94_FN_8016A1A0, (actor + 0x544) as u32, 0);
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
pub unsafe fn fn_80b21eb0(actor: usize, mode: i32) -> usize {
    if actor != 0 {
        // observed: the export tests `actor + 0x584 != 0`, which is only false
        // when the actor is null; the check is kept for shape.
        if actor + 0x584 != 0 {
            call2(W94_FN_80168D80, (actor + 0x584) as u32, 0);
        }
        call2(W94_FN_80169D20, (actor + 0x544) as u32, 0xFFFF_FFFF);
        call2(W94_FN_80069060, (actor + 0x524) as u32, 0xFFFF_FFFF);
        call2(W94_FN_80095130, actor as u32, 0);
        if mode > 0 {
            call1(W94_FN_80162920, actor as u32);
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
/// high - identical to [`fn_80b214e0`]; the guard, teardown and mode test are
/// literal.
pub unsafe fn s_f_state_virtual_id_da_en_water_bubble_bullet_destruct(actor: usize, mode: i32) -> usize {
    if actor != 0 {
        call2(W94_FN_8015F800, actor as u32, 0);
        if mode > 0 {
            call1(W94_FN_802B9280, actor as u32);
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
