//! `daEnWaterBubbleBullet_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame step that saves the velocity triple, moves, and restores it.
///
/// The holder's `+0x1C` slot runs first, then `0x8006CD40(actor)`. The
/// `+0xE8`..`+0xF0` triple is copied to `+0x5E0`..`+0x5E8`, the ground test
/// `0x80096E60(actor)` runs, and the triple is copied back. A zero `+0x5F8`
/// latch is set when the test answered zero and clears `+0x5BC`, `+0x5C8` and
/// `+0x5D4`; an already-set latch instead ends the actor with
/// `0x80064D10(actor, 1)` when the test answered non-zero.
///
/// # Original
/// - Ghidra: `FUN_80b21df0` at `0x80B21DF0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b21df0_FUN_80b21df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x600`-byte `waterbubble` actor.
///
/// # Side effects
/// Moves the actor, writes `+0x5E0..+0x5E8`, `+0x5F8`, `+0x5BC`, `+0x5C8` and
/// `+0x5D4`, and may end the actor.
///
/// # Safety
/// The holder must be constructed and `actor` live.
///
/// # Confidence
/// medium - the save/restore pairs and both latch branches are literal; the
/// meaning of `0x80096E60`'s answer is `// inferred:` from the branch.
pub unsafe fn fn_80b21df0(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(W94_FN_8006CD40, actor as u32);

    platform::write_u32(actor + 0x5E0, crate::game::layouts::DBaseActor::at(actor as usize).speed().x().to_bits());
    platform::write_u32(actor + 0x5E4, crate::game::layouts::DBaseActor::at(actor as usize).speed().y().to_bits());
    platform::write_u32(actor + 0x5E8, crate::game::layouts::DBaseActor::at(actor as usize).speed().z().to_bits());
    let grounded = call1(W94_FN_80096E60, actor as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(actor + 0x5E0)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(actor + 0x5E4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(actor + 0x5E8)));

    if platform::read_u32(actor + 0x5F8) == 0 {
        if grounded == 0 {
            platform::write_u32(actor + 0x5F8, 1);
            platform::write_u32(actor + 0x5BC, 0);
            platform::write_u32(actor + 0x5C8, 0);
            platform::write_u32(actor + 0x5D4, 0);
        }
    } else if grounded != 0 {
        call2(W94_FN_80064D10, actor as u32, 1);
    }
}
