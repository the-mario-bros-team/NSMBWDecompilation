//! `daNiceCoin_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Emits a mode-dependent effect unless one of the two counters is active.
///
/// # Original
/// - Ghidra: `FUN_80705080` at `0x80705080` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80705080_FUN_80705080.c`
///
/// # Arguments
/// * `owner` - actor; mode at `+0x3D4`, counter pairs at
///   `+0x3DC`/`+0x3E4` and `+0x3E0`/`+0x3E8`, position at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When both "busy" tests fail, clears the effect manager `0x80429FB0`,
/// emits a 2-D effect through `0x800777B0` and applies the `0x8082F320`
/// parameter block through the `+0x394` vtable slot `+0x18`.
///
/// # Safety
/// `owner` must be live and both global managers initialised.
///
/// # Confidence
/// medium - the four comparisons, the coordinate conversion and the calls are
/// literal; the global pointers and the parameter block are unnamed.
pub unsafe fn fn_80705080(owner: usize) {
    let mut busy = false;
    let mode = platform::read_u32(owner + 0x3D4) as i32;

    if (mode == 0 || mode == 2)
        && platform::read_u32(owner + 0x3E4) < platform::read_u32(owner + 0x3DC)
    {
        busy = true;
    }
    if !busy
        && (mode as u32).wrapping_sub(1) < 2
        && platform::read_u32(owner + 0x3E8) < platform::read_u32(owner + 0x3E0)
    {
        busy = true;
    }

    if !busy {
        abi_call1!(0x800C_E8C0, platform::read_u32(0x8042_9FB0));
        abi_call4!(
            0x8007_77B0,
            platform::read_u32(0x8042_9DD0),
            (crate::game::layouts::DBaseActor::at(owner as usize).pos().x() as i32 as u32) & 0xFFFF,
            ((-crate::game::layouts::DBaseActor::at(owner as usize).pos().y()) as i32 as u32) & 0xFFFF,
            crate::game::layouts::DActor::at(owner as usize).layer() as u32
        );
        vmethod1(owner + 0x394, 0x18, crate::platform::rel(0x8082_F320));
    }
}
