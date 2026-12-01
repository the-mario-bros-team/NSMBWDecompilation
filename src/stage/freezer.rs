//! `daFreezer_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Starts the 60-frame launch: one-shot sound, timer and scaled velocity.
///
/// # Original
/// - Ghidra: `FUN_8068AB60` at `0x8068ab60` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ab60_FUN_8068ab60.c`
///
/// # Arguments
/// * `actor` - the `0xDA8`-byte actor; base velocity `+0xDC..+0xE4`, result
///   `+0x544..+0x54C`, timer `+0x550`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays sound `0x270`, stores the frame count `0x3C` at `+0x550`, writes the
/// velocity divided by 60 to `+0x544..+0x54C`, then calls the truncated state
/// helper at `0x8068AB10`.
///
/// # Safety
/// `actor` must be live and the sound manager at `0x80429D60` initialised.
///
/// # Confidence
/// medium - the sound, the timer and the three stores are literal; the divisor
/// is the C's folded integer-to-double idiom, and `0x8068AB10` exists only as
/// `halt_baddata()` in the export.
pub unsafe fn fn_8068ab60(actor: usize) {
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x270,
        sample.as_ptr() as u32,
        0
    );

    // observed: the C folds the unsigned-int-to-double idiom into
    // `4503601774854204.0 - DAT_807c9a60`; the two constants are the bias
    // pairs 0x433000008000003C and 0x4330000080000000, so the result is 60.0.
    let frames = (f64::from_bits(0x4330_0000_8000_003C) - read_f64(crate::platform::rel(0x807C_9A60))) as f32;
    let step = platform::read_f32(crate::platform::rel(0x807C_9A44)) / frames;

    platform::write_u32(actor + 0x550, 0x3C);
    let velocity_x = platform::read_f32(actor + 0xDC) * step;
    let velocity_y = platform::read_f32(actor + 0xE0) * step;
    let velocity_z = platform::read_f32(actor + 0xE4) * step;
    platform::write_f32(actor + 0x544, velocity_x);
    platform::write_f32(actor + 0x548, velocity_y);
    platform::write_f32(actor + 0x54C, velocity_z);

    // partial: 0x8068AB10 is truncated to `halt_baddata()` by the export, so it
    // is called by address and its behaviour is not reproduced.
    platform::call1(crate::platform::rel(0x8068_AB10), actor as u32);
}
