//! `daTopBGForCastleLudwig_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80742ec0Interface, Rec807433a0Node};
use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActorMultiState, DBaseActor, DaTopBGForCastleLudwig};
use crate::game::bases::*;


/// Constructs the `0xAA0`-byte `W7_shiroboss_bg` object in place.
///
/// Installs vtable `0x8080FF80` at `+0x60`, starts the accessor at `+0x524`,
/// the model at `+0x544`, a four-element `0x5C`-stride controller array at
/// `+0x584` and a four-element `0xE4`-stride array at `+0x6F4`.
///
/// # Original
/// - Ghidra: `FUN_807429C0` at `0x807429C0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807429c0_FUN_807429c0.c`
///
/// # Arguments
/// - `actor`: zeroed object of at least `0xAA0` bytes.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls the base constructor `0x80094E80` (its `this` is dropped by Ghidra),
/// `0x80069020`, `0x80169CD0` and twice `0x802DC9A0`.
///
/// # Safety
/// `actor` must be a zeroed object of at least `0xAA0` bytes.
///
/// # Confidence
/// high - vtable, offsets and both array descriptors are literal;
/// `0x802DC9A0` is `// inferred:` to be the Metrowerks `__construct_array`
/// helper from its `(ptr, ctor, dtor, size, count)` shape, the same reading
/// already used by [`construct_castle_ludwig_background_806f52b0`].
pub unsafe fn da_top_bg_for_castle_ludwig_da_top_bg_for_castle_ludwig_c(actor: usize) -> usize {
    platform::call1(0x8009_4E80, actor as u32);
    platform::write_u32(actor + DaTopBGForCastleLudwig::OFFSET_VPTR, crate::platform::rel(0x8080_FF80));
    abi_call1!(0x8006_9020, actor + DaTopBGForCastleLudwig::OFFSET_ALLOCATOR);
    DaTopBGForCastleLudwig::at(actor).set_res_file(0);
    abi_call1!(0x8016_9CD0, actor + DaTopBGForCastleLudwig::OFFSET_MODEL);
    abi_call5!(
        0x802D_C9A0,
        actor + DaTopBGForCastleLudwig::OFFSET_UNK_584,
        0x800D_B450,
        crate::platform::rel(0x8069_48F0u32),
        0x5C,
        4
    );
    abi_call5!(
        0x802D_C9A0,
        actor + DaTopBGForCastleLudwig::OFFSET_UNK_6F4,
        0x8007_F7A0,
        0x8007_F810,
        0xE4,
        4
    );
    actor
}


/// Allocates and constructs the `0xAA0`-byte `W7_shiroboss_bg` object.
///
/// # Original
/// - Ghidra: `FUN_80742980` at `0x80742980` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742980_FUN_80742980.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the C discards the allocation result after constructing it.
///
/// # Side effects
/// Allocates `0xAA0` bytes and runs [`da_top_bg_for_castle_ludwig_da_top_bg_for_castle_ludwig_c`] on success.
///
/// # Safety
/// The heap and [`da_top_bg_for_castle_ludwig_da_top_bg_for_castle_ludwig_c`]'s dependencies must be ready.
///
/// # Confidence
/// high - the size, the null test and the constructor call are literal (the
/// constructor's argument is dropped by Ghidra and is the new object).
pub unsafe fn da_top_bg_for_castle_ludwig_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0xAA0) as usize;
    if object != 0 {
        platform::in_frame(crate::platform::rel(0x8074_29C0u32), || da_top_bg_for_castle_ludwig_da_top_bg_for_castle_ludwig_c(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Returns the static class record `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_807429B0` at `0x807429B0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807429b0_FUN_807429b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The main.dol address `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// medium - the constant is literal and matches [`return_data_80377a04_806f52a0`]; the record's
/// role is `// unknown:`.
pub unsafe fn return_data_80377a04_807429b0() -> u32 {
    0x8037_7A04
}

/// Loads `g3d/W7_shiroboss_bg_U.brres` and binds its pane.
///
/// # Original
/// - Ghidra: `FUN_80742B90` at `0x80742B90` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742b90_FUN_80742b90.c`
///
/// # Arguments
/// - `actor`: owner built by [`da_top_bg_for_castle_ludwig_da_top_bg_for_castle_ludwig_c`]; accessor `+0x524`, resource
///   `+0x540`, model `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor at priority `0x20`, loads the BRRES, resolves the
/// `W7_shiroboss_bg_U` pane, finalises the model and closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings, the accessor global and every call argument are
/// literal.
pub unsafe fn load_bg_model_80742b90(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaTopBGForCastleLudwig::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader; its first argument is
    // the resource manager at 0x8042A038 + 4.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_FF68u32),
        crate::platform::rel(0x8080_FF4Cu32)
    );
    DaTopBGForCastleLudwig::at(actor).set_res_file(resource);

    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + DaTopBGForCastleLudwig::OFFSET_RES_FILE, crate::platform::rel(0x8080_FF68u32))]);
    abi_call6!(
        0x8016_9D90,
        actor + DaTopBGForCastleLudwig::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaTopBGForCastleLudwig::OFFSET_ALLOCATOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BE0, actor + DaTopBGForCastleLudwig::OFFSET_MODEL);
    abi_call1!(0x8006_90E0, actor + DaTopBGForCastleLudwig::OFFSET_ALLOCATOR);
}

/// Releases both inline arrays and the sub-object of the object.
///
/// # Original
/// - Ghidra: `FUN_80742EC0` at `0x80742EC0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742ec0_FUN_80742ec0.c`
///
/// # Arguments
/// - `actor`: `W7_shiroboss_bg` object; interface `+0x394`, vtable `+0x60`,
///   controller array `+0x584` (0x5C stride), model array `+0x6F4` (0xE4
///   stride).
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Three virtual calls plus four `0x8007FDA0` releases.
///
/// # Safety
/// `actor` must be live and both arrays constructed.
///
/// # Confidence
/// high - the two vtable slots, both loop bounds and strides, and the constant
/// return are literal.
pub unsafe fn update_state_and_bg_collisions_80742ec0(actor: usize) -> u32 {
    let interface = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR) as usize;
    let release = Rec80742ec0Interface::at(interface).unk_10() as usize;
    abi_call1!(release, actor + DActorMultiState::OFFSET_STATE_MGR);

    let stop = actor_method(actor, 0x294);
    abi_call1!(stop, actor);

    let mut part = actor + DaTopBGForCastleLudwig::OFFSET_UNK_584;
    for _ in 0..4 {
        let method = object_method(part, 0xC);
        abi_call1!(method, part);
        part += 0x5C;
    }

    let mut record = actor + DaTopBGForCastleLudwig::OFFSET_UNK_6F4;
    for _ in 0..4 {
        abi_call1!(0x8007_FDA0, record);
        record += 0xE4;
    }
    1
}

/// Writes the object's world transform into the `+0x544` model.
///
/// # Original
/// - Ghidra: `FUN_80742F70` at `0x80742F70` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742f70_FUN_80742f70.c`
///
/// # Arguments
/// - `actor`: `W7_shiroboss_bg` object; position `+0xAC..+0xB4`, matrix
///   `+0x7C`, scale `+0xDC`, model `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix and pushes it into the model.
///
/// # Safety
/// `actor` must be live and its model constructed.
///
/// # Confidence
/// high - the three float reads and the three calls are literal.
pub unsafe fn write_world_transform_80742f70(actor: usize) {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + DaTopBGForCastleLudwig::OFFSET_MODEL, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaTopBGForCastleLudwig::OFFSET_MODEL, actor + DBaseActor::OFFSET_SCALE);
}

/// Destroys the second owner and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80743260` at `0x80743260` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743260_FUN_80743260.c`
///
/// # Arguments
/// - `owner`: object to tear down, or `0`.
/// - `free`: when greater than zero the storage is released too.
///
/// # Returns
/// `owner`, as the C does.
///
/// # Side effects
/// `0x8015F800(owner, 0)` and, for `free > 0`, `0x802B9280(owner)`.
///
/// # Safety
/// `owner` must be live or `0`; `free` must match the allocation state.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`destruct_and_free_when_flagged_80742800`].
pub unsafe fn destroy_owner_80743260(owner: usize, free: i32) -> usize {
    if owner != 0 {
        abi_call2!(0x8015_F800, owner, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, owner);
        }
    }
    owner
}

/// Compares two `"Class:Name"` names after trimming both at the first `:`.
///
/// # Original
/// - Ghidra: `FUN_80743480` at `0x80743480` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80743480_FUN_80743480.c`
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - `"Class:Name"` string; only the part after `:` is compared.
///
/// # Returns
/// `true` when both trimmed names compare equal through `0x802E1AB4`.
///
/// # Side effects
/// One virtual `+0x20` call, two `0x802E1C40` scans and one `0x802E1AB4`
/// compare.
///
/// # Safety
/// Both strings must be NUL-terminated and `object` must expose a readable
/// vtable slot `+0x20`.
///
/// # Confidence
/// high - clone of [`compare_object_name_807227e0`]; the raw words differ only in the relative
/// `bl` displacements to the same three helpers.
pub unsafe fn compare_object_name_80743480(object: usize, name: usize) -> bool {
    let separator = abi_call2!(0x802E_1C40, name, 0x3A);
    let tail = if separator != 0 {
        (separator as usize) + 1
    } else {
        name
    };

    let object_name = vmethod0(object, 0x20);
    let object_separator = abi_call2!(0x802E_1C40, object_name, 0x3A);
    // observed: unconditional `addi ...,1` after the second scan.
    let object_tail = (object_separator as usize) + 1;

    abi_call2!(0x802E_1AB4, object_tail, tail) == 0
}

/// Successively descends a `+0x30` chain while the child predicate is false.
///
/// Each level tests virtual slot `+0xC` on `*(node + 0x30)`. Five levels are
/// unrolled: the first level whose child's slot `+0xC` returns non-zero is the
/// answer, otherwise the walk moves down to that child. After five levels the
/// function recurses on the next child.
///
/// # Original
/// - Ghidra: `FUN_807433a0` at `0x807433A0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807433a0_FUN_807433a0.c`
///
/// # Arguments
/// * `this` - head of the `+0x30` chain; each chain word is an object whose
///   first word is its vtable.
///
/// # Returns
/// The last node whose successor's slot `+0xC` returned zero, or the result of
/// the recursive call once five levels were consumed.
///
/// # Side effects
/// Only the five (or more, recursively) predicate calls.
///
/// # Safety
/// Every node on the `+0x30` chain must be a live object with a valid vtable.
///
/// # Confidence
/// high - the five unrolled `lwz r3,0x30; lwz r12,0x0; lwz r12,0xc; bctrl`
/// blocks and the tail recursion on `*(r31 + 0x30)` are literal.
pub unsafe fn find_chain_node_807433a0(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let child = Rec807433a0Node::at(node).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return node;
        }
        node = Rec807433a0Node::at(node).unk_30() as usize;
    }
    platform::in_frame(crate::platform::rel(0x8074_33A0u32), || find_chain_node_807433a0(node))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80743540` at `0x80743540` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743540_FUN_80743540.c`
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
/// - Ghidra: `FUN_80743540` at `0x80743540` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743540_FUN_80743540.c`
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
pub unsafe fn call_interface_slot_18_80743540(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80743570` at `0x80743570` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743570_FUN_80743570.c`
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
/// - Ghidra: `FUN_80743570` at `0x80743570` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80743570_FUN_80743570.c`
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
pub unsafe fn call_interface_slot_24_80743570(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
