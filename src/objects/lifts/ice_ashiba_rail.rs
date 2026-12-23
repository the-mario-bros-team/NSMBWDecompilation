//! `daIceAshibaRail_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaIceAshibaRail};


/// Advances the three quantised pose angles and refreshes three sine outputs.
///
/// When `+0x536` is set, `+0x530` and `+0x534` step by `0x200`; `+0x532` always
/// steps by `0x400`. Each new halfword is read as an unsigned 16-bit sample,
/// scaled by `1/256`, passed through the sine helper `0x80237BD0` and written
/// back as a truncated scaled halfword.
///
/// # Original
/// - Ghidra: `FUN_80691860` at `0x80691860` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691860_FUN_80691860.c`
///
/// # Arguments
/// * `this` - actor; enable byte `+0x536`, phases `+0x530`/`+0x532`/`+0x534`,
///   outputs `+0x100`/`+0x102`/`+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three `0x80237BD0` calls and six halfword writes.
///
/// # Safety
/// `this` must be live through `+0x536` and `0x80237BD0` callable.
///
/// # Confidence
/// high - every `psq_l ...,1,3` reads the just-stored halfword through GQR3
/// type 5, i.e. `u16 as f32` (the brief's established rule); `0x807C9D9C` =
/// 0.00390625, `0x807C9D88` = 700.0, `0x807C9D8C` = 1024.0 and `0x807C9D90` =
/// 256.0. Ghidra's `ldexpf`/signed-short reconstruction is its unknown-GQR
/// noise and is not followed.
pub unsafe fn update_ice_rail_pose_80691860(this: usize) {
    let enabled = DaIceAshibaRail::at(this).unk_536() != 0;

    if enabled {
        let phase = DaIceAshibaRail::at(this).unk_530().wrapping_add(0x200);
        DaIceAshibaRail::at(this).set_unk_530(phase);
        let sine = f32_of_f32(
            0x8023_7BD0,
            phase as f32 * platform::read_f32(crate::platform::rel(0x807C_9D9C)),
        );
        DBaseActor::at(this).angle().set_x(((sine * platform::read_f32(crate::platform::rel(0x807C_9D88))) as i32 as u16) as i16);
    }

    let phase = DaIceAshibaRail::at(this).unk_532().wrapping_add(0x400);
    DaIceAshibaRail::at(this).set_unk_532(phase);
    let sine = f32_of_f32(
        0x8023_7BD0,
        phase as f32 * platform::read_f32(crate::platform::rel(0x807C_9D9C)),
    );
    DBaseActor::at(this).angle().set_y(((sine * platform::read_f32(crate::platform::rel(0x807C_9D8C))) as i32 as u16) as i16);

    if enabled {
        let phase = DaIceAshibaRail::at(this).unk_534().wrapping_add(0x200);
        DaIceAshibaRail::at(this).set_unk_534(phase);
        let sine = f32_of_f32(
            0x8023_7BD0,
            phase as f32 * platform::read_f32(crate::platform::rel(0x807C_9D9C)),
        );
        DBaseActor::at(this).angle().set_z(((sine * platform::read_f32(crate::platform::rel(0x807C_9D90))) as i32 as u16) as i16);
    }
}
