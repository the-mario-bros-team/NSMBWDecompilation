//! `daFallFire_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Raises the timeout descriptor when the `+0x460` timer has expired.
///
/// # Original
/// - Ghidra: `FUN_8067A7E0` at `0x8067A7E0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a7e0_FUN_8067a7e0.c`
///
/// # Arguments
/// * `this` - live actor; timer `+0x460`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x801C14C0(+0x460)` exceeds the constant at `0x807C9408`, raises
/// `0x8082A2D8` on the `+0x394` interface.
///
/// # Safety
/// The `+0x394` interface must be live.
///
/// # Confidence
/// high - the comparison, the descriptor and the virtual call are literal.
pub unsafe fn fn_8067a7e0(this: usize) {
    let elapsed = call_f32_1(0x801C_14C0, (this + 0x460) as u32);
    if platform::read_f32(crate::platform::rel(0x807C_9408)) < elapsed {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_A2D8));
    }
}

/// Runs the polar placement body and queues sound `0x51D`.
///
/// # Original
/// - Ghidra: `FUN_8067A840` at `0x8067A840` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a840_FUN_8067a840.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the paired-single body `0x8067A520`, then queues sound `0x51D` at the
/// actor position.
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D60` initialised.
///
/// # Confidence
/// medium - the effect and sound calls are literal; `0x8067A520` is left as an
/// address-only call because its paired-single lanes are not recoverable, and
/// the export drops its `this` argument.
pub unsafe fn fn_8067a840(this: usize) {
    // unknown: paired-single receiver; the export body reads param_1.
    abi_call1!(crate::platform::rel(0x8067_A520), this);
    let sound_owner = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        sound_owner,
        0x51D,
        position.as_mut_ptr() as u32,
        0
    );
}

/// Advances the `+0x434` animation and re-emits the magic-attack effect.
///
/// # Original
/// - Ghidra: `FUN_8067A8B0` at `0x8067A8B0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a8b0_FUN_8067a8b0.c`
///
/// # Arguments
/// * `this` - live actor; animation `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x14` on `+0x434`, calls `0x8006CD40(this)` and
/// [`fn_8067a750`].
///
/// # Safety
/// The `+0x434` animation and the effect interface must be live.
///
/// # Confidence
/// high - the slot, the helper and the dispatch are literal.
pub unsafe fn fn_8067a8b0(this: usize) {
    vmethod0(this + 0x434, 0x14);
    abi_call1!(0x8006_CD40, this);
    fn_8067a750(this);
}

/// Plays the `+0x478` motion sound and releases the object.
///
/// # Original
/// - Ghidra: `FUN_8067a900` at `0x8067A900` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a900_FUN_8067a900.c`
///
/// # Arguments
/// * `this` - object with the `+0x478` table index and the `+0xAC` position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_8067a790`] (which loads `table[+0x478]` through `0x8016C890`),
/// converts `this + 0xAC` with `0x8006_A4B0`, queues sound `0x51E` through
/// `0x8019_8C30` with the manager word at `0x80429D60`, and finally calls
/// `0x8016_2510(this)`.
///
/// # Safety
/// `this` must be live; the audio manager at `0x80429D60` must be initialised.
///
/// # Confidence
/// high - every call, the `li r4,1310` sound id and the stack scratch block
/// (declared 16 bytes by the C) are literal; the shape matches the translated
/// [`fn_806b2930`].
pub unsafe fn fn_8067a900(this: usize) {
    fn_8067a790(this);

    // observed: the C declares a 16-byte scratch block; only the sample the
    // sound call reads is written by 0x8006_A4B0.
    let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x51E,
        sample.as_ptr() as u32,
        0
    );
    abi_call1!(0x8016_2510, this);
}
