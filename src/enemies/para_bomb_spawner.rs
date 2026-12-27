//! `daWakiParabom_c`: the parachute-bomb spawner (waki parabom) object, 9 functions.
//!
//! Derived from a base actor (constructor 0x80066FC0) whose own fields start at 0x394.
//! It owns a state interface at 0x394 and a record of three recent drop x positions.
//! States: the per-frame spawn loop (`da_waki_parabom_execute_state_waki`) and the
//! interface thunks `s_f_state_id_*`. Start at `da_waki_parabom_execute_state_waki`.
//! Spawn helpers: `para_bomb_spawner_pick_free_x_8074b8d0` (position), `para_bomb_spawner_is_x_free_8074ba10` (clearance), `para_bomb_spawner_construct_actor_86_at_pos_8074b880` (cue 0x86).

#![allow(unused_imports)]

use crate::game::layouts::{DBase};
use crate::game::layouts::{DBaseActor, DaWakiParabom};
use crate::platform::GuestLocal;
use crate::game::bases::*;
use crate::platform::rel;


/// Runs the spawner each frame: it waits out the hold timer, then tries to drop a bomb at a free x
/// position with cue 0x86. After a successful drop it counts down the slots left; when none remain
/// it notifies the state interface, otherwise it re-arms the hold timer from the delay row and
/// records the drop x.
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
/// the call, while `para_bomb_spawner_construct_actor_86_at_pos_8074b880` (the same sound call) discards it, so the call
/// is emitted here directly with the identical `(0x86, 0, &point, 0, 0)`
/// argument list instead of through that void wrapper.
pub unsafe fn da_waki_parabom_execute_state_waki(this: usize) {
    let waki = DaWakiParabom::at(this);
    let body = DBaseActor::at(this);
    // observed: the four words are stored at `r1+0x18`; `lwzx` reads
    // `r1 + 0x18 + row * 4` with no bounds check.
    let delays = crate::platform::GuestLocal::at_frame(0x18, [0x3Ci32, 0x5Ai32, 0x78i32, 0x96i32]);

    let hold = waki.unk_3d8();
    if hold >= 1 {
        waki.set_unk_3d8(hold - 1);
        return;
    }

    let x = platform::guest_fn!(rel(0x8074_B8D0usize), fn(usize) -> f32)(this);
    // observed: the point is `r1 + 8` and goes to `bl 0x8074B880`, which
    // copies it to its own `r1 + 8` and spawns from there.
    let point = crate::platform::GuestLocal::at_frame(
        8,
        [x, body.pos().y(), platform::read_f32(rel(0x807C_E618))],
    );
    let point_ptr = point.as_ptr() as usize;
    let played = crate::platform::call2(
        crate::platform::rel(0x8074_B880usize),
        this as u32,
        point_ptr as u32,
    );
    if played == 0 {
        return;
    }

    let old = waki.unk_3d4();
    let remaining = old.wrapping_sub(1);
    waki.set_unk_3d4(remaining);
    if remaining <= 0 {
        let interface = waki.unk_394() as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            this + 0x394,
            rel(0x8083_1910u32)
        );
    } else {
        let row = waki.unk_3e0();
        waki.set_unk_3d8(platform::read_i32(
            (delays.as_ptr() as u32).wrapping_add(row << 2) as usize,
        ));
        let back = 3u32.wrapping_sub(old as u32) << 2;
        platform::write_f32(
            (this as u32).wrapping_add(back).wrapping_add(0x3E4) as usize,
            x,
        );
    }
}


/// Allocates a 0x3F8-byte spawner object, runs the base actor constructor on it and installs the
/// class vtable, returning the object or 0.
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
    let fbase = DBase::at(object);
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0; the
        // sibling constructors pass the new object.
        abi_call1!(0x8006_6FC0, object);
        fbase.set_unk_60(rel(0x8081_16C0));
    }
    object
}

/// Returns 1 when any of the first four player actors lies inside the rectangle built from the
/// spawner's player index, otherwise 0.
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
pub unsafe fn para_bomb_spawner_is_any_player_in_rect_8074b770(actor: usize) -> u32 {
    let waki = DaWakiParabom::at(actor);
    let mut rect = GuestLocal::new([0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        waki.unk_3d0() & 0xFF,
        rect.as_mut_ptr() as u32
    );

    let mut index = 0u32;
    loop {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 {
            let x = DBaseActor::at(player).pos().x();
            let y = DBaseActor::at(player).pos().y();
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

/// Plays sound cue 0x86 at the given position with no owner and returns the call's result.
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
pub unsafe fn para_bomb_spawner_construct_actor_86_at_pos_8074b880(_actor: usize, position: usize) -> u32 {
    let point = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(position),
        platform::read_u32(position + 4),
        platform::read_u32(position + 8),
    ]);
    // observed: the spawn's `r3` is left as this function's result.
    abi_call5!(0x8006_4610, 0x86, 0, point.as_ptr() as u32, 0, 0)
}

/// Returns 0 when the given x lies within half a window of any recorded slot x that is at or above
/// the floor value, otherwise 1.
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
pub unsafe fn para_bomb_spawner_is_x_free_8074ba10(actor: usize, x: usize) -> u32 {
    let waki = DaWakiParabom::at(actor);
    let slots = 3 - waki.unk_3d4();
    if slots > 0 {
        let reference = platform::read_f32(x);
        let half = platform::read_f32(rel(0x807C_E600)) * platform::read_f32(rel(0x807C_E5E8));
        let floor = platform::read_f32(rel(0x807C_E610));
        for slot in 0..slots as usize {
            let value = DaWakiParabom::at(actor).arr_3e4(slot);
            if floor <= value && reference - half <= value && value <= reference + half {
                return 0;
            }
        }
    }

    1
}

/// Releases the state object through the state-id destructor and frees it when the caller owns the
/// storage.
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

/// Picks a random x position inside the camera band that is not covered by a recorded slot, trying
/// up to 50 times and falling back to the middle of the band.
///
/// # Original
/// - Ghidra: `FUN_8074b8d0` at `0x8074B8D0` (320 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074b8d0_FUN_8074b8d0.c`
///
/// # Arguments
/// * `actor` - the owning actor; slot count at `+0x3D4` and the recorded
///   distances at `+0x3E4` (read by [`para_bomb_spawner_is_x_free_8074ba10`]).
///
/// # Returns
/// A world coordinate that does not fall inside any recorded slot distance, or
/// the midpoint of the camera band when no draw succeeded.
///
/// # Side effects
/// Up to 50 calls to `0x800B_2EE0` (the RNG) and 50 calls to [`para_bomb_spawner_is_x_free_8074ba10`];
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
pub unsafe fn para_bomb_spawner_pick_free_x_8074b8d0(actor: usize) -> f32 {
    let view = platform::read_u32(0x8042_9E00) as usize;
    let low = platform::read_f32(view + 0x38);
    let span = platform::read_f32(view + 0x40);
    let base = low + 0.25f32 * span;
    let range = (low + span - 32.0f32) - base;
    // `fdivs` + `fctiwz` + `addi r29,r3,1`: truncating conversion, then +1.
    let bound = crate::rel_fill::fctiwz(range / 48.0f32).wrapping_add(1);
    for _ in 0..50 {
        let slot = abi_call1!(0x800B_2EE0, bound);
        // The candidate is stored to the stack slot passed to `para_bomb_spawner_is_x_free_8074ba10`
        // and reloaded from it on success, so model the reload.
        let mut candidate = crate::platform::GuestLocal::<f32>::at_frame(
            8,
            24.0f32 + (base + 48.0f32 * slot as i32 as f32),
        );
        if platform::call2(
            rel(0x8074_BA10usize),
            actor as u32,
            candidate.as_mut_ptr() as u32,
        ) != 0
        {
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

/// Forwards the execute call to the state interface's slot at +0x18.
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

/// Forwards the finalize call to the state interface's slot at +0x24.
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
