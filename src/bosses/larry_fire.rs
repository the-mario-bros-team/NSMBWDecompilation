//! `daLarryFire_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Resets the Larry actor's collision block and queues sound `0x51D`.
///
/// # Original
/// `FUN_806C2530`, `0x806C2530`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c2530_FUN_806c2530.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live boss actor; vtable `+0x60`, collision sphere `+0x148`,
///   position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x148`, resets `+0x148` through `0x8008C330`, writes `0x10`
/// at `+0x480`, and queues sound `0x51D` at the actor position.
///
/// # Safety
/// `actor` must be live and the vtable valid.
///
/// # Confidence
/// high - every call and the two stores are explicit.
pub unsafe fn fn_806c2530(actor: usize) {
    vmethod0(actor, 0x148);
    abi_call1!(0x8008_C330, actor + 0x148);
    platform::write_u32(actor + 0x480, 0x10);

    let sound_owner = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        sound_owner,
        0x51D,
        position.as_mut_ptr() as u32,
        0
    );
}
