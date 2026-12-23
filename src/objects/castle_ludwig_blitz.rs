//! `daCastleLudwigBlitz_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806ee630Record, ActUnk806ee630Source};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaCastleLudwigBlitz};
use crate::game::layouts::{DaCastleLudwigBlitzRecord, DaCastleLudwigBlitzSource};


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
pub unsafe fn class_init_806ee630() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x6F8) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_7D88));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        DaCastleLudwigBlitz::at(actor).set_unk_3ec(0);
        // unknown: 0x80169CD0 initialises an embedded motion sub-object.
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
        DaCastleLudwigBlitz::at(actor).set_unk_430(0);
        DaCastleLudwigBlitz::at(actor).set_unk_434(0x8032_95D8);
        DaCastleLudwigBlitz::at(actor).set_unk_438(0);
        DaCastleLudwigBlitz::at(actor).set_unk_43c(0);
        abi_call1!(0x8016_A5E0, actor + 0x440);
        DaCastleLudwigBlitz::at(actor).set_unk_434(0x8032_9578);
        DaCastleLudwigBlitz::at(actor).set_unk_45c(0);
        DaCastleLudwigBlitz::at(actor).set_unk_460(0);
        // unknown: 0x802D7AA0 initialises a fixed four-word sub-object.
        abi_call1!(0x802D_7AA0, actor + DaCastleLudwigBlitz::OFFSET_UNK_488);
        DaCastleLudwigBlitz::at(actor).set_unk_488(0x8032_9958);
        DaCastleLudwigBlitz::at(actor).set_unk_59c(0);
        DaCastleLudwigBlitz::at(actor).set_unk_5a0(0);
        DaCastleLudwigBlitz::at(actor).set_unk_5a4(0);
        DaCastleLudwigBlitz::at(actor).set_unk_5a5(0);
        DaCastleLudwigBlitz::at(actor).set_unk_5a8(0);
        DaCastleLudwigBlitz::at(actor).set_unk_5ac(0);
        abi_call1!(0x802D_7AA0, actor + DaCastleLudwigBlitz::OFFSET_UNK_5B0);
        DaCastleLudwigBlitz::at(actor).set_unk_5b0(0x8032_9958);
        DaCastleLudwigBlitz::at(actor).set_unk_6c4(0);
        DaCastleLudwigBlitz::at(actor).set_unk_6c8(0);
        DaCastleLudwigBlitz::at(actor).set_unk_6cc(0);
        DaCastleLudwigBlitz::at(actor).set_unk_6cd(0);
        DaCastleLudwigBlitz::at(actor).set_unk_6d0(0);
        DaCastleLudwigBlitz::at(actor).set_unk_6d4(0);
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
pub unsafe fn copy_motion_block_806ee8d0(this: usize) {
    let source = DaCastleLudwigBlitz::at(this).unk_6dc() as usize;
    DaCastleLudwigBlitz::at(this).set_unk_468(ActUnk806ee630Source::at(source).unk_0());
    platform::write_u32(this + DaCastleLudwigBlitz::OFFSET_UNK_46C, DaCastleLudwigBlitzSource::at(source).unk_4());
    platform::write_u32(this + DaCastleLudwigBlitz::OFFSET_UNK_470, DaCastleLudwigBlitzSource::at(source).unk_8());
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
pub unsafe fn copy_spawn_record_806ee8f0(this: usize, record: usize) {
    let last = DaCastleLudwigBlitzRecord::at(record).unk_1c();
    let first = DaCastleLudwigBlitzRecord::at(record).unk_4();
    let second = DaCastleLudwigBlitzRecord::at(record).unk_8();
    let third = DaCastleLudwigBlitzRecord::at(record).unk_c();
    let fourth = DaCastleLudwigBlitzRecord::at(record).unk_10();
    let fifth = DaCastleLudwigBlitzRecord::at(record).unk_14();
    let sixth = DaCastleLudwigBlitzRecord::at(record).unk_16();
    let seventh = DaCastleLudwigBlitzRecord::at(record).unk_18();

    DaCastleLudwigBlitz::at(this).set_unk_6d8(ActUnk806ee630Record::at(record).unk_0());
    DActor::at(this).set_facing(first as u8);
    DaCastleLudwigBlitz::at(this).set_unk_6dc(second);
    DaCastleLudwigBlitz::at(this).set_unk_6e0(third);
    DaCastleLudwigBlitz::at(this).set_unk_6e4(fourth);
    DaCastleLudwigBlitz::at(this).set_unk_6ea(fifth);
    DaCastleLudwigBlitz::at(this).set_unk_6ec(sixth);
    DaCastleLudwigBlitz::at(this).set_unk_6f0(seventh);
    DaCastleLudwigBlitz::at(this).set_unk_16c(last);
    DaCastleLudwigBlitz::at(this).set_unk_170(last);
}
