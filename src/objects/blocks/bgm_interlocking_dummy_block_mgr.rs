//! `daBgmInterlockingDummyBlockMgr_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};


// ---------------------------------------------------------------------------
// Stage actors: `daBgmInterlockingDummyBlockMgr_c` and `daBigShell_c`
// (0x806501D0..0x806510C0)
// ---------------------------------------------------------------------------

/// Constructs the actor/manager shell whose class object is registered by
/// [`fn_80650870`].
///
/// # Original
/// `FUN_806501D0`, `0x806501D0`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/806501d0_FUN_806501d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - actor storage allocated by the class factory.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls the base constructor `0x80064110`, writes the vtables at `+0x60` and
/// `+0x394`, builds the interface object at `+0x3AC`, and publishes `actor` to
/// the global at `0x808283E8`.
///
/// # Safety
/// `actor` must be writable for at least the class object size (`0x3E0` bytes
/// in the neighbouring factory) and zero-initialised enough for the helper
/// constructor.
///
/// # Confidence
/// medium - the body is explicit, but the class name is inferred from the
/// neighbouring registration string `s_daBgmInterlockingDummyBlockMgr_c_...`;
/// this constructor has no string of its own.
pub unsafe fn fn_806501d0(actor: usize) -> usize {
    platform::call1(0x8006_4110, actor as u32);

    // observed: class vtables in REL data; 0x807D1018 is a shared interface
    // vtable reused by the select-screen objects as well.
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807E_4EDC));
    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_4FE0));
    platform::write_u32(actor + 0x398, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x39C, crate::platform::rel(0x807E_5010));
    platform::write_u32(actor + 0x3A0, crate::platform::rel(0x807E_5028));
    platform::write_u32(actor + 0x3A4, actor as u32);
    platform::write_u32(actor + 0x3A8, 0);

    // unknown: 0x8015FC90 constructs the interface object at +0x3AC from the
    // two vtables and the class context at 0x808283B8.
    abi_call4!(
        0x8015_FC90,
        actor + 0x3AC,
        actor + 0x398,
        actor + 0x39C,
        crate::platform::rel(0x8082_83B8u32),
    );

    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_4FB0));
    platform::write_u32(crate::platform::rel(0x8082_83E8), actor as u32);
    actor
}


/// Initialises the state/parameter block for the class registered by
/// [`fn_80650870`].
///
/// # Original
/// `FUN_806503D0`, `0x806503D0`, 168 bytes,
/// `work/ghidra/rel-d_basesNP/export/806503d0_FUN_806503d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - constructed actor from [`fn_806501d0`].
///
/// # Returns
/// Always `1` (the C returns the constant).
///
/// # Side effects
/// Registers two actor resources with `0x80064680` (ids 2 and 3), then writes
/// the state id, timers, and five flag bytes.
///
/// # Safety
/// `actor` must be a live actor; `actor + 0xAC` must be a valid resource
/// descriptor.
///
/// # Confidence
/// high - two resource registrations and the constant stores are explicit.
pub unsafe fn fn_806503d0(actor: usize) -> u32 {
    // unknown: 0x80064680 registers an actor resource (type 0x178) for ids 2/3.
    abi_call6!(0x8006_4680, 0x178, actor as u32, 2, (actor + DBaseActor::OFFSET_POS) as u32, 0, 0);
    abi_call6!(0x8006_4680, 0x178, actor as u32, 3, (actor + DBaseActor::OFFSET_POS) as u32, 0, 0);

    // observed: shared timing constants in REL data.
    let first = platform::read_u32(crate::platform::rel(0x807C_8710));
    let second = platform::read_u32(crate::platform::rel(0x807C_8714));

    platform::write_u32(actor + 0x3E0, 1);
    platform::write_u32(actor + 0x3E4, first);
    platform::write_u32(actor + 0x3E8, second);
    platform::write_u32(actor + 0x3EC, first);
    platform::write_u32(actor + 0x3F0, first);
    platform::write_u8(actor + 0x3F4, 0);
    platform::write_u8(actor + 0x3F5, 0);
    platform::write_u8(actor + 0x3F6, 0);
    platform::write_u8(actor + 0x3F7, 0);
    platform::write_u8(actor + 0x3F8, 0);
    platform::write_u8(actor + 0x3F9, 0);
    1
}

/// Destroys the actor built by [`fn_806501d0`] and optionally frees storage.
///
/// # Original
/// `FUN_80650600`, `0x80650600`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650600_FUN_80650600.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - actor pointer, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `actor` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Destroys the interface at `+0x3AC` (`0x8015F9F0`), calls the base
/// destructor `0x800642B0`, and optionally `0x80162920` (free).
///
/// # Safety
/// `actor` must be null or a live object; `free` must describe the allocator
/// that owns it.
///
/// # Confidence
/// high - the null checks and destructor calls are explicit.
pub unsafe fn fn_80650600(actor: usize, free: i32) -> usize {
    if actor != 0 {
        // observed: the first check is the compiler's `actor + 0x394 != 0`
        // null guard, folded by Ghidra into `actor != -0x394`.
        if actor != 0xFFFF_FC6C && actor + 0x3AC != 0 {
            abi_call2!(0x8015_F9F0, actor + 0x3AC, 0);
        }
        abi_call2!(0x8006_42B0, actor as u32, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor as u32);
        }
    }
    actor
}

/// Registers the `daBgmInterlockingDummyBlockMgr_c` class-name object.
///
/// Builds the class/state object at `0x808283B8` from the data words at
/// `0x807E50C0..0x807E50E0` and string `0x807E50E4`, then links it with
/// destructor `0x80650980` at `0x808283A8`.
///
/// # Original
/// `FUN_80650870`, `0x80650870`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650870_FUN_80650870.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8015F7C0` (C++ string/name constructor), writes the object, and
/// calls [`fn_80600160`].
///
/// # Safety
/// The BSS object and REL data must be writable/readable. Run once.
///
/// # Confidence
/// high - the class name string `s_daBgmInterlockingDummyBlockMgr_c_...` is
/// present, and the store sequence is mechanical.
pub unsafe fn fn_80650870() {
    // observed: 0x802DCD74 is a compiler save-register thunk; omitted.
    // observed: nine data words for the class object, read before the name
    // constructor can overwrite the object at 0x808283B8.
    let uvar1 = platform::read_u32(crate::platform::rel(0x807E_50C0));
    let uvar2 = platform::read_u32(crate::platform::rel(0x807E_50C4));
    let puvar3 = platform::read_u32(crate::platform::rel(0x807E_50C8));
    let uvar4 = platform::read_u32(crate::platform::rel(0x807E_50CC));
    let uvar5 = platform::read_u32(crate::platform::rel(0x807E_50D0));
    let puvar6 = platform::read_u32(crate::platform::rel(0x807E_50D4));
    let uvar7 = platform::read_u32(crate::platform::rel(0x807E_50D8));
    let uvar8 = platform::read_u32(crate::platform::rel(0x807E_50DC));
    let puvar9 = platform::read_u32(crate::platform::rel(0x807E_50E0));

    // unknown: 0x8015F7C0 constructs the class/state name object from the
    // string at 0x807E50E4.
    abi_call2!(0x8015_F7C0, crate::platform::rel(0x8082_83B8u32), crate::platform::rel(0x807E_50E4u32));

    platform::write_u32(crate::platform::rel(0x8082_83B8), crate::platform::rel(0x807E_5114));
    platform::write_u32(crate::platform::rel(0x8082_83C4), uvar7);
    platform::write_u32(crate::platform::rel(0x8082_83C8), uvar8);
    platform::write_u32(crate::platform::rel(0x8082_83CC), puvar9);
    platform::write_u32(crate::platform::rel(0x8082_83D0), uvar4);
    platform::write_u32(crate::platform::rel(0x8082_83D4), uvar5);
    platform::write_u32(crate::platform::rel(0x8082_83D8), puvar6);
    platform::write_u32(crate::platform::rel(0x8082_83DC), uvar1);
    platform::write_u32(crate::platform::rel(0x8082_83E0), uvar2);
    platform::write_u32(crate::platform::rel(0x8082_83E4), puvar3);

    fn_80600160(crate::platform::rel(0x8082_83B8), crate::platform::rel(0x8065_0980), crate::platform::rel(0x8082_83A8));
}

// ---------------------------------------------------------------------------
// Registered stage-actor destructor (0x80650980)
// ---------------------------------------------------------------------------

/// Destroys a `daBgmInterlockingDummyBlockMgr_c` actor and optionally frees it.
///
/// This is the callback passed to [`fn_80600160`] by [`fn_80650870`]. It runs
/// the generic destructor `0x8015F800` on the actor and, when `free` is
/// positive, releases the storage with `0x802B9280`.
///
/// # Original
/// `FUN_80650980`, `0x80650980`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650980_FUN_80650980.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - constructed `daBgmInterlockingDummyBlockMgr_c` object.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `actor` unchanged, matching the C.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and optionally `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - the callback is named by the adjacent registration and the body is
/// fully explicit.
pub unsafe fn fn_80650980(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Allocates `0x400` bytes and runs the neighbouring manager constructor.
///
/// # Original
/// - Ghidra: `FUN_806501A0` at `0x806501A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806501a0_FUN_806501a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the constructor's result is discarded, matching the C.
///
/// # Side effects
/// Allocates through `0x801628C0` and, on success, calls [`fn_806501d0`].
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// medium - the size and call are literal, but Ghidra drops the constructor's
/// `this`; it is restored from the allocation, as in [`fn_80601d50`].
pub unsafe fn fn_806501a0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x400) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8065_01D0u32), || fn_806501d0(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Destroys one object and optionally frees it, without the interface teardown.
///
/// # Original
/// - Ghidra: `FUN_80650350` at `0x80650350` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650350_FUN_80650350.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x802B9280` when `free > 0`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// medium - the guard and the signed test are literal, but Ghidra drops the
/// free call's argument; it is restored as `object` as in [`fn_806511d0`].
pub unsafe fn fn_80650350(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Second copy of the [`fn_80650350`] destructor.
///
/// # Original
/// - Ghidra: `FUN_80650390` at `0x80650390` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650390_FUN_80650390.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x802B9280` when `free > 0`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// medium - identical to [`fn_80650350`]; Ghidra drops the free argument.
pub unsafe fn fn_80650390(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Returns `3600.0` divided by a fresh unsigned 16-bit timer sample.
///
/// Calls `0x8006A230` twice, discards the first result, masks the second to its
/// low halfword, widens it through the `0x43300000`/`2^52` ladder and divides
/// `0x807C8718` (`3600.0`) by it.
///
/// # Original
/// - Ghidra: `FUN_806505b0` at `0x806505B0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806505b0_FUN_806505b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `3600.0 / (sample as f32)`, where `sample` is the low halfword of the second
/// `0x8006A230` result.
///
/// # Side effects
/// Calls `0x8006A230` twice; the first result is discarded.
///
/// # Safety
/// `0x8006A230` must be safe to call twice and `0x807C8718` readable. A sample
/// of zero divides by zero exactly as the shipped `fdivs` does.
///
/// # Confidence
/// medium - the two calls, the `rlwinm r4,r3,0,16,31` mask and both constants
/// (`0x807C8718 = 3600.0`, `0x807C8720 = 2^52`) are literal. The ladder is
/// written as the plain `u16 as f32` widening the rest of the module uses for
/// this `lis 0x4330`/`lfd`/`fsubs` sequence; a strict single-precision reading
/// of the `fsubs` pair would subtract `2^31` from `2^31`.
pub unsafe fn fn_806505b0() -> f32 {
    // observed: the first probe result is discarded (`bl` with no consumer).
    let _ = call0_ret(0x8006_A230);
    let sample = (call0_ret(0x8006_A230) & 0xFFFF) as f32;
    platform::read_f32(crate::platform::rel(0x807C_8718)) / sample
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80650810` at `0x80650810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650810_FUN_80650810.c`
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
/// - Ghidra: `FUN_80650810` at `0x80650810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650810_FUN_80650810.c`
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
pub unsafe fn fn_80650810(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80650840` at `0x80650840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650840_FUN_80650840.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80650840` at `0x80650840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650840_FUN_80650840.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80650840(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
