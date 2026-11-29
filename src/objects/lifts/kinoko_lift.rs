//! `daKinokoLift_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Refreshes the cached halfword from the actor named by `+0x1328`.
///
/// When `0x80162D00` cannot resolve the stored id the actor marks itself as
/// gone at `+0x135A`; otherwise the halfword at the record's `+0x394` is copied
/// to `+0x1356`.
///
/// # Original
/// - Ghidra: `FUN_806b42d0` at `0x806B42D0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b42d0_FUN_806b42d0.c`
///
/// # Arguments
/// * `actor` - owner; id `+0x1328`, gone flag `+0x135A`, halfword `+0x1356`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One id lookup and one store.
///
/// # Safety
/// The id table behind `0x80162D00` must be live.
///
/// # Confidence
/// high - the lookup, both branches and both offsets are literal.
pub unsafe fn fn_806b42d0(actor: usize) {
    // unknown: 0x80162D00 resolves a stored actor id to its object.
    let record = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x1328)) as usize;
    if record == 0 {
        platform::write_u8(actor + 0x135A, 1);
    } else {
        platform::write_u16(actor + 0x1356, platform::read_u16(record + 0x394));
    }
}
