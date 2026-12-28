//! `daFallFire_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{DBaseActor, DaFallFire, FBase};

/// The f32 seed written to the target block (+0x460..+0x468) and to +0xF0, and the timeout compared in da_fall_fire_execute_state_wait.
const TIMER_SEED: usize = 0x807C_9408;
/// The f32 blend passed to 0x80169F80 when the model is bound in fall_fire_load_archive_and_bind_clips_8067a1e0.
const BIND_BLEND: usize = 0x807C_9454;
/// Two f32 radii (1.333... and 2.0 per the fall_fire_aim_at_target_8067a520 doc) selected by bit 0 of +0x4, stride 4.
const RADIUS_PAIR: usize = 0x807C_9460;
/// The f32 scale from the 16-bit heading to the angle passed to the sine and cosine helpers in fall_fire_aim_at_target_8067a520.
const ANGLE_SCALE: usize = 0x807C_9468;
/// Pointer table of model names indexed by the variant at +0x478 (stride 4).
const MODEL_NAME_TABLE: usize = 0x807E_BDA8;
/// Pointer table of g3d/boss_ef_attack.brres paths indexed by the variant (stride 4).
const ARCHIVE_PATH_TABLE: usize = 0x807E_BDD8;
/// Pointer table of animation names (larry_attack) indexed by the variant (stride 4).
const ANIM_NAME_TABLE: usize = 0x807E_BE10;
/// Pointer table of pane names indexed by the variant (stride 4).
const PANE_NAME_TABLE: usize = 0x807E_BE20;
/// The Wm_en_burst_m effect name emitted by fall_fire_burst_effects_sound_and_delete_8067a6b0.
const BURST_EFFECT_NAME: usize = 0x807E_BE30;
/// The Wm_en_firesnk_icehitsmk_h effect name emitted by fall_fire_burst_effects_sound_and_delete_8067a6b0.
const ICEHIT_EFFECT_NAME: usize = 0x807E_BE40;
/// Pointer table of Wm_la_magicattack effect names indexed by the variant (stride 4).
const MAGIC_EFFECT_NAME_TABLE: usize = 0x807E_BEE8;
/// Class vtable installed at +0x060 by da_fall_fire_c_class_init.
const CLASS_VTABLE: usize = 0x807E_BF48;
/// Word table of loader path ids indexed by the variant at +0x478 (stride 4).
const LOADER_ID_TABLE: usize = 0x807E_BF38;
/// Descriptor raised on the state manager at +0x394 when the timer expires (da_fall_fire_execute_state_wait).
const RAISE_STATE: usize = 0x8082_A2D8;

/// Raises the timeout descriptor when the `+0x460` timer has expired.
///
/// # Original
/// - Ghidra: `FUN_8067A7E0` at `0x8067A7E0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a7e0_FUN_8067a7e0.c`
///
/// # Arguments
/// * `this` - live actor; timer `+0x460`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x801C14C0(+0x460)` exceeds the constant at `0x807C9408`, raises
/// `0x8082A2D8` on the `+0x394` interface.
///
/// # Safety
/// The `+0x394` interface must be live.
///
/// # Confidence
/// high - the comparison, the descriptor and the virtual call are literal.
pub unsafe fn da_fall_fire_execute_state_wait(this: usize) {
    let elapsed = call_f32_1(PSVEC_MAG, (this + DaFallFire::OFFSET_TARGET_X) as u32);
    if platform::read_f32(crate::platform::rel(TIMER_SEED)) < elapsed {
        vmethod1(this + STATE_MGR, 0x18, crate::platform::rel(RAISE_STATE as u32));
    }
}

/// Runs the polar placement body and queues sound `0x51D`.
///
/// # Original
/// - Ghidra: `FUN_8067A840` at `0x8067A840` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a840_FUN_8067a840.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the paired-single body `0x8067A520`, then queues sound `0x51D` at the
/// actor position.
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D60` initialised.
///
/// # Confidence
/// medium - the effect and sound calls are literal; `0x8067A520` is left as an
/// address-only call because its paired-single lanes are not recoverable, and
/// the export drops its `this` argument.
pub unsafe fn da_fall_fire_initialize_state_move(this: usize) {
    let body = DBaseActor::at(this);
    // unknown: paired-single receiver; the export body reads param_1.
    abi_call1!(crate::platform::rel(0x8067_A520), this);
    let sound_owner = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call4!(
        0x8019_8C30,
        sound_owner,
        0x51D,
        position.as_mut_ptr() as u32,
        0
    );
}

/// Advances the `+0x434` animation and re-emits the magic-attack effect.
///
/// # Original
/// - Ghidra: `FUN_8067A8B0` at `0x8067A8B0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a8b0_FUN_8067a8b0.c`
///
/// # Arguments
/// * `this` - live actor; animation `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x14` on `+0x434`, calls `0x8006CD40(this)` and
/// [`fall_fire_dispatch_magic_attack_effect_8067a750`].
///
/// # Safety
/// The `+0x434` animation and the effect interface must be live.
///
/// # Confidence
/// high - the slot, the helper and the dispatch are literal.
pub unsafe fn da_fall_fire_execute_state_move(this: usize) {
    let fire = DaFallFire::at(this);
    vmethod0(fire.anim_sub_addr() as usize, 0x14);
    abi_call1!(0x8006_CD40, this);
    fall_fire_dispatch_magic_attack_effect_8067a750(this);
}

/// Plays the `+0x478` motion sound and releases the object.
///
/// # Original
/// - Ghidra: `FUN_8067a900` at `0x8067A900` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a900_FUN_8067a900.c`
///
/// # Arguments
/// * `this` - object with the `+0x478` table index and the `+0xAC` position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fall_fire_emit_effect_from_variant_table_8067a790`] (which loads `table[+0x478]` through `0x8016C890`),
/// converts `this + 0xAC` with `0x8006_A4B0`, queues sound `0x51E` through
/// `0x8019_8C30` with the manager word at `0x80429D60`, and finally calls
/// `0x8016_2510(this)`.
///
/// # Safety
/// `this` must be live; the audio manager at `0x80429D60` must be initialised.
///
/// # Confidence
/// high - every call, the `li r4,1310` sound id and the stack scratch block
/// (declared 16 bytes by the C) are literal; the shape matches the translated
/// [`keronpa_fire_play_sound_effect_and_request_delete_806b2930`].
pub unsafe fn da_fall_fire_initialize_state_hit(this: usize) {
    let body = DBaseActor::at(this);
    fall_fire_emit_effect_from_variant_table_8067a790(this);

    // observed: the C declares a 16-byte scratch block; only the sample the
    // sound call reads is written by 0x8006_A4B0.
    let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
    // 0x8067A924: the sound object is loaded before the conversion.
    let sound = platform::read_u32(0x8042_9D60);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call4!(
        0x8019_8C30,
        sound,
        0x51E,
        sample.as_ptr() as u32,
        0
    );
    abi_call1!(0x8016_2510, this);
}


/// Allocates `0x5A8` bytes and constructs the Larry magic-attack effect actor.
///
/// Installs vtable `0x807EBF48` at `+0x60`, creates the `+0x3D0` archive
/// wrapper, the `+0x3F0` model and the three animation/interface blocks at
/// `+0x434`, `+0x440` and `+0x47C`, and clears the `+0x590..+0x5A0` runtime
/// fields with the `0x807C9408` seed at `+0x460..+0x468`.
///
/// # Original
/// - Ghidra: `FUN_8067A000` at `0x8067A000` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a000_FUN_8067a000.c`
///
/// # Arguments
/// None; the export prints a `void` prototype.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x5A8` bytes and initialises six sub-objects.
///
/// # Safety
/// The allocator, base constructor and NW4R constructors must be ready.
///
/// # Confidence
/// high - the size, the vtable and every offset are literal; the class
/// attribution is `// inferred:` from the `larry_attack` strings used by
/// [`fall_fire_load_archive_and_bind_clips_8067a1e0`].
pub unsafe fn da_fall_fire_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5A8) as usize;
    let object_fire = DaFallFire::at(object as usize);
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
        abi_call1!(0x8006_9020, object_fire.archive_wrapper_addr() as usize);
        object_fire.set_archive(0);
        abi_call1!(0x8016_9CD0, object_fire.model_addr() as usize);
        object_fire.set_pane(0);
        platform::write_u32(object_fire.anim_sub_addr() as usize, 0x8032_95D8);
        object_fire.set_unk_438(0);
        object_fire.set_unk_43c(0);
        abi_call1!(0x8016_A5E0, object_fire.anim_allocator_addr() as usize);
        platform::write_u32(object_fire.anim_sub_addr() as usize, 0x8032_9578);
        object_fire.set_unk_45c(0);
        abi_call1!(0x802D_7AA0, object_fire.effect_addr() as usize);
        platform::write_u32(object_fire.effect_addr() as usize, 0x8032_9958);
        object_fire.set_unk_590(0);
        object_fire.set_unk_594(0);
        object_fire.set_unk_598(0);
        object_fire.set_unk_599(0);
        object_fire.set_unk_59c(0);
        object_fire.set_unk_5a0(0);
        let seed = platform::read_u32(crate::platform::rel(TIMER_SEED));
        object_fire.set_target_x(f32::from_bits(seed));
        object_fire.set_target_y(f32::from_bits(seed));
        object_fire.set_target_z(f32::from_bits(seed));
    }
    object
}

/// Loads the `boss_ef_attack` archive and binds the `larry_attack` clips.
///
/// The variant index at `+0x478` selects entries from four parallel tables:
/// the model name (`0x807EBDA8`), the `g3d/boss_ef_attack.brres` path
/// (`0x807EBDD8`), the animation name (`0x807EBE10`) and the pane name
/// (`0x807EBE20`). The archive handle goes to `+0x3EC`, the model to `+0x3F0`,
/// the pane to `+0x430` and its activation to `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_8067A1E0` at `0x8067A1E0` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a1e0_FUN_8067a1e0.c`
///
/// # Arguments
/// * `this` - live actor from [`da_fall_fire_c_class_init`]; variant `+0x478`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mounts the archive, creates the model, binds the animation and pane, and
/// destroys the temporary archive wrapper.
///
/// # Safety
/// The actor's `+0x3D0` wrapper and the `0x807EBDA8` tables must be valid.
///
/// # Confidence
/// high - all four tables, the archive path and every call argument are literal.
pub unsafe fn fall_fire_load_archive_and_bind_clips_8067a1e0(this: usize) {
    let fire = DaFallFire::at(this);
    let index = fire.variant() as u32;
    abi_call5!(
        0x8006_90C0,
        fire.archive_wrapper_addr() as usize,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let archive = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(crate::platform::rel(MODEL_NAME_TABLE as u32).wrapping_add(index.wrapping_mul(4)) as usize),
        platform::read_u32(crate::platform::rel(ARCHIVE_PATH_TABLE as u32).wrapping_add(index.wrapping_mul(4)) as usize)
    );
    fire.set_archive(archive);
    let model = abi_call2!(
        0x8023_9E30,
        this + DaFallFire::OFFSET_ARCHIVE,
        platform::read_u32(crate::platform::rel(ANIM_NAME_TABLE as u32).wrapping_add(index.wrapping_mul(4)) as usize)
    );
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        fire.model_addr() as usize,
        model_binding.as_mut_ptr() as u32,
        fire.archive_wrapper_addr() as usize,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BE0, fire.model_addr() as usize);
    let pane = abi_call2!(
        0x8023_A270,
        this + DaFallFire::OFFSET_ARCHIVE,
        platform::read_u32(crate::platform::rel(PANE_NAME_TABLE as u32).wrapping_add(index.wrapping_mul(4)) as usize)
    );
    fire.set_pane(pane);
    let mut model_argument = crate::platform::GuestLocal::new( [model]);
    let mut pane_argument = crate::platform::GuestLocal::new( [pane]);
    abi_call6!(
        0x8016_7420,
        fire.anim_sub_addr() as usize,
        model_argument.as_mut_ptr() as u32,
        pane_argument.as_mut_ptr() as u32,
        fire.archive_wrapper_addr() as usize,
        0,
        1
    );
    let mut attach = crate::platform::GuestLocal::new( [fire.pane()]);
    abi_call5!(
        0x8016_7800,
        fire.anim_sub_addr() as usize,
        fire.model_addr() as usize,
        attach.as_mut_ptr() as u32,
        0,
        0
    );
    abi_call3!(0x8016_7B60, fire.anim_sub_addr() as usize, 0, 0);
    call_f32_u32x2(
        MDL_SET_ANM,
        platform::read_f32(crate::platform::rel(BIND_BLEND)),
        fire.model_addr(),
        fire.anim_sub_addr(),
    );
    abi_call1!(0x8006_90E0, fire.archive_wrapper_addr() as usize);
}

/// Resets the effect actor, runs the transform writer and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8067A330` at `0x8067A330` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a330_FUN_8067a330.c`
///
/// # Arguments
/// * `this` - live actor from [`da_fall_fire_c_class_init`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs interface slot `+0x10` on `+0x394`, calls [`fall_fire_rebuild_nw4r_transform_8067a3e0`] and
/// `0x80064F50(this, 0)`.
///
/// # Safety
/// The `+0x394` interface must be live.
///
/// # Confidence
/// high - the slot, the helper call and the constant return are literal.
pub unsafe fn fall_fire_call_state_slot_10_and_rebuild_transform_8067a330(this: usize) -> u32 {
    vmethod0(this + STATE_MGR, 0x10);
    platform::in_frame(crate::platform::rel(0x8067_A3E0u32), || fall_fire_rebuild_nw4r_transform_8067a3e0(this));
    abi_call2!(0x8006_4F50, this, 0);
    1
}

/// Rebuilds the effect actor's NW4R transform from its position and rotation.
///
/// Copies the position (`+0xAC..+0xB4`) and the three rotation halfwords
/// (`+0x100`, `+0x102`, `+0x104`), runs `0x80064AF0`, builds the matrix at
/// `+0x7C` with `0x801C0BD0`, installs yaw/pitch/roll through
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, attaches the matrix and the
/// `+0xDC` block, and rebinds the animation sample.
///
/// # Original
/// - Ghidra: `FUN_8067A3E0` at `0x8067A3E0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a3e0_FUN_8067a3e0.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`, rotation `+0x100`, matrix `+0x7C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix and rotation blocks and the model transform at `+0x3F0`.
///
/// # Safety
/// The actor and its `+0x3F0` model must be live.
///
/// # Confidence
/// high - the sequence matches [`chukan_point_rebuild_transform`] field for field.
pub unsafe fn fall_fire_rebuild_nw4r_transform_8067a3e0(this: usize) {
    let body = DBaseActor::at(this);
    let fire = DaFallFire::at(this);
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let rotation = crate::platform::GuestLocal::at_frame(0x14, [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_ptr() as u32,
        1
    );
    call_f32x3_u32(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        body.matrix_addr(),
    );
    let yaw = crate::platform::GuestLocal::at_frame(0x10, [rotation[1]]);
    abi_call2!(0x8016_EDD0, body.matrix_addr() as usize, yaw.as_ptr() as u32);
    let pitch = crate::platform::GuestLocal::at_frame(0xC, [rotation[0]]);
    abi_call2!(0x8016_ECB0, body.matrix_addr() as usize, pitch.as_ptr() as u32);
    let roll = crate::platform::GuestLocal::at_frame(8, [rotation[2]]);
    abi_call2!(0x8016_EEF0, body.matrix_addr() as usize, roll.as_ptr() as u32);
    abi_call2!(0x8016_A170, fire.model_addr() as usize, body.matrix_addr() as usize);
    abi_call2!(0x8016_A150, fire.model_addr() as usize, body.scale().addr as usize);
    abi_call2!(0x8016_A1A0, fire.model_addr() as usize, 0);
    platform::in_frame(crate::platform::rel(0x8067_A4D0u32), || fall_fire_copy_model_node0_translation_8067a4d0(this));
}

/// Samples animation frame `0` and copies it into the `+0x46C` clip state.
///
/// # Original
/// - Ghidra: `FUN_8067A4D0` at `0x8067A4D0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a4d0_FUN_8067a4d0.c`
///
/// # Arguments
/// * `this` - live actor whose `+0x3F0` model is initialised.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 52-byte stack sample into `+0x46C`.
///
/// # Safety
/// `this + 0x3F0` and `this + 0x46C` must be valid.
///
/// # Confidence
/// high - the frame index and both call arguments are literal.
pub unsafe fn fall_fire_copy_model_node0_translation_8067a4d0(this: usize) {
    let fire = DaFallFire::at(this);
    let mut sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 13]); // 52-byte animation sample
    abi_call3!(
        0x8016_8180,
        fire.model_addr() as usize,
        0,
        sample.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_F130, sample.as_mut_ptr() as u32, fire.anim_sample_addr() as usize);
}

/// Emits the two ice-hit bursts and queues sound `0x51F`.
///
/// # Original
/// - Ghidra: `FUN_8067A6B0` at `0x8067A6B0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a6b0_FUN_8067a6b0.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`, rotation `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits `Wm_en_burst_m` (`0x807EBE30`) and
/// `Wm_en_firesnk_icehitsmk_h` (`0x807EBE40`), queues sound `0x51F` and releases
/// the actor through `0x80162510`.
///
/// # Safety
/// `this` must be live and the effect manager initialised.
///
/// # Confidence
/// high - both effect names, the sound id and the release call are explicit.
pub unsafe fn fall_fire_burst_effects_sound_and_delete_8067a6b0(this: usize) {
    let body = DBaseActor::at(this);
    abi_call5!(0x8016_C890, crate::platform::rel(BURST_EFFECT_NAME as u32), 0, body.pos().addr as usize, 0, body.scale().addr as usize);
    abi_call5!(0x8016_C890, crate::platform::rel(ICEHIT_EFFECT_NAME as u32), 0, body.pos().addr as usize, 0, body.scale().addr as usize);
    let sound_owner = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call4!(
        0x8019_8C30,
        sound_owner,
        0x51F,
        position.as_mut_ptr() as u32,
        0
    );
    abi_call1!(0x8016_2510, this);
}

/// Dispatches the `Wm_la_magicattack` effect for the current variant.
///
/// Calls virtual slot `+0xA0` on the `+0x47C` effect interface with the name
/// selected by `+0x478` from the table at `0x807EBEE8`, the transform block at
/// `+0x46C` and the rotation block at `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_8067A750` at `0x8067A750` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a750_FUN_8067a750.c`
///
/// # Arguments
/// * `this` - live actor; effect interface `+0x47C`, variant `+0x478`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one `Wm_la_magicattack` variant through the effect interface.
///
/// # Safety
/// The `+0x47C` interface and the `0x807EBEE8` table must be valid.
///
/// # Confidence
/// high - the table, the slot and the five arguments are literal; Ghidra's
/// jump-table warning comes from the indirect call itself.
pub unsafe fn fall_fire_dispatch_magic_attack_effect_8067a750(this: usize) {
    let body = DBaseActor::at(this);
    let fire = DaFallFire::at(this);
    let index = fire.variant() as u32;
    let vtable = platform::read_u32(fire.effect_addr() as usize) as usize;
    let function = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        function,
        fire.effect_addr() as usize,
        platform::read_u32(crate::platform::rel(MAGIC_EFFECT_NAME_TABLE as u32).wrapping_add(index.wrapping_mul(4)) as usize),
        0,
        fire.anim_sample_addr() as usize,
        0,
        body.scale().addr as usize
    );
}

/// Dispatches through the `0x807FBF38` table selected by `this + 0x478`.
///
/// # Original
/// - Ghidra: `FUN_8067a790` at `0x8067A790` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a790_FUN_8067a790.c`
///
/// # Arguments
/// * `this` - object holding the table index at `+0x478` and the `+0xAC`
///   three-float position passed as the third argument.
///
/// # Returns
/// The `0x8016C890` result.
///
/// # Side effects
/// Runs the five-argument `0x8016C890` loader using `table[index]` as its path
/// id.
///
/// # Safety
/// `this + 0x478` must be a valid index into the `0x807FBF38` word table.
///
/// # Confidence
/// high - the `lwzx` table load, the `+0x478` index, the `+0xAC` position and
/// the five `r3..r7` arguments are literal.
pub unsafe fn fall_fire_emit_effect_from_variant_table_8067a790(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let fire = DaFallFire::at(this);
    let index = (fire.variant() as u32) as usize;
    let entry = crate::game::layouts::AgTblLoaderIdTable::at(crate::platform::rel(LOADER_ID_TABLE)).item_0((index) as usize);
    abi_call5!(0x8016_C890, entry, 0, body.pos().addr as usize, 0, 0)
}

/// Deleting destructor: runs the `0x8015_F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_8067acd0` at `0x8067ACD0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067acd0_FUN_8067acd0.c`
///
/// # Arguments
/// * `this` - object with the `0x8015_F800` base, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0` and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object with a `0x8015_F800`-compatible base.
///
/// # Confidence
/// high - byte-identical twin of [`destruct_and_free_when_flagged_80674840`]; the guard, `li r4,0` and the
/// `ble` free test are literal.
pub unsafe fn fall_fire_state_dtor_8067acd0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Turns the offset from the current position to the point at `+0x460` into a
/// facing angle and a two-component polar velocity.
///
/// The raw body computes `delta = target - position`, feeds `(dy, dx)` to the
/// `atan2`-style helper at `0x801611C0`, stores `angle - 0x4000` at `+0x104`,
/// and then writes `radius * cos(angle)` to `+0xE8` and `radius * sin(angle)`
/// to `+0xEC`, where the radius is `1.333333..` or `2.0` selected by bit 0 of
/// `this + 4`.
///
/// # Original
/// - Ghidra: `FUN_8067a520` at `0x8067_A520` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a520_FUN_8067a520.c`
///
/// # Arguments
/// * `this` - live actor; position at `+0xAC..+0xB4`, destination at
///   `+0x460..+0x468`, flag word at `+4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `i16` angle `+0x104`, the two `f32` velocity words `+0xE8` and
/// `+0xEC`, and the `f32` zero at `+0xF0`. Calls `0x801611C0`, `0x80237C40` and
/// `0x80237BD0`.
///
/// # Safety
/// `this` must be live and the three float helpers callable. `+0x104`,
/// `+0xE8`, `+0xEC` and `+0xF0` must belong to the object.
///
/// # Confidence
/// high - the two `GQR3` loads are the established unsigned-16-bit sample form
/// (`value as u16 as f32`), every offset and constant is read out of the ELF,
/// and the `+0x468 - +0xB4` delta is provably dead (it is only spilled). The
/// only inference is which of `0x80237C40`/`0x80237BD0` is sine and which is
/// cosine; the calls themselves are literal.
pub unsafe fn fall_fire_aim_at_target_8067a520(this: usize) {
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let fire = DaFallFire::at(this);
    let delta_x = fire.target_x() - body.pos().x();
    // observed: f1 = dy (source - 0xB0), f2 = dx (source - 0xAC) at the call.
    let delta_y = fire.target_y() - body.pos().y();
    // observed: the +0x468 - +0xB4 delta is computed and spilled but never read.
    let _delta_z = fire.target_z() - body.pos().z();

    // unknown: 0x801611C0 is the atan2-style (y, x) -> s16 angle helper. Its
    // result arrives in r3; the export's `extsh` renders it as a short.
    let angle = call_f32x2_u32(C_M_ATAN2S, delta_y, delta_x, 0) as u16 as i16;
    body.angle().set_z((angle.wrapping_sub(0x4000)) as i16);

    // observed: `lfsx f31, r4, r0` with `r4 = 0x807C9460 + (flags & 1) * 4`.
    let selector = (fbase.params() & 1) as usize * 4;
    let radius = platform::read_f32(crate::platform::rel(RADIUS_PAIR) + selector);
    let turn = (angle as u16) as f32 * platform::read_f32(crate::platform::rel(ANGLE_SCALE));

    body.speed().set_x(radius * f32_of_f32(0x8023_7C40, turn));
    let vertical = radius * f32_of_f32(0x8023_7BD0, turn);
    body.speed().set_z(platform::read_f32(crate::platform::rel(TIMER_SEED)));
    body.speed().set_y(vertical);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8067adf0` at `0x8067ADF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067adf0_FUN_8067adf0.c`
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
/// - Ghidra: `FUN_8067adf0` at `0x8067ADF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067adf0_FUN_8067adf0.c`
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
pub unsafe fn s_f_state_id_da_fall_fire_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8067ae20` at `0x8067AE20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067ae20_FUN_8067ae20.c`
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
/// - Ghidra: `FUN_8067ae20` at `0x8067AE20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067ae20_FUN_8067ae20.c`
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
pub unsafe fn s_f_state_id_da_fall_fire_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
