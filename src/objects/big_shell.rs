//! `daBigShell_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Registers the `daBigShell` "Wait" state.
///
/// Creates the state object at `0x80828400` named
/// `daBigShell_c::StateID_Wait`, fills its nine data fields from the REL table
/// at `0x807E52A0..0x807E52C0`, and links it with callback `0x806511D0` and
/// key `0x808283F0`.
///
/// # Original
/// `FUN_806510C0`, `0x806510C0`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/806510c0_FUN_806510c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8015F7C0` and [`fn_80600160`], writing the BSS state object.
///
/// # Safety
/// Run once after [`fn_80600160`]'s list is initialised and the REL data is
/// available.
///
/// # Confidence
/// high - the state name string is present and the store sequence is
/// mechanical.
pub unsafe fn fn_806510c0() {
    // observed: 0x802DCD74 is a compiler save-register thunk; omitted.
    // observed: nine data words for the `StateID_Wait` object.
    let uvar1 = platform::read_u32(crate::platform::rel(0x807E_52A0));
    let uvar2 = platform::read_u32(crate::platform::rel(0x807E_52A4));
    let puvar3 = platform::read_u32(crate::platform::rel(0x807E_52A8));
    let uvar4 = platform::read_u32(crate::platform::rel(0x807E_52AC));
    let uvar5 = platform::read_u32(crate::platform::rel(0x807E_52B0));
    let puvar6 = platform::read_u32(crate::platform::rel(0x807E_52B4));
    let uvar7 = platform::read_u32(crate::platform::rel(0x807E_52B8));
    let uvar8 = platform::read_u32(crate::platform::rel(0x807E_52BC));
    let puvar9 = platform::read_u32(crate::platform::rel(0x807E_52C0));

    // unknown: 0x8015F7C0 constructs the state-name object from the string at
    // 0x807E52C4.
    abi_call2!(0x8015_F7C0, crate::platform::rel(0x8082_8400u32), crate::platform::rel(0x807E_52C4u32));

    platform::write_u32(crate::platform::rel(0x8082_8400), crate::platform::rel(0x807E_52E0));
    platform::write_u32(crate::platform::rel(0x8082_840C), uvar7);
    platform::write_u32(crate::platform::rel(0x8082_8410), uvar8);
    platform::write_u32(crate::platform::rel(0x8082_8414), puvar9);
    platform::write_u32(crate::platform::rel(0x8082_8418), uvar4);
    platform::write_u32(crate::platform::rel(0x8082_841C), uvar5);
    platform::write_u32(crate::platform::rel(0x8082_8420), puvar6);
    platform::write_u32(crate::platform::rel(0x8082_8424), uvar1);
    platform::write_u32(crate::platform::rel(0x8082_8428), uvar2);
    platform::write_u32(crate::platform::rel(0x8082_842C), puvar3);

    fn_80600160(crate::platform::rel(0x8082_8400), crate::platform::rel(0x8065_11D0), crate::platform::rel(0x8082_83F0));
}

// ---------------------------------------------------------------------------
// State/collision helpers around the 0x3E0-byte object (0x806511D0..0x80651910)
// ---------------------------------------------------------------------------

/// Destroys the state object registered by [`fn_806510c0`].
///
/// This is the callback linked to `daBigShell_c::StateID_Wait` at
/// `0x80828400`. It runs the generic state/name destructor `0x8015F800` and,
/// when the caller's free flag is positive, releases the object with
/// `0x802B9280`.
///
/// # Original
/// `FUN_806511D0`, `0x806511D0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806511d0_FUN_806511d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object pointer (context passed by [`fn_80600180`]).
/// * `free` - positive when the object storage must be released.
///
/// # Returns
/// `state` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - the null/free guards and both calls are explicit.
pub unsafe fn fn_806511d0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards a state-object destructor through the interface at `param_1 + 0x18`.
///
/// The body is four instructions before the dispatcher: `mr r5,r3` stashes the
/// interface base, `mr r3,r4` installs the receiver, and `addi r12,r5,0x18`
/// names the descriptor. `0x802DCBFC` then applies the descriptor's
/// `self_adjust` to `r3` and tail-calls `*(*(r3 + table) + index)`; the `index`
/// and `table` words come from the descriptor, not from this function.
///
/// # Original
/// - Ghidra: `FUN_806512f0` at `0x806512F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806512f0_FUN_806512f0.c`
///
/// # Arguments
/// * `param_1` - interface base; `param_1 + 0x18` holds the descriptor triple.
/// * `param_2` - receiver passed in `r4`, becoming `r3` at the dispatch.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` is a destructor result.
///
/// # Side effects
/// Runs the interface method selected by the `param_1 + 0x18` descriptor.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is a callable destructor for `param_2`.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802DCBFC` are the
/// whole body, so both the descriptor base and the receiver are literal.
pub unsafe fn fn_806512f0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the `param_1 + 0x24` state-destructor forwarder.
///
/// Byte-for-byte identical to [`fn_806512f0`] except for the descriptor
/// displacement: `addi r12,r5,0x24`.
///
/// # Original
/// - Ghidra: `FUN_80651320` at `0x80651320` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651320_FUN_80651320.c`
///
/// # Arguments
/// * `param_1` - interface base; `param_1 + 0x24` holds the descriptor triple.
/// * `param_2` - receiver passed in `r4`, becoming `r3` at the dispatch.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` is a destructor result.
///
/// # Side effects
/// Runs the interface method selected by the `param_1 + 0x24` descriptor.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is a callable destructor for `param_2`.
///
/// # Confidence
/// high - same four-instruction shape as [`fn_806512f0`] with a literal `0x24`
/// displacement.

/// Second copy of the `param_1 + 0x24` state-destructor forwarder.
///
/// Byte-for-byte identical to [`fn_806512f0`] except for the descriptor
/// displacement: `addi r12,r5,0x24`.
///
/// # Original
/// - Ghidra: `FUN_80651320` at `0x80651320` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651320_FUN_80651320.c`
///
/// # Arguments
/// * `param_1` - interface base; `param_1 + 0x24` holds the descriptor triple.
/// * `param_2` - receiver passed in `r4`, becoming `r3` at the dispatch.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` is a destructor result.
///
/// # Side effects
/// Runs the interface method selected by the `param_1 + 0x24` descriptor.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is a callable destructor for `param_2`.
///
/// # Confidence
/// high - same four-instruction shape as [`fn_806512f0`] with a literal `0x24`
/// displacement.
pub unsafe fn fn_80651320(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Forwards an object destructor through the interface at `param_1 + 0x18`.
///
/// Same literal sequence as [`fn_806512f0`]: `mr r5,r3`, `mr r3,r4`,
/// `addi r12,r5,0x18`, `bl 0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80714430` at `0x80714430` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714430_FUN_80714430.c`
///
/// # Arguments
/// * `param_1` - interface base; `param_1 + 0x18` holds the descriptor triple.
/// * `param_2` - receiver passed in `r4`, becoming `r3` at the dispatch.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` is a destructor result.
///
/// # Side effects
/// Runs the interface method selected by the `param_1 + 0x18` descriptor.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is a callable destructor for `param_2`.
///
/// # Confidence
/// high - the four setup instructions before the dispatch are literal, and the
/// displacement `0x18` matches the raw `addi r12,r5,24`.

pub unsafe fn fn_80651350(state: usize, free: i32) -> usize {
    if state != 0 && free > 0 {
        // observed: the argument is missing in the C after the prologue thunk.
        abi_call1!(0x802B_9280, state);
    }
    state
}
