//! `daRotBarnar_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Steps the rotating fire cannon's aim angle and latches it at the stop.
///
/// `+0x348` selects a signed step of `+192` or `-192` from the halfword pair at
/// `0x807CD4F0`, which is added to the 16-bit angle at `+0x4A0`. The result is
/// compared against the matching limit (`+16384` or `-16384`) from
/// `0x807CD4F4` through `0x802DE514`; when the step reaches or passes the
/// limit, the angle is clamped and the cannon posts `0x80830958` on its
/// `+0x394` interface.
///
/// # Original
/// - Ghidra: `FUN_8072c330` at `0x8072C330` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c330_FUN_8072c330.c`
///
/// # Arguments
/// * `this` - fire-cannon object; variant byte `+0x348`, angle `+0x4A0`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4A0` and calls virtual slot `+0x18` of `+0x394` with
/// `0x80830958` when the clamp triggers.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface object.
///
/// # Confidence
/// medium - the step and limit tables and the two `0x802DE514` keys are read
/// literally; that helper's exact transform is `// inferred:` from the
/// compare-then-clamp shape used by [`fn_806eae50`].
pub unsafe fn fn_8072c330(this: usize) {
    let index = (platform::read_u8(this + 0x348) as usize) * 2;
    let limit = platform::read_u16(crate::platform::rel(0x807C_D4F4) + index) as i16;
    let step = platform::read_u16(crate::platform::rel(0x807C_D4F0) + index) as i16;

    let next = (platform::read_u16(this + 0x4A0) as i16).wrapping_add(step);
    platform::write_u16(this + 0x4A0, next as u16);

    let limit_key = abi_call1!(0x802D_E514, limit as i32 as u32);
    let next_key = abi_call1!(0x802D_E514, next as i32 as u32);
    if limit_key <= next_key {
        platform::write_u16(this + 0x4A0, limit as u16);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0958));
    }
}
