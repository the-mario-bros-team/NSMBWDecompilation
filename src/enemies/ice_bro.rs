//! `daEnIceBros_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the `throw` animation and starts the actor's throw phase.
///
/// The body looks up `throw` on the `+0x540` model, attaches it to `+0x584`,
/// blends it with `4.0`, sets the rate to `1.0`, writes speeds `0.0`/`5.0`
/// at `+0xE8`/`+0xEC`/`+0xF0`, and stores phase 1 at `+0x360`.
///
/// # Original
/// - Ghidra: `FUN_80a7d6b0` at `0x80A7D6B0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d6b0_FUN_80a7d6b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the model at `+0x540` and holder at `+0x584`.
///
/// # Side effects
/// Rebinds the animation and writes four floats and one phase word.
///
/// # Safety
/// The model and animation holders must be valid.
///
/// # Confidence
/// high - every lookup, constant and store is explicit.
pub unsafe fn da_en_ice_bros_initialize_state_jump_attack(actor: usize) {
    let mut clip = call2(FN_8023A0B0,
        (actor + 0x540) as u32,
        crate::platform::rel(STR_THROW_80B4CD5C) as u32,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E1C0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2E1C4)) as f64,
        (actor + 0x584) as u32,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E198))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E1C8))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E198))));
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Three-phase throw frame handler of the `daEnIcicle_c` class.
///
/// Phase 1 runs the base updates, resets the clip rate to `0.0` once the clip
/// reaches `12.0`, and moves to phase 2 when the vertical speed `+0xEC` has
/// fallen to `1.0` or below. Phase 2 clamps `+0xEC` to `0.0` and compares the
/// clip frame with the class query `+0x2CC`; a match calls `+0x2F0` and enters
/// phase 3. Phase 3 waits for ground contact, then zeroes `+0xEC` and switches
/// to the `0x80352CB4` descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a7d760` at `0x80A7D760` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d760_FUN_80a7d760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the holders at `+0x544`/`+0x584`, the phase at
///   `+0x360` and the vertical speed at `+0xEC`.
///
/// # Side effects
/// Two base updates per phase, one rate write, one state switch and up to two
/// class virtuals.
///
/// # Safety
/// The holder vtable, the class vtable and the `+0x60` vtable must be valid.
///
/// # Confidence
/// medium - every call and store is literal; the export drops the `double`
/// argument of the second `0x801680E0` call, which is forwarded from the
/// `0.0` constant used by the adjacent call and marked `// inferred:`, and the
/// `+0x2CC`/`+0x2F0` slot roles are inferred from their position.
pub unsafe fn da_en_ice_bros_execute_state_jump_attack(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    let phase = crate::game::layouts::DActor::at(actor as usize).action_state() as i32;
    if phase == 1 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);

        let frame = call1_ret_f32(FN_80168080, (actor + 0x584) as u32);
        if read_f32(crate::platform::rel(W121_DAT_80B2E1CC)) <= frame {
            call2_f64(
                FN_801680E0,
                read_f32(crate::platform::rel(DAT_80B2E198)) as f64,
                (actor + 0x584) as u32,
            );
        }

        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() <= read_f32(crate::platform::rel(DAT_80B2E1C4)) {
            // observed 0x80A7D808: the call does not reload `f1`, so it still
            // holds the `1.0` loaded at 0x80A7D7F4 (`lfs f1,0x44(r31)` =
            // 0x80B2E1C4); only the reset below uses 0x80B2E198.
            call2_f64(
                FN_801680E0,
                read_f32(crate::platform::rel(DAT_80B2E1C4)) as f64,
                (actor + 0x584) as u32,
            );
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E198)));
            crate::game::layouts::DActor::at(actor as usize).set_action_state((2) as u32);
        }
    } else if phase == 2 {
        call1(FN_8006CDE0, actor as u32);
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < read_f32(crate::platform::rel(DAT_80B2E198)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E198)));
        }
        call1(FN_800955F0, actor as u32);

        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let length = call1_ret_f32(
            platform::read_u32(class_vtable + 0x2CC) as usize,
            actor as u32,
        );
        let frame = call1_ret_f32(FN_80168080, (actor + 0x584) as u32);
        if frame == length {
            call1(
                platform::read_u32(class_vtable + 0x2F0) as usize,
                actor as u32,
            );
            crate::game::layouts::DActor::at(actor as usize).set_action_state((3) as u32);
        }
    } else if phase == 3 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E198)));
            switch_state(actor, W121_DESC_80352CB4);
        }
    }
}


/// Allocates and constructs one `0x850`-byte actor.
///
/// Observed layout: a first class vtable `0x80302414` at `+0x060`, replaced at
/// the end by `0x80B4CD64`; a model holder at `+0x524`, a model slot at
/// `+0x540`, an animation holder at `+0x584` with vtable `0x80B330E0`; two
/// `0x803295D8`/`0x80329548` owner pairs around `+0x5C0` and `+0x5E8`; timer
/// halfwords at `+0x704`/`+0x706`; a helper at `+0x71C` (`0x80302738`) that
/// points back at the actor; an embedded object at `+0x724`
/// (`0x80329958`); and the counters at `+0x838..+0x848`.
///
/// `// inferred:` the class is not named by the export; the constructor is
/// selected by its clean allocation/store sequence and its size.
///
/// # Original
/// - Ghidra: `FUN_80a7d330` at `0x80A7D330` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d330_FUN_80a7d330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor plus five holder
/// initialisers.
///
/// # Safety
/// The allocator and all constructors must be callable.
///
/// # Confidence
/// high for the construction flow - every store and argument is explicit;
/// medium for the class label.
pub unsafe fn da_en_ice_bros_c_class_init() -> usize {
    let actor = call1(FN_801628C0, 0x850) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, 0x8030_2414);
        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(0x80B3_30E0));
        platform::write_u32(actor + 0x5BC, 0);
        platform::write_u32(actor + 0x5C0, 0x8032_95D8);
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u32(actor + 0x5C8, 0);
        call1(FN_8016A5E0, (actor + 0x5CC) as u32);
        platform::write_u32(actor + 0x5C0, 0x8032_9548);
        platform::write_u32(actor + 0x5E8, 0);
        platform::write_u16(actor + 0x704, 0);
        platform::write_u16(actor + 0x706, 0);
        platform::write_u32(actor + 0x718, 0);
        platform::write_u32(actor + 0x71C, 0x8030_2738);
        platform::write_u32(actor + 0x720, actor as u32);
        call1(FN_802D7AA0, (actor + 0x724) as u32);
        platform::write_u32(actor + 0x724, 0x8032_9958);
        platform::write_u32(actor + 0x838, 0);
        platform::write_u32(actor + 0x83C, 0);
        platform::write_u8(actor + 0x840, 0);
        platform::write_u8(actor + 0x841, 0);
        platform::write_u32(actor + 0x844, 0);
        platform::write_u32(actor + 0x848, 0);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x80B4_CD64));
        platform::write_u32(actor + 0x84C, 3);
    }
    actor
}

/// Spawns effect `0x76` from the actor's `+0x5EC` matrix.
///
/// The effect's second argument packs the low two bits of `+0x38F` with the
/// side byte at `+0x348` shifted left by four. When the spawn succeeds the
/// actor's first word is copied into the effect's `+0x3DC`.
///
/// # Original
/// - Ghidra: `FUN_80a7d5a0` at `0x80A7D5A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d5a0_FUN_80a7d5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `record` - actor record with the matrix at `+0x5EC`, the flag at
///   `+0x38F` and the side at `+0x348`.
///
/// # Side effects
/// Spawns one effect and may write the effect's `+0x3DC`.
///
/// # Safety
/// The matrix and the effect manager must be valid.
///
/// # Confidence
/// high - the matrix extraction, packed argument and guarded store are
/// explicit.
pub unsafe fn fn_80a7d5a0(record: usize) {
    // observed: a global keeps this local's address; it is the original's `r1 + 8`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    call2(
        FN_8016F130,
        (record + 0x5EC) as u32,
        position.as_mut_ptr() as u32,
    );
    let effect_arg = ((platform::read_u8(record + 0x38F) as u32) & 3)
        | ((platform::read_u8(record + 0x348) as u32) << 4);
    let effect = call5(
        FN_80064610,
        0x76,
        effect_arg,
        position.as_ptr() as u32,
        0,
        0,
    ) as usize;
    if effect != 0 {
        platform::write_u32(effect + 0x3DC, platform::read_u32(record));
    }
}

/// Fourth registration callback of the `0x850` actor block.
///
/// Byte-identical to [`s_f_state_virtual_id_da_en_hnswich_destruct`] and [`s_f_state_id_da_en_himan_bros_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80a7db70` at `0x80A7DB70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7db70_FUN_80a7db70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record passed through to the engine.
/// * `mode` - positive values run the second engine callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record.
///
/// # Confidence
/// high - identical flow to [`s_f_state_virtual_id_da_en_hnswich_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_ice_bros_destruct(state: usize, mode: u32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if (mode as i32) > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Third state-destructor forwarder of the block, behind the constructor.
///
/// # Original
/// - Ghidra: `FUN_80a7dc90` at `0x80A7DC90` (48 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a7dc90_FUN_80a7dc90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_himan_bros_finalize_state`].
///
/// # Confidence
/// high - identical flow to [`s_f_state_id_da_en_ibaramushi_execute_state`].
pub unsafe fn s_f_state_id_da_en_ice_bros_execute_state(state: u32, object: u32) {
    // observed: hidden r12 this-adjust pointer, as in s_f_state_id_da_en_guru_execute_state; modelled by interface_call.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Fourth state-destructor forwarder of the block.
///
/// # Original
/// - Ghidra: `FUN_80a7dcc0` at `0x80A7DCC0` (48 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a7dcc0_FUN_80a7dcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_himan_bros_finalize_state`].
///
/// # Confidence
/// high - identical flow to [`s_f_state_id_da_en_ibaramushi_execute_state`].
pub unsafe fn s_f_state_id_da_en_ice_bros_finalize_state(state: u32, object: u32) {
    // observed: hidden r12 this-adjust pointer, as in s_f_state_id_da_en_guru_execute_state; modelled by interface_call.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}
