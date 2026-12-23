//! `daWakiParabom_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Plays the `0x86` cue at a fresh `0x8074B8D0` slot position and advances the
/// three-slot cooldown chain at `+0x3D4`/`+0x3D8`.
///
/// # Original
/// - Ghidra: `FUN_8074bb00` at `0x8074BB00` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074bb00_FUN_8074bb00.c`
///
/// # Arguments
/// * `this` - owning actor; cooldown `+0x3D4`, hold timer `+0x3D8`, row
///   selector `+0x3E0`, recorded positions `+0x3E4`, volume point `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D8` and returns while it is positive. Otherwise resolves a
/// position with `0x8074B8D0`, plays cue `0x86` at `{x, +0xB0, 1500.0}` through
/// `0x80064610`, and - only when that call returns non-zero - decrements
/// `+0x3D4`. A count reaching `0` calls virtual `+0x394` slot `+0x18` with
/// `0x80831910`; otherwise it re-arms `+0x3D8` from `{60, 90, 120, 150}` at
/// `+0x3E0` and records `x` at `+0x3E4 + (3 - old) * 4`.
///
/// # Safety
/// `this` must be live, `+0x3E0` a valid index into the four-word table, and the
/// `+0x394` interface vtable valid when the count expires.
///
/// # Confidence
/// high - the table words, `0x807CE618 = 1500.0`, the `+0x3D4`/`+0x3D8`/`+0x3E0`
/// offsets and the virtual slot are literal. The gate is the return register of
/// `0x80064610`: the raw words at `0x8074BB7C..0x8074BB84` test `r3` right after
/// the call, while `fn_8074b880` (the same sound call) discards it, so the call
/// is emitted here directly with the identical `(0x86, 0, &point, 0, 0)`
/// argument list instead of through that void wrapper.
pub unsafe fn da_waki_parabom_execute_state_waki(this: usize) {
    // observed: the four words are stored at `r1+0x18`; `lwzx` reads
    // `r1 + 0x18 + row * 4` with no bounds check.
    let delays = crate::platform::GuestLocal::at_frame(0x18, [0x3Ci32, 0x5Ai32, 0x78i32, 0x96i32]);

    let hold = platform::read_i32(this + 0x3D8);
    if hold >= 1 {
        platform::write_i32(this + 0x3D8, hold - 1);
        return;
    }

    let x = platform::in_frame(crate::platform::rel(0x8074_B8D0u32), || fn_8074b8d0(this));
    // observed: the point is `r1 + 8` and goes to `bl 0x8074B880`, which
    // copies it to its own `r1 + 8` and spawns from there.
    let point = crate::platform::GuestLocal::at_frame(8, [
        x,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_E618)),
    ]);
    let point_ptr = point.as_ptr() as usize;
    let played = platform::in_frame(crate::platform::rel(0x8074_B880u32), || fn_8074b880(this, point_ptr));
    if played == 0 {
        return;
    }

    let old = platform::read_i32(this + 0x3D4);
    platform::write_i32(this + 0x3D4, old - 1);
    if old - 1 < 1 {
        let interface = platform::read_u32(this + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            this + 0x394,
            crate::platform::rel(0x8083_1910u32)
        );
    } else {
        let row = platform::read_u32(this + 0x3E0);
        platform::write_i32(
            this + 0x3D8,
            platform::read_i32((delays.as_ptr() as u32).wrapping_add(row << 2) as usize),
        );
        let back = (3 - old).wrapping_mul(4) as usize;
        platform::write_f32(this + back + 0x3E4, x);
    }
}


/// Allocates and constructs a member of the `0x3F8`-byte family.
///
/// Requests `0x3F8` bytes from `0x801628C0`, runs the shared base constructor
/// `0x80066FC0` and installs vtable `0x808116C0` at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_8074b590` at `0x8074B590` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b590_FUN_8074b590.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when allocation fails.
///
/// # Side effects
/// Allocates memory; calls `0x80066FC0`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - size, vtable and the null guard are explicit; only the class name is
/// `// unknown:`.
pub unsafe fn da_waki_parabom_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3F8) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0; the
        // sibling constructors pass the new object.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x8081_16C0));
    }
    object
}

/// Reports whether any active player lies inside the rectangle at `+0x3D0`.
///
/// The rectangle is rebuilt with `0x8008E890` using the low byte of `+0x3D0`
/// as the player index, then indices `0..3` are tested against it. The edge
/// tests are `left <= x < left + width` and `top <= y` with
/// `top - height < y`.
///
/// # Original
/// - Ghidra: `FUN_8074b770` at `0x8074B770` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b770_FUN_8074b770.c`
///
/// # Arguments
/// * `actor` - the owning actor; index word `+0x3D0`.
///
/// # Returns
/// `1` when a player is inside the rectangle, `0` otherwise.
///
/// # Side effects
/// One `0x8008E890` call and up to four `0x8005F900` calls.
///
/// # Safety
/// The view object, the actor and the player table must be valid.
///
/// # Confidence
/// medium - the arithmetic is literal; the rectangle's fourth float is used as
/// a height (`top - height`), which is inferred from the call shape.
pub unsafe fn fn_8074b770(actor: usize) -> u32 {
    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        platform::read_u32(actor + 0x3D0) & 0xFF,
        rect.as_mut_ptr() as u32
    );

    let mut index = 0u32;
    loop {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 {
            let x = platform::read_f32(player + 0xAC);
            let y = platform::read_f32(player + 0xB0);
            if rect[0] <= x
                && x < rect[0] + rect[2]
                && y <= rect[1]
                && rect[1] - rect[3] < y
            {
                return 1;
            }
        }

        index += 1;
        if index > 3 {
            return 0;
        }
    }
}

/// Plays sound cue `0x86` from a position copied out of a two-argument record.
///
/// The three words at `record + 0`, `+4`, `+8` are copied to a stack block and
/// passed to `0x80064610(0x86, 0, position, 0, 0)`.
///
/// # Original
/// - Ghidra: `FUN_8074b880` at `0x8074B880` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b880_FUN_8074b880.c`
///
/// # Arguments
/// * `_actor` - the receiver; the C never reads it.
/// * `position` - pointer to three words (`x`, `y`, `z`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80064610` call.
///
/// # Safety
/// `position..position+12` must be readable.
///
/// # Confidence
/// high - the copy and the five call arguments are literal.
pub unsafe fn fn_8074b880(_actor: usize, position: usize) -> u32 {
    let point = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(position),
        platform::read_u32(position + 4),
        platform::read_u32(position + 8),
    ]);
    // observed: the spawn's `r3` is left as this function's result.
    abi_call5!(0x8006_4610, 0x86, 0, point.as_ptr() as u32, 0, 0)
}

/// Reports whether a position is clear of the three recorded slot distances.
///
/// Iterates `3 - +(0x3D4)` times over consecutive floats starting at `+0x3E4`
/// (the loop advances the base pointer by four bytes). A value is rejected when
/// it is at least `0x807CE610` and within `0x807CE600 * 0x807CE5E8` of the
/// incoming x.
///
/// # Original
/// - Ghidra: `FUN_8074ba10` at `0x8074BA10` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ba10_FUN_8074ba10.c`
///
/// # Arguments
/// * `actor` - the owning actor; count at `+0x3D4`, floats at `+0x3E4`.
/// * `x` - pointer to the candidate x coordinate.
///
/// # Returns
/// `0` when a recorded distance already covers `x`, `1` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The actor and `x` must be readable.
///
/// # Confidence
/// medium - the loop, constants and arithmetic are literal; the meaning of the
/// three floats (spacing offsets) is inferred from the comparison.
pub unsafe fn fn_8074ba10(actor: usize, x: usize) -> u32 {
    let slots = 3 - platform::read_i32(actor + 0x3D4);
    if slots > 0 {
        let reference = platform::read_f32(x);
        let half = platform::read_f32(crate::platform::rel(0x807C_E600)) * platform::read_f32(crate::platform::rel(0x807C_E5E8));
        let floor = platform::read_f32(crate::platform::rel(0x807C_E610));
        for slot in 0..slots as usize {
            let value = platform::read_f32(actor + slot * 4 + 0x3E4);
            if floor <= value && reference - half <= value && value <= reference + half {
                return 0;
            }
        }
    }

    1
}

/// Releases the object through `0x8015F800` and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8074bf30` at `0x8074BF30` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074bf30_FUN_8074bf30.c`
///
/// # Arguments
/// * `state` - object to release, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, the heap free
/// `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object accepted by `0x8015F800`.
///
/// # Confidence
/// high - both guarded calls and the `mr r3,r30` return are literal.
pub unsafe fn s_f_state_virtual_id_da_waki_parabom_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Picks a random vertical slot that clears the actor's recorded distances.
///
/// The camera band behind `0x8042_9E00` supplies `low = +0x38` and
/// `span = +0x40`. The body forms `base = low + 0.25 * span` and
/// `range = (low + span - 32.0) - base` (`0x807CE5F8` = `0.25`,
/// `0x807CE5FC` = `32.0`), truncates `range / 48.0` (`0x807CE5E8` = `48.0`),
/// adds one and uses that as the exclusive bound of the RNG at `0x800B_2EE0`.
/// Each of at most 50 tries draws `slot` and probes
/// `24.0 + (base + 48.0 * slot)` (`24.0` is `0x807CE600 * 0x807CE5E8`, the same
/// half-window `fn_8074ba10` tests with) against the actor's recorded `+0x3E4`
/// distances; the first candidate that is not covered is returned. When all 50
/// draws collide the band midpoint `base + 0.5 * range` is returned instead.
///
/// # Original
/// - Ghidra: `FUN_8074b8d0` at `0x8074B8D0` (320 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b8d0_FUN_8074b8d0.c`
///
/// # Arguments
/// * `actor` - the owning actor; slot count at `+0x3D4` and the recorded
///   distances at `+0x3E4` (read by [`fn_8074ba10`]).
///
/// # Returns
/// A world coordinate that does not fall inside any recorded slot distance, or
/// the midpoint of the camera band when no draw succeeded.
///
/// # Side effects
/// Up to 50 calls to `0x800B_2EE0` (the RNG) and 50 calls to [`fn_8074ba10`];
/// the candidate is staged in a stack slot whose address is passed on.
///
/// # Safety
/// The camera pointer at `0x8042_9E00` must be live and `actor` must be a
/// readable actor with a valid `+0x3D4`/`+0x3E4` record block.
///
/// # Confidence
/// high - the offsets, both constants of the band, the 50-try bound, the
/// `fctiwz` truncation, the RNG argument and both return paths were read from
/// the raw words. The `psq_st`/`psq_l f27..f31` pairs are scalar `f32` spills
/// of the callee-saved registers and the `ldexpf`/`unaff_GQR0` blocks are the
/// usual GQR0 compiler noise, so neither is modelled; the
/// `0x43300000`/`xoris 0x8000` dance is the plain `u32 -> f32` conversion of
/// the RNG result (the magic subtracts `0x807CE608` = `2^52 + 2^31`, which is
/// exactly representable and cancels bit-for-bit). Only the role of the
/// `+0x38`/`+0x40` camera fields is inferred from the neighbouring actors.
pub unsafe fn fn_8074b8d0(actor: usize) -> f32 {
    let view = platform::read_u32(0x8042_9E00) as usize;
    let low = platform::read_f32(view + 0x38);
    let span = platform::read_f32(view + 0x40);
    let base = low + 0.25f32 * span;
    let range = (low + span - 32.0f32) - base;
    // `fdivs` + `fctiwz` + `addi r29,r3,1`: truncating conversion, then +1.
    let bound = ((range / 48.0f32) as i32).wrapping_add(1) as u32;
    for _ in 0..50 {
        let slot = abi_call1!(0x800B_2EE0, bound);
        // The candidate is stored to the stack slot passed to `fn_8074ba10`
        // and reloaded from it on success, so model the reload.
        let mut candidate = crate::platform::GuestLocal::<f32>::new( 24.0f32 + (base + 48.0f32 * slot as f32));
        if fn_8074ba10(actor, (candidate.as_mut_ptr() as *mut f32) as usize) != 0 {
            return *candidate;
        }
    }
    base + 0.5f32 * range
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074c050` at `0x8074C050` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074c050_FUN_8074c050.c`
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
/// - Ghidra: `FUN_8074c050` at `0x8074C050` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074c050_FUN_8074c050.c`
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
pub unsafe fn s_f_state_id_da_waki_parabom_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074c080` at `0x8074C080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074c080_FUN_8074c080.c`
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
/// - Ghidra: `FUN_8074c080` at `0x8074C080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074c080_FUN_8074c080.c`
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
pub unsafe fn s_f_state_id_da_waki_parabom_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
