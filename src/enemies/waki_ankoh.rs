//! `daWakiAnkoh_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Starts the placement pass once the camera reaches the recorded height.
///
/// The gate is `0x807CE47C <= camera_y - 0x80429DD0[0x8FEA8]` followed by
/// [`fn_80746510`]; on success it calls `0x80746640` and signals the interface
/// virtual `+0x18` with the `0x808316A0` event.
///
/// # Original
/// - Ghidra: `FUN_80747260` at `0x80747260` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747260_FUN_80747260.c`
///
/// # Arguments
/// * `actor` - the rail-placement actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the placement builder `0x80746640` and one interface virtual.
///
/// # Safety
/// The interface object must be live.
///
/// # Confidence
/// medium - the gate arithmetic, the event pointer and the virtual call are
/// literal; Ghidra prints [`fn_80746510`] without arguments, and the receiver
/// is restored from that function's own export.
pub unsafe fn fn_80747260(actor: usize) {
    let camera_y = platform::read_f32(0x8042_9E00 + 0x38);
    let reference = platform::read_f32(0x8042_9DD0 + 0x8FEA8);
    if platform::read_f32(crate::platform::rel(0x807C_E47C)) <= camera_y - reference && fn_80746510(actor) {
        abi_call1!(crate::platform::rel(0x8074_6640), actor);
        let interface = platform::read_u32(actor + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            actor + 0x394,
            crate::platform::rel(0x8083_16A0u32)
        );
    }
}

/// Signals the `0x80831660` event when the watched actor is gone or behind.
///
/// With no watched pointer at `+0x3DC` the event fires immediately; otherwise
/// the resolved actor (or its failure) is tested, and the event also fires
/// when the actor's x is below the camera height plus its scale.
///
/// # Original
/// - Ghidra: `FUN_80747310` at `0x80747310` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747310_FUN_80747310.c`
///
/// # Arguments
/// * `actor` - the rail-placement actor; watched pointer `+0x3DC`, interface
///   object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One interface virtual call with the `0x80831660` event, at most once.
///
/// # Safety
/// The interface object must be live.
///
/// # Confidence
/// medium - the three branches and the event pointer are literal; the
/// watched-actor lookup `0x80162D00` is identified only by its argument shape.
pub unsafe fn fn_80747310(actor: usize) {
    let interface = platform::read_u32(actor + 0x394) as usize;
    let signal = platform::read_u32(interface + 0x18) as usize;
    let watched = platform::read_i32(actor + 0x3DC);
    if watched == 0 {
        abi_call2!(signal, actor + 0x394, crate::platform::rel(0x8083_1660u32));
        return;
    }
    let target = abi_call1!(0x8016_2D00, watched) as usize;
    if target == 0 {
        abi_call2!(signal, actor + 0x394, crate::platform::rel(0x8083_1660u32));
        return;
    }
    let camera_y = platform::read_f32(0x8042_9E00 + 0x38);
    let camera_scale = platform::read_f32(0x8042_9E00 + 0x40);
    if platform::read_f32(target + 0xAC) < camera_y + camera_scale {
        abi_call2!(signal, actor + 0x394, crate::platform::rel(0x8083_1660u32));
    }
}
