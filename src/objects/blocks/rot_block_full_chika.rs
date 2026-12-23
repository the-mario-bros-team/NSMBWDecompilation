//! `daRotBlockFullChika_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaRotBlock, DaRotBlockFullChika, FBase};


/// Loads `g3d/lift_zen_chika_pori.brres` and its indexed `S` pane.
///
/// # Original
/// `FUN_8072CAB0`, `0x8072CAB0`, 300 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072cab0_FUN_8072cab0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x570`-byte chika object (`this` in [`bind_chika_variant_8072cc60`]); accessor
///   `+0x4E0`, resource `+0x4FC`, model `+0x500`, clip `+0x540`.
/// * `index` - selects the pane name from the pointer table at
///   `0x807CD500`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, binds the selected `lift_zen_chika_poriS` pane at priority
/// `0x20`, attaches the `lift_zen_chika_pori` clip, starts both animations
/// and applies the time at `0x807CD50C`, then closes the accessor.
///
/// # Safety
/// `actor` must be live, `index` must be a valid entry, and the NW4R
/// resource manager initialised.
///
/// # Confidence
/// high - the pane table and the two animation calls are explicit.
pub unsafe fn load_chika_model_8072cab0(actor: usize, index: usize) {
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
        crate::platform::rel(0x8080_C66Cu32),
        crate::platform::rel(0x8080_C64Cu32)
    );
    DaRotBlockFullChika::at(actor).set_resource(resource);

    let pane = crate::game::layouts::Rel807CD500Record::at(crate::platform::rel(0x807C_D500)).entry(index);
    let model = abi_call2!(0x8023_9E30, actor + DaRotBlockFullChika::OFFSET_RESOURCE, pane);
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x500,
        model_binding.as_mut_ptr() as u32,
        actor + 0x4E0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x500);

    let clip = abi_call2!(0x8023_A270, actor + DaRotBlockFullChika::OFFSET_RESOURCE, crate::platform::rel(0x8080_C66Cu32));
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + DaRotBlockFullChika::OFFSET_UNK_540,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + 0x4E0,
        0,
        1
    );

    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_7800,
        actor + DaRotBlockFullChika::OFFSET_UNK_540,
        actor + 0x500,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D50C)),
        (actor + 0x500) as u32,
        (actor + DaRotBlockFullChika::OFFSET_UNK_540) as u32,
    );
    abi_call1!(0x8006_90E0, actor + 0x4E0);
}

/// Binds the `lift_zen_chika_pori` variant selected by the actor flags.
///
/// # Original
/// - Ghidra: `FUN_8072cc60` at `0x8072cc60` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072cc60_FUN_8072cc60.c`
///
/// # Arguments
/// * `this` - lift actor; flags `+0x04` (variant bits `8..9`), vertical
///   position `+0xB4`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Snaps `+0xB4` to `0x807CD528`, selects a variant in `0..2`, then calls
/// [`load_chika_model_8072cab0`] to load the `g3d/lift_zen_chika_pori.brres` variant and
/// `0x800620F0` with the matching float pair from the table at `0x807CD510`.
///
/// # Safety
/// `this` must be a constructed lift actor.
///
/// # Confidence
/// high - the mask, clamp, table base and both calls are literal.
pub unsafe fn bind_chika_variant_8072cc60(this: usize) -> u32 {
    DBaseActor::at(this).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_D528)));
    let mut variant = (FBase::at(this).params() >> 8) & 3;
    if variant > 2 {
        variant = 2;
    }

    crate::platform::in_frame(crate::platform::rel(0x8072_CAB0u32), || load_chika_model_8072cab0(this, variant as usize));
    call_f32x2_u32(
        0x8006_20F0,
        crate::game::layouts::Rel807CD510Record::at(crate::platform::rel(0x807C_D510)).entry(variant as usize),
        crate::game::layouts::Rel807CD514Record::at(crate::platform::rel(0x807C_D514)).entry(variant as usize),
        this as u32,
    );
    1
}

/// Constructs the `0x570`-byte companion of the underground-pori lift.
///
/// # Original
/// - Ghidra: `FUN_8072C9B0` at `0x8072C9B0` (228 bytes)
/// - Symbol: `daRotBlockFullChika_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c9b0_FUN_8072c9b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates 1,392 bytes, runs the shared base constructor, installs the
/// preliminary vtable `0x80309938` and the final vtable `0x8080C680`, builds
/// the 0xE4-byte and 0x10-byte callback records at `+0x3EC`/`+0x4D0`, the
/// accessor at `+0x4E0`, the model at `+0x500` and the clip at `+0x54C`.
///
/// # Safety
/// The heap and `0x80066FC0` must be ready.
///
/// # Confidence
/// high - allocation size, vtables and both `0x802DC9A0` records are
/// explicit; `// inferred:` the pairing with [`load_chika_model_8072cab0`] from the shared
/// `+0x3EC`/`+0x4D0`/`+0x4E0` layout.
pub unsafe fn class_init_8072c9b0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x570) as usize;
    if actor != 0 {
        // observed: the export drops the `this` argument of 0x80066FC0.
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
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_C680));
        abi_call1!(0x8006_9020, actor + 0x4E0);
        DaRotBlockFullChika::at(actor).set_resource(0);
        abi_call1!(0x8016_9CD0, actor + 0x500);
        DaRotBlockFullChika::at(actor).set_unk_540(0x8032_95D8);
        DaRotBlockFullChika::at(actor).set_unk_544(0);
        DaRotBlockFullChika::at(actor).set_unk_548(0);
        abi_call1!(0x8016_A5E0, actor + 0x54C);
        DaRotBlockFullChika::at(actor).set_unk_540(0x8032_9578);
        DaRotBlockFullChika::at(actor).set_unk_568(0);
    }
    actor
}
