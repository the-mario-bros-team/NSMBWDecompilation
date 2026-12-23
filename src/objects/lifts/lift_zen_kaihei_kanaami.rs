//! `daLiftZenKaiheiKanaami_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaLiftZenKaiheiKanaami};


/// Loads `g3d/lift_zen_kaiten_kanaami.brres` and binds its `lift_zen_kaiten_kanaami`
/// resource.
///
/// # Original
/// - Ghidra: `FUN_806e48d0` at `0x806E48D0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e48d0_FUN_806e48d0.c`
///
/// # Arguments
/// * `this` - actor that owns the loader block at `+0x3EC` and the model at
///   `+0x408`/`+0x40C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the loader guard at `+0x3EC`, stores the archive at `+0x408`, binds the
/// resource, builds the `0x20`-flag model object at `+0x40C`, calls
/// `0x80064BF0` on it and closes the guard.
///
/// # Safety
/// The resource manager at `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both strings (`0x807FD0C0`, `0x807FD09C`) and every call are literal.
pub unsafe fn load_lift_zen_kanaami_806e48d0(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x3EC,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let archive = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_D0C0u32),
        crate::platform::rel(0x807F_D09Cu32)
    );
    DaLiftZenKaiheiKanaami::at(this).set_unk_408(archive);
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = abi_call2!(0x8023_9E30, this + DaLiftZenKaiheiKanaami::OFFSET_UNK_408, crate::platform::rel(0x807F_D0C0u32));
    abi_call6!(
        0x8016_A3A0,
        this + 0x40C,
        binding.as_ptr() as u32,
        this + 0x3EC,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, this + 0x40C);
    abi_call1!(0x8006_90E0, this + 0x3EC);
}

/// Sets the `lift_zen_kaiten_kanaami` placement constants and builds its single
/// animated part.
///
/// # Original
/// - Ghidra: `FUN_806e4a00` at `0x806E4A00` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4a00_FUN_806e4a00.c`
///
/// # Arguments
/// * `this` - live actor of the same family as [`setup_lift_zen_hammer_806e4670`].
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Writes `+0x318`/`+0x31C`/`+0x320`/`+0x324`, loads the model through
/// [`load_lift_zen_kanaami_806e48d0`], and fills `+0x418..+0x4FC` with one `0xE4`-byte part.
///
/// # Safety
/// `this` must be live and its `+0x418` array writable.
///
/// # Confidence
/// medium - the stores and the array bounds are literal; Ghidra prints the model
/// loader without arguments, so passing `this` is `// inferred:` from the sibling
/// body [`setup_lift_zen_hammer_806e4670`].
pub unsafe fn setup_lift_zen_kanaami_806e4a00(this: usize) -> u32 {
    let shared_318 = platform::read_u32(crate::platform::rel(0x807C_BC8C));
    let shared_320 = platform::read_u32(crate::platform::rel(0x807C_BC88));
    DActor::at(this).visible_offset().set_x(f32::from_bits(shared_320));
    DActor::at(this).visible_offset().set_y(f32::from_bits(shared_320));
    DActor::at(this).visible_size().set_x(f32::from_bits(shared_318));
    DActor::at(this).visible_size().set_y(f32::from_bits(shared_318));
    // inferred: the loader body [`load_lift_zen_kanaami_806e48d0`] reads `this + 0x3EC`.
    abi_call1!(crate::platform::rel(0x806E_48D0), this);
    // observed: the range +0x418..+0x4FC is exactly one 0xE4-byte part.
    abi_call4!(0x8006_2600, this, this + 0x418, this + 0x4FC, crate::platform::rel(0x8082_E1B0u32));
    1
}
