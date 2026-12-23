//! `daEnJimenPakkun_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `0x778`-byte `daEnJimenFPakkun_c`-family actor.
///
/// The class vtable `0x80B504F8` follows the state vtable `0x80B504AC` of the
/// adjacent table at `0x80A90740`, so the class label is `// inferred:`.
///
/// # Original
/// - Ghidra: `FUN_80a90b40` at `0x80A90B40` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90b40_FUN_80a90b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x778` bytes and runs every embedded constructor.
///
/// # Safety
/// The allocator and the embedded constructors must be callable.
///
/// # Confidence
/// high - the size, vtable and every call are explicit.
pub unsafe fn da_en_jimen_pakkun_c_class_init() -> usize {
    let actor = call1(FN_801628C0, 0x778) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, VT_8030448C as u32);
        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(DAT_80B330E0) as u32);
        platform::write_u32(actor + 0x5BC, VT_803295D8 as u32);
        platform::write_u32(actor + 0x5C0, 0);
        platform::write_u32(actor + 0x5C4, 0);
        call1(FN_8016A5E0, (actor + 0x5C8) as u32);
        platform::write_u32(actor + 0x5BC, VT_80329518 as u32);
        platform::write_u32(actor + 0x5E4, 0);
        call1(FN_8008C200, (actor + 0x5E8) as u32);
        call1(FN_8008C200, (actor + 0x68C) as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(VT_80B504F8) as u32);
    }
    actor
}

/// Spawns the three-layer fire effect selected by the attack side.
///
/// `+0x774` indexes 12-byte records at `0x80B2E9C0`; each record is three `u32`
/// layer counts. Every positive count produces one `0x80078470` request with
/// the layer index and the count in the low byte.
///
/// # Original
/// - Ghidra: `FUN_80a90c20` at `0x80A90C20` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90c20_FUN_80a90c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnJimenFPakkun_c` actor whose position is the effect origin.
///
/// # Side effects
/// Emits up to three effect requests; reads the module table only.
///
/// # Safety
/// The effect manager at `0x80429DD0` must be initialised.
///
/// # Confidence
/// medium - the three layer calls are explicit, but the layer meaning of
/// `0x80078470` is inferred from the call shape because it has no export.
pub unsafe fn fn_80a90c20(actor: usize) {
    let record = platform::read_u32(actor + 0x774) as usize * 0xC;
    let count0 = platform::read_u32(crate::platform::rel(DAT_80B2E9C0) + record);
    let count1 = platform::read_u32(crate::platform::rel(DAT_80B2E9C0) + record + 4);
    let count2 = platform::read_u32(crate::platform::rel(DAT_80B2E9C0) + record + 8);

    let x = read_f32(actor + 0x754) as f64;
    let y = read_f32(actor + 0x758) as f64;
    let manager = platform::read_u32(0x8042_9DD0);

    if (count0 as i32) > 0 {
        call5_f64x2(FN_80078470, x, y, manager, 0, count0 & 0xFF);
    }
    if (count1 as i32) > 0 {
        call5_f64x2(FN_80078470, x, y, manager, 1, count1 & 0xFF);
    }
    if (count2 as i32) > 0 {
        call5_f64x2(FN_80078470, x, y, manager, 2, count2 & 0xFF);
    }
}

/// Second copy of the common state callback at [`s_f_state_id_da_en_jimen_f_pakkun_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80a91280` at `0x80A91280` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91280_FUN_80a91280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - `fState` record.
/// * `mode` - positive values request the second engine callback.
///
/// # Returns
/// The same state pointer.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record when non-zero.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_jimen_f_pakkun_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_jimen_pakkun_destruct(state: u32, mode: i32) -> u32 {
    if state != 0 {
        call2(FN_8015F800, state, 0);
        if mode > 0 {
            call1(FN_802B9280, state);
        }
    }
    state
}

/// Third copy of the common state callback at [`s_f_state_id_da_en_jimen_f_pakkun_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80a912e0` at `0x80A912E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a912e0_FUN_80a912e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - `fState` record.
/// * `mode` - positive values request the second engine callback.
///
/// # Returns
/// The same state pointer.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record when non-zero.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_jimen_f_pakkun_destruct`].
pub unsafe fn fn_80a912e0(state: u32, mode: i32) -> u32 {
    if state != 0 {
        call2(FN_8015F800, state, 0);
        if mode > 0 {
            call1(FN_802B9280, state);
        }
    }
    state
}

/// Constant producer: returns the table at `0x803534AC`.
///
/// # Original
/// - Ghidra: `FUN_80a91340` at `0x80A91340` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91340_FUN_80a91340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x803534AC`, a `main.dol` data table.
///
/// # Side effects
/// None.
///
/// # Safety
/// Always safe: no memory is touched.
///
/// # Confidence
/// high - one literal return.
pub unsafe fn return_data_803534ac_80a91340() -> usize {
    0x8035_34AC
}

/// Constant producer: returns the table at `0x8035346C`.
///
/// # Original
/// - Ghidra: `FUN_80a91350` at `0x80A91350` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91350_FUN_80a91350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x8035346C`, a `main.dol` data table.
///
/// # Side effects
/// None.
///
/// # Safety
/// Always safe: no memory is touched.
///
/// # Confidence
/// high - one literal return.
pub unsafe fn return_data_8035346c_80a91350() -> usize {
    0x8035_346C
}

/// Walks up to five `+0x30` owner links and returns the first node whose
/// parent satisfies the virtual `+0xC` query.
///
/// Each test asks the parent (`node + 0x30`) through its vtable slot `+0xC`
/// and returns the current node when the answer is non-zero. After five
/// failed tests the function recurses on the next parent. This is the same
/// unrolled walker as [`fn_80a8e9d0`].
///
/// # Original
/// - Ghidra: `FUN_80a91440` at `0x80A91440` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91440_FUN_80a91440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - chain node.
///
/// # Returns
/// The matching node, or the tail reached by the recursion.
///
/// # Side effects
/// None; the query is read-only.
///
/// # Safety
/// The `+0x30` chain and every vtable must be live.
///
/// # Confidence
/// high - the five unrolled tests and the recursion tail are explicit.
pub unsafe fn fn_80a91440(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let parent = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(parent) as usize;
        if call1(
            platform::read_u32(vtable + 0xC) as usize,
            parent as u32,
        ) != 0
        {
            return current;
        }
        current = parent;
    }
    platform::in_frame(crate::platform::rel(0x80A9_1440u32), || fn_80a91440(current))
}

/// Compares the class name after the last `:` with the requested suffix.
///
/// `0x802E1C40` is a `strchr`-like search for `':'` (character `0x3A`); the
/// object's name comes from its vtable slot `+0x20`, and `0x802E1AB4` is the
/// `strcmp`-like compare. When the object name has no colon the original still
/// passes `result + 1`; that is preserved.
///
/// # Original
/// - Ghidra: `FUN_80a91520` at `0x80A91520` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91520_FUN_80a91520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - object whose `vtable+0x20` returns its name.
/// * `name` - requested name.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both strings and the object's vtable must be valid.
///
/// # Confidence
/// high - the two string helpers and the compare are explicit.
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_is_same_name(this: usize, name: usize) -> bool {
    let colon = call2(FN_802E1C40, name as u32, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };
    let vtable = platform::read_u32(this) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, this as u32) as usize;
    let own_colon = call2(FN_802E1C40, own as u32, 0x3A) as usize;
    call2(FN_802E1AB4, (own_colon + 1) as u32, tail as u32) == 0
}

/// Third `0x802DCBFC` state trampoline, `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a915e0` at `0x80A915E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a915e0_FUN_80a915e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Fourth `0x802DCBFC` state trampoline, `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a91610` at `0x80A91610` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a91610_FUN_80a91610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
