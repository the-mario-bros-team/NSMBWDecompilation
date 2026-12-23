//! `daMantaMgr2_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts the timer actor's clock down, or leaves on a flagged rider.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2990` at `0x806F2990` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2990_FUN_806f2990.c`
///
/// # Arguments
/// - `actor`: live timer object; timer `+0x3D0`, flags `+0x4`, interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While [`fn_806f2920`] reports no flagged rider it decrements `+0x3D0`; on
/// expiry it reloads `(flags >> 20) & 0xFF0` and calls `0x806F2560` and
/// `0x806F25B0`. Otherwise it posts event `0x8082E9F0`.
///
/// # Safety
/// `actor` must be live and the global actor list initialised.
///
/// # Confidence
/// medium - the mask, the calls and the event are literal; the "flagged rider"
/// meaning of `+0x958` is `// inferred:` from this gate.
pub unsafe fn da_manta_mgr2_execute_state_ready(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x806F_2920u32), || fn_806f2920(actor)) == 0 {
        let timer = platform::read_i32(actor + 0x3D0) - 1;
        platform::write_i32(actor + 0x3D0, timer);
        if timer < 1 {
            platform::write_u32(
                actor + 0x3D0,
                (platform::read_u32(actor + 4) >> 0x14) & 0xFF0,
            );
            platform::call1(crate::platform::rel(0x806F_2560), actor as u32);
            abi_call1!(crate::platform::rel(0x806F_25B0), actor);
        }
    } else {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E9F0));
    }
}

/// Counts the timer actor's second clock down and then leaves.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2a30` at `0x806F2A30` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2a30_FUN_806f2a30.c`
///
/// # Arguments
/// - `actor`: live timer object; timer `+0x3D4`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D4`; on expiry it calls `0x806F2560`, `0x806F25B0` and then
/// posts event `0x8082E9B0`.
///
/// # Safety
/// `actor` must be live and the global actor list initialised.
///
/// # Confidence
/// high - the countdown, the two calls and the event are literal.
pub unsafe fn da_manta_mgr2_execute_state_run(actor: usize) {
    let timer = platform::read_i32(actor + 0x3D4) - 1;
    platform::write_i32(actor + 0x3D4, timer);
    if timer < 1 {
        platform::call1(crate::platform::rel(0x806F_2560), actor as u32);
        abi_call1!(crate::platform::rel(0x806F_25B0), actor);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E9B0));
    }
}


/// Destroys the timer actor's record array and optionally frees it.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2a90` at `0x806F2A90` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2a90_FUN_806f2a90.c`
///
/// # Arguments
/// - `actor`: object to destroy, or `0`.
/// - `free`: when greater than zero, the storage is released too.
///
/// # Returns
/// `actor`, as the C does.
///
/// # Side effects
/// Destroys the `0x40`-element `0x10`-stride array at `+0x3DC` with the element
/// destructor `0x806F2420`, calls the base teardown `0x800671B0(actor, 0)` and
/// optionally `0x80162920` (operator delete).
///
/// # Safety
/// `actor` must be a live object or `0`; `free` must be `0`/`1` as the caller's
/// allocation state requires.
///
/// # Confidence
/// high - the array parameters, the base call and the delete are literal.
pub unsafe fn fn_806f2a90(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call4!(0x802D_CA98, actor + 0x3DC, crate::platform::rel(0x806F_2420u32), 0x10, 0x40);
        abi_call2!(0x8006_71B0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

// ---------------------------------------------------------------------------
// Wave 84: the `0x806F` tail (0x806F2CD0..0x806F9890, and 0x806FC9C0)
// ---------------------------------------------------------------------------
//
// This pass stays inside the mini-game object family of the `0x806F` bucket.
// The behavioural core is the nine-body state machine at
// `0x806F8EE0..0x806F9410`, which drives the `0x398`-byte manager built by
// [`class_init_806f8a70`]/[`fn_806f8ad0`]. Shared layout of that class:
//
// * `+0x60` class vtable (`0x80802530`), `+0xA0` the state interface used for
//   event dispatch, `+0x74..+0xA0` four 0x0C-byte per-player records whose
//   first word is a count (stride helpers: [`hit_balloon`]).
// * `+0xDC` state id, `+0xE0` active flag, `+0xE4`/`+0xE8` a compared pair,
//   `+0xEC` and `+0xF0` frame timers.
// * The three state descriptors `0x8082ECB0`/`0x8082ECF0`/`0x8082ED30`
//   registered by [`fn_806f98c0`], and the global `0x8082ED60` that holds the
//   manager's `0x164`-byte state object.

/// Standard registered-state destructor.
///
/// Runs `0x8015F800(state, 0)` and optionally releases the storage through
/// `0x802B9280`. Same shape as [`fn_806f9b40`] and [`fn_806511d0`]; the owning
/// class has no surviving descriptor, so it stays unnamed.
///
/// # Original
/// - Ghidra: `FUN_806F2CD0` at `0x806F2CD0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2cd0_FUN_806f2cd0.c`
///
/// # Arguments
/// * `this` - state object, or `0` for a no-op.
/// * `free` - when positive, the storage is released as well.
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live state object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - both guards and both callees are literal.
pub unsafe fn fn_806f2cd0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806f2df0` at `0x806F2DF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2df0_FUN_806f2df0.c`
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
/// - Ghidra: `FUN_806f2df0` at `0x806F2DF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2df0_FUN_806f2df0.c`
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
pub unsafe fn fn_806f2df0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806f2e20` at `0x806F2E20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2e20_FUN_806f2e20.c`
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
/// - Ghidra: `FUN_806f2e20` at `0x806F2E20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2e20_FUN_806f2e20.c`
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
pub unsafe fn fn_806f2e20(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Starts the rider-count timer actor.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2460` at `0x806F2460` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2460_FUN_806f2460.c`
///
/// # Arguments
/// - `actor`: live object; count `+0x3D8`, interface `+0x394`.
///
/// # Returns
/// `true` when `0x806F2710` found at least one record.
///
/// # Side effects
/// Calls `0x806F2710` (collect), then either `0x806F25B0` plus event
/// `0x8082E9B0`, or the kill `0x80064D10(actor, 1)`.
///
/// # Safety
/// `actor` must be live and its interface attached.
///
/// # Confidence
/// medium - the branch and the calls are literal; Ghidra drops the argument of
/// `0x806F2710`, which fills `+0x3D8`, so `actor` is passed through.
pub unsafe fn fn_806f2460(actor: usize) -> bool {
    abi_call1!(crate::platform::rel(0x806F_2710), actor);
    let spawned = platform::read_i32(actor + 0x3D8) != 0;
    if spawned {
        abi_call1!(crate::platform::rel(0x806F_25B0), actor);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E9B0));
    } else {
        abi_call2!(0x8006_4D10, actor, 1);
    }
    spawned
}

/// Reports whether any stage actor carries the byte flag `+0x958`.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2920` at `0x806F2920` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2920_FUN_806f2920.c`
///
/// # Arguments
/// * `this` - object whose `+0x14` payload heads the stage actor list; the
///   caller `0x806F2990` forwards its actor in `r3`.
///
/// # Returns
/// `1` when a node with a non-zero `+0x958` byte exists, else `0`.
///
/// # Side effects
/// Walks the global actor list; no writes.
///
/// # Safety
/// The global actor list must be initialised.
///
/// # Confidence
/// high - the walk, the byte load and the two returns are literal.
pub unsafe fn fn_806f2920(this: usize) -> u32 {
    let mut node = abi_call1!(0x8016_25B0, this);
    while node != 0 {
        if platform::read_u8(node as usize + 0x958) != 0 {
            return 1;
        }
        node = abi_call1!(0x8016_25D0, node);
    }
    0
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806f2420` at `0x806F2420` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2420_FUN_806f2420.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_806f2420(this: usize, count: u32) -> usize {
    // `cmpwi r4,0; ble`: a signed test, so -1 skips the release.
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Collects the record objects created for the timer actor and keeps the
/// furthest-along one.
///
/// Walks the `+0x3D8`-word record array at `+0x3DC`, creating an object for each
/// through `0x80064680` (profile `0x20F`, the record's fourth word with bit 31
/// forced). Each new object inherits the byte at `+0x349`, a zero at `+0x366`,
/// a shared halfword at `0x8030C364`, and two `2.0 *` scaled words at
/// `+0x318`/`+0x31C`. The object with the largest bits-12..23 metric is stored
/// at `+0x7DC` after the walk.
///
/// # Original
/// - Ghidra: `FUN_806f25b0` at `0x806F25B0` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f25b0_FUN_806f25b0.c`
///
/// # Arguments
/// * `this` - live timer actor; record count `+0x3D8`, array `+0x3DC`,
///   inherited byte `+0x349`, output `+0x7DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates up to `count` objects, writes five fields on each, and stores the
/// selected object pointer at `+0x7DC`.
///
/// # Safety
/// `this` must be live and the record array filled by `0x806F2710`; at least one
/// record must produce an object, because the final word load is unconditional.
///
/// # Confidence
/// high - the `psq_st`/`psq_l` pairs in the prologue and epilogue are GQR0
/// scalar saves of `f31`/`f30`, not sample decoding, so no GQR model is needed.
/// Every constant is read out of the REL: `0x807CC0F0 = 2.0`, the magic
/// `0x807CC0F8 = 4503601774854144.0 (2^52 + 2^31)` used with `xoris` (signed
/// `u32 -> f32`), and `0x8030C364`/`0x8030C354`/`0x8030C358` from `main.dol`
/// reached through `0x8030A040 + 0x2324/0x2314/0x2318`. The metric is
/// `rlwinm r0,r23,20,20,31` = `(word >> 12) & 0xFFF` (verified against the raw
/// word), and Ghidra's `iVar4` is the argument `this` surviving `_savegpr` at
/// `0x802DCD64`.
pub unsafe fn fn_806f25b0(this: usize) {
    // observed: f31 = 2.0 (0x807CC0F0); f30 = 2^52 + 2^31 (0x807CC0F8).
    let scale = platform::read_f32(crate::platform::rel(0x807C_C0F0));

    let mut best: usize = 0;
    let mut best_metric = 0u32;
    let mut index = 0i32;
    let mut entry = this + 0x3DC;

    // observed: the count word is re-read every iteration (`lwz r0,0x3d8(r31)`).
    while index < platform::read_i32(this + 0x3D8) {
        // `addi r6,r1,8`: 0x80064680 keeps this slot's address in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(8, [
            platform::read_f32(entry),
            platform::read_f32(entry + 4),
            platform::read_f32(entry + 8),
        ]);
        let word = platform::read_u32(entry + 0x0C) | 0x8000_0000;
        // unknown: 0x80064680 creates the actor/effect from profile 0x20F.
        let object = abi_call6!(
            0x8006_4680,
            0x20F,
            this,
            word,
            position.as_mut_ptr() as u32,
            0,
            0
        ) as usize;

        if object != 0 {
            // observed: `rlwinm r0,r23,20,20,31` keeps bits 12..23.
            let metric = (word >> 12) & 0xFFF;
            if best_metric == 0 || best_metric <= metric {
                best = object;
                best_metric = metric;
            }

            platform::write_u8(object + 0x349, platform::read_u8(this + 0x349));
            platform::write_u8(object + 0x366, 0);
            // observed: the three shared values are re-read after the factory
            // call on every iteration (`lhz 0x2324(r28)`, `lwz 0x2314/0x2318`).
            platform::write_u16(object + 0x364, platform::read_u16(0x8030_C364));
            let lower = platform::read_i32(0x8030_C354) as f32;
            let upper = platform::read_i32(0x8030_C358) as f32;
            platform::write_f32(object + 0x318, scale * lower);
            platform::write_f32(object + 0x31C, scale * upper);
        }

        entry += 0x10;
        index += 1;
    }

    // observed: unconditional first word of the selected object, even when the
    // walk created nothing (the shipped code would fault there).
    platform::write_u32(this + 0x7DC, platform::read_u32(best));
}

/// Releases every node of the global actor list.
///
/// # Original
/// - Ghidra: `FUN_806f2560` at `0x806F2560` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2560_FUN_806f2560.c`
/// - observed 0x806F2570: `bl 0x801625B0` runs before `r3` is written, so the
///   list root arrives as `this` even though the export prints no parameter.
///
/// # Arguments
/// * `this` - root of the actor list (`0x801625B0(this)` yields the first node).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks `0x801625B0` (first node) / `0x801625D0` (next node) and calls the
/// release `0x80162510` on every entry.
///
/// # Safety
/// `this` must be the live list root; iteration invalidates nodes.
///
/// # Confidence
/// high - identical body to the already translated [`fn_806f1ef0`], which is
/// adjacent to [`fn_806f25b0`]'s address range.
pub unsafe fn fn_806f2560(this: usize) {
    let mut node = platform::call1(0x8016_25B0, this as u32);
    while node != 0 {
        abi_call1!(0x8016_2510, node);
        node = abi_call1!(0x8016_25D0, node);
    }
}

/// Collects the `0xE0` stage spawn specs into the `+0x3DC` record ring.
///
/// Byte-identical to [`fn_806f2100`] except for the owning ring: the count is
/// `+0x3D8` and the 16-byte `[x, y, z, word]` records start at `+0x3DC` (the
/// fourth word at `record + 0xC`, i.e. `+0x3E8` for slot 0). The rider-count
/// timer [`fn_806f2460`] calls this body and then tests `+0x3D8`.
///
/// # Original
/// - Ghidra: `FUN_806f2710` at `0x806F2710` (520 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2710_FUN_806f2710.c`
///
/// # Arguments
/// * `this` - rider-count timer actor; player nibble `+4`, character byte
///   `+0x349`, ring count `+0x3D8`, records `+0x3DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears then refills `+0x3D8`/`+0x3DC` and calls `0x8008E770` once per
/// candidate.
///
/// # Safety
/// Same requirements as [`fn_806f2100`]: live `this`, initialised
/// `0x8042A1C8`/`0x80429E98`, and a readable `+0x24`/`+0x94` spec block even
/// when the stage record was cleared.
///
/// # Confidence
/// high - the raw words are a verbatim copy of `0x806F2100` with `0x398 ->
/// 0x3D8`, `0x39C -> 0x3DC` and `0x3A8 -> 0x3E8`; the constants live at
/// `0x807CC0F8` (`2^52 + 2^31`), `0x807CC100 = -1800.0`,
/// `0x807CC104 = 1500.0`, `0x807CC108 = 80.0` and were read from the REL.
pub unsafe fn fn_806f2710(this: usize) {
    let stage_index = platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let mut stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    if platform::read_u32(stage + 0x2C) == 0 {
        stage = 0;
    }

    let specs = platform::read_u32(stage + 0x24) as usize;
    let count = platform::read_i32(stage + 0x94);
    let mask = platform::read_u32(this + 4) & 0xF;
    platform::write_u32(this + 0x3D8, 0);

    // observed: the same type-0xE0 record `0x8030A040 + 0xE0 * 40` as in
    // fn_806f2100; +4/+8 are its world origin.
    let origin_x = platform::read_u32(0x8030_C344) as i32;
    let origin_y = platform::read_u32(0x8030_C348) as i32;

    let mut index = 0i32;
    let mut spec = specs;
    while index < count {
        if platform::read_u16(spec) == 0xE0 && (platform::read_u32(spec + 8) & 0xF) == mask {
            let slot = platform::read_u32(this + 0x3D8);
            let x = (origin_x + platform::read_u16(spec + 2) as i32) as f32;
            let y = (origin_y - platform::read_u16(spec + 4) as i32) as f32;
            let base = if platform::read_u8(spec + 0xD) != 0 {
                -1800.0f32
            } else {
                1500.0f32
            };
            let z = base + 80.0f32 * (slot & 3) as f32;

            let mut probe = crate::platform::GuestLocal::new( [x, y, z]);
            let side = abi_call2!(0x8008_E770, stage, probe.as_mut_ptr() as usize);
            if (side & 0xFF) == platform::read_u8(this + 0x349) as u32 {
                let record = this + 0x3DC + slot as usize * 0x10;
                platform::write_f32(record, x);
                platform::write_f32(record + 4, y);
                platform::write_f32(record + 8, z);
                platform::write_u32(record + 0xC, platform::read_u32(spec + 8));
                platform::write_u32(this + 0x3D8, slot + 1);
            }
        }
        spec += 0x10;
        index += 1;
    }
}
