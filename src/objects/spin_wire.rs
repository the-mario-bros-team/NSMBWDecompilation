//! `daSpinWire_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaSpinWire};

/// Constructs the unnamed `0x410`-byte `lift_turi_ashiba_wire` actor.
///
/// # Original
/// `FUN_8073C2A0`, `0x8073C2A0`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073c2a0_FUN_8073c2a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x410` bytes, runs the shared base constructor, installs vtable
/// `0x8080EB70`, builds the accessor `+0x3E0`, the zeroed resource `+0x3FC`
/// and the model holder `+0x400`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - every store is explicit; `// inferred:` the wire-lift pairing comes
/// from [`load_spin_wire_model_8073c310`].
pub unsafe fn class_init_8073c2a0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x410) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_EB70));
        abi_call1!(0x8006_9020, actor + 0x3E0);
        DaSpinWire::at(actor).set_unk_3fc(0);
        abi_call1!(0x8016_A2F0, actor + 0x400);
    }
    actor
}

/// Loads `g3d/lift_turi_ashiba_wire.brres` and its single wire pane.
///
/// # Original
/// `FUN_8073C310`, `0x8073C310`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073c310_FUN_8073c310.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - hanging-wire lift object from [`class_init_8073c2a0`]; accessor
///   `+0x3E0`, resource `+0x3FC`, model `+0x400`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, binds `lift_turi_ashiba_wire` at priority `0x20`, then
/// closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names are explicit.
pub unsafe fn load_spin_wire_model_8073c310(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3E0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_EB58u32),
        crate::platform::rel(0x8080_EB38u32)
    );
    DaSpinWire::at(actor).set_unk_3fc(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaSpinWire::OFFSET_UNK_3FC, crate::platform::rel(0x8080_EB58u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x400,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3E0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x400);
    abi_call1!(0x8006_90E0, actor + 0x3E0);
}

/// Writes the board actor's four-word box block.
///
/// # Original
/// - Ghidra: `FUN_8073C3C0` at `0x8073C3C0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c3c0_FUN_8073c3c0.c`
///
/// # Arguments
/// * `actor` - the board actor; block `+0x318..+0x324`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0.0` into `+0x320` and `+0x324`, `16.0` into `+0x318` and `736.0`
/// into `+0x31C` (the constants are at `0x807CDD38..0x807CDD40`).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - all four addresses and the constant words are literal.
pub unsafe fn write_board_bounds_8073c3c0(actor: usize) {
    DActor::at(actor).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DD38)))); // 0.0f
    DActor::at(actor).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DD38)))); // 0.0f
    DActor::at(actor).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DD3C)))); // 16.0f
    DActor::at(actor).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DD40)))); // 736.0f
}
