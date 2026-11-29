//! `daTorchiLight_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Torch-light tail, chikuwa-block/rail actor and rail-placement actor
// (0x80743BA0..0x80747310, wave 48)
// ---------------------------------------------------------------------------

/// Releases the two model parts of the torch-light actor.
///
/// Calls the slot at vtable `+0x14` for the part at `+0x460` and for the part
/// at `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_80743ba0` at `0x80743BA0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743ba0_FUN_80743ba0.c`
///
/// # Arguments
/// * `actor` - the torch-light object; part objects at `+0x434` and `+0x460`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls; their exact meaning is `// inferred:` to be a part
/// detach/release because the same slots are used by the neighbouring actor
/// destructor.
///
/// # Safety
/// Both part objects must hold a live vtable.
///
/// # Confidence
/// medium - both calls and offsets are literal; the slot role is inferred.
pub unsafe fn fn_80743ba0(actor: usize) {
    let first = platform::read_u32(actor + 0x460) as usize;
    abi_call1!(platform::read_u32(first + 0x14) as usize, actor + 0x460);
    let second = platform::read_u32(actor + 0x434) as usize;
    abi_call1!(platform::read_u32(second + 0x14) as usize, actor + 0x434);
}
