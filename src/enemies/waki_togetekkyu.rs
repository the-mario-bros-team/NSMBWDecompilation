//! `daWakiTogetekkyu_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 31: box-iron-machine / warp-cannon actors and effect helpers
// (0x8074E120..0x8074FF90)
//
// This window contains two named BRRES users and the unnamed spawner object
// that feeds them:
//
// * `0x8074E120` allocates a 0x3A0-byte spawner. Its methods count and respawn
//   actors of type 0x59 or 0x156 depending on the mode word at `+0x39C`.
// * `0x8074E8D0` loads `g3d/box_iron_machine.brres` for the actor whose update
//   body is `0x8074E7D0` and whose hit effect is `0x8074E980`.
// * `0x8074EDB0` constructs the warp cannon; `0x8074F1A0` loads
//   `g3d/warp_cannon.brres`, its unnamed clip and the `language`/`number`
//   panes. The surrounding bodies handle capture checks, player masks and the
//   three effect phases started at `0x8074FC20`, `0x8074FDF0`, `0x8074FF90`.
//
// All addresses are analysis addresses under synthetic base 0x80600000.
// ---------------------------------------------------------------------------

/// Allocates the unnamed 0x3A0-byte actor spawner.
///
/// # Original
/// `FUN_8074E120`, `0x8074E120`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074e120_FUN_8074e120.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x3A0` bytes, runs the shared base constructor, installs vtable
/// `0x80811E44` and zeroes the respawn timer at `+0x394`.
///
/// # Safety
/// The heap and the shared base constructor `0x80064110` must be ready.
///
/// # Confidence
/// high - allocation, vtable and timer store are explicit; the spawner role is
/// `// inferred:` from its methods at `0x8074E2F0..0x8074E520`.
pub unsafe fn fn_8074e120() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3A0) as usize;
    if object != 0 {
        // observed: Ghidra prints `func_0x80064110()` without a `this`
        // argument; the sibling constructors pass the new object.
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x8081_1E44));
        platform::write_u32(object + 0x394, 0);
    }
    object
}
