//! `daChoropooShadow_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Reports whether a player slot exists and its controller value is nonzero.
///
/// Returns `0` when `0x80095240` finds no player manager; otherwise it queries
/// `0x80064F50(actor, 2)` and returns `countLeadingZeros(result) >> 5`, i.e. `1`
/// for zero and `0` for any other value.
///
/// # Original
/// - Ghidra: `FUN_80674470` at `0x80674470` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674470_FUN_80674470.c`
///
/// # Arguments
/// * `actor` - value passed through to `0x80064F50` (the C declares it
///   `undefined4`).
///
/// # Returns
/// `1` when the query result is zero, `0` otherwise, or `0` without a manager.
///
/// # Side effects
/// Calls `0x80095240` and `0x80064F50`.
///
/// # Safety
/// The global manager must be live.
///
/// # Confidence
/// high - the branch and the `countLeadingZeros` expression are literal.
pub unsafe fn fn_80674470(actor: u32) -> u32 {
    if platform::call1(0x8009_5240, actor) == 0 {
        return 0;
    }
    let result = abi_call2!(0x8006_4F50, actor, 2);
    result.leading_zeros() >> 5
}

/// Dispatches virtual slot `0x10` on the `0x394` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_806744c0` at `0x806744C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806744c0_FUN_806744c0.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x394`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x394) + 0x10)(this + 0x394)`.
///
/// # Safety
/// `this + 0x394` must hold a live vtable with a valid `0x10` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_806744c0(this: usize) -> u32 {
    vmethod0(this + 0x394, 0x10);
    1
}

/// Loads the `choropoo` model and binds its `choropoo_hole` pane.
///
/// Builds the wrapper at `+0x524`, loads `g3d/choropoo.brres` through
/// `0x800DF180`, creates the `choropoo` model, binds the `choropoo_hole` pane
/// into the `+0x544` animation object and finishes with `0x80064BD0` and
/// `0x800690E0`.
///
/// # Original
/// - Ghidra: `FUN_806744f0` at `0x806744f0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806744f0_FUN_806744f0.c`
///
/// # Arguments
/// * `this` - live choropoo actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES archive, creates the model, binds the pane and destroys the
/// temporary archive handle.
///
/// # Safety
/// The NW4R archive/model helpers and the `+0x524` wrapper must be live.
///
/// # Confidence
/// high - both resource names and every call argument are literal.
pub unsafe fn fn_806744f0(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let archive = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_AB18u32),
        crate::platform::rel(0x807E_AB04u32)
    );
    platform::write_u32(this + 0x540, archive);
    let mut model_name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, this + 0x540, crate::platform::rel(0x807E_AB24u32))]);
    abi_call6!(
        0x8016_9D90,
        this + 0x544,
        model_name.as_mut_ptr() as usize,
        this + 0x524,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, this + 0x544);
    abi_call1!(0x8006_90E0, this + 0x524);
}

/// Deleting destructor: runs the `0x8015_F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_80674840` at `0x80674840` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674840_FUN_80674840.c`
///
/// # Arguments
/// * `this` - object with the `0x8015_F800` base, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0` and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object with a `0x8015_F800`-compatible base.
///
/// # Confidence
/// high - the guard, the `li r4,0` and the `ble` free test are literal; the
/// body matches [`fn_8067acd0`] byte for byte and the many already-translated
/// `0x8015_F800` destructors.
pub unsafe fn fn_80674840(this: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80674960` at `0x80674960` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674960_FUN_80674960.c`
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
/// - Ghidra: `FUN_80674960` at `0x80674960` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674960_FUN_80674960.c`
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
pub unsafe fn fn_80674960(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80674990` at `0x80674990` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674990_FUN_80674990.c`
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
/// - Ghidra: `FUN_80674990` at `0x80674990` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674990_FUN_80674990.c`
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
pub unsafe fn fn_80674990(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
