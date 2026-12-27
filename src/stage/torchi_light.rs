//! `daTorchiLight_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorState, DBaseActor, DaTorchiLight, STorchiLightSubS};
use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Torch-light tail, chikuwa-block/rail actor and rail-placement actor
// (0x80743BA0..0x80747310, wave 48)
// ---------------------------------------------------------------------------

/// Releases the two model parts of the torch-light actor.
///
/// Calls the slot at vtable `+0x14` for the part at `+0x460` and for the part
/// at `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_80743ba0` at `0x80743BA0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743ba0_FUN_80743ba0.c`
///
/// # Arguments
/// * `actor` - the torch-light object; part objects at `+0x434` and `+0x460`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls; their exact meaning is `// inferred:` to be a part
/// detach/release because the same slots are used by the neighbouring actor
/// destructor.
///
/// # Safety
/// Both part objects must hold a live vtable.
///
/// # Confidence
/// medium - both calls and offsets are literal; the slot role is inferred.
pub unsafe fn da_torchi_light_execute_state_still(actor: usize) {
    let torchi_light = DaTorchiLight::at(actor);
    let first = torchi_light.unk_460() as usize;
    abi_call1!(STorchiLightSubS::at(first as usize).unk_14() as usize, actor + DaTorchiLight::OFFSET_UNK_460);
    let second = torchi_light.unk_434() as usize;
    abi_call1!(STorchiLightSubS::at(second as usize).unk_14() as usize, actor + DaTorchiLight::OFFSET_UNK_434);
}


/// Registers the single `daTorchiLight_c` state.
///
/// The state is `StateID_Still...`; the descriptor is `0x80831548`, the nine
/// parameter words start at `0x80810404`, and the state vtable is
/// `0x80810448`.
///
/// # Original
/// `FUN_80743CC0`, `0x80743CC0`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/80743cc0_FUN_80743cc0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one state descriptor and links its node at `0x80831538`.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - the name, descriptor, parameter block and vtable are explicit.
pub unsafe fn da_torchi_light_register_states() {
    register_state_desc(
        crate::platform::rel(0x8083_1548),
        crate::platform::rel(0x8081_0428),
        crate::platform::rel(0x8081_0448),
        crate::platform::rel(0x8081_0404),
        crate::platform::rel(0x8074_3DD0),
        crate::platform::rel(0x8083_1538),
    );
}

/// Destroys one registered `daTorchiLight_c` state object.
///
/// # Original
/// `FUN_80743DD0`, `0x80743DD0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80743dd0_FUN_80743dd0.c`.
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
pub unsafe fn da_torchi_light_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys the `daTorchiLight_c` actor and its `+0x4A8` sub-object.
///
/// The sub-object at `+0x4A8` is re-typed to vtable `0x80329958`, torn down
/// through `0x8016D4B0` and then released through `0x802D7B20`. Five owned
/// handles are closed with `-1`, the base destructor `0x800671B0` runs, and a
/// positive `free` argument releases the allocation.
///
/// # Original
/// - Ghidra: `FUN_80743bf0` at `0x80743BF0` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743bf0_FUN_80743bf0.c`
///
/// # Arguments
/// * `actor` - the actor being destroyed.
/// * `free` - free flag; only a positive value calls `0x80162920`.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Destroys the `+0x4A8` sub-object, closes the handles at `+0x3D0`, `+0x3F0`,
/// `+0x434`, `+0x460` and `+0x48C`, and calls the base destructor.
///
/// # Safety
/// `actor` must be a live actor or 0.
///
/// # Confidence
/// high - the vtable write, the five handle closes and the base call are
/// literal.
pub unsafe fn da_torchi_light_destruct(actor: usize, free: i32) -> usize {
    if actor != 0 {
        let sub_object = (actor as u32).wrapping_add(DaTorchiLight::OFFSET_UNK_4A8 as u32) as usize;
        if sub_object != 0 {
            STorchiLightSubS::at(sub_object).set_unk_0(0x8032_9958);
            abi_call1!(0x8016_D4B0, sub_object);
            // observed: the export passes a second word to `0x802D7B20`; every
            // sibling teardown in this file calls it with `delete_flag = 0`.
            abi_call2!(0x802D_7B20, sub_object, 0);
        }
        abi_call2!(
            0x8006_9060,
            actor + DaTorchiLight::OFFSET_UNK_48C,
            0xFFFF_FFFF
        );
        abi_call2!(
            0x8016_5E70,
            actor + DaTorchiLight::OFFSET_UNK_460,
            0xFFFF_FFFF
        );
        abi_call2!(
            0x8016_76A0,
            actor + DaTorchiLight::OFFSET_UNK_434,
            0xFFFF_FFFF
        );
        abi_call2!(
            0x8016_9D20,
            actor + DaTorchiLight::OFFSET_UNK_3F0,
            0xFFFF_FFFF
        );
        abi_call2!(
            0x8006_9060,
            actor + DaTorchiLight::OFFSET_UNK_3D0,
            0xFFFF_FFFF
        );
        abi_call2!(0x8006_71B0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80743ef0` at `0x80743EF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743ef0_FUN_80743ef0.c`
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
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole body;
/// the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_80743ef0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Tail-calls slot `+0x8` on the `+0x5D0` interface with `2`.
///
/// # Original
/// - Ghidra: `FUN_80743920` at `0x80743920` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743920_FUN_80743920.c`
///
/// # Arguments
/// * `this` - object with the interface at `+0x5D0`.
/// * `value` - forwarded in `r4`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Whatever slot `+0x8` does.
///
/// # Safety
/// `+0x5D0` must hold a live vtable with a valid `+0x8` slot.
///
/// # Confidence
/// high - `lwzu r12,0x5D0(r3)`, `li r5,2`, the slot load and `bctr` are
/// literal; the export's jump-table warning is the indirect tail branch.
pub unsafe fn call_member_5d0_slot_8_80743920(this: usize, value: u32) -> u32 {
    vmethod2(this + DaTorchiLight::OFFSET_UNK_5D0, 8, value, 2)
}

/// Builds the `daTorchiLight_c` centre-fire model, torch clip and pane.
///
/// # Original
/// - Ghidra: `FUN_80743790` at `0x80743790` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743790_FUN_80743790.c`
///
/// # Arguments
/// * `actor` - torch-light object; accessor `+0x3D0`, resource `+0x3EC`,
///   model `+0x3F0`, clip `+0x430`, parts `+0x434` and `+0x460`.
///   `FUN_807436c0` calls it with its own `r3` unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the five-argument accessor `0x800690C0`, loads
/// `g3d/center_fire.brres` with the `center_fire` model, binds the model at
/// priority `0x32C`, looks up two `obj_torch` panes (`0x8023A270` for the part
/// at `+0x434`, `0x8023A190` for `+0x460`), installs both adapters, applies the
/// `0x807CE2F0 = 0.0` time, dispatches model virtual slot `+0x18` with the
/// `+0x460` part, and closes the accessor with `0x800690E0`.
///
/// # Safety
/// `actor` must be live and the NW4R archive/resource system initialised.
///
/// # Confidence
/// high - same call shape as the translated `g3d/shinkai_light.brres` loader
/// [`light_water_load_torch_model`] (accessor/`0x80169D90`/`0x80167420`/`0x80167800`/
/// `0x80165C30`/`0x80165FD0`/slot `+0x18`); both pane names and the BRRES path
/// were read from the REL at `0x808102DC`/`0x808102F4`/`0x80810300`, and
/// `0x807CE2F0` reads as `0.0`.
pub unsafe fn torchi_light_build_model(actor: usize) {
    let torchi_light = DaTorchiLight::at(actor);
    // unknown: 0x800690C0 opens the actor's resource accessor; 0x80377C48 is
    // the main.dol arena handle and 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        actor + DaTorchiLight::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_02F4u32), // "center_fire"
        crate::platform::rel(0x8081_02DCu32), // "g3d/center_fire.brres"
    );
    torchi_light.set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaTorchiLight::OFFSET_UNK_3EC, crate::platform::rel(0x8081_02F4u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaTorchiLight::OFFSET_UNK_3F0,
        model_binding.as_mut_ptr() as u32,
        actor + DaTorchiLight::OFFSET_UNK_3D0,
        0x32C,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + DaTorchiLight::OFFSET_UNK_3F0);

    // observed: 0x8023A270 looks up the effect pane by name.
    let clip = abi_call2!(0x8023_A270, actor + DaTorchiLight::OFFSET_UNK_3EC, crate::platform::rel(0x8081_0300u32));
    torchi_light.set_unk_430(clip);
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + DaTorchiLight::OFFSET_UNK_434,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + DaTorchiLight::OFFSET_UNK_3D0,
        0,
        1,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [torchi_light.unk_430()]);
    abi_call5!(
        0x8016_7800,
        actor + DaTorchiLight::OFFSET_UNK_434,
        actor + DaTorchiLight::OFFSET_UNK_3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0,
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_E2F0)),
        (actor + DaTorchiLight::OFFSET_UNK_3F0) as u32,
        (actor + DaTorchiLight::OFFSET_UNK_434) as u32,
    );

    // unknown: 0x8023A190 looks up a clip for the second `obj_torch` pane.
    let torch = abi_call2!(0x8023_A190, actor + DaTorchiLight::OFFSET_UNK_3EC, crate::platform::rel(0x8081_0300u32));
    let mut torch_model = crate::platform::GuestLocal::new( [model]);
    let mut torch_value = crate::platform::GuestLocal::new( [torch]);
    abi_call6!(
        0x8016_5C30,
        actor + DaTorchiLight::OFFSET_UNK_460,
        torch_model.as_mut_ptr() as u32,
        torch_value.as_mut_ptr() as u32,
        actor + DaTorchiLight::OFFSET_UNK_3D0,
        0,
        1,
    );
    let mut torch_slot = crate::platform::GuestLocal::new( [torch]);
    abi_call5!(
        0x8016_5FD0,
        actor + DaTorchiLight::OFFSET_UNK_460,
        actor + DaTorchiLight::OFFSET_UNK_3F0,
        torch_slot.as_mut_ptr() as u32,
        0,
        0,
    );
    vmethod1(actor + DaTorchiLight::OFFSET_UNK_3F0, 0x18, (actor + DaTorchiLight::OFFSET_UNK_460) as u32);
    abi_call1!(0x8006_90E0, actor + DaTorchiLight::OFFSET_UNK_3D0);
}

/// Rebuilds the model transform at `+0x3F0` from the position at `+0xAC`.
///
/// Copies the three floats at `+0xAC..+0xB4` into a stack vector, lets
/// `0x80064AF0` adjust it (second argument `0`, flag `1`), builds a 3x4
/// transform from it with `0x801C0BD0`, and installs that transform through
/// `0x8016A170`; the parent transform at `+0xDC` and draw mode `0` follow.
///
/// # Original
/// - Ghidra: `FUN_80743af0` at `0x80743AF0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743af0_FUN_80743af0.c`
///
/// # Arguments
/// * `this` - live actor; the model holder at `+0x3F0` must be initialised.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the stack transform, the model holder at `+0x3F0` and its parent
/// link, and the draw-mode word.
///
/// # Safety
/// `this` must point to a live actor of this class.
///
/// # Confidence
/// high - the copy, the three install calls and every displacement are literal;
/// the `0x80064AF0` argument pair (`0`, `1`) is copied from the instruction
/// stream, and its meaning is the same unknown vector-adjust helper used by
/// `kazan_rock_rebuild_model_transform_806b1970`.
pub unsafe fn torchi_light_rebuild_model_transform(this: usize) {
    let base_actor = DBaseActor::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);

    // unknown: 0x80064AF0 adjusts the vector in place; here the second
    // argument (rotation source in kazan_rock_rebuild_model_transform_806b1970) is the null pointer.
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        0u32,
        1u32
    );

    // observed: 0x801C0BD0 builds a 48-byte 3x4 transform at its pointer from
    // the three float arguments (see set_big_shell_part_transform_80650d40 for the same prototype).
    let mut matrix = crate::platform::GuestLocal::new( [0.0f32; 12]);
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        matrix.as_mut_ptr() as u32,
    );

    // unknown: 0x8016A170 copies the transform into the model holder,
    // 0x8016A150 installs the parent transform and 0x8016A1A0 sets draw mode 0.
    abi_call2!(0x8016_A170, this + DaTorchiLight::OFFSET_UNK_3F0, matrix.as_ptr() as u32);
    abi_call2!(0x8016_A150, this + DaTorchiLight::OFFSET_UNK_3F0, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + DaTorchiLight::OFFSET_UNK_3F0, 0u32);
}

/// Finishes the `daTorchiLight_c` constructor and starts its clip.
///
/// # Original
/// - Ghidra: `FUN_807436c0` at `0x807436C0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807436c0_FUN_807436c0.c`
///
/// # Arguments
/// * `this` - torch-light actor; accessor `+0x3D0`, model `+0x394`, scale
///   blocks `+0x318`, `+0x338`, `+0x340`, extent `+0xB4`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs [`torchi_light_build_model`] and [`call_member_5d0_slot_8_80743920`], writes nine float fields and plays
/// the clip `0x80831548` through model slot `+0x18`.
///
/// # Safety
/// `this` and its `+0x394` model must be live.
///
/// # Confidence
/// medium - every store and the clip name are literal (`0x807CE2F8 = 500.0`,
/// `0x807CE304 = 128.0`, `0x807CE2F0 = 0.0`, `0x807CE308 = 2.0`,
/// `0x807CE2FC = 96.0`), but the two biases at `0x8043BB08`/`0x8043BB0C` live
/// in the main executable, so they stay runtime reads. Ghidra's
/// `_DAT_8042bb0c`/`_DAT_8042bb08` disagree with the raw `lis r3,0x8043` and
/// are corrected here. The four `stfs` into the parameter-save area are never
/// reloaded and are dead scratch.
pub unsafe fn da_torchi_light_construct_finish(this: usize) -> u32 {
    let actor = DActor::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8074_3790u32), || torchi_light_build_model(this));
    call_member_5d0_slot_8_80743920(this, (this + DaTorchiLight::OFFSET_UNK_48C) as u32);

    // observed 0x80743700..0x80743720: `[r31+0xC]` = 0x807CE2FC = 96.0 is added
    // to 0x8042BB0C for +0x338/+0x33C; +0x318/+0x31C get 0x807CE304 (128.0) and
    // +0x340 gets 0x807CE300 (160.0) + 0x8042BB08 (80.0).
    let extent_a = 96.0f32 + platform::read_f32(0x8042_BB0C);
    let extent_b = 160.0f32 + platform::read_f32(0x8042_BB08);

    DBaseActor::at(this).pos().set_z(500.0); // 0x807CE2F8
    actor.visible_size().set_x(128.0); // 0x807CE304
    actor.visible_size().set_y(128.0);
    actor.set_unk_338(extent_a);
    actor.set_unk_33c(extent_a);
    actor.set_unk_340(extent_b);
    actor.set_unk_344(extent_b);
    actor.visible_offset().set_x(0.0); // 0x807CE2F0
    actor.visible_offset().set_y(2.0); // 0x807CE308

    vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_1548));
    1
}

/// Steps the torch flame: advances the counter and repositions the `+0x5D0`
/// pane on a `900`-step circle.
///
/// `+0x5EC` is incremented, the low sixteen bits of `counter * 900` are read
/// back as an unsigned sample (`psq_l` with GQR3), scaled by `1/256` and fed to
/// `0x80237BD0`. The result drives a `130.0` radius with a `0.04` bias, while
/// the pane copy takes the actor position with `y += 4.0`.
///
/// # Original
/// - Ghidra: `FUN_80743a20` at `0x80743A20` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743a20_FUN_80743a20.c`
///
/// # Arguments
/// * `this` - torch-light actor; counter `+0x5EC`, pane `+0x5D0`, position
///   `+0x5D4..+0x5E0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x5EC`, writes the four pane words, and calls the `+0x5D0`
/// virtual slot `+0xC`.
///
/// # Safety
/// `this` and its `+0x5D0` vtable must be live.
///
/// # Confidence
/// medium - the GQR3 `psq_l` is the unsigned-16-bit dequantise described in the
/// brief (the `ldexpf`/`CONCAT22` in the export is compiler noise), so the
/// sample is `(counter*900) as u16 as f32`; the constants `0x807CE30C = 4.0`,
/// `0x807CE310 = 0.00390625`, `0x807CE2F4 = 130.0` and `0x807CE314 = 0.04` are
/// literal, and `0x80064AF0`'s GQR3 is not involved here.
pub unsafe fn torchi_light_step_flame_circle(this: usize) {
    let torchi_light = DaTorchiLight::at(this);
    let base_actor = DBaseActor::at(this);
    let counter = torchi_light.unk_5ec().wrapping_add(1);
    torchi_light.set_unk_5ec(counter);

    let sample = (counter.wrapping_mul(900) & 0xFFFF) as u16 as f32;
    let phase = call_f32_f32(
        0x8023_7BD0,
        0.00390625f32 * sample, // 0x807CE310
    );
    let radius = 130.0f32; // 0x807CE2F4
    let offset = 0.04f32 * (phase * radius); // 0x807CE314

    torchi_light.set_unk_5d8(base_actor.pos().y() + 4.0); // 0x807CE30C
    torchi_light.set_unk_5d4(base_actor.pos().x());
    torchi_light.set_unk_5dc(base_actor.pos().z());
    torchi_light.set_unk_5e0(offset + radius);
    vmethod0(this + DaTorchiLight::OFFSET_UNK_5D0, 0xC);
}

/// Allocates and constructs the `0x5F8`-byte actor with vtable `0x80810310`.
///
/// # Original
/// - Ghidra: `FUN_807435A0` at `0x807435A0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807435a0_FUN_807435a0.c`
///
/// # Arguments
/// None. The allocator and constructors are called by absolute address.
///
/// # Returns
/// The constructed object pointer, or `0` when allocation failed.
///
/// # Side effects
/// Allocates `0x5F8` bytes, runs `0x80066FC0`, installs `0x80810310` at
/// `+0x60`, builds the `+0x3D0`/`+0x3F0`/`+0x440`/`+0x46C`/`+0x48C` accessors
/// and the `+0x4A8` transform block, and clears the state words through
/// `+0x5E8`.
///
/// # Safety
/// Requires the main.dol allocator, base constructor and subobject
/// constructors to be available.
///
/// # Confidence
/// high - every constructor call, vtable and store offset is explicit.
pub unsafe fn da_torchi_light_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5F8) as usize;
    if actor != 0 {
        // observed: Ghidra lost the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8081_0310));
        abi_call1!(0x8006_9020, actor + DaTorchiLight::OFFSET_UNK_3D0);
        DaTorchiLight::at(actor as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, actor + DaTorchiLight::OFFSET_UNK_3F0);
        DaTorchiLight::at(actor as usize).set_unk_430(0);
        DaTorchiLight::at(actor as usize).set_unk_434(0x8032_95D8);
        DaTorchiLight::at(actor as usize).set_unk_438(0);
        DaTorchiLight::at(actor as usize).set_unk_43c(0);
        abi_call1!(0x8016_A5E0, actor + DaTorchiLight::OFFSET_UNK_440);
        DaTorchiLight::at(actor as usize).set_unk_434(0x8032_9578);
        DaTorchiLight::at(actor as usize).set_unk_45c(0);
        DaTorchiLight::at(actor as usize).set_unk_460(0x8032_95D8);
        DaTorchiLight::at(actor as usize).set_unk_464(0);
        DaTorchiLight::at(actor as usize).set_unk_468(0);
        abi_call1!(0x8016_A5E0, actor + DaTorchiLight::OFFSET_UNK_46C);
        DaTorchiLight::at(actor as usize).set_unk_460(0x8032_9518);
        DaTorchiLight::at(actor as usize).set_unk_488(0);
        abi_call1!(0x8006_9020, actor + DaTorchiLight::OFFSET_UNK_48C);
        abi_call1!(0x802D_7AA0, actor + DaTorchiLight::OFFSET_UNK_4A8);
        DaTorchiLight::at(actor as usize).set_unk_4a8(0x8032_9958);
        DaTorchiLight::at(actor as usize).set_unk_5bc(0);
        // 0x807CE2F0 holds 0.0.
        let zero = platform::read_f32(crate::platform::rel(0x807C_E2F0));
        DaTorchiLight::at(actor as usize).set_unk_5c0(0);
        DaTorchiLight::at(actor as usize).set_unk_5c4(0);
        DaTorchiLight::at(actor as usize).set_unk_5c5(0);
        DaTorchiLight::at(actor as usize).set_unk_5c8(0);
        DaTorchiLight::at(actor as usize).set_unk_5cc(0);
        DaTorchiLight::at(actor as usize).set_unk_5d0(0x8031_7860);
        DaTorchiLight::at(actor as usize).set_unk_5e0(zero);
        DaTorchiLight::at(actor as usize).set_unk_5e4(0);
        DaTorchiLight::at(actor as usize).set_unk_5e8(0);
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80743f20` at `0x80743F20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743f20_FUN_80743f20.c`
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
/// - Ghidra: `FUN_80743f20` at `0x80743F20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743f20_FUN_80743f20.c`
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
pub unsafe fn call_interface_slot_24_80743f20(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
