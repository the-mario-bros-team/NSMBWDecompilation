//! `daWmBossBase_c`: 46 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `daWmYoganPillar_c` actor in place.
///
/// Installs class vtable `0x808192F4` at `+0x60`, initialises the motion
/// holder at `+0x184`, clears `+0x1A0`, initialises `+0x1A4`, and builds a
/// 0x38-byte, six-element array at `+0x1E4`. It then initialises the
/// `0x803295D8` sub-object at `+0x3A8`, clears `+0x3EC`, installs interface
/// vtable `0x807FEF40` at `+0x39C`, copies the float at `0x807CFA08` into
/// `+0x3F0`/`+0x3F4`, zeroes the three-word records at `+0x3F8..+0x400`,
/// stores the self pointer at `+0x408`, and installs vtable `0x808193A8` at
/// `+0x404`.
///
/// # Original
/// `FUN_80787990`, `0x80787990`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/80787990_FUN_80787990.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - pre-allocated actor object.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes the object fields, builds one array, and calls the base constructor
/// `0x800F5FD0` (Ghidra drops its `this` argument).
///
/// # Safety
/// `actor` must point to the fields written here and the called constructors
/// must be initialised.
///
/// # Confidence
/// medium - the body and zero-fill loop are explicit; the class name is
/// `// inferred:` from the adjacent state table.
pub unsafe fn fn_80787990(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_92F4));
    abi_call1!(0x8006_9020, actor + 0x184);
    platform::write_u32(actor + 0x1A0, 0);
    // unknown: 0x80169CD0 initialises an embedded motion sub-object.
    abi_call1!(0x8016_9CD0, actor + 0x1A4);
    // unknown: 0x806F0060/0x8064B270 are the element constructor and
    // destructor passed to the array builder 0x802DC9A0.
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1E4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        6
    );
    platform::write_u32(actor + 0x3A0, 0);
    platform::write_u32(actor + 0x39C, 0x8032_95D8);
    platform::write_u32(actor + 0x3A4, 0);
    abi_call1!(0x8016_A5E0, actor + 0x3A8);
    let speed = platform::read_u32(crate::platform::rel(0x807C_FA08));
    platform::write_u32(actor + 0x3EC, 0);
    platform::write_u32(actor + 0x39C, crate::platform::rel(0x807F_EF40));
    platform::write_u32(actor + 0x3F0, speed);
    platform::write_u32(actor + 0x3F4, speed);

    let mut cursor = actor + 0x3F8;
    if cursor < actor + 0x404 {
        let mut count = ((actor + 0x40F) - cursor) / 0xC;
        while count != 0 {
            platform::write_u32(cursor, 0);
            platform::write_u32(cursor + 4, speed);
            platform::write_u32(cursor + 8, speed);
            cursor += 0xC;
            count -= 1;
        }
    }

    platform::write_u32(actor + 0x408, actor as u32);
    platform::write_u32(actor + 0x404, crate::platform::rel(0x8081_93A8));
    actor
}


/// Registers an unnamed class object and repeats one default word three times.
///
/// # Original
/// `FUN_8078A280`, `0x8078A280`, 168 bytes,
/// `work/ghidra/rel-d_basesNP/export/8078a280_FUN_8078a280.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x808191E4..0x808191F8`, `0x80832D10..0x80832D18` and
/// `0x80832D0C`; calls [`fn_80600160`] with node `0x80832D00`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn fn_8078a280() {
    platform::write_u32(crate::platform::rel(0x8081_91E4), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_91F0), platform::read_u32(crate::platform::rel(0x807C_FAFC)));
    platform::write_u32(crate::platform::rel(0x8081_91F4), platform::read_u32(crate::platform::rel(0x807C_FB00)));
    platform::write_u32(crate::platform::rel(0x8081_91F8), platform::read_u32(crate::platform::rel(0x807C_FB04)));
    fn_80600160(0, crate::platform::rel(0x8078_A330), crate::platform::rel(0x8083_2D00));
    let shared = platform::read_u32(crate::platform::rel(0x807C_FB08));
    platform::write_u32(crate::platform::rel(0x8083_2D10), shared);
    platform::write_u32(crate::platform::rel(0x8083_2D14), shared);
    platform::write_u32(crate::platform::rel(0x8083_2D18), shared);
    platform::write_u32(crate::platform::rel(0x8083_2D0C), platform::read_u32(0x8042_CF84));
}

/// Registers an unnamed class object with a conditional default block.
///
/// # Original
/// `FUN_8078B460`, `0x8078B460`, 224 bytes,
/// `work/ghidra/rel-d_basesNP/export/8078b460_FUN_8078b460.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x808195A4..0x808195D0` and `0x80832D44/0x80832D48`; calls
/// [`fn_80600160`] with node `0x80832D38`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn fn_8078b460() {
    platform::write_u32(crate::platform::rel(0x8081_95A4), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_95B0), platform::read_u32(crate::platform::rel(0x807C_FB84)));
    platform::write_u32(crate::platform::rel(0x8081_95B4), platform::read_u32(crate::platform::rel(0x807C_FB88)));
    platform::write_u32(crate::platform::rel(0x8081_95B8), platform::read_u32(crate::platform::rel(0x807C_FB8C)));
    fn_80600160(0, crate::platform::rel(0x8078_B540), crate::platform::rel(0x8083_2D38));
    platform::write_u32(crate::platform::rel(0x8083_2D44), platform::read_u32(0x8042_CF84));
    if platform::read_u8(crate::platform::rel(0x8083_2D48)) == 0 {
        platform::write_u32(crate::platform::rel(0x8081_95BC), platform::read_u32(crate::platform::rel(0x807C_FB48)));
        platform::write_u32(crate::platform::rel(0x8081_95C0), platform::read_u32(crate::platform::rel(0x807C_FB4C)));
        platform::write_u32(crate::platform::rel(0x8081_95C4), platform::read_u32(crate::platform::rel(0x807C_FB50)));
        platform::write_u32(crate::platform::rel(0x8081_95C8), platform::read_u32(crate::platform::rel(0x807C_FB54)));
        platform::write_u32(crate::platform::rel(0x8081_95CC), platform::read_u32(crate::platform::rel(0x807C_FB58)));
        platform::write_u32(crate::platform::rel(0x8081_95D0), platform::read_u32(crate::platform::rel(0x807C_FB5C)));
        platform::write_u8(crate::platform::rel(0x8083_2D48), 1);
    }
}

// ---------------------------------------------------------------------------
// Wave 89 - `0x8078` bucket
// ---------------------------------------------------------------------------

/// Tears down the actor class whose in-place constructor is [`fn_80787990`].
///
/// Restores class vtable `0x808192F4` at `+0x60` (the one written by the
/// constructor), destroys the object at `+0x428` through its virtual `+0x08`,
/// destroys the interface object at `+0x39C`, destroys the six-element `0x38`
/// array at `+0x1E4`, and then releases the five embedded sub-objects at
/// `+0x1A4`, `+0x184`, `+0x158` and `+0x13C` plus the base object. The final
/// free flag mirrors the standard one-argument release path.
///
/// # Original
/// - Ghidra: `FUN_80787ae0` at `0x80787AE0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80787ae0_FUN_80787ae0.c`
///
/// # Arguments
/// * `object` - candidate actor; ignored when zero.
/// * `free` - positive when the storage should also be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Rewrites the vtable, runs four destructors and the base destructor
/// `0x800F2770`, and optionally calls the allocator free `0x80162920`.
///
/// # Safety
/// `object` must be null or a live actor built by [`fn_80787990`], and no
/// aliasing reference may survive the call.
///
/// # Confidence
/// high - every store and call is literal, and the vtable, array shape and
/// offsets match the wave-88 constructor [`fn_80787990`].
pub unsafe fn fn_80787ae0(object: usize, free: i32) -> usize {
    if object != 0 {
        let embedded = platform::read_u32(object + 0x428) as usize;
        platform::write_u32(object + 0x60, crate::platform::rel(0x8081_92F4));
        if embedded != 0 {
            // unknown: virtual +0x08 destroys the +0x428 sub-object.
            vmethod1(embedded, 0x08, 1);
        }
        // observed: the `object + 0x39C != 0` guard is tautological.
        abi_call2!(0x8016_7EC0, object + 0x39C, 0);
        // unknown: 0x802DCA98 empties the embedded element array
        // (`0x38`-byte elements, six of them) using 0x8064B270.
        abi_call4!(0x802D_CA98, object + 0x1E4, crate::platform::rel(0x8064_B270u32), 0x38, 6);
        abi_call2!(0x8016_9D20, object + 0x1A4, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, object + 0x184, 0xFFFF_FFFF);
        if object != 0 {
            abi_call2!(0x8016_A340, object + 0x158, 0xFFFF_FFFF);
            abi_call2!(0x8016_A780, object + 0x13C, 0xFFFF_FFFF);
            abi_call2!(0x800F_2770, object, 0);
        }
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases a destroyed object of the class torn down by [`fn_80787ae0`].
///
/// # Original
/// - Ghidra: `FUN_8078b620` at `0x8078B620` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b620_FUN_8078b620.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the null guard and both calls are literal.
pub unsafe fn fn_8078b620(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078b840` at `0x8078B840` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b840_FUN_8078b840.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078b840(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078ba60` at `0x8078BA60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078ba60_FUN_8078ba60.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078ba60(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078bc80` at `0x8078BC80` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078bc80_FUN_8078bc80.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078bc80(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078beb0` at `0x8078BEB0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078beb0_FUN_8078beb0.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078beb0(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Releases a destroyed object of the same class as [`fn_8078b620`].
///
/// Byte-identical to [`fn_8078b620`]; see that body for the shared semantics.
///
/// # Original
/// - Ghidra: `FUN_8078c0d0` at `0x8078C0D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c0d0_FUN_8078c0d0.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and, when `free > 0`, `0x80162920`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_8078b620`].
pub unsafe fn fn_8078c0d0(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

// ---------------------------------------------------------------------------
// Wave 115, group 3: the `broom` ride object and its placement helpers
// (0x807883E0..0x8078A410)
//
// The strings `ride_wait_broom`/`broom` identify this actor. `+0x334` is its
// mode word, `+0x41C` the "active" byte, `+0x420` the ride model and `+0x438`
// the slot array read by [`fn_80789e60`]. The `0x38`-stride part adapters at
// `+0x1E4` and the `+0x3EC`/`+0x3F8` indices are shared by the placement
// bodies. Constant tables live at `0x807CFA50..0x807CFB64`.
// ---------------------------------------------------------------------------

/// Sets the broom to mode `0` and marks it active.
///
/// # Original
/// - Ghidra: `FUN_807883E0` at `0x807883E0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807883e0_FUN_807883e0.c`
///
/// # Arguments
/// - `actor`: broom object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x334` and sets the byte `+0x41C`.
///
/// # Safety
/// `actor + 0x41C` must be writable.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn fn_807883e0(actor: usize) {
    platform::write_u32(actor + 0x334, 0);
    platform::write_u8(actor + 0x41C, 1);
}

/// Sets the broom mode to `1`.
///
/// # Original
/// - Ghidra: `FUN_807884D0` at `0x807884D0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807884d0_FUN_807884d0.c`
///
/// # Arguments
/// - `actor`: broom object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `1` at `+0x334`.
///
/// # Safety
/// `actor + 0x334` must be writable.
///
/// # Confidence
/// high - the single store is literal.
pub unsafe fn fn_807884d0(actor: usize) {
    platform::write_u32(actor + 0x334, 1);
}

/// Sets the broom mode to `2` and runs the model's reset callback.
///
/// # Original
/// - Ghidra: `FUN_80788530` at `0x80788530` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788530_FUN_80788530.c`
///
/// # Arguments
/// - `actor`: broom object; vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Vtable slot `+0xA0`, then clears `+0x418`, `+0x33C` and the active byte
/// `+0x41C`.
///
/// # Safety
/// `actor + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - the slot and the three stores are literal.
pub unsafe fn fn_80788530(actor: usize) {
    platform::write_u32(actor + 0x334, 2);
    abi_call1!(ptr_at(ptr_at(actor + 0x60) + 0xA0), actor as u32);
    platform::write_u32(actor + 0x418, 0);
    platform::write_u32(actor + 0x33C, 0);
    platform::write_u8(actor + 0x41C, 0);
}

/// Promotes the broom to mode `1` when the model reports it is grounded.
///
/// # Original
/// - Ghidra: `FUN_80788580` at `0x80788580` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788580_FUN_80788580.c`
///
/// # Arguments
/// - `actor`: broom object; vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0xA4`; when it returns non-zero calls [`fn_807884d0`]
/// and sets `+0x41C`.
///
/// # Safety
/// `actor + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - the guard, call and two stores are literal.
pub unsafe fn fn_80788580(actor: usize) {
    if abi_call1!(ptr_at(ptr_at(actor + 0x60) + 0xA4), actor as u32) != 0 {
        fn_807884d0(actor);
        platform::write_u8(actor + 0x41C, 1);
    }
}

/// Places the broom on its ride model or resets it to mode `1`.
///
/// # Original
/// - Ghidra: `FUN_807885D0` at `0x807885D0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807885d0_FUN_807885d0.c`
///
/// # Arguments
/// - `actor`: broom object; position `+0xAC..+0xB4`, gate byte `+0x124`,
///   ride model `+0x420`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x124` is clear it calls [`fn_807884d0`]; otherwise it passes the
/// ride model's `+0x1C` value and the current position to `0x80788B50` with
/// the truncated count `(int)model[+0x18]`, then calls `0x80788CB0`.
///
/// # Safety
/// `actor` and the model at `+0x420` must be live.
///
/// # Confidence
/// medium - the guard, offsets and argument order are literal; the two callees
/// are identified only by address.
pub unsafe fn fn_807885d0(actor: usize) {
    if platform::read_u8(actor + 0x124) == 0 {
        fn_807884d0(actor);
        return;
    }
    let model = platform::read_u32(actor + 0x420) as usize;
    let mut point = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    let amount = platform::read_f32(model + 0x18) as i32;
    call_f32x3_u32x4(
        crate::platform::rel(0x8078_8B50),
        platform::read_f32(model + 0x1C),
        platform::read_f32(crate::platform::rel(0x807C_FA50)),
        platform::read_f32(crate::platform::rel(0x807C_FA50)),
        actor as u32,
        point.as_mut_ptr() as u32,
        amount as u32,
        0,
    );
    abi_call1!(crate::platform::rel(0x8078_8CB0), actor);
}

/// Returns whether the current player's `+0x5F4` word is zero.
///
/// # Original
/// - Ghidra: `FUN_80789A60` at `0x80789A60` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789a60_FUN_80789a60.c`
///
/// # Arguments
/// None. The player manager is read from `0x8042A284`.
///
/// # Returns
/// `1` when the word is zero, otherwise `0` (the export returns
/// `countLeadingZeros(word) >> 5`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x8042A284` must hold a live manager pointer.
///
/// # Confidence
/// high - the mask and the shift are literal.
pub unsafe fn fn_80789a60() -> u32 {
    let manager = platform::read_u32(0x8042_A284) as usize;
    platform::read_u32(manager + 0x5F4).leading_zeros() >> 5
}

/// Copies the nine placement-table words onto the stack and returns one.
///
/// # Original
/// - Ghidra: `FUN_80789B10` at `0x80789B10` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789b10_FUN_80789b10.c`
///
/// # Arguments
/// - `index`: table index `0..8`; the export performs no bounds check.
///
/// # Returns
/// The selected word from `0x807CFA78..0x807CFA98`.
///
/// # Side effects
/// None beyond the stack copy.
///
/// # Safety
/// `index` must be in `0..9`.
///
/// # Confidence
/// high - the nine loads and the indexed return are literal.
pub unsafe fn fn_80789b10(index: i32) -> u32 {
    let words = [
        platform::read_u32(crate::platform::rel(0x807C_FA78)),
        platform::read_u32(crate::platform::rel(0x807C_FA7C)),
        platform::read_u32(crate::platform::rel(0x807C_FA80)),
        platform::read_u32(crate::platform::rel(0x807C_FA84)),
        platform::read_u32(crate::platform::rel(0x807C_FA88)),
        platform::read_u32(crate::platform::rel(0x807C_FA8C)),
        platform::read_u32(crate::platform::rel(0x807C_FA90)),
        platform::read_u32(crate::platform::rel(0x807C_FA94)),
        platform::read_u32(crate::platform::rel(0x807C_FA98)),
    ];
    words[index as usize]
}

/// Switches the broom's active part and re-times its animation.
///
/// # Original
/// - Ghidra: `FUN_80789B80` at `0x80789B80` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789b80_FUN_80789b80.c`
///
/// # Arguments
/// - `duration`: clip duration in seconds; `0` is replaced by `1.0`.
/// - `actor`: broom object; slot array `+0x438`, part base `+0x1E4`.
/// - `slot`: requested part index; out-of-range slots fall back to `5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the slot name with `0x8023A0B0`, and when the index changes copies
/// the old index/ratio, stores the new part, sets the two `0x807CFA9C` /
/// `0x807CFA50` rates divided by `duration`, and re-arms the part's alpha with
/// `0x80168FE0`.
///
/// # Safety
/// `actor` must be live and the slot array at `+0x438` readable.
///
/// # Confidence
/// medium - the export drops the first argument of `0x80168FE0`; the value is
/// recovered from the otherwise unused `DAT_807CFA08` load.
pub unsafe fn fn_80789b80(duration: f32, actor: usize, slot: i32) {
    let name = platform::read_u32(
        platform::read_u32(actor + 0x438) as usize + (slot as usize) * 4,
    );
    let mut index = slot;
    if abi_call2!(0x8023_A0B0, actor + 0x1A0, name) == 0 {
        index = 5;
    }
    if index != platform::read_i32(actor + 0x3EC) {
        let mut length = duration;
        if length == platform::read_f32(crate::platform::rel(0x807C_FA08)) {
            length = platform::read_f32(crate::platform::rel(0x807C_FA50));
        }
        platform::write_u32(actor + 0x3F8, platform::read_u32(actor + 0x3EC));
        platform::write_f32(actor + 0x3FC, platform::read_f32(crate::platform::rel(0x807C_FA50)));
        platform::write_i32(actor + 0x3EC, index);
        platform::write_f32(
            actor + 0x400,
            (platform::read_f32(crate::platform::rel(0x807C_FA9C)) as f64 / length as f64) as f32,
        );
        platform::write_f32(actor + 0x3F0, platform::read_f32(crate::platform::rel(0x807C_FA08)));
        platform::write_f32(
            actor + 0x3F4,
            (platform::read_f32(crate::platform::rel(0x807C_FA50)) as f64 / length as f64) as f32,
        );
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_FA08)),
            (actor + (index as usize) * 0x38 + 0x1E4) as u32,
        );
    }
}

/// Advances the broom's two animation parts and clamps their ratios.
///
/// # Original
/// - Ghidra: `FUN_80789C60` at `0x80789C60` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789c60_FUN_80789c60.c`
///
/// # Arguments
/// - `actor`: broom object; animation wrapper `+0x39C`, two `0x0C`-byte
///   records starting at `+0x3F0`, indices `+0x3EC`/`+0x3F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops two slots with `0x80165780`, runs the active part's `+0x14`
/// callback twice, advances and clamps each ratio to
/// `[0x807CFA08, 0x807CFA50]`, then pushes the two rates into
/// `0x801656C0`.
///
/// # Safety
/// `actor` must be live with both parts initialised.
///
/// # Confidence
/// medium - the loops and stores are literal; the callback is an indirect call
/// whose receiver is not printed by the export.
pub unsafe fn fn_80789c60(actor: usize) {
    for i in 0..2 {
        abi_call2!(0x8016_5780, actor + 0x39C, i);
    }
    let high = platform::read_f32(crate::platform::rel(0x807C_FA50));
    let low = platform::read_f32(crate::platform::rel(0x807C_FA08));
    let mut record = actor;
    for _ in 0..2 {
        let part = actor
            + platform::read_i32(record + 0x3EC) as usize * 0x38
            + 0x1E4;
        vmethod0(part, 0x14);
        let value = platform::read_f32(record + 0x3F0) + platform::read_f32(record + 0x3F4);
        platform::write_f32(record + 0x3F0, value);
        if value > high {
            platform::write_f32(record + 0x3F0, high);
        }
        if platform::read_f32(record + 0x3F0) < low {
            platform::write_f32(record + 0x3F0, low);
        }
        record += 0xC;
    }
    call_f32_u32x3(
        0x8016_56C0,
        platform::read_f32(actor + 0x3F0),
        (actor + 0x39C) as u32,
        0,
        (actor + platform::read_i32(actor + 0x3EC) as usize * 0x38 + 0x1E4) as u32,
    );
    call_f32_u32x3(
        0x8016_56C0,
        platform::read_f32(actor + 0x3FC),
        (actor + 0x39C) as u32,
        1,
        (actor + platform::read_i32(actor + 0x3F8) as usize * 0x38 + 0x1E4) as u32,
    );
}

/// Stops the slot selected by `+0x438` and releases its part.
///
/// # Original
/// - Ghidra: `FUN_80789E60` at `0x80789E60` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789e60_FUN_80789e60.c`
///
/// # Arguments
/// - `actor`: broom object; name object `+0x1A0`, slot array `+0x438`.
/// - `slot`: requested slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the slot name with `0x8023A0B0`; when it is absent the slot becomes
/// `5`, then releases the `0x38`-stride part at `+0x1E4` with `0x80169020`.
///
/// # Safety
/// `actor` must be live and the slot array readable.
///
/// # Confidence
/// high - the fallback, stride and call are literal.
pub unsafe fn fn_80789e60(actor: usize, slot: i32) {
    let name = platform::read_u32(
        platform::read_u32(actor + 0x438) as usize + (slot as usize) * 4,
    );
    let mut index = slot;
    if abi_call2!(0x8023_A0B0, actor + 0x1A0, name) == 0 {
        index = 5;
    }
    abi_call1!(0x8016_9020, actor + (index as usize) * 0x38 + 0x1E4);
}

/// Recomputes the broom's lean angle from the stick and the slope.
///
/// # Original
/// - Ghidra: `FUN_8078A170` at `0x8078A170` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a170_FUN_8078a170.c`
///
/// # Arguments
/// - `actor`: broom object; input angle `+0x430`, smoothed lean `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Converts the `0x801611C0` result from the folded `2^52` integer sequence,
/// scales it by `0x8042DCD8`, clamps it to `[0x807CFAEC, 0x807CFAC0]` when it
/// leaves the neutral band, then low-passes the lean with
/// `0x807CFA64`/`0x807CFA58`.
///
/// # Safety
/// `actor` must be live at `+0x430`/`+0x434`.
///
/// # Confidence
/// medium - the folded integer-to-float sequence is reproduced bit for bit;
/// the two clamp bounds are pool values.
pub unsafe fn fn_8078a170(actor: usize) {
    let target = platform::read_u32(0x8042_A1A0) as usize;
    let dx = platform::read_f32(target + 0xAC) - platform::read_f32(actor + 0xAC);
    let dz = platform::read_f32(target + 0xB4) - platform::read_f32(actor + 0xB4);
    let raw = platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> i16)(dx, dz);
    let bits = 0x4330_0000_0000_0000u64
        | ((raw as i32 as u32) ^ 0x8000_0000) as u64;
    let angle = ((f64::from_bits(bits) - read_f64(crate::platform::rel(0x807C_FAC8))) as f32)
        * platform::read_f32(0x8042_DCD8);
    platform::write_f32(actor + 0x430, angle);
    let neutral = platform::read_f32(crate::platform::rel(0x807C_FA08));
    if angle < neutral && angle < platform::read_f32(crate::platform::rel(0x807C_FAEC)) {
        platform::write_f32(actor + 0x430, platform::read_f32(crate::platform::rel(0x807C_FAEC)));
    }
    if neutral < platform::read_f32(actor + 0x430)
        && platform::read_f32(crate::platform::rel(0x807C_FAC0)) < platform::read_f32(actor + 0x430)
    {
        platform::write_f32(actor + 0x430, platform::read_f32(crate::platform::rel(0x807C_FAC0)));
    }
    platform::write_f32(
        actor + 0x434,
        platform::read_f32(crate::platform::rel(0x807C_FA64)) * platform::read_f32(actor + 0x434)
            + platform::read_f32(crate::platform::rel(0x807C_FA58)) * platform::read_f32(actor + 0x430),
    );
}

/// Destroys the broom class, then frees it when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_8078A410` at `0x8078A410` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a410_FUN_8078a410.c`
///
/// # Arguments
/// - `object`: broom object; null is allowed.
/// - `free`: when `> 0`, the storage is released with `0x80162920`.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls [`fn_80787ae0`]`(object, 0)` and conditionally `0x80162920(object)`.
///
/// # Safety
/// `object` must be null or a live broom instance; `fn_80787ae0` requires the
/// same class layout.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn fn_8078a410(object: usize, free: i32) -> usize {
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_7AE0u32), || fn_80787ae0(object, 0));
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Configures both emitter panes of one 56-byte slot and forwards the request.
///
/// Two identical groups (host `+0x1A4` with emitter `+0x4BC`, and host `+0x610`
/// with emitter `+0x564`) each push `b` and `c` into the emitter, reset the host
/// and register the emitter with `a`. A positive `b` spawns the `broom` effect
/// through `0x80103410` and stores its handle at `+0x660`; a live `+0x448`
/// forwards the same triple to the sibling `0x80776C80` with `index - 1`.
///
/// # Original
/// - Ghidra: `FUN_8078b1d0` at `0x8078B1D0` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b1d0_FUN_8078b1d0.c`
///
/// # Arguments
/// * `this` - actor owning the two hosts and the `broom` handle.
/// * `index` - slot number; the call sites pass `0` and `1`.
/// * `a`, `b`, `c` - the float triple; the call sites pass all zero, or
///   `a = 5.0` with `b = c = 0.0`. `// unknown:` position, scale or colour.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight emitter calls, one optional spawn, one handle store and one optional
/// tail call into `0x80776C80`.
///
/// # Safety
/// `this` must be a live actor, the emitters writable and the spawner behind
/// `0x8042A26C` loaded.
///
/// # Confidence
/// medium - every operand and both guards are literal; the meaning of the
/// `a`/`b`/`c` triple and the four emitter contracts are not visible here.
pub unsafe fn fn_8078b1d0(this: usize, index: u32, a: f32, b: f32, c: f32) {
    let emitter = this + index as usize * 56;

    // unknown: 0x801680E0 / 0x80168FE0 set the two emitter values.
    call_f32_u32(0x8016_80E0, b, (emitter + 0x4BC) as u32);
    call_f32_u32(0x8016_8FE0, c, (emitter + 0x4BC) as u32);
    abi_call2!(0x8016_8520, this + 0x1A4, 0);
    call_f32_u32x2(0x8016_9F80, a, (this + 0x1A4) as u32, (emitter + 0x4BC) as u32);

    call_f32_u32(0x8016_80E0, b, (emitter + 0x564) as u32);
    call_f32_u32(0x8016_8FE0, c, (emitter + 0x564) as u32);
    abi_call2!(0x8016_8520, this + 0x610, 0);
    call_f32_u32x2(0x8016_9F80, a, (this + 0x610) as u32, (emitter + 0x564) as u32);

    if platform::read_f32(crate::platform::rel(0x807C_FB60)) < b {
        // unknown: 0x80103410 is the effect spawner; 25 is the effect id and
        // 0x8081973C is the "broom" resource name.
        let handle = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            25,
            this + 0x610,
            crate::platform::rel(0x8081_973Cu32),
            0,
            0
        );
        platform::write_u32(this + 0x660, handle);
    }

    if platform::read_u32(this + 0x448) != 0 {
        // observed: `index - 1` wraps, so slot 0 passes 0xFFFFFFFF.
        call_f32x3_u32x2(
            crate::platform::rel(0x8077_6C80),
            a,
            b,
            c,
            platform::read_u32(this + 0x448),
            index.wrapping_sub(1),
        );
    }
}

/// Plays one of two broom animation clips and binds the actor to a variant.
///
/// Converts `flag` into a `0`/`1` index, plays the five-second clip through
/// [`fn_80789b80`], resolves the animation name from the two-entry table at
/// `0x80819658` (`"ride_wait_broom"`, `"fly_broom"`), and only when the slot
/// handle is non-null binds `this+0x610` to the variant sub-object at
/// `this + 0x44C + 56 * index`.
///
/// # Original
/// - Ghidra: `FUN_8078b120` at `0x8078B120` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b120_FUN_8078b120.c`
///
/// # Arguments
/// * `this` - actor: layout at `+0x60C`, rider anchor `+0x610`, variant array
///   at `+0x44C`.
/// * `flag` - zero selects index `0`, any non-zero value index `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts an animation, looks up a named layout part, and on success calls
/// `0x801651F0` and `0x80169F80` on the variant.
///
/// # Safety
/// `this` must be a live actor and the name table must hold two valid pointers.
///
/// # Confidence
/// medium - every operand is decoded and the export agrees; the animation-name
/// semantics and the `+0x610`/`+0x44C` sub-object pair are inferred.
pub unsafe fn fn_8078b120(this: usize, flag: u32) {
    // observed: `neg` / `or` / `rlwinm 1,31,31` - 0 when flag == 0, else 1.
    let index = ((flag.wrapping_neg() | flag) >> 31) as usize;

    // observed: f1 = 5.0 (0x807CFB64), r3 = this, r4 = index.
    crate::platform::in_frame(crate::platform::rel(0x8078_9B80u32), || fn_80789b80(5.0, this, index as i32));

    // observed: `lwzx` over the pointer table at 0x80819658.
    let name = platform::read_u32(crate::platform::rel(0x8081_9658) + 4 * index);
    let mut handle = crate::platform::GuestLocal::new( abi_call2!(0x8023_A0B0, this + 0x60C, name));
    if *handle == 0 {
        return;
    }

    // observed: `mulli r0,index,0x38` then `addi 0x44C`.
    let target = this + 0x44C + 56 * index;
    // observed: `stw r3,8(r1)` then `addi r5,r1,8` - the handle slot is an out
    // parameter.
    abi_call4!(
        0x8016_51F0,
        target,
        this + 0x610,
        (handle.as_mut_ptr() as *mut u32) as u32,
        0
    );
    call_f32_u32x2(0x8016_9F80, 5.0, (this + 0x610) as u32, target as u32);
}

/// Handles one command of the point-result date-file screen.
///
/// The first phase (when `run_first` is non-zero) dispatches `0x2A`, `0x2D`,
/// `0x3A`, `0x3B` and `0x76`: it copies the model position out of `0x80788AE0`,
/// lifts it by the `vtable[0x88]` height, submits `wm_effect_record_submit`
/// records `0x4E`/`0x4F`/`0x50`, spawns the door object and arms the `+0x424`
/// ten-frame countdown. The second phase always runs and finishes the screen by
/// setting `+0x139`.
///
/// # Original
/// - Ghidra: `FUN_807886e0` at `0x807886E0` (1,004 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807886e0_FUN_807886e0.c`
///
/// # Arguments
/// * `this` - screen object; vtable `+0x60`, state `+0x4`, countdown `+0x424`,
///   record `+0x420`, finished flag `+0x139`.
/// * `command` - `0x2A`, `0x2D`, `0x3A`, `0x3B`, `0x76`, `0x88`; `-1` returns.
/// * `run_first` - non-zero runs the submit phase before the state phase.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Submits effect records, spawns `0x80785600`, ticks the countdown and writes
/// the visibility/finished bytes.
///
/// # Safety
/// `this`, `[0x8042A27C]` and `[this+0x420]` must be live; the vtable slots
/// must be callable.
///
/// # Confidence
/// medium - all six command arms, the four vtable slots and the five effect ids
/// are literal; `0x80788AE0`/`0x80788B50`/`0x80788CB0` stay address-only.
pub unsafe fn fn_807886e0(this: usize, command: i32, run_first: i32) {
    if command == -1 {
        return;
    }
    let state = (platform::read_u32(this + 4) & 0xFF) as i32;

    if run_first != 0 {
        if command == 0x2A {
            platform::write_u8(this + 0x124, 1);
            let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call2!(crate::platform::rel(0x8078_8AE0), position.as_mut_ptr(), this);
            let vtable = ptr_at(this + 0x60);
            let height = call_f32_1(ptr_at(vtable + 0x88), this as u32);
            position[1] += height;
            abi_call4!(
                0x8010_5240,
                platform::read_u32(0x8042_A27C),
                0x4Eu32,
                this + 0xAC,
                1u32
            );
            call_f32x3_u32x4(
                crate::platform::rel(0x8078_8B50),
                platform::read_f32(crate::platform::rel(0x807C_FA54)), // observed: 13.0
                platform::read_f32(crate::platform::rel(0x807C_FA58)), // observed: 0.1
                platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                this as u32,
                position.as_ptr() as u32,
                0x2Du32,
                0u32,
            );
        } else if command == 0x2D {
            let vtable = ptr_at(this + 0x60);
            abi_call1!(ptr_at(vtable + 0x98), this);
        } else if command == 0x3A {
            if state == 3 || state == 4 {
                let vtable = ptr_at(this + 0x60);
                abi_call1!(ptr_at(vtable + 0x68), this);
            } else {
                let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call2!(crate::platform::rel(0x8078_8AE0), position.as_mut_ptr(), this);
                position[1] -= platform::read_f32(crate::platform::rel(0x807C_FA0C)); // observed: 100.0
                call_f32x3_u32x4(
                    crate::platform::rel(0x8078_8B50),
                    platform::read_f32(crate::platform::rel(0x807C_FA5C)), // observed: 5.0
                    platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                    platform::read_f32(crate::platform::rel(0x807C_FA58)), // observed: 0.1
                    this as u32,
                    position.as_ptr() as u32,
                    0x0Fu32,
                    1u32,
                );
                platform::write_i32(this + 0x424, 10);
            }
        } else if command == 0x3B {
            if state == 2 {
                let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call2!(crate::platform::rel(0x8078_8AE0), position.as_mut_ptr(), this);
                let vtable = ptr_at(this + 0x60);
                position[1] += call_f32_1(ptr_at(vtable + 0x88), this as u32);
                let variant = abi_call1!(ptr_at(vtable + 0x8C), this);
                call_f32x3_u32x4(
                    crate::platform::rel(0x8078_8B50),
                    platform::read_f32(crate::platform::rel(0x807C_FA60)), // observed: 10.0
                    platform::read_f32(crate::platform::rel(0x807C_FA58)), // observed: 0.1
                    platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                    this as u32,
                    position.as_ptr() as u32,
                    variant,
                    0u32,
                );
                abi_call1!(crate::platform::rel(0x8078_5600), 1u32);
                abi_call4!(
                    0x8010_5240,
                    platform::read_u32(0x8042_A27C),
                    0x50u32,
                    this + 0xAC,
                    1u32
                );
            }
        } else if command == 0x76 {
            if state != 3 && state != 4 {
                abi_call4!(
                    0x8010_5240,
                    platform::read_u32(0x8042_A27C),
                    0x4Fu32,
                    this + 0xAC,
                    1u32
                );
            }
        }
    }

    if command == 0x2A {
        if abi_call1!(crate::platform::rel(0x8078_9A60), this) != 0 && abi_call1!(crate::platform::rel(0x8078_8CB0), this) != 0 {
            let record = platform::read_u32(this + 0x420) as usize;
            abi_call5!(
                0x8015_F200,
                (this + 0x102) as u32,
                0u32,
                platform::read_u16(record + 0x20) as i16 as i32 as u32,
                platform::read_u16(record + 0x22) as i16 as i32 as u32,
                platform::read_u16(record + 0x24) as i16 as i32 as u32
            );
            // observed: the angle mirror is written before the zero test.
            let angle = platform::read_u16(this + 0x102);
            platform::write_u16(this + 0x108, angle);
            if angle == 0 {
                platform::write_u8(this + 0x139, 1);
            }
        }
    } else if command == 0x2D {
        let vtable = ptr_at(this + 0x60);
        abi_call1!(ptr_at(vtable + 0x9C), this);
    } else if command == 0x3A {
        if abi_call1!(crate::platform::rel(0x8078_8CB0), this) != 0 {
            platform::write_u8(this + 0x139, 1);
        }
        if platform::read_i32(this + 0x424) == 0 && state != 3 {
            abi_call1!(crate::platform::rel(0x8078_5600), 1u32);
        }
        let countdown = platform::read_i32(this + 0x424) - 1;
        platform::write_i32(this + 0x424, countdown);
    } else if command == 0x3B {
        if abi_call1!(crate::platform::rel(0x8078_8CB0), this) != 0 {
            platform::write_u8(this + 0x139, 1);
        }
    } else if command == 0x88 {
        if platform::read_i32(this + 0x334) == 1 {
            let vtable = ptr_at(this + 0x60);
            abi_call1!(ptr_at(vtable + 0x68), this);
        }
    } else {
        platform::write_u8(this + 0x139, 1);
    }
}

/// Runs the four-state body of the `broom` ride object after placement.
///
/// State 0 and state 1 lerp the broom's roll/pitch accumulator `+0x3C4` from
/// its rate `+0x3C8` and drive the three model scales at `+0xDC`; state 1 also
/// spawns the `0x272`-class helper `0x8075F9E0` once the ride is within ten
/// units of the dismount point, then runs the dismount arm (door spawn
/// `0x80785600`, part switch `0x80789B80`, world-map effect `0x80103390`) when
/// the reset flag `0x800F6390` fired this frame. State 2 releases the part and
/// advances to state 3, which returns 1.
///
/// # Original
/// - Ghidra: `FUN_80788cb0` at `0x80788CB0` (788 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788cb0_FUN_80788cb0.c`
///
/// # Arguments
/// * `this` - broom ride object; state `+0x338`, mode `+0x3CC`, dismount flag
///   `+0x33C`, part `+0x35C`, roll `+0x3C4`/`+0x3C8`, rider byte `+0x41C`,
///   parameter block `+0x420`.
///
/// # Returns
/// `1` when state 3 (finished) is reached, `0` for every other state.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, `+0x3C4`, `+0x338`, the four attitude caches and the
/// default-scene flag via `0x80785600`; spawns the dismount helper and posts
/// effect `0x17` through `0x80103390`.
///
/// # Safety
/// `this` must be a live broom object; `+0x420` must point at a parameter block
/// with a readable scale word at `+4` whenever a lerp runs.
///
/// # Confidence
/// high - both distance thresholds (100.0, 10.0), the `0.9`/`0.1` blend, the
/// four state words and every call argument are literal; the `0x2 - v` slot
/// idiom at `0x80788EE4` is `v == 2 ? 0 : 1`.
pub unsafe fn fn_80788cb0(this: usize) -> u32 {
    let mut reset = false;
    if abi_call1!(0x800F_6390, this) != 0 {
        platform::write_f32(this + 0x10C, 0.0);
        platform::write_f32(this + 0x114, 0.0);
        platform::write_f32(this + 0x0EC, 0.0);
        platform::write_f32(this + 0x118, 0.0);
        reset = true;
    }

    match platform::read_i32(this + 0x338) {
        0 => {
            if platform::read_i32(this + 0x3CC) == 0 {
                let do_lerp = if platform::read_i32(this + 0x33C) == 0 {
                    true
                } else {
                    // observed: 0x801C1650 returns the squared distance in f1, and
                    // 0x802BE470 (a square root) takes it straight from f1.
                    let squared = call_u32x2_f32(0x801C_1650, (this + 0x40C) as u32, (this + 0xAC) as u32);
                    f32_of_f32(0x802B_E470, squared) < platform::read_f32(crate::platform::rel(0x8081_4C10))
                };
                if do_lerp {
                    let value = platform::read_f32(crate::platform::rel(0x807C_FA64))
                        * platform::read_f32(this + 0x3C4)
                        + platform::read_f32(crate::platform::rel(0x807C_FA58)) * platform::read_f32(this + 0x3C8);
                    platform::write_f32(this + 0x3C4, value);
                    let parameters = platform::read_u32(this + 0x420) as usize;
                    let scale = platform::read_f32(parameters + 4) * value;
                    platform::write_f32(this + 0xDC, scale);
                    platform::write_f32(this + 0xE0, scale);
                    platform::write_f32(this + 0xE4, scale);
                }
            }
            if platform::read_f32(this + 0xB0) < platform::read_f32(this + 0xBC) {
                platform::write_i32(this + 0x338, 1);
            }
        }
        1 => {
            if platform::read_i32(this + 0x3CC) == 1 {
                let do_lerp = if platform::read_i32(this + 0x33C) == 0 {
                    true
                } else {
                    // observed: 0x801C1650 returns the squared distance in f1, and
                    // 0x802BE470 (a square root) takes it straight from f1.
                    let squared = call_u32x2_f32(0x801C_1650, (this + 0x40C) as u32, (this + 0xAC) as u32);
                    f32_of_f32(0x802B_E470, squared) < platform::read_f32(crate::platform::rel(0x8081_4C10))
                };
                if do_lerp {
                    let value = platform::read_f32(crate::platform::rel(0x807C_FA64))
                        * platform::read_f32(this + 0x3C4)
                        + platform::read_f32(crate::platform::rel(0x807C_FA58)) * platform::read_f32(this + 0x3C8);
                    platform::write_f32(this + 0x3C4, value);
                    let parameters = platform::read_u32(this + 0x420) as usize;
                    let scale = platform::read_f32(parameters + 4) * value;
                    platform::write_f32(this + 0xDC, scale);
                    platform::write_f32(this + 0xE0, scale);
                    platform::write_f32(this + 0xE4, scale);
                }
            }
            if platform::read_i32(this + 0x33C) != 0 && platform::read_i32(this + 0x35C) == 9 {
                // observed: 0x801C1650 returns the squared distance in f1, and
                // 0x802BE470 (a square root) takes it straight from f1.
                let squared = call_u32x2_f32(0x801C_1650, (this + 0x40C) as u32, (this + 0xAC) as u32);
                if f32_of_f32(0x802B_E470, squared) < platform::read_f32(crate::platform::rel(0x8081_4C24)) {
                    // observed: two single-precision arguments in f1/f2.
                    call_f32x2(
                        crate::platform::rel(0x8075_F9E0),
                        platform::read_f32(crate::platform::rel(0x807C_FA50)),
                        platform::read_f32(crate::platform::rel(0x807C_FA08)),
                    );
                }
            }
            if reset {
                if abi_call1!(0x8010_15E0, platform::read_u32(0x8042_A1AC)) == 0x2A {
                    abi_call1!(crate::platform::rel(0x8078_5600), 1u32);
                }
                if platform::read_u8(this + 0x41C) == 0 {
                    let open = if platform::read_i32(this + 0x334) == 2 {
                        0u32
                    } else {
                        1u32
                    };
                    abi_call1!(crate::platform::rel(0x8078_5600), open);
                } else {
                    if platform::read_i32(this + 0x334) == 2 {
                        abi_call1!(crate::platform::rel(0x8078_5600), 0u32);
                    }
                    call_f32_u32x2(
                        crate::platform::rel(0x8078_9B80),
                        platform::read_f32(crate::platform::rel(0x807C_FA5C)),
                        this as u32,
                        4u32,
                    );
                }
                platform::write_i32(this + 0x338, 2);
                if (platform::read_i32(this + 0x33C) == 0
                    || platform::read_i32(this + 0x35C) != 9)
                    && platform::read_u8(0x8042_A24D) != 7
                {
                    abi_call5!(
                        0x8010_3390,
                        platform::read_u32(0x8042_A26C),
                        0x17u32,
                        this + 0xAC,
                        this + 0x100,
                        crate::platform::rel(0x8083_2D10u32)
                    );
                }
            }
        }
        2 => {
            let present = platform::read_u8(this + 0x41C);
            if (present != 0 && abi_call2!(crate::platform::rel(0x8078_9E60), this, 4u32) != 0) || present == 0 {
                call_f32_u32x2(crate::platform::rel(0x8078_9B80), platform::read_f32(crate::platform::rel(0x807C_FA5C)), this as u32, 0u32);
                platform::write_i32(this + 0x338, 3);
            }
        }
        3 => return 1,
        _ => return 0,
    }

    0
}

/// Model/clip binder of the world-map Kameck actor.
///
/// Loads `g3d/kameck.brres` into `+0x60C`, builds the `kameck_broom` pane and its
/// `+0x610` animation object, binds the two ride clips (`ride_wait_broom`,
/// `fly_broom`) at `+0x44C`, hides the `wand_model_root` / `wand_model` nodes,
/// binds the three `fly_wmap_A1/B1/B2` clips at `+0x4BC` and the three
/// `fly_wmap_broom_A1/B1/B2` clips at `+0x564`, and releases the animation
/// accessor.
///
/// # Original
/// - Ghidra: `FUN_8078a8f0` at `0x8078A8F0` (632 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a8f0_FUN_8078a8f0.c`
///
/// # Arguments
/// * `this` - the Kameck world-map actor; `+0x1A0` is its pre-existing `kameck`
///   model handle (read only, set by the constructor chain).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x60C`, `+0x610`, the six clip entries and their per-entry bytes at
/// `+0x480`/`+0x4F0`/`+0x598`, and clears bit `0x100` of the two wand nodes'
/// `+0x14` flag words.
///
/// # Safety
/// `this` must be live and every handle at `+0x1A0`/`+0x1A4`/`+0x60C` readable.
///
/// # Confidence
/// high - every string, clip id, frame value and call argument is literal; there
/// is no `psq` word in the body.
pub unsafe fn fn_8078a8f0(this: usize) {
    // 1./2. Archive handle and the broom model.
    let handle = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_9704u32),
        crate::platform::rel(0x8081_96F0u32),
    );
    platform::write_u32(this + 0x60C, handle);

    let mut broom = crate::platform::GuestLocal::new( abi_call2!(0x8023_9E30, this + 0x60C, crate::platform::rel(0x8081_970Cu32)));
    abi_call6!(
        0x8016_9D90,
        this + 0x610,
        (broom.as_mut_ptr() as *mut u32) as u32,
        this + 0x184,
        0x20,
        1,
        0,
    );

    // 4. Two ride clips at +0x44C, end frame 0.0, current frame 1.0.
    let mut entry = this + 0x44C;
    for i in 0..2usize {
        let mut anim = crate::platform::GuestLocal::new( abi_call2!(
            0x8023_A0B0,
            this + 0x60C,
            platform::read_u32(crate::platform::rel(0x8081_9658) + i * 4),
        ));
        if *anim != 0 {
            let mut model = crate::platform::GuestLocal::new( *broom);
            abi_call5!(
                0x8016_50D0,
                entry,
                (model.as_mut_ptr() as *mut u32) as u32,
                (anim.as_mut_ptr() as *mut u32) as u32,
                this + 0x184,
                0,
            );
            platform::write_u8(
                this + 0x480 + i * 0x38,
                platform::read_u32(crate::platform::rel(0x807C_FB68) + i * 4) as u8,
            );
            call_f32_u32(0x8016_8FE0, 0.0, entry as u32);
            call_f32_u32(0x8016_80E0, 1.0, entry as u32);
        }
        entry += 0x38;
    }
    call_f32_u32x2(0x8016_9F80, 0.0, (this + 0x610) as u32, (this + 0x44C) as u32);

    // 6./7. Hide the two wand nodes.
    let node = crate::platform::GuestLocal::new( abi_call1!(0x8016_8400, this + 0x1A4));
    let hit_root = abi_call2!(0x8023_B200, (node.as_ptr() as *const u32) as u32, crate::platform::rel(0x8081_9720u32));
    if hit_root != 0 {
        let p = hit_root as usize;
        platform::write_u32(p + 0x14, platform::read_u32(p + 0x14) & !0x100);
    }
    let hit_model = abi_call2!(0x8023_B200, (node.as_ptr() as *const u32) as u32, crate::platform::rel(0x8081_9730u32));
    if hit_model != 0 {
        let p = hit_model as usize;
        platform::write_u32(p + 0x14, platform::read_u32(p + 0x14) & !0x100);
    }

    // 8. The two map models.
    let kameck = abi_call2!(0x8023_9E30, this + 0x1A0, crate::platform::rel(0x8081_9704u32));
    let broom2 = abi_call2!(0x8023_9E30, this + 0x60C, crate::platform::rel(0x8081_970Cu32));

    // 9. Three map clips and three broom clips, both from frame 0.0 to 0.0.
    for i in 0..3usize {
        let mut map_anim = crate::platform::GuestLocal::new( abi_call2!(
            0x8023_A0B0,
            this + 0x1A0,
            platform::read_u32(crate::platform::rel(0x8081_9690) + i * 4),
        ));
        if *map_anim != 0 {
            let target = this + 0x4BC + i * 0x38;
            let mut model = crate::platform::GuestLocal::new( kameck);
            abi_call5!(
                0x8016_50D0,
                target,
                (model.as_mut_ptr() as *mut u32) as u32,
                (map_anim.as_mut_ptr() as *mut u32) as u32,
                this + 0x184,
                0,
            );
            platform::write_u8(this + 0x4F0 + i * 0x38, 1);
            call_f32_u32(0x8016_8FE0, 0.0, target as u32);
            call_f32_u32(0x8016_80E0, 0.0, target as u32);
        }

        let mut broom_anim = crate::platform::GuestLocal::new( abi_call2!(
            0x8023_A0B0,
            this + 0x60C,
            platform::read_u32(crate::platform::rel(0x8081_96D8) + i * 4),
        ));
        if *broom_anim != 0 {
            let target = this + 0x564 + i * 0x38;
            let mut model = crate::platform::GuestLocal::new( broom2);
            abi_call5!(
                0x8016_50D0,
                target,
                (model.as_mut_ptr() as *mut u32) as u32,
                (broom_anim.as_mut_ptr() as *mut u32) as u32,
                this + 0x184,
                0,
            );
            platform::write_u8(this + 0x598 + i * 0x38, 1);
            call_f32_u32(0x8016_8FE0, 0.0, target as u32);
            call_f32_u32(0x8016_80E0, 0.0, target as u32);
        }
    }

    // 10. Release the animation accessor.
    abi_call1!(0x800F_2A40, this + 0x610);
}

/// Completes the spawn of a World-7 Koopa actor.
///
/// Runs the model/binding pass and the pre-create hooks, snapshots the pose,
/// chooses the per-player visibility (players 1 and 3 place the actor on the
/// `"Koopa"` node and aim it at the target object cell `0x8042A1A0`; player 2
/// drops it 100 units; player 0 hides it), then publishes the state word `6` and
/// allocates the 28-byte point record.
///
/// # Original
/// - Ghidra: `FUN_80787bd0` at `0x80787BD0` (620 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80787bd0_FUN_80787bd0.c`
///
/// # Arguments
/// * `this` - the actor; player index in the low byte of `+0x004`, position
///   `+0x0AC`, scale `+0x0DC`, parameter record `+0x420`.
///
/// # Returns
/// `1` - the create callback always reports success.
///
/// # Side effects
/// Writes the pose, scale, state `+0x3E8`, the delta `+0x3DC..+0x3E4` and the new
/// record pointer `+0x428`, and allocates `0x1C` bytes at `0x802B9210`.
///
/// # Safety
/// `this` must be live, `+0x60` a valid class vtable and `+0x420` a readable
/// parameter block covering `+0x28`.
///
/// # Confidence
/// medium - every store, branch and constant is literal; the seven virtual slots
/// are fixed by their use but named only by offset.
pub unsafe fn fn_80787bd0(this: usize) -> u32 {
    actor_method0(this, 0x94);
    abi_call1!(crate::platform::rel(0x8078_8090), this);
    actor_method0(this, 0x78);
    abi_call1!(crate::platform::rel(0x8078_82E0), this);

    // Previous position snapshot.
    platform::write_u32(this + 0x128, platform::read_u32(this + 0xAC));
    platform::write_u32(this + 0x12C, platform::read_u32(this + 0xB0));
    platform::write_u32(this + 0x130, platform::read_u32(this + 0xB4));
    // observed: vtable `+0xAC` returns f32; Ghidra prints a widening `(double)`.
    let speed = actor_method0_f32(this, 0xAC);
    platform::write_f32(this + 0x134, speed);
    actor_method0(this, 0x90);

    let kind = platform::read_u32(this + 4) & 0xFF;
    let param = platform::read_u32(this + 0x420) as usize;
    let one = platform::read_f32(param + 4);
    platform::write_f32(this + 0xDC, one);
    platform::write_f32(this + 0xE0, one);
    platform::write_f32(this + 0xE4, one);

    // 0x807CFA0C is 100.0f, 0x807CFA10 is 0.01f.
    let drop = platform::read_f32(crate::platform::rel(0x807C_FA0C));
    let small = platform::read_f32(crate::platform::rel(0x807C_FA10));

    if kind == 1 || kind == 3 {
        let mut pos = crate::platform::GuestLocal::new( [0.0f32; 3]);
        // 0x80788AE0 fills the buffer with the world position of node "Koopa".
        abi_call2!(crate::platform::rel(0x8078_8AE0), pos.as_mut_ptr() as u32, this);
        platform::write_f32(this + 0xAC, pos[0]);
        platform::write_f32(this + 0xB0, pos[1]);
        platform::write_f32(this + 0xB4, pos[2]);
        let offset = actor_method0_f32(this, 0x88);
        let y = pos[1] + offset;
        platform::write_f32(this + 0xB0, y);
        let target = platform::read_u32(0x8042_A1A0) as usize;
        platform::write_f32(this + 0x3DC, platform::read_f32(target + 0xAC) - pos[0]);
        platform::write_f32(this + 0x3E0, platform::read_f32(target + 0xB0) - y);
        platform::write_f32(this + 0x3E4, platform::read_f32(target + 0xB4) - pos[2]);
    } else if kind == 2 {
        let mut pos = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(crate::platform::rel(0x8078_8AE0), pos.as_mut_ptr() as u32, this);
        platform::write_f32(this + 0xAC, pos[0]);
        platform::write_f32(this + 0xB0, pos[1]);
        platform::write_f32(this + 0xB4, pos[2]);
        platform::write_f32(this + 0xB0, pos[1] - drop);
        platform::write_f32(this + 0xDC, small);
        platform::write_f32(this + 0xE0, small);
        platform::write_f32(this + 0xE4, small);
    } else if kind == 0 {
        platform::write_f32(this + 0xDC, small);
        platform::write_f32(this + 0xE0, small);
        platform::write_f32(this + 0xE4, small);
    }

    actor_method0(this, 0xA8);
    abi_call1!(crate::platform::rel(0x8078_83E0), this);
    actor_method0(this, 0x74);

    // 0x807CFA08 is 0.0f.
    platform::write_f32(this + 0x3C4, 0.0);
    platform::write_f32(this + 0x434, 0.0);
    platform::write_i32(this + 0x3E8, 6);

    let record = abi_call1!(0x802B_9210, 0x1C) as usize;
    if record != 0 {
        platform::write_u32(record, 0x8032_14B0);
        platform::write_u32(record + 4, 0);
        platform::write_u32(record + 8, 0);
        platform::write_u8(record + 0x0C, 0);
        platform::write_u8(record + 0x0D, 0);
        platform::write_u8(record + 0x0E, 0);
        platform::write_u32(record + 0x18, 0);
    }
    let src = platform::read_u32(this + 0x420) as usize;
    platform::write_u32(this + 0x428, record as u32);
    if record != 0 {
        // observed: the shipped body writes these three words even when the
        // allocator returned 0 (a null-store fault on hardware); guarded here.
        platform::write_u32(record + 0x18, (src + 0x26) as u32);
        let count = platform::read_u16(src + 0x26) as i16 as i32 - 1;
        platform::write_u32(record + 4, count as u32);
        let other = platform::read_u16(src + 0x28) as i16 as i32;
        platform::write_u32(record + 8, other as u32);
    }
    1
}

/// Loads the World-7 Koopa's BRRES and binds its six `0x38`-byte parts.
///
/// Builds the `g3d/<name>.brres` path from `+0x43C`, opens it through the NW4R
/// resource manager, binds the model holder `+0x1A4`, walks the five named part
/// slots at `+0x1E4` (names from the `+0x438` array), repeats name `0` in the
/// sixth slot at `+0x2FC`, sets each part byte from the `0x807CFA38` table,
/// re-arms each part at rate `1.0`, then runs [`fn_80789b80`] twice,
/// [`fn_80789c60`], the `+0x39C` animation wrapper and the state hand-off.
///
/// # Original
/// - Ghidra: `FUN_80788090` at `0x80788090` (568 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788090_FUN_80788090.c`
///
/// # Arguments
/// * `actor` - the World-7 Koopa actor; resource holder `+0x184`, BRRES
///   `+0x1A0`, model holder `+0x1A4`, parts `+0x1E4`, part bytes `+0x218`,
///   sixth part `+0x2FC`/`+0x330`, wrapper `+0x39C`, class vtable `+0x60`,
///   state interface `+0x394`, name array `+0x438` and name `+0x43C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the resource holder, opens the BRRES, binds the six parts, constructs
/// the `+0x39C` wrapper and posts the animation/class slots.
///
/// # Safety
/// `actor` must be a fresh actor whose `+0x43C` points at a NUL-terminated name
/// and whose `+0x438` array holds six readable name pointers; the NW4R resource
/// manager cell `0x8042A038` must be live.
///
/// # Confidence
/// medium - every call, stride, flag and rate is literal; only the roles of the
/// part slots and of the `+0x218` byte (visibility/animation flag) are inferred.
pub unsafe fn fn_80788090(actor: usize) {
    // unknown: 0x800690C0 creates the 0x20-byte resource holder (mode -1).
    abi_call5!(
        0x8006_90C0,
        actor + 0x184,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let name = platform::read_u32(actor + 0x43C);
    // observed: `0x80819208` is the literal "g3d/.brres" used only for its
    // length; `0x80819214` is the format "g3d/%s.brres".
    let suffix_length = abi_call1!(0x802D_C69C, crate::platform::rel(0x8081_9208u32));
    let name_length = abi_call1!(0x802D_C69C, name);
    let mut path = crate::platform::GuestLocal::new( [0u8; 0x100]);
    abi_call4!(
        0x802E_16E8,
        path.as_mut_ptr() as u32,
        name_length + suffix_length + 1,
        crate::platform::rel(0x8081_9214u32),
        name
    );

    let brres = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(actor + 0x43C),
        path.as_ptr() as u32
    );
    platform::write_u32(actor + 0x1A0, brres);

    let model = abi_call2!(0x8023_9E30, actor + 0x1A0, platform::read_u32(actor + 0x43C));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    // unknown: 0x80169D90 constructs the model-part adapter.
    abi_call6!(
        0x8016_9D90,
        actor + 0x1A4,
        model_binding.as_mut_ptr() as u32,
        actor + 0x184,
        0x20,
        1,
        0
    );

    let names = platform::read_u32(actor + 0x438) as usize;
    for i in 0..5usize {
        let anim = abi_call2!(
            0x8023_A0B0,
            actor + 0x1A0,
            platform::read_u32(names + i * 4)
        );
        if anim != 0 {
            let part = actor + 0x1E4 + i * 0x38;
            let mut model_arg = crate::platform::GuestLocal::new( [model]);
            let mut anim_arg = crate::platform::GuestLocal::new( [anim]);
            abi_call5!(
                0x8016_50D0,
                part as u32,
                model_arg.as_mut_ptr() as u32,
                anim_arg.as_mut_ptr() as u32,
                actor + 0x184,
                0
            );
            // observed: `0x807CFA38` holds five words {0,0,1,1,1}; the body
            // stores the low byte of each.
            platform::write_u8(part + 0x34, platform::read_u8(crate::platform::rel(0x807C_FA38) + i * 4));
            call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_FA50)), part as u32);
        }
    }

    // The sixth part repeats name 0.
    let anim = abi_call2!(
        0x8023_A0B0,
        actor + 0x1A0,
        platform::read_u32(names)
    );
    if anim != 0 {
        let mut model_arg = crate::platform::GuestLocal::new( [model]);
        let mut anim_arg = crate::platform::GuestLocal::new( [anim]);
        abi_call5!(
            0x8016_50D0,
            (actor + 0x2FC) as u32,
            model_arg.as_mut_ptr() as u32,
            anim_arg.as_mut_ptr() as u32,
            actor + 0x184,
            0
        );
        platform::write_u8(actor + 0x330, 1);
        call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_FA50)), (actor + 0x2FC) as u32);
    }

    let mut wrapper_arg = crate::platform::GuestLocal::new( [model]);
    // unknown: 0x80165520 constructs the 8-byte animation wrapper (mode 8).
    abi_call5!(
        0x8016_5520,
        actor + 0x39C,
        wrapper_arg.as_mut_ptr() as u32,
        8,
        actor + 0x184,
        0
    );

    crate::platform::in_frame(crate::platform::rel(0x8078_9B80u32), || fn_80789b80(1.0, actor, 3));
    crate::platform::in_frame(crate::platform::rel(0x8078_9B80u32), || fn_80789b80(1.0, actor, 0));
    crate::platform::in_frame(crate::platform::rel(0x8078_9C60u32), || fn_80789c60(actor));
    abi_call2!(0x8016_A000, actor + 0x1A4, actor + 0x404);
    // observed: the class vtable is at `+0x60`, but `this` is `actor`.
    let class_vtable = platform::read_u32(actor + 0x60) as usize;
    abi_call1!(
        platform::read_u32(class_vtable + 0x7C) as usize,
        actor as u32
    );
    vmethod1(actor + 0x1A4, 0x18, (actor + 0x39C) as u32);
    // unknown: 0x800F2A40 is a thin tail call into 0x800B4050(handle, 0).
    abi_call1!(0x800F_2A40, actor + 0x1A4);
    abi_call1!(0x8006_90E0, actor + 0x184);
}

/// Tail-calls the name table `0x807CFAF0` with count `3`.
///
/// # Original
/// - Ghidra: `FUN_8078a270` at `0x8078A270` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a270_FUN_8078a270.c`
///
/// # Arguments
/// * `this` - first argument forwarded in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be valid for `0x800F6D60`.
///
/// # Confidence
/// high - `r4 = 0x807CFAF0`, `r5 = 3` and the tail `b` are literal.
pub unsafe fn fn_8078a270(this: usize) -> u32 {
    abi_call3!(0x800F_6D60, this, crate::platform::rel(0x807C_FAF0u32), 3)
}

/// Tail-calls `0x800F6710` with two table pairs and flag `1`.
///
/// # Original
/// - Ghidra: `FUN_807882e0` at `0x807882E0` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807882e0_FUN_807882e0.c`
///
/// # Arguments
/// * `this` - first argument forwarded in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x800F6710(this, 0x80819224, 0x80819238, 0x80819224, 1)`.
///
/// # Safety
/// `this` must be valid for `0x800F6710`.
///
/// # Confidence
/// high - both recomputed `-0x6DDC`/`-0x6DC8` table addresses, `r7 = 1` and
/// the tail branch are literal.
pub unsafe fn fn_807882e0(this: usize) -> u32 {
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(0x8081_9224u32),
        crate::platform::rel(0x8081_9238u32),
        crate::platform::rel(0x8081_9224u32),
        1
    )
}

/// Releases class `649` (`0x289`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078a3a0` at `0x8078A3A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a3a0_FUN_8078a3a0.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078a3a0(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 649, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 649, this, arg, 0, 0)
    }
}

/// Releases class `653` (`0x28d`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078a740` at `0x8078A740` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a740_FUN_8078a740.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078a740(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 653, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 653, this, arg, 0, 0)
    }
}

/// Releases class `646` (`0x286`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078b5b0` at `0x8078B5B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b5b0_FUN_8078b5b0.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078b5b0(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 646, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 646, this, arg, 0, 0)
    }
}

/// Releases class `650` (`0x28a`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078b7d0` at `0x8078B7D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b7d0_FUN_8078b7d0.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078b7d0(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 650, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 650, this, arg, 0, 0)
    }
}

/// Releases class `652` (`0x28c`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078b9f0` at `0x8078B9F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b9f0_FUN_8078b9f0.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078b9f0(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 652, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 652, this, arg, 0, 0)
    }
}

/// Releases class `651` (`0x28b`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078bc10` at `0x8078BC10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078bc10_FUN_8078bc10.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078bc10(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 651, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 651, this, arg, 0, 0)
    }
}

/// Releases class `647` (`0x287`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078be30` at `0x8078BE30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078be30_FUN_8078be30.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078be30(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 647, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 647, this, arg, 0, 0)
    }
}

/// Releases class `648` (`0x288`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078c060` at `0x8078C060` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c060_FUN_8078c060.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn fn_8078c060(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 648, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 648, this, arg, 0, 0)
    }
}

/// Places an effect at a world position and starts its animation.
///
/// # Original
/// - Ghidra: `FUN_80788b50` at `0x80788B50` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788b50_FUN_80788b50.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: `fmr f31,f3` and
///   `fmr f30,f2` save the second and third float arguments; `r6` is saved in
///   `r31` and stored to `+0x3CC`; `r5` is never read.
///
/// # Arguments
/// * `first` - first float argument (f1); never read by this body.
/// * `speed_a` - stored to `+0x3C4`.
/// * `speed_b` - stored to `+0x3C8`.
/// * `this` - live effect actor (r3); position `+0xAC..+0xB4`, `+0x334`,
///   vtable-independent block `+0x338..+0x414`.
/// * `position` - pointer to three `f32`; the spawn position (r4).
/// * `_param5` - fourth integer argument (r5); never read.
/// * `mode` - stored to `+0x3CC` (r6).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the target position, hands it to `0x800F6320`, starts animation slot
/// `3` through `0x80789B80` (rate `5.0`), then either passes the main.dol
/// pointer `0x80377DEC` (position already equal) or the position minus the
/// actor origin to `0x800F6410`, runs `0x80105240` with id `0x48` unless
/// `+0x334` is `2`, and caches the two speeds, the target position and a zero
/// at `+0x338`.
///
/// # Safety
/// `this` must be live, `position` must point at three readable floats, and the
/// main.dol tables `0x8042A27C`/`0x80377DEC` must be valid.
///
/// # Confidence
/// high - both float immediates are verified (`0x807CFA5C`=5.0) and the branch
/// pair is `fcmpu` + `bne` on `*position == +0xAC` and `position[2] == +0xB4`;
/// `0x80789B80` is a `(f32, object in r3, slot in r4)` call, confirmed against
/// its own raw words (`rlwinm r0,r4,2,0,29`, `lwz r5,0x438(r3)`).
pub unsafe fn fn_80788b50(
    first: f32,
    speed_a: f32,
    speed_b: f32,
    this: usize,
    position: usize,
    _param5: u32,
    mode: u32,
) {
    let _ = first;
    let mut target = crate::platform::GuestLocal::new( [
        platform::read_f32(position),
        platform::read_f32(position + 4),
        platform::read_f32(position + 8),
    ]);
    abi_call2!(0x800F_6320, this, target.as_mut_ptr() as u32);
    let _ = call_f32_u32x2(
        crate::platform::rel(0x8078_9B80),
        platform::read_f32(crate::platform::rel(0x807C_FA5C)),
        this as u32,
        3,
    );

    // observed: the comparisons re-read `position` (`lfs f1,0x0(r30)`), not the
    // stack copy handed to 0x800F6320.
    if platform::read_f32(position) == platform::read_f32(this + 0xAC)
        && platform::read_f32(position + 8) == platform::read_f32(this + 0xB4)
    {
        abi_call2!(0x800F_6410, this, 0x8037_7DEC);
    } else {
        let mut delta = crate::platform::GuestLocal::new( [
            platform::read_f32(position) - platform::read_f32(this + 0xAC),
            platform::read_f32(position + 4) - platform::read_f32(this + 0xB0),
            platform::read_f32(position + 8) - platform::read_f32(this + 0xB4),
        ]);
        abi_call2!(0x800F_6410, this, delta.as_mut_ptr() as u32);
    }

    platform::write_u32(this + 0x3CC, mode);
    if platform::read_u32(this + 0x334) != 2 {
        abi_call4!(
            0x8010_5240,
            platform::read_u32(0x8042_A27C),
            0x48,
            (this + 0xAC) as u32,
            1
        );
    }
    platform::write_f32(this + 0x3C4, speed_a);
    platform::write_f32(this + 0x3C8, speed_b);
    // observed: the three target words are re-read from `position`, not from the
    // stack copy that the two calls above received.
    platform::write_f32(this + 0x40C, platform::read_f32(position));
    platform::write_f32(this + 0x410, platform::read_f32(position + 4));
    platform::write_f32(this + 0x414, platform::read_f32(position + 8));
    platform::write_u32(this + 0x338, 0);
}

/// Runs the shared pre-handler and then the two command phases of a scripted
/// screen object.
///
/// The body is the sibling of [`fn_807886e0`]: it first forwards
/// `(this, command, run_first)` to that routine, then gates on the `+0x64`
/// virtual, on `command != -1` and on the `+0x65C` once-only latch, runs the
/// `+0x6C` "start" virtual, performs the `run_first` phase over the interface
/// object at `+0x444`, and finally runs the always-on phase that either
/// finishes the screen (`+0x139 = 1`) or retires the command.
///
/// # Original
/// - Ghidra: `FUN_8078af50` at `0x8078AF50` (464 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078af50_FUN_8078af50.c`
///
/// # Arguments
/// * `this` - screen object; vtable `+0x60`, finished byte `+0x139`,
///   interface object `+0x444`, one-shot latch `+0x65C`, record `+0x660`.
/// * `command` - `-1` returns, `0x63` (99), `0x64` (100), `0x65` (101),
///   `0x68` (104) or `0x69` (105); anything else only sets the finished byte.
/// * `run_first` - non-zero runs the interface phase before the state phase.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to eleven virtual calls on `+0x60`, five `0x80C5xxxx` interface helpers
/// in the first phase, four in the second, one `0x801034E0` report keyed by the
/// global `0x8042A26C` and `[this+0x660]`, and the two `+0x139`/`+0x65C` byte
/// stores.
///
/// # Safety
/// `this` must be a live screen object, `+0x60` and (for `0x64`/`0x68`/`0x69`)
/// `+0x444` must be live, and the `0x80C5xxxx` helpers must be loaded.
///
/// # Confidence
/// high - the gate, all five command arms of both phases and every call target
/// are literal in the raw words; the helpers are address-only and the doc names
/// them by band rather than by behaviour.
pub unsafe fn fn_8078af50(this: usize, command: i32, run_first: i32) {
    crate::platform::in_frame(crate::platform::rel(0x8078_86E0u32), || fn_807886e0(this, command, run_first));

    if actor_method0(this, 0x64) == 0 || command == -1 {
        return;
    }
    if command == 0x68 && platform::read_u8(this + 0x65C) != 0 {
        return;
    }

    actor_method0(this, 0x6C);

    if run_first != 0 {
        match command {
            0x63 => {
                actor_method0(this, 0x68);
            }
            0x64 => {
                abi_call1!(crate::platform::rel(0x80C5_1140), platform::read_u32(this + 0x444));
            }
            0x68 => {
                abi_call1!(crate::platform::rel(0x80C5_11D0), platform::read_u32(this + 0x444));
            }
            0x69 => {
                abi_call1!(crate::platform::rel(0x80C5_1290), platform::read_u32(this + 0x444));
            }
            0x65 => {
                abi_call1!(crate::platform::rel(0x80C5_17F0), platform::read_u32(this + 0x444));
            }
            _ => {}
        }
    }

    // observed: the exported C renders this as `if (param_2 != 99)`; the arm is
    // a plain early exit because command 99 does nothing in the second phase.
    if command == 0x63 {
        return;
    }
    match command {
        0x64 => {
            if abi_call1!(crate::platform::rel(0x80C5_11C0), platform::read_u32(this + 0x444)) != 0 {
                actor_method0(this, 0x68);
            }
        }
        0x68 => {
            if platform::read_u8(this + 0x65C) == 0
                && abi_call1!(crate::platform::rel(0x80C5_11E0), platform::read_u32(this + 0x444)) != 0
            {
                actor_method0(this, 0x68);
                platform::write_u8(this + 0x65C, 1);
            }
        }
        0x69 => {
            if abi_call1!(crate::platform::rel(0x80C5_12A0), platform::read_u32(this + 0x444)) != 0 {
                abi_call2!(
                    0x8010_34E0,
                    platform::read_u32(0x8042_A26C),
                    platform::read_u32(this + 0x660)
                );
                actor_method0(this, 0x68);
            }
        }
        _ => {
            platform::write_u8(this + 0x139, 1);
        }
    }
}

/// Appears the `Wm_ro_pipeappear` object and drives it to the finished state.
///
/// The `+0x35C` word is a seven-arm state machine. State `0` starts part `2`
/// with the `5.0` rate; state `1` waits for [`fn_80789e60`] to release that
/// part; state `2` transforms the anchor at `+0x340` through the scene matrix,
/// spawns the `Wm_ro_pipeappear` effect with the truncated `+0x10` count of the
/// model at `+0x420`, and hands the same point to `0x80789990` in mode `0`;
/// state `3` waits for the ride update `0x80788CB0` and [`fn_80789a60`]; state
/// `0xE` caches the lowered position `+0xAC/+0xB0-150.0/+0xB4` into
/// `+0x374/+0x378/+0x37C`; state `0xF` advances that cached point with
/// `0x80160D10` and, when it arrives, clears `+0x124` and re-publishes through
/// `0x80789990` in mode `1`; state `0xB` sets the finished byte `+0x139`.
///
/// # Original
/// - Ghidra: `FUN_80789790` at `0x80789790` (508 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789790_FUN_80789790.c`
///
/// # Arguments
/// * `this` - ride object; state `+0x35C`, anchor `+0x340`, model `+0x420`,
///   position `+0xAC..+0xB4`, cached target `+0x374..+0x37C`, gate byte
///   `+0x124`, finished byte `+0x139`, angle pair `+0x102`/`+0x108`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the state word, the two angle halfwords, the four cached target words,
/// the gate/finished bytes, and runs the effect spawn plus the two
/// `0x80789990` publications.
///
/// # Safety
/// `this` must be a live object; `+0x340` must point into the scene graph,
/// `+0x420` at a model record with readable floats at `+0x10`/`+0x14`, and
/// `0x8042A18C` must hold the live scene object.
///
/// # Confidence
/// high - all seven arms, every constant and the two stack vectors were
/// re-read from the raw words. `0x807CFA5C`=5.0, `0x807CFA68`=0.5,
/// `0x807CFA50`=1.0, `0x807CFA74`=150.0. Ghidra's `local_20`/`(longlong)iVar3`
/// is the `fctiwz` scratch double whose low word is reloaded as `r5`; it is not
/// a live local. `0x80100200` is the same `(dst, scene, node)` transform helper
/// already used by [`fn_8077cfe0`] and [`fn_8079f5f0`].
pub unsafe fn fn_80789790(this: usize) {
    match platform::read_i32(this + 0x35C) {
        0 => {
            crate::platform::in_frame(crate::platform::rel(0x8078_9B80u32), || fn_80789b80(platform::read_f32(crate::platform::rel(0x807C_FA5C)), this, 2)); // observed: 5.0
            platform::write_u32(this + 0x35C, 1);
        }
        1 => {
            // observed: the callee's `void` prototype drops the result the
            // caller tests (`cmpi cr0,3,r3,0` + `beq`).
            if abi_call2!(crate::platform::rel(0x8078_9E60), this, 2u32) != 0 {
                platform::write_u32(this + 0x35C, 2);
            }
        }
        2 => {
            abi_call1!(crate::platform::rel(0x8078_5600), 1u32);
            let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call3!(
                0x8010_0200,
                point.as_mut_ptr() as u32,
                platform::read_u32(0x8042_A18C),
                platform::read_u32(this + 0x340)
            );
            // observed: the body copies the transformed point to both stack
            // slots before the call (`stfs` to `r1+0x20..0x28` then `r1+8..0x10`).
            let mut feedback = crate::platform::GuestLocal::new( [point[0], point[1], point[2]]);
            let mut target = crate::platform::GuestLocal::new( [point[0], point[1], point[2]]);
            let model = platform::read_u32(this + 0x420) as usize;
            call_f32x3_u32x4(
                crate::platform::rel(0x8078_8B50),
                platform::read_f32(model + 0x14),
                platform::read_f32(crate::platform::rel(0x807C_FA68)), // observed: 0.5
                platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                this as u32,
                target.as_mut_ptr() as u32,
                // observed: `fctiwz` of the float at model+0x10.
                (platform::read_f32(model + 0x10) as i32) as u32,
                0,
            );
            fn_80789990(this, 0, feedback.as_mut_ptr() as usize, 0);
            platform::write_u32(this + 0x35C, 3);
        }
        3 => {
            if abi_call1!(crate::platform::rel(0x8078_8CB0), this) != 0 && fn_80789a60() != 0 {
                platform::write_u32(this + 0x35C, 0x0E);
            }
        }
        0x0E => {
            let lowered = platform::read_f32(this + 0xB0) - platform::read_f32(crate::platform::rel(0x807C_FA74));
            platform::write_u16(this + 0x102, 0);
            platform::write_u16(this + 0x108, 0);
            platform::write_u32(this + 0x374, platform::read_u32(this + 0xAC));
            platform::write_u32(this + 0x37C, platform::read_u32(this + 0xB4));
            platform::write_f32(this + 0x378, lowered);
            platform::write_u32(this + 0x35C, 0x0F);
        }
        0x0F => {
            if call_f32_u32x2(
                0x8016_0D10,
                platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                (this + 0xAC) as u32,
                (this + 0x374) as u32,
            ) != 0
            {
                platform::write_u8(this + 0x124, 0);
                // observed: this arm passes `r1+0x20` without writing it; mode 1
                // of `0x80789990` never reads the vector, so a zero buffer is
                // equivalent and avoids claiming a stale value.
                let mut scratch = crate::platform::GuestLocal::new( [0f32; 3]);
                fn_80789990(this, 1, scratch.as_mut_ptr() as usize, 0);
                platform::write_u32(this + 0x35C, 0x0B);
            }
        }
        0x0B => {
            if fn_80789a60() != 0 {
                platform::write_u8(this + 0x139, 1);
            }
        }
        _ => {}
    }
}

/// Rebinds the `Koopa` pane of actor kind `0x280`.
///
/// # Original
/// - Ghidra: `FUN_80788ae0` at `0x80788AE0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788ae0_FUN_80788ae0.c`
///
/// # Arguments
/// * `target` - value forwarded as the third argument of `0x80168230`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up actor kind `0x280` through `0x80162D50`, resolves its `+0x1A8` model
/// tree, finds the pane named `Koopa` (`0x8081_8C78`) with `0x80164F00` and
/// binds it with `0x80168230(object + 0x1A8, pane, target)`.
///
/// # Safety
/// The actor list must be initialised; a null lookup would fault at `+0x1A8`.
///
/// # Confidence
/// medium - identical to [`fn_80785580`]'s four-call binding sequence; the pane
/// name is the same string, but the lookup kind and `target` meaning are only
/// identified by argument shape.
pub unsafe fn fn_80788ae0(target: u32) {
    // unknown: 0x80162D50 is the actor-list lookup (`kind`, `previous`); 0x280
    // is the requested kind and 0 the list head.
    let object = abi_call2!(0x8016_2D50, 0x280, 0);
    let tree = abi_call1!(0x8016_8400, object + 0x1A8);
    let mut holder = crate::platform::GuestLocal::new( [tree]);
    let pane = abi_call2!(0x8016_4F00, holder.as_mut_ptr() as u32, crate::platform::rel(0x8081_8C78u32));
    abi_call3!(0x8016_8230, object + 0x1A8, pane, target);
}

/// Dispatches the eight per-kind handlers through the `0x808192BC` jump table.
///
/// # Original
/// - Ghidra: `FUN_80789a80` at `0x80789A80` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789a80_FUN_80789a80.c`
///
/// # Arguments
/// * `kind` - handler index `0..=7`.
/// * `first` - forwarded as the first argument of the selected handler.
/// * `second` - forwarded as the second argument of the selected handler.
///
/// # Returns
/// The selected handler's result, or `0` for an out-of-range index.
///
/// # Side effects
/// Tail-calls one of `0x8078B5B0`, `0x8078BE30`, `0x8078C060`, `0x8078A3A0`,
/// `0x8078B7D0`, `0x8078BC10`, `0x8078B9F0` or `0x8078A740`.
///
/// # Safety
/// `first`/`second` must satisfy the selected handler's contract.
///
/// # Confidence
/// high - the table entries at `0x808192BC` are read from the REL and match the
/// eight `b 0x...` stubs in the raw words; `cmpli ...,7` with `bc 12,1` is the
/// unsigned default test.
pub unsafe fn fn_80789a80(kind: u32, first: u32, second: u32) -> u32 {
    match kind {
        0 => abi_call2!(crate::platform::rel(0x8078_B5B0), first, second),
        1 => abi_call2!(crate::platform::rel(0x8078_BE30), first, second),
        2 => abi_call2!(crate::platform::rel(0x8078_C060), first, second),
        3 => abi_call2!(crate::platform::rel(0x8078_A3A0), first, second),
        4 => abi_call2!(crate::platform::rel(0x8078_B7D0), first, second),
        5 => abi_call2!(crate::platform::rel(0x8078_BC10), first, second),
        6 => abi_call2!(crate::platform::rel(0x8078_B9F0), first, second),
        7 => abi_call2!(crate::platform::rel(0x8078_A740), first, second),
        _ => 0,
    }
}

/// Publishes a ride anchor point to the collision/director manager.
///
/// Mode `2` stores the point and reports handle `2` with the caller's extra word
/// at `+0x71C`; mode `0` stores the same point and reports handle `6`; mode `1`
/// stores nothing but reports handle `7` with a zeroed object/`+0x71C`. Any other
/// mode is a no-op.
///
/// # Original
/// - Ghidra: `FUN_80789990` at `0x80789990` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80789990_FUN_80789990.c`
///
/// # Arguments
/// * `this` - ride object; anchor vector at `+0x360..+0x368`, word at `+0`.
/// * `mode` - `0`, `1` or `2`.
/// * `point` - pointer to three `f32`; read only by modes `0` and `2`.
/// * `extra` - stored at manager `+0x71C` by mode `2` (mode `1` clears it).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this+0x360..+0x368`, and the manager words `+0x604`, `+0x5F0`,
/// `+0x5F4`, `+0x608`, `+0x624`, `+0x71C`.
///
/// # Safety
/// `0x8042A284` must hold the live manager and, in modes `0`/`2`, `point` must
/// be readable for three floats.
///
/// # Confidence
/// high - the three dispatch arms, the two vector copies and the differing
/// `+0x71C` writes were re-read from the raw words. Exact signature used by the
/// existing caller [`fn_80789790`] at `0x8078_9990`:
/// `fn_80789990(this: usize, mode: i32, point: usize, extra: u32)`.
pub unsafe fn fn_80789990(this: usize, mode: i32, point: usize, extra: u32) {
    if mode != 0 && mode != 1 && mode != 2 {
        return;
    }

    let manager = platform::read_u32(0x8042_A284) as usize;
    if mode == 0 || mode == 2 {
        platform::write_f32(this + 0x360, platform::read_f32(point));
        platform::write_f32(this + 0x364, platform::read_f32(point + 4));
        platform::write_f32(this + 0x368, platform::read_f32(point + 8));
        platform::write_u32(manager + 0x5F4, (this + 0x360) as u32);
        platform::write_u32(manager + 0x5F0, platform::read_u32(this));
        platform::write_u8(manager + 0x624, 0);
        platform::write_u32(manager + 0x608, 0);
        if mode == 2 {
            platform::write_u32(manager + 0x604, 2);
            platform::write_u32(manager + 0x71C, extra);
        } else {
            platform::write_u32(manager + 0x604, 6);
        }
    } else {
        platform::write_u32(manager + 0x604, 7);
        platform::write_u32(manager + 0x5F4, (this + 0x360) as u32);
        platform::write_u32(manager + 0x5F0, 0);
        platform::write_u8(manager + 0x624, 0);
        platform::write_u32(manager + 0x608, 0);
        platform::write_u32(manager + 0x71C, 0);
    }
}

/// Tests whether the current director id is one of eight table values.
///
/// The id comes from `0x801015E0(0x8042A1AC)`; the table at `0x807CFAA0` holds
/// `42, 45, 58, 59, 43, 119, 120, 121`. The counter-obfuscated `cntlzw` chain
/// is the compiler's OR of the eight `id == table[i]` comparisons.
///
/// # Original
/// - Ghidra: `FUN_80789d90` at `0x80789D90` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80789d90_FUN_80789d90.c`
///
/// # Arguments
/// None; the manager comes from `0x8042A1AC`.
///
/// # Returns
/// `1` when the id matches any table entry, otherwise `0`.
///
/// # Side effects
/// One accessor call; no writes.
///
/// # Safety
/// `0x8042A1AC` must hold a live manager object.
///
/// # Confidence
/// high - the loop counter is 2 with four comparisons per pass (eight entries),
/// and the raw `or`/`neg`/`rlwinm` sequence at `0x80789DDC..E40` is the
/// boolean-OR idiom, not a bit mask. Table words read from the REL image.
pub unsafe fn fn_80789d90() -> u32 {
    let id = abi_call1!(0x8010_15E0, platform::read_u32(0x8042_A1AC));
    let mut matched = 0u32;
    for index in 0..8usize {
        if platform::read_u32(crate::platform::rel(0x807C_FAA0) + index * 4) == id {
            matched = 1;
        }
    }
    matched
}
