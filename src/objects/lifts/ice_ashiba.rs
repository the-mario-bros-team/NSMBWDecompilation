//! `daIceAshiba_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates `0x508` bytes and constructs an unnamed actor, replacing the
/// vtable once.
///
/// # Original
/// `FUN_80691450`, `0x80691450`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/80691450_FUN_80691450.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the intermediate vtable `0x80306F78` at `+0x60`, initialises the
/// accessor at `+0x3D0`, zeroes `+0x3EC`, creates the model holder at `+0x3F0`
/// and the helper at `+0x3FC`, then writes the final vtable `0x807EFCFC` at
/// `+0x60`.
///
/// # Safety
/// The allocator, base constructor and helpers must be ready.
///
/// # Confidence
/// high - both vtable writes are preserved in order; the class name is
/// `// unknown:`.
pub unsafe fn fn_80691450() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x508) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + 0x60, 0x8030_6F78);
        abi_call1!(0x8006_9020, object + 0x3D0);
        platform::write_u32(object + 0x3EC, 0);
        abi_call1!(0x8016_A2F0, object + 0x3F0);
        abi_call1!(0x8007_F7A0, object + 0x3FC);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_FCFC));
    }
    object
}


/// Advances the walk-cycle phase halfword and writes the derived tilt.
///
/// # Original
/// - Ghidra: `FUN_806914d0` at `0x806914D0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806914d0_FUN_806914d0.c`
///
/// # Arguments
/// * `this` - owner of the phase halfword `+0x500` and the tilt halfword
///   `+0x102` (one of the `d_basesNP` actor families).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x4B0` to `+0x500` and stores `sin(phase / 256) * 1024.0` truncated
/// to a signed 32-bit value in the low halfword of `+0x102`.
///
/// # Safety
/// `this + 0x500` and `this + 0x102` must be readable/writable.
///
/// # Confidence
/// high - the `lha 0x500`/`addi 0x4B0`/`sth` triple, the `psq_l ...,1,3`
/// GQR3 unsigned-16 sample, the `0x807C9D68 = 0.00390625` scale, the sine
/// helper `0x80237BD0` and the `0x807C9D60 = 1024.0` scale are literal. Only
/// the low halfword survives the `sth`, so the signed load is modelled as
/// `read_u16(..) + 0x4B0` (same reduction as `fn_80648710`).
pub unsafe fn fn_806914d0(this: usize) {
    let sample = platform::read_u16(this + 0x500).wrapping_add(0x4B0);
    platform::write_u16(this + 0x500, sample);

    // observed: `sth` to the stack then `psq_l f1,0x0(r4),1,3` with
    // GQR3 = 0x00050005: the stored halfword as an unsigned 16-bit sample.
    let phase = platform::read_f32(crate::platform::rel(0x807C_9D68)) * sample as f32;
    let sine = f32_of_f32(0x8023_7BD0, phase);
    let value = (platform::read_f32(crate::platform::rel(0x807C_9D60)) * sine) as i32;
    platform::write_u16(this + 0x102, value as u16);
}
