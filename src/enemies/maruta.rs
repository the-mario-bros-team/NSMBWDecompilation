//! Module: daEnMaruta_c, the lift_maruta lift actor that carries riders on a twelve-slot table.
//! Main class: daEnMaruta_c, built on dEn_c (own fields start at 0x524).
//! Constructor: da_en_maruta_c_class_init allocates the 0x5E8-byte actor and builds the heap, anim and slot table.
//! Slots: each rider slot holds an occupancy handle, the owner id and a phase reference; maruta_step_slot_partner_height_80ac0840 steps one slot.
//! Speed: maruta_update_slots_and_speed_80ac0e00 is the per-frame update; it adjusts speed, the angle and the sound event.
//! Launch: maruta_assign_target_to_first_empty_slot_80ac0dd0 seeds an empty slot through the launch solver maruta_store_target_and_angle_in_slot_80ac0750.
//! Start reading at maruta_update_slots_and_speed_80ac0e00, then maruta_step_slot_partner_height_80ac0840.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{FBase};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DaEnMaruta};
use crate::game::layouts::{RideRecord};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0_5: usize = W152_F32_80B30194;
const F_304: usize = W152_F32_80B301A0;
const F_0: usize = W152_F32_80B30190;
const F_0_003906: usize = W152_F32_80B30198;
const F_32: usize = W152_F32_80B3019C;

/// `daPlBase_c::setRideNat( float )`.
const DA_PL_BASE_SET_RIDE_NAT: usize = 0x8005_7D30;
/// `nw4r::math::CosFIdx( float )`.
const MATH_COS_F_IDX: usize = 0x8023_7C40;


/// Allocates the lift actor block, runs the base enemy constructor, installs the class vtable,
/// builds the heap, anim and slot table, and clears the speed count and the moving latch. Returns
/// the new actor, or 0 if allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80ac0660` at `0x80AC0660` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0660_FUN_80ac0660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x5E8` bytes and runs four sub-object constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// medium - every size and offset is literal; the base-actor constructor's
/// `this` argument is inferred from the sibling constructors (Ghidra shows no
/// visible argument).
pub unsafe fn da_en_maruta_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x5E8) as usize;
    let lift = DaEnMaruta::at(base);
    if base != 0 {
        // inferred: the base-actor constructor takes the instance in r3, as in
        // every sibling constructor; the export shows no visible argument.
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(VT_80B58720));
        call1(D_HEAP_ALLOCATOR_CT, lift.heap_addr());
        lift.set_res(0);
        call1(SMDL_CT, lift.anim_addr());
        call5(
            CONSTRUCT_ARRAY,
            lift.slots_addr(),
            rel(LB_80AC0700) as u32,
            rel(FN_80AC0710) as u32,
            0xC,
            0xC,
        );
        lift.set_speed(0);
        lift.set_moving(0);
    }
    base
}


/// Releases the given descriptor when it is non-zero and the mode is positive. Returns the
/// descriptor.
///
/// # Original
/// - Ghidra: `FUN_80ac0710` at `0x80AC0710` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0710_FUN_80ac0710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is returned unchanged.
/// * `mode` - only a positive value triggers the callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// May call `0x802B9280` with no visible arguments.
///
/// # Safety
/// `descriptor` must be a live object when `mode > 0`.
///
/// # Confidence
/// high - the guard and the call are literal; the callee takes no visible
/// argument in this export.
pub unsafe fn maruta_delete_if_mode_positive_80ac0710(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 && mode > 0 {
        call1(DL, descriptor as u32);
    }
    descriptor as u32
}

/// Loads the lift_maruta model set into res, creates the anim from its node, and finishes the frame
/// heap.
///
/// # Original
/// - Ghidra: `FUN_80ac0a90` at `0x80AC0A90` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0a90_FUN_80ac0a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `lift_maruta` actor.
///
/// # Side effects
/// Allocates a model, writes `+0x540` and `+0x544`, and calls the holder's
/// `+0x14` virtual method through `0x80064BF0`.
///
/// # Safety
/// `this`, the holder at `+0x524` and the resource manager at `0x8042A038`
/// must be valid.
///
/// # Confidence
/// high - the archive/node strings, both holders and every call are literal.
pub unsafe fn maruta_load_res_and_create_smdl_80ac0a90(this: usize) {
    let lift = DaEnMaruta::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        lift.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_80B58714) as u32,
        rel(STR_80B586FC) as u32,
    );
    lift.set_res(model);

    let node = call2(RES_FILE_GET_RES_MDL, (this + 0x540) as u32, rel(STR_80B58714) as u32);
    let mut node_word = GuestLocal::new([node]);
    call6(
        SMDL_CREATE,
        lift.anim_addr(),
        node_word.as_mut_ptr() as u32,
        lift.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, lift.anim_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, lift.heap_addr());
}

/// Copies the actor's first word into the owner_id field of each of the twelve slots.
///
/// # Original
/// - Ghidra: `FUN_80ac0d60` at `0x80AC0D60` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0d60_FUN_80ac0d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor owning the slot table.
///
/// # Side effects
/// Writes twelve words at `+0x554 + 0xC * n`.
///
/// # Safety
/// `this + 0x550..0x5E0` must be writable.
///
/// # Confidence
/// high - the loop bounds and stride are literal.
pub unsafe fn maruta_fill_slot_owner_ids_80ac0d60(this: usize) {
    let lift = DaEnMaruta::at(this);
    let value = platform::read_u32(this);
    let mut slot = lift.slots_addr() as usize;
    while slot < this + 0x5E0 {
        RideRecord::at(slot).set_owner_id(value);
        slot += 0xC;
    }
}

/// Returns 0 when some slot's handle equals the candidate word, and 1 when none does.
///
/// # Original
/// - Ghidra: `FUN_80ac0d90` at `0x80AC0D90` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0d90_FUN_80ac0d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor owning the slot table.
/// * `candidate` - pointer to the word to compare against each slot's first
///   word.
///
/// # Returns
/// 0 when a slot matches, 1 when no slot matches.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x550..0x5E0` and `candidate` must be readable.
///
/// # Confidence
/// high - both loop bounds and the comparison are literal.
pub unsafe fn maruta_is_handle_not_in_slots_80ac0d90(this: usize, candidate: usize) -> u32 {
    let lift = DaEnMaruta::at(this);
    let wanted = platform::read_u32(candidate);
    let mut slot = lift.slots_addr() as usize;
    while slot < this + 0x5E0 {
        if RideRecord::at(slot).handle() == wanted {
            return 0;
        }
        slot += 0xC;
    }
    1
}

/// Hands the first empty slot to the launch-angle solver, with the given value as the target.
///
/// # Original
/// - Ghidra: `FUN_80ac0dd0` at `0x80AC0DD0` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0dd0_FUN_80ac0dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor owning the slot table.
///
/// # Side effects
/// Calls `0x80AC0750(slot)` for the first slot whose first word is zero.
///
/// # Safety
/// `this + 0x550..0x5E0` must be readable/writable and `0x80AC0750` must be
/// safe for the selected slot.
///
/// # Confidence
/// medium - the scan is literal; the callee body is untranslated.
pub unsafe fn maruta_assign_target_to_first_empty_slot_80ac0dd0(this: usize, other: u32) {
    let lift = DaEnMaruta::at(this);
    let mut slot = lift.slots_addr() as usize;
    while slot < this + 0x5E0 {
        if RideRecord::at(slot).handle() == 0 {
            // observed: a tail call (`b`) with `r4` passed straight through.
            call2(rel(FN_80AC0750), slot as u32, other);
            return;
        }
        slot += 0xC;
    }
}

/// Per-frame update of the slot table. Each occupied slot runs its step. While riders are present
/// the speed rises by 2 (4 above 127); when they leave it falls by 2, clamped to 0 through 0x800,
/// and the result is added to the angle. A non-zero step raises a sound event at the actor
/// position.
///
/// # Original
/// - Ghidra: `FUN_80ac0e00` at `0x80AC0E00` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0e00_FUN_80ac0e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `lift_maruta` actor.
///
/// # Side effects
/// Writes `+0x100`, `+0x5E0` and `+0x5E2`; calls one untranslated slot step
/// and one sound event.
///
/// # Safety
/// `this` must be a live actor and `0x80AC0840` must accept each occupied
/// slot.
///
/// # Confidence
/// medium - the arithmetic, both clamps and the event id are literal; the
/// slot step is untranslated and the event payload role is inferred.
pub unsafe fn maruta_update_slots_and_speed_80ac0e00(this: usize) {
    let lift = DaEnMaruta::at(this);
    let mut occupied = false;
    let mut slot = lift.slots_addr() as usize;
    while slot < this + 0x5E0 {
        if RideRecord::at(slot).handle() != 0 {
            call1(rel(FN_80AC0840), slot as u32);
            occupied = true;
        }
        slot += 0xC;
    }

    let mut count = lift.speed() as i32;
    let step;
    if occupied {
        let mut next = count + 2;
        if count > 0x7F {
            next = count + 4;
        }
        lift.set_moving(1);
        step = next;
    } else {
        if lift.moving() != 0 {
            lift.set_moving(0);
            if count < 0x80 {
                count = 0x80;
            }
        }
        step = count - 2;
    }

    let clamped = if step < 0 {
        0
    } else if step > 0x800 {
        0x800
    } else {
        step
    };
    let delta = clamped as i16;
    DBaseActor::at(this).angle().set_x(((DBaseActor::at(this).angle().x() as u16).wrapping_add(delta as u16)) as i16);

    if clamped != 0 {
        let actor_id = platform::read_u32(this);
        let mut position = GuestLocal::new([0f32; 3]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            DBaseActor::at(this).pos().addr,
        );
        call6(
            FN_801995A0,
            platform::read_u32(MAP_SOUND),
            0x2B2,
            actor_id,
            position.as_mut_ptr() as u32,
            delta as u32,
            0,
        );
    }
    lift.set_speed(delta as i16);
}

// --- 134b.3 `0x80AC0840` `lift_maruta` collision phase -----------------------

/// For one occupied slot, finds the partner and the owner. It releases the slot when the partner is
/// missing, when the partner is too far in x, when its fall flag is set, or when the phase passes
/// 0x4000. Otherwise it sets the partner height from a sine of the owner's phase.
///
/// # Original
/// - Ghidra: `FUN_80ac0840` at `0x80AC0840` (396 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0840_FUN_80ac0840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `slot`: the `0xC`-byte slot record; `+0`/`+4` effect handles, `+8` the
///   compared halfword.
///
/// # Side effects
/// Writes the partner's `+0xB0` (or calls `0x80057D30`), may clear the
/// partner's `+0xEC`, and zeroes `slot + 0` on release.
///
/// # Safety
/// The handle at `+4` must resolve to a live object (the retail body does not
/// null-check it); `+0` may be zero.
///
/// # Confidence
/// medium - every guard, the `qr3` widen (`GQR3 = 0x00050005`, `W = 1`), the
/// `1/256` scale and the `32.0` height are literal; the object roles come from
/// the specification, and the `0x80237C40` result unit is inferred.
pub unsafe fn maruta_step_slot_partner_height_80ac0840(slot: usize) {
    let first = call1(F_MANAGER_SEARCH_BASE_BY_ID, RideRecord::at(slot).owner_id()) as usize;
    let partner = call1(F_MANAGER_SEARCH_BASE_BY_ID, RideRecord::at(slot).handle()) as usize;

    // observed: u16 wrap of `counter - 1 - compare` when the counter is lower.
    let counter = (DBaseActor::at(first).angle().x() as u16);
    let compare = RideRecord::at(slot).phase_ref();
    let phase = if compare <= counter {
        counter.wrapping_sub(compare)
    } else {
        counter.wrapping_sub(1).wrapping_sub(compare)
    };

    if partner == 0 {
        RideRecord::at(slot).set_handle(0);
        return;
    }
    let limit = ro_f32(F_0_5) * ro_f32(F_304);
    if (DBaseActor::at(partner).pos().x() - DBaseActor::at(first).pos().x()).abs() > limit {
        let kind = DActor::at(partner).kind();
        if kind != 1 && kind != 2 {
            DBaseActor::at(partner).speed().set_y(ro_f32(F_0));
        }
        RideRecord::at(slot).set_handle(0);
        return;
    }
    if DBaseActor::at(partner).speed().y() > ro_f32(F_0) {
        RideRecord::at(slot).set_handle(0);
        return;
    }

    // observed: `psq_l f1,0(r1+8),3,1` widens the stored u16 halfword.
    let angle = (phase as f32) * ro_f32(F_0_003906);
    let swing = call1_f64_ret_f64(MATH_COS_F_IDX, angle as f64);
    let height = (ro_f32(F_32) as f64 * swing) as f32;

    let kind = DActor::at(partner).kind();
    if kind == 1 || kind == 2 {
        // observed: f1 = first.y + height (the value the other arm stores).
        crate::platform::guest_fn!(DA_PL_BASE_SET_RIDE_NAT, fn(u32, f32))(partner as u32, DBaseActor::at(first).pos().y() + height);
    } else {
        DBaseActor::at(partner).pos().set_y(DBaseActor::at(first).pos().y() + height);
    }

    if phase > 0x4000 {
        let kind = DActor::at(partner).kind();
        if kind != 1 && kind != 2 {
            DBaseActor::at(partner).speed().set_y(ro_f32(F_0));
        }
        RideRecord::at(slot).set_handle(0);
    }
}

// --- 135b.13 `0x80AC0750` launch-angle solver --------------------------------

/// Solves the launch angle from the guide towards the target. It stores the angle, offset by the
/// guide's heading, in the slot's phase_ref field.
///
/// # Original
/// - Ghidra: `FUN_80ac0750` at `0x80AC0750` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0750_FUN_80ac0750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the solver record; `+0` the copied word, `+4` the guide id,
///   `+8` the `s16` result angle.
/// - `target`: object whose `+0` word is copied and whose `+0xB0` is the target
///   height.
///
/// # Side effects
/// Writes `this + 0` and `this + 8`.
///
/// # Safety
/// The guide id must resolve and `target` must be live.
///
/// # Confidence
/// high - the `32^2` sphere, the `0.0` floor, the reciprocal square root and
/// the negate/clamp are literal; the argument order `(|dx|, dy)` is the
/// opposite of the wave-151 trail emitter and is kept as the stream has it.
pub unsafe fn maruta_store_target_and_angle_in_slot_80ac0750(this: usize, target: usize) {
    let holder = call1(F_MANAGER_SEARCH_BASE_BY_ID, platform::read_u32(this + 4)) as usize;
    platform::write_u32(this, FBase::at(target).id());

    let dy = DBaseActor::at(target).pos().y() - DBaseActor::at(holder).pos().y();
    let radius = ro_f32(F_32);
    let zero = ro_f32(F_0);
    let mut dx2 = radius * radius - dy * dy;
    if dx2 <= zero {
        dx2 = zero;
    }

    let dx = if !(dx2 <= zero) {
        let root = call1_f64_ret_f64(MATH_FR_SQRT, dx2 as f64);
        (dx2 as f64 * root) as f32
    } else {
        zero
    };

    // observed: `fmr f2,f31` stages `dy` in `f2`, so the pair is `(dx, dy)`.
    let mut launch = -(w141_angle16(dx as f64, dy as f64) as i32);
    // observed: `neg`, `extsh.`, then the `ble` clamp of the positive half.
    launch = (launch as i16) as i32;
    if launch > 0 {
        launch = 0;
    }
    let heading = DBaseActor::at(holder).angle().x() as i32;
    platform::write_u16(this + 8, launch.wrapping_add(heading) as u16);
}
