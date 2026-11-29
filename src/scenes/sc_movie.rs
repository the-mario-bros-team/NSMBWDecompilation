//! `dScMovie_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the movie-scene screen in place.
///
/// # Original
/// - Ghidra: `FUN_807b4de0` at `0x807b4de0` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4de0_FUN_807b4de0.c`
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800E19B0`, installs vtable `0x8081FC90` at
/// `+0x60`, registers the eight-entry parameter table `0x8081FB00` at `+0x74`,
/// publishes `+0x7C` in `0x8042A008`, builds the `0xCC` member with
/// `0x80197300`, replaces its vtable with `0x8081FD40`/`0x8081FCE0`, builds the
/// four-entry, seven-slot callback array at `+0x130` with `0x802DC9A0`, calls
/// `0x80275570`, writes `7`/`1` at `+0x120`/`+0x124`, publishes the object in
/// `0x8042A1B8` and stores `actor + 0x74` at `+0x70`.
///
/// # Safety
/// `actor` must point to at least `0x138` writable bytes and the NW4R/resource
/// managers must be initialised.
///
/// # Confidence
/// medium - every store and call argument is literal; the class identity is
/// `// unknown:` (the nearest strings are `Env_movie` and `MovieScene` in
/// [`fn_807b5c60`], which calls this constructor's neighbours), and the meaning
/// of `0x802DC9A0` (callback-array builder) is `// inferred:`.
pub unsafe fn fn_807b4de0(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_FC90));
    abi_call3!(0x8015_F600, actor + 0x74, crate::platform::rel(0x8081_FB00u32), 8);
    platform::write_u32(0x8042_A008, (actor + 0x7C) as u32);

    let sound = platform::read_u32(0x8042_A488) as usize;
    abi_call3!(
        0x8019_7300,
        actor + 0xCC,
        1,
        platform::read_u32(sound + 0x5BC)
    );
    platform::write_u32(actor + 0xCC, crate::platform::rel(0x8081_FD40));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x130,
        crate::platform::rel(0x807B_4ED0u32),
        crate::platform::rel(0x807B_4EE0u32),
        4,
        7
    );
    abi_call3!(0x8027_5570, actor + 0xCC, 0, 5);
    platform::write_u32(actor + 0x120, 7);
    platform::write_u32(actor + 0x124, 1);
    platform::write_u32(actor + 0xCC, crate::platform::rel(0x8081_FCE0));
    platform::write_u32(0x8042_A1B8, actor as u32);
    platform::write_u32(actor + 0x70, (actor + 0x74) as u32);
    actor
}
