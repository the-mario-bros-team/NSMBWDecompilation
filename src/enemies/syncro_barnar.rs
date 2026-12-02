//! `daEnSyncroBarnar_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// SyncroBarnar step: copies the matched class-`0x99` record id and seeds the
/// three timers.
///
/// # Original
/// - Ghidra: `FUN_80b0af60` at `0x80B0AF60` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0af60_FUN_80b0af60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the SyncroBarnar actor; `+0x9B4` receives the record's id word.
///
/// # Side effects
/// `fn_80b0ac50(this)` runs first; when it finds a record, its first word is
/// stored at `+0x9B4` and [`fn_80b0abf0`] seeds `+0x99C`/`+0x9A0`/`+0x9A4`.
///
/// # Safety
/// The actor and the registry it searches must be live.
///
/// # Confidence
/// medium - every instruction is literal, but the `li r4,0` at `0x80B0AF68` is
/// a leftover register fill: the callee is the one-argument recursive search
/// [`fn_80b0ac50`], so the port passes one argument.
pub unsafe fn fn_80b0af60(this: usize) {
    let found = platform::in_frame(crate::platform::rel(0x80B0_AC50u32), || fn_80b0ac50(this, 0));
    if found != 0 {
        platform::write_u32(this + 0x9B4, platform::read_u32(found));
        fn_80b0abf0(this, found);
    }
}


/// Frees one object and returns it - first record of the `0x528` family.
///
/// # Original
/// - Ghidra: `FUN_80b0b450` at `0x80B0B450` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b450_FUN_80b0b450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive, the object is also released to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and, for a positive `mode`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - identical to [`fn_80b091f0`].
pub unsafe fn fn_80b0b450(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Second copy of [`fn_80b0b450`].
///
/// # Original
/// - Ghidra: `FUN_80b0b4b0` at `0x80B0B4B0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b4b0_FUN_80b0b4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive, the object is also released to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Same two calls as [`fn_80b0b450`].
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - byte-for-byte the same body as [`fn_80b0b450`].
pub unsafe fn fn_80b0b4b0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Returns the BSS descriptor at `0x80B6E994`.
///
/// # Original
/// - Ghidra: `FUN_80b0b510` at `0x80B0B510` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b510_FUN_80b0b510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The literal `0x80B6E994`, the same address [`fn_80ab7630`] returns. It lies
/// in the module's BSS, so its contents are filled at run time and are not
/// claimed here.
///
/// # Side effects
/// None; the address is a link-time constant.
///
/// # Safety
/// The returned address is only valid while the module's BSS is mapped.
///
/// # Confidence
/// high - the returned address is literal.
pub unsafe fn fn_80b0b510() -> usize {
    crate::platform::rel(W97_DESC_80B6E994)
}

/// Returns the BSS descriptor at `0x80B6E954`.
///
/// # Original
/// - Ghidra: `FUN_80b0b520` at `0x80B0B520` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b520_FUN_80b0b520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The literal `0x80B6E954`, the same address [`fn_80ab7640`] returns.
///
/// # Side effects
/// None; the address is a link-time constant.
///
/// # Safety
/// The returned address is only valid while the module's BSS is mapped.
///
/// # Confidence
/// high - the returned address is literal.
pub unsafe fn fn_80b0b520() -> usize {
    crate::platform::rel(W97_DESC_80B6E954)
}

/// Five-link `+0x30` chain walker of the `0x528` family.
///
/// Same shape as [`fn_80b093b0`].
///
/// # Original
/// - Ghidra: `FUN_80b0b610` at `0x80B0B610` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b610_FUN_80b0b610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - owner whose `+0x30` word starts the chain.
///
/// # Returns
/// The matching object, or the recursive result past five links.
///
/// # Side effects
/// Virtual calls only.
///
/// # Safety
/// Every link and its vtable must be readable.
///
/// # Confidence
/// high - the unrolled window, the predicate slot and the recursion are
/// literal.
pub unsafe fn fn_80b0b610(mut object: usize) -> usize {
    // observed: five inlined predicate checks followed by one recursion.
    for _ in 0..5 {
        let child = platform::read_u32(object + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return object;
        }
        object = child;
    }
    platform::in_frame(crate::platform::rel(0x80B0_B610u32), || fn_80b0b610(platform::read_u32(object + 0x30) as usize))
}

/// `:`-suffix name predicate of the `0x528` family.
///
/// # Original
/// - Ghidra: `FUN_80b0b6f0` at `0x80B0B6F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b6f0_FUN_80b0b6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - object providing a name through virtual slot `+0x20`.
/// - `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// One virtual call and two string-helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable readable.
///
/// # Confidence
/// medium - the flow is literal, but the two string helpers are identified by
/// their call shape rather than by name.
pub unsafe fn fn_80b0b6f0(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(FN_802E1C40, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let lhs = call1(get_name, object as u32) as usize;

    let second = call2(FN_802E1C40, lhs as u32, 0x3A) as usize;
    // observed: the original adds one even when the search returned null.
    call2(FN_802E1AB4, (second + 1) as u32, rhs as u32) == 0
}

/// Resets the four embedded holders of the big `0x80B0B000`-bucket actor.
///
/// The body clears `+0xAE0`, `+0x9B8`, `+0x86C` and `+0x744` (each through
/// `0x8016D4B0` and `0x802D7B20`, with vtable `0x80329958` stored first),
/// then releases the six animation holders at `+0x62C`, `+0x5F8`, `+0x5B4`,
/// `+0x588`, `+0x544` and `+0x524`, runs the base teardown `0x80095130` and,
/// when `mode` is positive, the free `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_80b0b020` at `0x80B0B020` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b020_FUN_80b0b020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor being destroyed.
/// - `mode`: positive to also free the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Sixteen callee-visible holder operations; no writes outside `this`.
///
/// # Safety
/// `this` must be a live object with all eight holders constructed.
///
/// # Confidence
/// high - the four groups, the six releases and the `mode` guard are literal.
pub unsafe fn fn_80b0b020(this: usize, mode: i32) -> usize {
    if this != 0 {
        platform::write_u32(this + 0xAE0, 0x8032_9958);
        call1(FN_8016D4B0, (this + 0xAE0) as u32);
        call2(FN_802D7B20, (this + 0xAE0) as u32, 0);
        platform::write_u32(this + 0x9B8, 0x8032_9958);
        call1(FN_8016D4B0, (this + 0x9B8) as u32);
        call2(FN_802D7B20, (this + 0x9B8) as u32, 0);
        if this != 0 {
            platform::write_u32(this + 0x86C, 0x8032_9958);
            call1(FN_8016D4B0, (this + 0x86C) as u32);
            call2(FN_802D7B20, (this + 0x86C) as u32, 0);
            platform::write_u32(this + 0x744, 0x8032_9958);
            call1(FN_8016D4B0, (this + 0x744) as u32);
            call2(FN_802D7B20, (this + 0x744) as u32, 0);
            call2(FN_8007F810, (this + 0x62C) as u32, 0xFFFF_FFFF);
            call2(FN_801676A0, (this + 0x5F8) as u32, 0xFFFF_FFFF);
            call2(FN_80169D20, (this + 0x5B4) as u32, 0xFFFF_FFFF);
            call2(FN_801676A0, (this + 0x588) as u32, 0xFFFF_FFFF);
            call2(FN_80169D20, (this + 0x544) as u32, 0xFFFF_FFFF);
            call2(EN115_FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
            call2(FN_80095130, this as u32, 0);
        }
        if mode > 0 {
            call1(FN_80162920, this as u32);
        }
    }
    this
}

/// First 48-byte state-destructor forwarder of the `0x80B0B000` helper run.
///
/// The export forwards both arguments to the deleting-destructor stub
/// `0x802DCBFC`; the third register (`r12`) carries a hidden this-adjust
/// pointer that neither `platform::call3` nor the Ghidra export can express,
/// exactly like the forwarders recorded in waves 13 and 114.
///
/// # Original
/// - Ghidra: `FUN_80b0b7b0` at `0x80B0B7B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b7b0_FUN_80b0b7b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b0b7b0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x18);
}

/// Second 48-byte state-destructor forwarder of the same run.
///
/// Byte-for-byte the same body as [`fn_80b0b7b0`].
///
/// # Original
/// - Ghidra: `FUN_80b0b7e0` at `0x80B0B7E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0b7e0_FUN_80b0b7e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80b0b7b0`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b0b7e0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x24);
}
