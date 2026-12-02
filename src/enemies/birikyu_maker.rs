//! `daEnBirikyuMaker_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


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
pub unsafe fn fn_80a1ada0() -> usize {
    let base = call1(FN_801628C0, 0x630) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(W100_VT_80B37D08));
        call1(FN_800C0D70, (base + 0x524) as u32);
        platform::write_u32(base + 0x610, 0);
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
/// the export, exactly as recorded for [`fn_80abb5e0`].
pub unsafe fn fn_80a1ae40(object: usize, free_flag: i32) -> usize {
    if object != 0 && free_flag > 0 {
        // unknown: the export prints 0x802B9280 with no argument.
        call1(FN_802B9280, object as u32);
    }
    object
}

/// Second copy of [`fn_80a1ae40`].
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
/// medium - identical to [`fn_80a1ae40`]; the argument is still dropped.
pub unsafe fn fn_80a1ae80(object: usize, free_flag: i32) -> usize {
    if object != 0 && free_flag > 0 {
        // unknown: the export prints 0x802B9280 with no argument.
        call1(FN_802B9280, object as u32);
    }
    object
}

/// Third copy of [`fn_80a1ae40`].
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
/// medium - identical to [`fn_80a1ae40`]; the argument is still dropped.
pub unsafe fn fn_80a1aec0(object: usize, free_flag: i32) -> usize {
    if object != 0 && free_flag > 0 {
        // unknown: the export prints 0x802B9280 with no argument.
        call1(FN_802B9280, object as u32);
    }
    object
}

/// Fourth copy of [`fn_80a1ae40`].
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
/// medium - identical to [`fn_80a1ae40`]; the argument is still dropped.
pub unsafe fn fn_80a1af00(object: usize, free_flag: i32) -> usize {
    if object != 0 && free_flag > 0 {
        // unknown: the export prints 0x802B9280 with no argument.
        call1(FN_802B9280, object as u32);
    }
    object
}

/// Spawn initialiser of the `0x630`-byte actor.
///
/// Copies the world position `+0xAC..+0xB4` to the cached spawn point
/// `+0x624..+0x62C`, writes `16.0 * (spawn_nibble + 1)` to the `+0x620` period,
/// then runs the placement [`fn_80a1b060`] and the mask builder
/// [`fn_80a1b0d0`].
///
/// The export declares the callee `void FUN_80a1b060(void)` although its body
/// reads `param_1`; the actor is passed here. The same happens at
/// [`fn_80a1b300`]'s call to [`fn_80a1b3f0`].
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
pub unsafe fn fn_80a1af40(actor: usize) -> u32 {
    platform::write_u32(actor + 0x624, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x628, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x62C, platform::read_u32(actor + 0xB4));

    let nibble = ((platform::read_u32(actor + 4) >> 8) & 0xF) as u64 + 1;
    let biased = f64::from_bits((0x4330_0000u64 << 32) | nibble);
    let scale = read_f32(crate::platform::rel(W100_DAT_80B2B530));
    let period = scale * ((biased - read_f64(crate::platform::rel(W100_DAT_80B2B538))) as f32);
    platform::write_f32(actor + 0x620, period);

    platform::in_frame(crate::platform::rel(0x80A1_B060u32), || fn_80a1b060(actor));
    platform::in_frame(crate::platform::rel(0x80A1_B0D0u32), || fn_80a1b0d0(actor));
    1
}

/// Places the `+0x524` model transform from the cached spawn point.
///
/// The first argument of `0x800C10F0` is entry
/// `((word >> 22) & 0x1C) + ((word >> 11) & 0x20)` of the sixteen-float table
/// at `0x80B2B540` (`1.0, 1.5, 2.0, 3.0, 0.25, 0.5, 0.75, 2.5` and their
/// negatives), the same byte-offset selector used by [`fn_80abc770`].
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
/// selected value is inferred from the identical call in [`fn_80abc770`].
pub unsafe fn fn_80a1b060(actor: usize) {
    let word = platform::read_u32(actor + 4);
    let offset = (((word >> 22) & 0x1C) + ((word >> 11) & 0x20)) as usize;
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
    ]);

    call5_f64(
        FN_800C10F0,
        read_f32(crate::platform::rel(W100_TABLE_80B2B540) + offset) as f64,
        (actor + 0x524) as u32,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
    call1(FN_800C1580, (actor + 0x524) as u32);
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
pub unsafe fn fn_80a1b0d0(actor: usize) {
    let count = ((platform::read_u32(actor + 4) >> 12) & 0xF) + 1;
    // unknown: the two masks gate an external slot array; the body only shows
    // that bits 0..count are cleared.
    let mut mask: u16 = 0xFFFF;
    let mut bit = 0u32;
    while bit < count {
        mask &= !(1u16 << bit);
        bit += 1;
    }
    platform::write_u16(actor + 0x614, mask);
    platform::write_u16(actor + 0x616, mask);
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
/// [`fn_80b07350`].
pub unsafe fn fn_80a1b280(actor: usize) {
    call1(FN_800C1230, (actor + 0x524) as u32);
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        FN_800C12B0,
        position.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
    );
    platform::write_u32(actor + 0xB0, position[1]);
    platform::write_u32(actor + 0xAC, position[0]);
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
pub unsafe fn fn_80a1b300(actor: usize) -> u32 {
    let mut spawned = 0;
    let state = platform::read_i32(actor + 0x610);
    if state == 0 {
        let object = platform::in_frame(crate::platform::rel(0x80A1_B3F0u32), || fn_80a1b3f0(actor));
        if object != 0 {
            spawned = 1;
            platform::write_u16(actor + 0x618, 0);
            platform::write_u32(actor + 0x61C, platform::read_u32(crate::platform::rel(W100_DAT_80B2B580)));
        }
    } else if state == 1 {
        let count = platform::read_u16(actor + 0x618).wrapping_add(1);
        platform::write_u16(actor + 0x618, count);

        let delta = call1_ret_f32(W100_FN_801C14C0, (actor + 0xC4) as u32) as f64;
        // inferred: +0xC4 is the actor's velocity vector; its length is the
        // distance accumulated per frame.
        let timer = (read_f32(actor + 0x61C) as f64 + delta) as f32;
        platform::write_f32(actor + 0x61C, timer);

        if read_f32(actor + 0x620) <= timer && platform::in_frame(crate::platform::rel(0x80A1_B3F0u32), || fn_80a1b3f0(actor)) != 0 {
            spawned = 1;
            platform::write_u16(actor + 0x61A, platform::read_u16(actor + 0x618));
        }
    } else {
        let count = platform::read_u16(actor + 0x618).wrapping_sub(1);
        platform::write_u16(actor + 0x618, count);
        if count == 0 {
            platform::write_u16(actor + 0x618, platform::read_u16(actor + 0x61A));
            if platform::in_frame(crate::platform::rel(0x80A1_B3F0u32), || fn_80a1b3f0(actor)) != 0 {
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
pub unsafe fn fn_80a1b3f0(actor: usize) -> usize {
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(actor + 0x624),
        platform::read_u32(actor + 0x628),
        platform::read_u32(actor + 0x62C),
    ]);
    let object = call5(
        FN_80064610,
        0x8E,
        platform::read_u32(actor + 4) & 0x0701_0001,
        position.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;

    // inferred: id 0x8E is the projectile/child actor this enemy fires.
    if object != 0 {
        call2(
            crate::platform::rel(W100_FN_80ABC610),
            object as u32,
            platform::read_u32(actor),
        );
        platform::write_u32(object + 0x820, platform::read_u32(actor + 0x610));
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
pub unsafe fn fn_80a1b2e0(this: usize) {
    let marker = platform::read_u16(this + 0x616);
    let mode = if marker == 0xFFFF { 1u32 } else { 0 };
    let _ = call2(W140_FN_80064D10, this as u32, mode);
}
