//! `daCastleKokoopaDemo2nd_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec8066fa10Compact, Rec8066fa10Cursor, Rec8066fa10Lower, Rec8066fa10Natural, Rec8066fa10Upper, Rec80670440Node};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DaCastleKokoopaDemo2nd};
use crate::game::bases::*;


/// Tests one bit of the global player mask (tail copy without a caller mask).
///
/// # Original
/// - Ghidra: `FUN_8066FC10` at `0x8066FC10` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066fc10_FUN_8066fc10.c`
///
/// # Arguments
/// * `_owner` - unused; the C takes it but never reads it.
/// * `index` - player slot, taken modulo 32 by the 32-bit shift.
///
/// # Returns
/// `1` when bit `index` of `0x80429CA8` is set, `0` otherwise.
///
/// # Safety
/// None; the global word is always mapped.
///
/// # Confidence
/// high - the mask constant and the shift are literal.
pub unsafe fn da_castle_kokoopa_demo2nd_is_player_active(_owner: u32, index: u32) -> u32 {
    // observed: `lbz` of the byte at `0x80429CA8`, `slw r0,1,(index & 0xFF)`
    // (six-bit count: 32..63 give 0), `and`, then `(-x | x) >> 31`.
    let bit = (1u64 << ((index & 0xFF) & 63)) as u32;
    u32::from(platform::read_u8(0x8042_9CA8) as u32 & bit != 0)
}


/// Returns the class-name constant `0x80377A04` for the castle-demo actor.
///
/// # Original
/// `FUN_8066f760`, `0x8066F760`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066f760_FUN_8066f760.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_80377a04_8066f760() -> u32 {
    0x8037_7A04
}

/// Constructs a `daCastleKokoopaDemo1st_c` actor (`0x440` bytes).
///
/// Allocates the object, runs the base constructor `0x80066FC0` (Ghidra drops
/// its `this` argument), clears `+0x3D8`, and installs class vtable
/// `0x807E9BC0` at `+0x60`.
///
/// # Original
/// `FUN_8066f700`, `0x8066F700`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066f700_FUN_8066f700.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and writes the vtable and flag word.
///
/// # Safety
/// The allocator `0x801628C0` and base constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daCastleKokoopaDemo1st_c` state table.
pub unsafe fn da_castle_kokoopa_demo2nd_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x440) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        DaCastleKokoopaDemo2nd::at(actor).set_unk_3d8(0);
        platform::write_u32(actor + DaCastleKokoopaDemo2nd::OFFSET_VPTR, crate::platform::rel(0x807E_9BC0));
    }
    actor
}

// ---------------------------------------------------------------------------
// Wave 57: Lemmy ball actor, neighbour constructors, `choropoo` and flag pole
// (0x80670030..0x806753B0)
//
// Address-ordered continuation of the `0x8067` bucket. The first cluster is the
// six-state `daCastleLemmyBall_c` actor whose bodies sit immediately below the
// already translated state table at `0x80672500`: the 4-player gate, the
// `0xC20`-byte multi-vtable constructor and its two destructors, the animation
// state handlers that bind `wait_ball_big` / `throw_ball_big_ed_wait` and
// spawn `Wm_ob_ballgrowbig`, plus the shared child-chain and name-compare
// helpers. The second cluster is the next actor constructor (`0x80673020`,
// `0x6F8` bytes) and three player-event handlers that forward to the wave-23
// `0x806B4A10` family. The third cluster is the `choropoo` actor
// (`g3d/choropoo.brres`, the `choropoo_hole` pane) and its neighbour, followed
// by the two `Wm_ob_flagget` flag-pole handlers.
//
// Class attributions are `// inferred:` from the BRRES, pane and sound strings
// named in each body; the REL itself carries no class names here.
// ---------------------------------------------------------------------------

/// Counts how many of the actor's four player slots are occupied.
///
/// For each slot it calls the slot query `0x8066FC10`; an occupied slot is
/// passed to the player lookup `0x8005F900` and then to the "player alive"
/// test `0x80052030`. If every occupied slot passes, it stops sound `0x93` on
/// all of them, arms the `+0x3D0` timer with `0x28` and advances `+0x360`.
///
/// # Original
/// - Ghidra: `FUN_80670030` at `0x80670030` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670030_FUN_80670030.c`
///
/// # Arguments
/// * `this` - live Lemmy-ball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May stop sound id `0x93` on up to four player handles, writes `+0x3D0` and
/// increments the `+0x360` state word.
///
/// # Safety
/// `this` must be live and `0x8066FC10`/`0x8005F900` must accept the actor and
/// slot index.
///
/// # Confidence
/// high - the two passes, the four-slot bound and both stores are literal.
pub unsafe fn arm_timer_after_player_checks_80670030(this: usize) {
    let mut all_alive = true;
    for slot in 0..4u32 {
        if abi_call2!(crate::platform::rel(0x8066_FC10), this, slot) != 0 {
            let player = abi_call1!(0x8005_F900, slot);
            if platform::call1(0x8005_2030, player) == 0 {
                all_alive = false;
            }
        }
    }
    if all_alive {
        for slot in 0..4u32 {
            if abi_call2!(crate::platform::rel(0x8066_FC10), this, slot) != 0 {
                let player = abi_call1!(0x8005_F900, slot);
                abi_call2!(0x8005_2170, player, 0x93);
            }
        }
        DaCastleKokoopaDemo2nd::at(this).set_unk_3d0(0x28);
        let frame = DActor::at(this).action_state() as i32;
        DActor::at(this).set_action_state((frame + 1) as u32);
    }
}

/// Tears down a Lemmy-ball helper object, then optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80670300` at `0x80670300` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670300_FUN_80670300.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `free` - when positive, release `this` through `0x802B9280`.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls the destructor helper `0x8015F800(this, 0)` and, when `free > 0`, the
/// allocation free `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object.
///
/// # Confidence
/// high - the guards and both calls are literal.
pub unsafe fn teardown_helper_object_80670300(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Walks the `+0x30` child chain and returns the first parent with a live child.
///
/// Each step reads the child at `node + 0x30`, dispatches the child's virtual
/// `+0xC` predicate and, when it is nonzero, returns the parent `node`.
/// Otherwise it descends. After five probes the C recurses on the fifth child.
///
/// # Original
/// - Ghidra: `FUN_80670440` at `0x80670440` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670440_FUN_80670440.c`
///
/// # Arguments
/// * `this` - head of the chain.
///
/// # Returns
/// The node whose child passed the predicate, or the result of the recursive
/// descent when five consecutive children fail.
///
/// # Side effects
/// Calls up to five virtual `+0xC` predicates.
///
/// # Safety
/// Every `+0x30` link must be zero or point to a readable object whose first
/// word is a vtable.
///
/// # Confidence
/// medium - the unrolled probes and recursion are literal; the argument of the
/// virtual call is dropped by Ghidra and assumed to be the child.
pub unsafe fn find_ancestor_with_child_80670440(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let child = Rec80670440Node::at(node).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        // inferred: the predicate receives the child as `this`; Ghidra prints
        // the indirect call with no arguments.
        // observed: `lwz r12,0xc(r12)`: the entry is read from the vtable.
        if abi_call1!(platform::read_u32(vtable + 0x0C) as usize, child) != 0 {
            return node;
        }
        node = Rec80670440Node::at(node).unk_30() as usize;
    }
    platform::in_frame(crate::platform::rel(0x8067_0440u32), || find_ancestor_with_child_80670440(node))
}

/// Compares the object's class/name string with a caller-supplied name.
///
/// Both strings are trimmed at the first `':'` and the residual parts are
/// compared with `0x802E1AB4` (`strcmp`). The object's own name comes from its
/// virtual `+0x20` accessor.
///
/// # Original
/// - Ghidra: `FUN_80670520` at `0x80670520` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670520_FUN_80670520.c`
///
/// # Arguments
/// * `this` - object whose vtable at `+0x00` exposes the name accessor.
/// * `name` - NUL-terminated name to compare.
///
/// # Returns
/// `true` when the trimmed names are equal.
///
/// # Side effects
/// Calls the virtual `+0x20` accessor and `0x802E1C40` twice (`strchr`).
///
/// # Safety
/// `this` and `name` must be readable and the accessor must return a valid C
/// string.
///
/// # Confidence
/// medium - the C strings and both calls are literal; the `+0x20` accessor is
/// an inferred name getter and Ghidra drops its `this` argument.
pub unsafe fn compare_name_suffix_80670520(this: usize, name: usize) -> bool {
    let separator = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let wanted = if separator != 0 { separator + 1 } else { name };

    let accessor = object_method(this, 0x20);
    let own = abi_call1!(accessor, this) as usize;

    let own_separator = abi_call2!(0x802E_1C40, own, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_separator + 1, wanted) == 0
}

/// Re-enables the two scene controllers and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8066F9D0` at `0x8066F9D0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066f9d0_FUN_8066f9d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Runs `0x8001CD10` and then `0x8005CA50(0x80429C94, 1)`.
///
/// # Safety
/// The-scene global `0x80429C94` must be initialised.
///
/// # Confidence
/// high - the two calls and the constant return are literal.
pub unsafe fn end_player_control_demo_8066f9d0() -> u32 {
    platform::call0(0x8001_CD10);
    abi_call2!(0x8005_CA50, platform::read_u32(0x8042_9C94), 1);
    1
}

/// Counts down the placement timer and starts the sort pass at zero.
///
/// # Original
/// - Ghidra: `FUN_8066FD60` at `0x8066FD60` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066fd60_FUN_8066fd60.c`
///
/// # Arguments
/// * `actor` - live object; timer `+0x3D0`, phase `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D0`; at zero runs the sort/spread pass `0x8066FA10` and
/// advances `+0x360`.
///
/// # Safety
/// `actor` must be live; `0x8066FA10` needs the four player actors placed.
///
/// # Confidence
/// medium - the timer, the phase step and the call target are literal; the
/// sort body `0x8066FA10` is a paired-single reconstruction that stays
/// untranslated, so it is called by address.
pub unsafe fn count_down_placement_timer_8066fd60(actor: usize) {
    let remaining = DaCastleKokoopaDemo2nd::at(actor).unk_3d0() - 1;
    DaCastleKokoopaDemo2nd::at(actor).set_unk_3d0(remaining);
    if remaining == 0 {
        // partial: 0x8066FA10 is the GQR-rejected four-player sort pass.
        platform::call1(crate::platform::rel(0x8066_FA10), actor as u32);
        DActor::at(actor).set_action_state(((DActor::at(actor).action_state() as i32) + 1) as u32);
    }
}

/// Resamples the per-player ordering table and the two position spreads.
///
/// Phase 1 fills `this+0x420..0x42C` from `0x8005F900(slot)`, compacting live
/// entries into `r25` while `r26` writes the zeroes at their natural index. A
/// descending bubble sort then orders the four words by `*(f32*)(entry+0xAC)`.
/// The tail writes `this+0x400+4k` and `this+0x410+4k` from the 96-unit spread
/// and calls `0x80052080` per entry.
///
/// # Original
/// - Ghidra: `FUN_8066fa10` at `0x8066FA10` (508 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066fa10_FUN_8066fa10.c`
///
/// # Arguments
/// * `this` - actor: player count `+0x3FC`, slot words `+0x420..0x42C`,
///   position spread `+0x400 + 4k`, scale spread `+0x410 + 4k`, entry pointer
///   `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four slot words, up to four spread pairs, and calls `0x80052080` once
/// per player with `(entry, &spread, 0x807C9030)`.
///
/// # Safety
/// `this` must be a live actor, `[0x80429CA0]` must hold the player count, and
/// every entry returned by `0x8005F900` must be a live object with a readable
/// `+0xAC`.
///
/// # Confidence
/// medium - every phase, branch and store is literal, including the `r25`/`r26`
/// compaction asymmetry; the contract of `0x80052080` is not visible in this
/// REL.
pub unsafe fn sort_players_by_x_set_targets_8066fa10(this: usize) {
    let count = platform::read_u32(0x8042_9CA0); // player count
    let mut slot = 0usize;
    let mut compact = this; // r25: only advances on a live slot
    let mut natural = this; // r26: always advances
    while slot < 4 {
        let player = abi_call1!(0x8005_F900, slot);
        if player == 0 {
            Rec8066fa10Natural::at(natural).set_unk_420(0);
        } else {
            let again = abi_call1!(0x8005_F900, slot);
            Rec8066fa10Compact::at(compact).set_unk_420(again);
            compact += 4;
        }
        slot += 1;
        natural += 4;
    }

    // observed: the sort restarts at `this` on every pass and runs `3 - i`
    // comparisons, so the tail of the table is revisited.
    let mut pass = 0usize;
    while pass < 3 {
        let mut remaining = 3 - pass;
        let mut cursor = this;
        while remaining != 0 {
            let lower = Rec8066fa10Cursor::at(cursor).unk_424() as usize;
            let upper = Rec8066fa10Cursor::at(cursor).unk_420() as usize;
            if lower != 0
                && upper != 0
                && Rec8066fa10Lower::at(lower).unk_ac() < Rec8066fa10Upper::at(upper).unk_ac()
            {
                Rec8066fa10Cursor::at(cursor).set_unk_420(lower as u32);
                Rec8066fa10Cursor::at(cursor).set_unk_424(upper as u32);
            }
            remaining -= 1;
            cursor += 4;
        }
        pass += 1;
    }

    let span = platform::read_f32(crate::platform::rel(0x807C_902C)); // 96.0
    let half_span = span * platform::read_f32(crate::platform::rel(0x807C_9064)); // 48.0
    let eight = platform::read_f32(crate::platform::rel(0x807C_9068)); // 8.0
    let mut index = 0u32;
    while (index as i32) < count as i32 {
        let base = DaCastleKokoopaDemo2nd::at(this).unk_3fc() - half_span;
        let step = span / (count as i32).wrapping_add(1) as f32;
        let sample = (index + 1) as f32;
        let step_scale = span / count as f32;
        platform::write_f32(this + DaCastleKokoopaDemo2nd::OFFSET_UNK_400 + index as usize * 4, step * sample + base);
        let lift = platform::read_f32(
            DaCastleKokoopaDemo2nd::at(this).unk_430() as usize + 0xAC,
        ) + eight
            - span;
        platform::write_f32(
            this + DaCastleKokoopaDemo2nd::OFFSET_UNK_410 + index as usize * 4,
            step_scale * sample + lift,
        );
        // unknown: 0x80052080(entry, &spread, 2.0) is not visible in this REL.
        abi_call3!(
            0x8005_2080,
            platform::read_u32(this + DaCastleKokoopaDemo2nd::OFFSET_UNK_420 + index as usize * 4),
            this + DaCastleKokoopaDemo2nd::OFFSET_UNK_400 + index as usize * 4,
            crate::platform::rel(0x807C_9030u32)
        );
        index += 1;
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806705e0` at `0x806705E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806705e0_FUN_806705e0.c`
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
/// - Ghidra: `FUN_806705e0` at `0x806705E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806705e0_FUN_806705e0.c`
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
pub unsafe fn call_interface_slot_18_806705e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80670610` at `0x80670610` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670610_FUN_80670610.c`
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
/// - Ghidra: `FUN_80670610` at `0x80670610` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670610_FUN_80670610.c`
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
pub unsafe fn call_interface_slot_24_80670610(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
