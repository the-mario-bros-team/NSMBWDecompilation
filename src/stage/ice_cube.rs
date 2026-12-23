//! `daIceCube_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DBaseActor, DaIceCube};
use crate::game::bases::*;


/// Re-binds the model to the animation block at `+0x434` with unit scale.
///
/// # Original
/// - Ghidra: `FUN_80693080` at `0x80693080` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693080_FUN_80693080.c`
///
/// # Arguments
/// - `actor`: actor with model `+0x3F0` and animation block `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the animation block to frame `0` and binds it with scale `1.0`.
///
/// # Safety
/// `actor` must be live and both sub-objects constructed.
///
/// # Confidence
/// high - the two calls and the `1.0f` argument (`0x807C9E10`) are literal.
pub unsafe fn da_ice_cube_initialize_state_wait(actor: usize) {
    abi_call3!(0x8016_7B60, actor + DaIceCube::OFFSET_UNK_434, 0, 0);
    call_f32_u32x2(
        0x8016_9F80,
        1.0,
        (actor + DaIceCube::OFFSET_UNK_3F0) as u32,
        (actor + DaIceCube::OFFSET_UNK_434) as u32,
    );
}

/// Arms the actor's 60-frame timer and derives its per-frame velocities.
///
/// # Original
/// - Ghidra: `FUN_806930F0` at `0x806930F0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806930f0_FUN_806930f0.c`
///
/// # Arguments
/// - `actor`: actor with travel `+0xDC..+0xE4`, velocities `+0x544..+0x54C`
///   and timer `+0x550`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes timer `60`, three velocities and then clears the flag bit `0x2` of
/// `+0x554` through `0x80693060`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the decompiler renders the divisor as a `2^52` double subtraction;
/// re-reading the pool shows the constant is `60.0`, so the factor is `1/60`,
/// but that reconstruction is an interpretation of the magic sequence.
pub unsafe fn da_ice_cube_initialize_state_melt(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let ice_cube = DaIceCube::at(actor);
    // observed: `1.0 / (float)(4503601774854204.0 - DAT_807c9e38)`; the pool
    // word is the high half of the `2^52 + 2^31` conversion double, so the
    // difference is `60.0` and the factor is one frame at 60 Hz.
    let step = 1.0 / 60.0;
    ice_cube.set_unk_550(0x3C);
    ice_cube.set_unk_544(base_actor.scale().x() * step);
    ice_cube.set_unk_548(base_actor.scale().y() * step);
    ice_cube.set_unk_54c(base_actor.scale().z() * step);

    // unknown: `0x80693060` only shows `+0x554 &= ~2` before Ghidra halts on
    // bad instruction data; it is called by address.
    abi_call1!(crate::platform::rel(0x8069_3060), actor);
}


/// Loads the `lift_icebox` model and its clip.
///
/// # Original
/// `FUN_80692C90`, `0x80692c90`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/80692c90_FUN_80692c90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_lift_icebox_807f01cc` from `s_g3d_lift_icebox_brres_807f01b4`,
/// stores the container at `+0x3EC`, binds the model at `+0x3F0` with priority
/// `0x224`, creates the clip at `+0x430`, and binds it at `+0x434`.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - both strings, the priority and all bindings are explicit.
pub unsafe fn ice_cube_load_lift_icebox_model(actor: usize) {
    let ice_cube = DaIceCube::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaIceCube::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_01CCu32),
        crate::platform::rel(0x807F_01B4u32)
    );
    ice_cube.set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaIceCube::OFFSET_UNK_3EC, crate::platform::rel(0x807F_01CCu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaIceCube::OFFSET_UNK_3F0,
        model_binding.as_mut_ptr() as u32,
        actor + DaIceCube::OFFSET_UNK_3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaIceCube::OFFSET_UNK_3F0);

    let clip = abi_call2!(0x8023_A270, actor + DaIceCube::OFFSET_UNK_3EC, crate::platform::rel(0x807F_01CCu32));
    ice_cube.set_unk_430(clip);
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + DaIceCube::OFFSET_UNK_434,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + DaIceCube::OFFSET_UNK_3D0,
        0,
        1
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [ice_cube.unk_430()]);
    abi_call5!(
        0x8016_7800,
        actor + DaIceCube::OFFSET_UNK_434,
        actor + DaIceCube::OFFSET_UNK_3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    abi_call1!(0x8006_90E0, actor + DaIceCube::OFFSET_UNK_3D0);
}

/// Allocates `0xDA0` bytes and constructs an unnamed actor with eight
/// clip/transform helper blocks.
///
/// # Original
/// `FUN_80692920`, `0x80692920`, 628 bytes,
/// `work/ghidra/rel-d_basesNP/export/80692920_FUN_80692920.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807F01D8` at `+0x60`, builds the two helper blocks at
/// `+0x434` and `+0x460`, creates eight helper blocks from `+0x55C` to
/// `+0xD6C`, and fills the pointer/index table at `+0xD7C`.
///
/// # Safety
/// The allocator, base constructor, `0x802D7AA0` helper and the main.dol
/// constant `DAT_807c9e10` must be available.
///
/// # Confidence
/// high - every offset, sub-vtable and table pointer is explicit; the class
/// name is `// unknown:`.
pub unsafe fn da_ice_cube_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0xDA0) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DActorState::OFFSET_VPTR, crate::platform::rel(0x807F_01D8));
        abi_call1!(0x8006_9020, object + DaIceCube::OFFSET_UNK_3D0);
        DaIceCube::at(object as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, object + DaIceCube::OFFSET_UNK_3F0);
        DaIceCube::at(object as usize).set_unk_430(0);
        DaIceCube::at(object as usize).set_unk_434(0x8032_95D8);
        DaIceCube::at(object as usize).set_unk_438(0);
        DaIceCube::at(object as usize).set_unk_43c(0);
        abi_call1!(0x8016_A5E0, object + DaIceCube::OFFSET_UNK_440);
        DaIceCube::at(object as usize).set_unk_434(0x8032_9578);
        DaIceCube::at(object as usize).set_unk_45c(0);
        abi_call1!(0x8007_F7A0, object + DaIceCube::OFFSET_UNK_460);

        DaIceCube::at(object as usize).set_unk_554(0);
        DaIceCube::at(object as usize).set_unk_55c(crate::platform::rel(0x807E_EDD8));
        DaIceCube::at(object as usize).set_unk_560(platform::read_u32(crate::platform::rel(0x807C_9E10)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9E10));
        DaIceCube::at(object as usize).set_unk_564(fill);
        DaIceCube::at(object as usize).set_unk_568(fill);
        DaIceCube::at(object as usize).set_unk_55c(crate::platform::rel(0x807E_EDC8));
        abi_call1!(0x802D_7AA0, object + DaIceCube::OFFSET_UNK_56C);
        DaIceCube::at(object as usize).set_unk_56c(crate::platform::rel(0x807E_2740));
        DaIceCube::at(object as usize).set_unk_684(platform::read_u32(crate::platform::rel(0x807C_9E10)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9E10));
        DaIceCube::at(object as usize).set_unk_688(fill);
        DaIceCube::at(object as usize).set_unk_68c(fill);
        DaIceCube::at(object as usize).set_unk_680(crate::platform::rel(0x807E_EDB8));
        abi_call1!(0x802D_7AA0, object + DaIceCube::OFFSET_UNK_690);
        DaIceCube::at(object as usize).set_unk_690(0x8032_9958);

        let fill = platform::read_u32(crate::platform::rel(0x807C_9E10));
        DaIceCube::at(object as usize).set_unk_7a4(0);
        DaIceCube::at(object as usize).set_unk_7a8(0);
        DaIceCube::at(object as usize).set_unk_7ac(0);
        DaIceCube::at(object as usize).set_unk_7ad(0);
        DaIceCube::at(object as usize).set_unk_7b0(0);
        DaIceCube::at(object as usize).set_unk_7b4(0);
        DaIceCube::at(object as usize).set_unk_7bc(fill);
        DaIceCube::at(object as usize).set_unk_7c0(fill);
        DaIceCube::at(object as usize).set_unk_7c4(fill);
        DaIceCube::at(object as usize).set_unk_7b8(crate::platform::rel(0x807E_EDA8));
        abi_call1!(0x802D_7AA0, object + DaIceCube::OFFSET_UNK_7C8);
        DaIceCube::at(object as usize).set_unk_7c8(crate::platform::rel(0x807E_2740));

        DaIceCube::at(object as usize).set_unk_8e0(platform::read_u32(crate::platform::rel(0x807C_9E10)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9E10));
        DaIceCube::at(object as usize).set_unk_8e4(fill);
        DaIceCube::at(object as usize).set_unk_8e8(fill);
        DaIceCube::at(object as usize).set_unk_8dc(crate::platform::rel(0x807E_ED98));
        abi_call1!(0x802D_7AA0, object + DaIceCube::OFFSET_UNK_8EC);
        DaIceCube::at(object as usize).set_unk_8ec(crate::platform::rel(0x807E_2740));
        DaIceCube::at(object as usize).set_unk_a04(platform::read_u32(crate::platform::rel(0x807C_9E10)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9E10));
        DaIceCube::at(object as usize).set_unk_a08(fill);
        DaIceCube::at(object as usize).set_unk_a0c(fill);
        DaIceCube::at(object as usize).set_unk_a00(crate::platform::rel(0x807E_ED88));
        abi_call1!(0x802D_7AA0, object + DaIceCube::OFFSET_UNK_A10);
        DaIceCube::at(object as usize).set_unk_a10(crate::platform::rel(0x807E_2740));
        DaIceCube::at(object as usize).set_unk_b28(platform::read_u32(crate::platform::rel(0x807C_9E10)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9E10));
        DaIceCube::at(object as usize).set_unk_b2c(fill);
        DaIceCube::at(object as usize).set_unk_b30(fill);
        DaIceCube::at(object as usize).set_unk_b24(crate::platform::rel(0x807E_ED78));
        abi_call1!(0x802D_7AA0, object + DaIceCube::OFFSET_UNK_B34);
        DaIceCube::at(object as usize).set_unk_b34(crate::platform::rel(0x807E_2740));

        DaIceCube::at(object as usize).set_unk_c4c(platform::read_u32(crate::platform::rel(0x807C_9E10)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9E10));
        DaIceCube::at(object as usize).set_unk_c50(fill);
        DaIceCube::at(object as usize).set_unk_c54(fill);
        DaIceCube::at(object as usize).set_unk_c48(crate::platform::rel(0x807E_ED68));
        abi_call1!(0x802D_7AA0, object + DaIceCube::OFFSET_UNK_C58);
        DaIceCube::at(object as usize).set_unk_c58(crate::platform::rel(0x807E_2740));

        DaIceCube::at(object as usize).set_unk_d70(platform::read_u32(crate::platform::rel(0x807C_9E10)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9E10));
        DaIceCube::at(object as usize).set_unk_d74(fill);
        DaIceCube::at(object as usize).set_unk_d78(fill);
        DaIceCube::at(object as usize).set_unk_d6c(crate::platform::rel(0x807E_ED58));

        DaIceCube::at(object as usize).set_unk_d9c(object as u32);
        DaIceCube::at(object as usize).set_unk_d7c((object + DaIceCube::OFFSET_UNK_55C) as u32);
        DaIceCube::at(object as usize).set_unk_d80((object + DaIceCube::OFFSET_UNK_680) as u32);
        DaIceCube::at(object as usize).set_unk_d84((object + DaIceCube::OFFSET_UNK_7B8) as u32);
        DaIceCube::at(object as usize).set_unk_d88((object + DaIceCube::OFFSET_UNK_8DC) as u32);
        DaIceCube::at(object as usize).set_unk_d8c((object + DaIceCube::OFFSET_UNK_A00) as u32);
        DaIceCube::at(object as usize).set_unk_d90((object + DaIceCube::OFFSET_UNK_B24) as u32);
        DaIceCube::at(object as usize).set_unk_d94((object + DaIceCube::OFFSET_UNK_C48) as u32);
        DaIceCube::at(object as usize).set_unk_d98((object + DaIceCube::OFFSET_UNK_D6C) as u32);
    }
    object
}

/// Writes the actor's rotation-adjusted transform into the `+0x3F0` model.
///
/// # Original
/// - Ghidra: `FUN_80692E80` at `0x80692E80` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80692e80_FUN_80692e80.c`
///
/// # Arguments
/// - `actor`: actor with position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, scale `+0xDC`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `0x80064AF0` to the position/angle pair, builds the matrix, applies
/// Y, X then Z rotation, and pushes matrix, scale and `0` into the model.
///
/// # Safety
/// `actor` must be live and its model constructed.
///
/// # Confidence
/// high - identical call order to the `kazan_rock` transform
/// [`rebuild_actor_matrix_806b92c0`], with all three angle halfwords explicit.
pub unsafe fn ice_cube_write_model_transform(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: each setter receives a pointer to one halfword copy; the
    // order is Y (`+0x102`), X (`+0x100`) and Z (`+0x104`).
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaIceCube::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaIceCube::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DaIceCube::OFFSET_UNK_3F0, 0);
}

/// Releases a destroyed stage object.
///
/// Byte-identical to [`sand_pillar_release_object`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_80693530` at `0x80693530` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693530_FUN_80693530.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and optionally `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`sand_pillar_release_object`].
pub unsafe fn ice_cube_release_stage_object(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Clears bit `0x2` at `+0x554` and refreshes the field.
///
/// # Original
/// - Ghidra: `FUN_80693060` at `0x80693060` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693060_FUN_80693060.c`
///
/// # Arguments
/// * `this` - object with the flag word at `+0x554`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Clears bit `0x2` and tail-calls `0x800B8250(this + 0x554, 4)`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the exact sibling of `0x8068AB10` with the `+0x554` field.
pub unsafe fn ice_cube_clear_flag_bit2(this: usize) -> u32 {
    let ice_cube = DaIceCube::at(this);
    ice_cube.set_unk_554(ice_cube.unk_554() & 0xFFFF_FFFD);
    abi_call2!(0x800B_8250, this + DaIceCube::OFFSET_UNK_554, 4)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80693650` at `0x80693650` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693650_FUN_80693650.c`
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
/// - Ghidra: `FUN_80693650` at `0x80693650` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693650_FUN_80693650.c`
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
pub unsafe fn call_interface_slot_18_80693650(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80693680` at `0x80693680` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693680_FUN_80693680.c`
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
/// - Ghidra: `FUN_80693680` at `0x80693680` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693680_FUN_80693680.c`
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
pub unsafe fn call_interface_slot_24_80693680(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
