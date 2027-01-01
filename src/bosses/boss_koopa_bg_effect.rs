//! `daBossKoopaBGEffect_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec8065bc80Current};
use crate::game::layouts::{DActorState, DBaseActor, DaBossKoopaBGEffect};
use crate::game::bases::*;


/// Loads one of the three `FrontBlack` wall models selected by the low nibble
/// of the actor flags at `+0x4`.
///
/// # Original
/// `FUN_8065B660`, `0x8065B660`, 368 bytes,
/// `work/ghidra/rel-d_basesNP/export/8065b660_FUN_8065b660.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Variant 0 loads `FrontBlack_small`, variant 1 loads `FrontBlack`, variant 2
/// loads `backWall`; all write `+0x3EC` and the model `+0x3F0`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - the three branches and their strings are explicit.
pub unsafe fn load_front_black_model_8065b660(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaBossKoopaBGEffect::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let variant = platform::read_u32(actor + 4) & 0xF;
    if variant == 0 {
        // unknown: 0x800DF180 is the main.dol BRRES loader.
        let resource = abi_call3!(
            0x800D_F180,
            platform::read_u32(0x8042_A038) + 4,
            crate::platform::rel(0x807E_6C30u32),
            crate::platform::rel(0x807E_6C14u32)
        );
        DaBossKoopaBGEffect::at(actor).set_res_file(resource);
        let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + DaBossKoopaBGEffect::OFFSET_RES_FILE, crate::platform::rel(0x807E_6C30u32)); 1]);
        abi_call6!(
            0x8016_A3A0,
            actor + DaBossKoopaBGEffect::OFFSET_MODEL,
            binding.as_mut_ptr() as u32,
            actor + DaBossKoopaBGEffect::OFFSET_ALLOCATOR,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, actor + DaBossKoopaBGEffect::OFFSET_MODEL);
    } else if variant == 1 {
        let resource = abi_call3!(
            0x800D_F180,
            platform::read_u32(0x8042_A038) + 4,
            crate::platform::rel(0x807E_6C5Cu32),
            crate::platform::rel(0x807E_6C44u32)
        );
        DaBossKoopaBGEffect::at(actor).set_res_file(resource);
        let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + DaBossKoopaBGEffect::OFFSET_RES_FILE, crate::platform::rel(0x807E_6C5Cu32)); 1]);
        abi_call6!(
            0x8016_A3A0,
            actor + DaBossKoopaBGEffect::OFFSET_MODEL,
            binding.as_mut_ptr() as u32,
            actor + DaBossKoopaBGEffect::OFFSET_ALLOCATOR,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, actor + DaBossKoopaBGEffect::OFFSET_MODEL);
    } else if variant == 2 {
        let resource = abi_call3!(
            0x800D_F180,
            platform::read_u32(0x8042_A038) + 4,
            crate::platform::rel(0x807E_6C7Cu32),
            crate::platform::rel(0x807E_6C68u32)
        );
        DaBossKoopaBGEffect::at(actor).set_res_file(resource);
        let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + DaBossKoopaBGEffect::OFFSET_RES_FILE, crate::platform::rel(0x807E_6C7Cu32)); 1]);
        abi_call6!(
            0x8016_A3A0,
            actor + DaBossKoopaBGEffect::OFFSET_MODEL,
            binding.as_mut_ptr() as u32,
            actor + DaBossKoopaBGEffect::OFFSET_ALLOCATOR,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, actor + DaBossKoopaBGEffect::OFFSET_MODEL);
    }
    abi_call1!(0x8006_90E0, actor + DaBossKoopaBGEffect::OFFSET_ALLOCATOR);
}

/// Allocates `0x400` bytes and builds the class instance with its two
/// sub-objects.
///
/// # Original
/// - Ghidra: `FUN_8065b520` at `0x8065B520` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b520_FUN_8065b520.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates heap memory, runs `0x80066FC0`, writes the class vtable
/// `0x807E6C88` at `+0x60`, builds the interface at `+0x3D0`, clears `+0x3EC`
/// and constructs the transform at `+0x3F0`.
///
/// # Safety
/// The allocator and both sub-object constructors must be initialised.
///
/// # Confidence
/// high - the size, vtable and every call argument are explicit; the body is the
/// same pattern as [`da_remo_door_c_class_init`], and only the class name is `// unknown:`.
pub unsafe fn da_boss_koopa_bg_effect_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x400) as usize;
    if object != 0 {
        // observed: `func_0x80066fc0()` prints no argument; the sibling
        // constructors pass the new object as `this`.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DaBossKoopaBGEffect::OFFSET_VPTR, crate::platform::rel(0x807E_6C88));
        abi_call1!(0x8006_9020, object + DaBossKoopaBGEffect::OFFSET_ALLOCATOR);
        DaBossKoopaBGEffect::at(object).set_res_file(0);
        abi_call1!(0x8016_A2F0, object + DaBossKoopaBGEffect::OFFSET_MODEL);
    }
    object
}

/// Returns the constant analysis address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_8065b590` at `0x8065B590` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b590_FUN_8065b590.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`, the same registration pointer returned by [`return_data_80377a04_80656f50`].
///
/// # Side effects
/// None.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - the body is the literal `return 0x80377a04`.
pub unsafe fn return_data_80377a04_8065b590() -> u32 {
    0x8037_7A04
}

/// Notifies the `+0x394` interface, then rewrites the model transform.
///
/// # Original
/// - Ghidra: `FUN_8065b7d0` at `0x8065B7D0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b7d0_FUN_8065b7d0.c`
///
/// # Arguments
/// * `actor` - live actor; interface at `+0x394`, transform data at `+0x7C`.
///
/// # Returns
/// `1` in `r3`, the C's `return 1`.
///
/// # Side effects
/// One virtual call and the whole [`rebuild_model_transform_8065b820`] transform rewrite.
///
/// # Safety
/// `actor` must be live with both sub-objects constructed.
///
/// # Confidence
/// high - the call order and the constant return are literal.
pub unsafe fn notify_interface_and_rebuild_8065b7d0(actor: usize) -> u32 {
    vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);
    platform::in_frame(crate::platform::rel(0x8065_B820u32), || rebuild_model_transform_8065b820(actor));
    1
}

/// Rebuilds the model transform from the actor position and three `s16` angles.
///
/// # Original
/// - Ghidra: `FUN_8065b820` at `0x8065B820` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b820_FUN_8065b820.c`
///
/// # Arguments
/// * `actor` - live actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, model holder `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016A130` with the `0x807C8AD0` scale, `0x80064AF0` to adjust the
/// angle triple, `0x801C0BD0` to build the matrix at `+0x7C`, and `0x8016A170`
/// to apply it to the holder at `+0x3F0`.
///
/// # Safety
/// `actor` must be live and the holder at `+0x3F0` constructed.
///
/// # Confidence
/// high - every offset, constant and call is explicit; the float arguments are
/// single precision even though the C prints `(double)`.
pub unsafe fn rebuild_model_transform_8065b820(actor: usize) {
    // observed: the scale is a single float broadcast to f1/f2/f3.
    let scale = platform::read_f32(crate::platform::rel(0x807C_8AD0));
    call_f32x3_u32(0x8016_A130, scale, scale, scale, (actor + DaBossKoopaBGEffect::OFFSET_MODEL) as u32);

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (DBaseActor::at(actor).angle().x() as u16),
        (DBaseActor::at(actor).angle().y() as u16),
        (DBaseActor::at(actor).angle().z() as u16),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + DaBossKoopaBGEffect::OFFSET_MODEL, actor + DBaseActor::OFFSET_MATRIX);
}

/// Dispels the `+0x3F0` sub-object through slot `+0x14` and reports success.
///
/// # Original
/// - Ghidra: `FUN_8065b8c0` at `0x8065B8C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065b8c0_FUN_8065b8c0.c`
///
/// # Arguments
/// * `actor` - live actor whose `+0x3F0` word is the sub-object vtable pointer.
///
/// # Returns
/// `1` in `r3`, the C's `return 1`.
///
/// # Side effects
/// One virtual call with `this = actor + 0x3F0`.
///
/// # Safety
/// `+0x3F0` must hold a valid vtable whose `+0x14` slot is callable.
///
/// # Confidence
/// high - the slot, the receiver and the constant return are literal.
pub unsafe fn call_member_model_slot_14_8065b8c0(actor: usize) -> u32 {
    vmethod0(actor + DaBossKoopaBGEffect::OFFSET_MODEL, 0x14);
    1
}

/// Releases one heap object through the two-step base destructor.
///
/// # Original
/// - Ghidra: `FUN_8065bb40` at `0x8065BB40` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065bb40_FUN_8065bb40.c`
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `free` - positive when the storage must also be released.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// `0x8015F800(object, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live `+0x30`-chain node.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn release_heap_object_8065bb40(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Walks the `+0x30` child chain until a child's class slot `+0x0C` reports
/// non-zero, returning the parent of that child.
///
/// # Original
/// - Ghidra: `FUN_8065bc80` at `0x8065BC80` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065bc80_FUN_8065bc80.c`
///
/// # Arguments
/// * `object` - first chain node; every node stores the next one at `+0x30`.
///
/// # Returns
/// The node whose child answered non-zero.
///
/// # Side effects
/// One virtual call per visited node; no writes.
///
/// # Safety
/// Every visited `+0x30` pointer must address a live object with a vtable.
///
/// # Confidence
/// medium - identical to [`find_ancestor_with_child_8065b320`] and folded into a loop for the same
/// reason; the probe slot and offset are literal.
pub unsafe fn follow_links_until_slot_c_8065bc80(object: usize) -> usize {
    let mut current = object;
    loop {
        let child = Rec8065bc80Current::at(current).unk_30() as usize;
        if vmethod0(child, 0x0C) != 0 {
            return current;
        }
        current = Rec8065bc80Current::at(current).unk_30() as usize;
    }
}

/// Compares the part of `name` after its first colon with the object's own
/// class name after its first colon.
///
/// # Original
/// - Ghidra: `FUN_8065bd60` at `0x8065BD60` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065bd60_FUN_8065bd60.c`
///
/// # Arguments
/// * `object` - object; class slot `+0x20` returns its name string.
/// * `name` - candidate name string.
///
/// # Returns
/// `true` when both colon-trimmed strings are equal.
///
/// # Side effects
/// One virtual call, two `0x802E1C40` scans and one `0x802E1AB4` compare.
///
/// # Safety
/// Both strings must be readable NUL-terminated C strings.
///
/// # Confidence
/// medium - byte-for-byte the same body as [`compare_name_suffix_8065b400`]; the helper roles are
/// `// inferred:` from their argument shapes.
pub unsafe fn compare_name_suffix_8065bd60(object: usize, name: usize) -> bool {
    let mut wanted = name;
    let colon = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if colon != 0 {
        wanted = colon + 1;
    }

    let own = vmethod0(object, 0x20) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_colon + 1, wanted) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8065be20` at `0x8065BE20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065be20_FUN_8065be20.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8065be20` at `0x8065BE20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065be20_FUN_8065be20.c`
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
pub unsafe fn call_interface_slot_18_8065be20(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8065be50` at `0x8065BE50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065be50_FUN_8065be50.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8065be50` at `0x8065BE50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065be50_FUN_8065be50.c`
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
pub unsafe fn call_interface_slot_24_8065be50(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
