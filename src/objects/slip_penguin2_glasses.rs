//! `daSlipPenguin2Glasses_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};


/// Copies the transform block into the layout block, then re-applies the two
/// angle words.
///
/// # Original
/// - Ghidra: `FUN_8073a6e0` at `0x8073a6e0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073a6e0_FUN_8073a6e0.c`
///
/// # Arguments
/// * `actor` - live actor; source `+0x430..+0x45C`, destination `+0x7C..+0xA8`,
///   angle words `+0x102`/`+0x104`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x200` to `+0x102` and `0x1000` to `+0x104`, copies twelve words from
/// `+0x430` downwards, overlays the position words at `+0x88`, `+0x98` and
/// `+0xA8`, and applies the two angles through `0x8016EDD0` and `0x8016EEF0`.
///
/// # Safety
/// `actor` must be live and the matrix built by `0x8006CDE0`/`0x8006CD40`
/// valid.
///
/// # Confidence
/// medium - the copy order and both angle adds are literal; whether `+0x7C` is
/// a matrix and whether the two angle words are pitch/yaw is `// inferred:`
/// from the `0x8016EDD0`/`0x8016EEF0` pair.
pub unsafe fn fn_8073a6e0(actor: usize) {
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8006_CD40, actor as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16)).wrapping_add(0x200)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)).wrapping_add(0x1000)) as i16);

    for offset in 0..12usize {
        let value = platform::read_u32(actor + 0x430 + offset * 4);
        platform::write_u32(actor + DBaseActor::OFFSET_MATRIX + offset * 4, value);
    }
    platform::write_u32(actor + 0x88, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());

    let mut pitch = crate::platform::GuestLocal::new( [0u16; 8]);
    pitch[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16;

    platform::write_u32(actor + 0x98, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    platform::write_u32(actor + 0xA8, crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, pitch.as_ptr() as u32);

    let mut yaw = crate::platform::GuestLocal::new( [0u16; 2]);
    yaw[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16;
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, yaw.as_ptr() as u32);
}


/// Constructs the unnamed `0x460`-byte `penguin2` actor.
///
/// # Original
/// `FUN_8073A2F0`, `0x8073A2F0`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073a2f0_FUN_8073a2f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x460` bytes, runs the shared base constructor, installs vtable
/// `0x8080E490`, and builds the accessor `+0x3D0`, the zeroed resource word
/// `+0x3EC` and the model holder `+0x3F0`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - every store is explicit; `// inferred:` the `penguin2` pairing
/// comes from [`fn_8073a360`].
pub unsafe fn fn_8073a2f0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x460) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_E490));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
    }
    actor
}

/// Loads `g3d/penguin2.brres` and its `penguin_glasses` pane.
///
/// # Original
/// `FUN_8073A360`, `0x8073A360`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073a360_FUN_8073a360.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - penguin object from [`fn_8073a2f0`]; accessor `+0x3D0`,
///   resource `+0x3EC`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `penguin_glasses` at priority `0x20` and finalises it with
/// `0x80064BD0` (not the usual `0x80064BF0`), then closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names and the different finaliser are explicit.
pub unsafe fn fn_8073a360(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_E470u32),
        crate::platform::rel(0x8080_E45Cu32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x8080_E480u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    // observed: this loader finalises with 0x80064BD0, not 0x80064BF0.
    abi_call1!(0x8006_4BD0, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Releases an object through `0x802B9280`; twin of [`fn_8073a170`].
///
/// # Original
/// - Ghidra: `FUN_8073aa10` at `0x8073aa10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073aa10_FUN_8073aa10.c`
///
/// # Arguments
/// * `object` - object to release, or `0`.
/// * `free` - free flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Runs `0x8015F800(object, 0)` whenever `object` is non-null, then
/// `0x802B9280(object)` when `free > 0`.
///
/// # Safety
/// `object` must be null or a live heap object with the name/state header.
///
/// # Confidence
/// high - the body is identical to [`fn_8073a170`].
pub unsafe fn fn_8073aa10(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073ab30` at `0x8073AB30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ab30_FUN_8073ab30.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073ab30` at `0x8073AB30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ab30_FUN_8073ab30.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8073ab30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073ab60` at `0x8073AB60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ab60_FUN_8073ab60.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073ab60` at `0x8073AB60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ab60_FUN_8073ab60.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8073ab60(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
