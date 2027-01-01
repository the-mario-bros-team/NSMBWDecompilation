//! `dIggyWanKusari_c`: 19 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecDIggyWanKusariSourceActor};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DIggyWanKusari, DIggyWanKusariPiece};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B90C0
// ---------------------------------------------------------------------------

/// Initialises the node list owned by `this` and fills its four children.
///
/// The order is: the shared allocator setup `0x8016A960` (handle `-1`, heap
/// [`TILE_HEAP`], alignment `0x20`), the child builder `0x800B9300`, the
/// per-child fill `0x800B94C0`, then the matching allocator finish
/// `0x8016A9B0`.
///
/// # Original
/// - Ghidra: `FUN_800b90c0` at `0x800B90C0` (92 bytes)
/// - Extent: `stwu` prologue at `0x800B90C0` to the final `blr` at
///   `0x800B9118`, 92 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/main-gb/export/800b90c0_FUN_800b90c0.c`
/// - observed: `FUN_8016a960(param_1,0xffffffff,DAT_80377c48,0,0x20,0);`,
///   `FUN_800b9300(param_1);`, `FUN_800b94c0(param_1);`,
///   `FUN_8016a9b0(param_1);` and the `DAT_80377c48` global.
///
/// # Arguments
/// - `this`: owner object; the node count is at `+0x1C` and the head at `+0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the child nodes and writes the list head.
///
/// # Safety
/// `this` must be a live owner and the heap must be initialised.
///
/// # Confidence
/// medium - the four calls and the heap word are literal; the `0x800B9300`
/// builder takes a first argument the export does not print, recovered as
/// `this` (the same receiver as its two siblings).
pub unsafe fn d_iggy_wan_kusari_allocate(this: usize) {
    platform::call6(
        W71_ALLOC_INIT,
        this as u32,
        0xffff_ffff,
        read_u32(TILE_HEAP),
        0,
        0x20,
        0,
    );
    // inferred: `FUN_800b9300(param_1)` prints no argument, but it is the
    // owner every other member of this cluster receives.
    platform::call1(0x800B_9300, this as u32);
    crate::platform::call1(0x800B_94C0, this as u32);
    platform::call1(W71_ALLOC_FINISH, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800B9170
// ---------------------------------------------------------------------------

/// Runs `0x800BACD0` on every node of the `+0x88`-linked list.
///
/// The head is read once from `+0x20`, the count from `+0x1C`, and each
/// iteration follows the node's `+0x88` next pointer *after* the call.
///
/// # Original
/// - Ghidra: `FUN_800b9170` at `0x800B9170` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b9170_FUN_800b9170.c`
/// - observed: `iVar2 = *(int *)(param_1 + 0x20);`,
///   `iVar1 < *(int *)(param_1 + 0x1c)`, `FUN_800bacd0(iVar2);` and
///   `iVar2 = *(int *)(iVar2 + 0x88);`.
///
/// # Arguments
/// - `this`: list owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call per node.
///
/// # Safety
/// The chain must be terminated within `count` nodes.
///
/// # Confidence
/// high - the head, count and next offset are literal.
pub unsafe fn d_iggy_wan_kusari_calc_mdl(this: usize) {
    let count = DIggyWanKusari::at(this).node_count() as i32;
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    let mut index = 0i32;
    while index < count {
        platform::call1(0x800B_ACD0, node as u32);
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B91D0
// ---------------------------------------------------------------------------

/// Runs `0x800BADC0` on every node of the `+0x88`-linked list.
///
/// The exact twin of [`d_iggy_wan_kusari_calc_mdl`] with the second per-node handler.
///
/// # Original
/// - Ghidra: `FUN_800b91d0` at `0x800B91D0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b91d0_FUN_800b91d0.c`
/// - observed: the `+0x20`/`+0x1c` pair, `FUN_800badc0(iVar2);` and the
///   `+0x88` next load.
///
/// # Arguments
/// - `this`: list owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call per node.
///
/// # Safety
/// The chain must be terminated within `count` nodes.
///
/// # Confidence
/// high - identical structure to `0x800B9170`, callee aside.
pub unsafe fn d_iggy_wan_kusari_draw(this: usize) {
    let count = DIggyWanKusari::at(this).node_count() as i32;
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    let mut index = 0i32;
    while index < count {
        platform::call1(0x800B_ADC0, node as u32);
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B94C0
// ---------------------------------------------------------------------------

/// Binds every node of the `+0x88` list to its owner.
///
/// # Original
/// - Ghidra: `FUN_800b94c0` at `0x800B94C0` (100 bytes)
/// - Extent: `stwu` prologue at `0x800B94C0` to the final `blr` at
///   `0x800B9520`, 100 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/main-gb/export/800b94c0_FUN_800b94c0.c`
/// - observed: `FUN_800babb0(iVar2,param_1);` inside the `+0x20`/`+0x1c`
///   walk with the `+0x88` next load.
///
/// # Arguments
/// - `this`: list owner passed as each node's second argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call per node, with the owner as argument.
///
/// # Safety
/// The chain must be terminated within `count` nodes.
///
/// # Confidence
/// high - the two arguments and the walk are literal.
pub unsafe fn d_iggy_wan_kusari_create_mdl(this: usize) {
    let count = DIggyWanKusari::at(this).node_count() as i32;
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    let mut index = 0i32;
    while index < count {
        platform::call2(0x800B_ABB0, node as u32, this as u32);
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B9530
// ---------------------------------------------------------------------------

/// Copies the owner's `+0x102` halfword into every node's `+0x5E` field.
///
/// The source object is read once from `+0x24`; it is not null-guarded.
///
/// # Original
/// - Ghidra: `FUN_800b9530` at `0x800B9530` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b9530_FUN_800b9530.c`
/// - observed:
///   `*(undefined2 *)(iVar1 + 0x5e) = *(undefined2 *)(*(int *)(param_1 + 0x24) + 0x102);`
///   inside the `+0x20`/`+0x1c` walk.
///
/// # Arguments
/// - `this`: list owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one halfword per node.
///
/// # Safety
/// `this+0x24` must point at a readable source and the chain must terminate
/// within `count` nodes.
///
/// # Confidence
/// high - the source offset and the destination field are literal.
pub unsafe fn d_iggy_wan_kusari_init(this: usize) {
    let source = DIggyWanKusari::at(this).source_actor() as usize;
    let count = DIggyWanKusari::at(this).node_count() as i32;
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    let mut index = 0i32;
    while index < count {
        DIggyWanKusariPiece::at(node).set_angle_y(RecDIggyWanKusariSourceActor::at(source).unk_102() as i16);
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800BAAC0
// ---------------------------------------------------------------------------

/// Detaches an object and frees it when the caller owns it.
///
/// `0x8015F800(object, 0)` always runs for a non-null object; the free
/// `0x802B9280` only runs when `owned` is positive. The object pointer is
/// returned either way so the call can be chained.
///
/// # Original
/// - Ghidra: `FUN_800baac0` at `0x800BAAC0` (88 bytes)
/// - Extent: `stwu` prologue at `0x800BAAC0` to the final `blr` at
///   `0x800BAB14`, 88 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/main-gb/export/800baac0_FUN_800baac0.c`
/// - observed: `if ((param_1 != 0) && (FUN_8015f800(param_1,0), 0 < param_2)) {
///   FUN_802b9280(param_1); } return param_1;`.
///
/// # Arguments
/// - `this`: object to detach; may be null.
/// - `owned`: positive when the object must also be freed.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Always detaches a non-null object; frees it when `owned > 0`.
///
/// # Safety
/// `this` must be a live object when non-null.
///
/// # Confidence
/// medium - the guard and both calls are literal; the callee roles are
/// inferred from the free appearing only under the ownership test.
pub unsafe fn s_f_state_id_d_iggy_wan_kusari_destruct(this: usize, owned: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if owned > 0 {
            platform::call1(W71_DELETE_ONE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800BA240
// ---------------------------------------------------------------------------

/// Advances the stage element once its `+0x638` vector is long enough.
///
/// The three floats at `+0x638..+0x640` of the `+0x24` source record are
/// measured by `0x801C14C0`; when the length exceeds the `r2-0x69F4`
/// threshold the element is refreshed by `0x800B96A0` and the `+0x28`
/// interface is told to switch to descriptor `0x80358C18`.
///
/// # Original
/// - Ghidra: `FUN_800ba240` at `0x800BA240` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ba240_FUN_800ba240.c`
/// - observed: `local_10 = *(undefined4 *)(iVar1 + 0x640);` (and `+0x63c`,
///   `+0x638`), `dVar2 = (double)FUN_801c14c0(&local_18);`, the
///   `r2-0x69f4` comparison, `FUN_800b96a0(param_1);` and
///   `(**(code **)(*(int *)(param_1 + 0x28) + 0x18))(param_1 + 0x28,
///   &DAT_80358c18);`.
///
/// # Arguments
/// - `this`: stage element; `+0x24` is its source record, `+0x28` its
///   interface.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May run the refresh pass and one virtual call.
///
/// # Safety
/// `this + 0x24` and `this + 0x28` must be live.
///
/// # Confidence
/// medium - the layout and calls are literal, but `0x801C14C0` is printed as
/// returning `double`; its single-precision result is inferred from the call
/// site.
pub unsafe fn d_iggy_wan_kusari_execute_state_ready(this: usize) {
    let source = DIggyWanKusari::at(this).source_actor() as usize;
    let mut vector = crate::platform::GuestLocal::new( [0u32;
 3]);
    vector[0] = RecDIggyWanKusariSourceActor::at(source).unk_638().to_bits();
    vector[1] = RecDIggyWanKusariSourceActor::at(source).unk_63c().to_bits();
    vector[2] = RecDIggyWanKusariSourceActor::at(source).unk_640().to_bits();
    let length = call1_f32(W88_VEC_LENGTH, vector.as_ptr() as u32) as f64;
    if (read_f32(W88_F_69F4) as f64) < length {
        platform::call1(W88_ELEMENT_REFRESH, this as u32);
        platform::call2(
            object_method(this + 0x28, 0x18),
            (this + 0x28) as u32,
            W88_DESC_80358C18 as u32,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x800BA2E0
// ---------------------------------------------------------------------------

/// Ticks every node of the `+0x88`-linked list and then accumulates the owner.
///
/// # Original
/// - Ghidra: `FUN_800ba2e0` at `0x800BA2E0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ba2e0_FUN_800ba2e0.c`
/// - observed: `iVar2 = *(int *)(param_1 + 0x20);`, the
///   `for (iVar1 = 0; iVar1 < *(int *)(param_1 + 0x1c); ...)` loop with
///   `FUN_800bae50(iVar2); iVar2 = *(int *)(iVar2 + 0x88);`, then
///   `FUN_800b9a90(param_1);`.
///
/// # Arguments
/// - `this`: list owner; `+0x1C` count, `+0x20` head.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One tick per node plus one accumulate pass.
///
/// # Safety
/// The list must be well formed and every node must have a valid `+0x14`
/// vtable.
///
/// # Confidence
/// high - the three offsets and both calls are literal.
pub unsafe fn d_iggy_wan_kusari_execute_state_normal(this: usize) {
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    let count = DIggyWanKusari::at(this).node_count() as i32;
    let mut index = 0;
    while index < count {
        platform::call1(W88_NODE_TICK, node as u32);
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        index += 1;
    }
    platform::call1(W88_ELEMENT_ACCUMULATE, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800BA3B0
// ---------------------------------------------------------------------------

/// Alternates the two sides of the node list while re-seeding their motion.
///
/// The starting side is the result of `f32@[source+0x62C] <=
/// f32@[source+0x638]`; every node after that flips it. Each node is handed to
/// [`d_iggy_wan_kusari_piece_set_collapse_speed`] with the current side flag.
///
/// # Original
/// - Ghidra: `FUN_800ba3b0` at `0x800BA3B0` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ba3b0_FUN_800ba3b0.c`
/// - observed: the `+0x62c`/`+0x638` comparison, the `+0x1C`/`+0x20` loop,
///   `FUN_800bb010(iVar2, bVar3);`, `iVar2 = *(int *)(iVar2 + 0x88);` and
///   `bVar3 = (bool)(bVar3 ^ 1);`.
///
/// # Arguments
/// - `this`: list owner; `+0x24` is the source record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call per node; the source and the nodes must stay live.
///
/// # Safety
/// `this + 0x24` must be a live record and the list well formed.
///
/// # Confidence
/// high - the comparison, the two offsets and the flip are literal.
pub unsafe fn d_iggy_wan_kusari_initialize_state_collapse(this: usize) {
    let source = DIggyWanKusari::at(this).source_actor() as usize;
    let mut side = RecDIggyWanKusariSourceActor::at(source).unk_62c() <= RecDIggyWanKusariSourceActor::at(source).unk_638();
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    let count = DIggyWanKusari::at(this).node_count() as i32;
    let mut index = 0;
    while index < count {
        platform::in_frame(0x800B_B010u32, || d_iggy_wan_kusari_piece_set_collapse_speed(node, side as u32));
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        side = !side;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800BA480
// ---------------------------------------------------------------------------

/// Steps every node of the list and switches state when all have settled.
///
/// Each node returns `1` from [`d_iggy_wan_kusari_piece_collapse_move`] when it has finished; the count
/// of unfinished nodes is decremented for every such node, and when it drops
/// below one the `+0x28` interface is sent descriptor `0x80358D18`.
///
/// # Original
/// - Ghidra: `FUN_800ba480` at `0x800BA480` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ba480_FUN_800ba480.c`
/// - observed: `iVar4 = *(int *)(param_1 + 0x1c);`, the loop with
///   `iVar1 = FUN_800baf50(iVar3); if (iVar1 != 0) { iVar4 = iVar4 + -1; }`,
///   the `if (iVar4 < 1)` guard and the `+0x18` vtable call with
///   `&DAT_80358d18`.
///
/// # Arguments
/// - `this`: list owner; `+0x1C` count, `+0x20` head, `+0x28` interface.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One step per node plus one optional virtual call.
///
/// # Safety
/// The list must be well formed and `this + 0x28` live.
///
/// # Confidence
/// high - the count, the guard and the descriptor are literal.
pub unsafe fn d_iggy_wan_kusari_execute_state_collapse(this: usize) {
    let mut remaining = DIggyWanKusari::at(this).node_count() as i32;
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    let count = DIggyWanKusari::at(this).node_count() as i32;
    let mut index = 0;
    while index < count {
        if d_iggy_wan_kusari_piece_collapse_move(node) != 0 {
            remaining -= 1;
        }
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        index += 1;
    }
    if remaining < 1 {
        platform::call2(
            object_method(this + 0x28, 0x18),
            (this + 0x28) as u32,
            W88_DESC_80358D18 as u32,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x800BA580
// ---------------------------------------------------------------------------

/// Forwards `(a, b)` to the shared `0x802DCBFC` helper as `(b, b, a)`.
///
/// # Original
/// - Ghidra: `FUN_800ba580` at `0x800BA580` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ba580_FUN_800ba580.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `a`: third argument of the forwarder.
/// - `b`: first and second argument of the forwarder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call.
///
/// # Safety
/// The callee must accept this argument layout.
///
/// # Confidence
/// high - the argument order is literal.
pub unsafe fn s_f_state_id_d_iggy_wan_kusari_execute_state(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0x18, b, a);
}

// ---------------------------------------------------------------------------
// 0x800BA5B0
// ---------------------------------------------------------------------------

/// Second copy of the `0x802DCBFC` forwarder (`(b, b, a)`).
///
/// # Original
/// - Ghidra: `FUN_800ba5b0` at `0x800BA5B0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ba5b0_FUN_800ba5b0.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `a`: third argument of the forwarder.
/// - `b`: first and second argument of the forwarder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call.
///
/// # Safety
/// The callee must accept this argument layout.
///
/// # Confidence
/// high - the body is byte-identical to `0x800BA580`.
pub unsafe fn s_f_state_id_d_iggy_wan_kusari_initialize_state(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0xc, b, a);
}

// ---------------------------------------------------------------------------
// 0x800B9230
// ---------------------------------------------------------------------------

/// Tears down the `+0x20` list of `0x84`-byte animation nodes when the owner
/// changed.
///
/// # Original
/// - Ghidra: `FUN_800b9230` at `0x800B9230` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b9230_FUN_800b9230.c`
/// - observed: `iVar1 = FUN_8016a5d0();` compared with `+0x14`, the
///   `iVar2 < *(int *)(param_1 + 0x1c)` loop, the two `+0x10` virtual calls on
///   `node+4`/`node+0x14`, the `+0x88` next pointer, the `0xFFFFFFFF` releases
///   and `FUN_802b9280(iVar1)`.
///
/// # Arguments
/// - `this`: container; `+0x14` is the cached owner, `+0x1C` the node count and
///   `+0x20` the first node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs two virtual releases and three frees per node.
///
/// # Safety
/// Every node must be a live `0x84`-byte object with readable vtables at `+4`
/// and `+0x14`.
///
/// # Confidence
/// medium - the loop, the next pointer and the three releases are literal; the
/// list is inferred to be an animation-node chain from its `0x84` stride and
/// the `+0x10` slots.
pub unsafe fn d_iggy_wan_kusari_remove(this: usize) {
    let owner = call0_ret(0x8016_A5D0);
    if DIggyWanKusari::at(this).unk_14() != owner {
        let mut node = DIggyWanKusari::at(this).head_node() as usize;
        let mut index = 0i32;
        // The count is loaded again before every test.
        while index < DIggyWanKusari::at(this).node_count() as i32 {
            call_vtable_slot1(node + 4, 0x10);
            call_vtable_slot1(node + 0x14, 0x10);
            let next = DIggyWanKusariPiece::at(node).next_piece() as usize;
            if node != 0 {
                platform::call2(0x8016_76A0, DIggyWanKusariPiece::at(node).anim_addr(), 0xffff_ffff);
                platform::call2(0x8016_A340, DIggyWanKusariPiece::at(node).model_addr(), 0xffff_ffff);
                platform::call1(0x802B_9280, node as u32);
            }
            node = next;
            index += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800B9570
// ---------------------------------------------------------------------------

/// Returns the record's count minus two, scaled to a float.
///
/// # Original
/// - Ghidra: `FUN_800b9570` at `0x800B9570` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b9570_FUN_800b9570.c`
/// - observed: `return (double)((float)((double)CONCAT44(0x43300000,
///   *(int *)(param_1 + 0x1c) - 2U ^ 0x80000000) - *(double *)(unaff_r2 +
///   -0x69f0)) * *(float *)(unaff_r2 + -0x69b8));`.
///
/// # Arguments
/// - `this`: record; only `+0x1C` is read.
///
/// # Returns
/// `(count - 2) * 0x8042C6C8`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x1C` must be readable.
///
/// # Confidence
/// high - the subtraction, the word-to-float idiom and the single multiply are
/// literal; Ghidra prints the `f1` result as `double`.
pub unsafe fn d_iggy_wan_kusari_get_length(this: usize) -> f32 {
    let count = (DIggyWanKusari::at(this).node_count() as i32).wrapping_sub(2);
    count as f32 * read_f32(W94_F_STEP_SCALE)
}

/// Builds the `+0x88`-linked list of lift nodes owned by `this`.
///
/// # Original
/// - Ghidra: `FUN_800b9300` at `0x800B9300` (440 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b9300_FUN_800b9300.c`
/// - observed: `iVar2 = FUN_802dcd6c();` (the prologue helper, so `iVar2` is
///   `param_1`), the `FUN_802b9210(0x8c)` allocation, the `+0x14` vtable
///   re-tag from `&DAT_803295d8` to `&DAT_80329578`, the twelve
///   `*(float *)([r2-0x69f4])` slots, the `puVar3[0x19] = iVar5` per-node
///   index, `puVar3[0x22] = puVar4; puVar4[0x21] = puVar3;` and
///   `FUN_802dcdb8();`.
/// - Removed: the modelled `_restgpr_25` epilogue call (`0x802DCDB8`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: list owner; `+0x1C` count, `+0x20` head.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates `this+0x1C` nodes and links them through `+0x84`/`+0x88`.
///
/// # Safety
/// `this` must be a live lift owner and the allocator must return `0x8C`
/// writable bytes.
///
/// # Confidence
/// medium - every store is literal; the arity comes from the prologue helper
/// and the float slots are kept as the raw `r2-0x69F4` word.
pub unsafe fn d_iggy_wan_kusari_make_kusari(this: usize) {
    let value = read_u32(W100_F_69F4);
    let head = platform::call1(W100_NODE_ALLOC, 0x8c) as usize;
    if head != 0 {
        w100_init_lift_node(head, value, 0);
    }
    DIggyWanKusari::at(this).set_head_node(head as u32);
    let count = DIggyWanKusari::at(this).node_count() as i32;
    let mut previous = head;
    let mut index = 1;
    while index < count {
        let node = platform::call1(W100_NODE_ALLOC, 0x8c) as usize;
        if node != 0 {
            w100_init_lift_node(node, value, index as u32);
        }
        DIggyWanKusariPiece::at(previous).set_next_piece(node as u32);
        DIggyWanKusariPiece::at(node).set_prev_piece(previous as u32);
        previous = node;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B95E0
// ---------------------------------------------------------------------------

/// Returns the clamped horizontal ratio between two points of the source
/// record.
///
/// The `x`/`z` gaps between `+0x62C..+0x630` and `+0x638..+0x63C` form a
/// vector whose length is divided by [`d_iggy_wan_kusari_get_length`]'s scale, biased by
/// `r2-0x69F8` and clamped to `r2-0x69E8`.
///
/// # Original
/// - Ghidra: `FUN_800b95e0` at `0x800B95E0` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b95e0_FUN_800b95e0.c`
/// - observed: the `+0x630..+0x640` loads, `local_44 = local_38 - local_2c;`,
///   `local_48 = local_3c - local_30;`, `dVar2 = (double)FUN_801c14c0(&local_48);`,
///   `dVar3 = (double)FUN_800b9570(param_1);`, the `r2-0x69f8` bias and the
///   `r2-0x69e8` clamp.
///
/// # Arguments
/// - `this`: lift element; `+0x24` is the source record.
///
/// # Returns
/// The clamped length ratio.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x24` must point at a readable record.
///
/// # Confidence
/// medium - the arithmetic is literal; the third vector component is the raw
/// `r2-0x69F4` word, as the export shows.
pub unsafe fn d_iggy_wan_kusari_calc_tight_rate(this: usize) -> f32 {
    let source = DIggyWanKusari::at(this).source_actor() as usize;
    let mut vector = crate::platform::GuestLocal::at_frame(
        8,
        [
            RecDIggyWanKusariSourceActor::at(source).unk_638()
                - RecDIggyWanKusariSourceActor::at(source).unk_62c(),
            RecDIggyWanKusariSourceActor::at(source).unk_63c()
                - RecDIggyWanKusariSourceActor::at(source).unk_630(),
            read_f32(W100_F_69F4),
        ],
    );
    let length = call1_f32(W88_VEC_LENGTH, vector.as_mut_ptr() as u32);
    let ratio = length / crate::platform::guest_fn!(0x800B_9570usize, fn(usize) -> f32)(this)
        + read_f32(W100_F_69F8);
    let ceiling = read_f32(W100_F_69E8);
    if ceiling < ratio {
        ceiling
    } else {
        ratio
    }
}

// ---------------------------------------------------------------------------
// 0x800B9FC0
// ---------------------------------------------------------------------------

/// Pulls every node's end point toward the source point at a fixed distance.
///
/// For each node, the end point is first moved a fraction `r2-0x69C8` of the
/// way toward the source `+0x638..+0x640`; the vector from the source to that
/// shifted point is then normalised to the `r2-0x69B8` length and written back
/// as the node's end point, while the source becomes its start point.
/// [`d_iggy_wan_kusari_piece_calc_pos_angle`] rebuilds the node's derived fields afterwards.
///
/// # Original
/// - Ghidra: `FUN_800b9fc0` at `0x800B9FC0` (608 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b9fc0_FUN_800b9fc0.c`
/// - observed: the `+0x24` source loads, the `+0x1C` count / `+0x20` head
///   loop, `local_ac = local_94 + (float)(dVar6 * (double)local_a0);` and its
///   two siblings, `dVar5 = (double)FUN_801c14c0(&local_bc);`,
///   `fVar1 = (float)(dVar7 / dVar5);`, the `+0x68..+0x7C` writes and
///   `FUN_800bae60(iVar3,*(undefined4 *)(param_1 + 0x24));`.
///
/// # Arguments
/// - `this`: list owner; `+0x24` source record, `+0x1C` count, `+0x20` head.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites every node's `+0x68..+0x7C` and calls [`d_iggy_wan_kusari_piece_calc_pos_angle`].
///
/// # Safety
/// The node list must be well formed for `this+0x1C` entries.
///
/// # Confidence
/// medium - the vector algebra is literal; the two `r2` factors are read by
/// address and the second argument of [`d_iggy_wan_kusari_piece_calc_pos_angle`] is dropped because that
/// callee's own body never reads it.
pub unsafe fn d_iggy_wan_kusari_release(this: usize) {
    let source_record = DIggyWanKusari::at(this).source_actor() as usize;
    // observed: the reference point starts at the record's `+0x638` triple but
    // is reloaded from the `+0xBC`/`+0xC0`/`+0xC4` frame slots at the top of
    // every iteration, and those are rewritten with this node's end point
    // (0x800B9D9C..0x800B9DD4), so it walks along the chain.
    let mut source_x = RecDIggyWanKusariSourceActor::at(source_record).unk_638();
    let mut source_y = RecDIggyWanKusariSourceActor::at(source_record).unk_63c();
    let mut source_z = RecDIggyWanKusariSourceActor::at(source_record).unk_640();
    let pull = read_f32(W100_F_69C8);
    let target = read_f32(W100_F_69B8);
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    let mut index = 0;
    while index < DIggyWanKusari::at(this).node_count() as i32 {
        let x1 = DIggyWanKusariPiece::at(node).start_x();
        let y1 = DIggyWanKusariPiece::at(node).start_y();
        let z1 = DIggyWanKusariPiece::at(node).start_z();
        let x2 = DIggyWanKusariPiece::at(node).end_x();
        let y2 = DIggyWanKusariPiece::at(node).end_y();
        let z2 = DIggyWanKusariPiece::at(node).end_z();
        let ex = x2 + pull * (source_x - x1);
        let ey = y2 + pull * (source_y - y1);
        let ez = z2 + pull * (source_z - z1);
        let mut delta = crate::platform::GuestLocal::at_frame(
            0x74,
            [ex - source_x, ey - source_y, ez - source_z],
        );
        let length = call1_f32(W88_VEC_LENGTH, delta.as_mut_ptr() as u32);
        let scale = target / length;
        DIggyWanKusariPiece::at(node).set_start_x(source_x);
        DIggyWanKusariPiece::at(node).set_start_y(source_y);
        DIggyWanKusariPiece::at(node).set_start_z(source_z);
        DIggyWanKusariPiece::at(node).set_end_x(source_x + delta[0] * scale);
        DIggyWanKusariPiece::at(node).set_end_y(source_y + delta[1] * scale);
        DIggyWanKusariPiece::at(node).set_end_z(source_z + delta[2] * scale);
        crate::platform::call1(0x800B_AE60usize, node as u32);
        source_x = source_x + delta[0] * scale;
        source_y = source_y + delta[1] * scale;
        source_z = source_z + delta[2] * scale;
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B9A90
// ---------------------------------------------------------------------------

/// Follows every lift node along the source segment, blending the last nodes
/// into the source anchor.
///
/// The node count and head come from `this+0x1C`/`+0x20`, and the source
/// record's `+0x638`/`+0x63C`/`+0x640` is the first start point.
/// [`d_iggy_wan_kusari_calc_tight_rate`] supplies a ratio that fixes how many trailing nodes take
/// part in the blend (`steps`). Each iteration places the node's end point by
/// moving the `r2-0x69D0` fraction of the way from the current start to the
/// previous end, clamps y and z, optionally blends toward the source
/// `+0x62C`/`+0x630` pair and the `r2-0x69E0` z word, then normalises the
/// remaining vector to `r2-0x69B8` before [`d_iggy_wan_kusari_piece_calc_pos_angle`] rebuilds the derived
/// fields.
///
/// # Original
/// - Ghidra: `FUN_800b9a90` at `0x800B9A90` (936 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b9a90_FUN_800b9a90.c`
/// - observed: `dVar11 = (double)([r2-0x69d4] + [src+0x78c])`,
///   `uVar1 = (uint)((CONCAT44(0x43300000,count^0x80000000) - [r2-0x69f0]) * dVar6)`,
///   `dVar6 = (double)(float)(dVar12 / (double)(float)uVar1)`,
///   `local_110 = (float)((local_f8 + (float)(dVar13 * local_104)) - dVar14)`
///   with its two siblings, the `tail_start <= index` blend, the
///   `FUN_801c14c0(&local_120)` length, the six `+0x68..+0x7C` stores and
///   `FUN_800bae60(iVar5,*(undefined4 *)(param_1 + 0x24));`.
///
/// # Arguments
/// - `this`: lift element; `+0x1C` count, `+0x20` first node, `+0x24` source.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites every node's `+0x68..+0x7C` and calls [`d_iggy_wan_kusari_piece_calc_pos_angle`] per node.
///
/// # Safety
/// The `+0x88` node chain must hold `this+0x1C` live nodes and the source
/// record must be readable through `+0x78C`.
///
/// # Confidence
/// medium - the loop, both clamps and all stores are literal; the ten
/// `in_f30`/`in_f31` dequantisation blocks are dead stack writes and are not
/// reproduced, and the five `r2` constants are read by address.
pub unsafe fn d_iggy_wan_kusari_normal(this: usize) {
    let source = DIggyWanKusari::at(this).source_actor() as usize;
    let clamp_y =
        (read_f32(W110_F_69D4) + RecDIggyWanKusariSourceActor::at(source).unk_78c()) as f64;
    let anchor_x = RecDIggyWanKusariSourceActor::at(source).unk_62c();
    let anchor_y = RecDIggyWanKusariSourceActor::at(source).unk_630();
    let anchor_z = read_f32(W110_F_69E0);
    let mut start_x = RecDIggyWanKusariSourceActor::at(source).unk_638();
    let mut start_y = RecDIggyWanKusariSourceActor::at(source).unk_63c();
    let mut start_z = RecDIggyWanKusariSourceActor::at(source).unk_640();
    let ratio = crate::platform::guest_fn!(0x800B_95E0usize, fn(usize) -> f32)(this) as f64;
    let count = DIggyWanKusari::at(this).node_count() as i32;
    let ceiling = read_f32(W100_F_69E8);
    // observed: the `CONCAT44(0x43300000,count^0x80000000) - [r2-0x69f0]`
    // chain is the int-to-float idiom; `fmuls f0,f0,f1` (0x800B9B78) rounds the
    // product to single before `fctiwz` (0x800B9B88).
    let steps = crate::rel_fill::fctiwz(platform::fmuls(count as f64, ratio)) as i32;
    // observed: `dVar6 = (float)(ceiling / (float)steps)`.
    let step = (ceiling as f64 / (steps as f32 as f64)) as f32 as f64;
    let mut weight = read_f32(W100_F_69F4) as f64;
    let pull = read_f32(W110_F_69D0) as f64;
    let y_offset = read_f32(W110_F_69CC) as f64;
    let z_clamp = read_f32(W110_F_69E0) as f64;
    let target = read_f32(W100_F_69B8) as f64;
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    // observed: `(int)(count - uVar1)`, i.e. a wrapping unsigned difference.
    let tail_start = count.wrapping_sub(steps);
    let mut index = 0i32;
    while index < DIggyWanKusari::at(this).node_count() as i32 {
        let node_x1 = DIggyWanKusariPiece::at(node).start_x();
        let node_y1 = DIggyWanKusariPiece::at(node).start_y();
        let node_z1 = DIggyWanKusariPiece::at(node).start_z();
        let node_x2 = DIggyWanKusariPiece::at(node).end_x();
        let node_y2 = DIggyWanKusariPiece::at(node).end_y();
        let node_z2 = DIggyWanKusariPiece::at(node).end_z();
        let mut end_x = node_x2 + (pull * (start_x - node_x1) as f64) as f32;
        let mut end_y =
            ((node_y2 + (pull * (start_y - node_y1) as f64) as f32) as f64 - y_offset) as f32;
        let mut end_z = node_z2 + (pull * (start_z - node_z1) as f64) as f32;
        if (end_y as f64) < clamp_y {
            end_y = clamp_y as f32;
        }
        if (end_z as f64) < z_clamp {
            end_z = z_clamp as f32;
        }
        if tail_start <= index {
            weight = ((weight + step) as f32) as f64;
            let rest = (ceiling as f64 - weight) as f32;
            // observed: `t * anchor + (1 - t) * end`, all in f32.
            end_x = (weight * anchor_x as f64) as f32 + rest * end_x;
            end_y = (weight * anchor_y as f64) as f32 + rest * end_y;
            end_z = (weight * anchor_z as f64) as f32 + rest * end_z;
        }
        let mut delta = crate::platform::GuestLocal::at_frame(
            0x50,
            [end_x - start_x, end_y - start_y, end_z - start_z],
        );
        let length = call1_f32(W88_VEC_LENGTH, delta.as_mut_ptr() as u32) as f64;
        let scale = (target / length) as f32;
        DIggyWanKusariPiece::at(node).set_start_x(start_x);
        DIggyWanKusariPiece::at(node).set_start_y(start_y);
        DIggyWanKusariPiece::at(node).set_start_z(start_z);
        DIggyWanKusariPiece::at(node).set_end_x(start_x + delta[0] * scale);
        DIggyWanKusariPiece::at(node).set_end_y(start_y + delta[1] * scale);
        DIggyWanKusariPiece::at(node).set_end_z(start_z + delta[2] * scale);
        crate::platform::call1(0x800B_AE60usize, node as u32);
        start_x += delta[0] * scale;
        start_y += delta[1] * scale;
        start_z += delta[2] * scale;
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B96A0
// ---------------------------------------------------------------------------

/// Lays every lift node along the segment stored in the `this+0x24` record.
///
/// The chain head is `this+0x20` and the node count is `this+0x1C`. The source
/// record supplies two endpoints - `+0x62C..+0x634` (the anchor) and
/// `+0x638..+0x640` (the walk start) - and the plane height that every node
/// receives in z. Before the walk one rotation matrix is built from the `u16`
/// angle selected by the `[+0x62C] <= [+0x638]` side flag, translated by
/// `(0, -sin, -cos)` of the fixed `0x3A00` angle, and decomposed into the
/// running offset. Each iteration then either re-places both ends on the
/// alternating side, extends the running point by the current offset, or - when
/// the point would cross the anchor y - inserts a bend whose curvature comes
/// from the `r2-0x69E8` sag term. Every node finally stores the running point
/// at `+0x68..+0x70`, the next point at `+0x74..+0x7C` and is rebuilt by
/// [`d_iggy_wan_kusari_piece_calc_pos_angle`].
///
/// # Original
/// - Ghidra: `FUN_800b96a0` at `0x800B96A0` (1008 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b96a0_FUN_800b96a0.c`
/// - observed: `iVar10 = *(int *)(iVar9 + 0x24);` with the six `+0x62C..+0x640`
///   loads, `uVar8 = countLeadingZeros((uint)(local_16c <= local_160));`, the
///   `+(uVar8 >> 5) * 2` angle table read, `FUN_8016ed10(auStack_c0,local_1ac);`,
///   `FUN_801c0bd0(...,auStack_f0);`, `FUN_801c0540(...)`,
///   `FUN_8016f130(auStack_c0,&local_178);`, the `+0x1C`/`+0x20`/`+0x88` loop,
///   `local_184 = local_16c ± (float)(dVar13 * dVar16);`,
///   `dVar14 = (float)(local_180 - local_168) / dVar16;`,
///   `if ((double)((local_184 - local_16c) * (local_190 - local_16c)) < dVar12)`,
///   the six `+0x68..+0x7C` stores and
///   `FUN_800bae60(iVar11,*(undefined4 *)(iVar9 + 0x24));`.
/// - observed: `fcmpo cr0,[+0x638],[+0x62C]` + `cror 2,1,2` + `mfcr` +
///   `rlwinm r,3,31,31` is the same flag sequence as `0x800BA3B0`
///   ([`d_iggy_wan_kusari_initialize_state_collapse`]), where it materialises `[+0x62C] <= [+0x638]`; this body
///   therefore uses that polarity, while Ghidra prints it here through a
///   `countLeadingZeros` idiom with the operands complemented.
/// - observed: the `stfd`/`psq_st` and `psq_l` runs over `f25..f31` only spill
///   and reload the caller's registers; nothing reads the spilled slots, so
///   they are not reproduced (the same `psq_st` artefact as [`d_en_pos_move`]).
/// - observed: `local_188` (the second point's z) is written by three paths but
///   never read - the node's `+0x7C` always receives `dVar15` (the `r2-0x69E0`
///   plane z) - so only its z source is documented here.
///
/// # Arguments
/// - `this`: lift element; `+0x1C` node count, `+0x20` first node, `+0x24`
///   source record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites `+0x68..+0x7C` of every node in the `+0x88` chain and calls
/// [`d_iggy_wan_kusari_piece_calc_pos_angle`] once per node; six 0x30-byte matrices are built on the stack.
///
/// # Safety
/// `this + 0x24` must be a live source record, the `+0x88` chain must hold
/// `this+0x1C` nodes, and the two `0x801Cxxxx` builders need writable 0x30-byte
/// blocks.
///
/// # Confidence
/// medium - the loop, both branches and every store are literal; the `r2` words
/// are read by address and the GQR-quantised `0x3A00` angle is reproduced as the
/// word Ghidra prints, so the numeric angle scale is inferred.
pub unsafe fn d_iggy_wan_kusari_ready(this: usize) {
    let source = DIggyWanKusari::at(this).source_actor() as usize;
    // observed: `lfs f27,-27104(r2)` = the z written to every node.
    let plane_z = read_f32(W110_F_69E0);
    let anchor_x = RecDIggyWanKusariSourceActor::at(source).unk_62c();
    let anchor_y = RecDIggyWanKusariSourceActor::at(source).unk_630();
    let end_x = RecDIggyWanKusariSourceActor::at(source).unk_638();
    let end_y = RecDIggyWanKusariSourceActor::at(source).unk_63c();
    // observed: `local_164 = *(undefined4 *)(iVar10 + 0x634);` is stored and
    // never read, so the anchor z is not tracked here.
    // observed 0x800B9704 `fcmpo cr0,end_x,anchor_x` / 0x800B972C `cror 2,1,2` /
    // mfcr + 0x800B9740 `cntlzw` + 0x800B9748 `rlwinm 27,5,31`: r30 = 1 iff
    // end_x < anchor_x. The +0x634 anchor-z word is stored and never read.
    let side = !(end_x >= anchor_x);

    // observed: the fixed `0x3A00` halfword is stored to the frame, reloaded
    // through `psq_l` (GQR3 dequantisation) and scaled by `r2-0x69DC`.
    let fixed_angle = 0x3A00u16 as f32 * read_f32(W114_F_69DC);
    let sine = call1_f64(W114_SIN, fixed_angle as f64) as f32;
    let cosine = call1_f64(W114_COS, fixed_angle as f64) as f32;

    let one = read_f32(W100_F_69B8);
    let zero = read_f32(W100_F_69F4);
    let sag = read_f32(W100_F_69E8);
    let step = read_f32(W114_F_69D8);
    let neg_one = -one;
    let table_angle = read_u16(W114_ANGLE_TABLE + side as usize * 2);

    let mut rotation = crate::platform::GuestLocal::at_frame_unwritten(0x100, [0u32; 12]);
    let mut offset = crate::platform::GuestLocal::at_frame_unwritten(0x48, [0f32; 3]);

    // observed: `FUN_8016ed10(auStack_c0,local_1ac)` then the `(0, -sin, -cos)`
    // translation, `FUN_801c0540` and `FUN_8016f130(auStack_c0,&local_178)`.
    let angle = crate::platform::GuestLocal::at_frame(0x14, table_angle);
    let translation = crate::platform::GuestLocal::at_frame_unwritten(0xd0, [0u32; 12]);
    platform::call2(
        W114_ROTATION,
        rotation.as_mut_ptr() as u32,
        angle.as_ptr() as u32,
    );
    w108_call_3f64_ptr(
        W88_MATRIX_TRANSLATE,
        zero as f64,
        (neg_one * sine) as f64,
        (neg_one * cosine) as f64,
        translation.as_mut_ptr() as u32,
    );
    platform::call3(
        W88_MATRIX_MUL,
        rotation.as_mut_ptr() as u32,
        translation.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
    );
    platform::call2(
        W88_BLOCK_READ,
        rotation.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
    );

    let mut point_x = end_x;
    let mut point_y = end_y;
    let mut next_x: f32;
    let mut next_y: f32;
    let mut node = DIggyWanKusari::at(this).head_node() as usize;
    let mut index = 0i32;
    let mut bent = false;
    let mut alternated = false;

    while index < DIggyWanKusari::at(this).node_count() as i32 {
        if alternated {
            let lateral = step * one;
            if side {
                point_x = anchor_x - lateral;
                next_x = anchor_x + lateral;
            } else {
                point_x = anchor_x + lateral;
                next_x = anchor_x - lateral;
            }
            point_y = anchor_y;
            next_y = anchor_y;
        } else {
            if bent || !(point_y + offset[1] < anchor_y) {
                // observed: `local_1a0 = local_17c + local_170;` (the second
                // point's z) is written but never read; only x and y matter.
                next_x = point_x + offset[0];
                next_y = point_y + offset[1];
            } else {
                let slope = (point_y - anchor_y) / one;
                let remaining = sag - slope * slope;
                let curvature = if !(remaining <= zero) {
                    // observed: `dVar12 = (double)FUN_80237ba0();` followed by
                    // `(float)(dVar17 - dVar14*dVar14) * dVar12`.
                    remaining * (call1_f64(W114_RSQRT, remaining as f64) as f32)
                } else {
                    zero
                };
                let angle = crate::platform::GuestLocal::at_frame(0x10, table_angle);
                let translation = crate::platform::GuestLocal::at_frame_unwritten(0xa0, [0u32; 12]);
                platform::call2(
                    W114_ROTATION,
                    rotation.as_mut_ptr() as u32,
                    angle.as_ptr() as u32,
                );
                w108_call_3f64_ptr(
                    W88_MATRIX_TRANSLATE,
                    zero as f64,
                    (neg_one * slope) as f64,
                    (neg_one * curvature) as f64,
                    translation.as_mut_ptr() as u32,
                );
                platform::call3(
                    W88_MATRIX_MUL,
                    rotation.as_mut_ptr() as u32,
                    translation.as_mut_ptr() as u32,
                    rotation.as_mut_ptr() as u32,
                );
                platform::call2(
                    W88_BLOCK_READ,
                    rotation.as_mut_ptr() as u32,
                    offset.as_mut_ptr() as u32,
                );
                // observed: `local_190 = local_19c` with
                // `local_19c = local_184 + local_178` and its y sibling, i.e.
                // the point is taken from the offset *before* the second build.
                let forward_x = point_x + offset[0];
                let forward_y = point_y + offset[1];
                let angle = crate::platform::GuestLocal::at_frame(0xc, table_angle);
                let translation = crate::platform::GuestLocal::at_frame_unwritten(0x70, [0u32; 12]);
                platform::call2(
                    W114_ROTATION,
                    rotation.as_mut_ptr() as u32,
                    angle.as_ptr() as u32,
                );
                w108_call_3f64_ptr(
                    W88_MATRIX_TRANSLATE,
                    zero as f64,
                    zero as f64,
                    neg_one as f64,
                    translation.as_mut_ptr() as u32,
                );
                platform::call3(
                    W88_MATRIX_MUL,
                    rotation.as_mut_ptr() as u32,
                    translation.as_mut_ptr() as u32,
                    rotation.as_mut_ptr() as u32,
                );
                platform::call2(
                    W88_BLOCK_READ,
                    rotation.as_mut_ptr() as u32,
                    offset.as_mut_ptr() as u32,
                );
                bent = true;
                next_x = forward_x;
                next_y = forward_y;
            }
            if (point_x - anchor_x) * (next_x - anchor_x) < zero {
                alternated = true;
            }
        }

        DIggyWanKusariPiece::at(node).set_start_x(point_x);
        DIggyWanKusariPiece::at(node).set_start_y(point_y);
        DIggyWanKusariPiece::at(node).set_start_z(plane_z);
        DIggyWanKusariPiece::at(node).set_end_x(next_x);
        DIggyWanKusariPiece::at(node).set_end_y(next_y);
        DIggyWanKusariPiece::at(node).set_end_z(plane_z);
        crate::platform::call2(0x800B_AE60usize, node as u32, crate::platform::read_u32(this + 0x24));
        point_x = next_x;
        point_y = next_y;
        node = DIggyWanKusariPiece::at(node).next_piece() as usize;
        index += 1;
    }
}
