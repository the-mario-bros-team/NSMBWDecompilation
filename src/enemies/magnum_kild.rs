//! `daEnMagnumKild_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `daEnKiller_c` actor (size `0xE48`).
///
/// Besides the usual class vtable (`0x80B54118`) and sub-objects, this
/// constructor zeroes a fifteen-word block at `+0x550..+0x58C` and builds two
/// fixed-capacity containers with [`FN_802DC9A0`]:
///
/// | offset | element size | count | constructor | destructor |
/// |---|---:|---:|---|---|
/// | `+0x60C` | `0x40` | `0x10` | `0x80169CD0` | `0x80169D20` |
/// | `+0xBB8` | `0x0C` | `0x10` | `0x80A2FC50` | `0x80A00200` |
/// | `+0xC90` | `0x0C` | `0x10` | `0x80A2FC50` | `0x80A00200` |
///
/// The Ghidra output expands the first zero-fill into a partially unrolled
/// eight-word loop; the net effect is exactly fifteen zero words, reproduced
/// here as a range loop.
///
/// # Original
/// - Ghidra: `FUN_80aab210` at `0x80AAB210` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab210_FUN_80aab210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory, zeroes fields, and builds three containers.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]; the container constructors
/// receive function pointers that must be valid.
///
/// # Confidence
/// high - allocation size, vtable, offsets and constructor arguments are
/// explicit; class identity comes from the adjacent `daEnKiller_c` table.
pub unsafe fn alloc_killer_actor() -> usize {
    let base = call1(FN_801628C0, 0xE48) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B5_4118));
        call1(FN_80069020, (base + 0x528) as u32);
        platform::write_u32(base + 0x544, 0);
        platform::write_u32(base + 0x548, 0);
        platform::write_u32(base + 0x54C, 0);
        let mut off = 0x550;
        while off < 0x58C {
            platform::write_u32(base + off, 0);
            off += 4;
        }
        call1(FN_80169CD0, (base + 0x58C) as u32);
        call1(FN_80169CD0, (base + 0x5CC) as u32);
        call5(
            FN_802DC9A0,
            (base + 0x60C) as u32,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            0x10,
        );
        call1(FN_80168D10, (base + 0xA0C) as u32);
        platform::write_u32(base + 0xA0C, crate::platform::rel(0x80B3_30E0));
        call1(FN_8007F7A0, (base + 0xA60) as u32);
        call5(
            FN_802DC9A0,
            (base + 0xBB8) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            0x10,
        );
        call5(
            FN_802DC9A0,
            (base + 0xC90) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            0x10,
        );
    }
    base
}
