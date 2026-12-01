//! `daLiftDokan_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the `lift_dokan` offset and rotation.
///
/// # Original
/// `FUN_806C8AD0`, `0x806C8AD0`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c8ad0_FUN_806c8ad0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; animation `+0x408`, offset `+0x564`, speed `+0x464`,
///   angle `+0x102`, spin rate `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the animation with `0x800D7820`, applies [`fn_806c87e0`], and adds
/// `+0x468 * 0x807CB180` (as a truncated integer) to the 16-bit angle.
///
/// # Safety
/// `actor` must be live and the animation at `+0x408` constructed.
///
/// # Confidence
/// high - the truncation and the angle add are explicit.
pub unsafe fn fn_806c8ad0(actor: usize) {
    abi_call1!(0x800D_7820, actor + 0x408);
    fn_806c87e0(actor);
    let step = (platform::read_f32(actor + 0x468) * platform::read_f32(crate::platform::rel(0x807C_B180))) as i32 as i16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(step as u16)) as i16);
}
