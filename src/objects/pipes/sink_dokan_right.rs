//! `daSinkDokan_Right_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaSinkDokanRight};
use crate::game::layouts::{FBase};


/// Steps a downward probe until both side probes hit, then stores the swept
/// distance scaled by `16.0` at `+0x64C`.
///
/// # Original
/// - Ghidra: `FUN_80736890` at `0x80736890` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80736890_FUN_80736890.c`
///
/// # Arguments
/// * `this` - actor; probe budget `(u32 @ +0x4) >> 16 & 0xFF`, shift `+0xAC`,
///   lateral centre `+0xB0`, result `+0x64C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80070BA0(y, x, 0)` twice per step; writes `this + 0x64C`.
///
/// # Safety
/// `this` must be live and the collision query initialised.
///
/// # Confidence
/// high - the loop bound, the `±24.0` offsets, the `8.0` start offset and the
/// `16.0` step/scale are read directly from `0x807CDA48`/`0x807CDA54`/
/// `0x807CDA58`; the initial `0x802DCD70` call is a `_savegpr` helper whose
/// `r3` is the incoming `this`.
pub unsafe fn sweep_sink_dokan_right_80736890(this: usize) {
    // 0x807CDA48 = 16.0 (step and result scale), 0x807CDA54 = 24.0,
    // 0x807CDA58 = 8.0.
    let count = (platform::read_u32(this + FBase::OFFSET_PARAMS) >> 16) & 0xFF;
    let lateral = DBaseActor::at(this).pos().y();

    let mut vertical = DBaseActor::at(this).pos().x() - 8.0;
    let mut steps = 0u32;
    while steps < count {
        let left = call_f32x2_u32(0x8007_0BA0, vertical, lateral + 24.0, 0);
        let right = call_f32x2_u32(0x8007_0BA0, vertical, lateral - 24.0, 0);
        if (left & 1) != 0 && (right & 1) != 0 {
            break;
        }
        vertical -= 16.0;
        steps += 1;
    }

    DaSinkDokanRight::at(this).set_unk_64c(16.0 * steps as f32);
}
