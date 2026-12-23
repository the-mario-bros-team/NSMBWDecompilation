//! `dGraph_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B6450
// ---------------------------------------------------------------------------

/// Registers an object and clears its first word.
///
/// # Original
/// - Ghidra: `FUN_800b6450` at `0x800B6450` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b6450_FUN_800b6450.c`
/// - observed: `*param_1 = 0;` and
///   `*(undefined4 **)(unaff_r13 + -0x5728) = param_1;`.
///
/// # Arguments
/// - `this`: object being registered.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `this+0x00` and publishes the object in
/// [`W75_G_REGISTERED_OBJECT`].
///
/// # Safety
/// `this` must be a writable word.
///
/// # Confidence
/// high - one store plus one global store.
pub unsafe fn d_graph_construct(this: usize) {
    write_u32(this, 0);
    write_u32(W75_G_REGISTERED_OBJECT, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800B64E0
// ---------------------------------------------------------------------------

/// Invokes the callback stored at `+0x00`, then runs the shared teardown.
///
/// # Original
/// - Ghidra: `FUN_800b64e0` at `0x800B64E0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b64e0_FUN_800b64e0.c`
/// - observed: `if ((code *)*param_1 != (code *)0x0) { (*(code *)*param_1)(); }`
///   followed by `thunk_FUN_80163280();`.
///
/// # Arguments
/// - `this`: object holding the callback pointer at `+0x00`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the callback with no arguments and then `0x80163280`.
///
/// # Safety
/// A non-null `+0x00` word must be a callable PowerPC address.
///
/// # Confidence
/// high - the null guard and both calls are literal; the teardown keeps the
/// export's argument-less form.
pub unsafe fn d_graph_painter(this: usize) {
    let callback = read_u32(this);
    if callback != 0 {
        platform::call0(callback as usize);
    }
    platform::call0(0x8016_3280);
}

// ---------------------------------------------------------------------------
// 0x800B6460
// ---------------------------------------------------------------------------

/// Sets up the two render callbacks and registers the load result.
///
/// The body calls the two no-argument initialisers, arms the two callback
/// limits `0x100000`/`0x300000`, then asks `0x802B9240(4, a1, 4)` for a handle;
/// a non-zero handle is published through [`d_graph_construct`].
///
/// # Original
/// - Ghidra: `FUN_800b6460` at `0x800B6460` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b6460_FUN_800b6460.c`
/// - observed: `FUN_80007520();`, `FUN_800c0ae0();`,
///   `FUN_80163180(param_2,0x100000);`, `FUN_80006c50(param_3,0x300000);`,
///   `iVar1 = FUN_802b9240(4,param_1,4);` and the guarded
///   `FUN_800b6450();`.
///
/// # Arguments
/// - `a1`: selector forwarded to `0x802B9240`.
/// - `a2`: handle forwarded to `0x80163180`.
/// - `a3`: handle forwarded to `0x80006C50`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two initialisers, two callback registrations and one object publication.
///
/// # Safety
/// The callees must be live; `0x802B9240` must return either `0` or the object
/// that [`d_graph_construct`] is allowed to register.
///
/// # Confidence
/// medium - every call argument is literal; the two zero-argument callees lose
/// their names, and the registered object is `0x802B9240`'s `r3` result because
/// that register still holds it at the call.
pub unsafe fn d_graph_create(a1: u32, a2: u32, a3: u32) {
    platform::call0(0x8000_7520);
    platform::call0(0x800C_0AE0);
    platform::call2(0x8016_3180, a2, 0x10_0000);
    platform::call2(0x8000_6C50, a3, 0x30_0000);
    let handle = platform::call3(0x802B_9240, 4, a1, 4);
    if handle != 0 {
        d_graph_construct(handle as usize);
    }
}
