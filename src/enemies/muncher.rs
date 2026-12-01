//! `daEnBlackPakkun_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame step of the `0x600`-byte actor.
///
/// Walks the player list (`0x801625B0`/`0x801625D0`) and classifies the last
/// node's `+0x554` word as `2` (non-zero) or `1` (zero); an empty list leaves
/// `0`. Classification `2` re-seeds the three `+0xDC..+0xE4` words with `1.0`
/// and, for variant `1`, stops the `+0x5BC` animation. Classification `0`
/// runs the scene cell submit `0x800777B0`, the probe [`fn_80a1bb30`], the
/// frame seed [`fn_80a1b910`] and then switches to the `Move` descriptor
/// `0x80B6F658` through the class vtable slot `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_80a1bbd0` at `0x80A1BBD0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1bbd0_FUN_80a1bbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x600`-byte actor; `+0x5F4` selects the variant, `+0x5E8`/
///   `+0x5EC` hold the probe point, `+0x38F` the side byte.
///
/// # Side effects
/// Three word writes, a player-list walk, and up to four calls.
///
/// # Safety
/// The player list must be well formed and the class vtable readable.
///
/// # Confidence
/// medium - every operand is literal; the export assigns the classification on
/// every node (so only the last node's word survives), and that shape is kept
/// rather than "fixed".
pub unsafe fn fn_80a1bbd0(actor: usize) {
    let mut classification = 0u32;
    let mut node = call0_ret_u32(FN_801625B0) as usize;
    while node != 0 {
        let flag = platform::read_u32(node + 0x554);
        let sign = ((flag.wrapping_neg() | flag) as i32) >> 31;
        classification = (1 - sign) as u32;
        node = call1(W71_FN_801625D0, node as u32) as usize;
    }

    if classification == 2 {
        let one = read_f32(crate::platform::rel(W100_DAT_80B2B590)).to_bits();
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(one));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(one));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(one));
        if platform::read_i32(actor + 0x5F4) == 1 {
            call3_f64(
                FN_80166EF0,
                read_f32(crate::platform::rel(W100_DAT_80B2B58C)) as f64,
                (actor + 0x5BC) as u32,
                0,
            );
        }
    }

    if classification == 0 {
        call4(
            W76_FN_800777B0,
            platform::read_u32(DAT_80429DD0),
            (read_f32(actor + 0x5E8) as i32 as u32) & 0xFFFF,
            ((-read_f32(actor + 0x5EC)) as i32 as u32) & 0xFFFF,
            crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        );
        fn_80a1bb30(actor);
        fn_80a1b910(actor);

        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let switch = platform::read_u32(vtable + 0xD4) as usize;
        // inferred: the class vtable slot +0xD4 selects the state descriptor.
        call2(switch, actor as u32, crate::platform::rel(W100_DAT_80B6F658) as u32);
    }
}
