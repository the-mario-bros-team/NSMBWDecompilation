//! `daEnBossKoopaDemoPeach_c`: 1 function.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Per-frame handler that steps two embedded controllers and fires a state
/// notification when the `+0x588` clip has finished.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2cc60`, address `0x80C2CC60`, size 152 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2cc60_FUN_80c2cc60.c`.
///
/// # Arguments
/// * `actor` - actor with the animation pair `+0x548`/`+0x5C0` and the clip
///   object `+0x588`.
///
/// # Side effects
/// Steps both controllers, tests `0x80169020(+0x588)` and
/// `0x80166F20(+0x5C0, 0)`, writes the "done" byte `+0x634 = 1`, and sends
/// the state descriptor `0x80C6F1B0` through class slot `+0xD4`.
///
/// # Safety
/// Both controller objects and the class vtable must be initialized.
///
/// # Confidence
/// high - every slot, offset and store is literal.
pub unsafe fn fn_80c2cc60(actor: usize) {
    vcall1(actor + 0x548, 0x1C, (actor + 0x548) as u32);
    vcall1(actor + 0x5C0, 0x14, (actor + 0x5C0) as u32);

    if platform::call1(0x8016_9020, (actor + 0x588) as u32) != 0
        && platform::call2(0x8016_6F20, (actor + 0x5C0) as u32, 0) != 0
    {
        platform::write_u8(actor + 0x634, 1);
        class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_F1B0));
    }
}
