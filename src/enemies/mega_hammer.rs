//! `daMegaHammer_c`: the mega hammer enemy, 8 functions.
//!
//! Derived from `dEn_c` (constructor 0x80094E80, called from the class constructor at 0x806F52B0).
//! Every offset the eight functions touch is below 0x524, so no own fields are named here;
//! the base fields (matrix 0x7C, position 0xAC, angle 0x100, collision 0x148, facing 0x348) carry the state.
//! States: the wait state (`da_mega_hammer_execute_state_wait`) and the move state (`da_mega_hammer_execute_state_move`),
//! entered through `da_mega_hammer_initialize_state_move`. Start there.
//! `s_f_state_virtual_id_da_mega_hammer_destruct`, `s_f_state_id_da_mega_hammer_execute_state` and `s_f_state_id_da_mega_hammer_finalize_state` belong to the state object, not the actor.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl807CC1A0, Tbl807CC1B4};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DActorMultiState};
use crate::game::layouts::{DBaseActor, DEn};
use crate::platform::GuestLocal;
use crate::game::bases::*;
use crate::platform::rel;


/// Each frame, when the actor has a watched target that is still in the expected state, it does
/// nothing. If the target is gone or has changed, the actor is retired. When the expected binding
/// is found and a follow-up word is set, it fires the event and the follow-up transition.
///
/// # Original
/// - Ghidra: `FUN_806F4B10` at `0x806F4B10` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f4b10_FUN_806f4b10.c`
///
/// # Arguments
/// * `actor` - owning actor; handle `+0x410`, idle word `+0x414`, interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May dispatch two interface transitions and calls `0x80162510(actor)`.
///
/// # Safety
/// `actor` must be live and `+0x410` must be `0` or a valid actor handle.
///
/// # Confidence
/// medium - the null/state guards and the virtual chain are literal; the roles
/// of `0x80162D00` (handle resolve) and `0x80162510` (retire) are `// inferred:`
/// from the rest of this file, and the C's `-1 < (int)(-u | u)` test is written
/// as `value == 0`.
pub unsafe fn da_mega_hammer_execute_state_wait(actor: usize) {
    let handle = platform::read_u32(actor + 0x410);
    if handle != 0 {
        let target = abi_call1!(0x8016_2D00, handle) as usize;
        if target != 0 && !DActor::at(target).unk_390() {
            let view = vmethod0(DActorMultiState::at(target).state_mgr_addr() as usize, 0x28) as usize;
            // observed: `-1 < (int)(-uVar3 | uVar3)` is the compiler's zero test.
            let bound = vmethod1(view, 0x14, 0x8035_8004);
            if bound == 0 {
                if platform::read_u32(actor + 0x414) == 0 {
                    return;
                }
                vmethod1(actor + 0x394, 0x18, rel(0x8082_EA70));
                vmethod0(actor + 0x394, 0x1C);
                return;
            }
        }
        abi_call1!(0x8016_2510, actor);
    }
}

/// Sets the actor's starting speeds, gravity and speed target from its facing, and rebuilds its
/// transform from its position and angles. It also arms the countdown to 4 and resets the collision
/// block.
///
/// # Original
/// - Ghidra: `FUN_806f4be0` at `0x806F4BE0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f4be0_FUN_806f4be0.c`
///
/// # Arguments
/// * `this` - actor: variant byte `+0x348`, speeds `+0xE8..+0xF8`, matrix
///   `+0x7C`, position `+0xAC`, angles `+0x100`, collision `+0x148`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five float stores, the `4` countdown, `0x8016F130`, `0x8016F050` and the
/// collision reset `0x8008C330`.
///
/// # Safety
/// `this` must be live and the `+0x7C`/`+0x148` blocks initialised.
///
/// # Confidence
/// high - the `lbz`/`rlwinm` table index, the `lfsx` load from `0x807CC1A0` and
/// the four `lfs` constants (`0.0` at `0x807CC160`, `3.5`, `-6.0`, `-0.125`)
/// are all read from the raw words.
pub unsafe fn da_mega_hammer_initialize_state_move(this: usize) {
    let speed = DBaseActor::at(this).speed();
    let en = DEn::at(this);
    let variant = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    speed.set_x(Tbl807CC1A0::at(rel(0x807C_C1A0)).arr_0(variant));
    speed.set_y(platform::read_f32(rel(0x807C_C1A8)));
    speed.set_z(platform::read_f32(rel(0x807C_C160)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(platform::read_f32(rel(0x807C_C1AC)));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(platform::read_f32(rel(0x807C_C1B0)));

    // observed: `0x8016F130` applies the `+0xAC` translation to the `+0x7C`
    // matrix, `0x8016F050` rebuilds it from the `+0x100` source angles.
    abi_call2!(0x8016_F130, this + 0x7C, this + 0xAC);
    abi_call2!(0x8016_F050, this + 0x7C, this + 0x100);
    en.set_death_fall_limit(f32::from_bits(4));
    abi_call1!(0x8008_C330, this + 0x148);
}

/// Turns the actor by a facing-dependent angle step each frame, runs its two per-frame physics
/// helpers, and counts down the hit timer. When the timer reaches zero it sets the collision flag
/// bit 0x200, then plays sound 0x1ED at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_806f4c80` at `0x806F4C80` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806f4c80_FUN_806f4c80.c`
///
/// # Arguments
/// * `this` - actor: variant byte `+0x348`, angle `+0x100`, flags `+0x17C`,
///   countdown `+0x41C`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle and possibly the `0x200` flag bit; posts cue `0x1ED`.
///
/// # Safety
/// `this` must be live and `[0x80429D5C]` must be an initialised sound object.
///
/// # Confidence
/// high - the `lhax`/`add`/`sth` angle update, the `addic.` countdown, the
/// `0x200` mask, the `493` cue and the five call arguments are literal.
pub unsafe fn da_mega_hammer_execute_state_move(this: usize) {
    let step = Tbl807CC1B4::at(rel(0x807C_C1B4)).arr_0(crate::game::layouts::DActor::at(this as usize).facing() as usize)
        as i16;
    let angle = ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16).wrapping_add(step);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle as u16) as i16);

    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);

    if platform::read_i32(this + 0x41C) > 0 {
        let remaining = platform::read_i32(this + 0x41C) - 1;
        platform::write_i32(this + 0x41C, remaining);
        if remaining == 0 {
            crate::game::layouts::DActor::at(this as usize).cc().set_unk_34(crate::game::layouts::DActor::at(this as usize).cc().unk_34() | 0x200);
        }
    }

    let mut position = GuestLocal::new([0u32; 3]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1ED,
        platform::read_u32(this),
        position.as_mut_ptr() as u32,
        0
    );
}


/// Destroys the state object and frees its storage when the caller asks for that.
///
/// # Original
/// - Ghidra: `FUN_806F50A0` at `0x806F50A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f50a0_FUN_806f50a0.c`
///
/// # Arguments
/// * `this` - state object, or `0`.
/// * `free` - when positive, the storage is released as well.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object of the owning class.
///
/// # Confidence
/// high - the guards and both callees are literal.
pub unsafe fn s_f_state_virtual_id_da_mega_hammer_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards the draw call to the state interface's slot at +0x18 with the object as receiver.
///
/// # Original
/// - Ghidra: `FUN_806F51C0` at `0x806F51C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f51c0_FUN_806f51c0.c`
///
/// # Arguments
/// * `interface` - object carrying the `{self_adjust, index, table}` descriptor
///   at `+0x18`.
/// * `object` - receiver forwarded to the dispatched method in `r3`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a live descriptor and the receiver's vtable
/// chain must be valid.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802DCBFC` is the
/// whole body.
pub unsafe fn s_f_state_id_da_mega_hammer_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Second copy of the `+0x24` interface forwarder.
///
/// # Original
/// - Ghidra: `FUN_806F51F0` at `0x806F51F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f51f0_FUN_806f51f0.c`
///
/// # Arguments
/// * `interface` - object carrying the `{self_adjust, index, table}` descriptor
///   at `+0x24`.
/// * `object` - receiver forwarded to the dispatched method in `r3`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a live descriptor and the receiver's vtable
/// chain must be valid.
///
/// # Confidence
/// high - `addi r12,r5,0x24` is the only difference from [`s_f_state_id_da_mega_hammer_execute_state`], whose
/// `+0x18` setup is likewise literal; both bodies end in `bl 0x802DCBFC`.

/// Forwards the pre-draw call to the state interface's slot at +0x24 with the object as receiver.
///
/// # Original
/// - Ghidra: `FUN_806F51F0` at `0x806F51F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f51f0_FUN_806f51f0.c`
///
/// # Arguments
/// * `interface` - object carrying the `{self_adjust, index, table}` descriptor
///   at `+0x24`.
/// * `object` - receiver forwarded to the dispatched method in `r3`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a live descriptor and the receiver's vtable
/// chain must be valid.
///
/// # Confidence
/// high - `addi r12,r5,0x24` is the only difference from [`s_f_state_id_da_mega_hammer_execute_state`], whose
/// `+0x18` setup is likewise literal; both bodies end in `bl 0x802DCBFC`.
pub unsafe fn s_f_state_id_da_mega_hammer_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads the mega hammer brres resource, creates its model with priority 0x20 and binds the model's
/// finalisation.
///
/// # Original
/// `FUN_806F46A0`, `0x806F46A0`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f46a0_FUN_806f46a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object built by [`da_manhole_c_class_init`]; resource `+0x400`, model
///   `+0x404`, accessor `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, resolves `mega_hammer`, binds it with priority `0x20` and
/// finalises it with `0x80064BD0`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and every store are explicit.
pub unsafe fn mega_hammer_load_brres_and_bind_model_806f46a0(actor: usize) {
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        rel(0x8080_12A8u32),
        rel(0x8080_1294u32)
    );
    platform::write_u32(actor + 0x400, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x400, rel(0x8080_12B4u32));
    let mut model_binding = GuestLocal::new([model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x404,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + 0x404);
}

/// Copies a 12-word transform into the actor's matrix, then applies it to the model with the
/// position and scale setters.
///
/// # Original
/// `FUN_806F48A0`, `0x806F48A0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f48a0_FUN_806f48a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object whose model lives at `+0x404`.
/// * `source` - pointer to 12 words copied to `+0x7C..+0xA8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the transform block and applies it with `0x8016A170` plus the
/// position/visibility setters.
///
/// # Safety
/// `source` must point to at least 48 readable bytes and `actor` must be live.
///
/// # Confidence
/// high - the copy and the three calls are explicit.
pub unsafe fn mega_hammer_copy_matrix_and_apply_806f48a0(actor: usize, source: usize) {
    let mut index = 0usize;
    while index < 12 {
        platform::write_u32(
            actor + 0x7C + index * 4,
            platform::read_u32(source + index * 4),
        );
        index += 1;
    }
    abi_call2!(0x8016_A170, actor + 0x404, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x404, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x404, 0);
}
