//! `daBgmInterlockingDummyBlockMgr_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Stage actors: `daBgmInterlockingDummyBlockMgr_c` and `daBigShell_c`
// (0x806501D0..0x806510C0)
// ---------------------------------------------------------------------------

/// Constructs the actor/manager shell whose class object is registered by
/// [`fn_80650870`].
///
/// # Original
/// `FUN_806501D0`, `0x806501D0`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/806501d0_FUN_806501d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - actor storage allocated by the class factory.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls the base constructor `0x80064110`, writes the vtables at `+0x60` and
/// `+0x394`, builds the interface object at `+0x3AC`, and publishes `actor` to
/// the global at `0x808283E8`.
///
/// # Safety
/// `actor` must be writable for at least the class object size (`0x3E0` bytes
/// in the neighbouring factory) and zero-initialised enough for the helper
/// constructor.
///
/// # Confidence
/// medium - the body is explicit, but the class name is inferred from the
/// neighbouring registration string `s_daBgmInterlockingDummyBlockMgr_c_...`;
/// this constructor has no string of its own.
pub unsafe fn fn_806501d0(actor: usize) -> usize {
    platform::call1(0x8006_4110, actor as u32);

    // observed: class vtables in REL data; 0x807D1018 is a shared interface
    // vtable reused by the select-screen objects as well.
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807E_4EDC));
    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_4FE0));
    platform::write_u32(actor + 0x398, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x39C, crate::platform::rel(0x807E_5010));
    platform::write_u32(actor + 0x3A0, crate::platform::rel(0x807E_5028));
    platform::write_u32(actor + 0x3A4, actor as u32);
    platform::write_u32(actor + 0x3A8, 0);

    // unknown: 0x8015FC90 constructs the interface object at +0x3AC from the
    // two vtables and the class context at 0x808283B8.
    abi_call4!(
        0x8015_FC90,
        actor + 0x3AC,
        actor + 0x398,
        actor + 0x39C,
        crate::platform::rel(0x8082_83B8u32),
    );

    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_4FB0));
    platform::write_u32(crate::platform::rel(0x8082_83E8), actor as u32);
    actor
}
