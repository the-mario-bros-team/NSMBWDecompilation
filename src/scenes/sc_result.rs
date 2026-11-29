//! `dScResult_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `dScResult_c` screen in place.
///
/// Runs base constructor `0x800E19B0`, installs class vtable `0x8081E430` at
/// `+0x60`, builds the NW4R interface group, creates the seven-entry callback
/// table at `+0xB0`, and copies the configuration vectors into `+0x11C` and
/// `+0x198..+0x1B8`.
///
/// # Original
/// `FUN_807ae720`, `0x807AE720`, 316 bytes,
/// `work/ghidra/rel-d_basesNP/export/807ae720_FUN_807ae720.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015FC90`, `0x8015F600` (callback table) and `0x802BF3D0` /
/// `0x802BFF30` (two sub-object constructors); writes `+0x70`, `+0x74`,
/// `+0x78..+0x88`, `+0x11C..+0x120`, `+0x134`, `+0x198..+0x1B8`, `+0xC0`,
/// `+0xC4`, and the global `0x80833990`.
///
/// # Safety
/// `actor` must point to a whole allocated object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dScResult_c` table and vtable family.
pub unsafe fn fn_807ae720(actor: usize) -> usize {
    // inferred: Ghidra renders the base-constructor call 0x800E19B0 without
    // its `this`; the new object is passed here, as with 0x8006C420 above.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_E430));
    platform::write_u32(actor + 0x74, crate::platform::rel(0x8081_E4B0));
    platform::write_u32(actor + 0x78, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x7C, crate::platform::rel(0x8081_E4E0));
    platform::write_u32(actor + 0x80, crate::platform::rel(0x8081_E4F8));
    platform::write_u32(actor + 0x84, actor as u32);
    platform::write_u32(actor + 0x88, 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x8C,
        actor + 0x78,
        actor + 0x7C,
        crate::platform::rel(0x8083_39A0u32)
    );
    platform::write_u32(actor + 0x74, crate::platform::rel(0x8081_E480));
    // unknown: 0x8015F600 constructs a fixed callback table at +0xB0.
    abi_call3!(0x8015_F600, actor + 0xB0, crate::platform::rel(0x8081_E3A0u32), 7);
    // unknown: 0x802BF3D0 constructs the sub-object at +0xD4.
    abi_call1!(0x802B_F3D0, actor + 0xD4);
    let v0 = platform::read_u32(crate::platform::rel(0x807D_0794));
    let v1 = platform::read_u32(crate::platform::rel(0x807D_0798));
    let v2 = platform::read_u32(crate::platform::rel(0x807D_079C));
    platform::write_u32(actor + 0x134, 0x8035_0078);
    platform::write_u32(actor + 0x198, v0);
    platform::write_u32(actor + 0x19C, v1);
    platform::write_u32(actor + 0x1A0, v0);
    platform::write_u32(actor + 0x1A4, v0);
    platform::write_u32(actor + 0x1A8, v0);
    platform::write_u32(actor + 0x1AC, v0);
    platform::write_u32(actor + 0x1B0, v0);
    platform::write_u32(actor + 0x1B4, v2);
    platform::write_u32(actor + 0x1B8, v0);
    // unknown: 0x802BFF30 constructs the sub-object at +0x1BC.
    abi_call1!(0x802B_FF30, actor + 0x1BC);
    let v3 = platform::read_u32(crate::platform::rel(0x807D_07A4));
    platform::write_u32(actor + 0x11C, platform::read_u32(crate::platform::rel(0x807D_07A0)));
    platform::write_u32(actor + 0x120, v3);
    platform::write_u32(actor + 0x70, (actor + 0xB0) as u32);
    platform::write_u32(crate::platform::rel(0x8083_3990), actor as u32);
    platform::write_u32(actor + 0xC0, 0);
    platform::write_u32(actor + 0xC4, 0);
    actor
}
