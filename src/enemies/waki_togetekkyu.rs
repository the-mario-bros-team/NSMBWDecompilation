//! `daWakiTogetekkyu_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 31: box-iron-machine / warp-cannon actors and effect helpers
// (0x8074E120..0x8074FF90)
//
// This window contains two named BRRES users and the unnamed spawner object
// that feeds them:
//
// * `0x8074E120` allocates a 0x3A0-byte spawner. Its methods count and respawn
//   actors of type 0x59 or 0x156 depending on the mode word at `+0x39C`.
// * `0x8074E8D0` loads `g3d/box_iron_machine.brres` for the actor whose update
//   body is `0x8074E7D0` and whose hit effect is `0x8074E980`.
// * `0x8074EDB0` constructs the warp cannon; `0x8074F1A0` loads
//   `g3d/warp_cannon.brres`, its unnamed clip and the `language`/`number`
//   panes. The surrounding bodies handle capture checks, player masks and the
//   three effect phases started at `0x8074FC20`, `0x8074FDF0`, `0x8074FF90`.
//
// All addresses are analysis addresses under synthetic base 0x80600000.
// ---------------------------------------------------------------------------

use crate::game::layouts::{DBase, DBaseActor, DaWakiTogetekkyu};

/// Class vtable installed at +0x60 by da_waki_togetekkyu_c_class_init.
const CLASS_VT: usize = 0x8081_1E44;
/// Float added to the actor x position before the type 0x59 and 0x156 spawns (waki_togetekkyu_spawn_0x59_8074e4b0, waki_togetekkyu_spawn_0x156_8074e520).
const SPAWN_X_OFFSET: usize = 0x807C_E69C;
/// Four u32 spawn flag words indexed by (flags >> 10) and 0xC for the 0x156 spawn (waki_togetekkyu_spawn_0x156_8074e520).
const SPAWN_FLAGS_TABLE: usize = 0x807C_E6A0;

/// Allocates the unnamed 0x3A0-byte actor spawner.
///
/// # Original
/// `FUN_8074E120`, `0x8074E120`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e120_FUN_8074e120.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x3A0` bytes, runs the shared base constructor, installs vtable
/// `0x80811E44` and zeroes the respawn timer at `+0x394`.
///
/// # Safety
/// The heap and the shared base constructor `0x80064110` must be ready.
///
/// # Confidence
/// high - allocation, vtable and timer store are explicit; the spawner role is
/// `// inferred:` from its methods at `0x8074E2F0..0x8074E520`.
pub unsafe fn da_waki_togetekkyu_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3A0) as usize;
    let object_spawner = DaWakiTogetekkyu::at(object as usize);
    let object_fbase = DBase::at(object as usize);
    if object != 0 {
        // observed: Ghidra prints `func_0x80064110()` without a `this`
        // argument; the sibling constructors pass the new object.
        abi_call1!(0x8006_4110, object);
        object_fbase.set_unk_60(crate::platform::rel(CLASS_VT as u32));
        object_spawner.set_respawn_timer(0);
    }
    object
}


/// Seeds the spawner retry timer from the low byte of the actor flags.
///
/// # Original
/// `FUN_8074E2F0`, `0x8074E2F0`, 36 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e2f0_FUN_8074e2f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object from [`da_waki_togetekkyu_c_class_init`]; flags word `+0x04`, timer `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `(flags & 0xFF) * 0x1E` to `+0x394`; when that product is zero the
/// timer is set to `0xB4` instead.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the whole body is two stores and one zero test.
pub unsafe fn waki_togetekkyu_seed_retry_timer_8074e2f0(actor: usize) {
    let spawner = DaWakiTogetekkyu::at(actor);
    let timer = (spawner.unk_4() & 0xFF) * 0x1E;
    spawner.set_respawn_timer((timer) as i32);
    if timer == 0 {
        spawner.set_respawn_timer(0xB4);
    }
}

/// Ticks the spawner timer and requests a respawn when it expires.
///
/// # Original
/// `FUN_8074E280`, `0x8074E280`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e280_FUN_8074e280.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - spawner object; mask `+0x398`, timer `+0x394`, mode `+0x39C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Counts live actors through [`waki_togetekkyu_count_watched_8074e320`] and evaluates the bit test
/// `(v >> 1) - (v & stored) < 0` where `v` is the XOR of the new and stored
/// masks `+0x398`. On a true result it decrements the timer; when the timer
/// drops below one it calls [`waki_togetekkyu_spawn_for_mode_8074e460`] and reseeds through
/// [`waki_togetekkyu_seed_retry_timer_8074e2f0`].
///
/// # Safety
/// `actor` must be live and the actor manager initialised.
///
/// # Confidence
/// high - the bit expression is kept exactly as in the C; the call sites lose
/// their argument in Ghidra, so `actor` is threaded through explicitly.
pub unsafe fn waki_togetekkyu_tick_respawn_8074e280(actor: usize) {
    let spawner = DaWakiTogetekkyu::at(actor);
    let new_mask = crate::platform::in_frame(crate::platform::rel(0x8074_E320u32), || waki_togetekkyu_count_watched_8074e320(actor));
    let current = spawner.stored_mask();
    let difference = current ^ new_mask;
    // observed: `(int)(((int)v >> 1) - (v & stored)) < 0` is reproduced
    // unchanged; its exact mask semantics are not named here.
    let overlap = ((difference as i32) >> 1).wrapping_sub((difference & current) as i32);
    if overlap < 0 {
        let timer = spawner.respawn_timer() - 1;
        spawner.set_respawn_timer((timer) as i32);
        if timer < 1 {
            crate::platform::in_frame(crate::platform::rel(0x8074_E460u32), || waki_togetekkyu_spawn_for_mode_8074e460(actor));
            waki_togetekkyu_seed_retry_timer_8074e2f0(actor);
        }
    }
}

/// Counts the actors that the spawner mode currently watches.
///
/// # Original
/// `FUN_8074E320`, `0x8074E320`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e320_FUN_8074e320.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - spawner object; mode word `+0x39C`.
///
/// # Returns
/// The count produced by the selected recursive counter.
///
/// # Side effects
/// Mode `0` calls `0x8074E380`; mode `1` calls `0x8074E3F0`. Both write through
/// the stack counter passed as the second argument.
///
/// # Safety
/// `actor` must be live and the actor manager initialised.
///
/// # Confidence
/// high - the two modes, the zero initialiser and the returned stack word are
/// explicit; the callees remain address-only helpers.
pub unsafe fn waki_togetekkyu_count_watched_8074e320(actor: usize) -> u32 {
    let spawner = DaWakiTogetekkyu::at(actor);
    let mut count = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mode = spawner.mode();
    if mode == 0 {
        abi_call3!(
            crate::platform::rel(0x8074_E380),
            actor,
            (count.as_mut_ptr() as *mut u32) as u32,
            0
        );
    } else if mode == 1 {
        abi_call3!(
            crate::platform::rel(0x8074_E3F0),
            actor,
            (count.as_mut_ptr() as *mut u32) as u32,
            0
        );
    }
    *count
}

/// Spawns one actor for the current spawner mode.
///
/// # Original
/// `FUN_8074E460`, `0x8074E460`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e460_FUN_8074e460.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - spawner object; mode word `+0x39C`.
///
/// # Returns
/// The spawned actor's address, or `0` for any other mode: the original keeps
/// the callee's `r3` in `r4` and returns it (`mr r4,r3` / `mr r3,r4`), and only
/// sets `r4 = 0` before the dispatch.
///
/// # Side effects
/// Mode `0` calls `0x8074E4B0`, mode `1` calls `0x8074E520`. Each spawns one
/// actor through the main.dol factory `0x80064610`.
///
/// # Safety
/// `actor` must be live and the actor manager initialised.
///
/// # Confidence
/// high - dispatch and the two addresses are explicit; the callees' `r3` is
/// forwarded as the result.
pub unsafe fn waki_togetekkyu_spawn_for_mode_8074e460(actor: usize) -> u32 {
    let spawner = DaWakiTogetekkyu::at(actor);
    let mode = spawner.mode();
    if mode == 0 {
        crate::platform::in_frame(crate::platform::rel(0x8074_E4B0u32), || waki_togetekkyu_spawn_0x59_8074e4b0(actor))
    } else if mode == 1 {
        crate::platform::in_frame(crate::platform::rel(0x8074_E520u32), || waki_togetekkyu_spawn_0x156_8074e520(actor))
    } else {
        0
    }
}

/// Spawns the `0x59`-family actor just above the spawner.
///
/// # Original
/// `FUN_8074E4B0`, `0x8074E4B0`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e4b0_FUN_8074e4b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - spawner object; flags `+0x04`, position `+0xAC..+0xB4`.
///
/// # Returns
/// The spawned actor: the original returns the factory's `r3` unchanged (the
/// export drops it).
///
/// # Side effects
/// Builds the position `(x + 0x807CE69C, y, z)`, derives the spawn flags from
/// the actor flags word and calls the main.dol factory `0x80064610` with type
/// `0x59`.
///
/// # Safety
/// `actor` must be live; the factory expects the usual actor-manager state.
///
/// # Confidence
/// high - every argument, shift and constant is visible; the type `0x59` is
/// kept as an address-only actor id.
pub unsafe fn waki_togetekkyu_spawn_0x59_8074e4b0(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let spawner = DaWakiTogetekkyu::at(actor);
    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_f32(crate::platform::rel(SPAWN_X_OFFSET)) + body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let flags = spawner.unk_4();
    let spawn_flags =
        ((flags >> 8) & 0x30) | ((flags >> 0x10) & 3) | 0x1000_0000 | 0x1000;
    abi_call5!(
        0x8006_4610,
        0x59,
        spawn_flags,
        position.as_mut_ptr() as u32,
        0,
        0
    )
}

/// Spawns the `0x156`-family actor just above the spawner.
///
/// # Original
/// `FUN_8074E520`, `0x8074E520`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e520_FUN_8074e520.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - spawner object; flags `+0x04`, position `+0xAC..+0xB4`.
///
/// # Returns
/// The spawned actor: the original returns the factory's `r3` unchanged.
///
/// # Side effects
/// Reads the spawn flags from the table at `0x807CE6A0` using
/// `(flags >> 10) & 0xC`, then calls `0x80064610` with type `0x156`.
///
/// # Safety
/// `actor` must be live; the factory expects the usual actor-manager state.
///
/// # Confidence
/// high - the table lookup, type and position are explicit.
pub unsafe fn waki_togetekkyu_spawn_0x156_8074e520(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let spawner = DaWakiTogetekkyu::at(actor);
    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_f32(crate::platform::rel(SPAWN_X_OFFSET)) + body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let index = ((spawner.unk_4() >> 10) & 0xC) as usize;
    let spawn_flags = platform::read_u32(crate::platform::rel(SPAWN_FLAGS_TABLE) + index);
    abi_call5!(
        0x8006_4610,
        0x156,
        spawn_flags,
        position.as_mut_ptr() as u32,
        0,
        0
    )
}

/// Counts the children of type `0x59` hanging off a chain head.
///
/// Each `0x80162D50(0x59, head)` call returns the next child; when non-null the
/// counter is incremented and the walk recurses with that child as the new
/// head. The `actor` argument is unused by the body.
///
/// # Original
/// - Ghidra: `FUN_8074e380` at `0x8074E380` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e380_FUN_8074e380.c`
///
/// # Arguments
/// * `_actor` - unused receiver.
/// * `count_out` - pointer to the running count, incremented in place.
/// * `head` - current chain head.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `*count_out`; recurses once per child.
///
/// # Safety
/// `count_out` must be writable and `head` a valid chain node or zero.
///
/// # Confidence
/// high - the child type, the increment and the recursion are literal.
pub unsafe fn waki_togetekkyu_count_0x59_chain_8074e380(_actor: usize, count_out: usize, head: u32) {
    let child = abi_call2!(0x8016_2D50, 0x59, head) as usize;
    if child != 0 {
        let count = platform::read_i32(count_out) + 1;
        platform::write_i32(count_out, count);
        crate::platform::in_frame(crate::platform::rel(0x8074_E380u32), || waki_togetekkyu_count_0x59_chain_8074e380(_actor, count_out, child as u32));
    }
}

/// Counts a tree/list chain recursively through `0x80162D50`.
///
/// Walks the child chain: asks `0x80162D50(0x156, node)` for the next node,
/// increments the caller's counter and recurses. The counter is passed by
/// pointer, so the total is written exactly once per visited child.
///
/// # Original
/// - Ghidra: `FUN_8074e3f0` at `0x8074E3F0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e3f0_FUN_8074e3f0.c`
///
/// # Arguments
/// * `owner` - opaque first argument, forwarded unchanged on recursion.
/// * `count` - pointer to the `s32` counter.
/// * `node` - current chain node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Increments `*count` once per child and recurses.
///
/// # Safety
/// `count` must point to a writable `s32`; every node returned by `0x80162D50`
/// must be a valid chain node.
///
/// # Confidence
/// medium - the recursion, the `0x156` query id and the counter update are
/// literal; `0x80162D50` has no export, so its `(kind, node) -> next` contract
/// is `// inferred:` from this loop.
pub unsafe fn waki_togetekkyu_count_0x156_chain_8074e3f0(owner: u32, count: usize, node: u32) {
    let next = abi_call2!(0x8016_2D50, 0x156u32, node);
    if next != 0 {
        platform::write_i32(count, platform::read_i32(count) + 1);
        crate::platform::in_frame(crate::platform::rel(0x8074_E3F0u32), || waki_togetekkyu_count_0x156_chain_8074e3f0(owner, count, next));
    }
}
