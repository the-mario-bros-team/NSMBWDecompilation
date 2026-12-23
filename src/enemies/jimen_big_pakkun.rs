//! `daEnJimenBigPakkun_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `0x780`-byte jellyfish-family actor.
///
/// The class vtable `0x80B4FDF0` is installed last, after the base vtable
/// `0x8030448C`; the constructor copies the wave-27 `kurage` layout and writes
/// `u16 3` at `+0x778`.
///
/// # Original
/// - Ghidra: `FUN_80a8f590` at `0x80A8F590` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8f590_FUN_80a8f590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x780` bytes and runs every embedded constructor.
///
/// # Safety
/// The allocator and the embedded constructors must be callable.
///
/// # Confidence
/// high - the size, both vtables and every sub-object call are explicit; the
/// base-constructor receiver is inferred as in the wave-27 constructor.
pub unsafe fn da_en_jimen_big_pakkun_c_class_init() -> usize {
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
        platform::write_u32(actor + 0x60, crate::platform::rel(VT_80B4FDF0) as u32);
        platform::write_u16(actor + 0x778, 3);
    }
    actor
}

/// Second copy of the sound request at [`fn_80a8f470`].
///
/// The export is byte-for-byte the same body: copy `+0xAC`, submit id `0x1AC`
/// with flag `0`.
///
/// # Original
/// - Ghidra: `FUN_80a8fbc0` at `0x80A8FBC0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8fbc0_FUN_80a8fbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose position is the sound origin.
///
/// # Side effects
/// Submits one sound request.
///
/// # Safety
/// The sound manager and the position block must be valid.
///
/// # Confidence
/// high - identical to [`fn_80a8f470`].
pub unsafe fn fn_80a8fbc0(actor: usize) {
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
