//! `daRotBlockFullKinoko_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaRotBlock, DaRotBlockFullKinoko, FBase};

/// Constructs the unnamed `0x510`-byte `cube_kinoko` actor.
///
/// # Original
/// `FUN_8072D1C0`, `0x8072D1C0`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072d1c0_FUN_8072d1c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x510` bytes, runs the shared base constructor, installs the
/// preliminary vtable `0x80309938` and the final vtable `0x8080C8E8`, builds
/// the callback arrays, the accessor `+0x4E0` and the model holder `+0x500`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - every initialiser is explicit; `// inferred:` the `cube_kinoko`
/// pairing comes from [`load_full_kinoko_model_8072d270`].
pub unsafe fn class_init_8072d1c0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x510) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, 0x8030_9938);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x3EC,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            1
        );
        abi_call5!(
            0x802D_C9A0,
            actor + DaRotBlock::OFFSET_UNK_4D0,
            crate::platform::rel(0x8072_CAA0u32),
            crate::platform::rel(0x8066_8CA0u32),
            0x10,
            1
        );
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_C8E8));
        abi_call1!(0x8006_9020, actor + 0x4E0);
        DaRotBlockFullKinoko::at(actor).set_resource(0);
        abi_call1!(0x8016_A2F0, actor + 0x500);
    }
    actor
}

/// Loads `g3d/cube_kinoko.brres` and its indexed `S` pane.
///
/// # Original
/// `FUN_8072D270`, `0x8072D270`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072d270_FUN_8072d270.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - mushroom-cube object from [`class_init_8072d1c0`]; accessor `+0x4E0`,
///   resource `+0x4FC`, model `+0x500`.
/// * `index` - selects the pane name from the pointer table at
///   `0x807CD550`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, binds the selected `cube_kinoko_S` pane at priority
/// `0x20`, finalises it, then closes the accessor.
///
/// # Safety
/// `actor` must be live, `index` must be a valid entry, and the NW4R
/// resource manager initialised.
///
/// # Confidence
/// high - the pane table and priority are explicit.
pub unsafe fn load_full_kinoko_model_8072d270(actor: usize, index: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x4E0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_C8DCu32),
        crate::platform::rel(0x8080_C8C4u32)
    );
    DaRotBlockFullKinoko::at(actor).set_resource(resource);

    let pane = crate::game::layouts::Rel807CD550Record::at(crate::platform::rel(0x807C_D550)).entry(index);
    let model = abi_call2!(0x8023_9E30, actor + DaRotBlockFullKinoko::OFFSET_RESOURCE, pane);
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x500,
        model_binding.as_mut_ptr() as u32,
        actor + 0x4E0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x500);
    abi_call1!(0x8006_90E0, actor + 0x4E0);
}

/// Frees the pori companion's model, accessor and two callback arrays.
///
/// # Original
/// - Ghidra: `FUN_8072D450` at `0x8072D450` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072d450_FUN_8072d450.c`
///
/// # Arguments
/// * `object` - object from [`class_init_8072c9b0`]; model `+0x500`, accessor
///   `+0x4E0`, arrays `+0x4D0` and `+0x3EC`.
/// * `free` - when positive, returns the block to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Releases the model and accessor, unregisters both callback arrays, runs the
/// base destructor, and optionally frees the block.
///
/// # Safety
/// `object` must come from [`class_init_8072c9b0`] and not have been freed already.
///
/// # Confidence
/// high - both unregister calls and all four fields are literal.
pub unsafe fn free_full_kinoko_8072d450(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8016_A340, object + 0x500, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, object + 0x4E0, 0xFFFF_FFFF);
        abi_call4!(0x802D_CA98, object + DaRotBlock::OFFSET_UNK_4D0, crate::platform::rel(0x8066_8CA0u32), 0x10, 1);
        abi_call4!(0x802D_CA98, object + 0x3EC, 0x8007_F810, 0xE4, 1);
        abi_call2!(0x8006_71B0, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Starts the `cube_kinoko` mushroom cube: gravity, variant pane and scale.
///
/// # Original
/// - Ghidra: `FUN_8072D3B0` at `0x8072D3B0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072d3b0_FUN_8072d3b0.c`
///
/// # Arguments
/// * `actor` - `cube_kinoko` object; spawn byte `+0x38F`, gravity `+0xB4`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the gravity returned by `0x80068CE0` or `0x80068D70`, loads the
/// pane selected by `(actor + 4) >> 8 & 1` through [`load_full_kinoko_model_8072d270`], and applies
/// the matching `0x807CD558` scale pair via `0x800620F0`.
///
/// # Safety
/// `actor` must be live; the physics manager at `0x80429D48` must be ready.
///
/// # Confidence
/// high - the branch, the table and the two loads are literal.
pub unsafe fn start_full_kinoko_8072d3b0(actor: usize) -> u32 {
    let manager = platform::read_u32(0x8042_9D48);
    let gravity = if DActor::at(actor).layer() == 0 {
        call_f32_1(0x8006_8CE0, manager)
    } else {
        call_f32_1(0x8006_8D70, manager)
    };
    DBaseActor::at(actor).pos().set_z(gravity);

    let mut variant = (FBase::at(actor).params() >> 8) & 1;
    if variant > 1 {
        variant = 1;
    }
    crate::platform::in_frame(crate::platform::rel(0x8072_D270u32), || load_full_kinoko_model_8072d270(actor, variant as usize));
    call_f32x2_u32(
        0x8006_20F0,
        crate::game::layouts::Rel807CD558Record::at(crate::platform::rel(0x807C_D558)).entry(variant as usize),
        crate::game::layouts::Rel807CD55CRecord::at(crate::platform::rel(0x807C_D55C)).entry(variant as usize),
        actor as u32,
    );
    1
}
