//! `daCageBlock_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaCageBlock};
use crate::game::layouts::{FBase};


/// Loads the `lift_zen_kaiten` BRRES and binds the pane named by the caller.
///
/// # Original
/// `FUN_80668670`, `0x80668670`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80668670_FUN_80668670.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3EC`.
/// * `pane` - address of the pane-name string passed to `0x80239E30`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_lift_zen_kaiten_807e8750` from
/// `s_g3d_lift_zen_kaiten_brres_807e8730` and writes `+0x408`/`+0x40C`.
///
/// # Safety
/// `actor` must be a live actor, `pane` a valid string, and the main.dol
/// resource manager at `0x8042A038` initialised.
///
/// # Confidence
/// high - the BRRES strings and the caller-supplied pane are explicit.
pub unsafe fn load_lift_zen_kaiten_80668670(actor: usize, pane: u32) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3EC,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_8750u32),
        crate::platform::rel(0x807E_8730u32)
    );
    DaCageBlock::at(actor).set_unk_408(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaCageBlock::OFFSET_UNK_408, pane);
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_A3A0,
        actor + 0x40C,
        binding.as_mut_ptr() as u32,
        actor + 0x3EC,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x40C);
    abi_call1!(0x8006_90E0, actor + 0x3EC);
}

/// Builds the elevator matrix and snaps the model at `+0x40C` to it.
///
/// # Original
/// - Ghidra: `FUN_80668720` at `0x80668720` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668720_FUN_80668720.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaiten` actor.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Builds the matrix at `+0x7C` from `+0xAC..+0xB4`, applies the `z` angle from
/// `+0x104`, copies the matrix into `+0x40C`, applies the animation pose
/// `+0xDC`, dispatches the model virtual at `+0x14` and refreshes the model.
///
/// # Safety
/// The model holder at `+0x40C` must be initialised.
///
/// # Confidence
/// medium - every call and offset is literal; the model virtual slot `+0x14`
/// is `// inferred:` from the sibling loaders.
pub unsafe fn build_elevator_matrix_80668720(actor: usize) -> u32 {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_z = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().z() as u16]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + 0x40C, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x40C, actor + DBaseActor::OFFSET_SCALE);
    vmethod0(actor + 0x40C, 0x14);
    1
}

/// Selects the elevator variant and binds its pane and animated objects.
///
/// # Original
/// - Ghidra: `FUN_806687a0` at `0x806687A0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806687a0_FUN_806687a0.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaiten` actor; variant bits `(flags +0x04 >> 8) & 7`.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Writes the three shared constants to `+0x318`/`+0x31C`/`+0x320`/`+0x324`,
/// loads the variant pane through [`load_lift_zen_kaiten_80668670`] and builds the six
/// `0xE4`-stride objects at `+0x418` through `0x80062600`.
///
/// # Safety
/// The actor must be live and the three tables at `0x807C8D40`/`44`/`48`
/// readable.
///
/// # Confidence
/// medium - the table indexing, stores and both calls are literal; the meaning
/// of each 12-byte table row is `// inferred:` from the `lift_zen_kaitenA` name
/// consumed by [`load_lift_zen_kaiten_80668670`].
pub unsafe fn bind_elevator_variant_806687a0(actor: usize) -> u32 {
    let shared_b = platform::read_u32(crate::platform::rel(0x807C_8D80));
    let shared_a = platform::read_u32(crate::platform::rel(0x807C_8D7C));

    DActor::at(actor).visible_offset().set_x(f32::from_bits(shared_a));
    let mut variant = (platform::read_u32(actor + FBase::OFFSET_PARAMS) >> 8) & 7;
    DActor::at(actor).visible_offset().set_y(f32::from_bits(shared_a));
    DActor::at(actor).visible_size().set_x(f32::from_bits(shared_b));
    DActor::at(actor).visible_size().set_y(f32::from_bits(shared_b));
    if variant > 4 {
        variant = 0;
    }

    // observed: three parallel tables with a 12-byte stride; +0x00 is the pane
    // name, +0x04 the object table and +0x08 the object count.
    let variant_offset = variant as usize * 12;
    let pane = platform::read_u32(crate::platform::rel(0x807C_8D40) + variant_offset);
    crate::platform::in_frame(crate::platform::rel(0x8066_8670u32), || load_lift_zen_kaiten_80668670(actor, pane));

    let count = platform::read_u8(crate::platform::rel(0x807C_8D48) + variant_offset) as usize;
    let table = platform::read_u32(crate::platform::rel(0x807C_8D44) + variant_offset);
    // unknown: 0x80062600 builds `count` animated objects of 0xE4 bytes each.
    abi_call4!(
        0x8006_2600,
        actor,
        actor + DaCageBlock::OFFSET_UNK_418,
        actor + count * 0xE4 + 0x418,
        table
    );
    1
}

/// Destroys the `lift_zen_kaiten` elevator and its six model objects.
///
/// # Original
/// - Ghidra: `FUN_80668840` at `0x80668840` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668840_FUN_80668840.c`
///
/// # Arguments
/// * `actor` - actor to tear down, or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `actor` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Runs the array destructor `0x802DCA98` over the six `0xE4`-byte objects at
/// `+0x418`, releases `+0x40C` and `+0x3EC`, calls the base destructor
/// `0x800671B0` and optionally frees with `0x80162920`.
///
/// # Safety
/// `actor` must be null or a live `0x3D8`-byte object.
///
/// # Confidence
/// high - the guards, the four releases and the free are explicit.
pub unsafe fn destroy_elevator_80668840(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call4!(0x802D_CA98, actor + 0x418, 0x8007_F810, 0xE4, 6);
        abi_call2!(0x8016_A340, actor + 0x40C, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x3EC, 0xFFFF_FFFF);
        // observed: the C re-tests `param_1 != 0` before the base destructor.
        if actor != 0 {
            abi_call2!(0x8006_71B0, actor, 0);
        }
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80668ca0` at `0x80668CA0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668ca0_FUN_80668ca0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_80668ca0(this: usize, count: u32) -> usize {
    // `cmpwi r4,0; ble`: a signed test, so -1 skips the release.
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}
