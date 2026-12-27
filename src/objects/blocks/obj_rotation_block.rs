//! `daEnObjRotationBlock_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80ad83a0Child, ActUnk80ad83a0ChildVtable, ActUnk80ad83a0Sub, ActUnk80ad83a0SubVtable, ActUnk80ad83a0Target};
use crate::game::layouts::{ActUnk80ad83a0};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorMultiState};
use crate::game::layouts::{DaEnObjRotationBlock};
use crate::game::layouts::{DaEnObjRotationBlockCurrent, DaEnObjRotationBlockInner};


/// Retargets the actor and re-enters the follow state.
///
/// [`find_matching_actor_80ad8790`] is called to find a player; when it returns non-zero the
/// target link is written by [`compute_target_offset_80ad8820`] and the class state switches
/// through virtual slot `+0xD4` to the name word `0x80B767C8`.
///
/// # Original
/// - Ghidra: `FUN_80ad8a60` at `0x80AD8A60` (92 bytes)
/// - Symbol: `daEnObjRotationBlock_c::executeState_SearchID()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8a60_FUN_80ad8a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor being retargeted.
///
/// # Side effects
/// Writes the target block and may change state.
///
/// # Safety
/// The class vtable and the target search must be valid.
///
/// # Confidence
/// medium - the search argument is `// inferred:` from the live register, as
/// at the identical coin entry `0x80A42BC0`; the rest of the flow is explicit.
pub unsafe fn execute_state_search_id_80ad8a60(this: usize) {
    // inferred: Ghidra prints no argument for the search, but the actor is
    // still live in r3.
    let target = crate::platform::in_frame(crate::platform::rel(0x80AD_8790u32), || find_matching_actor_80ad8790(this));
    if target != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80AD_8820u32), || compute_target_offset_80ad8820(this, target));
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B767C8),
        );
    }
}


/// Deleting-destructor copy of the `0x640`-byte ben actor.
///
/// # Original
/// - Ghidra: `FUN_80ad8e90` at `0x80AD8E90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8e90_FUN_80ad8e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy; may be null.
/// - `flags` - when positive the storage is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base destructor and, for `flags > 0`, frees the object.
///
/// # Safety
/// `this` must be null or a live ben actor.
///
/// # Confidence
/// high - identical statement sequence to [`s_f_state_virtual_id_da_en_op_destruct`].
pub unsafe fn destroy_state_id_80ad8e90(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(EN80_FN_8015F800, this as u32, 0);
        if flags > 0 {
            call1(EN80_FN_802B9280, this as u32);
        }
    }
    this
}

/// First 48-byte forwarder in front of the ben constructor.
///
/// # Original
/// - Ghidra: `FUN_80ad8fb0` at `0x80AD8FB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8fb0_FUN_80ad8fb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the hidden `r12` this-adjust is not
/// modelled.
pub unsafe fn call_interface_slot_18_80ad8fb0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the ben forwarder.
///
/// # Original
/// - Ghidra: `FUN_80ad8fe0` at `0x80AD8FE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8fe0_FUN_80ad8fe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`call_interface_slot_18_80ad8fb0`].
pub unsafe fn call_interface_slot_24_80ad8fe0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Main per-frame step of the `0x4C30` instance.
///
/// Observed order: decrement the `+0x6F0` countdown, run the follow-target
/// position step when `+0x6FC` is set, step the `+0x394` sub-object through
/// virtual slot `+0x10`, emit the `0x800E41C0` input request once the
/// countdown reaches 1, commit the `+0x534` holder, run the base frame step,
/// copy the angle word `+0x6F6` into `+0x6F4` while a target is latched, run
/// [`place_rotation_model_80ad8720`], and finally sets the actor mode to `0` through
/// `0x80064F50` when the child of `+0x394` still answers non-zero to the name
/// `0x80B767C8`.
///
/// # Original
/// - Ghidra: `FUN_80ad83a0` at `0x80AD83A0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad83a0_FUN_80ad83a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x4C30` instance; sub-object `+0x394`, holder `+0x534`,
///   countdown `+0x6F0`, angle words `+0x6F4`/`+0x6F6`, mask `+0x6F8`,
///   target `+0x6FC`.
///
/// # Returns
/// Always `1` (the frame-step convention used by this actor family).
///
/// # Side effects
/// One countdown, one optional target step, one conditional input request,
/// one holder commit, one base step, one angle copy and one placement call.
///
/// # Safety
/// The `+0x394` vtable, the `+0x60` class vtable and the mask pair must be
/// valid; `0x80AD8900` is called by address.
///
/// # Confidence
/// medium - the flow, the offsets and the mask use are literal; the two
/// virtual slots and `0x80AD8900`'s identity are `// inferred:`.
pub unsafe fn update_rotation_block_80ad83a0(this: usize) -> u32 {
    if DaEnObjRotationBlock::at(this).countdown() != 0 {
        let left = DaEnObjRotationBlock::at(this).countdown().wrapping_sub(1);
        DaEnObjRotationBlock::at(this).set_countdown(left);
    }

    if DaEnObjRotationBlock::at(this).target_id() != 0 {
        call1(crate::platform::rel(EN80_FN_80AD8900), this as u32);
    }

    let sub = (this + DActorMultiState::OFFSET_STATE_MGR) as u32;
    let sub_vtable = ActUnk80ad83a0Sub::at(sub as usize).unk_0() as usize;
    call1(ActUnk80ad83a0SubVtable::at(sub_vtable).unk_10() as usize, sub);

    if DaEnObjRotationBlock::at(this).countdown() == 1 {
        call7_u32(
            EN80_FN_800E41C0,
            platform::read_u32(EN80_DAT_8042A078),
            (DaEnObjRotationBlock::at(this).mask() & 0xFF) as u32,
            0,
            0,
            0,
            0,
            0,
        );
    }

    call1(EN80_FN_8007FDA0, (this + 0x534) as u32);
    call1(EN80_FN_800217B0, this as u32);

    if DaEnObjRotationBlock::at(this).target_id() != 0 {
        DaEnObjRotationBlock::at(this).set_target_angle(DaEnObjRotationBlock::at(this).cached_target_angle());
    }

    platform::in_frame(crate::platform::rel(0x80AD_8720u32), || place_rotation_model_80ad8720(this));

    let sub = (this + DActorMultiState::OFFSET_STATE_MGR) as u32;
    let sub_vtable = ActUnk80ad83a0Sub::at(sub as usize).unk_0() as usize;
    let child = call1(ActUnk80ad83a0SubVtable::at(sub_vtable).unk_28() as usize, sub) as usize;
    let child_vtable = ActUnk80ad83a0Child::at(child).unk_0() as usize;
    let answer = call2(
        ActUnk80ad83a0ChildVtable::at(child_vtable).unk_14() as usize,
        child as u32,
        crate::platform::rel(EN80_NAME_80B767C8),
    );
    if answer != 0 {
        call2(EN80_FN_80064F50, this as u32, 0);
    }
    1
}

/// Places the `+0x698` matrix block below the actor position.
///
/// The export calls the three-double helper `0x800146B0` with
/// `(x - 8.0, -(16.0 + y), z)` and then the rotation helper `0x800146F0` with
/// the model scale `+0xDC` and the negated pitch at `+0x104`.
///
/// # Original
/// - Ghidra: `FUN_80ad8720` at `0x80AD8720` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8720_FUN_80ad8720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor with position `+0xAC/+0xB0/+0xB4`, scale `+0xDC`,
///   pitch `+0x104` and matrix block `+0x698`.
///
/// # Side effects
/// Writes the `+0x698` block through the two engine helpers.
///
/// # Safety
/// The matrix block must be writable.
///
/// # Confidence
/// high - both call shapes, both offsets and both constants (`8.0f`, `16.0f`)
/// are literal.
pub unsafe fn place_rotation_model_80ad8720(this: usize) {
    call4_f64x3(
        EN80_FN_800146B0,
        (DBaseActor::at(this).pos().x() - read_f32(crate::platform::rel(EN80_DAT_80B309F0))) as f64,
        -(read_f32(crate::platform::rel(EN80_DAT_80B309F8)) + DBaseActor::at(this).pos().y()) as f64,
        DBaseActor::at(this).pos().z() as f64,
        (this + 0x698) as u32,
    );
    let pitch = -((ActUnk80ad83a0::at(this).unk_104()) as i16 as i32);
    call3_f64(
        EN80_FN_800146F0,
        DBaseActor::at(this).scale().x() as f64,
        (this + 0x698) as u32,
        pitch as u32,
    );
}

/// Finds the scene actor whose player byte matches `+0x708`.
///
/// Class `0x1A3` is walked first and compared through `+0x39C`; only when that
/// list is exhausted is class `0x1A4` walked and compared through `+0x3E2`.
///
/// # Original
/// - Ghidra: `FUN_80ad8790` at `0x80AD8790` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8790_FUN_80ad8790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor whose `+0x708` byte identifies the wanted player.
///
/// # Returns
/// The matching actor, or `0` when neither class contains it.
///
/// # Side effects
/// None beyond the iterator calls.
///
/// # Safety
/// `0x80162D50` must be the actor iterator of the running scene.
///
/// # Confidence
/// medium - the export declares the argument but the only call site prints no
/// argument; the actor is still live in `r3` there, as with the identical coin
/// helper `0x80A42810`.
pub unsafe fn find_matching_actor_80ad8790(this: usize) -> usize {
    let mut current = 0u32;
    loop {
        current = call2(EN80_FN_80162D50, 0x1A3, current);
        if current == 0 {
            let mut inner = 0u32;
            loop {
                inner = call2(EN80_FN_80162D50, 0x1A4, inner);
                if inner == 0 {
                    return 0;
                }
                if DaEnObjRotationBlock::at(this).wanted_player()
                    == DaEnObjRotationBlockInner::at(inner as usize).unk_3e2()
                {
                    return inner as usize;
                }
            }
        }
        if DaEnObjRotationBlock::at(this).wanted_player() == DaEnObjRotationBlockCurrent::at(current as usize).unk_39c() {
            return current as usize;
        }
    }
}

/// Computes the offset, distance and yaw from the actor to a target.
///
/// `0x8006CED0` writes the actor's current world x/z into the local pair. The
/// difference to the target's `+0xAC/+0xB0` is then stored as follows:
/// `0x802BE470` gives the distance at `+0x700`; `0x80237ED0` gives the yaw
/// from `(-dz, -dx)` at `+0x706`; the target's own angle from `0x807073D0` is
/// subtracted from `+0x706` and from the actor's `+0x104` to fill `+0x704`;
/// the target's `+0x104` is copied into `+0x6F4`.
///
/// # Original
/// - Ghidra: `FUN_80ad8820` at `0x80AD8820` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8820_FUN_80ad8820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - following actor.
/// - `target` - tracked actor; its first word is latched at `+0x6FC`.
///
/// # Side effects
/// Writes `+0x6FC`, `+0x700`, `+0x706`, `+0x704` and `+0x6F4`.
///
/// # Safety
/// Both actors must be live and the two-float output buffer writable.
///
/// # Confidence
/// medium - every offset and store is literal; the roles of `0x802BE470`,
/// `0x80237ED0` and `0x807073D0` are `// inferred:` from their shapes, as in
/// the identical coin step `0x80A428B0`.
pub unsafe fn compute_target_offset_80ad8820(this: usize, target: usize) {
    DaEnObjRotationBlock::at(this).set_target_id(ActUnk80ad83a0Target::at(target).unk_0());

    let target_x = DBaseActor::at(target).pos().x();
    let target_z = DBaseActor::at(target).pos().y();

    // observed 0x8006CED0: it stores three floats at `+0/+4/+8`, and the call sites
    // put the target triple 12 bytes past the destination.
    let mut world = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(EN80_FN_8006CED0, world.as_mut_ptr() as u32, this as u32);

    let dz = target_z - world[1];
    let dx = target_x - world[0];

    let distance = call1_f64_ret_f32(EN80_FN_802BE470, (dx * dx + dz * dz) as f64);
    DaEnObjRotationBlock::at(this).set_radius(distance);

    // observed: the first argument is -dz and the second is -dx.
    let yaw = call2_f64_f64(EN80_FN_80237ED0, -(dz as f64), -(dx as f64)) as u16;
    DaEnObjRotationBlock::at(this).set_phase_offset((yaw) as i16);

    let first = call1(crate::platform::rel(EN80_FN_807073D0), target as u32) as u16;
    let corrected = (DaEnObjRotationBlock::at(this).phase_offset() as u16).wrapping_sub(first);
    DaEnObjRotationBlock::at(this).set_phase_offset((corrected) as i16);

    let second = call1(crate::platform::rel(EN80_FN_807073D0), target as u32) as u16;
    let pitch = (DBaseActor::at(this).angle().z() as u16).wrapping_sub(second);
    DaEnObjRotationBlock::at(this).set_heading_offset((pitch) as i16);

    DaEnObjRotationBlock::at(this).set_target_angle(DBaseActor::at(target).angle().z() as u16);
}

// --- 125a. `0x80AD8900` orbit offset around a resolved sub-actor -------------

/// Places the actor on an orbit around the sub-actor named by `+0x6FC`.
///
/// The sub-actor's heading is cached in `+0x6F6`, the actor's own heading
/// follows it by `+0x704`, and the orbit angle is the same heading plus
/// `+0x706`. The orbit point is `sub_actor.pos + +0x700 * (cos, sin)`, z copied
/// straight from the sub-actor, then the `+0xD0..+0xD8` pivot bias is removed
/// and the per-axis `+0x618..+0x620` bias added.
///
/// # Original
/// - Ghidra: `FUN_80ad8900` at `0x80AD8900` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad8900_FUN_80ad8900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the orbiting actor; `+0x6FC` the sub-actor id, `+0x700` the orbit
///   radius, `+0x704` the heading delta, `+0x706` the orbit phase delta.
///
/// # Side effects
/// Writes `+0x6F6`, `+0x104` and the position `+0xAC/0x0B0/0x0B4`; calls the
/// id resolver `0x80162D00` and the two trig helpers.
///
/// # Safety
/// The id resolver may return `0`, which the retail body dereferences without a
/// test, so the sub-actor must be live.
///
/// # Confidence
/// high - the three bias chains and both `qr3` u16 widenings are literal in the
/// export; the two trig calls are `0x80237C40` (x) and `0x80237BD0` (y).
pub unsafe fn update_orbit_position_80ad8900(this: usize) {
    let sub = call1(W141_FN_80162D00, DaEnObjRotationBlock::at(this).target_id()) as usize;
    let sub_x = DBaseActor::at(sub).pos().x();
    let sub_y = DBaseActor::at(sub).pos().y();
    let base = DBaseActor::at(sub).angle().z();

    DaEnObjRotationBlock::at(this).set_cached_target_angle(base as u16);
    DBaseActor::at(this).angle().set_z((base.wrapping_add(DaEnObjRotationBlock::at(this).heading_offset()) as u16) as i16);

    let phase = base.wrapping_add(DaEnObjRotationBlock::at(this).phase_offset());
    let angle = (phase as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B309FC));
    let cos = w141_cos16(angle);
    let x = sub_x + DaEnObjRotationBlock::at(this).radius() * cos;
    let sin = w141_sin16(angle);
    let y = sub_y + DaEnObjRotationBlock::at(this).radius() * sin;
    let own_z = DBaseActor::at(this).pos().z();

    DBaseActor::at(this).pos().set_x((x - DBaseActor::at(this).center_offset().x()) + DaEnObjRotationBlock::at(this).orbit_bias().x());
    ActUnk80ad83a0::at(this).set_unk_b0((y - DBaseActor::at(this).center_offset().y()) + DaEnObjRotationBlock::at(this).orbit_bias().y());
    ActUnk80ad83a0::at(this).set_unk_b4((own_z - DBaseActor::at(this).center_offset().z()) + DaEnObjRotationBlock::at(this).orbit_bias().z());
}
