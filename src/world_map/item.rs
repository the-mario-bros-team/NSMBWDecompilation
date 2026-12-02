//! `daWmItem_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the `0x210`-byte `I_kinoko` item actor.
///
/// # Original
/// - Ghidra: `FUN_80767240` at `0x80767240` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80767240_FUN_80767240.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls the `0x8006C6D0` base constructor, installs vtable `0x80815DB8`,
/// initialises the manager `+0x128`, the animation manager `+0x144` and the
/// animation object `+0x184` (vtable `0x807E3E98`), builds the `+0x1C8`
/// animation slot with `+0x1D4` sub-object, clears `+0x1F0`/`+0x208`, and
/// copies the spawn-parameter nibble (`actor[+4] & 0xF`) into `+0x20C`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, offset and callee address is literal.
pub unsafe fn fn_80767240(actor: usize) -> usize {
    abi_call1!(0x8006_C6D0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_5DB8));
    abi_call1!(0x8006_9020, actor + 0x128);
    abi_call1!(0x8016_9CD0, actor + 0x144);
    abi_call1!(0x8016_8D10, actor + 0x184);
    platform::write_u32(actor + 0x1BC, 0);
    platform::write_u32(actor + 0x184, crate::platform::rel(0x807E_3E98));
    platform::write_u32(actor + 0x1C0, 0);
    platform::write_u32(actor + 0x1C4, 0);
    platform::write_u32(actor + 0x1C8, 0x8032_95D8);
    platform::write_u32(actor + 0x1CC, 0);
    platform::write_u32(actor + 0x1D0, 0);
    abi_call1!(0x8016_A5E0, actor + 0x1D4);
    platform::write_u32(actor + 0x1C8, 0x8032_9548);
    platform::write_u32(actor + 0x1F0, 0);
    platform::write_u8(actor + 0x208, 0);
    platform::write_u32(actor + 0x20C, platform::read_u32(actor + 4) & 0xF);
    actor
}

/// Releases the `I_kinoko` item actor.
///
/// # Original
/// - Ghidra: `FUN_80767300` at `0x80767300` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80767300_FUN_80767300.c`
///
/// # Arguments
/// * `actor` - the actor, or `0`.
/// * `free` - positive to release the storage through `0x80162920`.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Releases `+0x1C8`, `+0x184`, `+0x144`, `+0x128` and the base object in that
/// order, then optionally frees `actor`.
///
/// # Safety
/// `actor` must be a live actor when non-zero.
///
/// # Confidence
/// high - the null guard, the five releases and the free gate are literal.
pub unsafe fn fn_80767300(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8016_6A70, actor + 0x1C8, 0xFFFF_FFFF);
        if actor + 0x184 != 0 {
            abi_call2!(0x8016_8D80, actor + 0x184, 0);
        }
        abi_call2!(0x8016_9D20, actor + 0x144, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x128, 0xFFFF_FFFF);
        abi_call2!(0x8006_C7F0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Starts the `I_kinoko` item actor.
///
/// # Original
/// - Ghidra: `FUN_80767390` at `0x80767390` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80767390_FUN_80767390.c`
///
/// # Arguments
/// * `actor` - the actor built by [`fn_80767240`].
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Resets the position from the three constants `0x807CEF98`/`9C`/`A0`, loads
/// the model ([`fn_807675a0`]), tints variant `5` with `0x807CEFA4`, and arms
/// the state bytes `+0x208..+0x20B` plus the animation words `+0x200`/`+0x204`.
///
/// # Safety
/// `actor` must be live and the model resources loadable.
///
/// # Confidence
/// high - every constant, store and call is literal.
pub unsafe fn fn_80767390(actor: usize) -> u32 {
    platform::write_u32(actor + 0xAC, platform::read_u32(crate::platform::rel(0x807C_EF98)));
    platform::write_u32(actor + 0xB0, platform::read_u32(crate::platform::rel(0x807C_EF9C)));
    platform::write_u32(actor + 0xB4, platform::read_u32(crate::platform::rel(0x807C_EF98)));
    platform::write_u32(actor + 0x1F4, platform::read_u32(crate::platform::rel(0x807C_EFA0)));
    platform::write_u32(actor + 0x1F8, platform::read_u32(crate::platform::rel(0x807C_EFA0)));
    platform::write_u32(actor + 0x1FC, platform::read_u32(crate::platform::rel(0x807C_EFA0)));
    crate::platform::in_frame(crate::platform::rel(0x8076_75A0u32), || fn_807675a0(actor));
    if platform::read_i32(actor + 0x20C) == 5 {
        let tint = platform::read_u32(crate::platform::rel(0x807C_EFA4));
        platform::write_u32(actor + 0xDC, tint);
        platform::write_u32(actor + 0xE0, tint);
        platform::write_u32(actor + 0xE4, tint);
    }
    platform::write_u8(actor + 0x208, 1);
    platform::write_u8(actor + 0x209, 0);
    platform::write_u8(actor + 0x20A, 0);
    platform::write_u8(actor + 0x20B, 0);
    platform::write_u32(actor + 0x200, 2);
    platform::write_u32(actor + 0x204, 2);
    1
}

/// Loads the `I_kinoko_*` model, clip and `stok_wait` animation.
///
/// The path is the concatenation of `0x80815D54`, the variant name from the
/// `0x80815C98` table and `0x80815D5C`. The clip name comes from `0x80815CC8`,
/// the overlay from the `SI_kinoko_*` table at `0x80815D38`, and the base clip
/// is the `stok_wait` string at `0x80815D78`. Variants `0` and `5` additionally
/// bind the `I_kinoko_switch` pane `0x80815D88`.
///
/// # Original
/// - Ghidra: `FUN_807675a0` at `0x807675A0` (664 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807675a0_FUN_807675a0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r29,r3` right after it is the actor, and the epilogue `bl`
///   passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the mushroom actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the file handles `+0x1BC` and `+0x1C0`, the pane `+0x1C4`, binds the
/// animation object `+0x184`, and plays the overlay at `0x807CEF98` (variant
/// `5` uses the `0x807CEFA8` rate instead).
///
/// # Safety
/// `actor` must be live and the resources must exist.
///
/// # Confidence
/// medium - the tables and calls are literal; the 100-byte path buffer is
/// rebuilt from `0x800046B4` + three `0x802E1A68` appends, and the two
/// single-element holders follow the same pattern as [`fn_8076a560`].
pub unsafe fn fn_807675a0(actor: usize) {
    let variant = platform::read_i32(actor + 0x20C) as usize;

    abi_call5!(
        0x8006_90C0,
        actor + 0x128,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let mut path = crate::platform::GuestLocal::new( [0u8; 100]);
    abi_call3!(0x8000_46B4, path.as_mut_ptr() as u32, 0, 100);
    abi_call3!(0x802E_1A68, path.as_mut_ptr() as u32, crate::platform::rel(0x8081_5D54u32), 99);
    abi_call3!(
        0x802E_1A68,
        path.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_5C98) + variant * 4),
        99
    );
    abi_call3!(0x802E_1A68, path.as_mut_ptr() as u32, crate::platform::rel(0x8081_5D5Cu32), 99);

    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(crate::platform::rel(0x8081_5C98) + variant * 4),
        path.as_mut_ptr() as u32
    )]);
    platform::write_u32(actor + 0x1BC, file[0]);

    let model = abi_call2!(
        0x8023_9E30,
        file.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_5CC8) + variant * 4)
    );
    let mut model_holder = crate::platform::GuestLocal::new( [model]);
    // inferred: 0x23 is the pane id used by the two switch variants, 0x20 the
    // plain body variants.
    let pane_id = if variant == 0 || variant == 5 { 0x23 } else { 0x20 };
    abi_call6!(
        0x8016_9D90,
        actor + 0x144,
        model_holder.as_mut_ptr() as u32,
        actor + 0x128,
        pane_id,
        1,
        0
    );

    platform::write_u32(
        actor + 0x1C0,
        abi_call3!(
            0x800D_F180,
            platform::read_u32(0x8042_A038) + 4,
            platform::read_u32(crate::platform::rel(0x8081_5D38) + variant * 4),
            crate::platform::rel(0x8081_5D68u32)
        ),
    );
    let clip = abi_call2!(0x8023_A0B0, actor + 0x1C0, crate::platform::rel(0x8081_5D78u32));
    let mut clip_holder = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x184,
        model_holder.as_mut_ptr() as u32,
        clip_holder.as_mut_ptr() as u32,
        actor + 0x128,
        0
    );
    abi_call4!(
        0x8016_51F0,
        actor + 0x184,
        actor + 0x144,
        clip_holder.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_EFA0)),
        (actor + 0x144) as u32,
        (actor + 0x184) as u32,
    );

    if variant == 0 || variant == 5 {
        let pane = abi_call2!(0x8023_A200, (actor + 0x1BC) as u32, crate::platform::rel(0x8081_5D88u32));
        platform::write_u32(actor + 0x1C4, pane);
        let mut pane_holder = crate::platform::GuestLocal::new( [pane]);
        abi_call6!(
            0x8016_6830,
            actor + 0x1C8,
            model_holder.as_mut_ptr() as u32,
            pane_holder.as_mut_ptr() as u32,
            actor + 0x128,
            0,
            1
        );
        let rate = if variant == 5 {
            platform::read_f32(crate::platform::rel(0x807C_EFA8))
        } else {
            platform::read_f32(crate::platform::rel(0x807C_EF98))
        };
        abi_call5!(
            0x8016_6BD0,
            actor + 0x1C8,
            actor + 0x144,
            pane_holder.as_mut_ptr() as u32,
            0,
            1
        );
        vmethod1(actor + 0x144, 0x18, (actor + 0x1C8) as u32);
        call_f32_u32x2(0x8016_6EF0, rate, (actor + 0x1C8) as u32, 0);
        call_f32_u32x2(
            0x8016_6F10,
            platform::read_f32(crate::platform::rel(0x807C_EF98)),
            (actor + 0x1C8) as u32,
            0,
        );
    }

    abi_call2!(0x800B_43D0, actor + 0x144, 1);
    abi_call1!(0x8006_90E0, actor + 0x128);
}

/// Switches the item actor to the pending `stok_wait*` animation.
///
/// # Original
/// - Ghidra: `FUN_80767840` at `0x80767840` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80767840_FUN_80767840.c`
///
/// # Arguments
/// * `actor` - the item actor; pending index `+0x204`, latched `+0x200`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Latches `+0x200` and rebinds the `+0x184` animation with the pane from the
/// `0x80815DB0` table.
///
/// # Safety
/// `actor` and its `+0x1C0` model must be live.
///
/// # Confidence
/// high - the latch, the table and the three calls are literal.
pub unsafe fn fn_80767840(actor: usize) {
    let target = platform::read_i32(actor + 0x204);
    if platform::read_i32(actor + 0x200) == target {
        return;
    }
    platform::write_i32(actor + 0x200, target);
    let pane = abi_call2!(
        0x8023_A0B0,
        actor + 0x1C0,
        platform::read_u32(crate::platform::rel(0x8081_5DB0) + (target as usize) * 4)
    );
    let mut pane_holder = crate::platform::GuestLocal::new( [pane]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x184,
        actor + 0x144,
        pane_holder.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_EFA0)),
        (actor + 0x144) as u32,
        (actor + 0x184) as u32,
    );
}

/// Builds the item actor's colour and matrix.
///
/// # Original
/// - Ghidra: `FUN_807678c0` at `0x807678C0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807678c0_FUN_807678c0.c`
///
/// # Arguments
/// * `actor` - the item actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the scale `+0xDC..+0xE4` from `0x807CEFAC` (variant `5` multiplies
/// by `0x807CEFA4` and then by `+0x1F4..+0x1FC`), the matrix `+0x7C` from the
/// position with the `0x807CEFB0` bob on `+0x1F8`, and rebinds `+0x144`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every constant and store is literal; only the `+0x20B` branch that
/// replaces the height with `0x807CEFB4` is `// inferred:` as a flip.
pub unsafe fn fn_807678c0(actor: usize) {
    let base = platform::read_f32(crate::platform::rel(0x807C_EFAC));
    platform::write_f32(actor + 0xDC, base);
    platform::write_f32(actor + 0xE0, base);
    platform::write_f32(actor + 0xE4, base);
    if platform::read_i32(actor + 0x20C) == 5 {
        let tinted = base * platform::read_f32(crate::platform::rel(0x807C_EFA4));
        platform::write_f32(actor + 0xDC, tinted);
        platform::write_f32(actor + 0xE0, tinted);
        platform::write_f32(actor + 0xE4, tinted);
    }
    platform::write_f32(
        actor + 0xDC,
        platform::read_f32(actor + 0xDC) * platform::read_f32(actor + 0x1F4),
    );
    platform::write_f32(
        actor + 0xE0,
        platform::read_f32(actor + 0xE0) * platform::read_f32(actor + 0x1F8),
    );
    platform::write_f32(
        actor + 0xE4,
        platform::read_f32(actor + 0xE4) * platform::read_f32(actor + 0x1FC),
    );
    abi_call2!(0x8016_A150, actor + 0x144, actor + 0xDC);

    let mut z = platform::read_f32(actor + 0xB4);
    if platform::read_u8(actor + 0x20B) != 0 {
        z = platform::read_f32(crate::platform::rel(0x807C_EFB4));
    }
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0)
            + platform::read_f32(crate::platform::rel(0x807C_EFB0)) * platform::read_f32(actor + 0x1F8),
        z,
        (actor + 0x7C) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x144, actor + 0x7C);
    abi_call2!(0x8016_A1A0, actor + 0x144, 0);
}


/// Allocates and constructs the `0x210`-byte `I_kinoko` item actor.
///
/// # Original
/// - Ghidra: `FUN_80767210` at `0x80767210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80767210_FUN_80767210.c`
///
/// # Arguments
/// None. The spawner calls it with no arguments.
///
/// # Returns
/// Nothing; the constructor result is discarded, matching the C.
///
/// # Side effects
/// Calls the allocator `0x801628C0` with size `0x210` and, on success, runs
/// [`fn_80767240`].
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// high - the size and the constructor address are literal.
pub unsafe fn fn_80767210() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x210) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8076_7240u32), || fn_80767240(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}
