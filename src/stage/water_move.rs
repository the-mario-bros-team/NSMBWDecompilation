//! `daWaterMove_c`: 13 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorState, DBaseActor, DaWaterMove};
use crate::game::bases::*;


/// Replaces the Y coordinate at `+0xB0` with `0x80752AC0(+0xB0)`.
///
/// # Original
/// - Ghidra: `FUN_80752ca0` at `0x80752CA0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80752ca0_FUN_80752ca0.c`
///
/// # Arguments
/// * `this` - the actor; Y at `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Overwrites `+0xB0` with the callee's single-precision return.
///
/// # Safety
/// `this + 0xB0` must be writable; `0x80752AC0` must take one `f32` and return
/// one `f32` (the raw call sets only `f1` and reads only `f1`).
///
/// # Confidence
/// high - the load, the call and the store are literal.
pub unsafe fn da_water_move_execute_state_udmove(this: usize) {
    let base_actor = DBaseActor::at(this);
    let value = base_actor.pos().y();
    // observed 0x80752CB0..0x80752CB8: r3 is still `this`.
    let result = crate::platform::guest_fn!(crate::platform::rel(0x8075_2AC0usize), fn(u32, f32) -> f32)(
        this as u32,
        value,
    );
    base_actor.pos().set_y(result);
}

/// Replaces the X coordinate at `+0xAC` with `0x80752AC0(+0xAC)`.
///
/// # Original
/// - Ghidra: `FUN_80752d10` at `0x80752D10` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80752d10_FUN_80752d10.c`
///
/// # Arguments
/// * `this` - the actor; X at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Overwrites `+0xAC` with the callee's single-precision return.
///
/// # Safety
/// `this + 0xAC` must be writable.
///
/// # Confidence
/// high - the load, the call and the store are literal.
pub unsafe fn da_water_move_execute_state_lrmove(this: usize) {
    let base_actor = DBaseActor::at(this);
    let value = base_actor.pos().x();
    // observed: r3 is still `this`, as in [`da_water_move_execute_state_udmove`].
    let result = crate::platform::guest_fn!(crate::platform::rel(0x8075_2AC0usize), fn(u32, f32) -> f32)(
        this as u32,
        value,
    );
    base_actor.pos().set_x(result);
}


/// Registers the three `daWaterMove_c` states.
///
/// The descriptors at `0x80831ED0..0x80831F50` use the state vtable
/// `0x80812F68`, the parameter blocks at `0x80812EA0`, `0x80812EC4` and
/// `0x80812EE8`, and the state destructor `0x80753050`. The names are
/// `StateID_Wait`, `StateID_Udmove` and `StateID_Lrmove`.
///
/// # Original
/// `FUN_80752DD0`, `0x80752DD0`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/80752dd0_FUN_80752dd0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds and links three state-name objects; the `0x802DCD74`/
/// `0x802DCDC0` save/restore thunk is omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - all nine parameter words per state and every link address are
/// explicit.
pub unsafe fn da_water_move_register_states() {
    register_state_desc(
        crate::platform::rel(0x8083_1ED0),
        crate::platform::rel(0x8081_2F0C),
        crate::platform::rel(0x8081_2F68),
        crate::platform::rel(0x8081_2EA0),
        crate::platform::rel(0x8075_3050),
        crate::platform::rel(0x8083_1EC0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1F10),
        crate::platform::rel(0x8081_2F28),
        crate::platform::rel(0x8081_2F68),
        crate::platform::rel(0x8081_2EC4),
        crate::platform::rel(0x8075_3050),
        crate::platform::rel(0x8083_1F00),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1F50),
        crate::platform::rel(0x8081_2F48),
        crate::platform::rel(0x8081_2F68),
        crate::platform::rel(0x8081_2EE8),
        crate::platform::rel(0x8075_3050),
        crate::platform::rel(0x8083_1F40),
    );
}

/// Destroys one registered `daWaterMove_c` state object.
///
/// # Original
/// `FUN_80753050`, `0x80753050`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80753050_FUN_80753050.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn da_water_move_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates and constructs the `0x4C0`-byte `obj_waterfloat` actor.
///
/// # Original
/// `FUN_80752100`, `0x80752100`, 156 bytes,
/// `work/ghidra/rel-d_basesNP/export/80752100_FUN_80752100.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Runs the shared base constructor, installs vtable `0x80812DC0`, initialises
/// the interface at `+0x3D4`, clears `+0x3F0`, initialises the model object
/// `+0x3F4`, installs the two animation vtables at `+0x438`, initialises the
/// clip object `+0x444` and clears `+0x460`.
///
/// # Safety
/// The heap and shared actor constructor must be ready.
///
/// # Confidence
/// high - the allocation, vtable, two literal vtables and every field write
/// are explicit.
pub unsafe fn da_water_move_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4C0) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DActorState::OFFSET_VPTR, crate::platform::rel(0x8081_2DC0));
        abi_call1!(0x8006_9020, object + DaWaterMove::OFFSET_UNK_3D4);
        DaWaterMove::at(object as usize).set_unk_3f0(0);
        abi_call1!(0x8016_9CD0, object + DaWaterMove::OFFSET_UNK_3F4);
        DaWaterMove::at(object as usize).set_unk_434(0);
        DaWaterMove::at(object as usize).set_unk_438(0x8032_95D8);
        DaWaterMove::at(object as usize).set_unk_43c(0);
        DaWaterMove::at(object as usize).set_unk_440(0);
        abi_call1!(0x8016_A5E0, object + DaWaterMove::OFFSET_UNK_444);
        DaWaterMove::at(object as usize).set_unk_438(0x8032_9578);
        DaWaterMove::at(object as usize).set_unk_460(0);
    }
    object
}

/// Notifies `0x800EBB30` with the actor field `+0x4A4` and returns `1`.
///
/// # Original
/// `FUN_807525A0`, `0x807525A0`, 52 bytes,
/// `work/ghidra/rel-d_basesNP/export/807525a0_FUN_807525a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x4C0`-byte `obj_waterfloat` object; field `+0x4A4`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x800EBB30(*(0x8042A100), actor[+0x4A4])`. The role of the call is
/// `// unknown:`; `0x8042A100` is the manager pointer used by the water-actor
/// family.
///
/// # Safety
/// `actor` must be live and the global manager initialised.
///
/// # Confidence
/// high - both arguments and the constant return are explicit; the callee
/// role remains unresolved.
pub unsafe fn water_move_notify_field_4a4(actor: usize) -> u32 {
    abi_call2!(
        0x800E_BB30,
        platform::read_u32(0x8042_A100),
        DaWaterMove::at(actor).unk_4a4()
    );
    1
}

/// Loads `g3d/obj_waterfloat.brres` and binds its pane and animation.
///
/// # Original
/// `FUN_807525E0`, `0x807525E0`, 328 bytes,
/// `work/ghidra/rel-d_basesNP/export/807525e0_FUN_807525e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x4C0`-byte [`da_water_move_c_class_init`] object; variant `+0x4B4`,
///   interface `+0x3D4`, resource `+0x3F0`, model `+0x3F4`, animation
///   `+0x434`, clip `+0x438`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens accessor `+0x3D4` at priority `0x20`, loads the BRRES, selects the
/// pane and animation names from the tables at `0x80812D7C` / `0x80812D88`
/// with the `+0x4B4` variant, builds the clip at `0x224`, binds the model and
/// starts it at rate `0x85`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the strings, variant tables, priorities and clip construction are
/// explicit; `0x800DF180` remains the unresolved BRRES loader.
pub unsafe fn water_move_load_model(actor: usize) {
    let water_move = DaWaterMove::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaWaterMove::OFFSET_UNK_3D4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_2DB0u32),
        crate::platform::rel(0x8081_2D94u32)
    );
    water_move.set_unk_3f0(resource);

    let variant = water_move.unk_4b4() as usize;
    let pane = crate::game::layouts::RecWaterMoveLoadModelBlock::at(crate::platform::rel(0x8081_2D7C)).unk_0(variant);
    let model = abi_call2!(0x8023_9E30, actor + DaWaterMove::OFFSET_UNK_3F0, pane);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaWaterMove::OFFSET_UNK_3F4,
        binding.as_mut_ptr() as u32,
        actor + DaWaterMove::OFFSET_UNK_3D4,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaWaterMove::OFFSET_UNK_3F4);

    let animation_name = crate::game::layouts::RecWaterMoveLoadModelBlock::at(crate::platform::rel(0x8081_2D88)).unk_0(variant);
    let animation = abi_call2!(0x8023_A270, actor + DaWaterMove::OFFSET_UNK_3F0, animation_name);
    water_move.set_unk_434(animation);

    // observed: the C keeps `local_24 = model` and `local_28 = animation` as
    // two separate stack scalars, then passes the animation alone to the
    // model start call.
    let mut model_value = crate::platform::GuestLocal::new( model);
    let mut animation_value = crate::platform::GuestLocal::new( animation);
    abi_call6!(
        0x8016_7420,
        actor + DaWaterMove::OFFSET_UNK_438,
        (model_value.as_mut_ptr() as *mut u32) as u32,
        (animation_value.as_mut_ptr() as *mut u32) as u32,
        actor + DaWaterMove::OFFSET_UNK_3D4,
        0,
        1
    );
    let mut animation_only = crate::platform::GuestLocal::new( [animation]);
    abi_call5!(
        0x8016_7800,
        actor + DaWaterMove::OFFSET_UNK_438,
        actor + DaWaterMove::OFFSET_UNK_3F4,
        animation_only.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_E828)),
        (actor + DaWaterMove::OFFSET_UNK_3F4) as u32,
        (actor + DaWaterMove::OFFSET_UNK_438) as u32,
    );
    abi_call3!(0x8016_A2A0, actor + DaWaterMove::OFFSET_UNK_3F4, 0xFFFF_FFFF, 0x85);
    abi_call1!(0x8006_90E0, actor + DaWaterMove::OFFSET_UNK_3D4);
}

/// Per-frame model transform of the `obj_waterfloat` actor.
///
/// Builds the `+0x7C` matrix from the world position `+0xAC..+0xB4` and the three
/// `s16` angles `+0x100..+0x104`, applies the actor scale `+0xDC..+0xE4`, steps
/// the blend factor `+0x4A0` toward `0` or `1` depending on `+0x4A8`, then
/// composes two "lean" rotations and constant Y-scale pairs around the spinning
/// angles `+0x488`/`+0x48C`, advances both spin angles, and hands the matrix to
/// the model holder `+0x3F4`.
///
/// # Original
/// - Ghidra: `FUN_80752730` at `0x80752730` (628 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80752730_FUN_80752730.c`
///
/// # Arguments
/// * `this` - the `0x4C0`-byte `obj_waterfloat` actor (constructor
///   [`da_water_move_c_class_init`]).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites `+0x7C` (3 x 4 matrix), `+0x488`/`+0x48C` (spin angles) and
/// `+0x4A0` (blend), and forwards the matrix to `+0x3F4`.
///
/// # Safety
/// `this` must be live and the holder at `+0x3F4` initialised.
///
/// # Confidence
/// medium - every float, call and branch is literal, but `0x8015F140`'s
/// `(target, rate, limit, band)` contract and `0x8016EEF0`'s `s16 * 1/256`
/// rotation are taken from their `main.dol` bodies, not from this caller.
pub unsafe fn water_move_update_model_transform(this: usize) {
    let base_actor = DBaseActor::at(this);
    let water_move = DaWaterMove::at(this);
    // 1. Position and the three s16 angles, adjusted in place.
    let mut pos = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let mut ang = crate::platform::GuestLocal::new( [
        (base_actor.angle().x() as u16) as i16,
        (base_actor.angle().y() as u16) as i16,
        (base_actor.angle().z() as u16) as i16,
    ]);
    // unknown: 0x80064AF0 is a bctr thunk through the SDA slot r13-0x5458; the
    // installed hook is normally a no-op on the vector.
    abi_call3!(
        0x8006_4AF0,
        pos.as_mut_ptr() as u32,
        ang.as_mut_ptr() as u32,
        1,
    );

    // 2. Translation matrix.
    call_f32x3_u32(0x801C_0BD0, pos[0], pos[1], pos[2], (this + DBaseActor::OFFSET_MATRIX) as u32);

    // 3. Scale matrix, concatenated onto the translation.
    let mut scale0 = crate::platform::GuestLocal::new( [0f32; 12]);
    call_f32x3_u32(
        0x801C_0C60,
        base_actor.scale().x(),
        base_actor.scale().y(),
        base_actor.scale().z(),
        scale0.as_mut_ptr() as u32,
    );
    abi_call3!(0x801C_0540, this + DBaseActor::OFFSET_MATRIX, scale0.as_ptr() as u32, this + DBaseActor::OFFSET_MATRIX);

    // 4. Blend step: slow toward 0, or fast toward 1.
    if water_move.unk_4a8() == 0 {
        call_f32x4_u32(0x8015_F140, 0.0, 0.025, 0.01, 1e-8f32, (this + DaWaterMove::OFFSET_UNK_4A0) as u32);
    } else {
        call_f32x4_u32(0x8015_F140, 1.0, 0.5, 1.0, 0.1, (this + DaWaterMove::OFFSET_UNK_4A0) as u32);
    }

    // 5. First lean: rotation by (i32)(+0x488), fctiwz truncates toward zero.
    let mut lean_a = crate::platform::GuestLocal::new( (water_move.unk_488() as i32) as i16);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, (lean_a.as_ptr() as *const i16) as u32);

    // 6. Constant Y scale 1.07 (both blend ends are equal, so +0x4A0 cancels).
    let blend_a = water_move.unk_4a0();
    let sy_a = 1.07f32 + blend_a * (1.07f32 - 1.07f32);
    let mut scale1 = crate::platform::GuestLocal::new( [0f32; 12]);
    call_f32x3_u32(0x801C_0C60, 1.0, sy_a, 1.0, scale1.as_mut_ptr() as u32);
    abi_call3!(0x801C_0540, this + DBaseActor::OFFSET_MATRIX, scale1.as_ptr() as u32, this + DBaseActor::OFFSET_MATRIX);

    // 7. Un-lean by -(i32)(+0x488).
    let neg_a = -water_move.unk_488();
    let mut lean_b = crate::platform::GuestLocal::new( (neg_a as i32) as i16);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, (lean_b.as_ptr() as *const i16) as u32);

    // 8. Advance the first spin angle.
    water_move.set_unk_488(// observed: `250 + blend * span` first, then added to the angle.
        water_move.unk_488()
            + (250.0 + water_move.unk_4a0() * (2550.0 - 250.0)),
    );

    // 9. Second lean by -(i32)(+0x48C).
    let neg_b = -water_move.unk_48c();
    let mut lean_c = crate::platform::GuestLocal::new( (neg_b as i32) as i16);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, (lean_c.as_ptr() as *const i16) as u32);

    // 10. Constant Y scale 1.03.
    let blend_b = water_move.unk_4a0();
    let sy_b = 1.03f32 + blend_b * (1.03f32 - 1.03f32);
    let mut scale2 = crate::platform::GuestLocal::new( [0f32; 12]);
    call_f32x3_u32(0x801C_0C60, 1.0, sy_b, 1.0, scale2.as_mut_ptr() as u32);
    abi_call3!(0x801C_0540, this + DBaseActor::OFFSET_MATRIX, scale2.as_ptr() as u32, this + DBaseActor::OFFSET_MATRIX);

    // 11. Second un-lean by +(i32)(+0x48C).
    let mut lean_d = crate::platform::GuestLocal::new( (water_move.unk_48c() as i32) as i16);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, (lean_d.as_ptr() as *const i16) as u32);

    // 12. Advance the second spin angle.
    water_move.set_unk_48c(water_move.unk_48c()
            + (150.0 + water_move.unk_4a0() * (2550.0 - 150.0)),
    );

    // 13. Hand the matrix to the model holder.
    abi_call2!(0x8016_A170, this + DaWaterMove::OFFSET_UNK_3F4, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A1A0, this + DaWaterMove::OFFSET_UNK_3F4, 0);
}

/// Recomputes the two wobble offsets at `+0x498`/`+0x49C` and advances the angle.
///
/// Samples the halfword at `+0x4BA` as the angle (1/256 turn per step,
/// `0x807CE84C`), stores `2.0 * cos` at `+0x498` and `2.0 * sin` at `+0x49C`
/// (`0x807CE850`), then adds one full turn (`0x400`) to the angle.
///
/// # Original
/// - Ghidra: `FUN_80752b90` at `0x80752B90` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80752b90_FUN_80752b90.c`
///
/// # Arguments
/// * `this` - actor owning the angle and the two offsets.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x498`, `+0x49C` and the `s16` at `+0x4BA`.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - the `psq_l` with GQR3 type 5 is an unsigned-halfword sample, so the
/// dequantise is `u16 as f32`; `0x80237C40` is the cosine helper and
/// `0x80237BD0` the sine helper, as established for `kazan_rock_rebuild_model_transform_806b1970`'s siblings.
pub unsafe fn water_move_recompute_wobble(this: usize) {
    let water_move = DaWaterMove::at(this);
    let scale = platform::read_f32(crate::platform::rel(0x807C_E84C));
    let radius = platform::read_f32(crate::platform::rel(0x807C_E850));

    let angle = water_move.unk_4ba();
    let cosine = f32_of_f32(0x8023_7C40, scale * angle as f32);
    water_move.set_unk_498(radius * cosine);

    let angle = water_move.unk_4ba();
    let sine = f32_of_f32(0x8023_7BD0, scale * angle as f32);
    water_move.set_unk_49c(radius * sine);

    water_move.set_unk_4ba(angle.wrapping_add(0x400));
}

/// Steps one axis of the `+0x47C` bounce window by `1/16` of the distance to the
/// opposite edge, clamped to `0.5`.
///
/// # Original
/// - Ghidra: `FUN_80752ac0` at `0x80752AC0` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80752ac0_FUN_80752ac0.c`
///
/// # Arguments
/// * `x` - current coordinate.
/// * `this` - owner; direction byte `+0x348`, window `+0x47C`/`+0x480`/`+0x484`.
///
/// # Returns
/// The stepped coordinate, or the edge when it clamps; the edge branch also
/// flips `+0x348`.
///
/// # Side effects
/// Writes `+0x348` when the result reaches an edge.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `0x807CE844 = 0.0625`, `0x807CE848 = 0.125` and
/// `0x807CE838 = 0.5` are read from the ELF; the `fcmpo`/`cror` folds, the
/// single-precision `fadds`, the `x <= +0x484` selection and both
/// `+0x47C[u]` edge loads match the raw words. The `-0.0`-free negation is
/// guarded by `cmpli 1`, i.e. only the exact value `1` mirrors the step.
pub unsafe fn water_move_step_bounce_window(x: f32, this: usize) -> f32 {
    let actor = DActor::at(this);
    let water_move = DaWaterMove::at(this);
    let direction = actor.facing();
    let towards_end = x <= water_move.unk_484();
    let (delta, edge_index) = if towards_end {
        (x - water_move.unk_480(), 1usize)
    } else {
        (water_move.unk_47c() - x, 0usize)
    };

    let mut step = delta * platform::read_f32(crate::platform::rel(0x807C_E844))
        + platform::read_f32(crate::platform::rel(0x807C_E848));
    let ceiling = platform::read_f32(crate::platform::rel(0x807C_E838));
    if step >= ceiling {
        step = ceiling;
    }
    if direction == 1 {
        step = -step;
    }
    let moved = x + step;

    if edge_index == 0 {
        let edge = water_move.unk_47c();
        if moved < edge {
            return moved;
        }
        actor.set_facing(1);
        edge
    } else {
        let edge = crate::game::layouts::RecWaterMoveStepBounceWindowThis::at(this as usize).unk_47c(edge_index);
        if edge < moved {
            return moved;
        }
        actor.set_facing(0);
        edge
    }
}

/// Re-evaluates a `+0x4B8` bitmask from the live player actors and resets the
/// scene state when it changes.
///
/// # Original
/// - Ghidra: `FUN_807529B0` at `0x807529B0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807529b0_FUN_807529b0.c`
///
/// # Arguments
/// * `this` - manager; mask `+0x4B8`, state `+0x4A8`, query id `+0x4A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Iterates objects with `0x80162DB0`, queries `0x80056CF0` and `0x800EBAB0`,
/// calls the `+0x60` vtable slot `+0x6C` per player, and may store `3` at
/// `this + 0x4A8`.
///
/// # Safety
/// `this` must be live, the object iterator and collision query initialised,
/// and `0x8042A100` must hold the scene pointer.
///
/// # Confidence
/// medium - the iteration, state gate, query and mask table `0x807CE840` are
/// literal; the semantics of the `0x800EBAB0` result and of the vtable slot
/// are `// inferred:`.
pub unsafe fn water_move_reevaluate_player_mask(this: usize) {
    let water_move = DaWaterMove::at(this);
    let mut mask = 0u8;
    let mut node = 0usize;

    loop {
        node = abi_call2!(0x8016_2DB0, 2, node) as usize;
        if node == 0 {
            break;
        }

        let state = DActor::at(node as usize).kind();
        if (state == 1 || state == 2) && abi_call2!(0x8005_6CF0, node, 0x7E) == 0 {
            let mut position = crate::platform::GuestLocal::new( [
                DBaseActor::at(node as usize).pos().x(),
                DBaseActor::at(node as usize).pos().y(),
            ]);
            let mut result = crate::platform::GuestLocal::new( [0u32; 2]);
            let hit = abi_call5!(
                0x800E_BAB0,
                platform::read_u32(0x8042_A100),
                position.as_mut_ptr(),
                result.as_mut_ptr(),
                water_move.unk_4a4(),
                DActor::at(node as usize).layer()
            ) as u32 as i8;
            if hit != -1 {
                let source = actor_method0(node, 0x6C) as usize;
                let slot = platform::read_u8(source) as i8;
                // 0x807CE840: {1, 2, 4, 8}.
                let bit = platform::read_u8((crate::platform::rel(0x807C_E840i64) + slot as i64) as usize);
                mask |= bit;
            }
        }
    }

    if water_move.unk_4b8() != mask {
        crate::game::layouts::RecWaterMoveReevaluatePlayerMaskThis::at(this as usize).set_unk_4a8( 3);
    }
    water_move.set_unk_4b8(mask);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80753170` at `0x80753170` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80753170_FUN_80753170.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80753170` at `0x80753170` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80753170_FUN_80753170.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_80753170(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807531a0` at `0x807531A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807531a0_FUN_807531a0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807531a0` at `0x807531A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807531a0_FUN_807531a0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_807531a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
