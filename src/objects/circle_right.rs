//! `daCircleRight_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaCircleRight};


/// Allocates `0x420` bytes and constructs the small effect-tracker actor.
///
/// Installs vtable `0x807EB0F4` at `+0x60`, constructs the `+0x3E8` sub-object
/// with `0x8016A740`, and installs the `0x80317860` interface at `+0x404` with
/// the `0x807C9288` value at `+0x414` and two cleared words after it.
///
/// # Original
/// - Ghidra: `FUN_80676220` at `0x80676220` (120 bytes)
/// - Symbol: `daCircleRight_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80676220_FUN_80676220.c`
///
/// # Arguments
/// None; the export prints a `void` prototype.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x420` bytes and initialises the base class, the `+0x3E8`
/// sub-object and the `+0x404` interface.
///
/// # Safety
/// The allocator, base constructor and NW4R helper must be ready.
///
/// # Confidence
/// high - the size, both vtables and every offset are literal.
pub unsafe fn class_init_80676220() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x420) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_B0F4));
        abi_call1!(0x8016_A740, object + 0x3E8);
        DaCircleRight::at(object).set_unk_404(0x8031_7860);
        DaCircleRight::at(object).set_unk_414(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9288))));
        DaCircleRight::at(object).set_unk_418(0);
        DaCircleRight::at(object).set_unk_41c(0);
    }
    object
}


/// Publishes the tracked position into the `+0x408` record.
///
/// Reads the `f32` result of virtual `+0xF0`, copies the position words
/// `+0xAC..+0xB4` into `+0x408..+0x410`, stores the float at `+0x414` and runs
/// virtual `+0xC` on the `+0x404` interface.
///
/// # Original
/// - Ghidra: `FUN_806762A0` at `0x806762A0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806762a0_FUN_806762a0.c`
///
/// # Arguments
/// * `this` - live actor from [`class_init_80676220`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x408..+0x414` and runs two virtual methods.
///
/// # Safety
/// The actor vtable and the `+0x404` interface must be live.
///
/// # Confidence
/// medium - the stores and both slots are literal; the dropped `this` argument
/// of `+0xF0` and the meaning of the float are `// inferred:`.
pub unsafe fn publish_position_record_806762a0(this: usize) {
    // An actor: its vtable is at `+0x60` (`lwz r12,0x60(r3)`).
    let value = actor_method0_f32(this, 0xF0);
    DaCircleRight::at(this).set_unk_408(DBaseActor::at(this).pos().x().to_bits());
    DaCircleRight::at(this).set_unk_40c(DBaseActor::at(this).pos().y().to_bits());
    DaCircleRight::at(this).set_unk_410(DBaseActor::at(this).pos().z().to_bits());
    DaCircleRight::at(this).set_unk_414(value);
    vmethod0(this + 0x404, 0x0C);
}
