//! `daEnGuraRock_c`: 11 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgListNode, DActor, DBaseActor, DaEnGuraRock};

/// Module data at `0x80B2_D904`.
const F32_80B2D904: usize = 0x80B2_D904;


/// Corrects the lift attitude toward the sampled neighbour offset.
///
/// Observed order: get the weighted lateral error from `0x80A6C9A0`, clamp it
/// to `[-0x40, 0x40]`, add the accumulated turn bias at `+0x486` and clamp the
/// result to `[-0x60, 0x60]`, then add it to the roll at `+0x104`. At
/// `|roll| >= 0x2A00` the roll is clamped and the `Fall` state object
/// `0x80B72850` is entered through vtable slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80a6cf40` at `0x80A6CF40` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6cf40_FUN_80a6cf40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor in the `Wait` state.
///
/// # Side effects
/// Writes `+0x104` and `+0x486`; may switch to the `Fall` state.
///
/// # Safety
/// The actor and the `+0x394` state controller vtable must be valid.
///
/// # Confidence
/// medium - the body is explicit, but Ghidra prints `0x80A6C9A0` without its
/// receiver and that callee is not translated in this lane.
pub unsafe fn da_en_gura_rock_execute_state_wait(actor: usize) {
    let gura_rock = DaEnGuraRock::at(actor);
    // inferred: Ghidra drops the receiver; the only actor in scope is `actor`.
    let mut bias = call1(crate::platform::rel(0x80A6_C9A0), actor as u32) as i32;
    if bias < -0x40 {
        bias = -0x40;
    } else if bias > 0x40 {
        bias = 0x40;
    }

    let mut turn = (gura_rock.unk_486() as i8 as i32) + bias;
    if turn < -0x60 {
        turn = -0x60;
    } else if turn > 0x60 {
        turn = 0x60;
    }

    // observed: the sum is stored through a 16-bit variable before the range
    // test, so the wrap is part of the original behaviour.
    let mut roll = crate::game::layouts::DBaseActor::at(actor as usize).angle().z().wrapping_add(turn as i16) as i32;
    if roll <= -0x2A00 {
        roll = -0x2A00;
        let vtable = platform::read_u32(actor + STATE_MGR) as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (actor + STATE_MGR) as u32,
            crate::platform::rel(STATE_GURA_ROCK_FALL) as u32,
        );
    } else if roll > 0x29FF {
        roll = 0x2A00;
        let vtable = platform::read_u32(actor + STATE_MGR) as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (actor + STATE_MGR) as u32,
            crate::platform::rel(STATE_GURA_ROCK_FALL) as u32,
        );
    }

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((roll as u16) as i16);
    gura_rock.set_unk_486(turn as u8);
}

/// Per-frame `Wait` step: base updates and the ground-to-`Still` transition.
///
/// Observed: `0x8006CDE0(this)`, then `0x8006CD40(this)`, then, when the
/// world Y at `+0xB0` is at or below the rest height `+0x480`, enter the
/// `Still` state object `0x80B72890` through the `+0x394` controller.
///
/// # Original
/// - Ghidra: `FUN_80a6d050` at `0x80A6D050` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d050_FUN_80a6d050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor in `Wait`.
///
/// # Side effects
/// Runs two base updates and may switch to `Still`.
///
/// # Safety
/// The actor and its state-controller vtable must be valid.
///
/// # Confidence
/// medium - the stores and transition are explicit; the receiver of the first
/// base update is inferred because Ghidra prints it with no argument.
pub unsafe fn da_en_gura_rock_execute_state_fall(actor: usize) {
    let gura_rock = DaEnGuraRock::at(actor);
    // inferred: the base update still receives the actor in r3.
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= gura_rock.unk_480() {
        let vtable = platform::read_u32(actor + STATE_MGR) as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (actor + STATE_MGR) as u32,
            crate::platform::rel(STATE_GURA_ROCK_STILL) as u32,
        );
    }
}


/// Registers the three `daEnGuraRock_c` states.
///
/// Visible names: `Wait`, `Fall`, `Still`. All three share vtable
/// `0x80B4A65C` and callback [`CB_GURA_ROCK`].
///
/// # Original
/// - Ghidra: `FUN_80a6d180` at `0x80A6D180` (636 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d180_FUN_80a6d180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates three `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; all three parameter blocks must be readable.
///
/// # Confidence
/// high - three complete `StateID_*` strings.
pub unsafe fn register_gura_rock_states() {
    register_state(
        crate::platform::rel(0x80B7_2800),
        crate::platform::rel(0x80B7_2810),
        crate::platform::rel(0x80B4_A5FC),
        crate::platform::rel(0x80B4_A65C),
        crate::platform::rel(0x80B4_A590),
        crate::platform::rel(CB_GURA_ROCK),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2840),
        crate::platform::rel(0x80B7_2850),
        crate::platform::rel(0x80B4_A61C),
        crate::platform::rel(0x80B4_A65C),
        crate::platform::rel(0x80B4_A5B4),
        crate::platform::rel(CB_GURA_ROCK),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2880),
        crate::platform::rel(0x80B7_2890),
        crate::platform::rel(0x80B4_A63C),
        crate::platform::rel(0x80B4_A65C),
        crate::platform::rel(0x80B4_A5D8),
        crate::platform::rel(CB_GURA_ROCK),
        None,
    );
}

/// Allocates and constructs one `daEnGuraRock_c` actor (size `0x488`).
///
/// The class vtable is `0x80B4A4B0`. The constructor initialises the embedded
/// model holder at `+0x3D4`, clears the model handle at `+0x3F0`, constructs
/// the two animation holders at `+0x3F4`/`+0x400`, and initialises the
/// auxiliary sub-object at `+0x40C`.
///
/// # Original
/// - Ghidra: `FUN_80a6c840` at `0x80A6C840` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c840_FUN_80a6c840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the allocation size and class vtable are constants.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x488` bytes and writes the class vtable plus the embedded
/// holders.
///
/// # Safety
/// The allocator and the sub-object constructors must be callable.
///
/// # Confidence
/// high - allocation size, vtable and every sub-object call are explicit.
pub unsafe fn da_en_gura_rock_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x488) as usize;
    let gura_rock = DaEnGuraRock::at(base as usize);
    if base != 0 {
        call1(D_ACTOR_STATE_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(VTABLE_GURA_ROCK));
        call1(D_HEAP_ALLOCATOR_CT, gura_rock.unk_3d4_addr());
        gura_rock.set_unk_3f0(0);
        call1(SMDL_CT, gura_rock.unk_3f4_addr());
        call1(SMDL_CT, gura_rock.unk_400_addr());
        call1(FN_800DB130, gura_rock.unk_40c_addr());
    }
    base
}

/// Builds the `lift_guraIwa` model and its two animation holders.
///
/// Observed assets: archive `g3d/lift_guraIwa.brres`, model `lift_guraIwa`,
/// body clip `lift_guraIwa`, and axis clip `lift_guraIwa_ziku`. The model
/// handle is stored at `+0x3F0`; the two clips are bound to `+0x3F4` and
/// `+0x400` through `0x8016A3A0`.
///
/// # Original
/// - Ghidra: `FUN_80a6c8c0` at `0x80A6C8C0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c8c0_FUN_80a6c8c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnGuraRock_c` instance with an initialised `+0x3D4` holder.
///
/// # Side effects
/// Loads one brres, binds two clips, and writes `+0x3F0/+0x3F4/+0x400`.
///
/// # Safety
/// The actor, the archive manager at `0x8042A038` and the holder must be
/// valid.
///
/// # Confidence
/// high - asset strings, holder offsets and every call are explicit.
pub unsafe fn gura_rock_bind_lift_model_and_axis_80a6c8c0(actor: usize) {
    let gura_rock = DaEnGuraRock::at(actor);
    // observed: reset the model holder at +0x3D4.
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        gura_rock.unk_3d4_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_LIFT_GURA_IWA) as u32,
        crate::platform::rel(STR_G3D_LIFT_GURA_IWA) as u32,
    );
    gura_rock.set_unk_3f0(model);

    let body = call2(RES_FILE_GET_RES_MDL, (actor + DaEnGuraRock::OFFSET_UNK_3F0) as u32, crate::platform::rel(STR_LIFT_GURA_IWA) as u32);
    let mut body_slot = crate::platform::GuestLocal::new( [body, 0, 0, 0]);
    call6(
        SMDL_CREATE,
        gura_rock.unk_3f4_addr(),
        body_slot.as_mut_ptr() as u32,
        gura_rock.unk_3d4_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, gura_rock.unk_3f4_addr());

    let axis = call2(
        RES_FILE_GET_RES_MDL,
        (actor + DaEnGuraRock::OFFSET_UNK_3F0) as u32,
        crate::platform::rel(STR_LIFT_GURA_IWA_ZIKU) as u32,
    );
    let mut axis_slot = crate::platform::GuestLocal::new( [axis, 0, 0, 0]);
    call6(
        SMDL_CREATE,
        gura_rock.unk_400_addr(),
        axis_slot.as_mut_ptr() as u32,
        gura_rock.unk_3d4_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, gura_rock.unk_400_addr());

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, gura_rock.unk_3d4_addr());
}

/// Derives the base tilt angle from the current roll.
///
/// Observed: `+0x100 = (|roll| >> 2) + +0x46E`, where `+0x104` is the roll and
/// `+0x46E` is the yaw reference stored by the lift sampler.
///
/// # Original
/// - Ghidra: `FUN_80a6ca80` at `0x80A6CA80` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ca80_FUN_80a6ca80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor with valid `+0x100/+0x104/+0x46E`.
///
/// # Side effects
/// Writes the signed `+0x100` angle.
///
/// # Safety
/// `actor` must be readable and writable at those offsets.
///
/// # Confidence
/// high - the absolute value, shift and add are explicit.
pub unsafe fn gura_rock_set_tilt_from_roll_80a6ca80(actor: usize) {
    let body = DBaseActor::at(actor);
    let gura_rock = DaEnGuraRock::at(actor);
    let roll = body.angle().z();
    // observed: the original negates the 16-bit value in place, so the
    // `i16::MIN` corner case stays negative instead of widening.
    let magnitude = roll.wrapping_abs();
    let reference = gura_rock.unk_46e();
    body.angle().set_x((((magnitude >> 2) as i16).wrapping_add(reference)) as i16);
}

/// Runs the ground probe and applies the landing offsets when it hits.
///
/// `0x80075270(x, y - 10.0, +0x38F, &surface)` returns status `3` when the
/// probe reaches ground. If `+0x485` is clear, the actor invokes vtable slot
/// `+0xCC` with `(1.0, this, {x + (-40.0 * pitch / 16384), surface,
/// 6500.0})`. The contact latch `+0x485` is then set to `status == 3`.
///
/// # Original
/// - Ghidra: `FUN_80a6cab0` at `0x80A6CAB0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6cab0_FUN_80a6cab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - lift actor whose position, pitch and contact latch are read.
///
/// # Side effects
/// Writes the probe result, may call vtable `+0xCC`, and rewrites `+0x485`.
///
/// # Safety
/// The actor and its class vtable must be valid; the probe must accept the
/// position and layer byte.
///
/// # Confidence
/// medium - the probe and stores are explicit; the vtable slot's meaning is
/// inferred from its three-argument landing shape.
pub unsafe fn gura_rock_check_water_and_latch_80a6cab0(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let gura_rock = DaEnGuraRock::at(actor);
    let mut surface = crate::platform::GuestLocal::new( read_f32(crate::platform::rel(0x80B2_D908)));
    let x = body.pos().x();
    let status = call4_f64x2(
        D_BC_CHECK_WATER,
        x as f64,
        (body.pos().y() - read_f32(crate::platform::rel(0x80B2_D90C))) as f64,
        act.layer() as u32,
        (surface.as_mut_ptr() as *mut f32) as u32,
    );

    let mut contact = 0u32;
    // observed 0x80A6CAFC..0x80A6CB10: the latch is armed on every frame whose
    // probe reports `3`; the previous `+0x485` value only gates the landing call.
    if status == 3 {
        contact = 1;
        if gura_rock.unk_485() == 0 {
            let pitch = body.angle().z() as f64;
            let pitch_offset =
                read_f32(crate::platform::rel(0x80B2_D910)) * ((pitch / read_f32(crate::platform::rel(0x80B2_D914)) as f64) as f32);
            let mut target = crate::platform::GuestLocal::new( [x + pitch_offset, *surface, read_f32(crate::platform::rel(0x80B2_D918))]);
            call3_f64(
                vmethod(actor, VPTR, 0xCC),
                read_f32(crate::platform::rel(0x80B2_D91C)) as f64,
                actor as u32,
                target.as_mut_ptr() as u32,
            );
        }
    }
    gura_rock.set_unk_485(contact as u8);
}

/// `daEnGuraRock_c` state callback shared by `Wait`, `Fall` and `Still`.
///
/// Installed three times by [`register_gura_rock_states`] at `0x80A6D180`.
///
/// # Original
/// - Ghidra: `FUN_80a6d400` at `0x80A6D400` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d400_FUN_80a6d400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the installer names this address and the body matches the shared
/// state-callback shape used across the module.
pub unsafe fn s_f_state_id_da_en_gura_rock_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second copy of the `0x802DCBFC` state-destructor forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a6d520` at `0x80A6D520` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d520_FUN_80a6d520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`call_interface_slot_24_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_gura_rock_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Third copy of the `0x802DCBFC` state-destructor forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a6d550` at `0x80A6D550` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6d550_FUN_80a6d550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`call_interface_slot_24_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_gura_rock_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Sums the x distance of every valid rider over the `+0x41C` node list.
///
/// Each node holds the rider at `+0x04`; the rider counts only when its kind
/// byte is `1`, its character byte is below `4` and `0x8013AAA0` reports
/// "not ignored". The distance is scaled by `4096.0` and truncated to a
/// fixed-point word by `>> 13`, which recovers the plain pixel delta.
///
/// # Original
/// - Ghidra: `FUN_80a6c9a0` at `0x80A6C9A0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c9a0_FUN_80a6c9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that owns the rider list.
///
/// # Returns
/// The accumulated x distance as a signed word.
///
/// # Side effects
/// None; the node list and every rider are read-only.
///
/// # Safety
/// Every node and rider pointer must be live; the character slot must be a
/// readable byte.
///
/// # Confidence
/// medium - the traversal and the fixed-point arithmetic are literal; the
/// rider predicates' roles are inferred from the call order.
pub unsafe fn gura_rock_sum_rider_x_offsets_80a6c9a0(actor: usize) -> i32 {
    let body = DBaseActor::at(actor);
    let gura_rock = DaEnGuraRock::at(actor);
    let scale = read_f32(crate::platform::rel(F32_80B2D904)) as f64;
    let mut total = 0i32;
    let mut node = gura_rock.unk_41c() as usize;
    while node != 0 {
        let rider = AgListNode::at(node as usize).occupant() as usize;
        let rider_body = DBaseActor::at(rider as usize);
        let rider_act = DActor::at(rider as usize);
        if rider_act.kind() == 1 {
            let vtable = platform::read_u32(rider + VPTR) as usize;
            let character =
                platform::read_u8(call1(platform::read_u32(vtable + 0x6C) as usize, rider as u32)
                    as usize);
            if character < 4 && call1(D_AC_PY_GET_RIDE_PLAYER, rider as u32) == 0 {
                let delta = scale * (body.pos().x() - rider_body.pos().x()) as f64;
                total = total.wrapping_add((delta as i32) >> 0xD);
            }
        }
        node = AgListNode::at(node as usize).next() as usize;
    }
    total
}
