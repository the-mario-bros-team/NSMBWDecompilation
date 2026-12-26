//! `daObjSpinChild_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaObjSpinChild, FBase};


/// Allocates and constructs the `0x4A18`-byte cable actor with the `0x80809354`
/// vtable.
///
/// # Original
/// - Ghidra: `FUN_8071bbb0` at `0x8071BBB0` (148 bytes)
/// - Symbol: `daObjSpinChild_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bbb0_FUN_8071bbb0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Runs `0x80066FC0`, installs `0x80307B48` at `+0x60`, constructs `+0x3E0`,
/// overwrites `+0x60` with `0x80809354`, constructs the accessor at `+0x4C4`
/// and builds the two-element `0x2290`-stride array at `+0x4E0` with element
/// constructor `0x80717B80` and destructor `0x80717CF0`.
///
/// # Safety
/// The heap allocator, both main.dol constructors and the array helper must be
/// usable.
///
/// # Confidence
/// high - the size, both vtables, the array geometry and both element callbacks
/// are literal; `observed:` the export prints `func_0x80066fc0()` without its
/// `this`, which is the new object in `r3`.
pub unsafe fn class_init_8071bbb0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4A18) as usize;
    if object == 0 {
        return 0;
    }

    abi_call1!(0x8006_6FC0, object);
    platform::write_u32(object + DBase::OFFSET_VPTR, 0x8030_7B48);
    abi_call1!(0x8007_F7A0, object + 0x3E0);
    platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_9354));
    abi_call1!(0x8006_9020, object + 0x4C4);
    abi_call5!(
        0x802D_C9A0,
        object + 0x4E0,
        crate::platform::rel(0x8071_7B80u32),
        crate::platform::rel(0x8071_7CF0u32),
        0x2290,
        2,
    );

    object
}

/// Writes one of four float records into `+0x318..+0x327`.
///
/// The four words come from the table at `0x807CCF98`; `variant` selects the
/// record `0`, `1`, `2` or the default. The stores are always issued in the
/// order `+0x320`, `+0x324`, `+0x318`, `+0x31C`.
///
/// # Original
/// - Ghidra: `FUN_8071bc50` at `0x8071BC50` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bc50_FUN_8071bc50.c`
///
/// # Arguments
/// * `this` - object receiving the record at `+0x318..+0x327`.
/// * `variant` - record selector; only `0`, `1` and `2` are distinct.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `stfs` stores; no reads through `this`.
///
/// # Safety
/// `this + 0x318..+0x327` must be writable.
///
/// # Confidence
/// high - every `lfs`/`stfs` offset and each of the four table variants are
/// read from the raw words: `0x807CCF98` = `16, -136, 992, 752`,
/// `+0x10` = `256`, `+0x14` = `136`, `+0x18` = `-256`, `+0x1C` = `-16`.
pub unsafe fn set_visible_bounds_8071bc50(this: usize, variant: i32) {
    let table = crate::platform::rel(0x807C_CF98);
    let (w320, w324, w318, w31c) = match variant {
        0 => (
            platform::read_f32(table),
            platform::read_f32(table + 4),
            platform::read_f32(table + 8),
            platform::read_f32(table + 0xC),
        ),
        1 => (
            platform::read_f32(table + 0x10),
            platform::read_f32(table + 4),
            platform::read_f32(table + 8),
            platform::read_f32(table + 0xC),
        ),
        2 => (
            platform::read_f32(table + 0x14),
            platform::read_f32(table + 0x18),
            platform::read_f32(table + 0xC),
            platform::read_f32(table + 8),
        ),
        _ => (
            platform::read_f32(table + 0x14),
            platform::read_f32(table + 0x1C),
            platform::read_f32(table + 0xC),
            platform::read_f32(table + 8),
        ),
    };

    DActor::at(this).visible_offset().set_x(w320);
    DActor::at(this).visible_offset().set_y(w324);
    DActor::at(this).visible_size().set_x(w318);
    DActor::at(this).visible_size().set_y(w31c);
}

/// Resizes the `+0x4C4` area from the `+4` player nibbles and rebinds the
/// `+0x3DD` variant.
///
/// # Original
/// - Ghidra: `FUN_8071bd20` at `0x8071_BD20` (216 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bd20_FUN_8071bd20.c`
///
/// # Arguments
/// * `this` - actor: id word `+4`, variant byte `+0x3DD`, area `+0x4C4`.
///
/// # Returns
/// Nothing (Ghidra prints `void`; the `li r3,1` and `0x802DCDC0` are the
/// `_restgpr_27` epilogue, not a return value).
///
/// # Side effects
/// Writes `+0x3DD`, rebuilds the `+0x4C4` area through `0x800B_FC60`, applies a
/// `0x8004_5F40` vector and calls [`set_visible_bounds_8071bc50`].
///
/// # Safety
/// `this` must be live and `0x800B_FC60` must take
/// `(f32, u32, u32, u32, u32, u32)` and
/// `0x8004_5F40` must take `(this, f32*, f32*)`.
///
/// # Confidence
/// high - the `0x802DCD74` call is `_savegpr_27` (its `r3` is the incoming
/// `this`), the two `rlwinm` nibbles, the `0x43300000` conversions and the
/// `(b+2)*16`/`-(c+2)*16` vector are literal; the trailing `0x802DCDC0(1)` is
/// the `_restgpr_27` epilogue and is not emitted.
pub unsafe fn resize_spin_child_area_8071bd20(this: usize) -> u32 {
    let id = FBase::at(this).params();
    let horizontal = (id >> 4) & 0xF;
    let variant = (id >> 0x18) & 3;

    DaObjSpinChild::at(this).set_unk_3dd(variant as u8);
    // observed: no `call_f32_u32x5` wrapper exists, so the five integer
    // arguments are marshalled through an explicit prototype.
    let resize = crate::platform::guest_fn!(0x800B_FC60usize, fn(f32, u32, u32, u32, u32, u32) -> u32);
    resize(
        platform::read_f32(crate::platform::rel(0x807C_CFB8)), // 0.0
        (this + 0x4C4) as u32,
        (id & 0xF) + 2,
        horizontal + 2,
        0,
        4,
    );

    let mut zeros = crate::platform::GuestLocal::new( [0.0f32; 2]);
    let mut vector = crate::platform::GuestLocal::new( [
        ((id & 0xF) + 2) as f32 * 16.0,
        -(((horizontal + 2) as f32) * 16.0),
    ]);
    abi_call3!(
        0x8004_5F40,
        this,
        zeros.as_mut_ptr() as u32,
        vector.as_mut_ptr() as u32
    );
    set_visible_bounds_8071bc50(this, variant as i32);
    1
}
