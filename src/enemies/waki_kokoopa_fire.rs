//! `daWakiKokoopaFire_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the selection timer and spawns the `0x118` actor at the chosen point.
///
/// When a masking byte at `+0x404` is set and no player is outside the cached
/// rectangle, the timer is reloaded and the frame ends. Otherwise the timer at
/// `+0x3D0` counts down; at zero the player list is sorted (`0x80749750`), a
/// mode is chosen (`0x807498C0`), [`fn_807499d0`] builds the position, the
/// `0x118` spawn runs (`0x807492B0`) and the chosen mode is pushed into the
/// five-word history before the timer reload [`fn_80749710`].
///
/// # Original
/// - Ghidra: `FUN_80749f60` at `0x80749F60` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749f60_FUN_80749f60.c`
///
/// # Arguments
/// * `actor` - the owning object; gate `+0x404`, timer `+0x3D0`, list `+0x3D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the chosen position into the spawned object at `+0x460..+0x468`.
///
/// # Safety
/// `actor` must be live and the cached rectangle populated.
///
/// # Confidence
/// medium - every guard, store and call site is literal; `0x80749750` and
/// `0x807492B0` are left untranslated and are called by address, and
/// `0x807498C0` is declared `void` in its own export although this caller
/// consumes its `r3` result as the chosen mode.
pub unsafe fn fn_80749f60(actor: usize) {
    if platform::read_i32(actor + 0x404) > 0 && fn_807495b0(actor) == 0 {
        fn_807496e0(actor);
        return;
    }

    let timer = platform::read_i32(actor + 0x3D0) - 1;
    platform::write_i32(actor + 0x3D0, timer);
    if timer < 1 {
        // unknown: 0x80749750 sorts the four active players and stores their
        // order; its export is a mangled paired-single block.
        let count = abi_call1!(crate::platform::rel(0x8074_9750), actor);
        platform::write_u32(actor + 0x3D4, count);

        // observed: the callee is declared `void`, yet this caller uses its
        // `r3` as the selection mode, so the address call preserves that.
        let mode = abi_call1!(crate::platform::rel(0x8074_98C0), actor);
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        fn_807499d0(position.as_mut_ptr() as usize, actor, mode);

        // unknown: 0x807492B0 assembles the `0x118` spawn position; declared
        // `void`, but this caller uses `r3` as the spawned object.
        let spawned =
            abi_call2!(crate::platform::rel(0x8074_92B0), actor, position.as_mut_ptr() as u32) as usize;
        if spawned != 0 {
            platform::write_u32(spawned + 0x460, position[0].to_bits());
            platform::write_u32(spawned + 0x464, position[1].to_bits());
            platform::write_u32(spawned + 0x468, position[2].to_bits());
        }

        fn_807496b0(actor, mode);
        fn_80749710(actor);
    }
}
