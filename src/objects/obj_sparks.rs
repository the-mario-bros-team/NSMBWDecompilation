//! `daObjSparks_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaObjSparks};
use crate::game::layouts::{FBase};


/// Loads `g3d/obj_magmadeco.brres` and its spark-fire effect.
///
/// # Original
/// `FUN_8071AFF0`, `0x8071AFF0`, 308 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071aff0_FUN_8071aff0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - magma decoration object; accessor `+0x524`, resource `+0x540`,
///   effect `+0x544`, variant `+0x12F8`, timer `+0x12FC`, two words
///   `+0x1300`/`+0x1304`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// Opens the BRRES, binds `wmy_sparkfire`, selects one of three timer/word
/// triples from the variant, then calls virtual slot `+0x20` on the class
/// vtable at `+0x60`.
///
/// # Safety
/// `actor` must be live, the resource manager initialised and the variant in
/// `0..=2` for the intended branch.
///
/// # Confidence
/// high - the three-way branch and all data reads are explicit.
pub unsafe fn load_magma_sparks_8071aff0(actor: usize) -> u32 {
    platform::write_u32(actor + DaObjSparks::OFFSET_UNK_12F8, platform::read_u32(actor + FBase::OFFSET_PARAMS) & 0xF);

    abi_call5!(
        0x8006_90C0,
        actor + DaObjSparks::OFFSET_UNK_524,
        0x244,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_8EE0u32),
        crate::platform::rel(0x8080_8EC8u32)
    );
    DaObjSparks::at(actor).set_unk_540(resource);

    let model = abi_call2!(0x8023_9F20, actor + DaObjSparks::OFFSET_UNK_540, crate::platform::rel(0x8080_8EF0u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call5!(
        0x8000_8440,
        actor + DaObjSparks::OFFSET_UNK_544,
        model_binding.as_mut_ptr() as u32,
        0xFFFF_FFFF,
        0x7F,
        actor + DaObjSparks::OFFSET_UNK_524
    );
    abi_call1!(0x8006_90E0, actor + DaObjSparks::OFFSET_UNK_524);

    let third = platform::read_u32(crate::platform::rel(0x807C_CF00));
    let second = platform::read_u32(crate::platform::rel(0x807C_CF04));
    let first = platform::read_u32(crate::platform::rel(0x807C_CF08));
    let variant = DaObjSparks::at(actor).unk_12f8();
    if variant == 1 {
        DaObjSparks::at(actor).set_unk_12fc(0x50);
        DaObjSparks::at(actor).set_unk_1300(second);
        DaObjSparks::at(actor).set_unk_1304(second);
    } else if variant == 2 {
        DaObjSparks::at(actor).set_unk_12fc(0x14);
        DaObjSparks::at(actor).set_unk_1300(second);
        DaObjSparks::at(actor).set_unk_1304(first);
    } else {
        DaObjSparks::at(actor).set_unk_12fc(0x96);
        DaObjSparks::at(actor).set_unk_1300(third);
        DaObjSparks::at(actor).set_unk_1304(second);
    }
    actor_method0(actor, 0x20);
    1
}

/// Dispatches virtual slot `0x14` on the `0x544` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_8071b700` at `0x8071B700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b700_FUN_8071b700.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x544`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x544) + 0x14)(this + 0x544)`.
///
/// # Safety
/// `this + 0x544` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_8071b700(this: usize) -> u32 {
    vmethod0(this + 0x544, 0x14);
    1
}

/// Refreshes the `+0x544` sub-object when the cached frame id is stale.
///
/// # Original
/// - Ghidra: `FUN_8071b730` at `0x8071B730` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b730_FUN_8071b730.c`
///
/// # Arguments
/// * `this` - actor with the cached id at `+0x538` and the sub-object at
///   `+0x544`.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x8016A5D0` and, when the id differs, the `+0x10` virtual of
/// `this+0x544`.
///
/// # Safety
/// `this+0x544` must hold a live object with a live vtable.
///
/// # Confidence
/// high - the compare, the `bcctr` dispatch and the constant return are literal.
pub unsafe fn refresh_frame_subobject_8071b730(this: usize) -> u32 {
    // observed: 0x8016A5D0 takes no arguments; it reads a main.dol cell through
    // r13 and returns the current frame id.
    let current = call0_ret(0x8016_A5D0);
    if DaObjSparks::at(this).unk_538() != current {
        vmethod0(this + 0x544, 0x10);
    }
    1
}
