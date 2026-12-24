//! `daPeachCastleBlock_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBaseActor, DaPeachCastleBlock, SPeachBlockScratchS};
use crate::game::bases::*;


/// Runs the four per-frame resets of the tall actor.
///
/// # Original
/// - Ghidra: `FUN_8071faa0` at `0x8071FAA0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071faa0_FUN_8071faa0.c`
///
/// # Arguments
/// * `this` - actor with the `+0x394`/`+0x73C` sub-objects and the `+0x534`
///   payload.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls the `+0x10` virtual of `this+0x394`, `0x8007FDA0(this+0x534)`,
/// `0x8071FB70(this)`, `0x800217B0(this)` and the `+0x14` virtual of
/// `this+0x73C`.
///
/// # Safety
/// `this` must be a live actor with both sub-objects.
///
/// # Confidence
/// high - all five call sites and their `r3` values are literal; the first
/// `0x8071FB70` target is still untranslated, so it is an `abi` call.
pub unsafe fn peach_castle_block_run_frame_resets(this: usize) -> u32 {
    vmethod0(this + DaPeachCastleBlock::OFFSET_UNK_394, 0x10);
    abi_call1!(0x8007_FDA0, this + DaPeachCastleBlock::OFFSET_UNK_534);
    abi_call1!(crate::platform::rel(0x8071_FB70), this);
    abi_call1!(0x8002_17B0, this);
    vmethod0(this + DaPeachCastleBlock::OFFSET_UNK_73C, 0x14);
    1
}

/// Tail-calls vtable slot `+0x14` on the `+0x6B8` sub-object.
///
/// # Original
/// - Ghidra: `FUN_8071fb10` at `0x8071FB10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071fb10_FUN_8071fb10.c`
///
/// # Arguments
/// * `this` - object with the interface at `+0x6B8`.
///
/// # Returns
/// The callee's return value; the export's `return 1` is the truncated tail
/// branch, not a literal store.
///
/// # Side effects
/// Whatever slot `+0x14` does.
///
/// # Safety
/// `+0x6B8` must be a live interface object.
///
/// # Confidence
/// high - `lwzu r12,0x6B8(r3)` then slot `+0x14` then `bctr`.
pub unsafe fn call_member_6b8_slot_14_8071fb10(this: usize) -> u32 {
    vmethod0(this + DaPeachCastleBlock::OFFSET_UNK_6B8, 0x14)
}

/// Runs the `+0x534` reset and reports success.
///
/// # Original
/// - Ghidra: `FUN_8071fb40` at `0x8071FB40` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071fb40_FUN_8071fb40.c`
///
/// # Arguments
/// * `this` - object with the `+0x534` sub-object.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x8007F950(this + 0x534)`.
///
/// # Safety
/// The `+0x534` object must be live.
///
/// # Confidence
/// high - one call and `li r3,1`.
pub unsafe fn peach_castle_block_reset_534(this: usize) -> u32 {
    abi_call1!(0x8007_F950, this + DaPeachCastleBlock::OFFSET_UNK_534);
    1
}

/// Rebuilds the `+0x7C` transform from the `+0xAC` position and three signed
/// `i16` angles, then attaches it to the `+0x6B8` interface.
///
/// # Original
/// - Ghidra: `FUN_8071fb70` at `0x8071FB70` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071fb70_FUN_8071fb70.c`
///
/// # Arguments
/// * `this` - object with position `+0xAC`, three `i16` angles
///   `+0x100..+0x104`, transform `+0x7C`, interface `+0x6B8`, alternate matrix
///   `+0xDC` and gate byte `+0x7A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064AF0` to build a vector, `0x801C0BD0` to write the transform,
/// `0x8016EDD0` to store the pitch, and when `+0x7A5` is clear the three
/// `0x8016A1xx` interface updates.
///
/// # Safety
/// The interface and transform storage must be live.
///
/// # Confidence
/// medium - all 51 words decode; the called vector/transform helpers are
/// identified by address only.
pub unsafe fn peach_castle_block_rebuild_transform(this: usize) {
    let base_actor = DBaseActor::at(this);
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 0x20]);
    let base = scratch.as_mut_ptr() as usize;
    SPeachBlockScratchS::at(base as usize).set_pos_x(base_actor.pos().x());
    SPeachBlockScratchS::at(base as usize).set_pos_y(base_actor.pos().y());
    SPeachBlockScratchS::at(base as usize).set_pos_z(base_actor.pos().z());
    SPeachBlockScratchS::at(base as usize).set_angle_x((base_actor.angle().x() as u16));
    SPeachBlockScratchS::at(base as usize).set_angle_y((base_actor.angle().y() as u16));
    SPeachBlockScratchS::at(base as usize).set_angle_z((base_actor.angle().z() as u16));
    abi_call3!(0x8006_4AF0, base + SPeachBlockScratchS::OFFSET_POS_X, base + SPeachBlockScratchS::OFFSET_ANGLE_X, 1);
    let x = SPeachBlockScratchS::at(base as usize).pos_x();
    // `fadds f2,f2,f0`: the constant is added, not multiplied.
    let y = platform::read_f32(crate::platform::rel(0x807C_D0CC)) + SPeachBlockScratchS::at(base as usize).pos_y();
    let z = SPeachBlockScratchS::at(base as usize).pos_z();
    call_f32x3_u32(0x801C_0BD0, x, y, z, (this + DBaseActor::OFFSET_MATRIX) as u32);
    SPeachBlockScratchS::at(base as usize).set_flags(SPeachBlockScratchS::at(base as usize).angle_y());
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, base + SPeachBlockScratchS::OFFSET_FLAGS);
    if DaPeachCastleBlock::at(this).unk_7a5() == 0 {
        abi_call2!(0x8016_A170, this + DaPeachCastleBlock::OFFSET_UNK_6B8, this + DBaseActor::OFFSET_MATRIX);
        abi_call2!(0x8016_A150, this + DaPeachCastleBlock::OFFSET_UNK_6B8, this + DBaseActor::OFFSET_SCALE);
        abi_call2!(0x8016_A1A0, this + DaPeachCastleBlock::OFFSET_UNK_6B8, 0);
    }
}

/// Loads `g3d/block_otehon.brres` and its single pane.
///
/// # Original
/// `FUN_8071FC40`, `0x8071FC40`, 332 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071fc40_FUN_8071fc40.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - otehon block object; accessor `+0x698`, resource `+0x6B4`,
///   model `+0x6B8`, magic `+0x738`, binding `+0x73C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds `block_otehon` with priority `0x23`, attaches the
/// magic pane, starts it at `0x807CD0D0` and `0x807CD0C0`, then releases the
/// accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn peach_castle_block_load_model(actor: usize) {
    let peach_castle_block = DaPeachCastleBlock::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaPeachCastleBlock::OFFSET_UNK_698,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_9B14u32),
        crate::platform::rel(0x8080_9AFCu32)
    );
    peach_castle_block.set_unk_6b4(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaPeachCastleBlock::OFFSET_UNK_6B4, crate::platform::rel(0x8080_9B14u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaPeachCastleBlock::OFFSET_UNK_6B8,
        model_binding.as_mut_ptr() as u32,
        actor + DaPeachCastleBlock::OFFSET_UNK_698,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + DaPeachCastleBlock::OFFSET_UNK_6B8);

    let magic = abi_call2!(0x8023_A270, actor + DaPeachCastleBlock::OFFSET_UNK_6B4, crate::platform::rel(0x8080_9B14u32));
    peach_castle_block.set_unk_738(magic);
    let mut magic_model = crate::platform::GuestLocal::new( [model]);
    let mut magic_source = crate::platform::GuestLocal::new( [magic]);
    abi_call6!(
        0x8016_7420,
        actor + DaPeachCastleBlock::OFFSET_UNK_73C,
        magic_model.as_mut_ptr() as u32,
        magic_source.as_mut_ptr() as u32,
        actor + DaPeachCastleBlock::OFFSET_UNK_698,
        0,
        1
    );
    let mut magic_slot = crate::platform::GuestLocal::new( [peach_castle_block.unk_738()]);
    abi_call5!(
        0x8016_7800,
        actor + DaPeachCastleBlock::OFFSET_UNK_73C,
        actor + DaPeachCastleBlock::OFFSET_UNK_6B8,
        magic_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaPeachCastleBlock::OFFSET_UNK_6B8, 0x18, (actor + DaPeachCastleBlock::OFFSET_UNK_73C) as u32);
    call_f32_u32x2(
        0x8016_7B20,
        platform::read_f32(crate::platform::rel(0x807C_D0D0)),
        (actor + DaPeachCastleBlock::OFFSET_UNK_73C) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_D0C0)),
        (actor + DaPeachCastleBlock::OFFSET_UNK_73C) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + DaPeachCastleBlock::OFFSET_UNK_698);
}


/// Registers the two `daPeachCastleBlock_c` states.
///
/// The `StateID_Wa...` descriptor at `0x80830144` uses vtable `0x80809EB4`,
/// destructor `0x80720290`, and receives a tenth word at `+0x30` from
/// `0x8071F940` (a constant getter returning `0x80377A04`). The `StateID_Hi...`
/// descriptor at `0x80830188` uses vtable `0x80809EE8` and destructor
/// `0x80720230`.
///
/// # Original
/// `FUN_80720050`, `0x80720050`, 476 bytes,
/// `work/ghidra/rel-d_basesNP/export/80720050_FUN_80720050.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8071F940`, builds two state-name objects and links them. The
/// `0x802DCD70`/`0x802DCDBC` save/restore thunk is omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - both state tables and the extra `+0x30` word are explicit.
pub unsafe fn da_peach_castle_block_register_states() {
    // observed: 0x8071F940 is a two-instruction constant getter returning
    // 0x80377A04; it is called to preserve the original call.
    let extra = call0_ret(crate::platform::rel(0x8071_F940));
    register_state_desc(
        crate::platform::rel(0x8083_0144),
        crate::platform::rel(0x8080_9E68),
        crate::platform::rel(0x8080_9EB4),
        crate::platform::rel(0x8080_9E20),
        crate::platform::rel(0x8072_0290),
        crate::platform::rel(0x8083_0138),
    );
    // observed: the C writes this tenth parameter word after the nine copied
    // parameters, at descriptor +0x30.
    platform::write_u32(crate::platform::rel(0x8083_0174), extra);
    register_state_desc(
        crate::platform::rel(0x8083_0188),
        crate::platform::rel(0x8080_9E8C),
        crate::platform::rel(0x8080_9EE8),
        crate::platform::rel(0x8080_9E44),
        crate::platform::rel(0x8072_0230),
        crate::platform::rel(0x8083_0178),
    );
}

// ---------------------------------------------------------------------------
// Wave 54: `0x8072` bucket, helper tail of the Peach-castle block family
// (0x80720230..0x80721020)
// ---------------------------------------------------------------------------

/// Releases a Peach-castle block-family object when the caller asks for it.
///
/// # Original
/// - Ghidra: `FUN_80720230` at `0x80720230` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720230_FUN_80720230.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `free` - positive when the storage should go back to the allocator.
///
/// # Returns
/// `this`, so a delete chain can keep using the handle.
///
/// # Side effects
/// `0x8015F800(this, 0)` runs the destructor chain; `0x802B9280(this)` frees the
/// block when `free > 0`. This is the same shape as [`da_peach_castle_block_state_destruct`], the state
/// cleanup registered beside it.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the null guard, both calls and the return value are literal.
pub unsafe fn peach_castle_block_release_object(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Destroys one registered `daPeachCastleBlock_c` state object.
///
/// # Original
/// `FUN_80720290`, `0x80720290`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/80720290_FUN_80720290.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn da_peach_castle_block_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Walks the `+0x30` child chain until a child answers vtable slot `+0xC`.
///
/// Five unrolled levels of `child = object->+0x30`, stopping when the child's
/// virtual `+0xC` returns non-zero and returning the *parent*, followed by a
/// self-recursive tail on the advanced node. Byte-identical to the translated
/// [`find_ancestor_with_child_806990b0`], [`follow_links_until_slot_c_80659260`] and [`find_chain_node_806535e0`] walks; the raw words of
/// `0x807203D0`, `0x80722700` and `0x80723A30` are identical, so this is one
/// routine duplicated per class.
///
/// # Original
/// - Ghidra: `FUN_807203d0` at `0x8072_03D0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807203d0_FUN_807203d0.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain; every node carries a vtable at
///   `+0x00`.
///
/// # Returns
/// The node whose child answered non-zero, or the last node when the recursive
/// remainder of the chain keeps answering zero.
///
/// # Side effects
/// One virtual call per visited child; no stores.
///
/// # Safety
/// Every node must be a live object with a vtable at `+0x00`, and the chain
/// must terminate.
///
/// # Confidence
/// high - every `bcctr` is preceded by `lwz r3,0x30(r31)` + `lwz r12,0(r3)` +
/// `lwz r12,0xc(r12)`, so the receiver and the slot are explicit, and the tail
/// `bl 0x807203d0` after the fifth level is the same unrolled walk as
/// [`find_ancestor_with_child_806990b0`].
pub unsafe fn peach_castle_block_walk_child_chain(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = DaPeachCastleBlock::at(object).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        object = child;
        level += 1;
    }
    crate::platform::in_frame(crate::platform::rel(0x8072_03D0u32), || peach_castle_block_walk_child_chain(object))
}

/// Compares the part of a name after its `:` separator with this object's own
/// class name.
///
/// The object's name comes from its virtual `+0x20` getter. Both names are
/// narrowed to the text after their first `:` (the given name only when a
/// separator exists) and compared with `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_807204b0` at `0x807204B0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807204b0_FUN_807204b0.c`
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` returns its class name.
/// * `name` - candidate name, optionally prefixed with `class:`.
///
/// # Returns
/// `true` when the two tails compare equal.
///
/// # Safety
/// `this` must be live with a valid `+0x20` slot; `name` must be a readable
/// C string. `observed:` the second separator lookup is not null-checked, so a
/// class name without `:` compares from `1` exactly as the binary does.
///
/// # Confidence
/// high - the `0x3A` separator, both lookups and the equality test are literal;
/// the helper identities (`strchr`/`strcmp`) are the same ones used by the
/// sibling `compare_name_suffix_80700ed0`.
pub unsafe fn peach_castle_block_compare_name_suffix(this: usize, name: usize) -> bool {
    let mut wanted = name;
    let separator = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if separator != 0 {
        wanted = separator + 1;
    }

    let own = vmethod0(this, 0x20) as usize;
    let own_separator = abi_call2!(0x802E_1C40, own, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, (own_separator + 1) as u32, wanted as u32) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80720570` at `0x80720570` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720570_FUN_80720570.c`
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
/// - Ghidra: `FUN_80720570` at `0x80720570` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720570_FUN_80720570.c`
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
pub unsafe fn call_interface_slot_18_80720570(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807205a0` at `0x807205A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807205a0_FUN_807205a0.c`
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
/// - Ghidra: `FUN_807205a0` at `0x807205A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807205a0_FUN_807205a0.c`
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
pub unsafe fn call_interface_slot_24_807205a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_8071f940` at `0x8071F940` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f940_FUN_8071f940.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn peach_castle_block_get_shared_object() -> u32 {
    0x8037_7A04
}

/// State `Wait`, entry: does nothing.
///
/// # Original
/// - Address: `0x8071FF50` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_peach_castle_block_initialize_state_wait(_this: usize) {
}

/// State `Wait`, every frame: tail call of `0x8071FD90`.
///
/// # Original
/// - Address: `0x8071FF70` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_peach_castle_block_execute_state_wait(this: usize) {
    let _ = bump_peach_castle_block_8071fd90(this);
}

/// State `Wait`, leave: does nothing.
///
/// # Original
/// - Address: `0x8071FF60` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_peach_castle_block_finalize_state_wait(_this: usize) {
}

/// Handles a hit while the block waits: when the current state is the one at
/// `0x80830144` and `0x800212C0` reports a hit, hands the message for that side
/// to virtual `+0xD4`, records the bump in `+0x68A`/`+0x689` and calls
/// `0x807209B0` on the object at `0x808301F8`. Returns 1 for a hit, 0 otherwise.
///
/// # Original
/// - Address: `0x8071FD90` (`d_basesNP`), 308 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn bump_peach_castle_block_8071fd90(this: usize) -> u32 {
    // The original also builds the position, moved by the constant at
    // `0x807CD0D4`, in a stack slot that nothing reads.
    let manager = this + 0x394;
    let get_state = crate::platform::read_u32(crate::platform::read_u32(manager) as usize + 0x28);
    let current = crate::platform::call1(get_state as usize, manager as u32);
    let is_same = crate::platform::read_u32(crate::platform::read_u32(current as usize) as usize + 0x14);
    if crate::platform::call2(is_same as usize, current, crate::platform::rel(0x8083_0144)) == 0 {
        return 0;
    }
    let mode = crate::platform::call1(0x8002_12C0, this as u32) & 0xFF;
    if mode == 0 {
        return 0;
    }
    if mode == 1 {
        crate::platform::call2(
            crate::platform::read_u32(crate::platform::read_u32(this + 0x60) as usize + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            0x8035_2A34,
        );
        crate::platform::write_u8(this + 0x68A, 2);
        crate::platform::write_u8(this + 0x689, 0);
    } else {
        crate::platform::call2(
            crate::platform::read_u32(crate::platform::read_u32(this + 0x60) as usize + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            0x8035_2A74,
        );
        crate::platform::write_u8(this + 0x68A, 1);
        crate::platform::write_u8(this + 0x689, 1);
    }
    let manager = crate::platform::read_u32(crate::platform::rel(0x8083_01F8));
    crate::platform::call1(crate::platform::rel(0x8072_09B0), manager);
    1
}
