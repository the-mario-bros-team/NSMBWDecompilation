//! `daEnFruit_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Advances the four-step blink timer at `+0x674`/`+0x67C` and re-seeds the
/// holder rate.
///
/// When the global flag at `0x8042A008+0x38` is clear, the step is reset to 0
/// and the timer takes the first table word. Otherwise the byte step is
/// incremented and the timer takes `0x80B2D128[(step * 4) & 0xC]`. The 16-bit
/// random value from `0x8006A230` is then divided by 100.0 and written to the
/// holder, whose `+0x1C` method runs last.
///
/// # Original
/// - Ghidra: `FUN_80a5c4b0` at `0x80A5C4B0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5c4b0_FUN_80a5c4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x720`-byte actor; timer at `+0x674`, step byte at `+0x67C`,
///   holder at `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer, the step byte and the holder frame, then runs the
/// holder's `+0x1C` virtual method.
///
/// # Safety
/// The holder and the global object at `0x8042A008` must be valid.
///
/// # Confidence
/// high - the branch, table mask and both stores are explicit.
pub unsafe fn fn_80a5c4b0(actor: usize) {
    let reference = platform::read_u32(DAT_8042A008) as usize;
    if platform::read_u8(reference + 0x38) == 0 {
        platform::write_u8(actor + 0x67C, 0);
        platform::write_u32(actor + 0x674, platform::read_u32(crate::platform::rel(DAT_80B2D0C8)));
    } else {
        let step = platform::read_u8(actor + 0x67C) as i32 + 1;
        platform::write_u8(actor + 0x67C, step as u8);
        let index = ((step * 4) & 0xC) as usize;
        platform::write_u32(actor + 0x674, platform::read_u32(crate::platform::rel(DAT_80B2D128) + index));
    }

    let random = call0_ret_u32(FN_8006A230) & 0xFFFF;
    let biased = f64::from_bits((0x4330_0000u64 << 32) | random as u64);
    let frame =
        ((biased - read_f64(crate::platform::rel(DAT_80B2D0F8))) as f32) / platform::read_f32(crate::platform::rel(DAT_80B2D0F0));
    call2_f64(FN_801680E0, frame as f64, (actor + 0x584) as u32);

    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
}
