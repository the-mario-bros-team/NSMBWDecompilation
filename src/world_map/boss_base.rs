//! `daWmBossBase_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `daWmYoganPillar_c` actor in place.
///
/// Installs class vtable `0x808192F4` at `+0x60`, initialises the motion
/// holder at `+0x184`, clears `+0x1A0`, initialises `+0x1A4`, and builds a
/// 0x38-byte, six-element array at `+0x1E4`. It then initialises the
/// `0x803295D8` sub-object at `+0x3A8`, clears `+0x3EC`, installs interface
/// vtable `0x807FEF40` at `+0x39C`, copies the float at `0x807CFA08` into
/// `+0x3F0`/`+0x3F4`, zeroes the three-word records at `+0x3F8..+0x400`,
/// stores the self pointer at `+0x408`, and installs vtable `0x808193A8` at
/// `+0x404`.
///
/// # Original
/// `FUN_80787990`, `0x80787990`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/80787990_FUN_80787990.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - pre-allocated actor object.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes the object fields, builds one array, and calls the base constructor
/// `0x800F5FD0` (Ghidra drops its `this` argument).
///
/// # Safety
/// `actor` must point to the fields written here and the called constructors
/// must be initialised.
///
/// # Confidence
/// medium - the body and zero-fill loop are explicit; the class name is
/// `// inferred:` from the adjacent state table.
pub unsafe fn fn_80787990(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_92F4));
    abi_call1!(0x8006_9020, actor + 0x184);
    platform::write_u32(actor + 0x1A0, 0);
    // unknown: 0x80169CD0 initialises an embedded motion sub-object.
    abi_call1!(0x8016_9CD0, actor + 0x1A4);
    // unknown: 0x806F0060/0x8064B270 are the element constructor and
    // destructor passed to the array builder 0x802DC9A0.
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1E4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        6
    );
    platform::write_u32(actor + 0x3A0, 0);
    platform::write_u32(actor + 0x39C, 0x8032_95D8);
    platform::write_u32(actor + 0x3A4, 0);
    abi_call1!(0x8016_A5E0, actor + 0x3A8);
    let speed = platform::read_u32(crate::platform::rel(0x807C_FA08));
    platform::write_u32(actor + 0x3EC, 0);
    platform::write_u32(actor + 0x39C, crate::platform::rel(0x807F_EF40));
    platform::write_u32(actor + 0x3F0, speed);
    platform::write_u32(actor + 0x3F4, speed);

    let mut cursor = actor + 0x3F8;
    if cursor < actor + 0x404 {
        let mut count = ((actor + 0x40F) - cursor) / 0xC;
        while count != 0 {
            platform::write_u32(cursor, 0);
            platform::write_u32(cursor + 4, speed);
            platform::write_u32(cursor + 8, speed);
            cursor += 0xC;
            count -= 1;
        }
    }

    platform::write_u32(actor + 0x408, actor as u32);
    platform::write_u32(actor + 0x404, crate::platform::rel(0x8081_93A8));
    actor
}
