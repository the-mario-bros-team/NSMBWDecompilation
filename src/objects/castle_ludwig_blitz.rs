//! `daCastleLudwigBlitz_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};


/// Constructs a `daLineTrain_c` train actor (`0x6F8` bytes).
///
/// Allocates the object, runs the base constructor `0x80066FC0` (Ghidra drops
/// its `this` argument), and installs the class vtables `0x807F7D88` and
/// `0x807FE8B8`. It initialises the resource holder at `+0x3D0`, the motion
/// block at `+0x3F0`, the two `0x80329958` blocks at `+0x440` and `+0x488`,
/// and the second embedded block at `+0x5B0`, clearing the byte flags at
/// `+0x5A4`/`+0x5A5` and `+0x6CC`/`+0x6CD`.
///
/// # Original
/// `FUN_806EE630`, `0x806EE630`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ee630_FUN_806ee630.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, calls base/sub-object constructors, and writes the object
/// fields listed above.
///
/// # Safety
/// The allocator and called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daLineTrain_c` state table.
pub unsafe fn fn_806ee630() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x6F8) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_7D88));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        // unknown: 0x80169CD0 initialises an embedded motion sub-object.
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
        platform::write_u32(actor + 0x430, 0);
        platform::write_u32(actor + 0x434, 0x8032_95D8);
        platform::write_u32(actor + 0x438, 0);
        platform::write_u32(actor + 0x43C, 0);
        abi_call1!(0x8016_A5E0, actor + 0x440);
        platform::write_u32(actor + 0x434, 0x8032_9578);
        platform::write_u32(actor + 0x45C, 0);
        platform::write_u32(actor + 0x460, 0);
        // unknown: 0x802D7AA0 initialises a fixed four-word sub-object.
        abi_call1!(0x802D_7AA0, actor + 0x488);
        platform::write_u32(actor + 0x488, 0x8032_9958);
        platform::write_u32(actor + 0x59C, 0);
        platform::write_u32(actor + 0x5A0, 0);
        platform::write_u8(actor + 0x5A4, 0);
        platform::write_u8(actor + 0x5A5, 0);
        platform::write_u32(actor + 0x5A8, 0);
        platform::write_u32(actor + 0x5AC, 0);
        abi_call1!(0x802D_7AA0, actor + 0x5B0);
        platform::write_u32(actor + 0x5B0, 0x8032_9958);
        platform::write_u32(actor + 0x6C4, 0);
        platform::write_u32(actor + 0x6C8, 0);
        platform::write_u8(actor + 0x6CC, 0);
        platform::write_u8(actor + 0x6CD, 0);
        platform::write_u32(actor + 0x6D0, 0);
        platform::write_u32(actor + 0x6D4, 0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_E8B8));
    }
    actor
}

/// Copies the three words at `+0x6DC` into the `+0x468` motion block.
///
/// # Original
/// - Ghidra: `FUN_806ee8d0` at `0x806ee8d0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ee8d0_FUN_806ee8d0.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x468`, `+0x46C` and `+0x470`.
///
/// # Safety
/// `this` and the pointer at `+0x6DC` must be readable.
///
/// # Confidence
/// high - the three loads and three stores are literal.
pub unsafe fn fn_806ee8d0(this: usize) {
    let source = platform::read_u32(this + 0x6DC) as usize;
    platform::write_u32(this + 0x468, platform::read_u32(source));
    platform::write_u32(this + 0x46C, platform::read_u32(source + 4));
    platform::write_u32(this + 0x470, platform::read_u32(source + 8));
}

/// Copies a 0x20-byte spawn/part record into the `+0x6D8` block.
///
/// # Original
/// - Ghidra: `FUN_806ee8f0` at `0x806ee8f0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ee8f0_FUN_806ee8f0.c`
///
/// # Arguments
/// * `this` - live object.
/// * `record` - source record; eight words, the last three read as 16-bit
///   fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348`, `+0x6D8..+0x6F0`, `+0x16C` and `+0x170`.
///
/// # Safety
/// `record` must cover 0x20 bytes.
///
/// # Confidence
/// high - every load width and store offset is literal.
pub unsafe fn fn_806ee8f0(this: usize, record: usize) {
    let last = platform::read_u32(record + 0x1C);
    let first = platform::read_u32(record + 4);
    let second = platform::read_u32(record + 8);
    let third = platform::read_u16(record + 0xC);
    let fourth = platform::read_u32(record + 0x10);
    let fifth = platform::read_u16(record + 0x14);
    let sixth = platform::read_u16(record + 0x16);
    let seventh = platform::read_u32(record + 0x18);

    platform::write_u32(this + 0x6D8, platform::read_u32(record));
    DActor::at(this).set_facing(first as u8);
    platform::write_u32(this + 0x6DC, second);
    platform::write_u16(this + 0x6E0, third);
    platform::write_u32(this + 0x6E4, fourth);
    platform::write_u16(this + 0x6EA, fifth);
    platform::write_u16(this + 0x6EC, sixth);
    platform::write_u32(this + 0x6F0, seventh);
    platform::write_u32(this + 0x16C, last);
    platform::write_u32(this + 0x170, last);
}
