//! `daObjClearBlock_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};


/// Counts down the ambient effect timer and posts a `2/0/1` effect record.
///
/// # Original
/// - Ghidra: `FUN_80708070` at `0x8070_8070` (240 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80708070_FUN_80708070.c`
///
/// # Arguments
/// * `this` - actor: timer `+0x3E6`, gate `+0x3E4`, flag `+0x3E8`, position
///   `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3E6`/`+0x3E8` and, when the cooldown and position gate pass,
/// posts a 19-byte effect record through `0x8008_82E0`.
///
/// # Safety
/// `this` must be live; the effect manager at `0x8042_9E18` must be initialised
/// and `0x8070_7F40`/`0x8007_0BA0` must follow their observed ABIs.
///
/// # Confidence
/// medium - the timer decrement, the `0x8070_7F40` zero test, the `8.0`
/// offsets and the record bytes are literal; `0x8007_0BA0` is called with two
/// `lfs` values plus `r3 = 0` and `0x8070_7F40` has no translated body, so the
/// `+0x3E8`/`+0x3E4` gate roles are `// inferred:` from their placement.
pub unsafe fn fn_80708070(this: usize) {
    if platform::read_u16(this + 0x3E6) != 0 {
        platform::write_u16(this + 0x3E6, platform::read_u16(this + 0x3E6) - 1);
    }
    platform::write_u8(this + 0x3E8, 0);

    if abi_call1!(crate::platform::rel(0x8070_7F40), this as u32) == 0 {
        platform::write_u8(this + 0x3E8, 1);
    }

    let radius = platform::read_f32(crate::platform::rel(0x807C_C778)); // 8.0
    let blocked = call_f32x2_u32(
        0x8007_0BA0,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        0,
    );
    if blocked != 0
        || platform::read_u16(this + 0x3E6) != 0
        || platform::read_u16(this + 0x3E4) == 0
        || platform::read_u8(this + 0x3E8) != 0
    {
        return;
    }

    let mut record = crate::platform::GuestLocal::new( [0u32; 5]);
    let base = record.as_mut_ptr() as usize;
    platform::write_f32(base, crate::game::layouts::DBaseActor::at(this as usize).pos().x() - radius);
    platform::write_f32(base + 4, radius + crate::game::layouts::DBaseActor::at(this as usize).pos().y());
    platform::write_u32(base + 8, 2);
    platform::write_u32(base + 0xC, 0);
    platform::write_u8(base + 0x10, 2);
    platform::write_u8(base + 0x11, 0);
    platform::write_u8(base + 0x12, 1);
    abi_call2!(0x8008_82E0, platform::read_u32(0x8042_9E18), base as u32);
    platform::write_u16(this + 0x3E6, 0x10);
}


/// Allocates and initialises a `0x3F0`-byte object with vtable `0x80804AF8`.
///
/// # Original
/// - Ghidra: `FUN_80707d40` at `0x80707D40` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80707d40_FUN_80707d40.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0x3F0` bytes and writes the class vtable at `+0x60`.
///
/// # Safety
/// Requires the heap and the class constructor at `0x80066FC0` to be usable.
///
/// # Confidence
/// high - the size, constructor call and vtable are literal; the `this`
/// argument of `0x80066FC0` is `// observed:` from the sibling constructors.
pub unsafe fn fn_80707d40() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3F0) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_4AF8));
    }
    object
}

/// Releases the object's interface and reports the enter-state result.
///
/// # Original
/// - Ghidra: `FUN_80707e20` at `0x80707E20` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80707e20_FUN_80707e20.c`
///
/// # Arguments
/// * `owner` - live actor; interface object at `+0x394`, countdown `+0x3E4`.
///
/// # Returns
/// `1`, matching the C's constant return.
///
/// # Side effects
/// Calls the interface's `+0x10` slot, `0x80064F50(owner, 0)`, and clears
/// `+0x3E4`.
///
/// # Safety
/// `owner` must be live and the interface initialised.
///
/// # Confidence
/// high - the virtual slot, the two-argument call and the store are literal.
pub unsafe fn fn_80707e20(owner: usize) -> u32 {
    vmethod0(owner + 0x394, 0x10);
    abi_call2!(0x8006_4F50, owner, 0);
    platform::write_u16(owner + 0x3E4, 0);
    1
}

/// Deleting destructor through `0x800671B0`, then `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_80708160` at `0x80708160` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80708160_FUN_80708160.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `free` - caller delete flag; positive releases the storage.
///
/// # Returns
/// `this`, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x800671B0(this, 0)` and, for `free > 0`, `0x80162920(this)`.
///
/// # Safety
/// `this` must be `0` or a live object built by the matching constructor.
///
/// # Confidence
/// high - the null gate, the zero second argument and the signed delete branch
/// are literal; it is the same template as [`fn_80705b00`] with a different
/// first destructor.
pub unsafe fn fn_80708160(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8006_71B0, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Deleting destructor: `0x8015F800(this, 0)`, then the allocator release.
///
/// Byte-identical to [`fn_80706bd0`] and [`fn_8070f0f0`]; the class it belongs
/// to is still `// unknown:`.
///
/// # Original
/// - Ghidra: `FUN_807082d0` at `0x807082D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807082d0_FUN_807082d0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `free` - caller delete flag; positive releases the storage.
///
/// # Returns
/// `this`, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be `0` or a live object owned by the `0x802B9280` allocator.
///
/// # Confidence
/// high - byte-identical body to [`fn_80706bd0`]; only the `bl` displacements
/// differ.
pub unsafe fn fn_807082d0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Reports whether the actor's horizontal position is exactly zero.
///
/// # Original
/// - Ghidra: `FUN_80707f40` at `0x8070_7F40` (272 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80707f40_FUN_80707f40.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`/`+0xB0`, displacement words
///   `+0x3D4`/`+0x3D8`/`+0x3DC`/`+0x3E0`.
///
/// # Returns
/// `1` when both `+0x3D4` and `+0x3DC` are zero, otherwise the
/// `countLeadingZeros` collapse of `0x8007_0BA0(x, y, 0)`, i.e. `1` when that
/// query returns `0`.
///
/// # Safety
/// `this` must be live and `0x8007_0BA0` must be initialised.
///
/// # Confidence
/// high - every branch and the final `cntlzw`/`rlwinm 27,5,31` pair are
/// literal. The export's `+0x3D4`/`+0x3DC` displacement arithmetic only feeds
/// stack locals that the raw body never reloads (the final loads are
/// `lfs f1,0xAC(r3)`/`lfs f2,0xB0(r3)`), so that dead block is omitted.
pub unsafe fn fn_80707f40(this: usize) -> u32 {
    if platform::read_u32(this + 0x3D4) == 0 && platform::read_u32(this + 0x3DC) == 0 {
        return 1;
    }

    let result = call_f32x2_u32(
        0x8007_0BA0,
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        0,
    );
    result.leading_zeros() >> 5
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807083f0` at `0x807083F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807083f0_FUN_807083f0.c`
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
/// - Ghidra: `FUN_807083f0` at `0x807083F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807083f0_FUN_807083f0.c`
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
pub unsafe fn fn_807083f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80708420` at `0x80708420` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80708420_FUN_80708420.c`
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
/// - Ghidra: `FUN_80708420` at `0x80708420` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80708420_FUN_80708420.c`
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
pub unsafe fn fn_80708420(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
