//! `daEnLargeBarnar_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Arms the actor's animation holder with a zero blend, a `0x5A` timer and
/// mode 1.
///
/// # Original
/// - Ghidra: `FUN_80ab6f30` at `0x80AB6F30` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6f30_FUN_80ab6f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0xBE8`-byte actor whose holder is at `+0x5F8`.
///
/// # Side effects
/// Calls `0x80167B20(0.0, actor + 0x5F8, 0)`, writes `u16 0x5A` at `+0x994`
/// and word `1` at `+0x360`.
///
/// # Safety
/// `actor` and its holder must be valid.
///
/// # Confidence
/// high - the constant, the three-argument call and both stores are literal.
pub unsafe fn da_en_large_barnar_initialize_state_fire(actor: usize) {
    call3_f64(
        FN_80167B20,
        read_f32(crate::platform::rel(DAT_80B2FDE0)) as f64,
        (actor + 0x5F8) as u32,
        0,
    );
    platform::write_u16(actor + 0x994, 0x5A);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}


/// Allocates and constructs the `0xBE8`-byte actor whose sub-objects own the
/// `+0x524..+0xBE4` block.
///
/// # Original
/// - Ghidra: `FUN_80ab6bd0` at `0x80AB6BD0` (384 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6bd0_FUN_80ab6bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The `mr r3,r28` before the
///   epilogue is the return of the freshly allocated actor.
///
/// # Returns
/// The constructed `0xBE8`-byte actor (`r3` at the epilogue), or `0` when the
/// allocation fails.
///
/// # Side effects
/// Runs the base constructors, installs vtable `0x80B33F5C`, initialises four
/// holder sub-objects (`+0x544`, `+0x5B4`, `+0x744`, `+0x86C`, `+0x998`,
/// `+0xAC0`), then installs the final vtable `0x80B55AB0`.
///
/// # Safety
/// The allocator, base constructor and registration helpers must be callable;
/// the returned object is heap memory.
///
/// # Confidence
/// high - all sizes, vtables, offsets and store values are literal. The
/// export prints `0x80094E80()` without an argument; the receiver is the
/// allocation in `r3`, as in every other constructor in this file.
pub unsafe fn da_en_large_barnar_c_class_init() -> usize {
    let base = call1(FN_801628C0, 0x0BE8) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B3_3F5C));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);

        call1(FN_80169CD0, (base + 0x544) as u32);
        platform::write_u32(base + 0x584, 0);
        platform::write_u32(base + 0x588, 0x8032_95D8);
        platform::write_u32(base + 0x58C, 0);
        platform::write_u32(base + 0x590, 0);
        call1(FN_8016A5E0, (base + 0x594) as u32);
        platform::write_u32(base + 0x588, 0x8032_9578);
        platform::write_u32(base + 0x5B0, 0);

        call1(FN_80169CD0, (base + 0x5B4) as u32);
        platform::write_u32(base + 0x5F4, 0);
        platform::write_u32(base + 0x5F8, 0x8032_95D8);
        platform::write_u32(base + 0x5FC, 0);
        platform::write_u32(base + 0x600, 0);
        call1(FN_8016A5E0, (base + 0x604) as u32);
        platform::write_u32(base + 0x5F8, 0x8032_9578);
        platform::write_u32(base + 0x620, 0);

        call1(FN_8007F7A0, (base + 0x62C) as u32);
        call1(FN_802D7AA0, (base + 0x744) as u32);
        platform::write_u32(base + 0x744, 0x8032_9958);
        platform::write_u32(base + 0x858, 0);
        platform::write_u32(base + 0x85C, 0);
        platform::write_u8(base + 0x860, 0);
        platform::write_u8(base + 0x861, 0);
        platform::write_u32(base + 0x864, 0);
        platform::write_u32(base + 0x868, 0);
        call1(FN_802D7AA0, (base + 0x86C) as u32);
        platform::write_u32(base + 0x86C, 0x8032_9958);

        platform::write_u32(base + 0x980, 0);
        platform::write_u32(base + 0x984, 0);
        platform::write_u8(base + 0x988, 0);
        platform::write_u8(base + 0x989, 0);
        platform::write_u32(base + 0x98C, 0);
        platform::write_u32(base + 0x990, 0);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B5_5AB0));

        call1(FN_802D7AA0, (base + 0x998) as u32);
        platform::write_u32(base + 0x998, 0x8032_9958);
        platform::write_u32(base + 0xAAC, 0);
        platform::write_u32(base + 0xAB0, 0);
        platform::write_u8(base + 0xAB4, 0);
        platform::write_u8(base + 0xAB5, 0);
        platform::write_u32(base + 0xAB8, 0);
        platform::write_u32(base + 0xABC, 0);

        call1(FN_802D7AA0, (base + 0xAC0) as u32);
        platform::write_u32(base + 0xAC0, 0x8032_9958);
        platform::write_u32(base + 0xBD4, 0);
        platform::write_u32(base + 0xBD8, 0);
        platform::write_u8(base + 0xBDC, 0);
        platform::write_u8(base + 0xBDD, 0);
        platform::write_u32(base + 0xBE0, 0);
        platform::write_u32(base + 0xBE4, 0);
    }
    base
}

/// Two-argument destructor forwarder for the `0xBE8`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_80ab6df0` at `0x80AB6DF0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6df0_FUN_80ab6df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object being destroyed.
///
/// # Side effects
/// Calls `0x802DCBFC(object, &0x80B2FDB0)`.
///
/// # Safety
/// `object + 0x348` must be readable and the selected 12-byte record live.
///
/// # Confidence
/// high - `r4 = 0x80B2FDB0`, `r0 = *(object + 0x348)`, `mulli r0,r0,12`,
/// `add r12,r4,r0`, `bl 0x802DCBFC` are all literal.
pub unsafe fn fn_80ab6df0(object: u32) {
    // observed 0x80AB6DF8..0x80AB6E10: index +0x348, table 0x80B2FDB0 in r4.
    let _ = interface_call2::<u32>(
        crate::platform::rel(0x80B2_FDB0),
        object,
        (platform::read_u8(object as usize + 0x348) as u32).wrapping_mul(12),
        crate::platform::rel(0x80B2_FDB0),
    );
}

/// Full destructor for the `0xBE8`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_80ab7210` at `0x80AB7210` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7210_FUN_80ab7210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object to tear down (may be null).
/// * `free_flag` - positive values free the allocation.
///
/// # Returns
/// `actor`, or 0 when the input was null.
///
/// # Side effects
/// Releases the four compound sub-objects at `+0xAC0`, `+0x998`, `+0x86C`
/// and `+0x744`, then the holder block at `+0x524..+0x62C`.
///
/// # Safety
/// `actor` must be a valid instance or null; every holder must have been
/// constructed.
///
/// # Confidence
/// high - all four repeated teardown groups and the final holder releases are
/// literal. The export's per-group non-null tests are redundant (the address
/// `actor + offset` cannot be null for a live object) and are not repeated.
pub unsafe fn fn_80ab7210(actor: usize, free_flag: i32) -> usize {
    if actor != 0 {
        for offset in [0xAC0usize, 0x998, 0x86C, 0x744] {
            platform::write_u32(actor + offset, 0x8032_9958);
            call1(FN_8016D4B0, (actor + offset) as u32);
            call2(FN_802D7B20, (actor + offset) as u32, 0);
        }
        call2(FN_8007F810, (actor + 0x62C) as u32, 0xFFFF_FFFF);
        call2(FN_801676A0, (actor + 0x5F8) as u32, 0xFFFF_FFFF);
        call2(FN_80169D20, (actor + 0x5B4) as u32, 0xFFFF_FFFF);
        call2(FN_801676A0, (actor + 0x588) as u32, 0xFFFF_FFFF);
        call2(FN_80169D20, (actor + 0x544) as u32, 0xFFFF_FFFF);
        call2(FN_80069060, (actor + 0x524) as u32, 0xFFFF_FFFF);
        call2(FN_80095130, actor as u32, 0);
        if free_flag > 0 {
            call1(FN_80162920, actor as u32);
        }
    }
    actor
}

/// Third state-table normaliser of the `0x80AB0000` bucket.
///
/// # Original
/// - Ghidra: `FUN_80ab7570` at `0x80AB7570` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7570_FUN_80ab7570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object, or null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)`, then `0x802B9280(state)` when `mode > 0`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - byte-identical to [`fn_80ab4fc0`] and [`s_f_state_virtual_id_da_en_land_barrel_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_large_barnar_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Fourth state-table normaliser of the `0x80AB0000` bucket.
///
/// # Original
/// - Ghidra: `FUN_80ab75d0` at `0x80AB75D0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab75d0_FUN_80ab75d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object, or null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)`, then `0x802B9280(state)` when `mode > 0`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_virtual_id_da_en_large_barnar_destruct`].
pub unsafe fn fn_80ab75d0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Returns the static descriptor table at `0x80B6E994`.
///
/// # Original
/// - Ghidra: `FUN_80ab7630` at `0x80AB7630` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7630_FUN_80ab7630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The BSS address `0x80B6E994`. The table's contents are not named by the
/// export.
///
/// # Side effects
/// None; the address is a link-time constant.
///
/// # Safety
/// The returned address is only valid while the module's BSS is mapped.
///
/// # Confidence
/// high - the returned address is literal.
pub unsafe fn fn_80ab7630() -> usize {
    crate::platform::rel(0x80B6_E994)
}

/// Returns the static descriptor table at `0x80B6E954`.
///
/// # Original
/// - Ghidra: `FUN_80ab7640` at `0x80AB7640` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7640_FUN_80ab7640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The BSS address `0x80B6E954`.
///
/// # Side effects
/// None; the address is a link-time constant.
///
/// # Safety
/// The returned address is only valid while the module's BSS is mapped.
///
/// # Confidence
/// high - the returned address is literal.
pub unsafe fn fn_80ab7640() -> usize {
    crate::platform::rel(0x80B6_E954)
}

/// Walks up to five `+0x30` parent links while each parent's vtable `+0x0C`
/// predicate returns zero, then recurses.
///
/// # Original
/// - Ghidra: `FUN_80ab7730` at `0x80AB7730` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7730_FUN_80ab7730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - object whose `+0x30` word starts the chain.
///
/// # Returns
/// The first chain node whose predicate returns non-zero, or the result of
/// recursing once the five-link window is exhausted.
///
/// # Side effects
/// Up to five virtual predicate calls plus one recursive descent; no stores.
///
/// # Safety
/// The chain must terminate (the original has no cycle guard either); every
/// `+0x30` word and vtable must be readable.
///
/// # Confidence
/// medium - the five-link unrolled window and the recursive fallback are
/// literal; the `+0x30` role is inferred from the repeated access.
pub unsafe fn fn_80ab7730(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let child = platform::read_u32(node + 0x30) as usize;
        let test = platform::read_u32(platform::read_u32(child) as usize + 0xC) as usize;
        if call1(test, child as u32) != 0 {
            return node;
        }
        node = child;
    }
    // observed 0x80AB77E4/0x80AB77E8: the recursive call is entered with
    // `lwz r3,0x30(r31)`, i.e. the sixth link, not the fifth.
    platform::in_frame(crate::platform::rel(0x80AB_7730u32), || {
        fn_80ab7730(platform::read_u32(node + 0x30) as usize)
    })
}

/// Reports whether the object's virtual name ends with the same
/// `:`-separated suffix as a candidate name.
///
/// The virtual getter at vtable `+0x20` returns the object's own name; both
/// names are cut at their last `':'` (`0x802E1C40`) and compared with
/// `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80ab7810` at `0x80AB7810` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7810_FUN_80ab7810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object whose vtable `+0x20` returns its name.
/// - `name`: candidate name, with or without a `Class:` prefix.
///
/// # Returns
/// `true` when the suffix after the last `':'` of both names is identical.
///
/// # Side effects
/// One virtual call; the names are only read.
///
/// # Safety
/// `this` must have a readable vtable whose `+0x20` slot is callable, and both
/// names must be valid NUL-terminated strings.
///
/// # Confidence
/// high - the two `strrchr` calls, the `+1` skips and the `strcmp` are literal.
pub unsafe fn s_f_state_id_da_en_large_barnar_is_same_name(this: usize, name: usize) -> bool {
    let mut wanted = name;
    let colon = call2(FN_802E1C40, name as u32, 0x3A);
    if colon != 0 {
        wanted = colon as usize + 1;
    }

    let vtable = platform::read_u32(this) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, this as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, wanted as u32) == 0
}

/// 48-byte argument-swapping forwarder: `0x802DCBFC(second, second, first)`.
///
/// `interface_call` models the hidden-`r12` this-adjustment from the
/// `addi r12,r5,K` offset in the body.
///
/// # Original
/// - Ghidra: `FUN_80ab78d0` at `0x80AB78D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab78d0_FUN_80ab78d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: state object base, passed as the third argument.
/// - `second`: argument forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_large_barnar_execute_state(first: u32, second: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Byte-identical copy of [`s_f_state_id_da_en_large_barnar_execute_state`]: the second 48-byte
/// argument-swapping forwarder of the same descriptor block.
///
/// # Original
/// - Ghidra: `FUN_80ab7900` at `0x80AB7900` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7900_FUN_80ab7900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: state object base, passed as the third argument.
/// - `second`: argument forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is identical to [`s_f_state_id_da_en_large_barnar_execute_state`].
pub unsafe fn s_f_state_id_da_en_large_barnar_finalize_state(first: u32, second: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
