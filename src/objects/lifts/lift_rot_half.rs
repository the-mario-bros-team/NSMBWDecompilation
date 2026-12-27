//! `daEnLiftRotHalf_c`: 17 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80abac40Record};
use crate::game::enemies::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaEnLiftRotHalf};
use crate::game::layouts::{DaEnLiftRotHalfCandidate, DaEnLiftRotHalfFallback};
use crate::game::layouts::{FBase};


/// Creates the sibling lift object that binds `g3d/test_lift.brres`.
///
/// Unlike [`class_init_80ab9a30`] this object is constructed in place on the incoming
/// `r3` pointer; there is no allocator call. It installs class
/// vtable `0x80B56A88` at `+0x60`, the `+0x524` model block, the `+0x544`
/// holder and the `+0x584` animator, then two four-word controller records at
/// `+0x620` and `+0x65C` whose interface words are progressively rebound to the
/// final `0x80B56D08`/`0x80B56D88` pair. The object ends at `+0x684`, so it is
/// at least `0x688` bytes; the exact size is not printed.
///
/// # Original
/// - Ghidra: `FUN_80aba290` at `0x80ABA290` (304 bytes)
/// - Symbol: `daEnLiftRotHalf_c::daEnLiftRotHalf_c()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aba290_FUN_80aba290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_22` prologue call (`0x802DCD60`) and the
///   `_restgpr_22` epilogue call (`0x802DCDAC`). `r3` is the incoming object
///   (`mr r22,r3`), and `mr r3,r22` before the epilogue returns it.
///
/// # Arguments
/// - `object`: the storage to construct, passed in `r3`.
///
/// # Returns
/// The same object (`mr r3,r22` before the epilogue).
///
/// # Side effects
/// Initialises three embedded blocks and two controller records.
///
/// # Safety
/// `object` must point to writable storage of at least `0x688` bytes and every
/// initialiser must be callable.
///
/// # Confidence
/// medium - every store and call is literal, but the object size is not
/// established (only the highest field, `+0x680`, is).
pub unsafe fn da_en_lift_rot_half_c(object: usize) -> usize {
    call1(FN_80094E80, object as u32);
    platform::write_u32(object + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(W101_VT_80B56A88));
    call1(FN_80069020, (object + 0x524) as u32);
    DaEnLiftRotHalf::at(object).set_brres_resource(0);
    call1(FN_80169CD0, (object + 0x544) as u32);
    call1(FN_800DB130, (object + 0x584) as u32);

    DaEnLiftRotHalf::at(object).set_unk_604(crate::platform::rel(W101_VT_80B56D48));
    DaEnLiftRotHalf::at(object).set_unk_608(crate::platform::rel(W101_VT_80B56DB8));
    DaEnLiftRotHalf::at(object).set_unk_60c(crate::platform::rel(W101_VT_80B56E48));
    DaEnLiftRotHalf::at(object).set_unk_610(crate::platform::rel(W101_VT_80B56DE8));
    DaEnLiftRotHalf::at(object).set_unk_614(crate::platform::rel(W101_VT_80B56E00));
    DaEnLiftRotHalf::at(object).set_unk_618(object as u32);
    DaEnLiftRotHalf::at(object).set_unk_61c(0);
    call4(
        W101_FN_8015FC90,
        (object + 0x620) as u32,
        (object + DaEnLiftRotHalf::OFFSET_UNK_60C) as u32,
        (object + DaEnLiftRotHalf::OFFSET_UNK_610) as u32,
        W101_WORD_80377A04,
    );

    DaEnLiftRotHalf::at(object).set_unk_644(crate::platform::rel(W101_VT_80B56DB8));
    DaEnLiftRotHalf::at(object).set_unk_608(crate::platform::rel(W101_VT_80B56D88));
    DaEnLiftRotHalf::at(object).set_unk_648(crate::platform::rel(W101_VT_80B56E48));
    DaEnLiftRotHalf::at(object).set_unk_64c(crate::platform::rel(W101_VT_80B56DE8));
    DaEnLiftRotHalf::at(object).set_unk_650(crate::platform::rel(W101_VT_80B56E00));
    DaEnLiftRotHalf::at(object).set_unk_654(object as u32);
    DaEnLiftRotHalf::at(object).set_unk_658(0);
    call4(
        W101_FN_8015FC90,
        (object + 0x65C) as u32,
        (object + DaEnLiftRotHalf::OFFSET_UNK_648) as u32,
        (object + DaEnLiftRotHalf::OFFSET_UNK_64C) as u32,
        W101_WORD_80377A04,
    );

    DaEnLiftRotHalf::at(object).set_unk_644(crate::platform::rel(W101_VT_80B56D88));
    DaEnLiftRotHalf::at(object).set_unk_680((object + DaEnLiftRotHalf::OFFSET_UNK_608) as u32);
    DaEnLiftRotHalf::at(object).set_unk_604(crate::platform::rel(W101_VT_80B56D08));
    DaEnLiftRotHalf::at(object).set_child_id(0);
    DaEnLiftRotHalf::at(object).set_period(read_f32(crate::platform::rel(W101_DAT_80B2FF88)));
    DaEnLiftRotHalf::at(object).set_unk_601(0xFF);
    object
}

/// Destructor of the object built by [`da_en_lift_rot_half_c`].
///
/// Releases the two embedded sub-objects at `+0x58` and `+0x1C` and, for a
/// positive `free`, the allocation itself.
///
/// # Original
/// - Ghidra: `FUN_80aba3c0` at `0x80ABA3C0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aba3c0_FUN_80aba3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object to destroy; zero is accepted and returned unchanged.
/// - `free`: when greater than zero, the allocation is released.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Destroys two sub-objects and possibly frees memory.
///
/// # Safety
/// `object` must be a constructed object of [`da_en_lift_rot_half_c`] or zero.
///
/// # Confidence
/// high - both teardown calls and the release guard are literal; the two
/// additional null re-tests in the export cannot fail for a non-null base.
pub unsafe fn delete_object_80aba3c0(object: usize, free: i32) -> usize {
    if object != 0 {
        // observed: the export re-tests `object + 0x58` and `object + 0x1C`
        // against null; with a non-null base neither can wrap to zero here.
        call2(W101_FN_8015F9F0, (object + 0x58) as u32, 0);
        call2(W101_FN_8015F9F0, (object + 0x1C) as u32, 0);
        if free > 0 {
            call1(FN_802B9280, object as u32);
        }
    }
    object
}

/// Spawn initialiser of the `test_lift` actor.
///
/// The spawn word at `+0x04` supplies a `1..32` count (`>> 8 & 0x1F` plus one)
/// and a variant byte (`& 0xFF`, stored at `+0x600`). The count scales the
/// `16.0` growth constant into `+0x5F4`, the `20.0` constant sets the `+0xB4`
/// height, and the `0.5` constant sets the `+0xDC` vertical step and the
/// doubled `+0x318`/`+0x31C` block. The body then binds the model, switches to
/// the state descriptor at `0x80B75590` through the class vtable slot `+0xD4`
/// and clears bit 3 of the `+0x38E` flag byte.
///
/// # Original
/// - Ghidra: `FUN_80aba630` at `0x80ABA630` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aba630_FUN_80aba630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `test_lift` actor.
///
/// # Returns
/// The literal `1`.
///
/// # Side effects
/// Writes eight actor fields, binds `g3d/test_lift.brres` and switches state.
///
/// # Safety
/// The class vtable and the `+0x540`/`+0x524` holders must be live.
///
/// # Confidence
/// medium - every constant and store is literal; the role of the count
/// (period, not duration) is inferred from its use at `+0x5F4`.
pub unsafe fn init_lift_rot_half_80aba630(actor: usize) -> u32 {
    let bias = read_f64(crate::platform::rel(W101_DAT_80B2FF98));
    let scale = read_f32(crate::platform::rel(W101_DAT_80B2FF88));
    let count = ((FBase::at(actor).params() >> 8) & 0x1F) + 1;

    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W101_DAT_80B2FF8C))));
    DaEnLiftRotHalf::at(actor).set_variant(FBase::at(actor).params() as u8);
    // observed: `0x43300000` above `count` (`lfd`) minus the 2^52 double.
    DaEnLiftRotHalf::at(actor).set_period(scale * (f64::from_bits(0x4330_0000_0000_0000 | count as u64) - bias) as f32);
    crate::platform::in_frame(crate::platform::rel(0x80AB_A8A0u32), || bind_lift_rot_half_model_80aba8a0(actor));

    let height = read_f32(crate::platform::rel(W101_DAT_80B2FF90));
    let steps = f64::from_bits(0x4330_0000_0000_0000 | count as u64) - read_f64(crate::platform::rel(W101_DAT_80B2FF98));
    let grown = read_f32(crate::platform::rel(W101_DAT_80B2FF88)) + DaEnLiftRotHalf::at(actor).period();
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(height);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(height);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(height * steps as f32);
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(grown);
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(grown);

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call2(
        platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
        actor as u32,
        crate::platform::rel(W101_DAT_80B75590) as u32,
    );
    crate::game::layouts::DActor::at(actor as usize).set_exec_stop_mask(crate::game::layouts::DActor::at(actor as usize).exec_stop_mask() & 0xF7);
    1
}

/// Binds `test_lift` from `g3d/test_lift.brres` to the `+0x540`/`+0x544`
/// holders.
///
/// Opens the archive through `0x800DF180`, looks the `test_lift` model up with
/// `0x80239E30` and binds it to the model holder with `0x80169D90` and holder
/// id `0x20`.
///
/// # Original
/// - Ghidra: `FUN_80aba8a0` at `0x80ABA8A0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aba8a0_FUN_80aba8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `test_lift` actor.
///
/// # Side effects
/// Allocates the archive and writes `+0x540`, then the `+0x544` holder.
///
/// # Safety
/// The `+0x524` holder must be constructed.
///
/// # Confidence
/// high - both resource strings, the holder id and the four calls are literal.
pub unsafe fn bind_lift_rot_half_model_80aba8a0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );
    let archive = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W101_STR_80B56A78) as u32,
        crate::platform::rel(W101_STR_80B56A64) as u32,
    );
    DaEnLiftRotHalf::at(actor).set_brres_resource(archive);

    let mut model = crate::platform::GuestLocal::new( [call2(
        FN_80239E30,
        (actor + DaEnLiftRotHalf::OFFSET_BRRES_RESOURCE) as u32,
        crate::platform::rel(W101_STR_80B56A78) as u32,
    )]);
    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        model.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Finds the rig the `test_lift` actor should follow.
///
/// Scans actors of kind `0x1A3` first and kind `0x1A4` afterwards with
/// `0x80162D50(kind, previous)`, comparing the variant byte at the search key
/// `+0x600` against `+0x39C` of the first family and `+0x3E2` of the second.
///
/// # Original
/// - Ghidra: `FUN_80aba9f0` at `0x80ABA9F0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aba9f0_FUN_80aba9f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `test_lift` actor providing the `+0x600` keyword.
///
/// # Returns
/// The matching actor, or `0` when neither family has one.
///
/// # Side effects
/// Iterates the global actor lists.
///
/// # Safety
/// Every candidate must be a live actor of the queried kind.
///
/// # Confidence
/// medium - the two kind ids, the two byte offsets and the iteration are
/// literal; the semantic of the keyword byte is not established.
pub unsafe fn find_matching_actor_80aba9f0(actor: usize) -> usize {
    let keyword = DaEnLiftRotHalf::at(actor).variant();
    let mut candidate = 0usize;
    loop {
        candidate = call2(FN_80162D50, 0x1A3, candidate as u32) as usize;
        if candidate == 0 {
            let mut fallback = 0usize;
            loop {
                fallback = call2(FN_80162D50, 0x1A4, fallback as u32) as usize;
                if fallback == 0 {
                    return 0;
                }
                if keyword == DaEnLiftRotHalfFallback::at(fallback as usize).unk_3e2() {
                    return fallback;
                }
            }
        }
        if keyword == DaEnLiftRotHalfCandidate::at(candidate as usize).unk_39c() {
            return candidate;
        }
    }
}

/// Frame entry that re-snapshots the followed rig.
///
/// Looks the rig up with [`find_matching_actor_80aba9f0`] and hands it to [`cache_followed_actor_position_80abac40`].
///
/// # Original
/// - Ghidra: `FUN_80abaa80` at `0x80ABAA80` (56 bytes)
/// - Symbol: `daEnLiftRotHalf_c::initializeState_CreateWait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abaa80_FUN_80abaa80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `test_lift` actor.
///
/// # Side effects
/// Rewrites the `+0x5E4..+0x5FE` snapshot and the model transform.
///
/// # Safety
/// Same requirements as [`cache_followed_actor_position_80abac40`].
///
/// # Confidence
/// high - both calls are literal.
pub unsafe fn initialize_state_create_wait(actor: usize) {
    let record = crate::platform::in_frame(crate::platform::rel(0x80AB_A9F0u32), || find_matching_actor_80aba9f0(actor));
    crate::platform::in_frame(crate::platform::rel(0x80AB_AC40u32), || cache_followed_actor_position_80abac40(actor, record));
}

/// Same re-snapshot as [`initialize_state_create_wait`], plus a release switch.
///
/// After the snapshot, a non-zero cached record word at `+0x5F0` selects the
/// state descriptor at `0x80B755D0` through the class vtable slot `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_80abaad0` at `0x80ABAAD0` (96 bytes)
/// - Symbol: `daEnLiftRotHalf_c::executeState_CreateWait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abaad0_FUN_80abaad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `test_lift` actor.
///
/// # Side effects
/// Rewrites the snapshot and may switch state.
///
/// # Safety
/// Same requirements as [`cache_followed_actor_position_80abac40`]; the class vtable must be valid.
///
/// # Confidence
/// high - the guard and both arguments of the state switch are literal.
pub unsafe fn execute_state_create_wait(actor: usize) {
    let record = crate::platform::in_frame(crate::platform::rel(0x80AB_A9F0u32), || find_matching_actor_80aba9f0(actor));
    crate::platform::in_frame(crate::platform::rel(0x80AB_AC40u32), || cache_followed_actor_position_80abac40(actor, record));
    if DaEnLiftRotHalf::at(actor).child_id() != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(W101_DAT_80B755D0) as u32,
        );
    }
}

// --- 125g. `0x80ABAB50` lift-orbit and direction publish ---------------------

/// Orbits a child actor and publishes the local direction pair.
///
/// The child is resolved from `+0x5F0`, its position cached in
/// `+0x5E4/0x5E8/0x5EC` and its heading in `+0x5FE`. The actor's heading is
/// that plus `+0x5FC`; x/y are the cached child point plus `+0x5F8 * (cos, sin)`.
/// `0x80ABA950` republishes the same pair into `+0x5D0/+0x5D4`, `+0x5C4` mirrors
/// the heading by a quarter turn, and the sub-object at `+0x584` receives virtual
/// slot `0x0C` with the same `r * sin` still live in `f1`.
///
/// # Original
/// - Ghidra: `FUN_80abab50` at `0x80ABAB50` (236 bytes)
/// - Symbol: `daEnLiftRotHalf_c::executeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abab50_FUN_80abab50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the rotating lift half; `+0x5F0` the child id, `+0x5F8` the radius,
///   `+0x5FC` the heading delta, `+0x584` the receiving half-node.
///
/// # Side effects
/// Writes the position, `+0x5E4..+0x5EC`, `+0x104`, `+0x5FE`, `+0x5D0/0x5D4`
/// (through `0x80ABA950`), `+0x5C4`, then dispatches one virtual call.
///
/// # Safety
/// The child id must resolve and the `+0x584` vtable must be live. `0x80ABA950`
/// is untranslated and is called by its analysis address.
///
/// # Confidence
/// high - every store, both trig calls and the vtable slot are literal; the
/// untranslated helper is documented by `docs/SPEC_WAVE142_ENEMIES.md` and its
/// result is carried into `f1` exactly as the raw stream leaves it.
pub unsafe fn execute_state_move_80abab50(this: usize) {
    let child = call1(W141_FN_80162D00, DaEnLiftRotHalf::at(this).child_id()) as usize;
    DaEnLiftRotHalf::at(this).set_cached_point_x(DBaseActor::at(child).pos().x());
    DaEnLiftRotHalf::at(this).set_cached_point_y(DBaseActor::at(child).pos().y());
    DaEnLiftRotHalf::at(this).set_cached_point_z(DBaseActor::at(child).pos().z());

    let child_heading = DBaseActor::at(child).angle().z();
    DaEnLiftRotHalf::at(this).set_child_heading((child_heading as u16) as i16);
    let heading = child_heading.wrapping_add(DaEnLiftRotHalf::at(this).heading_offset());
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((heading as u16) as i16);

    let angle = (heading as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2FFA0));
    let cos = w141_cos16(angle);
    let radius = DaEnLiftRotHalf::at(this).radius();
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(DaEnLiftRotHalf::at(this).cached_point_x() + radius * cos);
    let heading = DBaseActor::at(this).angle().z();
    let angle = (heading as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2FFA0));
    let sin = w141_sin16(angle);
    let radius = DaEnLiftRotHalf::at(this).radius();
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(DaEnLiftRotHalf::at(this).cached_point_y() + radius * sin);

    // The publisher leaves the new sine component in f1 for the virtual call.
    let publish = platform::guest_fn!(crate::platform::rel(W143_FN_80ABA950), fn(u32) -> f64);
    let sine_component = publish(this as u32);
    let heading = DBaseActor::at(this).angle().z();
    DaEnLiftRotHalf::at(this).set_heading_quarter_turn(heading.wrapping_add(0x4000) as u16);
    let vtable = platform::read_u32(this + 0x584) as usize;
    let entry = platform::read_u32(vtable + 0x0C) as usize;
    let update = platform::guest_fn!(entry, fn(u32, u32, f64) -> u32);
    let _ = update((this + 0x584) as u32, heading as i32 as u32, sine_component);
}

// --- 126b.6 `0x80ABA950` radius/heading publisher ----------------------------

/// Publishes `radius * cos` and `radius * sin` of the actor's own heading.
///
/// The radius `+0x5F8` is mirrored along the `s16` heading `+0x104`: the sine
/// product lands in `+0x5D4` and the cosine product in `+0x5D0`. Nothing writes
/// z or the radius.
///
/// # Original
/// - Ghidra: `FUN_80aba950` at `0x80ABA950` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aba950_FUN_80aba950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnLiftRotHalf_c` actor; `+0x104` the `s16` heading,
///   `+0x5F8` the `f32` radius.
///
/// # Side effects
/// Writes `+0x5D4` (sine) then `+0x5D0` (cosine); calls `0x80237C40` and
/// `0x80237BD0`. The two `stfs` after the register restores target dead stack
/// slots and are not observable.
///
/// # Safety
/// None beyond the `this` pointer.
///
/// # Confidence
/// high - both trig calls, the two store offsets and the radius reads are
/// literal; the `f31` park across the sine is the documented spill pair.
pub unsafe fn update_lift_rot_half_radius_80aba950(this: usize) {
    let heading = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2FFA0));
    let radius = DaEnLiftRotHalf::at(this).radius();
    let cos = w141_cos16(heading);
    let sin = w141_sin16(heading);

    DaEnLiftRotHalf::at(this).set_radius_sin(radius * sin);
    DaEnLiftRotHalf::at(this).set_radius_cos(radius * cos);
}

// --- 135c.3 `0x80ABA5B0` sized free helper -----------------------------------

/// Releases a sized allocation and returns the pointer it was given.
///
/// The free runs only when the pointer is non-null and the count is positive;
/// the pointer itself is always returned, which is the shape the surrounding
/// class skeleton relies on.
///
/// # Original
/// - Ghidra: `FUN_80aba5b0` at `0x80ABA5B0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aba5b0_FUN_80aba5b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: allocation to release.
/// - `count`: element count; the free is skipped for `0` and negatives.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280` when both guards pass.
///
/// # Safety
/// `this` must be a live allocation owned by the caller.
///
/// # Confidence
/// medium - both guards, the call and the returned register are literal; the
/// identity of `0x802B9280` as the allocator's free is inferred from its other
/// call sites in this module.
pub unsafe fn free_when_flagged_80aba5b0(this: u32, count: i32) -> u32 {
    if this != 0 && count > 0 {
        let _ = call2(FN_802B9280, this, count as u32);
    }
    this
}

// --- 135c.4 `0x80ABA5F0` sized free helper (duplicate) -----------------------

/// Second copy of the sized free helper at [`free_when_flagged_80aba5b0`].
///
/// # Original
/// - Ghidra: `FUN_80aba5f0` at `0x80ABA5F0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aba5f0_FUN_80aba5f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: allocation to release.
/// - `count`: element count; the free is skipped for `0` and negatives.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280` when both guards pass.
///
/// # Safety
/// `this` must be a live allocation owned by the caller.
///
/// # Confidence
/// medium - the body is byte-identical to [`free_when_flagged_80aba5b0`]; only the free
/// callee's identity is inferred.
pub unsafe fn free_when_flagged_80aba5f0(this: u32, count: i32) -> u32 {
    if this != 0 && count > 0 {
        let _ = call2(FN_802B9280, this, count as u32);
    }
    this
}


/// Registers the two `daEnLiftRotHalf_c` states.
///
/// States, in link order: `Create` and `Move`. Both share vtable
/// `0x80B56F28` and callback `0x80ABB3D0`.
///
/// # Original
/// - Ghidra: `FUN_80abb210` at `0x80ABB210` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb210_FUN_80abb210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates two `fState` records and link nodes; pushes each onto the global
/// state list.
///
/// # Safety
/// Writable BSS and data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - both `daEnLiftRotHalf_c::StateID_*` strings appear verbatim.
pub unsafe fn register_lift_rot_half_states() {
    register_state(
        crate::platform::rel(0x80B7_5580),
        crate::platform::rel(0x80B7_5590),
        crate::platform::rel(0x80B5_6EE0),
        crate::platform::rel(0x80B5_6F28),
        crate::platform::rel(0x80B5_6E98),
        crate::platform::rel(0x80AB_B3D0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_55C0),
        crate::platform::rel(0x80B7_55D0),
        crate::platform::rel(0x80B5_6F08),
        crate::platform::rel(0x80B5_6F28),
        crate::platform::rel(0x80B5_6EBC),
        crate::platform::rel(0x80AB_B3D0),
        None,
    );
}

/// Deleting destructor shared by the two `daEnLiftRotHalf_c` state records.
///
/// [`register_lift_rot_half_states`] installs this address as the callback of
/// the `Create` and `Move` states, and the registry drain calls it as
/// `(state, -1)`, which is why the pattern is the engine's
/// "destroy then free" pair `0x8015F800`/`0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80abb3d0` at `0x80ABB3D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb3d0_FUN_80abb3d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to destroy.
/// - `free_flag`: when positive, the storage is released after the base
///   destructor.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base destructor and may free the object.
///
/// # Safety
/// `this` must be null or a constructed object of the class that owns the
/// `0x8015F800` destructor.
///
/// # Confidence
/// high - the guard, the two calls and the return are literal, and the caller
/// (the state registry drain) fixes the role.
pub unsafe fn destroy_lift_rot_half_state_80abb3d0(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if free_flag > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Snapshot of the followed rig into the `+0x5E4` block, with the model
/// re-placed toward it.
///
/// Copies the record's x/z/y at `+0xAC..+0xB4`, stores the record's first word (its id) at
/// `+0x5F0`, copies its heading `+0x104` into `+0x5FE`, and computes the
/// horizontal distance at `+0x5F8`. The heading at `+0x104` is the `atan2` of
/// the negated delta pair, and `+0x5FC` keeps the relative angle (the
/// result minus the copied heading). The `0x800DB180` animator receives `0.0`, `0.0`,
/// `8.0 + distance`, half the `+0x5F4` period as rate, `-1.0` times that rate,
/// the `+0x584` holder, the actor and the new heading.
///
/// # Original
/// - Ghidra: `FUN_80abac40` at `0x80ABAC40` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abac40_FUN_80abac40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `test_lift` actor.
/// - `record`: rig returned by [`find_matching_actor_80aba9f0`], or zero to do nothing.
///
/// # Side effects
/// Writes ten fields, then the `+0x584` animator.
///
/// # Safety
/// `record` must be zero or a live actor readable through `+0x104`.
///
/// # Confidence
/// medium - all reads, constants and the ten-argument call are literal; the
/// `atan2`-shaped helper is identified by its argument pair and result use.
pub unsafe fn cache_followed_actor_position_80abac40(actor: usize, record: usize) {
    if record != 0 {
        DaEnLiftRotHalf::at(actor).set_child_id(ActUnk80abac40Record::at(record).unk_0());
        let mut target_x = DBaseActor::at(record).pos().x();
        DaEnLiftRotHalf::at(actor).set_cached_point_x(target_x);
        let mut target_z = DBaseActor::at(record).pos().y();
        target_x -= DBaseActor::at(actor).pos().x();
        DaEnLiftRotHalf::at(actor).set_cached_point_y(target_z);
        target_z -= DBaseActor::at(actor).pos().y();
        DaEnLiftRotHalf::at(actor).set_cached_point_z(DBaseActor::at(record).pos().z());
        DaEnLiftRotHalf::at(actor).set_child_heading((DBaseActor::at(record).angle().z()) as i16);

        let distance = call1_f64_ret_f32(
            FN_802BE470,
            (target_x * target_x + target_z * target_z) as f64,
        );
        DaEnLiftRotHalf::at(actor).set_radius(distance);

        let target_heading = call2_f64_f64(W101_FN_80237ED0, -target_z as f64, -target_x as f64)
            as i32 as i16;
        let copied = DaEnLiftRotHalf::at(actor).child_heading();
        let relative = target_heading.wrapping_sub(copied);
        let absolute = copied.wrapping_add(relative);
        DaEnLiftRotHalf::at(actor).set_heading_offset((relative as u16) as i16);

        let period = DaEnLiftRotHalf::at(actor).period() * read_f32(crate::platform::rel(W101_DAT_80B2FF90));
        DBaseActor::at(actor).angle().set_x((0) as i16);
        DBaseActor::at(actor).angle().set_y((0) as i16);
        DBaseActor::at(actor).angle().set_z((absolute as u16) as i16);
        DaEnLiftRotHalf::at(actor).set_layer_copy(DActor::at(actor).layer());
        w101_call10_f64x5(
            W101_FN_800DB180,
            read_f32(crate::platform::rel(W101_DAT_80B2FFA4)) as f64,
            read_f32(crate::platform::rel(W101_DAT_80B2FFA4)) as f64,
            (read_f32(crate::platform::rel(W101_DAT_80B2FFA8)) + distance) as f64,
            period as f64,
            (read_f32(crate::platform::rel(W101_DAT_80B2FFAC)) * period) as f64,
            (actor + 0x584) as u32,
            actor as u32,
            absolute as i32 as u32,
            1,
            0,
        );
        call1(W101_FN_800DAE80, (actor + 0x584) as u32);
    }
}

/// Destructor of the `test_lift` actor.
///
/// Tears down the two controller records at `+0x65C` and `+0x620`, the
/// `+0x584` animator, the `+0x544` holder and the `+0x524` model block, and
/// releases the allocation for a positive `free`.
///
/// # Original
/// - Ghidra: `FUN_80abad60` at `0x80ABAD60` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abad60_FUN_80abad60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: actor to destroy; zero is accepted and returned unchanged.
/// - `free`: when greater than zero, the allocation is released.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Destroys five sub-objects and possibly frees memory.
///
/// # Safety
/// `object` must be a constructed `test_lift` actor or zero.
///
/// # Confidence
/// high - the whole teardown chain is explicit; the three additional null
/// re-tests cannot fail for a non-null base.
pub unsafe fn destroy_lift_rot_half_actor_80abad60(object: usize, free: i32) -> usize {
    if object != 0 {
        if (object as u32).wrapping_add(0x604) != 0 {
            if (object as u32).wrapping_add(0x644) != 0 && (object as u32).wrapping_add(0x65C) != 0
            {
                // observed: the export re-tests `object + 0x65C`, `object + 0x620` and
                // the two holder offsets against null; none can wrap here.
                call2(W101_FN_8015F9F0, (object + 0x65C) as u32, 0);
            }
            if (object as u32).wrapping_add(0x608) != 0 && (object as u32).wrapping_add(0x620) != 0
            {
                call2(W101_FN_8015F9F0, (object + 0x620) as u32, 0);
            }
        }
        if (object as u32).wrapping_add(0x584) != 0 {
            call2(FN_800DAE00, (object + 0x584) as u32, 0);
        }
        call2(FN_80169D20, (object + 0x544) as u32, 0xFFFF_FFFF);
        call2(FN_80069060, (object + 0x524) as u32, 0xFFFF_FFFF);
        call2(FN_80095130, object as u32, 0);
        if free > 0 {
            call1(FN_80162920, object as u32);
        }
    }
    object
}

// --- 135c.5 `0x80ABB1B0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC` with the `+0x18` adjust.
///
/// The raw stream stages `r3 = r4`, keeps `r4` and `r5 = r3`, and sets the
/// hidden `r12` (the this-adjust operand of `0x802DCBFC`) to `param_1 + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80abb1b0` at `0x80ABB1B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb1b0_FUN_80abb1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x18` sub-object is being released.
/// - `param_2`: forwarded destructor argument, used as both memory words.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `interface_call` models the hidden `r12` operand; `param_1 + 0x18` must
/// be a valid sub-object.
///
/// # Confidence
/// medium - the visible call and the `+0x18` adjust are literal; the hidden
/// register is not passed by this translation.
pub unsafe fn call_interface_slot_18_80abb1b0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 135c.6 `0x80ABB1E0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC` with the `+0x0C` adjust.
///
/// Same shape as [`call_interface_slot_18_80abb1b0`], but the hidden `r12` operand is
/// `param_1 + 0x0C`, so the two bodies belong to different sub-objects.
///
/// # Original
/// - Ghidra: `FUN_80abb1e0` at `0x80ABB1E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb1e0_FUN_80abb1e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x0C` sub-object is being released.
/// - `param_2`: forwarded destructor argument, used as both memory words.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `interface_call` models the hidden `r12` operand; `param_1 + 0x0C` must
/// be a valid sub-object.
///
/// # Confidence
/// medium - the visible call and the `+0x0C` adjust are literal; the hidden
/// register is not passed by this translation.
pub unsafe fn call_interface_slot_c_80abb1e0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0xc);
}
