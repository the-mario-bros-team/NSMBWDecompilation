//! `daEnRailPoly_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DScStage};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnRailPoly, FBase};
use crate::game::layouts::{DaEnRailPolyRec};
use crate::game::layouts::{DaEnRailPolyObj};


/// Rank-3 sibling of [`execute_state_rail_move_80aedd40`]: the same waypoint chase over the `+0x670`
/// state block.
///
/// The differences from rank 2 are exact and all recorded at the call sites:
/// the index is `+0x670`, the advance `+0x66C`, the smoothed angles
/// `+0x674`/`+0x676` (with `+0x678` zeroed on the instant path), the cache
/// `+0x688..+0x690`, the `+0x38F` byte forces `+0xB4 = 0.0`, the vtable is
/// `this + 0x60` with slot `+0xD4`, and there is **no** `+0x3E0` arrival latch
/// and no `rec + 0xC` test - the `0x80B77790` payload belongs to the variant-`0`
/// arrival branch instead.
///
/// # Original
/// - Ghidra: `FUN_80aef130` at `0x80AEF130` (1180 bytes)
/// - Symbol: `daEnRailPoly_c::executeState_RailMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aef130_FUN_80aef130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the flag layout is identical to [`execute_state_rail_move_80aedd40`].
///
/// # Side effects
/// Writes the position and angles, the `+0x688` cache vector and, on arrival,
/// the waypoint index plus a vtable `+0xD4` event with payload
/// `0x80B77790` or `0x80B777D0`.
///
/// # Safety
/// Same requirements as [`execute_state_rail_move_80aedd40`]; `+0x60` must hold a valid vtable.
///
/// # Confidence
/// high - the body decodes end-to-end and every delta from rank 2 is confirmed
/// in the words (the arrival compares use `fcmpo`, the position test does not).
pub unsafe fn execute_state_rail_move_80aef130(this: usize) {
    let flags = FBase::at(this).params();
    let obj = w141_object_by_index((flags >> 20) & 0xF);

    let player_table = platform::read_u32(0x8042_A1C8);
    let pindex = DScStage::at(player_table as usize).unk_120e() as u32;
    let rec_tbl = platform::read_u32(0x8042_9E98).wrapping_add(944u32.wrapping_mul(pindex));
    let rec_tbl = if FBase::at(rec_tbl as usize).manager().execute_node().owner() == 0 {
        0usize
    } else {
        rec_tbl as usize
    };
    let count = DaEnRailPolyObj::at(obj as usize).unk_2() as u32;
    let index = DaEnRailPoly::at(this).waypoint_index();
    let rec = FBase::at(rec_tbl as usize).manager().draw_node().owner()
        .wrapping_add(16u32.wrapping_mul(count.wrapping_add(index))) as usize;

    let way_x = read_i16(rec + FBase::OFFSET_ID) as f32;
    let way_y = (-i32::from(DaEnRailPolyRec::at(rec).unk_2())) as f32;

    let dx = way_x - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let dy = way_y - crate::game::layouts::DBaseActor::at(this as usize).pos().y();

    // observed: `0x80B31258` is a `0.0` slot used as the third component.
    let mut v = crate::platform::GuestLocal::at_frame(0x20, [dx, dy, 0.0f32]);
    if !(dx > -0.01 && dx < 0.01 && dy > -0.01 && dy < 0.01) {
        DaEnRailPoly::at(this).cached_dir().set_x(dx);
        DaEnRailPoly::at(this).cached_dir().set_y(dy);
        DaEnRailPoly::at(this).cached_dir().set_z(0.0);
    } else {
        v[0] = DaEnRailPoly::at(this).cached_dir().x();
        v[1] = DaEnRailPoly::at(this).cached_dir().y();
        v[2] = DaEnRailPoly::at(this).cached_dir().z();
    }
    w141_normalize3(v.as_mut_ptr());

    let horizontal = w141_sqrtf(v[0] * v[0] + v[2] * v[2]);
    let pitch = w141_angle16(v[1] as f64, horizontal as f64);
    let yaw = w141_angle16(v[0] as f64, v[2] as f64);

    if (FBase::at(this).params() >> 19) & 1 == 1 {
        DaEnRailPoly::at(this).set_smoothed_pitch((pitch as u16) as i16);
        DaEnRailPoly::at(this).set_smoothed_yaw((yaw as u16) as i16);
        DaEnRailPoly::at(this).set_unk_678(0);
    } else {
        let _ = w141_step_angle((this + DaEnRailPoly::OFFSET_SMOOTHED_PITCH) as u32, pitch as i32, 1, 100, 100);
        let _ = w141_step_angle((this + DaEnRailPoly::OFFSET_SMOOTHED_YAW) as u32, yaw as i32, 1, 100, 100);
    }

    let cos_pitch = w141_cos16(DaEnRailPoly::at(this).smoothed_pitch() as u16 as f32 * (1.0 / 256.0));
    let sin_yaw = w141_sin16(DaEnRailPoly::at(this).smoothed_yaw() as u16 as f32 * (1.0 / 256.0));
    let sin_pitch = w141_sin16(DaEnRailPoly::at(this).smoothed_pitch() as u16 as f32 * (1.0 / 256.0));
    // The PPC also computes the unused Z component before stepping speed.
    let _ = w141_cos16(DaEnRailPoly::at(this).smoothed_pitch() as u16 as f32 * (1.0 / 256.0));
    let _ = w141_cos16(DaEnRailPoly::at(this).smoothed_yaw() as u16 as f32 * (1.0 / 256.0));

    let speed_target = f32::from_bits(DaEnRailPolyRec::at(rec).unk_4());
    let speed_deadband = DaEnRailPolyRec::at(rec).unk_8();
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
    if crate::game::layouts::DActor::at(this as usize).layer() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(0.0);
    }

    if px < way_x + 0.1 && way_x - 0.1 < px {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(way_x);
    }
    if py < way_y + 0.1 && way_y - 0.1 < py {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(way_y);
    }

    let cx = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let cy = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let inside_x = (v[0] >= 0.0 && way_x <= cx) || (v[0] <= 0.0 && cx <= way_x);
    let inside_y = (v[1] >= 0.0 && way_y <= cy) || (v[1] <= 0.0 && cy <= way_y);
    if inside_x && inside_y {
        let mut next = DaEnRailPoly::at(this).waypoint_index()
            .wrapping_add(DaEnRailPoly::at(this).waypoint_advance());
        if (DaEnRailPolyObj::at(obj as usize).unk_4() as i32) <= next as i32 {
            // observed: unlike rank 2 there is no `+0x3E0` latch and no
            // `rec + 0xC` test; the `0x80B77790` payload belongs to variant 0.
            let flags = FBase::at(this).params();
            match (flags >> 16) & 3 {
                0 => crate::game::enemies::switch_state(this, crate::platform::rel(W141_MSG_80B77790) as usize),
                1 => next = (flags >> 8) & 0xF,
                2 => crate::game::enemies::switch_state(this, crate::platform::rel(W141_MSG_80B777D0) as usize),
                _ => {}
            }
        }
        DaEnRailPoly::at(this).set_waypoint_index(next);
    }
}


/// Turns the two nibbles of the `+4` word into the `+0xDC`/`+0xE0` half-steps.
///
/// # Original
/// - Ghidra: `FUN_80aeea30` at `0x80AEEA30` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeea30_FUN_80aeea30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+4` supplies the packed nibbles, `+0xDC`/`+0xE0` receive
///   the two scaled values.
///
/// # Side effects
/// Writes `+0xDC` and `+0xE0`, and `+0xE4` with the word left in this frame's
/// unwritten `r1+0x10` slot.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the two `2^52` conversions, the `0.5` multiplier and the three stores
/// are literal; `+0xE4` copies the uninitialised `0x10(r1)` slot, read from the
/// original's own frame. `fmuls f1,f2,f3` takes its multiplicand from bits 6-10
/// (`0.5 * (1.0 + nibble)`), which the `fadds` before it confirms.
pub unsafe fn set_rail_poly_scale_80aeea30(this: usize) {
    // observed: `lfs f0,0x10(r1)` / `stfs f0,0xE4(r3)` copies this frame's
    // `r1+0x10` word, which nothing here writes: the stack's leftover bytes,
    // read from the original's own slot.
    let leftover = crate::platform::GuestLocal::at_frame_unwritten(0x10, 0u32);
    let leftover_at = leftover.as_ptr() as usize;
    DBaseActor::at(this).scale().set_z(f32::from_bits(platform::read_u32(leftover_at)));
    let word = FBase::at(this).params();
    let low = (word & 0xF) as f32;
    let high = ((word >> 4) & 0xF) as f32;
    let half = read_f32(crate::platform::rel(W136_DAT_80B31244));
    let one = read_f32(crate::platform::rel(W136_DAT_80B31248));

    // observed: the conversion is exact for both nibbles, so the stored values
    // are `0.5 * (1.0 + nibble)`.
    DBaseActor::at(this).scale().set_x(half * (one + low));
    DBaseActor::at(this).scale().set_y(half * (one + high));
}

// --- 126c.2 `0x80AEEFA0` `+0x544` record list rebuild ------------------------

/// Rebuilds the `+0x544` record list; the twin of [`rebuild_rail_poly_child_records_80aec4e0`].
///
/// The 292-byte streams are instruction-for-instruction identical; only the
/// branch displacements differ, because the caller at `0x80AEE980` passes
/// `this+0x544` (its 32-entry block is bound at `this+0x524`, exactly `0x80`
/// below the `+0x5A4`/`+0x5C4` pair of [`rebuild_rail_poly_child_records_80aec4e0`]'s caller).
///
/// # Original
/// - Ghidra: `FUN_80aeefa0` at `0x80AEEFA0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeefa0_FUN_80aeefa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rec`: `r4`, the record head whose `+0x04` word is the object pointer.
///
/// # Side effects
/// Same eight helpers and one vtable slot as [`rebuild_rail_poly_child_records_80aec4e0`].
///
/// # Safety
/// Same requirements as [`rebuild_rail_poly_child_records_80aec4e0`]; the two records are distinct, so a
/// port must not substitute one call for the other.
///
/// # Confidence
/// medium - the body is an exact copy of [`rebuild_rail_poly_child_records_80aec4e0`] and every constant is
/// literal, but the three unledgered `main.dol` symbols leave the descriptor
/// meaning open.
pub unsafe fn rebuild_rail_poly_records_80aeefa0(rec: usize) {
    let mut iterator = crate::platform::GuestLocal::at_frame(0x1c, call1(0x8016_8400, rec as u32));
    let mut index: u32 = 0;

    while index < call1(0x8023_B8C0, (iterator.as_mut_ptr() as *mut u32) as u32) {
        let object = DaEnRailPolyRec::at(rec).unk_4() as usize;
        let mut accepted = false;
        if object != 0 {
            let mut functor = crate::platform::GuestLocal::at_frame(8, W144_FUNCTOR_802F8FF0 as u32);
            accepted = w141_vcall1(
                object as u32,
                8,
                (functor.as_mut_ptr() as *mut u32) as u32,
            ) != 0;
        }

        let source = if accepted { object as u32 } else { 0 };
        let mut record = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 16]);
        call3(
            0x8025_C660,
            record.as_mut_ptr() as u32,
            source,
            index,
        );

        let mut descriptor = crate::platform::GuestLocal::at_frame(0x18, call2(0x8025_C510, record.as_mut_ptr() as u32, 0));
        let _ = call2(0x8023_D120, (descriptor.as_mut_ptr() as *mut u32) as u32, 0xFFFF_FFFF);
        let _ = call2(W144_FN_8023D170, (descriptor.as_mut_ptr() as *mut u32) as u32, 0xFFFF_FFFF);

        let mut value = crate::platform::GuestLocal::at_frame(0x14, call2(
            0x8023_B860,
            (iterator.as_mut_ptr() as *mut u32) as u32,
            index,
        )
        .wrapping_add(0x3F0));
        let mut tag = crate::platform::GuestLocal::<u32>::at_frame(0x10, 0xFFFF_FFFF);
        let _ = call3(
            W144_FN_8023DC10,
            (value.as_mut_ptr() as *mut u32) as u32,
            0,
            (tag.as_mut_ptr() as *mut u32) as u32,
        );

        index = index.wrapping_add(1);
    }
}

// --- 132b.19 `0x80AEE850` 0x718-byte actor constructor ----------------------

/// Allocates and constructs the `0x718`-byte actor with two animator records.
///
/// After `f_base_operator_new(0x718)` and the base constructor `0x80094E80`, vtable
/// `0x80B61E1C` is stored at `+0x60`, the `+0x524` block and the `+0x544` owner
/// are initialised, `+0x584` is set up by `0x8007F7A0`, and two five-word
/// animator records are bound: the first at `+0x694` (vtable `0x80B61A48`,
/// slots `0x80B61AB8`/`0x80B56E48`/`0x80B61AE8`/`0x80B61B00`, owner `this`)
/// installed through `0x8015FC90` into `+0x6B0`, the second at `+0x6D4` built
/// the same way into `+0x6EC`. The first record's own vtable is then raised to
/// `0x80B61A88`, the address of `+0x698` is stored at `+0x710`, and `+0x694` finally carries
/// `0x80B61A08`.
///
/// # Original
/// - Ghidra: `FUN_80aee850` at `0x80AEE850` (296 bytes)
/// - Symbol: `daEnRailPoly_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aee850_FUN_80aee850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constructed actor, or `0` when the allocation fails (`mr r3,r24` before
/// the restore pair; the export prints the save/restore helper as a call).
///
/// # Side effects
/// Allocates `0x718` bytes, writes four vtable words and installs two animator
/// records.
///
/// # Safety
/// The allocator, the base constructor and both record layouts must be valid;
/// `0x80377A04` is a shared table in `main.dol`.
///
/// # Confidence
/// medium - every store and call is literal, but the record roles are `//
/// inferred:` from the `0x8015FC90` argument shape; the class name is not
/// printed anywhere in this REL.
pub unsafe fn class_init_80aee850() -> usize {
    let actor = call1(FN_801628C0, 0x718) as usize;
    if actor == 0 {
        return 0;
    }
    call1(FN_80094E80, actor as u32);
    platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x80B6_1E1C));
    call1(FN_80069020, (actor + 0x524) as u32);
    DaEnRailPoly::at(actor).set_unk_540(0);
    call1(FN_80169CD0, (actor + 0x544) as u32);
    call1(FN_8007F7A0, (actor + 0x584) as u32);

    // inferred: the two five-word records are animator/controller bindings.
    DaEnRailPoly::at(actor).set_unk_694(crate::platform::rel(0x80B6_1A48));
    DaEnRailPoly::at(actor).set_unk_698(crate::platform::rel(0x80B6_1AB8));
    DaEnRailPoly::at(actor).set_unk_69c(crate::platform::rel(0x80B5_6E48));
    DaEnRailPoly::at(actor).set_unk_6a0(crate::platform::rel(0x80B6_1AE8));
    DaEnRailPoly::at(actor).set_unk_6a4(crate::platform::rel(0x80B6_1B00));
    DaEnRailPoly::at(actor).set_unk_6a8(actor as u32);
    DaEnRailPoly::at(actor).set_unk_6ac(0);
    call4(
        W95_FN_8015FC90,
        (actor + 0x6B0) as u32,
        (actor + DaEnRailPoly::OFFSET_UNK_69C) as u32,
        (actor + DaEnRailPoly::OFFSET_UNK_6A0) as u32,
        0x8037_7A04,
    );

    DaEnRailPoly::at(actor).set_unk_698(crate::platform::rel(0x80B6_1A88));
    DaEnRailPoly::at(actor).set_unk_6d4(crate::platform::rel(0x80B6_1AB8));
    DaEnRailPoly::at(actor).set_unk_6d8(crate::platform::rel(0x80B5_6E48));
    DaEnRailPoly::at(actor).set_unk_6dc(crate::platform::rel(0x80B6_1AE8));
    DaEnRailPoly::at(actor).set_unk_6e0(crate::platform::rel(0x80B6_1B00));
    DaEnRailPoly::at(actor).set_unk_6e4(actor as u32);
    DaEnRailPoly::at(actor).set_unk_6e8(0);
    call4(
        W95_FN_8015FC90,
        (actor + 0x6EC) as u32,
        (actor + DaEnRailPoly::OFFSET_UNK_6D8) as u32,
        (actor + DaEnRailPoly::OFFSET_UNK_6DC) as u32,
        0x8037_7A04,
    );

    DaEnRailPoly::at(actor).set_unk_6d4(crate::platform::rel(0x80B6_1A88));
    DaEnRailPoly::at(actor).set_unk_710((actor + DaEnRailPoly::OFFSET_UNK_698) as u32);
    DaEnRailPoly::at(actor).set_unk_694(crate::platform::rel(0x80B6_1A08));
    actor
}


/// Deleting destructor of the RailPoly `red_ring` class vtable.
///
/// # Original
/// - Ghidra: `FUN_80aef910` at `0x80AEF910` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aef910_FUN_80aef910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: slot 0 of the vtable at `0x80B62314`; `0` is a no-op.
/// - `free_count`: signed; only a positive value frees the actor.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for `free_count > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live RailPoly actor.
///
/// # Confidence
/// high - the 22 words are rank 1's body at base `0x80AEF910`; both branch
/// targets (`0x80AEF94C`) and both callees are literal.
pub unsafe fn destroy_state_id_80aef910(this: usize, free_count: i32) -> usize {
    if this != 0 {
        call2(W138_FN_8015F800, this as u32, 0);
        if free_count > 0 {
            call1(W138_FN_802B9280, this as u32);
        }
    }
    this
}
