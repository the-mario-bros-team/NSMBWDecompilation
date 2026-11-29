//! `daLiftObjbgHMove_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Selects the next pose from the two-word table and republishes the default
/// state.
///
/// # Original
/// `FUN_806CD950`, `0x806CD950`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cd950_FUN_806cd950.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; selection byte `+0x348`, table
///   `+0x9B04`, selector object `+0x9B00`, target pose `+0x9B10`, gate
///   `+0x9B30`, input masks `+0x358`/`+0x35C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the four-word selector record `{index, +0x9B18, table[index],
/// table[next]}`, calls `0x800C0260`, advances `+0x348` when it reports a
/// change, and switches to `0x8082D3D0` when the gate is set and neither input
/// mask overlaps the actor's masks.
///
/// # Safety
/// `actor` must be live and the selector/interface objects valid.
///
/// # Confidence
/// high - both table reads, the index write and the input test are explicit.
pub unsafe fn fn_806cd950(actor: usize) {
    let index = platform::read_u8(actor + 0x348) & 1;
    let next = index as u32 + 1;
    let mut selection = crate::platform::GuestLocal::new( [
        index as u32,
        platform::read_u32(actor + 0x9B18),
        platform::read_u32(actor + 0x9B04 + index as usize * 4),
        platform::read_u32(actor + 0x9B04 + ((next as usize * 4) & 4)),
    ]);
    if abi_call3!(
        0x800C_0260,
        actor + 0x9B00,
        selection.as_mut_ptr() as u32,
        actor + 0x9B10
    ) != 0
    {
        platform::write_u8(actor + 0x348, (next & 1) as u8);
    }
    if platform::read_u32(actor + 0x9B30) != 0 {
        let input_a = platform::read_u32(0x8042_A078 + 4);
        let input_b = platform::read_u32(0x8042_A078);
        if (input_a & platform::read_u32(actor + 0x35C)) == 0
            && (input_b & platform::read_u32(actor + 0x358)) == 0
        {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D3D0));
        }
    }
}
