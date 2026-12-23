//! `daLiftZenSuisya_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaLiftZenSuisya};


/// Constructs a `daLiftZenShiroYogan_c` lift actor (`0x890` bytes).
///
/// Allocates the object, runs the base constructor `0x80066FC0` (Ghidra drops
/// its `this` argument), installs class vtable `0x807FDAC8`, initialises the
/// resource holder at `+0x3EC`, clears `+0x408`, initialises the animation
/// block at `+0x40C`, and builds a five-element array of `0xE4`-byte elements
/// at `+0x418`.
///
/// # Original
/// `FUN_806E7870`, `0x806E7870`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e7870_FUN_806e7870.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, calls the base constructor, and builds the five-element
/// array through `0x802DC9A0`.
///
/// # Safety
/// The allocator and array builder must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daLiftZenShiroYogan_c` state table.
pub unsafe fn class_init_806e7870() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x890) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_DAC8));
        abi_call1!(0x8006_9020, actor + 0x3EC);
        DaLiftZenSuisya::at(actor).set_unk_408(0);
        // unknown: 0x8016A2F0 initialises an embedded animation sub-object.
        abi_call1!(0x8016_A2F0, actor + 0x40C);
        // unknown: 0x8007F7A0/0x8007F810 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x418,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            5
        );
    }
    actor
}

/// Loads `g3d/lift_zen_suisya.brres` and its single pane.
///
/// # Original
/// `FUN_806E7900`, `0x806E7900`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e7900_FUN_806e7900.c`.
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
/// Opens `s_lift_zen_suisya_807fdab8` from
/// `s_g3d_lift_zen_suisya_brres_807fda9c` and binds the model with priority
/// `0x20`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and the bind sequence are explicit.
pub unsafe fn load_lift_zen_suisya_model_806e7900(actor: usize) {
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
        crate::platform::rel(0x807F_DAB8u32),
        crate::platform::rel(0x807F_DA9Cu32)
    );
    DaLiftZenSuisya::at(actor).set_unk_408(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftZenSuisya::OFFSET_UNK_408, crate::platform::rel(0x807F_DAB8u32));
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

/// Seeds the spawn transform, runs the state reset and binds a resource.
///
/// # Original
/// - Ghidra: `FUN_806e7a30` at `0x806E7A30` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7a30_FUN_806e7a30.c`
///
/// # Arguments
/// * `this` - actor: position `+0xB4`, scale/limit floats `+0x318..+0x324`,
///   resource handle `+0x418`, layout `+0x88C`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes five floats, calls `0x806E7900(this)` and
/// `0x80062600(this, this+0x418, this+0x88C, 0x8082E3A8)`.
///
/// # Safety
/// `this` must be a live actor whose `+0x418` and `+0x88C` sub-objects are
/// constructed.
///
/// # Confidence
/// medium - the constant block at `0x807CBD88`, all five stores and both calls
/// are literal; the two callees have no contract here, and `0x8082E3A8` is a
/// zero-fill cell.
pub unsafe fn create_lift_zen_suisya_806e7a30(this: usize) -> u32 {
    // observed: `lfs` at 0x807CBD8C/0x807CBD90/0x807CBD94 reads words 1-3 of
    // the four-float block at 0x807CBD88.
    let a = platform::read_f32(crate::platform::rel(0x807C_BD8C));
    let b = platform::read_f32(crate::platform::rel(0x807C_BD90));
    let c = platform::read_f32(crate::platform::rel(0x807C_BD94));

    DBaseActor::at(this).pos().set_z(a);
    DActor::at(this).visible_offset().set_x(b);
    DActor::at(this).visible_offset().set_y(b);
    DActor::at(this).visible_size().set_x(c);
    DActor::at(this).visible_size().set_y(c);

    // unknown: 0x806E7900 resets the sub-object state; r3 still holds `this`.
    abi_call1!(crate::platform::rel(0x806E_7900), this);
    // unknown: 0x80062600 binds the resource at this+0x418 to this+0x88C.
    abi_call4!(
        0x8006_2600,
        this,
        this + 0x418,
        this + 0x88C,
        crate::platform::rel(0x8082_E3A8u32)
    );
    1
}

/// Tears down the `+0x3EC`/`+0x40C`/`+0x418` sub-objects and returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806e7aa0` at `0x806E7AA0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7aa0_FUN_806e7aa0.c`
///
/// # Arguments
/// * `this` - actor being destroyed; may be null.
/// * `free` - when positive, release the block through `0x80162920`.
///
/// # Returns
/// `this`, so the caller can forward it to the deleting destructor.
///
/// # Side effects
/// Destroys the five `0xE4`-byte records at `+0x418`, releases `+0x40C` and
/// `+0x3EC`, runs the base teardown `0x800671B0(this, 0)` and optionally frees.
///
/// # Safety
/// `this` must be a live object of the owning class when non-null.
///
/// # Confidence
/// high - the `0x802DCA98` array teardown descriptor `(0x8007F810, 0xE4, 5)`,
/// the `-1` sentinels, the `ble`-skipped free and the returned `r3` are literal;
/// the second `this != 0` test is the compiler copy of the same guard, as in
/// `destroy_scn_leaf_array_object_806b3570`.
pub unsafe fn destroy_lift_zen_suisya_806e7aa0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call4!(0x802D_CA98, this + 0x418, 0x8007_F810, 0xE4, 5);
        abi_call2!(0x8016_A340, this + 0x40C, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + 0x3EC, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}
