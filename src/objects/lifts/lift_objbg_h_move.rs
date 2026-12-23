//! `daLiftObjbgHMove_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};


/// Selects the next pose from the two-word table and republishes the default
/// state.
///
/// # Original
/// `FUN_806CD950`, `0x806CD950`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd950_FUN_806cd950.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; selection byte `+0x348`, table
///   `+0x9B04`, selector object `+0x9B00`, target pose `+0x9B10`, gate
///   `+0x9B30`, input masks `+0x358`/`+0x35C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the four-word selector record `{index, +0x9B18, table[index],
/// table[next]}`, calls `0x800C0260`, advances `+0x348` when it reports a
/// change, and switches to `0x8082D3D0` when the gate is set and neither input
/// mask overlaps the actor's masks.
///
/// # Safety
/// `actor` must be live and the selector/interface objects valid.
///
/// # Confidence
/// high - both table reads, the index write and the input test are explicit.
pub unsafe fn fn_806cd950(actor: usize) {
    let index = DActor::at(actor).facing() & 1;
    let next = index as u32 + 1;
    let mut selection = crate::platform::GuestLocal::new( [
        index as u32,
        platform::read_u32(actor + 0x9B18),
        platform::read_u32(actor + 0x9B04 + index as usize * 4),
        platform::read_u32(actor + 0x9B04 + ((next as usize * 4) & 4)),
    ]);
    if abi_call3!(
        0x800C_0260,
        actor + 0x9B00,
        selection.as_mut_ptr() as u32,
        actor + 0x9B10
    ) != 0
    {
        DActor::at(actor).set_facing((next & 1) as u8);
    }
    if platform::read_u32(actor + 0x9B30) != 0 {
        let masks = platform::read_u32(0x8042_A078) as usize;
        let input_a = platform::read_u32(masks + 4);
        let input_b = platform::read_u32(masks);
        if (input_a & platform::read_u32(actor + 0x35C)) == 0
            && (input_b & platform::read_u32(actor + DActor::OFFSET_UNK_358)) == 0
        {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D3D0));
        }
    }
}


/// Allocates and constructs the unnamed `0x9B38`-byte lift actor.
///
/// # Original
/// `FUN_806CD050`, `0x806CD050`, 196 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd050_FUN_806cd050.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the export prints `int FUN_806CD050(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x9B38`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor, clears the byte at `+0x3D0`, installs vtable
/// `0x807FA1A8`, builds the model accessor `+0x3D4`, the two array blocks at
/// `+0x3F0` (`0x60`-byte entries, `0x100`) and `+0x63F4` (`0x0C`-byte entries,
/// `0x400`), and constructs the callback block at `+0x9A0C`.
///
/// # Safety
/// The heap allocator and the main.dol constructors must be available.
///
/// # Confidence
/// high - size, vtable, both array strides/counts and every call are explicit.
/// The class name is `// unknown:`; [`fn_806cd120`] is its first array
/// constructor.
pub unsafe fn fn_806cd050() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x9B38) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u8(object + 0x3D0, 0);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_A1A8));
        abi_call1!(0x8006_9020, object + 0x3D4);
        abi_call5!(
            0x802D_C9A0,
            object + 0x3F0,
            crate::platform::rel(0x806C_D120u32),
            crate::platform::rel(0x806C_D190u32),
            0x60,
            0x100
        );
        platform::write_u32(object + 0x63F0, 0);
        abi_call5!(
            0x802D_C9A0,
            object + 0x63F4,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x400
        );
        abi_call1!(0x8007_F7A0, object + 0x9A0C);
    }
    object
}

/// Constructs one `0x60`-byte element of the `0x9B38` actor's model array.
///
/// # Original
/// `FUN_806CD120`, `0x806CD120`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd120_FUN_806cd120.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `part` - storage for one array element.
///
/// # Returns
/// `part`, for chaining.
///
/// # Side effects
/// Runs the base constructor `0x8016A010` on the element, installs vtable
/// `0x807FA290`, builds a four-entry `0x0C`-stride array at `+0x28`, and seeds
/// `+0x58` with `-1` and `+0x5C` with `0xFF`.
///
/// # Safety
/// `part` must point to at least `0x60` writable bytes.
///
/// # Confidence
/// high - the vtable, array descriptor and both seed words are explicit.
/// `// observed:` the C drops the receiver of `0x8016A010`; the element is the
/// receiver, as in every other constructor in this module.
pub unsafe fn fn_806cd120(part: usize) -> usize {
    abi_call1!(0x8016_A010, part);
    platform::write_u32(part, crate::platform::rel(0x807F_A290));
    abi_call5!(0x802D_C9A0, part + 0x28, crate::platform::rel(0x8060_1E60u32), crate::platform::rel(0x8060_1CD0u32), 0x0C, 4);
    platform::write_u32(part + 0x58, 0xFFFF_FFFF);
    platform::write_u32(part + 0x5C, 0xFF);
    part
}

/// Destroys one `0x60`-byte element of the `0x9B38` actor's model array.
///
/// # Original
/// `FUN_806CD190`, `0x806CD190`, 128 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd190_FUN_806cd190.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `part` - element to destroy.
/// * `mode` - delete flag; a positive value frees the element.
///
/// # Returns
/// `part`, matching the C.
///
/// # Side effects
/// Tears down the four-entry array at `+0x28`, runs the base destructor
/// `0x8016A030`, and calls `0x802B9280` when `mode > 0`.
///
/// # Safety
/// `part` must be `0` or a live element from [`fn_806cd120`].
///
/// # Confidence
/// high - the null gates, array descriptor and delete branch are explicit.
pub unsafe fn fn_806cd190(part: usize, mode: i32) -> usize {
    if part != 0 {
        abi_call4!(0x802D_CA98, part + 0x28, crate::platform::rel(0x8060_1CD0u32), 0x0C, 4);
        if part != 0 {
            abi_call2!(0x8016_A030, part, 0);
        }
        if mode > 0 {
            abi_call1!(0x802B_9280, part);
        }
    }
    part
}

/// Releases one `remo_lift_up` actor and optionally frees its storage.
///
/// # Original
/// `FUN_806CDCE0`, `0x806CDCE0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cdce0_FUN_806cdce0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - actor to release, or `0`.
/// * `mode` - delete flag; a positive value frees `object`.
///
/// # Returns
/// `object`, matching the C.
///
/// # Side effects
/// Runs `0x8015F800(object, 0)`, then `0x802B9280(object)` when `mode > 0`.
///
/// # Safety
/// `object` must be `0` or a live actor.
///
/// # Confidence
/// high - the null gate, the two calls and the comma expression are explicit.
pub unsafe fn fn_806cdce0(object: usize, mode: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if mode > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806cde00` at `0x806CDE00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cde00_FUN_806cde00.c`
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
/// - Ghidra: `FUN_806cde00` at `0x806CDE00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cde00_FUN_806cde00.c`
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
pub unsafe fn fn_806cde00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806cde30` at `0x806CDE30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cde30_FUN_806cde30.c`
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
/// - Ghidra: `FUN_806cde30` at `0x806CDE30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cde30_FUN_806cde30.c`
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
pub unsafe fn fn_806cde30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// Tests the actor against a height probe and reports whether it is inside it.
///
/// # Original
/// `FUN_806CD760`, `0x806CD760`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd760_FUN_806cd760.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; probe origin `+0x9AF0`, extra height
///   `+0x9B10`, collision byte `+0x349`.
///
/// # Returns
/// `1` when `0x800B56E0` reports an intersection, `0` otherwise. The C computes
/// `(-u | u) >> 31`, which is the usual "nonzero to one" idiom.
///
/// # Side effects
/// Passes a three-float position (x plus `+0x9B10`, y, z) and a four-float
/// extent pair built from `0x807CB374`/`0x807CB370` to `0x800B56E0`.
/// `// unknown:` the exact probe semantics.
///
/// # Safety
/// `actor` must be live and the collision system initialised.
///
/// # Confidence
/// high - the probe inputs and the nonzero normalisation are explicit.
pub unsafe fn fn_806cd760(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x() + platform::read_f32(actor + 0x9B10),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut extents = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_B374)),
        platform::read_f32(crate::platform::rel(0x807C_B374)),
        platform::read_f32(crate::platform::rel(0x807C_B370)),
        platform::read_f32(crate::platform::rel(0x807C_B370)),
    ]);
    // unknown: 0x800B56E0 performs the actual shape test; the four-word extent
    // block is inferred from the two repeated constants.
    let hit = abi_call4!(
        0x800B_56E0,
        position.as_mut_ptr() as u32,
        actor + 0x9AF0,
        extents.as_mut_ptr() as u32,
        DActor::at(actor).unk_349()
    );
    if hit != 0 {
        1
    } else {
        0
    }
}
