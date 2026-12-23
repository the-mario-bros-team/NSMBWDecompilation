//! `daBoomerang_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaBoomerang};

/// f32 scale written to x, y and z while the timer is idle (da_boomerang_execute_state_wait).
const IDLE_SCALE: usize = 0x807C_8A28;
/// f32 subtracted from speed.y each frame (da_boomerang_execute_state_go).
const FALL_STEP: usize = 0x807C_8A9C;
/// f32 floor for speed.y in da_boomerang_execute_state_go.
const FALL_SPEED_MIN: usize = 0x807C_8AA0;
/// Final class vtable installed by da_boomerang_c_class_init.
const BOOMERANG_VTABLE: usize = 0x807E_6698;

/// Advances the actor's velocity and retires it when the watched player is
/// gone.
///
/// # Original
/// - Ghidra: `FUN_806599D0` at `0x806599D0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806599d0_FUN_806599d0.c`
///
/// # Arguments
/// * `actor` - actor; timer at `+0x434`, velocity at `+0xDC`, target at
///   `+0x470`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, calls `0x80162D00`, the `+0x394` interface
/// (`+0x28`, `+0x18`, `+0x1C`) and `0x80162510`.
///
/// # Safety
/// `actor` must be live and the player table at `0x80429C94` initialised.
///
/// # Confidence
/// medium - the timer, the velocity seeds and the interface slots are literal;
/// the `0x80358004` record and the `+0x410` gate are `// inferred:`.
pub unsafe fn da_boomerang_execute_state_wait(actor: usize) {
    let boom = DaBoomerang::at(actor);
    if boom.timer() < 1 {
        let seed = platform::read_u32(crate::platform::rel(IDLE_SCALE));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(seed));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(seed));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(seed));
    } else {
        boom.set_timer(boom.timer() - 1);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + boom.scale_step_x());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() + boom.scale_step_y());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() + boom.scale_step_z());
    }

    let player = abi_call1!(0x8016_2D00, boom.target_handle()) as usize;
    let player_act = DActor::at(player as usize);
    if player != 0 && !player_act.unk_390() {
        let record = vmethod0(player + STATE_MGR, 0x28) as usize;
        let result = vmethod1(record, 0x14, 0x8035_8004);
        if result == 0 {
            if boom.unk_410() == 0 {
                return;
            }
            vmethod1(actor + STATE_MGR, 0x18, crate::platform::rel(0x8082_8B60));
            vmethod0(actor + STATE_MGR, 0x1C);
            return;
        }
    }

    abi_call1!(0x8016_2510, actor);
}

/// Rotates the actor, feeds its fall speed and emits the `0x1EC` sound while
/// the countdown at `+0x424`/`+0x420` runs.
///
/// # Original
/// - Ghidra: `FUN_80659B60` at `0x80659B60` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659b60_FUN_80659b60.c`
///
/// # Arguments
/// * `actor` - actor; heading at `+0x100`, fall speed `+0xEC`, slot byte
///   `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x100`, `+0xE8`, `+0xEC`, `+0x424` and `+0x420`; dispatches
/// `0x80828BA0` and plays cue `0x1EC` through `0x80198660`.
///
/// # Safety
/// `actor` must be live; the two tables at `0x807C89E8`/`0x807C89F0` must be
/// initialised.
///
/// # Confidence
/// medium - the arithmetic, the tables and the cue are literal; the two
/// countdown roles are `// inferred:` from the neighbouring handlers.
pub unsafe fn da_boomerang_execute_state_go(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let boom = DaBoomerang::at(actor);
    body.angle().set_x(((body.angle().x() as u16).wrapping_add(0x800)) as i16);

    let floor = platform::read_f32(crate::platform::rel(FALL_SPEED_MIN));
    if boom.unk_424() < 1 {
        let speed = body.speed().y() - platform::read_f32(crate::platform::rel(FALL_STEP));
        body.speed().set_y(if speed < floor { floor } else { speed });
    } else {
        boom.set_unk_424(boom.unk_424() - 1);
    }

    let limit = platform::read_f32(crate::platform::rel(0x807C_8A34));
    if boom.unk_420() < 1 {
        let slot = act.facing() as usize;
        let current = body.speed().x();
        let factor = crate::game::layouts::AgTbl807c89e8::at(crate::platform::rel(0x807C_89E8)).item_0_f32((slot) as usize);
        let step = crate::game::layouts::AgTbl807c89f0::at(crate::platform::rel(0x807C_89F0)).item_0_f32(((slot ^ 1)) as usize);
        body.speed().set_x(current + step);
        if (current + step) * factor < limit {
            vmethod1(actor + STATE_MGR, 0x18, crate::platform::rel(0x8082_8BA0));
            return;
        }
    } else {
        boom.set_unk_420(boom.unk_420() - 1);
    }

    abi_call1!(0x8006_CD40, actor);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1EC,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );
}

/// Moves the actor along the normalized `+0x440` - position vector and retires
/// it when `+0x434` reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80659D30` at `0x80659D30` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659d30_FUN_80659d30.c`
///
/// # Arguments
/// * `actor` - actor; target at `+0x440`, speed `+0x10C`, heading `+0x100`,
///   timer `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80170980` (normalize), `0x8006A4B0`, `0x80198660`
/// (cue `0x1EC`) and `0x80162510`; writes the position and the `+0xDC..+0xE4`
/// velocity triple.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// medium - every read, store and call is literal; the vector/timer roles are
/// `// inferred:` from the paired handler [`da_boomerang_execute_state_return`].
pub unsafe fn da_boomerang_execute_state_vanish(actor: usize) {
    let body = DBaseActor::at(actor);
    let boom = DaBoomerang::at(actor);
    let mut delta = crate::platform::GuestLocal::new( [
        boom.target_x() - crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        boom.target_y() - crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        boom.target_z() - crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
    ]);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(boom.spin_step())) as i16);
    // unknown: 0x80170980 normalizes a three-float vector in place.
    abi_call1!(0x8017_0980, delta.as_mut_ptr() as u32);

    let speed = crate::game::layouts::DBaseActor::at(actor as usize).forward_speed();
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + speed * delta[0]);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + speed * delta[1]);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(crate::game::layouts::DBaseActor::at(actor as usize).pos().z() + speed * delta[2]);

    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1EC,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );

    let frames = boom.timer() - 1;
    boom.set_timer(frames);
    if frames < 1 {
        abi_call1!(0x8016_2510, actor);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - boom.scale_step_x());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() - boom.scale_step_y());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() - boom.scale_step_z());
    }
}

/// Tilts the actor back towards the per-slot limit and snaps onto a nearby
/// player's position.
///
/// # Original
/// - Ghidra: `FUN_80659EA0` at `0x80659EA0` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659ea0_FUN_80659ea0.c`
///
/// # Arguments
/// * `actor` - actor; slot byte `+0x348`, tilt `+0xE8`, heading `+0x100`,
///   timer `+0x438`, target `+0x470`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40`, `0x8006A4B0`, `0x80198660` (cue `0x1EC`),
/// `0x80162D00` and dispatches `0x80828BE0`/`0x80828C20`.
///
/// # Safety
/// `actor` must be live; the player returned by `0x80162D00` must be valid
/// when non-null.
///
/// # Confidence
/// medium - every guard and store is literal; the tilt clamp and the capture
/// distance are `// inferred:` from the C arithmetic.
pub unsafe fn da_boomerang_execute_state_return(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let boom = DaBoomerang::at(actor);
    // observed: both tables are indexed with `slot ^ 1` in this body.
    let index = (act.facing() ^ 1) as usize;
    let factor = platform::read_f32(crate::platform::rel(0x807C_89F0) + index * 4);
    let limit = platform::read_f32(crate::platform::rel(0x807C_89E8) + index * 4);
    let current = body.speed().x() + factor;
    body.speed().set_x(current);
    body.angle().set_x(((body.angle().x() as u16).wrapping_add(boom.spin_step())) as i16);
    if limit.abs() <= current.abs() {
        body.speed().set_x(limit);
    }

    abi_call1!(0x8006_CD40, actor);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1EC,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );

    let frames = boom.unk_438() - 1;
    boom.set_unk_438(frames);
    if frames == 0 {
        vmethod1(actor + STATE_MGR, 0x18, crate::platform::rel(0x8082_8BE0));
        return;
    }

    let player = abi_call1!(0x8016_2D00, boom.target_handle()) as usize;
    let player_body = DBaseActor::at(player as usize);
    let player_act = DActor::at(player as usize);
    if player != 0
        && player_act.unk_36c() == 0
        && !player_act.unk_390()
    {
        let record_object = vmethod0(player + STATE_MGR, 0x28) as usize;
        let result = vmethod1(record_object, 0x14, 0x8035_8004);
        if result == 0
            && (player_body.pos().x() - body.pos().x()).abs()
                < platform::read_f32(crate::platform::rel(0x807C_8AA4))
        {
            let height = player_body.pos().y();
            boom.set_target_x(player_body.pos().x());
            boom.set_target_y(player_body.pos().y());
            boom.set_target_z(player_body.pos().z());
            boom.set_target_y(height + platform::read_f32(crate::platform::rel(0x807C_8AA8)));
            vmethod1(actor + STATE_MGR, 0x18, crate::platform::rel(0x8082_8C20));
        }
    }
}

/// Speeds up the actor's spin and decelerates `+0x43C` down to `0x700`.
///
/// # Original
/// - Ghidra: `FUN_8065A0E0` at `0x8065A0E0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065a0e0_FUN_8065a0e0.c`
///
/// # Arguments
/// * `actor` - actor; spin step at `+0x43C`, heading at `+0x100`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x43C` and `+0x100`, calls `0x8006CD90`, `0x8006CDE0`,
/// `0x8006CD40`, `0x8006A4B0` and plays cue `0x1EC` through `0x80198660`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - the clamp, the two stores and every call are literal.
pub unsafe fn da_boomerang_execute_state_fall(actor: usize) {
    let body = DBaseActor::at(actor);
    let boom = DaBoomerang::at(actor);
    let step = boom.spin_step() as i16;
    let next = step.wrapping_sub(2);
    boom.set_spin_step(next as u16);
    if next < 0x700 {
        boom.set_spin_step(0x700);
    }
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(boom.spin_step())) as i16);

    abi_call1!(0x8006_CD90, actor);
    // observed: the export drops the `this` argument of 0x8006CDE0.
    platform::call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    abi_call1!(0x8006_CD40, actor);

    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1EC,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );
}


/// Allocates and builds the `0x478`-byte actor with the `0x807E6698` vtable.
///
/// # Original
/// - Ghidra: `FUN_80659460` at `0x80659460` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659460_FUN_80659460.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Calls `0x801628C0` (allocate `0x478`), `0x80066FC0` (base constructor),
/// `0x80069020` and `0x8016A2F0`; installs the intermediate vtable
/// `0x803017D0` and then the final `0x807E6698`.
///
/// # Safety
/// The allocator and the base-constructor helpers must be initialised.
///
/// # Confidence
/// high - the allocation size, both vtable words and every zero store are
/// literal; the class identity stays `// unknown:`.
pub unsafe fn da_boomerang_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x478) as usize;
    let object_boom = DaBoomerang::at(object as usize);
    if object == 0 {
        return 0;
    }

    // observed: the export drops the `this` argument of 0x80066FC0.
    abi_call1!(0x8006_6FC0, object);
    platform::write_u32(object + VPTR, 0x8030_17D0);
    abi_call1!(0x8006_9020, object_boom.unk_3d0_addr() as usize);
    object_boom.set_unk_3ec(0);
    object_boom.set_unk_3f4(0);
    platform::write_u32(object + VPTR, crate::platform::rel(BOOMERANG_VTABLE as u32));
    object_boom.set_unk_400(0);
    abi_call1!(0x8016_A2F0, object_boom.model_addr() as usize);
    object_boom.set_unk_410(0);
    object_boom.set_target_handle(0);
    object
}

/// Rebuilds the actor matrix from the position halfwords and three constant
/// transforms, then copies it to the `+0x404` model.
///
/// # Original
/// - Ghidra: `FUN_80659730` at `0x80659730` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659730_FUN_80659730.c`
///
/// # Arguments
/// * `actor` - actor whose position is at `+0xAC`, angles at `+0x100` and
///   matrix at `+0x7C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064AF0`, `0x801C0BD0`, `0x8016EDD0`, `0x801C0540`,
/// `0x8016ECB0`, `0x8016EEF0`, `0x8016A170`, `0x8016A150` and `0x8016A1A0`.
///
/// # Safety
/// `actor` must be live with the `+0x404` model constructed.
///
/// # Confidence
/// medium - every call and constant is literal; the six `0x807C8A..` floats
/// are copied as raw words and their roles are `// unknown:`.
pub unsafe fn boomerang_rebuild_model_matrix_80659730(actor: usize) {
    let body = DBaseActor::at(actor);
    let boom = DaBoomerang::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    // unknown: 0x80064AF0 snaps the position/angle pair; `1` is its mode.
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        body.matrix_addr(),
    );

    let mut pitch = crate::platform::GuestLocal::new( [angles[1], 0u16]);
    abi_call2!(0x8016_EDD0, body.matrix_addr() as usize, pitch.as_ptr() as u32);

    let mut offset = crate::platform::GuestLocal::new( [0f32; 12]);
    call_f32x3_u32(
        PSMTX_TRANS,
        platform::read_f32(crate::platform::rel(0x807C_8A48)),
        platform::read_f32(crate::platform::rel(0x807C_8A4C)),
        platform::read_f32(crate::platform::rel(0x807C_8A34)),
        offset.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        body.matrix_addr() as usize,
        offset.as_mut_ptr() as u32,
        body.matrix_addr() as usize
    );

    let mut yaw = crate::platform::GuestLocal::new( [angles[0], 0u16]);
    abi_call2!(0x8016_ECB0, body.matrix_addr() as usize, yaw.as_ptr() as u32);

    let mut scale = crate::platform::GuestLocal::new( [0f32; 12]);
    call_f32x3_u32(
        PSMTX_TRANS,
        platform::read_f32(crate::platform::rel(0x807C_8A38)),
        platform::read_f32(crate::platform::rel(0x807C_8A50)),
        platform::read_f32(crate::platform::rel(0x807C_8A34)),
        scale.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        body.matrix_addr() as usize,
        scale.as_mut_ptr() as u32,
        body.matrix_addr() as usize
    );

    let mut roll = crate::platform::GuestLocal::new( [angles[2], 0u16]);
    abi_call2!(0x8016_EEF0, body.matrix_addr() as usize, roll.as_ptr() as u32);

    abi_call2!(0x8016_A170, boom.model_addr() as usize, body.matrix_addr() as usize);
    abi_call2!(0x8016_A150, boom.model_addr() as usize, body.scale().addr as usize);
    abi_call2!(0x8016_A1A0, boom.model_addr() as usize, 0);
}

/// Tests the actor position against the `0x807C8A58` volume.
///
/// # Original
/// - Ghidra: `FUN_806598C0` at `0x806598C0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806598c0_FUN_806598c0.c`
///
/// # Arguments
/// * `actor` - actor whose `+0xAC` position and `+0x349` byte are tested.
///
/// # Returns
/// `1` when `0x800B56E0` reports a hit, otherwise `0`.
///
/// # Side effects
/// Fills a four-word record from `0x807C8A68`/`0x807C8A6C` and calls
/// `0x800B56E0`.
///
/// # Safety
/// `actor` must be live; the volume at `0x807C8A58` must be initialised.
///
/// # Confidence
/// medium - the record, the mask and the sign fold `(-u | u) >> 31` are
/// literal; the volume role and the flag byte are `// inferred:`.
pub unsafe fn boomerang_is_position_screen_culled_806598c0(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let word = platform::read_u32(crate::platform::rel(0x807C_8A68));
    let other = platform::read_u32(crate::platform::rel(0x807C_8A6C));
    let mut record = crate::platform::GuestLocal::new( [word, word, other, other]);
    let result = abi_call4!(
        0x800B_56E0,
        body.pos().addr as usize,
        crate::platform::rel(0x807C_8A58u32),
        record.as_mut_ptr() as u32,
        act.unk_349() as u32
    );
    (result.wrapping_neg() | result) >> 0x1F
}

/// Releases one heap object through the two-step base destructor.
///
/// # Original
/// - Ghidra: `FUN_8065a6f0` at `0x8065A6F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065a6f0_FUN_8065a6f0.c`
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `free` - positive when the storage must also be released.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// `0x8015F800(object, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live object of this family.
///
/// # Confidence
/// high - byte-for-byte the same guard and calls as [`destroy_80655da0`].
pub unsafe fn release_object_and_free_8065a6f0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8065a810` at `0x8065A810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065a810_FUN_8065a810.c`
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
/// - Ghidra: `FUN_8065a810` at `0x8065A810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065a810_FUN_8065a810.c`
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
pub unsafe fn s_f_state_id_da_boomerang_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8065a840` at `0x8065A840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065a840_FUN_8065a840.c`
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
/// - Ghidra: `FUN_8065a840` at `0x8065A840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065a840_FUN_8065a840.c`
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
pub unsafe fn s_f_state_id_da_boomerang_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
