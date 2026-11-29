//! `daWakiKiller_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the proximity cue of the character-matched spawner.
///
/// While any player is inside the rectangle at `+0x3D8`, the frame counter at
/// `+0x3E8` counts down. At `0x1E` the body records the nearest player's
/// height at `+0x3D8`, the constant `0x807CE4D0` at `+0x3DC`, the
/// camera-relative height at `+0x3D4` and queues sound `0x1BD` through
/// `0x80198C30`. At zero it reseeds the counter with `0xF0 + RNG(0x40)` and
/// calls the burst spawn at `0x80748B20`.
///
/// # Original
/// - Ghidra: `FUN_80748d50` at `0x80748D50` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748d50_FUN_80748d50.c`
///
/// # Arguments
/// * `actor` - the owning object; counter `+0x3E8`, cue state `+0x3D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three cue words, calls `0x8006A4B0`, queues sound `0x1BD` and may
/// call `0x80748B20`.
///
/// # Safety
/// `actor` must be live; the sound manager `0x80429D60` must exist.
///
/// # Confidence
/// medium - every guard and store is literal; the export splits
/// `0x80748A50`'s result across a 64-bit temporary, which is written here as
/// the plain boolean it is, and `0x80748B20` is left untranslated (mangled
/// paired-single export) and called by address.
pub unsafe fn fn_80748d50(actor: usize) {
    let mut inside = false;
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 && fn_80748a50(actor, player) != 0 {
            inside = true;
            break;
        }
    }

    if !inside {
        return;
    }

    let counter = platform::read_u16(actor + 0x3E8);
    if counter != 0 {
        platform::write_u16(actor + 0x3E8, counter - 1);
    }

    if platform::read_u16(actor + 0x3E8) == 0x1E {
        // observed: the C reserves 20 bytes of stack for `0x80064740`'s output.
        let mut probe = crate::platform::GuestLocal::new( [0u32; 5]);
        let nearest = abi_call2!(0x8006_4740, actor, probe.as_mut_ptr() as u32) as usize;
        if nearest == 0 {
            return;
        }

        // observed: the three words are contiguous at +0x3D8..+0x3E0.
        platform::write_u32(actor + 0x3D8, platform::read_u32(nearest + 0xB0));
        platform::write_f32(actor + 0x3DC, platform::read_f32(crate::platform::rel(0x807C_E4D0)));
        platform::write_f32(
            actor + 0x3D4,
            platform::read_f32(crate::platform::rel(0x807C_E4F8))
                + platform::read_f32(0x8042_9E38)
                + platform::read_f32(0x8042_9E40),
        );

        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0x3D4);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x1BD,
            position.as_mut_ptr() as u32,
            0
        );
    }

    if platform::read_u16(actor + 0x3E8) == 0 {
        let jitter = abi_call1!(0x800B_2EE0, 0x40) as u16;
        platform::write_u16(actor + 0x3E8, jitter.wrapping_add(0xF0));
        // unknown: 0x80748B20 spawns the `0x7F` effect burst; its export is a
        // mangled paired-single block, so only the call is modelled.
        abi_call1!(crate::platform::rel(0x8074_8B20), actor);
    }
}
