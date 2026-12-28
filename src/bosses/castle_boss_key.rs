//! `daCastleBossKey_c`: 20 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec8066bea0Target};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DaCastleBossKey};
use crate::bosses::boss::actor_method;
use crate::game::bases::*;


/// Loads the `key_boss_castle` model and pane.
///
/// # Original
/// `FUN_8066C130`, `0x8066C130`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066c130_FUN_8066c130.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_key_boss_castle_807e9280` from `s_g3d_key_boss_castle_brres_807e9264`
/// and writes `+0x540` and the model `+0x544`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both resource strings and every call are explicit.
pub unsafe fn load_key_model_8066c130(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaCastleBossKey::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_9280u32),
        crate::platform::rel(0x807E_9264u32)
    );
    DaCastleBossKey::at(actor).set_res_file(resource);

    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = abi_call2!(0x8023_9E30, actor + DaCastleBossKey::OFFSET_RES_FILE, crate::platform::rel(0x807E_9280u32));
    abi_call6!(
        0x8016_9D90,
        actor + DaCastleBossKey::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaCastleBossKey::OFFSET_ALLOCATOR,
        0x12B,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaCastleBossKey::OFFSET_MODEL);
    abi_call1!(0x8006_90E0, actor + DaCastleBossKey::OFFSET_ALLOCATOR);
}

/// Constructs the key actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8066BF80` at `0x8066BF80` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066bf80_FUN_8066bf80.c`
///
/// # Arguments
/// * `actor` - writable storage allocated by `0x8066BE70` (0x970 bytes).
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor `0x80094E80`, installs class vtable `0x807E92D0`,
/// initialises the model holder `+0x524`, clears `+0x540`, builds the sub-object
/// at `+0x544`, and registers the 0x128-byte, 3-entry callback block at
/// `+0x5F4` with `0x802DC9A0(0x8065BF50, 0x80657200)`.
///
/// # Safety
/// `actor` must be 0x970 writable bytes; the callback targets must be live.
///
/// # Confidence
/// high - the vtable, both callback addresses and the block size are literal;
/// the base-constructor `this` is reconstructed from `80094e80_FUN_80094e80.c`.
pub unsafe fn da_castle_boss_key_da_castle_boss_key_c(actor: usize) -> usize {
    // observed: 0x80094E80 is the actor base constructor; Ghidra drops its
    // `this`, so the actor is passed explicitly.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DaCastleBossKey::OFFSET_VPTR, crate::platform::rel(0x807E_92D0));
    abi_call1!(0x8006_9020, actor + DaCastleBossKey::OFFSET_ALLOCATOR);
    DaCastleBossKey::at(actor).set_res_file(0);
    abi_call1!(0x8016_9CD0, actor + DaCastleBossKey::OFFSET_MODEL);
    abi_call5!(
        0x802D_C9A0,
        actor + DaCastleBossKey::OFFSET_UNK_5F4,
        crate::platform::rel(0x8065_BF50u32),
        crate::platform::rel(0x8065_7200u32),
        0x128,
        3
    );
    actor
}

/// Leaves the key actor's current state: state-machine and class callbacks.
///
/// # Original
/// - Ghidra: `FUN_8066C2C0` at `0x8066C2C0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066c2c0_FUN_8066c2c0.c`
///
/// # Arguments
/// * `actor` - live key actor; state interface `+0x394`, class vtable `+0x60`.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls state slot `+0x10` on `+0x394` and class slot `+0x288`.
///
/// # Safety
/// Both holders must have live vtables.
///
/// # Confidence
/// high - the two slots and the constant return are literal.
pub unsafe fn execute_state_8066c2c0(actor: usize) -> u32 {
    vmethod0(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10);
    // observed: the second call goes through the class vtable stored at +0x60.
    let function = actor_method(actor, 0x288);
    let leave = crate::platform::guest_fn!(function, fn(u32) -> u32);
    leave(actor as u32);
    1
}

/// Reads the key actor's current state through the class vtable.
///
/// # Original
/// - Ghidra: `FUN_8066C670` at `0x8066C670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066c670_FUN_8066c670.c`
///
/// # Arguments
/// * `actor` - live key actor; the object at `+0x544` is queried.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls virtual slot `+0x14` on the holder at `+0x544` (a release/reset
/// callback, `// inferred:` from the shared `+0x544` sub-object).
///
/// # Safety
/// The holder at `+0x544` must have a live vtable.
///
/// # Confidence
/// medium - the slot and the constant return are literal; the callback role is
/// `// inferred:` from its position in the release sequence.
pub unsafe fn call_member_model_slot_14_8066c670(actor: usize) -> u32 {
    vmethod0(actor + DaCastleBossKey::OFFSET_MODEL, 0x14);
    1
}

/// Copies the key actor's position out of the handle returned by `0x80056E30`.
///
/// # Original
/// - Ghidra: `FUN_8066C6A0` at `0x8066C6A0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066c6a0_FUN_8066c6a0.c`
///
/// # Arguments
/// * `actor` - live key actor; handle `+0x5AC`, scratch `+0x5B0`/`+0x5BC`,
///   destination position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fetches an object for `+0x5AC`, asks its virtual `+0x50` to write 0xB words
/// at `+0x5BC`, copies through `0x8016F130`, then publishes the three words at
/// `+0x5B0` into `+0xAC`/`+0xB0`/`+0xB4`.
///
/// # Safety
/// The handle must be registered and the three scratch slots writable.
///
/// # Confidence
/// medium - the calls, count and stores are literal; the object returned by
/// `0x80056E30` and the copy direction of `0x8016F130` are `// inferred:` from
/// the post-call reads.
pub unsafe fn copy_key_position_8066c6a0(actor: usize) {
    let source = abi_call1!(0x8005_6E30, DaCastleBossKey::at(actor).unk_5ac()) as usize;

    let function = ptr_at(ptr_at(source) + 0x50);
    let copy = crate::platform::guest_fn!(function, fn(u32, u32, u32) -> u32);
    copy(source as u32, (actor + DaCastleBossKey::OFFSET_UNK_5BC) as u32, 0xB);

    // inferred: the reads below show that 0x8016F130 fills the second pointer.
    abi_call2!(0x8016_F130, actor + DaCastleBossKey::OFFSET_UNK_5BC, actor + DaCastleBossKey::OFFSET_MATRIX_POS_X);
    DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(DaCastleBossKey::at(actor).matrix_pos_x()));
    DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(DaCastleBossKey::at(actor).matrix_pos_y()));
    DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(DaCastleBossKey::at(actor).matrix_pos_z()));
}

/// Builds the effect position: actor position with a constant vertical offset.
///
/// # Original
/// - Ghidra: `FUN_8066C720` at `0x8066C720` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066c720_FUN_8066c720.c`
///
/// # Arguments
/// * `dst` - three-word destination vector.
/// * `actor` - source; position at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `x`, `y + 0x807C8EE8`, `z` into `dst`.
///
/// # Safety
/// `dst` must hold three writable words.
///
/// # Confidence
/// high - the three stores and the constant load are literal.
pub unsafe fn copy_position_with_y_offset_8066c720(dst: usize, actor: usize) {
    // The destination can overlap the source position.
    let pos = DBaseActor::at(actor).pos();
    let y = pos.y() + platform::read_f32(crate::platform::rel(0x807C_8EE8));
    let z = pos.z();
    platform::write_f32(dst, pos.x());
    platform::write_f32(dst + 8, z);
    platform::write_f32(dst + 4, y);
}

/// Plays the key actor's one-shot `0x300` sound at its position, once.
///
/// # Original
/// - Ghidra: `FUN_8066C750` at `0x8066C750` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066c750_FUN_8066c750.c`
///
/// # Arguments
/// * `actor` - live key actor; one-shot flag `+0x5F2`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On the first call builds a three-word sample with `0x8006A4B0` and queues
/// sound `0x300` through `0x80198C30`; always sets `+0x5F2 = 1`.
///
/// # Safety
/// `actor` must be live and the sound manager at `0x80429D60` initialised.
///
/// # Confidence
/// high - the guard, the sound id and the latch are literal.
pub unsafe fn play_key_sound_once_8066c750(actor: usize) {
    if DaCastleBossKey::at(actor).sound_played() == 0 {
        let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x300,
            sample.as_ptr() as u32,
            0
        );
    }
    DaCastleBossKey::at(actor).set_sound_played(1);
}

/// Resets the key actor's scale, spin and collision record.
///
/// # Original
/// - Ghidra: `FUN_8066C7F0` at `0x8066C7F0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066c7f0_FUN_8066c7f0.c`
///
/// # Arguments
/// * `actor` - live key actor; scale `+0xE8`, spin `+0xEC`/`+0xF0`, latch
///   `+0x5A0`, angle `+0x104`, timer `+0x5A4`, record `+0x148`, flag `+0x124`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three scale words, clears the latch, angle and timer, resets the
/// collision record with `0x8008C330`, and sets `+0x124 = 1`.
///
/// # Safety
/// `actor` must be live and `+0x148` a valid collision record.
///
/// # Confidence
/// high - every store and the single call are literal.
pub unsafe fn da_castle_boss_key_initialize_state_demo_fall(actor: usize) {
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8F10))));
    DBaseActor::at(actor as usize).speed().set_y(-platform::read_f32(crate::platform::rel(0x807C_8EB0)));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8F10))));
    DaCastleBossKey::at(actor as usize).set_unk_5a0(0);
    DBaseActor::at(actor as usize).angle().set_z((0) as i16);
    DaCastleBossKey::at(actor as usize).set_unk_5a4(0);
    abi_call1!(0x8008_C330, actor + DActor::OFFSET_CC);
    DBaseActor::at(actor as usize).set_draw_enabled(true);
}

/// Falls the key: emits both wait markers, advances the spin and plays sound.
///
/// # Original
/// - Ghidra: `FUN_8066C870` at `0x8066C870` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066c870_FUN_8066c870.c`
///
/// # Arguments
/// * `actor` - live key actor; emitters `+0x5F4` and `+0x71C`, position
///   `+0xAC`, spin `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Submits `Wm_ob_keyfall` and `Wm_ob_keywait` through emitter slot `+0xA0`,
/// runs the shared physics step `0x800955F0`, adds `0x400` to the spin angle,
/// and queues sound `0x2FE` through `0x80199390`.
///
/// # Safety
/// Both emitters and the sound manager must be live.
///
/// # Confidence
/// medium - both effect strings, the angle step and the sound id are literal;
/// the third sound argument (`*actor`, the word at `+0x00`) is `// unknown:`.
pub unsafe fn da_castle_boss_key_execute_state_demo_fall(actor: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    copy_position_with_y_offset_8066c720(point.as_mut_ptr() as usize, actor);

    for (emitter, name) in [
        (actor + DaCastleBossKey::OFFSET_UNK_5F4, crate::platform::rel(0x807E_9290u32)),
        (actor + DaCastleBossKey::OFFSET_UNK_71C, crate::platform::rel(0x807E_92A0u32)),
    ] {
        let function = ptr_at(ptr_at(emitter) + 0xA0);
        let send = crate::platform::guest_fn!(function, fn(u32, u32, u32, u32, u32, u32) -> u32);
        send(emitter as u32, name, 0, point.as_ptr() as u32, 0, 0);
    }

    abi_call1!(0x8009_55F0, actor);
    // unknown: the word at +0x00 is forwarded as the sound owner argument.
    let owner = platform::read_u32(actor);
    DBaseActor::at(actor as usize).angle().set_y(((DBaseActor::at(actor as usize).angle().y() as u16) + 0x400) as i16);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x2FE,
        owner,
        sample.as_ptr() as u32,
        0
    );
}

/// Applies the downward drift and advances the key's spin angle.
///
/// # Original
/// - Ghidra: `FUN_8066CAE0` at `0x8066CAE0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066cae0_FUN_8066cae0.c`
///
/// # Arguments
/// * `actor` - live key actor; height `+0xB0`, angle `+0x104`, drift `+0x594`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the shared physics step `0x800955F0`, clamps the height to
/// `+0x594 + 0x807C8F30`, and adds `0x400` to the spin angle.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the clamp and the angle step are literal.
pub unsafe fn da_castle_boss_key_execute_state_demo_rise(actor: usize) {
    abi_call1!(0x8009_55F0, actor);
    let limit = platform::read_f32(crate::platform::rel(0x807C_8F30)) + DaCastleBossKey::at(actor as usize).unk_594();
    if limit < DBaseActor::at(actor as usize).pos().y() {
        DBaseActor::at(actor as usize).pos().set_y(limit);
    }
    DBaseActor::at(actor as usize).angle().set_z(((DBaseActor::at(actor as usize).angle().z() as u16) + 0x400) as i16);
}

/// Arms the key: resets the transform, marks the target and emits the get effect.
///
/// # Original
/// - Ghidra: `FUN_8066CB40` at `0x8066CB40` (320 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066cb40_FUN_8066cb40.c`
///
/// # Arguments
/// * `actor` - live key actor; holder `+0x5AC`, collision record `+0x148`,
///   transform `+0xE8`, latch `+0x124`, phase `+0x360`, emitter `+0x5F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the pitch, resets the collision record, writes the three scale words,
/// clears bit 3 of the flags at `+0x120`, sends a `5`-prompt notification with
/// `0x800E20A0`, sets `+0x360 = 1`, submits `Wm_ob_keyget01` through
/// `0x8016C890`, runs emitter slot `+0x18` and queues sound `0x2FF`.
///
/// # Safety
/// The holder, collision record, emitter and sound manager must be live.
///
/// # Confidence
/// medium - every constant, store and call is literal; the notification
/// arguments and the holder's class vtable role are `// inferred:` from the
/// matching `0x8066C870` sequence.
pub unsafe fn da_castle_boss_key_initialize_state_demo_catch(actor: usize) {
    DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    abi_call1!(0x8008_C380, actor + DActor::OFFSET_CC);

    DBaseActor::at(actor as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_8EDC)));
    DaCastleBossKey::at(actor as usize).set_catch_start_y(f32::from_bits(DBaseActor::at(actor as usize).pos().y().to_bits()));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8F10))));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8ED8))));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8F10))));
    DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8F10))));
    DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8F34))));
    DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8F10))));
    DBaseActor::at(actor as usize).set_flags_120(DBaseActor::at(actor as usize).flags_120() & 0xFFFF_FFF7);

    let holder = DaCastleBossKey::at(actor as usize).unk_5ac() as usize;
    // observed 0x8066CBC8: read before the virtual call.
    let score_object = platform::read_u32(0x8042_A050);
    let descriptor_ptr = actor_method0(holder, 0x6C) as usize;
    let descriptor = platform::read_u8(descriptor_ptr);

    call_f64x2_u32x4(
        0x800E_20A0,
        // observed: `lfs f1` / `lfs f2` (two f32s 4 bytes apart).
        platform::read_f32(0x8042_CC88) as f64,
        platform::read_f32(0x8042_CC8C) as f64,
        score_object,
        actor as u32,
        5,
        descriptor as i8 as u32,
    );

    DActor::at(actor as usize).set_action_state(1);

    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    copy_position_with_y_offset_8066c720(point.as_mut_ptr() as usize, actor);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807E_92B0u32), // observed: "Wm_ob_keyget01"
        0,
        point.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod0(actor + DaCastleBossKey::OFFSET_UNK_5F4, 0x18);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    let sound_object = platform::read_u32(0x8042_9D60);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound_object,
        0x2FF,
        sample.as_ptr() as u32,
        0
    );
}

/// Latches the key when it reaches the target band.
///
/// # Original
/// - Ghidra: `FUN_8066CC90` at `0x8066CC90` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066cc90_FUN_8066cc90.c`
///
/// # Arguments
/// * `actor` - live key actor; phase `+0x360`, height `+0xB0`, target height
///   `+0x59C`, drift `+0xEC`, pitch `+0x102`, latch `+0x124`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only in phase 1: runs the shared step `0x8006CDE0`/`0x800955F0`, adds 7000
/// to the pitch, and when the key is below the target and still drifting down,
/// clears `+0x124` and advances the phase to 2.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the phase gate and both comparisons are literal.
pub unsafe fn da_castle_boss_key_execute_state_demo_catch(actor: usize) {
    if (DActor::at(actor as usize).action_state() as i32) != 1 {
        return;
    }

    // observed: the export drops the `this` argument of 0x8006CDE0 and
    // 0x800955F0; `8006cde0_FUN_8006cde0.c` shows the actor is the argument.
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    DBaseActor::at(actor as usize).angle().set_y(((DBaseActor::at(actor as usize).angle().y() as u16) + 7000) as i16);

    if DBaseActor::at(actor as usize).pos().y() < DaCastleBossKey::at(actor as usize).catch_start_y()
        && DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_8F10))
    {
        DBaseActor::at(actor as usize).set_draw_enabled(false);
        DActor::at(actor as usize).set_action_state(((DActor::at(actor as usize).action_state() as i32) + 1) as u32);
    }
}

/// Runs the key's two get phases: emitter tail, timer and colour copy.
///
/// # Original
/// - Ghidra: `FUN_8066CD70` at `0x8066CD70` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066cd70_FUN_8066cd70.c`
///
/// # Arguments
/// * `actor` - live key actor; one-shot flag `+0x5F2`, emitter `+0x5F4`,
///   phase `+0x360`, timer `+0x5A8`, colour `+0xDC`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While `+0x5F2` is set, submits `Wm_ob_keyget02` through emitter slot `+0xA0`.
/// In phase 1 decrements the timer and moves to phase 2 at zero; in phase 2
/// writes one value into `+0xDC..+0xE4` through `0x8015F470` and refreshes the
/// position with [`copy_key_position_8066c6a0`].
///
/// # Safety
/// The emitter and the sound/colour helpers must be live.
///
/// # Confidence
/// high - every guard, store and call is literal; the two float constants are
/// read from `0x807C8F3C`/`0x807C8EE0`.
pub unsafe fn da_castle_boss_key_execute_state_demo_flaunt(actor: usize) {
    if DaCastleBossKey::at(actor as usize).sound_played() != 0 {
        let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
        copy_position_with_y_offset_8066c720(point.as_mut_ptr() as usize, actor);

        let emitter = actor + DaCastleBossKey::OFFSET_UNK_5F4;
        let function = ptr_at(ptr_at(emitter) + 0xA0);
        let send = crate::platform::guest_fn!(function, fn(u32, u32, u32, u32, u32, u32) -> u32);
        send(
            emitter as u32,
            crate::platform::rel(0x807E_92C0), // observed: "Wm_ob_keyget02"
            0,
            point.as_ptr() as u32,
            0,
            0,
        );
    }

    match DActor::at(actor as usize).action_state() as i32 {
        1 => {
            let timer = DaCastleBossKey::at(actor as usize).timer() - 1;
            DaCastleBossKey::at(actor as usize).set_timer(timer as i16);
            if timer < 0 {
                DBaseActor::at(actor as usize).set_draw_enabled(true);
                DActor::at(actor as usize).set_action_state((2) as u32);
            }
        }
        2 => {
            let mut value = crate::platform::GuestLocal::new( DBaseActor::at(actor as usize).scale().x().to_bits());
            call_f64x2_u32(
                0x8015_F470,
                platform::read_f32(crate::platform::rel(0x807C_8F3C)) as f64,
                platform::read_f32(crate::platform::rel(0x807C_8EE0)) as f64,
                (value.as_mut_ptr() as *mut u32) as u32,
            );
            DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(*value));
            DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(*value));
            DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(*value));
            platform::in_frame(crate::platform::rel(0x8066_C6A0u32), || copy_key_position_8066c6a0(actor));
        }
        _ => {}
    }
}

/// Per-frame "key wait": resubmits `Wm_ob_keywait`, slows the bob and plays
/// sound `0x2FE`.
///
/// # Original
/// - Ghidra: `FUN_8066c9a0` at `0x8066C9A0` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066c9a0_FUN_8066c9a0.c`
///
/// # Arguments
/// * `this` - live key actor; emitter `+0x71C`, spin `+0x102`, bob angle
///   `+0x5F0`, height `+0x5EC`, position `+0xAC`, sound owner `+0x00`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a 12-byte sample through [`copy_position_with_y_offset_8066c720`], submits `Wm_ob_keywait`
/// through emitter slot `+0xA0`, advances the spin and bob angles, rewrites the
/// height, copies the position with `0x8006A4B0` and queues sound `0x2FE`
/// through `0x80199390`.
///
/// # Safety
/// The emitter, the sound manager and the key actor must all be live.
///
/// # Confidence
/// high - the emitter call, both angle steps, the `10.0` drift and the sound id
/// are literal, and the identical idiom is already translated in
/// [`da_castle_boss_key_execute_state_demo_fall`].
pub unsafe fn da_castle_boss_key_execute_state_demo_waft(this: usize) {
    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    copy_position_with_y_offset_8066c720(sample.as_mut_ptr() as usize, this);

    let emitter = this + DaCastleBossKey::OFFSET_UNK_71C;
    let function = ptr_at(ptr_at(emitter) + 0xA0);
    let send = crate::platform::guest_fn!(function, fn(u32, u32, u32, u32, u32, u32) -> u32);
    send(emitter as u32, crate::platform::rel(0x807E_92A0), 0, sample.as_ptr() as u32, 0, 0);

    // observed: both angle readings are `lha` + `addi` + `sth`; the low halfword
    // is what the trig helpers consume.
    let spin = DBaseActor::at(this as usize).angle().y() as u16;
    DBaseActor::at(this as usize).angle().set_y((spin.wrapping_add(0x400)) as i16);

    let phase = (DaCastleBossKey::at(this as usize).waft_phase() as u16).wrapping_add(0x100);
    DaCastleBossKey::at(this as usize).set_waft_phase((phase) as i16);

    let sine = f32_of_f32(
        0x8023_7BD0,
        phase as f32 * platform::read_f32(crate::platform::rel(0x807C_8F2C)),
    );
    DBaseActor::at(this as usize).pos().set_y(DaCastleBossKey::at(this as usize).waft_base_y() - platform::read_f32(crate::platform::rel(0x807C_8ED0)) * sine);

    let mut updated = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, updated.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x2FE,
        platform::read_u32(this),
        updated.as_ptr() as u32,
        0
    );
}

/// Stores the descriptor at `+0x5AC` and forwards it through slot `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_8066c090` at `0x8066C090` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066c090_FUN_8066c090.c`
///
/// # Arguments
/// * `this` - actor with the vtable at `+0x60` and latch at `+0x5AC`.
/// * `value` - word to store.
///
/// # Returns
/// The slot's return value.
///
/// # Side effects
/// Writes `+0x5AC` and dispatches slot `+0xD4` with `0x80829808`.
///
/// # Safety
/// The `+0x60` vtable must be live.
///
/// # Confidence
/// high - the store, the recomputed `-0x67F8` descriptor and the `bctr` tail
/// are literal.
pub unsafe fn set_field_5ac_and_call_vslot_d4_8066c090(this: usize, value: u32) -> u32 {
    DaCastleBossKey::at(this as usize).set_unk_5ac(value);
    actor_method1(this, 0xD4, crate::platform::rel(0x8082_9808))
}


/// Hands the key actor to the current target when it is in the fall/wait state.
///
/// # Original
/// - Ghidra: `FUN_8066BEA0` at `0x8066BEA0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066bea0_FUN_8066bea0.c`
///
/// # Arguments
/// * `sender` - registration node; `+0x04` holds the key actor.
/// * `other` - the contacting object; `+0x04` is stored as the target word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the actor's state machine (interface `+0x394`, slot `+0x28`) reports
/// either `0x80829748` or `0x80829788`, writes `1`/`other+4` into the global
/// target at `0x80429D40+0x18` (`+0x454`/`+0x458`), forwards the pair to
/// `0x8066C090`, and plays sound `0x56`.
///
/// # Safety
/// The actor, its state interface and the global target must be live.
///
/// # Confidence
/// medium - the two state names, the global target and every store are literal;
/// the two state names are `// unknown:` by meaning.
pub unsafe fn hand_key_to_target_8066bea0(sender: usize, other: usize) {
    let actor = platform::read_u32(sender + 4) as usize;
    let target_word = platform::read_u32(other + 4);

    let handler = vmethod0(actor + 0x394, 0x28) as usize;
    if vmethod1(handler, 0x14, crate::platform::rel(0x8082_9748)) == 0 {
        let handler = vmethod0(actor + 0x394, 0x28) as usize;
        if vmethod1(handler, 0x14, crate::platform::rel(0x8082_9788)) == 0 {
            return;
        }
    }

    let target = object_method(0x8042_9D40, 0x18);
    if target != 0 {
        Rec8066bea0Target::at(target).set_unk_454(1);
        Rec8066bea0Target::at(target).set_unk_458(target_word);
        abi_call2!(crate::platform::rel(0x8066_C090), actor, target_word);
        abi_call2!(0x8005_6C70, target_word, 0x56);
    }
}

/// Releases the `0x590`-byte key-gate actor through the shared destructor.
///
/// # Original
/// - Ghidra: `FUN_8066D410` at `0x8066D410` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066d410_FUN_8066d410.c`
///
/// # Arguments
/// * `object` - actor from [`da_castle_kokoopa_demo1st_c_class_init`]; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live key-gate actor.
///
/// # Confidence
/// high - the guards and both calls are literal.
pub unsafe fn destroy_and_free_object_8066d410(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Allocates `0x970` bytes and runs the constructor at `0x8066BF80`.
///
/// # Original
/// - Ghidra: `FUN_8066be70` at `0x8066BE70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066be70_FUN_8066be70.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x970)` and, when the result is non-null, calls
/// `0x8066BF80` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x8066BF80` must accept the
/// `0x970`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn da_castle_boss_key_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x970) as usize;
    if object == 0 {

        return 0;

    }

    abi_call1!(crate::platform::rel(0x8066_BF80), object) as usize
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8066d530` at `0x8066D530` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066d530_FUN_8066d530.c`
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
/// - Ghidra: `FUN_8066d530` at `0x8066D530` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066d530_FUN_8066d530.c`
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
pub unsafe fn call_interface_slot_18_8066d530(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8066d560` at `0x8066D560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066d560_FUN_8066d560.c`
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
/// - Ghidra: `FUN_8066d560` at `0x8066D560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066d560_FUN_8066d560.c`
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
pub unsafe fn call_interface_slot_24_8066d560(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
