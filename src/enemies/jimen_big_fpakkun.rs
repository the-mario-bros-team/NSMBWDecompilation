//! `daEnJimenBigFpakkun_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `kurage` actor (`0x780` bytes).
///
/// The class vtable `0x80B4FB18` is installed last; the intermediate
/// `0x8030448C` is the base-actor vtable. The constructor also sets up the
/// model holder at `+0x524`, the animation holders at `+0x584`/`+0x5BC`, the
/// auxiliary pair at `+0x5C8`, two `0x8008C200` sub-objects and the `u16 3` at
/// `+0x77A`.
///
/// The export prints `0x80094E80` without arguments; the base constructor
/// call sites elsewhere in this file pass the new actor. // inferred: dropped
/// receiver.
///
/// # Original
/// - Ghidra: `FUN_80a8ebd0` at `0x80A8EBD0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ebd0_FUN_80a8ebd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x780` bytes and runs every holder constructor.
///
/// # Safety
/// The allocator and the embedded constructors must be callable.
///
/// # Confidence
/// high - the allocation size, both vtables and every sub-object call are
/// explicit; only the base-constructor receiver is inferred.
pub unsafe fn da_en_jimen_big_fpakkun_c_class_init() -> usize {
    let actor = call1(FN_801628C0, 0x780) as usize;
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
        platform::write_u32(actor + 0x60, crate::platform::rel(VT_80B4FB18) as u32);
        platform::write_u16(actor + 0x77A, 3);
    }
    actor
}

/// Unlinks the three embedded sub-objects of a `0x780`-byte jellyfish actor.
///
/// `0x8008C380` is a list-node unlink: it clears the `+0xA2` flag and repairs
/// the `+0x10`/`+0x14` neighbour links. The three targets are the base-actor
/// object at `+0x148` and the two `0x8008C200` holders created by
/// [`da_en_jimen_big_pakkun_c_class_init`]/[`da_en_jimen_f_pakkun_c_class_init`] at `+0x5E8`/`+0x68C`.
///
/// # Original
/// - Ghidra: `FUN_80a8f2f0` at `0x80A8F2F0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8f2f0_FUN_80a8f2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x780`-byte jellyfish-family actor being torn down.
///
/// # Side effects
/// Three list unlinks; the nodes are detached from the global list.
///
/// # Safety
/// All three sub-objects must be live and linked.
///
/// # Confidence
/// high - the three receivers and the unlink helper are explicit.
pub unsafe fn fn_80a8f2f0(actor: usize) {
    // observed: three absolute calls on +0x148, +0x5E8 and +0x68C.
    call1(FN_8008C380, (actor + 0x148) as u32);
    call1(FN_8008C380, (actor + 0x5E8) as u32);
    call1(FN_8008C380, (actor + 0x68C) as u32);
}

/// Rebuilds the actor matrix and steps the turn calculation.
///
/// The export shows `0x8002F3F0()` with no argument. Its `main.dol` body takes
/// the actor in `r3`, so the receiver is `// inferred:` to be the same actor.
///
/// # Original
/// - Ghidra: `FUN_80a8f330` at `0x80A8F330` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8f330_FUN_80a8f330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - jellyfish-family actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the holder transform and `+0x164/+0x168`.
///
/// # Safety
/// The actor, its holder and the two `main.dol` helpers must be valid.
///
/// # Confidence
/// medium - the first receiver is inferred from the callee body, not printed.
pub unsafe fn fn_80a8f330(actor: usize) {
    call1(FN_8002F3F0, actor as u32);
    call1(FN_8002F540, actor as u32);
}

/// Requests sound id `0x1AC` at the actor position.
///
/// `0x8006A4B0` copies the 16-byte position block at `+0xAC` into a scratch
/// buffer; `0x80197F00` then submits `(manager, 0x1AC, position, 0)`, the same
/// shape used by the wave-26 damage helpers.
///
/// # Original
/// - Ghidra: `FUN_80a8f470` at `0x80A8F470` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8f470_FUN_80a8f470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose position is the sound origin.
///
/// # Side effects
/// Submits one sound request; fills a stack scratch buffer.
///
/// # Safety
/// The sound manager at `0x80429D5C` and the position block must be valid.
///
/// # Confidence
/// high - the whole call chain and the id are explicit.
pub unsafe fn fn_80a8f470(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x1AC,
        position.as_ptr() as u32,
        0,
    );
}
