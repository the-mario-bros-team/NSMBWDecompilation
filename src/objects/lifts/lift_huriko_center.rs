//! `daLiftHurikoCenter_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DaLiftHurikoCenter};


/// Allocates `0x3F8` bytes and constructs the `lift_huriko` actor whose
/// vtable is `0x807F9DF4`.
///
/// # Original
/// `FUN_806CBC70`, `0x806CBC70`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cbc70_FUN_806cbc70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x80169CD0`; writes
/// `+0x60`, `+0x394`, `+0x3B0` and `+0x3B4`.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation and every store are explicit; the class name is
/// `// inferred:` from the adjacent `lift_huriko` loader.
pub unsafe fn class_init_806cbc70() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3F8) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_9DF4));
        abi_call1!(0x8006_9020, object + 0x394);
        DaLiftHurikoCenter::at(object).set_unk_3b0(0);
        abi_call1!(0x8016_9CD0, object + 0x3B4);
    }
    object
}

/// Loads the `lift_huriko` BRRES and binds its `tomegu` pane.
///
/// # Original
/// `FUN_806CBCE0`, `0x806CBCE0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cbce0_FUN_806cbce0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_lift_huriko_807f9dd4` from
/// `s_g3d_lift_huriko_brres_807f9dbc`, binds
/// `s_lift_huriko_tomegu_807f9de0` at `+0x3B4`, and writes the model at
/// `+0x3B0`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - all three strings and every call are explicit.
pub unsafe fn load_lift_huriko_center_806cbce0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_9DD4u32),
        crate::platform::rel(0x807F_9DBCu32)
    );
    DaLiftHurikoCenter::at(actor).set_unk_3b0(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftHurikoCenter::OFFSET_UNK_3B0, crate::platform::rel(0x807F_9DE0u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + 0x3B4,
        binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);
    abi_call1!(0x8006_90E0, actor + 0x394);
}

/// Destroys the `lift_huriko` hand object.
///
/// # Original
/// `FUN_806CBEC0`, `0x806CBEC0`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cbec0_FUN_806cbec0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live hand object; part `+0x3B4`, accessor `+0x394`.
/// * `mode` - delete flag; a positive value frees the object.
///
/// # Returns
/// `actor`, as the C returns the incoming pointer.
///
/// # Side effects
/// Releases the part (`0x80169D20`), the accessor (`0x80069060`) and the base
/// object (`0x800642B0`); for `mode > 0` also calls `0x80162920`.
///
/// # Safety
/// `actor` must be `0` or a live object built by the matching constructor.
///
/// # Confidence
/// high - the null gate, three releases and the delete branch are explicit.
pub unsafe fn destroy_lift_huriko_center_806cbec0(actor: usize, mode: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8016_9D20, actor + 0x3B4, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x394, 0xFFFF_FFFF);
        abi_call2!(0x8006_42B0, actor, 0);
        if mode > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}
