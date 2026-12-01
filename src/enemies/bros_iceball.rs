//! `daBrosIceball_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Drives the actor's per-frame effect emission.
///
/// # Original
/// - Ghidra: `FUN_80667f60` at `0x80667F60` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80667f60_FUN_80667f60.c`
///
/// # Arguments
/// * `actor` - live actor; height `+0xB0`, limit `+0x3D4`, timer `+0xEC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the two frame helpers `0x8006CE70`/`0x8006CD40`; when the timer is
/// below `0x807C8D14`, the actor is below `+0x3D4` and [`fn_80667d00`] reports
/// contact, it emits the point through [`fn_80667de0`], plays sound cue `0x271`
/// and releases the actor through `0x80162510`.
///
/// # Safety
/// The actor, its sound manager `0x80429D5C` and the effect helpers must be
/// live.
///
/// # Confidence
/// medium - the guard, calls and constants are literal; the meaning of cue
/// `0x271` and of the `+0xEC` timer is `// inferred:`.
pub unsafe fn fn_80667f60(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    abi_call1!(0x8006_CE70, actor);
    abi_call1!(0x8006_CD40, actor);

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_8D14))
        && crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < platform::read_f32(actor + 0x3D4)
    {
        let kind = fn_80667d00(actor);
        if kind != 0 {
            // observed: the C calls the 0x80667DD0 thunk with the contact
            // result as a second argument.
            abi_call2!(crate::platform::rel(0x8066_7DD0), actor, kind);

            let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call4!(
                0x8019_7F00,
                platform::read_u32(0x8042_9D5C),
                0x271,
                sample.as_mut_ptr() as u32,
                0
            );
            abi_call1!(0x8016_2510, actor);
        }
    }
}
