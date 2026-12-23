//! `daSinkDokan_Up_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaSinkDokanUp};
use crate::game::layouts::{FBase};


/// Paints a vertical run of 16x16 tiles for the `0x8080DF54` draw slot.
///
/// Picks the top-row tile family from `+0x63C`/`+0x644`/`+0x648`, blits one or
/// two tiles at `([+0xAC]-8, [+0xB0]-8)`, then walks down in 16-unit steps while
/// the y coordinate is above `16 + [+0x550] - [+0x644]`.
///
/// # Original
/// - Ghidra: `FUN_807373b0` at `0x807373B0` (844 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807373b0_FUN_807373b0.c`
///
/// # Arguments
/// * `this` - painter object; `+0xAC`/`+0xB0` position, `+0x550` run end,
///   `+0x63C` tile-set column, `+0x644`/`+0x648` mode heights.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Blits through `0x80077860` at 16.4 fixed-point coordinates and probes the map
/// once with `0x80070BF0`.
///
/// # Safety
/// `this` must be live through `+0x648`; `0x80429DD0` must hold the tile manager
/// and the six `0x807CDBxx` tables must be mapped.
///
/// # Confidence
/// high - every table, constant and blit argument is literal; the roles of
/// `+0x550`/`+0x644`/`+0x648` are `// inferred:`. The four `qr0` brackets are
/// `f28..f31` register saves only, retiring the wave-30/101 rejection.
pub unsafe fn paint_sink_dokan_tiles_807373b0(this: usize) {
    let x = DBaseActor::at(this).pos().x() - 8.0;
    let mut y = DBaseActor::at(this).pos().y() - 8.0;
    let idx = (DaSinkDokanUp::at(this).unk_63c() as usize) * 4;

    // observed: the blit takes `(manager, x, -y, 0, tile_id & 0xFFFF)`; `x` and
    // `y` reach the callee as 16.4 fixed point (`fctiwz`, then `& 0xFFFF`).
    let manager = platform::read_u32(0x8042_9DD0);
    let top = |table: usize, x: f32, y: f32| {
        let tile = platform::read_u32(table + idx) & 0xFFFF;
        abi_call5!(
            0x8007_7860,
            manager,
            (x as i32 as u32) & 0xFFFF,
            ((-y) as i32 as u32) & 0xFFFF,
            0u32,
            tile
        );
    };

    if DaSinkDokanUp::at(this).unk_648() == 0.0 {
        top(crate::platform::rel(0x807C_DB18), x, y);
        top(crate::platform::rel(0x807C_DB24), 16.0 + x, y);
    } else if DaSinkDokanUp::at(this).unk_644() == DaSinkDokanUp::at(this).unk_648() {
        // observed: 0x807374B4 - `(u8)0x80070BF0(x, y, 0) != 4` returns without
        // painting the strip.
        if (call_f32x2_u32(0x8007_0BF0, x, y, 0) & 0xFF) != 4 {
            return;
        }
        top(crate::platform::rel(0x807C_DB18), x, y);
        top(crate::platform::rel(0x807C_DB24), 16.0 + x, y);
        return;
    } else {
        top(crate::platform::rel(0x807C_DB30), x, y);
        top(crate::platform::rel(0x807C_DB3C), 16.0 + x, y);
    }

    // observed: 0x80737608 pre-computes the two integer x coordinates once.
    let xi0 = x as i32;
    let xi1 = (16.0 + x) as i32;
    while y > 16.0 + (DaSinkDokanUp::at(this).unk_550() - DaSinkDokanUp::at(this).unk_644()) {
        y -= 16.0;
        let tile0 = platform::read_u32(crate::platform::rel(0x807C_DB48) + idx) & 0xFFFF;
        abi_call5!(
            0x8007_7860,
            manager,
            (xi0 as u32) & 0xFFFF,
            ((-y) as i32 as u32) & 0xFFFF,
            0u32,
            tile0
        );
        let tile1 = platform::read_u32(crate::platform::rel(0x807C_DB54) + idx) & 0xFFFF;
        abi_call5!(
            0x8007_7860,
            manager,
            (xi1 as u32) & 0xFFFF,
            ((-y) as i32 as u32) & 0xFFFF,
            0u32,
            tile1
        );
    }
}

/// Steps a sideways probe until both side probes hit, then stores the swept
/// distance scaled by `16.0` at `+0x64C`.
///
/// # Original
/// - Ghidra: `FUN_80737270` at `0x80737270` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80737270_FUN_80737270.c`
///
/// # Arguments
/// * `this` - actor; probe budget `(u32 @ +0x4) >> 16 & 0xFF`, lateral centre
///   `+0xAC`, shift `+0xB0`, result `+0x64C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80070BA0(x, y, 0)` twice per step; writes `this + 0x64C`.
///
/// # Safety
/// `this` must be live and the collision query initialised.
///
/// # Confidence
/// high - the mirrored counterpart of `sweep_sink_dokan_right_80736890`; the `±24.0` offsets, the
/// `8.0` start offset and the `16.0` step/scale come from `0x807CDB00`/
/// `0x807CDB04`/`0x807CDB08`.
pub unsafe fn sweep_sink_dokan_up_80737270(this: usize) {
    // 0x807CDB00 = 16.0 (step and result scale), 0x807CDB04 = 24.0,
    // 0x807CDB08 = 8.0.
    let count = (platform::read_u32(this + FBase::OFFSET_PARAMS) >> 16) & 0xFF;
    let lateral = DBaseActor::at(this).pos().x();

    let mut vertical = DBaseActor::at(this).pos().y() - 8.0;
    let mut steps = 0u32;
    while steps < count {
        let left = call_f32x2_u32(0x8007_0BA0, lateral - 24.0, vertical, 0);
        let right = call_f32x2_u32(0x8007_0BA0, lateral + 24.0, vertical, 0);
        if (left & 1) != 0 && (right & 1) != 0 {
            break;
        }
        vertical -= 16.0;
        steps += 1;
    }

    DaSinkDokanUp::at(this).set_unk_64c(16.0 * steps as f32);
}
