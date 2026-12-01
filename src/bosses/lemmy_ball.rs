//! `daLemmyBall_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Starts the clip of the first sibling's model set.
///
/// # Original
/// - Ghidra: `FUN_806c43d0` at `0x806c43d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c43d0_FUN_806c43d0.c`
///
/// # Arguments
/// * `actor` - live actor; holder `+0x540`, model `+0x544`, clip `+0x584`,
///   bone-name word `+0x880`, clip latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the bone through `0x8023A0B0`, binds clip slot `1` through
/// `0x801651F0`, applies rates `0x807CB054`/`0x807CB050`, and sets `+0x6F8`.
///
/// # Safety
/// `+0x880` must hold a valid bone name and the clip/model handles must be live.
///
/// # Confidence
/// medium - the call sequence is literal; the `+0x880` role as a bone-name
/// word is `// inferred:` from `0x8023A0B0`'s use in the loaders.
pub unsafe fn fn_806c43d0(actor: usize) {
    let bone = platform::read_u32(actor + 0x880);
    let model = abi_call2!(0x8023_A0B0, actor + 0x540, bone);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x584,
        actor + 0x544,
        binding.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B054)),
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_B050)),
        (actor + 0x584) as u32,
    );
    platform::write_u32(actor + 0x6F8, 1);
}

/// Destroys the second actor of the sibling family.
///
/// # Original
/// - Ghidra: `FUN_806c4460` at `0x806c4460` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4460_FUN_806c4460.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, collision box `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`fn_806c40d0`].
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - byte-identical body to [`fn_806c40d0`]; only the class differs.
pub unsafe fn fn_806c4460(actor: usize) {
    vmethod0(actor, 0x360);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_B028)));
    }
}

/// Starts the clip of the second sibling's model set.
///
/// # Original
/// - Ghidra: `FUN_806c44d0` at `0x806c44d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c44d0_FUN_806c44d0.c`
///
/// # Arguments
/// * `actor` - live actor; holder `+0x540`, model `+0x544`, clip `+0x584`,
///   bone-name word `+0x884`, clip latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds clip slot `0` (unlike [`fn_806c43d0`]) and applies the rates
/// `0x807CB04C`/`0x807CB050`.
///
/// # Safety
/// `+0x884` must hold a valid bone name and the handles must be live.
///
/// # Confidence
/// medium - the differing bone slot and clip index are literal; the bone-name
/// role is `// inferred:`.
pub unsafe fn fn_806c44d0(actor: usize) {
    let bone = platform::read_u32(actor + 0x884);
    let model = abi_call2!(0x8023_A0B0, actor + 0x540, bone);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x584,
        actor + 0x544,
        binding.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B04C)),
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_B050)),
        (actor + 0x584) as u32,
    );
    platform::write_u32(actor + 0x6F8, 1);
}

/// Destroys the third actor of the sibling family.
///
/// # Original
/// - Ghidra: `FUN_806c4560` at `0x806c4560` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4560_FUN_806c4560.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, collision box `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`fn_806c40d0`].
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - byte-identical body to [`fn_806c40d0`].
pub unsafe fn fn_806c4560(actor: usize) {
    vmethod0(actor, 0x360);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_B028)));
    }
}

/// Starts the clip of the third sibling's model set.
///
/// # Original
/// - Ghidra: `FUN_806c45d0` at `0x806c45d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c45d0_FUN_806c45d0.c`
///
/// # Arguments
/// * `actor` - live actor; holder `+0x540`, model `+0x544`, clip `+0x584`,
///   bone-name word `+0x888`, clip latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds clip slot `1` and applies `0x807CB04C`/`0x807CB050`.
///
/// # Safety
/// `+0x888` must hold a valid bone name and the handles must be live.
///
/// # Confidence
/// medium - the differing bone slot is literal; the bone-name role is
/// `// inferred:`.
pub unsafe fn fn_806c45d0(actor: usize) {
    let bone = platform::read_u32(actor + 0x888);
    let model = abi_call2!(0x8023_A0B0, actor + 0x540, bone);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x584,
        actor + 0x544,
        binding.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B04C)),
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_B050)),
        (actor + 0x584) as u32,
    );
    platform::write_u32(actor + 0x6F8, 1);
}

/// Destroys the fourth actor of the sibling family.
///
/// # Original
/// - Ghidra: `FUN_806c4660` at `0x806c4660` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4660_FUN_806c4660.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, collision box `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`fn_806c40d0`].
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - byte-identical body to [`fn_806c40d0`].
pub unsafe fn fn_806c4660(actor: usize) {
    vmethod0(actor, 0x360);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_B028)));
    }
}

/// Starts the clip of the fourth sibling's model set.
///
/// # Original
/// - Ghidra: `FUN_806c46d0` at `0x806c46d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c46d0_FUN_806c46d0.c`
///
/// # Arguments
/// * `actor` - live actor; holder `+0x540`, model `+0x544`, clip `+0x584`,
///   bone-name word `+0x88C`, clip latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds clip slot `0` and applies `0x807CB04C`/`0x807CB050`.
///
/// # Safety
/// `+0x88C` must hold a valid bone name and the handles must be live.
///
/// # Confidence
/// medium - the differing bone slot is literal; the bone-name role is
/// `// inferred:`.
pub unsafe fn fn_806c46d0(actor: usize) {
    let bone = platform::read_u32(actor + 0x88C);
    let model = abi_call2!(0x8023_A0B0, actor + 0x540, bone);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x584,
        actor + 0x544,
        binding.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B04C)),
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_B050)),
        (actor + 0x584) as u32,
    );
    platform::write_u32(actor + 0x6F8, 1);
}

/// Destroys the fifth actor of the sibling family.
///
/// # Original
/// - Ghidra: `FUN_806c4760` at `0x806c4760` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4760_FUN_806c4760.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, collision box `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`fn_806c40d0`]. This class has no matching clip starter in
/// the recorded range, so it may not use the `+0x540` model set.
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// high - byte-identical body to [`fn_806c40d0`].
pub unsafe fn fn_806c4760(actor: usize) {
    vmethod0(actor, 0x360);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_B028)));
    }
}

/// Resets one ball actor onto its per-character starting pose.
///
/// # Original
/// - Ghidra: `FUN_806c49e0` at `0x806c49e0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c49e0_FUN_806c49e0.c`
///
/// # Arguments
/// * `actor` - live ball actor; character byte `+0x348`, speeds `+0xE8`/
///   `+0xEC`/`+0xF8`, angle `+0x114`, animation `+0x5E0`, latch `+0x6F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the current player's character byte (or draws one with `0x800B2EE0`
/// when no player exists), selects the `+0xE8` speed from the four-word table
/// at `0x807CB060`, writes the three constants, releases `+0x5E0`, clears
/// `+0x6F8` and runs class virtual `+0x98`.
///
/// # Safety
/// `actor` must be live; `+0x348` must index the four-entry table.
///
/// # Confidence
/// high - every table read and store is literal; `+0x348` is `// inferred:` to
/// be the character byte from the identical copy at [`fn_806c3da0`]'s family.
pub unsafe fn fn_806c49e0(actor: usize) {
    let player = abi_call1!(0x8016_2590, actor) as usize;
    if player == 0 {
        let drawn = abi_call1!(0x800B_2EE0, 2) as u8;
        crate::game::layouts::DActor::at(actor as usize).set_facing(drawn);
    } else {
        crate::game::layouts::DActor::at(actor as usize).set_facing(platform::read_u8(player + 0x348));
    }

    let variant = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B060) + variant * 4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B068))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B03C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B040))));
    abi_call1!(0x8007_F950, actor + 0x5E0);
    platform::write_u32(actor + 0x6F8, 0);
    vmethod0(actor, 0x98);
}

/// Retires a ball actor once it falls below the stage floor.
///
/// # Original
/// - Ghidra: `FUN_806c4aa0` at `0x806c4aa0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c4aa0_FUN_806c4aa0.c`
///
/// # Arguments
/// * `actor` - live ball actor; height `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the shared teardown `0x8006CDE0` and `0x800955F0`, then calls the
/// release `0x80162510` when `0x807CB06C + y` is below the floor height stored
/// in the `main.dol` state block at `0x80429E00` (`+0x3C` minus `+0x44`).
///
/// # Safety
/// `actor` must be live; the `main.dol` camera/floor block must be readable.
///
/// # Confidence
/// medium - the comparison is literal, but the export prints `0x8006CDE0`
/// without arguments (dropped prototype) and the meaning of the two floor
/// floats is `// inferred:`.
pub unsafe fn fn_806c4aa0(actor: usize) {
    // observed: Ghidra drops the argument at this call site.
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);

    let height = platform::read_f32(crate::platform::rel(0x807C_B06C)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
    let floor = platform::read_f32(0x8042_9E00 + 0x3C)
        - platform::read_f32(0x8042_9E00 + 0x44);
    if height < floor {
        abi_call1!(0x8016_2510, actor);
    }
}
