//! `daTagScroll_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{Unk80429E00};
use crate::game::layouts::{DaTagScroll};


/// Advances the `+0x398` angle and writes its sine-scaled value into the scene's
/// `+0x7C` float.
///
/// The halfword at `+0x398` is reinterpreted as an unsigned 16-bit sample
/// (`psq_l ...,qr3`), scaled by `0.00390625`, passed through the sine helper
/// `0x80237BD0`, scaled by `12.5` and stored at `scene[+0x7C]`; the angle is then
/// advanced by `100` and the function returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8073f000` at `0x8073_F000` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073f000_FUN_8073f000.c`
///
/// # Arguments
/// * `this` - object with the angle word at `+0x398`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `scene[+0x7C]` (scene pointer at `0x8042_9E00`), advances `+0x398` by
/// `100` and calls the sine helper.
///
/// # Safety
/// `this` must be live and `0x8042_9E00` must point at the scene object.
///
/// # Confidence
/// high - `lha`/`sth`/`psq_l` fold to `u16 as f32` (GQR3), and the two
/// constants are `0.00390625` at `0x807C_DEE0` and `12.5` at `0x807C_DEE4`.
pub unsafe fn advance_tag_scroll_angle_8073f000(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let angle = DaTagScroll::at(this).unk_398();
    let radians = platform::read_f32(crate::platform::rel(0x807C_DEE0)) * angle as f32;
    let sine = f32_of_f32(0x8023_7BD0, radians);
    platform::write_f32(scene + Unk80429E00::OFFSET_UNK_7C, platform::read_f32(crate::platform::rel(0x807C_DEE4)) * sine);
    DaTagScroll::at(this).set_unk_398(angle.wrapping_add(100));
    1
}
