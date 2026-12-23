//! `daObjFruitTree_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates and initialises the `0x5C0`-byte sled actor.
///
/// # Original
/// - Ghidra: `FUN_80708450` at `0x80708450` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80708450_FUN_80708450.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0x5C0` bytes, runs `0x80094E80`, installs vtable `0x80804D48` at
/// `+0x60`, builds the holder at `+0x524`, the model archive at `+0x540`, the
/// animation holder at `+0x544` and the clip at `+0x584` (vtable
/// `0x807E3E98`).
///
/// # Safety
/// Requires the heap and the NW4R constructors to be usable.
///
/// # Confidence
/// high - every size, offset, vtable and constructor call is literal; the
/// `this` argument of `0x80094E80` is `// observed:` from the siblings.
pub unsafe fn fn_80708450() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5C0) as usize;
    if object != 0 {
        abi_call1!(0x8009_4E80, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_4D48));
        abi_call1!(0x8006_9020, object + 0x524);
        platform::write_u32(object + 0x540, 0);
        abi_call1!(0x8016_9CD0, object + 0x544);
        abi_call1!(0x8016_8D10, object + 0x584);
        platform::write_u32(object + 0x584, crate::platform::rel(0x807E_3E98));
    }
    object
}

/// Rebuilds the sled's transform from its position and three rotation shorts.
///
/// # Original
/// - Ghidra: `FUN_80708860` at `0x80708860` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80708860_FUN_80708860.c`
///
/// # Arguments
/// * `owner` - live sled actor; position `+0xAC`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, model holder `+0x544`, secondary holder `+0xDC`.
///
/// # Returns
/// `1`, matching the C's constant return.
///
/// # Side effects
/// Overwrites the z coordinate with one of the two `.sdata` constants, builds
/// the matrix, applies the three angle blocks and re-attaches both holders.
///
/// # Safety
/// `owner` must be live and both holders initialised.
///
/// # Confidence
/// high - the conversion, the z override, the three writers and the attaches
/// are literal; the two height constants are unnamed.
pub unsafe fn fn_80708860(owner: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(owner + 0xAC),
        platform::read_f32(owner + 0xB0),
        platform::read_f32(owner + 0xB4),
    ]);
    let mut angle = crate::platform::GuestLocal::new( [
        platform::read_u16(owner + 0x100),
        platform::read_u16(owner + 0x102),
        platform::read_u16(owner + 0x104),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angle.as_mut_ptr() as u32,
        1
    );

    // observed: the conversion leaves x/y in place and replaces only z.
    position[2] = if platform::read_u8(owner + 0x38F) == 0 {
        platform::read_f32(crate::platform::rel(0x807C_C790))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_C794))
    };
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (owner + 0x7C) as u32,
    );

    // observed: the C writes each angle into the first halfword of a local
    // before passing its address to the three matrix setters.
    let mut y_angle = crate::platform::GuestLocal::new( [angle[1]]);
    abi_call2!(0x8016_EDD0, owner + 0x7C, y_angle.as_mut_ptr() as u32);
    let mut x_angle = crate::platform::GuestLocal::new( [angle[0]]);
    abi_call2!(0x8016_ECB0, owner + 0x7C, x_angle.as_mut_ptr() as u32);
    let mut z_angle = crate::platform::GuestLocal::new( [angle[2]]);
    abi_call2!(0x8016_EEF0, owner + 0x7C, z_angle.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, owner + 0x544, owner + 0x7C);
    abi_call2!(0x8016_A150, owner + 0x544, owner + 0xDC);
    abi_call2!(0x8016_A1A0, owner + 0x544, 0);
    vmethod0(owner + 0x544, 0x14);
    1
}

/// Tears down the sled actor's clip, holders and memory.
///
/// # Original
/// - Ghidra: `FUN_807089d0` at `0x807089D0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807089d0_FUN_807089d0.c`
///
/// # Arguments
/// * `owner` - object to tear down, or `0`.
/// * `free` - positive when the memory itself must be released.
///
/// # Returns
/// `owner`, matching the C's `return param_1`.
///
/// # Side effects
/// Releases the clip at `+0x584`, the holder at `+0x544`, the archive at
/// `+0x524` and the base object before the optional free.
///
/// # Safety
/// `owner` must be null or a live actor of this class.
///
/// # Confidence
/// high - every offset and call is literal; the `+0x584 != 0` test is always
/// true after the outer guard and is preserved as the compiler left it.
pub unsafe fn fn_807089d0(owner: usize, free: i32) -> usize {
    if owner != 0 {
        // observed: the C keeps the always-true `param_1 + 0x584 != 0` test.
        abi_call2!(0x8016_8D80, owner + 0x584, 0);
        abi_call2!(0x8016_9D20, owner + 0x544, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, owner + 0x524, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, owner, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, owner);
        }
    }
    owner
}
