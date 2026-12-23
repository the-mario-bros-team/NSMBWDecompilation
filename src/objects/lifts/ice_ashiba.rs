//! `daIceAshiba_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DaIceAshiba, DaIceAshibaBase};


/// Allocates and constructs a `daIceAshiba_c` (the ice lift, `0x508` bytes).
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
/// Stores the base-class vtable `0x80306F78`, constructs the heap allocator,
/// clears the resource file, constructs the model and the background
/// collider, then stores the final vtable `0x807EFCFC`.
///
/// # Safety
/// The allocator, base constructor and helpers must be ready.
///
/// # Confidence
/// high - both vtable writes are preserved in order.
pub unsafe fn class_init_80691450() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x508) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        let base = DaIceAshibaBase::at(object);
        let ice = DaIceAshiba::at(object);
        platform::write_u32(object + DaIceAshibaBase::OFFSET_VPTR, 0x8030_6F78);
        abi_call1!(0x8006_9020, base.heap_allocator_addr());
        base.set_res_file(0);
        abi_call1!(0x8016_A2F0, base.model_addr());
        abi_call1!(0x8007_F7A0, ice.bg_ctr().addr);
        platform::write_u32(object + DaIceAshibaBase::OFFSET_VPTR, crate::platform::rel(0x807E_FCFC));
    }
    object
}


/// Advances the ice lift's wobble phase and tilts it by the phase's sine.
///
/// # Original
/// - Ghidra: `FUN_806914d0` at `0x806914D0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806914d0_FUN_806914d0.c`
///
/// # Arguments
/// * `this` - the ice lift.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x4B0` to the wobble phase and stores `sin(phase / 256) * 1024.0`,
/// truncated to a signed 32-bit value, in the low halfword as `angle.y`.
///
/// # Safety
/// `this` must be a live ice lift.
///
/// # Confidence
/// high - the `lha 0x500`/`addi 0x4B0`/`sth` triple, the `psq_l ...,1,3`
/// GQR3 unsigned-16 sample, the `0x807C9D68 = 0.00390625` scale, the sine
/// helper `0x80237BD0` and the `0x807C9D60 = 1024.0` scale are literal. Only
/// the low halfword survives the `sth`, so the signed load is modelled as
/// `read_u16(..) + 0x4B0` (same reduction as `b_gpolygon_advance_sine_sample`).
pub unsafe fn update_ice_wobble_806914d0(this: usize) {
    let ice = DaIceAshiba::at(this);
    let sample = ice.wobble_phase().wrapping_add(0x4B0);
    ice.set_wobble_phase(sample);

    // observed: `sth` to the stack then `psq_l f1,0x0(r4),1,3` with
    // GQR3 = 0x00050005: the stored halfword as an unsigned 16-bit sample.
    let phase = platform::read_f32(crate::platform::rel(0x807C_9D68)) * sample as f32;
    let sine = f32_of_f32(0x8023_7BD0, phase);
    let value = (platform::read_f32(crate::platform::rel(0x807C_9D60)) * sine) as i32;
    DBaseActor::at(this).angle().set_y(value as i16);
}
