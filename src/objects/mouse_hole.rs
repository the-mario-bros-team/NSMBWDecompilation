//! `daMouseHole_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaMouseHole};


/// Loads `g3d/mouse_hole.brres` and its single pane.
///
/// # Original
/// `FUN_806FF4C0`, `0x806FF4C0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ff4c0_FUN_806ff4c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - mouse-hole actor; accessor `+0x394`, resource `+0x3B0`, model
///   `+0x3B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `mouse_hole` from `g3d/mouse_hole.brres`, binds it with priority
/// `0x20` and finalises it.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and the bind sequence are explicit.
pub unsafe fn load_mouse_hole_model_806ff4c0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_383Cu32),
        crate::platform::rel(0x8080_3824u32)
    );
    DaMouseHole::at(actor).set_unk_3b0(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaMouseHole::OFFSET_UNK_3B0, crate::platform::rel(0x8080_383Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3B4,
        model_binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);
    abi_call1!(0x8006_90E0, actor + 0x394);
}

/// Tears down the `+0x3C0` sub-object and reports success.
///
/// # Original
/// - Ghidra: `FUN_806ff700` at `0x806FF700` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ff700_FUN_806ff700.c`
///
/// # Arguments
/// * `this` - actor owning the sub-object at `+0x3C0`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x8007F950(this+0x3C0)` (the same reset helper used at `+0x5AC` by
/// [`forward_to_d_bg_ctr_release_806e7f20`] and [`initialize_state_down_806e9250`]).
///
/// # Safety
/// `this` must be a live object with a constructed `+0x3C0` sub-object.
///
/// # Confidence
/// high - the receiver arithmetic, the single call and the literal `li r3,1`
/// are the whole body.
pub unsafe fn forward_to_d_bg_ctr_release_806ff700(this: usize) -> u32 {
    // unknown: 0x8007F950 resets one sub-object; the same helper is called on
    // other offsets elsewhere in this module.
    abi_call1!(0x8007_F950, this + 0x3C0);
    1
}
