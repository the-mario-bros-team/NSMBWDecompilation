//! `daNiceCoin_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Emits a mode-dependent effect unless one of the two counters is active.
///
/// # Original
/// - Ghidra: `FUN_80705080` at `0x80705080` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80705080_FUN_80705080.c`
///
/// # Arguments
/// * `owner` - actor; mode at `+0x3D4`, counter pairs at
///   `+0x3DC`/`+0x3E4` and `+0x3E0`/`+0x3E8`, position at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When both "busy" tests fail, clears the effect manager `0x80429FB0`,
/// emits a 2-D effect through `0x800777B0` and applies the `0x8082F320`
/// parameter block through the `+0x394` vtable slot `+0x18`.
///
/// # Safety
/// `owner` must be live and both global managers initialised.
///
/// # Confidence
/// medium - the four comparisons, the coordinate conversion and the calls are
/// literal; the global pointers and the parameter block are unnamed.
pub unsafe fn fn_80705080(owner: usize) {
    let mut busy = false;
    let mode = platform::read_u32(owner + 0x3D4) as i32;

    if (mode == 0 || mode == 2)
        // observed 0x807050B4: `cmp cr0,r4,r0` (XO 0, signed), not `cmpl`.
        && (platform::read_u32(owner + 0x3E4) as i32) < (platform::read_u32(owner + 0x3DC) as i32)
    {
        busy = true;
    }
    if !busy
        && (mode as u32).wrapping_sub(1) < 2
        && (platform::read_u32(owner + 0x3E8) as i32) < (platform::read_u32(owner + 0x3E0) as i32)
    {
        busy = true;
    }

    if !busy {
        abi_call1!(0x800C_E8C0, platform::read_u32(0x8042_9FB0));
        abi_call4!(
            0x8007_77B0,
            platform::read_u32(0x8042_9DD0),
            (crate::game::layouts::DBaseActor::at(owner as usize).pos().x() as i32 as u32) & 0xFFFF,
            ((-crate::game::layouts::DBaseActor::at(owner as usize).pos().y()) as i32 as u32) & 0xFFFF,
            crate::game::layouts::DActor::at(owner as usize).layer() as u32
        );
        vmethod1(owner + 0x394, 0x18, crate::platform::rel(0x8082_F320));
    }
}


/// Allocates and constructs a `0x3F0`-byte object with vtable `0x80804390`.
///
/// # Original
/// - Ghidra: `FUN_80704e60` at `0x80704E60` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704e60_FUN_80704e60.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or 0 when the allocator fails.
///
/// # Side effects
/// Allocates through `0x801628C0`, runs the base constructor `0x80066FC0` and
/// stores the vtable at `+0x60`.
///
/// # Safety
/// The base constructor and allocator must be initialised.
///
/// # Confidence
/// medium - the size, the vtable and the allocator call are literal;
/// `0x80066FC0` prints no argument, so the new object is passed as `this`
/// explicitly.
pub unsafe fn fn_80704e60() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3F0) as usize;
    if object != 0 {
        // observed: 0x80066FC0 is the base constructor; the export drops the
        // `this` argument.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_4390));
    }
    object
}

/// Destroys one boat-light actor and optionally frees it.
///
/// Byte-identical to [`fn_80704ce0`]; the pair are two instantiations of the
/// same registered destructor.
///
/// # Original
/// - Ghidra: `FUN_807053c0` at `0x807053C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807053c0_FUN_807053c0.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x8015F800` and, for `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// high - the null guard, the two calls and the signed test are literal.
pub unsafe fn fn_807053c0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807054e0` at `0x807054E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807054e0_FUN_807054e0.c`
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
/// - Ghidra: `FUN_807054e0` at `0x807054E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807054e0_FUN_807054e0.c`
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
pub unsafe fn fn_807054e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80705510` at `0x80705510` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80705510_FUN_80705510.c`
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
/// - Ghidra: `FUN_80705510` at `0x80705510` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80705510_FUN_80705510.c`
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
pub unsafe fn fn_80705510(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
