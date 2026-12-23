//! `daEnBirikyuMaker_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{BirikyuMakerSpawn, DBaseActor, DaEnBirikyuMaker, FBase};

/// Class vtable installed at +0x60 by the allocating constructor (da_en_birikyu_maker_c_class_init).
const CLASS_VT: usize = 0x80B3_7D08;
/// Float 16.0 multiplying (spawn nibble + 1) to give the spawn period (da_en_birikyu_maker_create).
const PERIOD_SCALE: usize = 0x80B2_B530;
/// Double 2^52 bias used to convert the spawn nibble to float (da_en_birikyu_maker_create).
const INT_BIAS_F64: usize = 0x80B2_B538;
/// Zero word copied into the spawn timer when the state-0 spawn succeeds (birikyu_maker_step_spawn_timer_80a1b300).
const TIMER_ZERO: usize = 0x80B2_B580;
/// Module data at `0x80B2_B540`.
const TABLE_80B2B540: usize = 0x80B2_B540;


/// Allocating constructor of the `0x630`-byte actor.
///
/// Allocates `0x630` bytes, runs the base constructor, installs class vtable
/// `0x80B37D08`, initialises the model-transform object at `+0x524` through
/// `0x800C0D70`, and clears the state word at `+0x610`.
///
/// # Original
/// - Ghidra: `FUN_80a1ada0` at `0x80A1ADA0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ada0_FUN_80a1ada0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x630` bytes and builds one transform sub-object.
///
/// # Safety
/// The heap and the base constructor `0x80094E80` must be usable.
///
/// # Confidence
/// high - the size, the vtable, the transform offset and the zero store are
/// all literal.
pub unsafe fn da_en_birikyu_maker_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x630) as usize;
    let base_maker = DaEnBirikyuMaker::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(CLASS_VT as u32));
        call1(D_LINE_MNG_CT, base_maker.model_transform_addr());
        base_maker.set_state(0);
    }
    base
}

/// First of four byte-identical release wrappers of the `0x630` block.
///
/// The export calls `0x802B9280` without printing an argument; the object
/// pointer is the only plausible operand, but it is not tracked, so the call is
/// kept as `call0` and the free target stays `// unknown:`.
///
/// # Original
/// - Ghidra: `FUN_80a1ae40` at `0x80A1AE40` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ae40_FUN_80a1ae40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object to release.
/// - `free_flag`: when positive, `0x802B9280` runs.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// May free the object.
///
/// # Safety
/// `object` must be null or an allocation of the matching class.
///
/// # Confidence
/// medium - the guard and the call are literal; the freed pointer is dropped by
/// the export, exactly as recorded for [`free_when_flagged_80abb5e0`].
pub unsafe fn release_object_and_free_80a1ae40(object: usize, free_flag: i32) -> usize {
    if object != 0 && free_flag > 0 {
        // unknown: the export prints 0x802B9280 with no argument.
        call1(DL, object as u32);
    }
    object
}

/// Second copy of [`release_object_and_free_80a1ae40`].
///
/// # Original
/// - Ghidra: `FUN_80a1ae80` at `0x80A1AE80` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ae80_FUN_80a1ae80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object to release.
/// - `free_flag`: when positive, `0x802B9280` runs.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// May free the object.
///
/// # Safety
/// `object` must be null or an allocation of the matching class.
///
/// # Confidence
/// medium - identical to [`release_object_and_free_80a1ae40`]; the argument is still dropped.
pub unsafe fn release_object_and_free_80a1ae80(object: usize, free_flag: i32) -> usize {
    if object != 0 && free_flag > 0 {
        // unknown: the export prints 0x802B9280 with no argument.
        call1(DL, object as u32);
    }
    object
}

/// Third copy of [`release_object_and_free_80a1ae40`].
///
/// # Original
/// - Ghidra: `FUN_80a1aec0` at `0x80A1AEC0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1aec0_FUN_80a1aec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object to release.
/// - `free_flag`: when positive, `0x802B9280` runs.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// May free the object.
///
/// # Safety
/// `object` must be null or an allocation of the matching class.
///
/// # Confidence
/// medium - identical to [`release_object_and_free_80a1ae40`]; the argument is still dropped.
pub unsafe fn free_object_if_flag_positive_80a1aec0(object: usize, free_flag: i32) -> usize {
    if object != 0 && free_flag > 0 {
        // unknown: the export prints 0x802B9280 with no argument.
        call1(DL, object as u32);
    }
    object
}

/// Fourth copy of [`release_object_and_free_80a1ae40`].
///
/// # Original
/// - Ghidra: `FUN_80a1af00` at `0x80A1AF00` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1af00_FUN_80a1af00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object to release.
/// - `free_flag`: when positive, `0x802B9280` runs.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// May free the object.
///
/// # Safety
/// `object` must be null or an allocation of the matching class.
///
/// # Confidence
/// medium - identical to [`release_object_and_free_80a1ae40`]; the argument is still dropped.
pub unsafe fn release_object_and_free_80a1af00(object: usize, free_flag: i32) -> usize {
    if object != 0 && free_flag > 0 {
        // unknown: the export prints 0x802B9280 with no argument.
        call1(DL, object as u32);
    }
    object
}

/// Spawn initialiser of the `0x630`-byte actor.
///
/// Copies the world position `+0xAC..+0xB4` to the cached spawn point
/// `+0x624..+0x62C`, writes `16.0 * (spawn_nibble + 1)` to the `+0x620` period,
/// then runs the placement [`birikyu_maker_init_line_follow_from_param_table_80a1b060`] and the mask builder
/// [`birikyu_maker_build_active_slot_masks_80a1b0d0`].
///
/// The export declares the callee `void FUN_80a1b060(void)` although its body
/// reads `param_1`; the actor is passed here. The same happens at
/// [`birikyu_maker_step_spawn_timer_80a1b300`]'s call to [`birikyu_maker_spawn_object_0x8e_80a1b3f0`].
///
/// # Original
/// - Ghidra: `FUN_80a1af40` at `0x80A1AF40` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1af40_FUN_80a1af40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: constructed `0x630`-byte actor.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Writes three position words and the `+0x620` period; runs two helpers.
///
/// # Safety
/// The actor and its `+0x524` transform object must be constructed.
///
/// # Confidence
/// medium - every field and the `2^52` idiom are literal; the argument of
/// `0x80A1B060` is dropped by the export and restored here.
pub unsafe fn da_en_birikyu_maker_create(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let maker = DaEnBirikyuMaker::at(actor);
    maker.spawn_point().set_x(body.pos().x());
    maker.spawn_point().set_y(body.pos().y());
    maker.spawn_point().set_z(body.pos().z());

    let nibble = ((fbase.params() >> 8) & 0xF) as u64 + 1;
    let biased = f64::from_bits((0x4330_0000u64 << 32) | nibble);
    let scale = read_f32(crate::platform::rel(PERIOD_SCALE));
    let period = scale * ((biased - read_f64(crate::platform::rel(INT_BIAS_F64))) as f32);
    maker.set_spawn_period(period);

    platform::in_frame(crate::platform::rel(0x80A1_B060u32), || birikyu_maker_init_line_follow_from_param_table_80a1b060(actor));
    platform::in_frame(crate::platform::rel(0x80A1_B0D0u32), || birikyu_maker_build_active_slot_masks_80a1b0d0(actor));
    1
}

/// Places the `+0x524` model transform from the cached spawn point.
///
/// The first argument of `0x800C10F0` is entry
/// `((word >> 22) & 0x1C) + ((word >> 11) & 0x20)` of the sixteen-float table
/// at `0x80B2B540` (`1.0, 1.5, 2.0, 3.0, 0.25, 0.5, 0.75, 2.5` and their
/// negatives), the same byte-offset selector used by [`line_birikyu_init_line_follow_from_params_80abc770`].
///
/// # Original
/// - Ghidra: `FUN_80a1b060` at `0x80A1B060` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1b060_FUN_80a1b060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x630`-byte actor with the `+0x524` transform and `+0xAC`/`+0xB0`
///   position pair.
///
/// # Side effects
/// Writes the transform through `0x800C10F0` and commits it with
/// `0x800C1580`.
///
/// # Safety
/// The transform object must be initialised.
///
/// # Confidence
/// medium - the table, index and both calls are literal; the meaning of the
/// selected value is inferred from the identical call in [`line_birikyu_init_line_follow_from_params_80abc770`].
pub unsafe fn birikyu_maker_init_line_follow_from_param_table_80a1b060(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let maker = DaEnBirikyuMaker::at(actor);
    let word = fbase.params();
    let offset = (((word >> 22) & 0x1C) + ((word >> 11) & 0x20)) as usize;
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
    ]);

    call5_f64(
        D_LINE_MNG_INIT,
        read_f32(crate::platform::rel(TABLE_80B2B540) + offset) as f64,
        maker.model_transform_addr(),
        position.as_mut_ptr() as u32,
        0,
        0,
    );
    call1(FN_800C1580, maker.model_transform_addr());
}

/// Builds the two active-slot masks at `+0x614`/`+0x616`.
///
/// Both halfwords start as `0xFFFF`; the loop clears bits `0..count`, where
/// `count = ((word >> 12) & 0xF) + 1`. The eight-way unrolled blocks in the
/// export are the compiler's form of the same clear loop.
///
/// # Original
/// - Ghidra: `FUN_80a1b0d0` at `0x80A1B0D0` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1b0d0_FUN_80a1b0d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x630`-byte actor; the spawn word at `+4` holds the count.
///
/// # Side effects
/// Writes both halfword masks.
///
/// # Safety
/// The actor must be writable. The two `0x802DCDxx` addresses in the export
/// are the function's own prologue/epilogue fragments, not calls.
///
/// # Confidence
/// high - the count nibble, the complement masks and the two stores are
/// literal; the unroll is equivalent to the loop below.
pub unsafe fn birikyu_maker_build_active_slot_masks_80a1b0d0(actor: usize) {
    let fbase = FBase::at(actor);
    let maker = DaEnBirikyuMaker::at(actor);
    let count = ((fbase.params() >> 12) & 0xF) + 1;
    // unknown: the two masks gate an external slot array; the body only shows
    // that bits 0..count are cleared.
    let mut mask: u16 = 0xFFFF;
    let mut bit = 0u32;
    while bit < count {
        mask &= !(1u16 << bit);
        bit += 1;
    }
    maker.set_active_slots_a(mask);
    maker.set_active_slots_b(mask);
}

/// Reads the `+0x524` model transform position back into `+0xAC`/`+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80a1b280` at `0x80A1B280` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1b280_FUN_80a1b280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x630`-byte actor.
///
/// # Side effects
/// Writes the two position words.
///
/// # Safety
/// The transform object at `+0x524` must be initialised.
///
/// # Confidence
/// high - the three calls and both stores are literal, matching
/// [`read_star_transform_80b07350`].
pub unsafe fn birikyu_maker_move_along_line_80a1b280(actor: usize) {
    let body = DBaseActor::at(actor);
    let maker = DaEnBirikyuMaker::at(actor);
    call1(D_LINE_MNG_MOVE, maker.model_transform_addr());
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        D_LINE_MNG_GET_POS,
        position.as_mut_ptr() as u32,
        maker.model_transform_addr(),
    );
    body.pos().set_y(f32::from_bits(position[1]));
    body.pos().set_x(f32::from_bits(position[0]));
}

/// Three-state spawn timer of the `0x630`-byte actor.
///
/// State `0` spawns immediately and seeds the `+0x61C` timer with the zero word
/// at `0x80B2B580`. State `1` advances the timer by the length of the `+0xC4`
/// speed vector and, once it reaches the `+0x620` period, spawns and saves the
/// frame count in `+0x61A`. Any other state counts `+0x618` down to zero,
/// restores it from `+0x61A` and spawns again.
///
/// # Original
/// - Ghidra: `FUN_80a1b300` at `0x80A1B300` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1b300_FUN_80a1b300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x630`-byte actor; state at `+0x610`, timer at `+0x61C`, period
///   at `+0x620`, count at `+0x618`.
///
/// # Returns
/// `1` when a spawn happened on this call, `0` otherwise.
///
/// # Side effects
/// May spawn one object and writes the timer/count fields.
///
/// # Safety
/// The actor must be constructed and the `+0xC4` vector readable.
///
/// # Confidence
/// medium - the three arms and every store are literal; `0x801C14C0` is the
/// established vector-length helper, and the dropped argument of
/// `0x80A1B3F0` is restored here.
pub unsafe fn birikyu_maker_step_spawn_timer_80a1b300(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let maker = DaEnBirikyuMaker::at(actor);
    let mut spawned = 0;
    let state = maker.state();
    if state == 0 {
        let object = platform::in_frame(crate::platform::rel(0x80A1_B3F0u32), || birikyu_maker_spawn_object_0x8e_80a1b3f0(actor));
        if object != 0 {
            spawned = 1;
            maker.set_spawn_count(0);
            maker.set_spawn_timer(f32::from_bits(platform::read_u32(crate::platform::rel(TIMER_ZERO))));
        }
    } else if state == 1 {
        let count = maker.spawn_count().wrapping_add(1);
        maker.set_spawn_count(count);

        let delta = call1_ret_f32(PSVEC_MAG, body.pos_change().addr) as f64;
        // inferred: +0xC4 is the actor's velocity vector; its length is the
        // distance accumulated per frame.
        let timer = (maker.spawn_timer() as f64 + delta) as f32;
        maker.set_spawn_timer(timer);

        if maker.spawn_period() <= timer && platform::in_frame(crate::platform::rel(0x80A1_B3F0u32), || birikyu_maker_spawn_object_0x8e_80a1b3f0(actor)) != 0 {
            spawned = 1;
            maker.set_spawn_count_reload(maker.spawn_count());
        }
    } else {
        let count = maker.spawn_count().wrapping_sub(1);
        maker.set_spawn_count(count);
        if count == 0 {
            maker.set_spawn_count(maker.spawn_count_reload());
            if platform::in_frame(crate::platform::rel(0x80A1_B3F0u32), || birikyu_maker_spawn_object_0x8e_80a1b3f0(actor)) != 0 {
                spawned = 1;
            }
        }
    }
    spawned
}

/// Spawns one object of id `0x8E` at the cached `+0x624` point.
///
/// The spawn word is `(word +4) & 0x7010001`. On success the new object is
/// handed to `0x80ABC610` together with the actor's class word, and the
/// actor's state word `+0x610` is copied to the object's `+0x820`.
///
/// # Original
/// - Ghidra: `FUN_80a1b3f0` at `0x80A1B3F0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1b3f0_FUN_80a1b3f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x630`-byte actor with the cached spawn point `+0x624..+0x62C`.
///
/// # Returns
/// The spawned object, or `0` when the spawner refused.
///
/// # Side effects
/// Allocates/spawns one object and writes its `+0x820` word.
///
/// # Safety
/// The spawner must accept id `0x8E`; the cached point must be valid.
///
/// # Confidence
/// medium - the id, mask, position and guard are explicit; the roles of
/// `0x80ABC610` and of the stored `+0x610` word are inferred from the call
/// shape.
pub unsafe fn birikyu_maker_spawn_object_0x8e_80a1b3f0(actor: usize) -> usize {
    let fbase = FBase::at(actor);
    let maker = DaEnBirikyuMaker::at(actor);
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        maker.spawn_point().x().to_bits(),
        maker.spawn_point().y().to_bits(),
        maker.spawn_point().z().to_bits(),
    ]);
    let object = call5(
        D_ACTOR_CONSTRUCT,
        0x8E,
        fbase.params() & 0x0701_0001,
        position.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;
    let spawned = BirikyuMakerSpawn::at(object as usize);

    // inferred: id 0x8E is the projectile/child actor this enemy fires.
    if object != 0 {
        call2(
            crate::platform::rel(W100_FN_80ABC610),
            object as u32,
            platform::read_u32(actor),
        );
        spawned.set_parent_state(maker.state() as u32);
    }
    object
}

/// Retires the actor when the `+0x616` marker is `0xFFFF`.
///
/// The `xori` / `cntlzw` / `rlwinm` triple is Metrowerks' materialisation of
/// `marker == 0xFFFF`; the port writes the same `1`/`0` mode word.
///
/// # Original
/// - Ghidra: `FUN_80a1b2e0` at `0x80A1B2E0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1b2e0_FUN_80a1b2e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x616` is the `u16` owner marker.
///
/// # Side effects
/// Tail-branches to `0x80064D10(this, marker == 0xFFFF ? 1 : 0)`.
///
/// # Safety
/// The actor must be live; the retire helper must be mapped.
///
/// # Confidence
/// high - the halfword offset, the `0xFFFF` compare and the tail target are
/// literal; Ghidra prints only the `countLeadingZeros` and loses the mask.
pub unsafe fn birikyu_maker_delete_actor_with_marker_flag_80a1b2e0(this: usize) {
    let maker = DaEnBirikyuMaker::at(this);
    let marker = maker.active_slots_b();
    let mode = if marker == 0xFFFF { 1u32 } else { 0 };
    let _ = call2(D_ACTOR_DELETE_ACTOR, this as u32, mode);
}
