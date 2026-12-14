//! `daEnZoom_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// --- 132b.7 `0x80B2A360` four-player x-band occupancy flag ------------------

/// Raises the scene occupancy byte when a player stands in the actor's x band.
///
/// The band is `[x, x + 16.0 * *(f32 *)(this + 0x524)]`. The scene manager's
/// `+0x909CB` byte is cleared first. Unless the game mode reads `1`, and when
/// the mode manager's `+0x120C..+0x120E` triple reads `(1, 4, 0)`, the four
/// player objects are scanned: each live player whose `+0x152C` coordinate lies
/// inside the band (inclusive on both edges) increments a counter, and any hit
/// sets the occupancy byte to `1`. The function always returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80b2a360` at `0x80B2A360` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b2a360_FUN_80b2a360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the band owner; `+0xAC` x origin, `+0x524` the `f32` band scale.
///
/// # Returns
/// Always `1` (the raw `addi r3,r0,1` after the epilogue target).
///
/// # Side effects
/// Clears and may set `*(u8 *)(0x80429DD0 + 0x909CB)` and calls the player
/// accessor `0x8005F900` four times.
///
/// # Safety
/// The two `main.dol` globals `0x80429DD0` and `0x8042A1C8` must be initialised
/// and the four player slots may be null.
///
/// # Confidence
/// medium - the whole control flow is literal (the stream computes
/// `clz(mode-1)`, so the body is skipped exactly for mode `1`), but the roles of
/// `+0x909CB` (scene occupancy) and `+0x120C..+0x120E` (mode triple) live in
/// `main.dol` and are `// inferred:` from their constants.
pub unsafe fn fn_80b2a360(this: usize) -> u32 {
    let low = read_f32(this + 0xAC);
    let high = low + read_f32(crate::platform::rel(0x80B3_2DB0)) * read_f32(this + 0x524);

    // inferred: `0x80429DD0 + 0x909CB` is a scene "player inside band" byte.
    let stage = platform::read_u32(0x8042_9DD0) as usize;
    platform::write_u8(stage + 0x909CB, 0);

    if call0_ret_u32(W150_FN_8005FFB0) != 1 {
        // inferred: `0x8042A1C8 + 0x120C..0x120E` selects the mode in which the
        // band test runs; the three bytes must read 1, 4, 0.
        let manager = platform::read_u32(0x8042_A1C8) as usize;
        if platform::read_u8(manager + 0x120C) == 1
            && platform::read_u8(manager + 0x120D) == 4
            && platform::read_u8(manager + 0x120E) == 0
        {
            let mut inside = 0u32;
            for slot in 0..4u32 {
                let player = call1(FN_8005F900, slot) as usize;
                if player != 0 {
                    let x = read_f32(player + 0x152C);
                    if x >= low && x <= high {
                        inside += 1;
                    }
                }
            }
            if inside != 0 {
                // observed 0x80B2A46C: the original reloads the scene pointer
                // from 0x80429DD0 for this second store.
                let stage_now = platform::read_u32(0x8042_9DD0) as usize;
                platform::write_u8(stage_now + 0x909CB, 1);
            }
        }
    }
    1
}
