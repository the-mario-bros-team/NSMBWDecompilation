//! `daMdActor_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates and constructs the `0xBEC0`-byte actor with vtable `0x80801210`.
///
/// The body is the usual factory pair: `0x801628C0(0xBEC0)` followed by the
/// inline constructor. The constructor runs the base initialiser
/// `0x800CD710`, installs the vtable at `+0x60`, builds the animation holder
/// `+0x138`, clears the word `+0x154` and the forty `0x40`-byte span
/// `+0x158..+0x1F4`, then fills five inline arrays through `0x802DC9A0`.
///
/// # Original
/// - Ghidra: `FUN_806f2e50` at `0x806F2E50` (436 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2e50_FUN_806f2e50.c`
///
/// # Arguments
/// None; the size `0xBEC0` is passed to the allocator.
///
/// # Returns
/// The new object, or `0` when the allocator fails. Ghidra's `int` return is
/// the object pointer in `r3`.
///
/// # Side effects
/// Allocates `0xBEC0` bytes, runs `0x800CD710`, `0x80069020` and five
/// `0x802DC9A0` array builders at `+0x1F4` (`0x40` x `0x28`),
/// `+0xBF4` (`0x38` x `0xF0`), `+0x4074`/`+0x69B4`/`+0x92F4`
/// (`0x2C` x `0xF0` each).
///
/// # Safety
/// The allocator, the base initialiser and all five element constructors must
/// be initialised; the returned pointer must be released by the class owner.
///
/// # Confidence
/// high - the size, vtable, every array base/size/count and both stored
/// constructor/destructor pairs were read out of the raw words; the
/// `+0x158..+0x1F4` span is a GCC word-clear loop (two overlapping `CTR`
/// passes) and is reproduced as the equivalent `u32` fill. Ghidra prints
/// `0x800CD710` without its argument, which the call site supplies in `r3`
/// (the fresh allocation).
pub unsafe fn fn_806f2e50() -> usize {
    let this = abi_call1!(0x8016_28C0, 0xBEC0) as usize;
    if this == 0 {
        return this;
    }
    // observed: the base initialiser keeps its `this` argument in `r3`.
    crate::platform::in_frame(0x800C_D710, || fn_800cd710(this));
    platform::write_u32(this + 0x60, crate::platform::rel(0x8080_1210));
    // unknown: 0x80069020 initialises the +0x138 animation holder.
    abi_call1!(0x8006_9020, this + 0x138);
    platform::write_u32(this + 0x154, 0);
    // observed: the two CTR loops clear this exact 0x9C-byte span.
    let mut cursor = this + 0x158;
    while cursor < this + 0x1F4 {
        platform::write_u32(cursor, 0);
        cursor += 4;
    }
    abi_call5!(
        0x802D_C9A0,
        this + 0x1F4,
        0x8016_9CD0,
        0x8016_9D20,
        0x40,
        0x28
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0xBF4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        0xF0
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x4074,
        crate::platform::rel(0x806C_9590u32),
        0x8016_6A70,
        0x2C,
        0xF0
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x69B4,
        crate::platform::rel(0x806F_3010u32),
        0x8016_76A0,
        0x2C,
        0xF0
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x92F4,
        crate::platform::rel(0x806F_3080u32),
        0x8016_5E70,
        0x2C,
        0xF0
    );
    this
}
