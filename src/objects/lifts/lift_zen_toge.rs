//! `daEnLiftZenToge_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame animator step: advances the `+0x550` sub-object and re-applies the
/// travelling coordinate.
///
/// # Original
/// - Ghidra: `FUN_80abbcc0` at `0x80ABBCC0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abbcc0_FUN_80abbcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: lift actor with the animator at `+0x550`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the animator step and writes the axis coordinate.
///
/// # Safety
/// The `+0x550` animator must be initialised.
///
/// # Confidence
/// medium - both calls are literal; `0x800D7820` has a `main.dol` export but no
/// established name.
pub unsafe fn fn_80abbcc0(actor: usize) {
    call1(W72_FN_800D7820, (actor + 0x550) as u32);
    fn_80abb8b0(actor);
}


/// Registers the two `daEnLiftZenToge_c` states and one null-state callback.
///
/// The function first fills ten six-word motion templates at
/// `0x80B57084..0x80B572D8` from the read-only block
/// `0x80B2FFB0..0x80B3000C`. It then pushes a null state with callback
/// `0x80ABC310` (not a function entry in the export) and registers `Still`
/// and `MoveN` with shared vtable `0x80B5772C` and callback `0x80ABC370`.
///
/// # Original
/// - Ghidra: `FUN_80abbf00` at `0x80ABBF00` (1,028 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abbf00_FUN_80abbf00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes 60 default words, pushes one null state, creates two `fState`
/// records.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high for the two named states; the null-state callback address and the
/// template block's role are preserved but unresolved.
pub unsafe fn register_lift_zen_toge_states() {
    // Ten motion templates, each six words, copied verbatim from the
    // read-only block at 0x80B2FFB0. The destinations are not contiguous
    // because each template starts 0x40 bytes after the previous one.
    platform::write_u32(crate::platform::rel(0x80B5_7084), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7088), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_708C), platform::read_u32(crate::platform::rel(0x80B2_FFD8)));
    platform::write_u32(crate::platform::rel(0x80B5_7090), platform::read_u32(crate::platform::rel(0x80B2_FFDC)));
    platform::write_u32(crate::platform::rel(0x80B5_7094), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7098), platform::read_u32(crate::platform::rel(0x80B2_FFE4)));

    platform::write_u32(crate::platform::rel(0x80B5_70C4), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_70C8), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_70CC), platform::read_u32(crate::platform::rel(0x80B2_FFE8)));
    platform::write_u32(crate::platform::rel(0x80B5_70D0), platform::read_u32(crate::platform::rel(0x80B2_FFDC)));
    platform::write_u32(crate::platform::rel(0x80B5_70D4), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_70D8), platform::read_u32(crate::platform::rel(0x80B2_FFE4)));

    platform::write_u32(crate::platform::rel(0x80B5_7104), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7108), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_710C), platform::read_u32(crate::platform::rel(0x80B2_FFD8)));
    platform::write_u32(crate::platform::rel(0x80B5_7110), platform::read_u32(crate::platform::rel(0x80B2_FFEC)));
    platform::write_u32(crate::platform::rel(0x80B5_7114), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7118), platform::read_u32(crate::platform::rel(0x80B2_FFF0)));

    platform::write_u32(crate::platform::rel(0x80B5_7144), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_7148), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_714C), platform::read_u32(crate::platform::rel(0x80B2_FFE8)));
    platform::write_u32(crate::platform::rel(0x80B5_7150), platform::read_u32(crate::platform::rel(0x80B2_FFEC)));
    platform::write_u32(crate::platform::rel(0x80B5_7154), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7158), platform::read_u32(crate::platform::rel(0x80B2_FFF0)));

    platform::write_u32(crate::platform::rel(0x80B5_7184), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7188), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_718C), platform::read_u32(crate::platform::rel(0x80B2_FFD8)));
    platform::write_u32(crate::platform::rel(0x80B5_7190), platform::read_u32(crate::platform::rel(0x80B2_FFF4)));
    platform::write_u32(crate::platform::rel(0x80B5_7194), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7198), platform::read_u32(crate::platform::rel(0x80B2_FFF8)));

    platform::write_u32(crate::platform::rel(0x80B5_71C4), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_71C8), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_71CC), platform::read_u32(crate::platform::rel(0x80B2_FFE8)));
    platform::write_u32(crate::platform::rel(0x80B5_71D0), platform::read_u32(crate::platform::rel(0x80B2_FFF4)));
    platform::write_u32(crate::platform::rel(0x80B5_71D4), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_71D8), platform::read_u32(crate::platform::rel(0x80B2_FFF8)));

    platform::write_u32(crate::platform::rel(0x80B5_7204), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7208), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_720C), platform::read_u32(crate::platform::rel(0x80B2_FFD8)));
    platform::write_u32(crate::platform::rel(0x80B5_7210), platform::read_u32(crate::platform::rel(0x80B2_FFFC)));
    platform::write_u32(crate::platform::rel(0x80B5_7214), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7218), platform::read_u32(crate::platform::rel(0x80B3_0000)));

    platform::write_u32(crate::platform::rel(0x80B5_7244), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_7248), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_724C), platform::read_u32(crate::platform::rel(0x80B2_FFE8)));
    platform::write_u32(crate::platform::rel(0x80B5_7250), platform::read_u32(crate::platform::rel(0x80B2_FFFC)));
    platform::write_u32(crate::platform::rel(0x80B5_7254), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7258), platform::read_u32(crate::platform::rel(0x80B3_0000)));

    platform::write_u32(crate::platform::rel(0x80B5_7284), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7288), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_728C), platform::read_u32(crate::platform::rel(0x80B3_0004)));
    platform::write_u32(crate::platform::rel(0x80B5_7290), platform::read_u32(crate::platform::rel(0x80B3_0008)));
    platform::write_u32(crate::platform::rel(0x80B5_7294), platform::read_u32(crate::platform::rel(0x80B2_FFB4)));
    platform::write_u32(crate::platform::rel(0x80B5_7298), platform::read_u32(crate::platform::rel(0x80B2_FFEC)));

    platform::write_u32(crate::platform::rel(0x80B5_72C4), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_72C8), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_72CC), platform::read_u32(crate::platform::rel(0x80B3_000C)));
    platform::write_u32(crate::platform::rel(0x80B5_72D0), platform::read_u32(crate::platform::rel(0x80B3_0008)));
    platform::write_u32(crate::platform::rel(0x80B5_72D4), platform::read_u32(crate::platform::rel(0x80B2_FFB4)));
    platform::write_u32(crate::platform::rel(0x80B5_72D8), platform::read_u32(crate::platform::rel(0x80B2_FFEC)));

    // unknown: 0x80ABC310 is not a function entry in functions.tsv, so the
    // null-state callback's role cannot be recovered from the export.
    call3(crate::platform::rel(STATE_PUSH), 0, crate::platform::rel(0x80AB_C310), crate::platform::rel(0x80B7_5600));

    register_state(
        crate::platform::rel(0x80B7_560C),
        crate::platform::rel(0x80B7_5618),
        crate::platform::rel(0x80B5_76E0), // StateID_Still
        crate::platform::rel(0x80B5_772C),
        crate::platform::rel(0x80B5_7698),
        crate::platform::rel(0x80AB_C370),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5648),
        crate::platform::rel(0x80B7_5658),
        crate::platform::rel(0x80B5_7704), // StateID_MoveN
        crate::platform::rel(0x80B5_772C),
        crate::platform::rel(0x80B5_76BC),
        crate::platform::rel(0x80AB_C370),
        None,
    );
}

/// Normaliser of the `daEnLiftRotHalf_c` actor tail.
///
/// Byte-identical to [`fn_80ab98b0`]: runs `0x8015F800` on the descriptor and,
/// for a positive mode, the heap release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80abc370` at `0x80ABC370` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc370_FUN_80abc370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the release.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id and may release the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence matches [`fn_80ab98b0`] exactly.
pub unsafe fn fn_80abc370(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80abc490` at `0x80ABC490` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc490_FUN_80abc490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn fn_80abc490(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x18);
}

/// Second, byte-identical copy of [`fn_80abc490`].
///
/// # Original
/// - Ghidra: `FUN_80abc4c0` at `0x80ABC4C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc4c0_FUN_80abc4c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`fn_80abc490`]; the hidden `r12` operand is not
/// modelled.
pub unsafe fn fn_80abc4c0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x24);
}
