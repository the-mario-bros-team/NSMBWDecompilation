//! `daLiftZenHammer_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaLiftZenHammer};


/// Loads `g3d/lift_zen_hammer.brres` and its hammer pane.
///
/// # Original
/// `FUN_806E4540`, `0x806E4540`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e4540_FUN_806e4540.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3EC`, resource `+0x408`, model
///   `+0x40C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_lift_zen_hammer_807fcf78` from
/// `s_g3d_lift_zen_hammer_brres_807fcf5c` and binds the model with priority
/// `0x20`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and the bind sequence are explicit.
pub unsafe fn load_lift_zen_hammer_model_806e4540(actor: usize) {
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
        crate::platform::rel(0x807F_CF78u32),
        crate::platform::rel(0x807F_CF5Cu32)
    );
    DaLiftZenHammer::at(actor).set_unk_408(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftZenHammer::OFFSET_UNK_408, crate::platform::rel(0x807F_CF78u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x40C,
        model_slot.as_mut_ptr() as u32,
        actor + 0x3EC,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x40C);
    abi_call1!(0x8006_90E0, actor + 0x3EC);
}

/// Allocates and constructs the `0x5E0`-byte `lift_zen_hammer` actor.
///
/// # Original
/// - Ghidra: `FUN_806E44B0` at `0x806E44B0` (132 bytes)
/// - Symbol: `daLiftZenHammer_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e44b0_FUN_806e44b0.c`
///
/// # Arguments
/// None; the C declares `int FUN_806e44b0(void)` and never reads a parameter.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x5E0` bytes (`0x801628C0`), runs the base constructor
/// (`0x80066FC0`), installs vtable `0x807FCF88` at `+0x60`, initialises the
/// accessor `+0x3EC`, zeroes `+0x408`, initialises the model holder `+0x40C`
/// and builds the four-controller array `+0x418`
/// (`0x802DC9A0`, `0xE4` bytes, two callbacks).
///
/// # Safety
/// The heap and the NW4R animation system must be initialised.
///
/// # Confidence
/// high - every offset, the vtable and both descriptors are literal; the class
/// identity is `// inferred:` from the loader [`load_lift_zen_hammer_model_806e4540`] that fills the
/// same `+0x3EC`/`+0x408`/`+0x40C` triple.
pub unsafe fn class_init_806e44b0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5E0) as usize;
    if actor != 0 {
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_CF88));
        abi_call1!(0x8006_9020, actor + 0x3EC);
        DaLiftZenHammer::at(actor).set_unk_408(0);
        abi_call1!(0x8016_A2F0, actor + 0x40C);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x418,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            2
        );
    }
    actor
}

/// Sets the shared placement constants of the `lift_zen_kaiten_kanaami`
/// variant and builds its two animated parts.
///
/// # Original
/// - Ghidra: `FUN_806e4670` at `0x806E4670` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4670_FUN_806e4670.c`
///
/// # Arguments
/// * `this` - live `lift_zen_kaiten_kanaami` actor (base fields shared with
///   [`init_cage_block_variant_806687a0`]'s family).
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Writes `+0x318`/`+0x31C`/`+0x320`/`+0x324`, loads the model through
/// `0x806E4540`, and fills `+0x418..+0x5E0` with two `0xE4`-byte animated parts
/// through `0x80062600`.
///
/// # Safety
/// `this` must be live and its `+0x418` array writable.
///
/// # Confidence
/// medium - the stores, the table words and the call shapes are literal; the
/// model call is printed without arguments, so passing `this` is `// inferred:`.
pub unsafe fn setup_lift_zen_hammer_806e4670(this: usize) -> u32 {
    let shared_318 = platform::read_u32(crate::platform::rel(0x807C_BC68));
    let shared_31c = platform::read_u32(crate::platform::rel(0x807C_BC6C));
    DActor::at(this).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BC60))));
    DActor::at(this).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BC64))));
    DActor::at(this).visible_size().set_x(f32::from_bits(shared_318));
    DActor::at(this).visible_size().set_y(f32::from_bits(shared_31c));
    abi_call1!(crate::platform::rel(0x806E_4540), this);
    // observed: the range +0x418..+0x5E0 is exactly two 0xE4-byte parts.
    abi_call4!(0x8006_2600, this, this + 0x418, this + 0x5E0, crate::platform::rel(0x8082_E180u32));
    1
}

/// Destroys a `lift_zen_kaiten_kanaami` actor and its two animated parts.
///
/// # Original
/// - Ghidra: `FUN_806e46e0` at `0x806E46E0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e46e0_FUN_806e46e0.c`
///
/// # Arguments
/// * `this` - actor to tear down, or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Runs the `0xE4`-byte array destructor over the two parts at `+0x418`,
/// releases `+0x40C` and `+0x3EC`, calls the base destructor `0x800671B0` and
/// optionally frees through `0x80162920`.
///
/// # Safety
/// `this` must be null or a live object of this family.
///
/// # Confidence
/// high - the guard, both release calls and the free are literal.
pub unsafe fn destroy_lift_zen_hammer_806e46e0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call4!(0x802D_CA98, this + 0x418, 0x8007_F810, 0xE4, 2);
        abi_call2!(0x8016_A340, this + 0x40C, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + 0x3EC, 0xFFFF_FFFF);
        // observed: the C re-tests `param_1 != 0` before the base destructor.
        if this != 0 {
            abi_call2!(0x8006_71B0, this, 0);
        }
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}
