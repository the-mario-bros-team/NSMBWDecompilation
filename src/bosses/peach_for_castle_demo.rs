//! `daPeachForCastleDemo_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80723a30Object, RecResultOf80162d50PeachForCastleDemo};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActor, DBaseActor, DaPeachForCastleDemo};
use crate::game::bases::*;


/// Constructs the Peach ship in place.
///
/// # Original
/// - Ghidra: `FUN_80722970` at `0x80722970` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722970_FUN_80722970.c`
///
/// # Arguments
/// * `actor` - writable `0x5D0`-byte actor block.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Runs the actor base constructor, installs class vtable `0x8080A720`, opens
/// the resource accessor at `+0x524`, clears `+0x540`, builds the model at
/// `+0x544`, and gives the clip holder at `+0x584` the model vtable
/// `0x807E3E98`.
///
/// # Safety
/// `actor` must be a live, writable block; the base constructor
/// `0x80094E80` must be ready.
///
/// # Confidence
/// high - every store and both callees are literal; `// observed:` the export
/// drops the `this` argument of `0x80094E80`.
pub unsafe fn da_peach_for_castle_demo_da_peach_for_castle_demo_c(actor: usize) -> usize {
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DaPeachForCastleDemo::OFFSET_VPTR, crate::platform::rel(0x8080_A720));
    abi_call1!(0x8006_9020, actor + DaPeachForCastleDemo::OFFSET_ALLOCATOR);
    DaPeachForCastleDemo::at(actor).set_res_file(0);
    abi_call1!(0x8016_9CD0, actor + DaPeachForCastleDemo::OFFSET_MODEL);
    abi_call1!(0x8016_8D10, actor + DaPeachForCastleDemo::OFFSET_CHR_ANIM);
    DaPeachForCastleDemo::at(actor).set_chr_anim(crate::platform::rel(0x807E_3E98));
    actor
}

/// Loads `g3d/peach.brres`, binds the `peach` pane and starts `ship_wait`.
///
/// # Original
/// - Ghidra: `FUN_80722B00` at `0x80722B00` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722b00_FUN_80722b00.c`
///
/// # Arguments
/// * `actor` - Peach ship from [`da_peach_for_castle_demo_da_peach_for_castle_demo_c`]; accessor `+0x524`, resource
///   `+0x540`, model `+0x544`, clip holder `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor, loads the BRRES, binds the `peach` pane at priority
/// `299`, creates the `ship_wait` clip against the model, and closes the
/// accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the two names, the priority and all five calls are explicit.
pub unsafe fn load_peach_model_80722b00(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaPeachForCastleDemo::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_A6D8u32),
        crate::platform::rel(0x8080_A6C8u32)
    );
    DaPeachForCastleDemo::at(actor).set_res_file(resource);

    let pane = abi_call2!(0x8023_9E30, actor + DaPeachForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A6D8u32));
    let mut pane_slot = crate::platform::GuestLocal::new( [pane]);
    abi_call6!(
        0x8016_9D90,
        actor + DaPeachForCastleDemo::OFFSET_MODEL,
        pane_slot.as_mut_ptr() as u32,
        actor + DaPeachForCastleDemo::OFFSET_ALLOCATOR,
        299,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + DaPeachForCastleDemo::OFFSET_MODEL);

    let clip = abi_call2!(0x8023_A0B0, actor + DaPeachForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A6E0u32));
    let mut clip_model = crate::platform::GuestLocal::new( [pane]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_50D0,
        actor + DaPeachForCastleDemo::OFFSET_CHR_ANIM,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + DaPeachForCastleDemo::OFFSET_ALLOCATOR,
        0
    );
    abi_call1!(0x8006_90E0, actor + DaPeachForCastleDemo::OFFSET_ALLOCATOR);
}

/// Copies the transform of the object returned by `0x80162D50(0x1B, 0)` into
/// the ship's `+0x7C`..`+0xA8`.
///
/// # Original
/// - Ghidra: `FUN_80722DE0` at `0x80722DE0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722de0_FUN_80722de0.c`
///
/// # Arguments
/// * `actor` - Peach ship; the twelve copied words land in `+0x7C..+0xA8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up `0x80162D50(0x1B, 0)`; when it returns an object, calls
/// `0x806BFDF0` and copies twelve words from that object's `+0x8E0` block.
/// Sets the attached flag at `+0x5C8` to 1 on success and 0 when the lookup is
/// empty.
///
/// # Safety
/// `actor` must be live; the `0x80162D50` manager and `0x806BFDF0` must be
/// ready.
///
/// # Confidence
/// medium - the copy and the flag are literal, but `0x80162D50` and
/// `0x806BFDF0` are unprototyped and their roles are `// unknown:`.
pub unsafe fn copy_matrix_from_actor_1b_80722de0(actor: usize) {
    let player = abi_call2!(0x8016_2D50, 0x1B, 0) as usize;
    if player == 0 {
        DaPeachForCastleDemo::at(actor).set_unk_5c8(0);
        return;
    }

    // observed: the export prints `0x806BFDF0()` with no arguments, but r3
    // still holds the player at 0x80722E10.
    platform::call1(crate::platform::rel(0x806B_FDF0), player as u32);
    let mut offset = 0;
    while offset < 12 {
        platform::write_u32(
            actor + DBaseActor::OFFSET_MATRIX + offset * 4,
            platform::read_u32(player + RecResultOf80162d50PeachForCastleDemo::OFFSET_UNK_8E0 + offset * 4),
        );
        offset += 1;
    }
    DaPeachForCastleDemo::at(actor).set_unk_5c8(1);
}

/// Scales the ship's facing speed by the per-slot signed byte.
///
/// # Original
/// - Ghidra: `FUN_80722EA0` at `0x80722EA0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722ea0_FUN_80722ea0.c`
///
/// # Arguments
/// * `actor` - Peach ship; `+0x60` class vtable and `+0x348` slot byte.
///
/// # Returns
/// Virtual slot `+0x2BC`'s `s16` result multiplied by the signed byte at
/// `0x8042C1A0[slot]`, truncated back to `s16`.
///
/// # Side effects
/// One virtual call; no memory writes.
///
/// # Safety
/// `actor` must be live and slot `+0x2BC` must return an `s16`.
///
/// # Confidence
/// high - the slot, the table and the truncation are literal.
pub unsafe fn scale_value_by_facing_80722ea0(actor: usize) -> i32 {
    let method = actor_method(actor, 0x2BC);
    let function = crate::platform::guest_fn!(method, fn(u32) -> i16);
    let speed = function(actor as u32) as i32;
    let scale = platform::read_u8(0x8042_C1A0 + DActor::at(actor).facing() as usize) as i8
        as i32;
    (scale * speed) as i16 as i32
}

/// Stores the facing byte and starts the `ship_helpme2` clip.
///
/// # Original
/// - Ghidra: `FUN_80723360` at `0x80723360` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80723360_FUN_80723360.c`
///
/// # Arguments
/// * `actor` - Peach ship; model `+0x544`, resource `+0x540`, clip holder
///   `+0x584`, facing byte `+0x348`, state word `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80096240(actor, actor + 0xAC)`'s byte to `+0x348`, binds the
/// `ship_helpme2` clip, starts it, and sets `+0x360 = 1`.
///
/// # Safety
/// `actor` must be live and the model/clip objects valid.
///
/// # Confidence
/// high - the clip name and the four calls are explicit.
pub unsafe fn da_peach_for_castle_demo_initialize_state_demo_help_me(actor: usize) {
    let facing = abi_call2!(0x8009_6240, actor, actor + DBaseActor::OFFSET_POS) as u8;
    DActor::at(actor).set_facing(facing);

    let clip = abi_call2!(0x8023_A0B0, actor + DaPeachForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x8080_A70Cu32));
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        actor + DaPeachForCastleDemo::OFFSET_CHR_ANIM,
        actor + DaPeachForCastleDemo::OFFSET_MODEL,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D178)),
        (actor + DaPeachForCastleDemo::OFFSET_MODEL) as u32,
        (actor + DaPeachForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_D16C)),
        (actor + DaPeachForCastleDemo::OFFSET_CHR_ANIM) as u32,
    );
    DActor::at(actor).set_action_state(1);
}


// ---------------------------------------------------------------------------
// Wave 125: `0x8072` bucket, Peach ship / daPowBlock_c / fire-cannon tails
// (0x80722900..0x8072D8F0)
// ---------------------------------------------------------------------------

/// Allocates and constructs the `0x5D0`-byte Peach ship actor.
///
/// # Original
/// - Ghidra: `FUN_80722900` at `0x80722900` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722900_FUN_80722900.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates 1,488 bytes through `0x801628C0` and runs [`da_peach_for_castle_demo_da_peach_for_castle_demo_c`] when
/// the allocation succeeded.
///
/// # Safety
/// The heap must be initialised; `0x801628C0` is the main.dol operator-new
/// helper used by every constructor in this file.
///
/// # Confidence
/// high - the size, the null guard and the constructor call are literal.
pub unsafe fn da_peach_for_castle_demo_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5D0) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of the local constructor.
        platform::in_frame(crate::platform::rel(0x8072_2970u32), || da_peach_for_castle_demo_da_peach_for_castle_demo_c(actor));
    }
    actor
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80722930` at `0x80722930` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722930_FUN_80722930.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80722930() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80722940` at `0x80722940` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722940_FUN_80722940.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80722940() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80722950` at `0x80722950` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722950_FUN_80722950.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80722950() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80722960` at `0x80722960` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722960_FUN_80722960.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_80722960() -> u32 {
    0x8037_7A04
}

/// Destroys a `game::bases` object and optionally frees it.
///
/// Third copy of the registered-destructor body, again with the duplicated
/// `beq` guard at `0x80723914`. Behaviour matches [`destroy_bases_object_80722560`].
///
/// # Original
/// - Ghidra: `FUN_807238f0` at `0x807238F0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807238f0_FUN_807238f0.c`
///
/// # Arguments
/// * `this` - object being destroyed, or null.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - the stores, both guards and both `bl` targets are explicit; the shape
/// is byte-identical to `0x807225C0` apart from the branch displacements.
pub unsafe fn destroy_bases_object_807238f0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Compares two `"Class:Name"` names after trimming both at the first `:`.
///
/// # Original
/// - Ghidra: `FUN_80723b10` at `0x80723B10` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80723b10_FUN_80723b10.c`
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
pub unsafe fn compare_object_name_80723b10(object: usize, name: usize) -> bool {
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

/// Walks the `+0x30` child chain until a child answers vtable slot `+0xC`.
///
/// Per-class copy of [`peach_castle_block_walk_child_chain`]; the byte stream at `0x80723A30` is
/// identical to it, so the body is the same walk with a self-recursive tail.
///
/// # Original
/// - Ghidra: `FUN_80723a30` at `0x8072_3A30` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80723a30_FUN_80723a30.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain.
///
/// # Returns
/// The parent of the child that answered non-zero, else the walk's tail.
///
/// # Side effects
/// One virtual call per visited child.
///
/// # Safety
/// Every node must carry a vtable at `+0x00` and the chain must terminate.
///
/// # Confidence
/// high - the 224 raw bytes are identical to `0x807203D0`, and the `bl` at
/// `0x80723AE8` is self-relative to `0x80723A30`.
pub unsafe fn find_chain_node_80723a30(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = Rec80723a30Object::at(object).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        object = Rec80723a30Object::at(object).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x8072_3A30u32), || find_chain_node_80723a30(object))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80723bd0` at `0x80723BD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80723bd0_FUN_80723bd0.c`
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
/// - Ghidra: `FUN_80723bd0` at `0x80723BD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80723bd0_FUN_80723bd0.c`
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
pub unsafe fn call_interface_slot_18_80723bd0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80723c00` at `0x80723C00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80723c00_FUN_80723c00.c`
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
/// - Ghidra: `FUN_80723c00` at `0x80723C00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80723c00_FUN_80723c00.c`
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
pub unsafe fn call_interface_slot_24_80723c00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
