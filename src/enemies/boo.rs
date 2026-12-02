//! `daEnTeresa_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Runs the 300-frame retry machine of the two-phase `+0x9DE` flag.
///
/// # Original
/// - Ghidra: `FUN_80b0dc40` at `0x80B0DC40` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0dc40_FUN_80b0dc40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x9AC` the frame countdown, `+0x9DE` the two-phase
///   flag and `+0x9B8` the "mode" word.
///
/// # Side effects
/// Decrements and reloads the countdown, toggles `+0x9DE`, calls
/// `0x80B0CEB0`, `0x80B0C890`, `0x80B0D150`, `0x80B0D4D0` and
/// `0x80B0CFD0`, and may dispatch the `+0xD4` class slot with `0x80B789C8`.
///
/// # Safety
/// The actor and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - every branch, countdown value and call argument is literal; the
/// phase/mode roles are inferred from the compared values.
pub unsafe fn fn_80b0dc40(this: usize) {
    if platform::read_u32(this + 0x9AC) != 0 {
        let left = platform::read_u32(this + 0x9AC) - 1;
        platform::write_u32(this + 0x9AC, left);
    }

    if platform::read_u32(this + 0x9AC) == 0 {
        let phase = platform::read_u16(this + 0x9DE);
        if phase == 0 {
            if call1(W132_FN_800B2EE0, 2) == 0 {
                call2(crate::platform::rel(W132_FN_80B0CEB0), this as u32, 1);
                platform::write_u16(this + 0x9DE, 1);
            } else {
                platform::write_u32(this + 0x9AC, 300);
            }
        } else if phase == 1 && call1(crate::platform::rel(W132_FN_80B0D150), this as u32) != 0 {
            call2(crate::platform::rel(W132_FN_80B0CEB0), this as u32, 0);
            platform::write_u32(this + 0x9AC, 300);
            platform::write_u16(this + 0x9DE, 0);
        }
    }

    call1(crate::platform::rel(W132_FN_80B0C890), this as u32);

    if call1(crate::platform::rel(W132_FN_80B0D4D0), this as u32) != 0 {
        let dispatch = if platform::read_u32(this + 0x9B8) == 0 {
            call1(crate::platform::rel(W132_FN_80B0D150), this as u32) != 0
        } else {
            call2(crate::platform::rel(W132_FN_80B0CEB0), this as u32, 0);
            true
        };
        if dispatch {
            w130_state_call(this, crate::platform::rel(W132_TOKEN_80B789C8));
        }
    }

    call1(crate::platform::rel(W132_FN_80B0CFD0), this as u32);
}

/// Re-arms the `300`-frame retry window and plays SE `0x1E4`.
///
/// # Original
/// - Ghidra: `FUN_80b0db90` at `0x80B0DB90` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0db90_FUN_80b0db90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x9E7` is the first-entry byte, `+0x9C4` the SE gate,
///   `+0x9C8`/`+0x9AC`/`+0x9DE` the retry words.
///
/// # Side effects
/// Runs `0x80B0CD80(this, 1)`, may spawn SE `0x1E4` at `+0xAC`, then writes the
/// four retry words and calls `0x80B0D070`.
///
/// # Safety
/// The actor and the sound context at `0x80429D5C` must be live.
///
/// # Confidence
/// high - both guards join the same point, the `300` and the four stores are
/// literal. `0x80B0CD80`/`0x80B0D070` are separate untranslated TSV rows.
pub unsafe fn fn_80b0db90(this: usize) {
    if platform::read_u8(this + 0x9E7) == 0 {
        let _ = call2(crate::platform::rel(W135_FN_80B0CD80), this as u32, 1);
        if platform::read_u32(this + 0x9C4) == 0 {
            let mut pos = crate::platform::GuestLocal::new( [0u32; 3]);
            let _ = call2(
                W135_FN_8006A4B0,
                pos.as_mut_ptr() as u32,
                (this + 0xAC) as u32,
            );
            let _ = call4(
                W135_FN_80197F00,
                platform::read_u32(W135_PTR_80429D5C),
                0x1E4,
                pos.as_ptr() as u32,
                0,
            );
        }
    }

    let _ = call1(crate::platform::rel(W135_FN_80B0D070), this as u32);
    platform::write_u8(this + 0x9E7, 0);
    platform::write_u32(this + 0x9C8, 1);
    platform::write_u32(this + 0x9AC, 300);
    platform::write_u16(this + 0x9DE, 0);
}

/// Flips the `+0x348` side byte when it disagrees with the sign of the distance
/// probe, then refreshes the attack window.
///
/// # Original
/// - Ghidra: `FUN_80b0dd80` at `0x80B0DD80` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0dd80_FUN_80b0dd80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x348` is the side byte, `+0x9E0` a one-shot latch and
///   `+0x9E2` the `u16` window length.
///
/// # Side effects
/// Probes the distance, may set `+0x9E0 = 1` and xor `+0x348` with `1`, runs the
/// `0x80B0D0E0` reset and stores `16` into `+0x9E2`.
///
/// # Safety
/// Both callees and the actor must be live.
///
/// # Confidence
/// high - the probe is a plain call returning `f1`; the predicate is `CR0.LT`
/// extracted by `mfcr` + `rlwinm 1,31,31`, which the explicit `<` reproduces
/// (unordered also yields 0).
pub unsafe fn fn_80b0dd80(this: usize) {
    let mut probe = crate::platform::GuestLocal::new( [0u32; 2]);
    let distance = call2_ret_f32(
        crate::platform::rel(W136_FN_80B0D2A0),
        this as u32,
        probe.as_mut_ptr() as u32,
    );
    let negative = distance < read_f32(crate::platform::rel(W136_DAT_80B31E34));

    if crate::game::layouts::DActor::at(this as usize).facing() != u8::from(negative)
        && platform::read_u16(this + 0x9E0) == 0
    {
        platform::write_u16(this + 0x9E0, 1);
        crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
    }

    let _ = call1(crate::platform::rel(W136_FN_80B0D0E0), this as u32);
    platform::write_u16(this + 0x9E2, 16);
}

/// Teresa state step: clears the `+0x9E0` halfword and the `+0x9E7` latch.
///
/// # Original
/// - Ghidra: `FUN_80b0daf0` at `0x80B0DAF0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0daf0_FUN_80b0daf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Teresa actor; `+0x9E0` is a `u16`, `+0x9E7` the latch byte.
///
/// # Side effects
/// Stores `0` to `+0x9E0`, then - only when `+0x9E7` is already clear - calls
/// `0x80B0CD80(this, 0)`, and finally stores `0` to `+0x9E7`.
///
/// # Safety
/// The actor must be live; `0x80B0CD80` expects a real Teresa instance.
///
/// # Confidence
/// medium - the polarity is fixed by the bytes (`bc 4,2` = `bne` past the call,
/// i.e. the call runs when `+0x9E7 == 0`), which contradicts the wave-115/127
/// prose; `0x80B0CD80` itself is still untranslated and is called by address.
pub unsafe fn fn_80b0daf0(this: usize) {
    platform::write_u16(this + 0x9E0, 0);
    if platform::read_u8(this + 0x9E7) == 0 {
        call2(crate::platform::rel(W138_FN_80B0CD80), this as u32, 0);
    }
    platform::write_u8(this + 0x9E7, 0);
}

/// Forwards the frame to the tail step and the `+0x588` node.
///
/// # Original
/// - Ghidra: `FUN_80b0db50` at `0x80B0DB50` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0db50_FUN_80b0db50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the tail actor; `+0x588` is its matrix node.
///
/// # Side effects
/// Runs [`fn_80b0d9a0`] and the node's `0x1C` slot.
///
/// # Safety
/// The `+0x588` node and its vtable must be live.
///
/// # Confidence
/// high - the two calls are the whole body.
pub unsafe fn fn_80b0db50(this: usize) {
    platform::in_frame(crate::platform::rel(0x80B0_D9A0u32), || fn_80b0d9a0(this));
    let _ = w141_vcall0((this + 0x588) as u32, 0x1C);
}

// --- 136b.11 `0x80B0DE10` `daEnTeresa_c` state step -------------------------

/// Runs the `daEnTeresa_c` turn-order step.
///
/// When [`fn_80b0d4d0`] reports "not this actor's turn", `+0x9E7` is set and
/// the actor retires through `0x80B78988`. Otherwise [`fn_80b0c890`] clears
/// `+0x9E0`, and when that counter was already zero and [`fn_80b0d150`] finds
/// both sub-objects live, `+0x9E2` becomes `2`, `+0x9C8` is cleared and the
/// actor wakes through `0x80B78948`. [`fn_80b0cfd0`] runs last either way.
///
/// # Original
/// - Ghidra: `FUN_80b0de10` at `0x80B0DE10` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0de10_FUN_80b0de10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnTeresa_c` actor; `+0x9E0` the overlap counter, `+0x9E2`
///   the substate index, `+0x9E7` the retired byte.
///
/// # Side effects
/// Writes `+0x9E7`, `+0x9E2`, `+0x9C8` and may dispatch one of two BSS states.
///
/// # Safety
/// The four `main.dol` helpers and both state objects must be live.
///
/// # Confidence
/// high - all four callees are translated and every field and store is literal.
pub unsafe fn fn_80b0de10(this: usize) {
    if platform::in_frame(crate::platform::rel(0x80B0_D4D0u32), || fn_80b0d4d0(this)) == 0 {
        platform::write_u8(this + 0x9E7, 1);
        w130_state_call(this, crate::platform::rel(W154_STATE_80B78988));
        return;
    }

    platform::in_frame(crate::platform::rel(0x80B0_C890u32), || fn_80b0c890(this));
    if platform::read_u16(this + 0x9E0) == 0 && platform::in_frame(crate::platform::rel(0x80B0_D150u32), || fn_80b0d150(this)) != 0 {
        platform::write_u16(this + 0x9E2, 2);
        platform::write_u32(this + 0x9C8, 0);
        w130_state_call(this, crate::platform::rel(W154_STATE_80B78948));
    }
    platform::in_frame(crate::platform::rel(0x80B0_CFD0u32), || fn_80b0cfd0(this));
}


/// Clears a chain node and optionally frees its storage.
///
/// The helper is the third copy of the pattern that waves 13, 33 and 114
/// recorded: `0x8015F800(node, 0)` clears the node and `0x802B9280(node)` runs
/// only when the caller's count is positive.
///
/// # Original
/// - Ghidra: `FUN_80b0e310` at `0x80B0E310` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e310_FUN_80b0e310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: the chain node.
/// - `count`: positive to also free the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(node, 0)` and conditionally `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live chain node when non-null.
///
/// # Confidence
/// high - the two calls and the guard are literal.
pub unsafe fn fn_80b0e310(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// First 48-byte state-destructor forwarder of the `larry` block.
///
/// # Original
/// - Ghidra: `FUN_80b0e430` at `0x80B0E430` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e430_FUN_80b0e430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b0e430(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x18);
}

/// Second 48-byte state-destructor forwarder of the `larry` block.
///
/// Byte-for-byte the same body as [`fn_80b0e430`].
///
/// # Original
/// - Ghidra: `FUN_80b0e460` at `0x80B0E460` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0e460_FUN_80b0e460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80b0e430`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b0e460(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x24);
}
