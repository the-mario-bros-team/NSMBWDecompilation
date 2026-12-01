//! `daAwa_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 19: actor constructors and their model loaders
//
// Fifteen heap-allocating actor constructors (`0x801628C0` + `0x80064110`) and
// the fifteen model loaders that publish the matching BRRES resources. Each
// constructor installs a class vtable at `+0x60` and initialises the resource
// block at `+0x394..`; each loader starts that resource accessor, loads one
// BRRES, binds one or more panes/animations, and releases the accessor.
//
// Selection: `functions.tsv` minus every address already present in
// `ledger/functions.csv` and in this file. The only remaining `StateID` table
// (`0x807BD110`, `dWorldSelect_c`) is still rejected for its paired-single
// decompilation failure, so this pass adds constructors and loaders instead.
// The constructors have no class string; their class attribution is
// `// inferred:` from the adjacent loader and its BRRES name.
// ---------------------------------------------------------------------------

/// Allocates `0x440` bytes and constructs the actor whose vtable is
/// `0x807E3DC0`; the adjacent loader names it `waterbubble`.
///
/// # Original
/// `FUN_8064B1C0`, `0x8064B1C0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8064b1c0_FUN_8064b1c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x80169CD0`,
/// `0x80168D10`; writes `+0x60`, `+0x394`, `+0x3B0`, `+0x3B4`, `+0x3F4`,
/// `+0x42C..+0x438`.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation, guard and every store are explicit; the class identity
/// is `// inferred:` from the adjacent `waterbubble` loader.
pub unsafe fn fn_8064b1c0() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by this family.
    let object = abi_call1!(0x8016_28C0, 0x440) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110.
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_3DC0));
        abi_call1!(0x8006_9020, object + 0x394);
        platform::write_u32(object + 0x3B0, 0);
        abi_call1!(0x8016_9CD0, object + 0x3B4);
        abi_call1!(0x8016_8D10, object + 0x3F4);
        platform::write_u32(object + 0x3F4, crate::platform::rel(0x807E_3E98));
        // observed: the C copies three main.dol words and the constant 0x3C.
        platform::write_u32(object + 0x42C, platform::read_u32(0x802F_D328));
        platform::write_u32(object + 0x430, platform::read_u32(0x802F_D32C));
        platform::write_u32(object + 0x434, platform::read_u32(0x802F_D330));
        platform::write_u32(object + 0x438, 0x3C);
    }
    object
}
