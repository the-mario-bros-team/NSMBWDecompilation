//! `daLemmyFootholdMain_c`: 20 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::bosses::boss::object_method;
use crate::game::layouts::{DaLemmyFootholdMain};
use crate::game::bases::*;


/// Allocates and constructs the Lemmy axle actor (`0x6A8` bytes).
///
/// # Original
/// `FUN_806C5DB0`, `0x806C5DB0`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c5db0_FUN_806c5db0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the export prints a `void` prototype and returns the new object.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0(0x6A8)` fails.
///
/// # Side effects
/// Runs the base constructor `0x80094E80`, installs vtable `0x807F8CC0`, its
/// accessor `+0x524`, animation `+0x544`, `+0x588` transform pair and the
/// `+0x594`/`+0x5B4` helpers.
///
/// # Safety
/// The heap allocator and the main.dol constructors must be available.
///
/// # Confidence
/// high - the size, vtable and every sub-object constructor are explicit; the
/// class is `// inferred:` from the `boss_lemmy_ashiba` loaders below.
pub unsafe fn da_lemmy_foothold_main_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x6A8) as usize;
    if object != 0 {
        abi_call1!(0x8009_4E80, object);
        platform::write_u32(object + DaLemmyFootholdMain::OFFSET_VPTR, crate::platform::rel(0x807F_8CC0));
        abi_call1!(0x8006_9020, object + DaLemmyFootholdMain::OFFSET_ALLOCATOR_524);
        DaLemmyFootholdMain::at(object).set_res_file(0);
        abi_call1!(0x8016_9CD0, object + DaLemmyFootholdMain::OFFSET_MODEL);
        DaLemmyFootholdMain::at(object).set_unk_584(0);
        platform::write_u32(object + DaLemmyFootholdMain::OFFSET_TEX_SRT_ANIM, 0x8032_95D8);
        DaLemmyFootholdMain::at(object).set_unk_58c(0);
        DaLemmyFootholdMain::at(object).set_unk_590(0);
        abi_call1!(0x8016_A5E0, object + DaLemmyFootholdMain::OFFSET_ALLOCATOR_594);
        platform::write_u32(object + DaLemmyFootholdMain::OFFSET_TEX_SRT_ANIM, 0x8032_9578);
        DaLemmyFootholdMain::at(object).set_unk_5b0(0);
        abi_call1!(0x8007_F7A0, object + DaLemmyFootholdMain::OFFSET_BG_COLLISION);
    }
    object
}

/// Loads the `boss_lemmy_ashiba` BRRES and binds its `main` pane.
///
/// # Original
/// `FUN_806C5EE0`, `0x806C5EE0`, 312 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c5ee0_FUN_806c5ee0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live Lemmy axle actor; accessor `+0x524`, resource `+0x540`,
///   model `+0x544`, clip `+0x584`, animation `+0x588`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/boss_lemmy_ashiba.brres`, resolves the `main` pane, builds the
/// model and clip, copies the model node with `0x80167420`, binds it with
/// `0x80167800`, runs the model virtual `+0x18`, sets the rate `0x807CB080`
/// through `0x80167B40`, and releases the accessor.
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - all four strings and every constructor call are explicit.
pub unsafe fn load_main_model_806c5ee0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaLemmyFootholdMain::OFFSET_ALLOCATOR_524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_89E4u32),
        crate::platform::rel(0x807F_89C8u32)
    );
    DaLemmyFootholdMain::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLemmyFootholdMain::OFFSET_RES_FILE, crate::platform::rel(0x807F_89F8u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaLemmyFootholdMain::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaLemmyFootholdMain::OFFSET_ALLOCATOR_524,
        0x24,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaLemmyFootholdMain::OFFSET_MODEL);

    let mut clip = crate::platform::GuestLocal::new( abi_call2!(0x8023_A270, actor + DaLemmyFootholdMain::OFFSET_RES_FILE, crate::platform::rel(0x807F_89F8u32)));
    DaLemmyFootholdMain::at(actor).set_unk_584(*clip);
    let mut model_copy = crate::platform::GuestLocal::new( model);
    abi_call6!(
        0x8016_7420,
        actor + DaLemmyFootholdMain::OFFSET_TEX_SRT_ANIM,
        (model_copy.as_mut_ptr() as *mut u32) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        actor + DaLemmyFootholdMain::OFFSET_ALLOCATOR_524,
        0,
        1
    );
    let mut clip_copy = crate::platform::GuestLocal::new( DaLemmyFootholdMain::at(actor).unk_584());
    abi_call5!(
        0x8016_7800,
        actor + DaLemmyFootholdMain::OFFSET_TEX_SRT_ANIM,
        actor + DaLemmyFootholdMain::OFFSET_MODEL,
        (clip_copy.as_mut_ptr() as *mut u32) as u32,
        0,
        0
    );
    vmethod1(actor + DaLemmyFootholdMain::OFFSET_MODEL, 0x18, (actor + DaLemmyFootholdMain::OFFSET_TEX_SRT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_B080)),
        (actor + DaLemmyFootholdMain::OFFSET_TEX_SRT_ANIM) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + DaLemmyFootholdMain::OFFSET_ALLOCATOR_524);
}

/// Runs the axle's model-attachment virtual.
///
/// # Original
/// - Ghidra: `FUN_806c61e0` at `0x806c61e0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c61e0_FUN_806c61e0.c`
///
/// # Arguments
/// * `actor` - live axle; model handle at `+0x544`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls virtual slot `+0x14` on the model object.
///
/// # Safety
/// `+0x544` must point to a live model object.
///
/// # Confidence
/// high - the field, the slot and the constant result are literal.
pub unsafe fn call_member_model_slot_14_806c61e0(actor: usize) -> u32 {
    vmethod0(actor + DaLemmyFootholdMain::OFFSET_MODEL, 0x14);
    1
}

/// Releases the axle's first animation handle.
///
/// # Original
/// - Ghidra: `FUN_806c6210` at `0x806c6210` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c6210_FUN_806c6210.c`
///
/// # Arguments
/// * `actor` - live axle; animation handle at `+0x5B4`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls `0x8007F950(+0x5B4)`.
///
/// # Safety
/// `+0x5B4` must hold a live animation record.
///
/// # Confidence
/// high - the field and the call are literal.
pub unsafe fn forward_to_d_bg_ctr_release_806c6210(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + DaLemmyFootholdMain::OFFSET_BG_COLLISION);
    1
}

/// Releases the class object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// Byte-identical sibling of [`destroy_object_806bf4b0`] and [`destroy_object_806c6f00`].
///
/// # Original
/// - Ghidra: `FUN_806C6E40` at `0x806C6E40` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806c6e40_FUN_806c6e40.c`
///
/// # Arguments
/// * `this` - object pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object owned by the allocator that `free`
/// describes.
///
/// # Confidence
/// high - byte-for-byte the same instruction sequence as [`destroy_object_806bf4b0`].
pub unsafe fn destroy_object_806c6e40(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Compares the actor's trimmed name with a `"Class:Name"` argument.
///
/// Byte-for-byte clone of [`compare_name_suffix_806ae010`] with the same two-`strchr`/`strcmp`
/// shape.
///
/// # Original
/// - Ghidra: `FUN_806c7240` at 0x806C7240 (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7240_FUN_806c7240.c`
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its class/instance name.
/// * `name` - `"Class:Name"` string; the comparison uses the part after `:`.
///
/// # Returns
/// `true` when the trimmed strings are equal.
///
/// # Side effects
/// One virtual call, two `strchr` scans and one `strcmp`.
///
/// # Safety
/// `this` and `name` must be live; the vtable slot must return a C string.
///
/// # Confidence
/// medium - the raw words match `compare_name_suffix_806ae010` apart from the call
/// displacements; the helper identities are inferred from argument shape.
pub unsafe fn compare_object_name_806c7240(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c7300` at `0x806C7300` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7300_FUN_806c7300.c`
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
pub unsafe fn call_interface_slot_18_806c7300(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c7330` at `0x806C7330` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7330_FUN_806c7330.c`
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
pub unsafe fn call_interface_slot_24_806c7330(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
