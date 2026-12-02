//! `daWakiWoodBox_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Ticks the box-iron-machine hit-effect timer.
///
/// # Original
/// `FUN_8074EA10`, `0x8074EA10`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074ea10_FUN_8074ea10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - box-iron-machine object; timer `+0x51C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements the halfword timer when non-zero; at zero it reloads the timer
/// from the float constant at `0x807CE6B0` and calls [`fn_8074e980`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the timer reload is the C's `(short)(int)` conversion of the constant.
pub unsafe fn fn_8074ea10(actor: usize) {
    let mut timer = platform::read_u16(actor + 0x51C);
    if timer != 0 {
        timer = timer.wrapping_sub(1);
        platform::write_u16(actor + 0x51C, timer);
    }
    if timer == 0 {
        platform::write_u16(
            actor + 0x51C,
            platform::read_f32(crate::platform::rel(0x807C_E6B0)) as i32 as u16,
        );
        platform::in_frame(crate::platform::rel(0x8074_E980u32), || fn_8074e980(actor));
    }
}


/// Registers the `daWakiWoodBox_c::StateID_Move` state and four data words.
///
/// # Original
/// `FUN_8074EAF0`, `0x8074EAF0`, 320 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074eaf0_FUN_8074eaf0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the 0x30-byte descriptor at `0x80831A58` from `0x80812038..`, links
/// it with callback `0x8074EC30` and node `0x80831A48`, then copies two REL
/// constants into four BSS words at `0x80831A88..0x80831A94`.
///
/// # Safety
/// The BSS descriptor and the REL constants must be readable/writable; run
/// once.
///
/// # Confidence
/// high - the state name and all ten stores are explicit.
pub unsafe fn fn_8074eaf0() {
    register_state_desc(
        crate::platform::rel(0x8083_1A58),
        crate::platform::rel(0x8081_205C),
        crate::platform::rel(0x8081_207C),
        crate::platform::rel(0x8081_2038),
        crate::platform::rel(0x8074_EC30),
        crate::platform::rel(0x8083_1A48),
    );

    // observed: two mirrored pairs of REL constants.
    platform::write_u32(crate::platform::rel(0x8083_1A88), platform::read_u32(crate::platform::rel(0x807C_E6C0)));
    platform::write_u32(crate::platform::rel(0x8083_1A8C), platform::read_u32(crate::platform::rel(0x807C_E6BC)));
    platform::write_u32(crate::platform::rel(0x8083_1A90), platform::read_u32(crate::platform::rel(0x807C_E6BC)));
    platform::write_u32(crate::platform::rel(0x8083_1A94), platform::read_u32(crate::platform::rel(0x807C_E6C0)));
}

/// Releases an actor and optionally deletes it from the actor manager.
///
/// # Original
/// `FUN_8074EC30`, `0x8074EC30`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074ec30_FUN_8074ec30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object to release; may be `0`.
/// * `count` - when positive, `0x802B9280` is also called.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` for every non-null object and `0x802B9280`
/// when `count` is positive.
///
/// # Safety
/// `actor` must be null or a live object; `0x8015F800`/`0x802B9280` must be
/// valid for its type.
///
/// # Confidence
/// high - the null test, comma expression and conditional delete are explicit;
/// the exact semantics of both callees are `// unknown:`.
pub unsafe fn fn_8074ec30(actor: usize, count: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if count > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074ed50` at `0x8074ED50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ed50_FUN_8074ed50.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074ed50` at `0x8074ED50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ed50_FUN_8074ed50.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8074ed50(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074ed80` at `0x8074ED80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ed80_FUN_8074ed80.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074ed80` at `0x8074ED80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ed80_FUN_8074ed80.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8074ed80(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
