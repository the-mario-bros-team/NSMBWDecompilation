//! `daEnRailPolyParent_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80aedb90Object, ActUnk80aedb90Sub};
use crate::game::layouts::{DScStage};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActorMultiState, DBaseActor};
use crate::game::layouts::{DaEnRailPolyParent, FBase};
use crate::game::layouts::{DaEnRailPolyParentObj, DaEnRailPolyParentRec};


// --- 123a. `docs/SPEC_WAVE140_ENEMIES.md` ready ranks 2-12 -------------------

/// Chases 16-byte waypoint records with a cached offset vector.
///
/// The record is `rec_base + 16 * (waypoint_count + +0x3D4)`, where `rec_base`
/// comes from the active player's 944-byte record. The x/y delta to the
/// waypoint is cached at `+0x3F8..+0x400` whenever either component leaves the
/// `Ã‚±0.01` band; inside the band the cached vector is reused. The vector is
/// normalised, turned into a smoothed pitch/yaw pair and then into a step of
/// `+0xE8` along `(cos(pitch)*sin(yaw), sin(pitch))`, with the raw waypoint
/// coordinate snapping the position back inside `Ã‚±0.1`.
///
/// # Original
/// - Ghidra: `FUN_80aedd40` at `0x80AEDD40` (1208 bytes)
/// - Symbol: `daEnRailPolyParent_c::executeState_RailMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aedd40_FUN_80aedd40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x04` is the flag bitfield (`>>20 & 0xF` actor index,
///   `>>19 & 1` instant-angle, `>>16 & 3` arrival variant, `>>8 & 0xF` restart
///   index), `+0xAC..+0xB4` the position, `+0xE8` the speed, `+0x3D0` the
///   per-frame waypoint advance, `+0x3D4` the waypoint index, `+0x3D8` the last
///   arrival word, `+0x3E0` the "arrived once" latch, `+0x3E4`/`+0x3E6` the two
///   smoothed angles and `+0x394` the vtable receiver.
///
/// # Side effects
/// Writes the position, the smoothed angles, the cache vector, and on arrival
/// the latch, the waypoint index and an event through vtable `+0x18` with one of
/// the `0x80B77650`/`0x80B776D0`/`0x80B77710` payloads. Calls the ledgered
/// `0x8015F140`, `0x8015F200`, `0x80170980`, `0x802BE470` and `0x801611C0`.
///
/// # Safety
/// The actor, the active player record and the waypoint table must be mapped;
/// `+0x394` must hold a valid vtable while the actor runs.
///
/// # Confidence
/// high - all 301 instructions were decoded from the ELF and agree with the
/// export line for line. The export's `in_f31`/`unaff_GQR*` names are the
/// prologue spill and the pinned `GQR3`.
pub unsafe fn execute_state_rail_move_80aedd40(this: usize) {
    let flags = FBase::at(this).params();
    let obj = w141_object_by_index((flags >> 20) & 0xF);

    // observed: 944-byte (`0x3B0`) per-player record; a zero `+0x2C` word
    // zeroes the table pointer, after which the shipped code reads `0x3C`.
    // `lis 0x8043` + `lwz -0x5E38` / `-0x6168`: the globals are 0x8042A1C8 and
    // 0x80429E98.
    let player_table = platform::read_u32(0x8042_A1C8);
    let pindex = DScStage::at(player_table as usize).unk_120e() as u32;
    let rec_tbl = platform::read_u32(0x8042_9E98).wrapping_add(944u32.wrapping_mul(pindex));
    let rec_tbl = if FBase::at(rec_tbl as usize).manager().execute_node().owner() == 0 {
        0usize
    } else {
        rec_tbl as usize
    };
    let count = DaEnRailPolyParentObj::at(obj as usize).unk_2() as u32;
    let index = DaEnRailPolyParent::at(this).waypoint_index();
    let rec = FBase::at(rec_tbl as usize).manager().draw_node().owner()
        .wrapping_add(16u32.wrapping_mul(count.wrapping_add(index))) as usize;

    // observed: `lhax` + the `2^52 + 2^31` bias -> the signed halfword as `f32`;
    // the second halfword is negated before the conversion.
    let way_x = read_i16(rec + FBase::OFFSET_ID) as f32;
    let way_y = (-i32::from(DaEnRailPolyParentRec::at(rec).unk_2())) as f32;

    let dx = way_x - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let dy = way_y - crate::game::layouts::DBaseActor::at(this as usize).pos().y();

    let mut v = crate::platform::GuestLocal::at_frame(0x20, [dx, dy, 0.0f32]);
    // observed: the four `fcmpo` guards - write the cache unless |dx| and |dy|
    // are both below 0.01 (`0x80B3121C` / `0x80B31220`).
    if !(dx > -0.01 && dx < 0.01 && dy > -0.01 && dy < 0.01) {
        DaEnRailPolyParent::at(this).cached_dir().set_x(dx);
        DaEnRailPolyParent::at(this).cached_dir().set_y(dy);
        DaEnRailPolyParent::at(this).cached_dir().set_z(0.0);
    } else {
        v[0] = DaEnRailPolyParent::at(this).cached_dir().x();
        v[1] = DaEnRailPolyParent::at(this).cached_dir().y();
        v[2] = DaEnRailPolyParent::at(this).cached_dir().z();
    }
    w141_normalize3(v.as_mut_ptr());

    let horizontal = w141_sqrtf(v[0] * v[0] + v[2] * v[2]);
    let pitch = w141_angle16(v[1] as f64, horizontal as f64);
    let yaw = w141_angle16(v[0] as f64, v[2] as f64);

    if (FBase::at(this).params() >> 19) & 1 == 1 {
        DaEnRailPolyParent::at(this).set_smoothed_pitch((pitch as u16) as i16);
        DaEnRailPolyParent::at(this).set_smoothed_yaw((yaw as u16) as i16);
        DaEnRailPolyParent::at(this).set_unk_3e8(0);
    } else {
        let _ = w141_step_angle((this + DaEnRailPolyParent::OFFSET_SMOOTHED_PITCH) as u32, pitch as i32, 1, 100, 100);
        let _ = w141_step_angle((this + DaEnRailPolyParent::OFFSET_SMOOTHED_YAW) as u32, yaw as i32, 1, 100, 100);
    }

    // observed: the sinusoidal step is rebuilt from the smoothed angles; the
    // 1/256 (`0x80B31224`) scale is applied before each `sin`/`cos`.
    let cos_pitch = w141_cos16(DaEnRailPolyParent::at(this).smoothed_pitch() as u16 as f32 * (1.0 / 256.0));
    let sin_yaw = w141_sin16(DaEnRailPolyParent::at(this).smoothed_yaw() as u16 as f32 * (1.0 / 256.0));
    let sin_pitch = w141_sin16(DaEnRailPolyParent::at(this).smoothed_pitch() as u16 as f32 * (1.0 / 256.0));
    // The PPC also computes the unused Z component before stepping speed.
    let _ = w141_cos16(DaEnRailPolyParent::at(this).smoothed_pitch() as u16 as f32 * (1.0 / 256.0));
    let _ = w141_cos16(DaEnRailPolyParent::at(this).smoothed_yaw() as u16 as f32 * (1.0 / 256.0));

    // observed: `0x8015F140(this+0xE8, rec+4, 1.0, rec+8, 1.0e-4)`.
    let speed_target = DaEnRailPolyParentRec::at(rec).unk_4();
    let speed_deadband = DaEnRailPolyParentRec::at(rec).unk_8();
    let _ = w141_step_f32(
        (this + DBaseActor::OFFSET_SPEED) as u32,
        speed_target,
        1.0,
        speed_deadband,
        1.0e-4,
    );

    let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().x();
    let px = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + cos_pitch * sin_yaw * speed;
    let py = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + sin_pitch * speed;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(px);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(py);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(0.0);

    // observed: `0x80B3122C` = 0.1 margin on both raw waypoint coordinates.
    if px < way_x + 0.1 && way_x - 0.1 < px {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(way_x);
    }
    if py < way_y + 0.1 && way_y - 0.1 < py {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(way_y);
    }

    // observed: the arrival test is `(d >= 0 && way <= pos) || (d <= 0 && pos <= way)`
    // on both axes, built from `fcmpu` + `cror 2,1,2` / `cror 2,0,2`.
    let cx = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let cy = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let inside_x = (v[0] >= 0.0 && way_x <= cx) || (v[0] <= 0.0 && cx <= way_x);
    let inside_y = (v[1] >= 0.0 && way_y <= cy) || (v[1] <= 0.0 && cy <= way_y);
    if inside_x && inside_y {
        if DaEnRailPolyParent::at(this).arrived_once() != 0 {
            let word = DaEnRailPolyParentRec::at(rec).unk_c();
            DaEnRailPolyParent::at(this).set_last_arrival_word(word as u16);
            if word != 0 {
                w141_vcall((this + DActorMultiState::OFFSET_STATE_MGR) as u32, 0x18, crate::platform::rel(W141_MSG_80B77650));
            }
        }
        DaEnRailPolyParent::at(this).set_arrived_once(1);

        let mut next = DaEnRailPolyParent::at(this).waypoint_index()
            .wrapping_add(DaEnRailPolyParent::at(this).waypoint_advance());
        if (DaEnRailPolyParentObj::at(obj as usize).unk_4() as i32) <= next as i32 {
            // observed: `rlwinm r0,0x04,16,30,31` keeps `(flags >> 16) & 3`.
            let flags = FBase::at(this).params();
            match (flags >> 16) & 3 {
                0 => w141_vcall((this + DActorMultiState::OFFSET_STATE_MGR) as u32, 0x18, crate::platform::rel(W141_MSG_80B776D0)),
                1 => next = (flags >> 8) & 0xF,
                2 => w141_vcall((this + DActorMultiState::OFFSET_STATE_MGR) as u32, 0x18, crate::platform::rel(W141_MSG_80B77710)),
                _ => {}
            }
        }
        DaEnRailPolyParent::at(this).set_waypoint_index(next);
    }
}


/// Deleting destructor of the RailPolyParent `test_lift` class vtable.
///
/// # Original
/// - Ghidra: `FUN_80aee6d0` at `0x80AEE6D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aee6d0_FUN_80aee6d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: slot 0 of the vtable at `0x80B61DC4`; `0` is a no-op.
/// - `free_count`: signed; only a positive value frees the actor.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for `free_count > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live RailPolyParent actor.
///
/// # Confidence
/// high - the 22 words are rank 1's body at base `0x80AEE6D0`; both branch
/// targets (`0x80AEE70C`) and both callees are literal.
pub unsafe fn destroy_state_id_80aee6d0(this: usize, free_count: i32) -> usize {
    if this != 0 {
        call2(W138_FN_8015F800, this as u32, 0);
        if free_count > 0 {
            call1(W138_FN_802B9280, this as u32);
        }
    }
    this
}

/// Forwards to the `+0x10` slot of the `+0x394` sub-object and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80aedc90` at `0x80AEDC90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aedc90_FUN_80aedc90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parent actor; `+0x394` holds the sub-object pointer.
///
/// # Returns
/// Always `1`: the `li r3,1` after the virtual call overwrites the callee's
/// return value.
///
/// # Side effects
/// Calls `*(u32*)(*(u32*)(this + 0x394) + 0x10)` with `r3 = this + 0x394`.
///
/// # Safety
/// The sub-object pointer and its vtable must be valid.
///
/// # Confidence
/// medium - the receiver chain, the `lwzu` write-back and the `li r3,1` are
/// literal, but slot `+0x10`'s argument list is not established: the port
/// passes only the receiver and cannot model the original's live `r4..r10`.
pub unsafe fn call_member_394_slot_10_80aedc90(this: usize) -> u32 {
    let sub = this + DActorMultiState::OFFSET_STATE_MGR;
    // observed: `lwzu r12,0x394(r3)` loads the pointer and leaves r3 = this+0x394.
    let object = ActUnk80aedb90Sub::at(sub).unk_0() as usize;
    let slot = ActUnk80aedb90Object::at(object).unk_10() as usize;
    let method = crate::platform::guest_fn!(slot, fn(u32) -> u32);
    let _ = method(sub as u32);
    1
}

// --- 136c.11 `0x80AEDB90` `0x408`-byte allocator of the bucket --------------

/// Allocates and constructs one `0x408`-byte bucket object.
///
/// This is the same skeleton as [`alloc_puku_actor`]: `0x801628C0(0x408)`, the
/// base constructor `0x80066FC0` with the receiver in `r3`, then the vtable
/// `0x80B61BA8` at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_80aedb90` at `0x80AEDB90` (76 bytes)
/// - Symbol: `daEnRailPolyParent_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aedb90_FUN_80aedb90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the class base constructor.
///
/// # Safety
/// Same requirements as [`alloc_puku_actor`].
///
/// # Confidence
/// high - the size, the constructor address and the vtable are literal.
pub unsafe fn class_init_80aedb90() -> usize {
    let object = call1(FN_801628C0, 0x408) as usize;
    if object != 0 {
        call1(FN_80066FC0, object as u32);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(W154_VT_80B61BA8));
    }
    object
}

// --- 136c.12 `0x80AEE7F0` deleting-destructor forwarder, `+0x18` ------------

/// Second `+0x18` forwarder of the `0x80AE0000` bucket.
///
/// Byte-identical to [`call_interface_slot_18_80aeda60`]; the two belong to different classes that
/// happen to share the same sub-object offset.
///
/// # Original
/// - Ghidra: `FUN_80aee7f0` at `0x80AEE7F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aee7f0_FUN_80aee7f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x18` sub-object is being released.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x18` must be a valid sub-object.
///
/// # Confidence
/// medium - the visible call and the `+0x18` adjust are literal; the hidden
/// `r12` operand is modelled by `interface_call`.
pub unsafe fn call_interface_slot_18_80aee7f0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 136c.13 `0x80AEE820` deleting-destructor forwarder, `+0x24` ------------

/// Third forwarder of the bucket, with the `+0x24` sub-object adjust.
///
/// # Original
/// - Ghidra: `FUN_80aee820` at `0x80AEE820` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aee820_FUN_80aee820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x24` sub-object is being released.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x24` must be a valid sub-object.
///
/// # Confidence
/// medium - the visible call and the `+0x24` adjust are literal; the hidden
/// `r12` operand is modelled by `interface_call`.
pub unsafe fn call_interface_slot_24_80aee820(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
