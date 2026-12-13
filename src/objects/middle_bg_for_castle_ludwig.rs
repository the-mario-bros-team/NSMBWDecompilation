//! `daMiddleBGForCastleLudwig_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates the `0x768`-byte screen and constructs its base part.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f5220` at `0x806F5220` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5220_FUN_806f5220.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the constructor's result is discarded, matching the C.
///
/// # Side effects
/// Calls the allocator `0x801628C0` and, on success, [`fn_806f52b0`].
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// high - the size and the constructor call are explicit.
pub unsafe fn fn_806f5220() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x768) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806F_52B0u32), || fn_806f52b0(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}


/// Releases a registered state object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806f5f00` at `0x806F5F00` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5f00_FUN_806f5f00.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `free` - when positive, also frees `this`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and, for `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live registered state object.
///
/// # Confidence
/// high - the null guard, both calls and the return are explicit.
pub unsafe fn fn_806f5f00(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Returns the first `+0x30` chain node whose successor passes the virtual
/// `+0x0C` probe.
///
/// # Original
/// - Ghidra: `FUN_806f6040` at `0x806F6040` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6040_FUN_806f6040.c`
///
/// # Arguments
/// * `this` - chain node; successor pointer `+0x30`.
///
/// # Returns
/// The node whose successor reports a non-zero `virtual +0x0C`, otherwise the
/// result of recursing on the fifth successor.
///
/// # Side effects
/// Calls `virtual +0x0C` on each successor and recurses once per five links.
///
/// # Safety
/// Every `+0x30` in the walked chain must be a live object.
///
/// # Confidence
/// high - the raw body is instruction-for-instruction identical to
/// `fn_806e9c10` apart from the recursive target (`0x806F6040`), so the same
/// five-unrolled-probe reading applies.
pub unsafe fn fn_806f6040(this: usize) -> usize {
    let mut current = this;
    let mut step = 0;
    while step < 5 {
        let next = platform::read_u32(current + 0x30) as usize;
        if vmethod0(next, 0x0C) != 0 {
            return current;
        }
        current = next;
        step += 1;
    }
    crate::platform::in_frame(crate::platform::rel(0x806F_6040u32), || fn_806f6040(current))
}

/// Compares the object's own name against `name` after the first `':'`.
///
/// Both strings are scanned for `':'` through `0x802E1C40`; the incoming
/// `name` is advanced past its separator when found, the object's own name is
/// obtained from virtual slot `+0x20` and also advanced by one word past its
/// separator, and the two remaining tails are compared with `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_806f6120` at `0x806F6120` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806f6120_FUN_806f6120.c`
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - NUL-terminated reference name.
///
/// # Returns
/// `true` when the two name tails are equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` and `name` must be live and the slot `+0x20` result must be a
/// NUL-terminated string.
///
/// # Confidence
/// high - the `0x3A` separator, the `+0x20` slot and the `+1` advance match the
/// identical body of [`fn_80700ed0`] in this file.
pub unsafe fn fn_806f6120(object: usize, name: usize) -> bool {
    let mut wanted = name;
    let separator = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if separator != 0 {
        wanted = separator + 1;
    }
    let own_name = vmethod0(object, 0x20) as usize;
    let own_separator = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_separator + 1, wanted) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806f61e0` at `0x806F61E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f61e0_FUN_806f61e0.c`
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
/// - Ghidra: `FUN_806f61e0` at `0x806F61E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f61e0_FUN_806f61e0.c`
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
pub unsafe fn fn_806f61e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806f6210` at `0x806F6210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6210_FUN_806f6210.c`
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
/// - Ghidra: `FUN_806f6210` at `0x806F6210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6210_FUN_806f6210.c`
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
pub unsafe fn fn_806f6210(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// Constructs the `0x768`-byte screen in place.
///
/// Installs the base vtable `0x8080183C` at `+0x60`, starts the embedded
/// controller/owner objects at `+0x524` and `+0x544`, and arms the 16-record
/// state machine at `+0x584` with the pair `0x8007F7A0`/`0x8007F810`.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f52b0` at `0x806F52B0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f52b0_FUN_806f52b0.c`
///
/// # Arguments
/// - `this`: zeroed `0x768`-byte object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls the base constructor `0x80094E80`, `0x80069020`, `0x80169CD0` and
/// `0x802DC9A0`; the latter gets `0xE4`-byte records in two slots.
///
/// # Safety
/// `this` must be a zeroed object of at least `0x768` bytes.
///
/// # Confidence
/// high - the vtable, the sub-object offsets and the state-machine parameters
/// are literal.
pub unsafe fn fn_806f52b0(this: usize) -> usize {
    platform::call1(0x8009_4E80, this as u32);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8080_183C));
    abi_call1!(0x8006_9020, this + 0x524);
    platform::write_u32(this + 0x540, 0);
    abi_call1!(0x8016_9CD0, this + 0x544);
    abi_call5!(0x802D_C9A0, this + 0x584, 0x8007_F7A0, 0x8007_F810, 0xE4, 2);
    this
}
