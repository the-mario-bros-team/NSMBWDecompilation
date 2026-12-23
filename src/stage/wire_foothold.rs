//! `daWireFoothold_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DBaseActor, DaWireFoothold};
use crate::game::bases::*;


/// Constructs a `daWireCircle_c` actor (`0x4D8` bytes).
///
/// Installs class vtable `0x80813680` at `+0x60`, initialises the motion
/// holder at `+0x394`, clears `+0x3B0`, initialises the sub-object at
/// `+0x3B4`, and constructs the embedded model part at `+0x3F4` with
/// `0x8007F7A0`.
///
/// # Original
/// `FUN_80755520`, `0x80755520`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755520_FUN_80755520.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, calls the base constructor `0x80064110` (Ghidra drops its
/// `this` argument), and initialises three embedded sub-objects.
///
/// # Safety
/// The allocator and every called constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daWireCircle_c` state table.
pub unsafe fn da_wire_foothold_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x4D8) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110.
        abi_call1!(0x8006_4110, actor);
        platform::write_u32(actor + DActor::OFFSET_VPTR, crate::platform::rel(0x8081_3680));
        abi_call1!(0x8006_9020, actor + DaWireFoothold::OFFSET_UNK_394);
        DaWireFoothold::at(actor as usize).set_unk_3b0(0);
        // unknown: 0x80169CD0 initialises an embedded motion sub-object.
        abi_call1!(0x8016_9CD0, actor + DaWireFoothold::OFFSET_UNK_3B4);
        // unknown: 0x8007F7A0 is the model-part constructor.
        abi_call1!(0x8007_F7A0, actor + DaWireFoothold::OFFSET_UNK_3F4);
    }
    actor
}

/// Releases the `0x4D8`-byte wire-fence actor and returns `1`.
///
/// # Original
/// `FUN_80755690`, `0x80755690`, 72 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755690_FUN_80755690.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x4D8`-byte actor from [`da_wire_foothold_c_class_init`]; model `+0x3F4`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Releases the model at `+0x3F4` through `0x8007FDA0`, rebuilds the transform
/// with [`wire_foothold_copy_transform_to_model`] and calls `0x80064F50(actor, 0)`.
///
/// # Safety
/// `actor` must be live and its model initialised.
///
/// # Confidence
/// high - the release, transform and actor-release calls are explicit.
pub unsafe fn wire_foothold_release_actor(actor: usize) -> u32 {
    abi_call1!(0x8007_FDA0, actor + DaWireFoothold::OFFSET_UNK_3F4);
    crate::platform::in_frame(crate::platform::rel(0x8075_5740u32), || wire_foothold_copy_transform_to_model(actor));
    abi_call2!(0x8006_4F50, actor, 0);
    1
}

/// Resets the `0x4D8`-byte wire-fence model and returns `1`.
///
/// # Original
/// `FUN_80755710`, `0x80755710`, 40 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755710_FUN_80755710.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x4D8`-byte actor; model `+0x3F4`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls the model reset `0x8007F950` on `+0x3F4`.
///
/// # Safety
/// `actor` must be live and its model initialised.
///
/// # Confidence
/// high - single call and constant return.
pub unsafe fn wire_foothold_reset_model(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + DaWireFoothold::OFFSET_UNK_3F4);
    1
}

/// Copies the `0x4D8`-byte wire-fence transform into its model.
///
/// # Original
/// `FUN_80755740`, `0x80755740`, 212 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755740_FUN_80755740.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x4D8`-byte actor; position `+0xAC..+0xB4`, angles
///   `+0x100..+0x104`, matrix `+0x7C`, model `+0x3B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix at `+0x7C`, applies the three Euler angles, sets the
/// three rotation words from `0x807CE904`, then copies the matrix and rotation
/// to the model and enables it.
///
/// # Safety
/// `actor` must be live and the NW4R model initialised.
///
/// # Confidence
/// medium - the body is explicit, but Ghidra lost the first four arguments of
/// `0x801C0BD0`; the reconstruction restores them from the locals and the
/// identical call in `8074e7d0_FUN_8074e7d0.c`.
pub unsafe fn wire_foothold_copy_transform_to_model(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let position = [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ];
    let angles = [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
    ];
    let mut rotation = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x807C_E904)); 3]);

    // inferred: 0x801C0BD0 takes (x, y, z, matrix); the C lost the three
    // position arguments but keeps the four stack locals that hold them.
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaWireFoothold::OFFSET_UNK_3B4, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(
        0x8016_A150,
        actor + DaWireFoothold::OFFSET_UNK_3B4,
        rotation.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_A1A0, actor + DaWireFoothold::OFFSET_UNK_3B4, 0);
}

/// Loads `g3d/kanaami_urakabe.brres` and binds the `kanaami_urakabe` pane.
///
/// # Original
/// `FUN_80755820`, `0x80755820`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755820_FUN_80755820.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x4D8`-byte wire-fence actor from [`da_wire_foothold_c_class_init`];
///   interface `+0x394`, resource `+0x3B0`, model `+0x3B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens accessor `+0x394` at priority `0x20`, loads the BRRES, binds the
/// `kanaami_urakabe` pane at priority `0x20`, finalises the model and closes
/// the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the strings, offsets and priorities are explicit.
pub unsafe fn wire_foothold_load_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaWireFoothold::OFFSET_UNK_394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_3670u32),
        crate::platform::rel(0x8081_3654u32)
    );
    DaWireFoothold::at(actor).set_unk_3b0(resource);

    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + DaWireFoothold::OFFSET_UNK_3B0, crate::platform::rel(0x8081_3670u32))]);
    abi_call6!(
        0x8016_9D90,
        actor + DaWireFoothold::OFFSET_UNK_3B4,
        binding.as_mut_ptr() as u32,
        actor + DaWireFoothold::OFFSET_UNK_394,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaWireFoothold::OFFSET_UNK_3B4);
    abi_call1!(0x8006_90E0, actor + DaWireFoothold::OFFSET_UNK_394);
}
