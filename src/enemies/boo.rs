//! `daEnTeresa_c`: 26 functions.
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
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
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
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Clears the `+0x9E0` state word once the `0x80097B30` overlap test succeeds.
///
/// The predicate returns `0` when the word is already clear or when the
/// overlap helper rejects the two `0x80B31DE0`/`0x80B31DE4` float bounds;
/// otherwise it clears the word and reports `1`.
///
/// # Original
/// - Ghidra: `FUN_80b0c890` at `0x80B0C890` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0c890_FUN_80b0c890.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// `1` when the state word was cleared, `0` otherwise.
///
/// # Side effects
/// Clears the halfword at `+0x9E0`.
///
/// # Safety
/// `this` must be live and `0x80097B30` must be callable.
///
/// # Confidence
/// high - the guard, the two float addresses and the clearing store are
/// literal.
pub unsafe fn fn_80b0c890(this: usize) -> u32 {
    if platform::read_u16(this + 0x9E0) == 0
        || call3(
            FN_80097B30,
            this as u32,
            crate::platform::rel(EN115_DAT_80B31DE0) as u32,
            crate::platform::rel(EN115_DAT_80B31DE4) as u32,
        ) == 0
    {
        0
    } else {
        platform::write_u16(this + 0x9E0, 0);
        1
    }
}

/// Resets the six pad/state sub-objects of the actor through their own vtables.
///
/// # Original
/// - Ghidra: `FUN_80b0cfd0` at `0x80B0CFD0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0cfd0_FUN_80b0cfd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor owning the six embedded sub-objects at `+0x588`, `+0x6B4`,
///   `+0x73C`, `+0x5C8`, `+0x6E0` and `+0x774`.
///
/// # Side effects
/// Six virtual calls: slots `+0x1C`, `+0x14`, `+0x14`, `+0x1C`, `+0x14`, `+0x14`.
///
/// # Safety
/// Each sub-object's vtable word must be live; no other argument is set.
///
/// # Confidence
/// high - the six offsets and the six slots are literal and straight-line.
pub unsafe fn fn_80b0cfd0(this: usize) {
    let _ = w135_sub_object_slot(this, 0x588, 0x1C);
    let _ = w135_sub_object_slot(this, 0x6B4, 0x14);
    let _ = w135_sub_object_slot(this, 0x73C, 0x14);
    let _ = w135_sub_object_slot(this, 0x5C8, 0x1C);
    let _ = w135_sub_object_slot(this, 0x6E0, 0x14);
    let _ = w135_sub_object_slot(this, 0x774, 0x14);
}

/// Emits the `Wm_en_spindamage` effect 24 units above the `+0x9A0` point.
///
/// # Original
/// - Ghidra: `FUN_80b0d1b0` at `0x80B0D1B0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0d1b0_FUN_80b0d1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x9B0` is the emit gate, `+0x9A0..+0x9A8` the position and
///   `+0x7AC` the effect sub-object holding its vtable at offset 0.
///
/// # Side effects
/// For gate value `0` only: builds a local `Vec3` and dispatches sub-object slot
/// `+0xA0` with `(this+0x7AC, "Wm_en_spindamage", 0, &v, 0, 0)`.
///
/// # Safety
/// The sub-object vtable must be live and `0x80B68008` readable.
///
/// # Confidence
/// high - the two compares (`!= 1`, then `== 0`), the `lwzu` receiver update and
/// the three float fields are literal; the name string is in this REL.
pub unsafe fn fn_80b0d1b0(this: usize) {
    let gate = platform::read_u32(this + 0x9B0);
    if gate != 1 && gate == 0 {
        // observed: the store order into the local is `x`, `z`, `y`
        // (`+0x08`, `+0x10`, `+0x0C`); the union of the three writes is what the
        // callee reads.
        let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
        point[0] = platform::read_u32(this + 0x9A0);
        point[2] = platform::read_u32(this + 0x9A8);
        point[1] = (read_f32(this + 0x9A4) + read_f32(crate::platform::rel(W136_DAT_80B31E58))).to_bits();

        let vtable = platform::read_u32(this + 0x7AC) as usize;
        let _ = call6(
            platform::read_u32(vtable + 0xA0) as usize,
            (this + 0x7AC) as u32,
            crate::platform::rel(W136_STR_80B68008) as u32,
            0,
            point.as_ptr() as u32,
            0,
            0,
        );
    }
}

/// Queries the `+0x3F0` slot and, when it answers `0`, runs the `+0x3F4` slot.
///
/// # Original
/// - Ghidra: `FUN_80b0c4c0` at `0x80B0C4C0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0c4c0_FUN_80b0c4c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `a`: first argument, forwarded as the action's `r4`.
/// - `b`: second argument, only left in `r4` for the query.
/// - `carrier`: holder whose `+4` word is the real object.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Up to two virtual calls on the object's `+0x60` vtable.
///
/// # Safety
/// `carrier` must point at a live holder and the object's vtable must be live.
///
/// # Confidence
/// high - both slots are resolved (`+0x3F0`, `+0x3F4`), the zero test and the
/// `(object, a, 0)` action arguments are literal.
pub unsafe fn fn_80b0c4c0(a: u32, b: u32, carrier: usize) -> u32 {
    let object = platform::read_u32(carrier + 4) as usize;
    let vtable = platform::read_u32(object + 0x60) as usize;

    // observed: the query only sets `r3`; `r4`/`r5` still hold `b`/`carrier`,
    // and the shipped callee ignores them.
    let answer = call1(platform::read_u32(vtable + 0x3F0) as usize, object as u32);
    if answer == 0 {
        let _ = call3(
            platform::read_u32(vtable + 0x3F4) as usize,
            object as u32,
            a,
            0,
        );
    }
    let _ = b;
    1
}

/// Writes `1` into the four `+0x6xx` pad bytes.
///
/// # Original
/// - Ghidra: `FUN_80b0d070` at `0x80B0D070` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0d070_FUN_80b0d070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor.
///
/// # Side effects
/// `+0x674`, `+0x770`, `+0x6AC` and `+0x7A8` become `1`, and
/// `0x80166F40` writes `1` into the `+0x6B4` and `+0x6E0` records.
///
/// # Safety
/// `this` and both pad records must be live.
///
/// # Confidence
/// high - the four stores and both calls are literal, including the interleaved
/// store/call order.
pub unsafe fn fn_80b0d070(this: usize) {
    platform::write_u8(this + 0x674, 1);
    let _ = call3(W137_FN_80166F40, (this + 0x6B4) as u32, 1, 0);
    platform::write_u8(this + 0x770, 1);
    platform::write_u8(this + 0x6AC, 1);
    let _ = call3(W137_FN_80166F40, (this + 0x6E0) as u32, 1, 0);
    platform::write_u8(this + 0x7A8, 1);
}

/// Writes `3` into the four `+0x6xx` pad bytes.
///
/// # Original
/// - Ghidra: `FUN_80b0d0e0` at `0x80B0D0E0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0d0e0_FUN_80b0d0e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor.
///
/// # Side effects
/// `+0x674`, `+0x770`, `+0x6AC` and `+0x7A8` become `3`, and
/// `0x80166F40` writes `3` into the `+0x6B4` and `+0x6E0` records.
///
/// # Safety
/// `this` and both pad records must be live.
///
/// # Confidence
/// high - [`fn_80b0d070`] with the literal `1` replaced by `3`.
pub unsafe fn fn_80b0d0e0(this: usize) {
    platform::write_u8(this + 0x674, 3);
    let _ = call3(W137_FN_80166F40, (this + 0x6B4) as u32, 3, 0);
    platform::write_u8(this + 0x770, 3);
    platform::write_u8(this + 0x6AC, 3);
    let _ = call3(W137_FN_80166F40, (this + 0x6E0) as u32, 3, 0);
    platform::write_u8(this + 0x7A8, 3);
}

/// Teresa registry predicate: both `+0x640` and `+0x678` handles must be bound.
///
/// # Original
/// - Ghidra: `FUN_80b0d150` at `0x80B0D150` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0d150_FUN_80b0d150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Teresa actor; `+0x640` and `+0x678` are registry elements.
///
/// # Returns
/// `1` when both `0x80169020` queries return non-zero, otherwise `0`.
///
/// # Side effects
/// None beyond the two registry reads.
///
/// # Safety
/// Both element addresses must be readable.
///
/// # Confidence
/// high - the two `addi`/`bl`/`cmpwi`/`beq` groups and the `li r3,1`/`li r3,0`
/// arms are literal; the callers at `0x80B0DCC4`, `0x80B0DD18` and `0x80B0DE70`
/// confirm the `this`-only signature.
pub unsafe fn fn_80b0d150(this: usize) -> u32 {
    if call1(W138_FN_80169020, (this + 0x640) as u32) == 0 {
        return 0;
    }
    if call1(W138_FN_80169020, (this + 0x678) as u32) == 0 {
        return 0;
    }
    1
}

/// Teresa-tail collision-area release.
///
/// # Original
/// - Ghidra: `FUN_80b0c0d0` at `0x80B0C0D0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0c0d0_FUN_80b0c0d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the tail actor; `+0x8D4` is its collision area.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// `0x8008C380(this + 0x8D4)` unlinks the area.
///
/// # Safety
/// The actor and its collision area must be live.
///
/// # Confidence
/// high - the export is clean and agrees with the ten words line for line.
pub unsafe fn fn_80b0c0d0(this: usize) -> u32 {
    let _ = call1(W139_FN_8008C380, (this + 0x8D4) as u32);
    1
}

// --- 124b. two-node matrix commit ------------------------------------------

/// Commits two matrix nodes with a `24.0` drop on the copied triad.
///
/// The `+0x394` sub-node is asked twice, through its `+0x28` handle and that
/// handle's `+0x14` slot, whether either probe payload exists; when both say
/// "no" the spin angle `+0x9DC` advances by `0x400`. The body then lifts the y
/// by `3.0 * sin(spin)` and builds the primary `+0x7C` matrix from the position
/// and the three angles, copies it into `+0x588`, reads row 3 (translation) into
/// `+0x988..+0x990` and row 0 into `+0x9A0..+0x9A8`. When `+0x9C8` is set, the
/// primary matrix is rebuilt and copied into the render-only `+0x5C8` node.
/// Finally the triad is re-read, its third component is dropped by `24.0` (or
/// `24.0 * +0xE4` when `+0x9D0 == 1`), and the zero-angle matrix is copied into
/// `+0x548`.
///
/// # Original
/// - Ghidra: `FUN_80b0c540` at `0x80B0C540` (848 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0c540_FUN_80b0c540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x07C` the primary matrix, `+0x0AC/0x0B0/0x0B4` the
///   position, `+0x100/0x102/0x104` the `s16` pitch/yaw/roll, `+0x0DC` the
///   holder offset, `+0x0E4` the scale, `+0x394` the sub-node, `+0x548`,
///   `+0x588` and `+0x5C8` the three holders, `+0x988/0x98C/0x990` and
///   `+0x9A0/0x9A4/0x9A8` the two read-back triads, `+0x9C8` the render flag,
///   `+0x9D0` the scale-the-drop flag and `+0x9DC` the spin angle.
///
/// # Side effects
/// Rewrites the three holders and both triads, advances `+0x9DC`, and calls
/// `0x80064AF0`, `0x801C0BD0`, the three holder-angle setters, the four holder
/// primitives and `0x80168180`.
///
/// # Safety
/// The `+0x394` node and both of its vtables must be live; the holders must be
/// initialised.
///
/// # Confidence
/// high - all 212 reachable words are accounted for and agree with the export.
/// Two specification details were corrected from the stream: the drop applies
/// to the *third* component (z) and the lift uses `sin`, not `cos`.
pub unsafe fn fn_80b0c540(this: usize) {
    let node = this + 0x394;
    let mut pos = crate::platform::GuestLocal::new( [read_f32(this + 0xAC), read_f32(this + 0xB0), read_f32(this + 0xB4)]);
    let mut angles = crate::platform::GuestLocal::new( [
        read_i16(this + 0x100),
        read_i16(this + 0x102),
        read_i16(this + 0x104),
    ]);

    // 1. two "does this sub-animation exist" probes through the node handle.
    let handle = w141_vcall0(node as u32, 0x28);
    if w141_vcall1(handle, 0x14, crate::platform::rel(W142_KEY_80B78988)) == 0 {
        let handle = w141_vcall0(node as u32, 0x28);
        if w141_vcall1(handle, 0x14, crate::platform::rel(W142_KEY_80B789C8)) == 0 {
            platform::write_u16(
                this + 0x9DC,
                read_i16(this + 0x9DC).wrapping_add(0x400) as u16,
            );
        }
    }

    // 2. lift the y and build the effective position.
    let a = w142_qr3_u16(this + 0x9DC) * read_f32(crate::platform::rel(W142_F32_80B31E50));
    pos[1] += read_f32(crate::platform::rel(W142_F32_80B31E54)) * w141_sin16(a);
    call3(FN_80064AF0, pos.as_mut_ptr() as u32, angles.as_mut_ptr() as u32, 1);

    // 3. primary node.
    let _ = call4_f64x3(
        FN_801C0BD0,
        pos[0] as f64,
        pos[1] as f64,
        pos[2] as f64,
        (this + 0x7C) as u32,
    );
    let mut yaw = crate::platform::GuestLocal::new( [angles[1] as u16]);
    call2(FN_8016EDD0, (this + 0x7C) as u32, yaw.as_mut_ptr() as u32);
    let mut pitch = crate::platform::GuestLocal::new( [angles[0] as u16]);
    call2(FN_8016ECB0, (this + 0x7C) as u32, pitch.as_mut_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [angles[2] as u16]);
    call2(FN_8016EEF0, (this + 0x7C) as u32, roll.as_mut_ptr() as u32);
    call2(FN_8016A170, (this + 0x588) as u32, (this + 0x7C) as u32);
    call2(FN_8016A150, (this + 0x588) as u32, (this + 0xDC) as u32);
    call2(FN_8016A1A0, (this + 0x588) as u32, 0);
    call1(FN_80168400, (this + 0x588) as u32);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(FN_80168180, (this + 0x588) as u32, 3, matrix.as_mut_ptr() as u32);
    platform::write_u32(this + 0x988, matrix[3]);
    platform::write_u32(this + 0x98C, matrix[7]);
    platform::write_u32(this + 0x990, matrix[11]);
    call3(FN_80168180, (this + 0x588) as u32, 0, matrix.as_mut_ptr() as u32);
    platform::write_u32(this + 0x9A0, matrix[3]);
    platform::write_u32(this + 0x9A4, matrix[7]);
    platform::write_u32(this + 0x9A8, matrix[11]);

    if platform::read_u32(this + 0x9C8) != 0 {
        let _ = call4_f64x3(
            FN_801C0BD0,
            pos[0] as f64,
            pos[1] as f64,
            pos[2] as f64,
            (this + 0x7C) as u32,
        );
        let mut yaw = crate::platform::GuestLocal::new( [angles[1] as u16]);
        call2(FN_8016EDD0, (this + 0x7C) as u32, yaw.as_mut_ptr() as u32);
        let mut pitch = crate::platform::GuestLocal::new( [angles[0] as u16]);
        call2(FN_8016ECB0, (this + 0x7C) as u32, pitch.as_mut_ptr() as u32);
        let mut roll = crate::platform::GuestLocal::new( [angles[2] as u16]);
        call2(FN_8016EEF0, (this + 0x7C) as u32, roll.as_mut_ptr() as u32);
        call2(FN_8016A170, (this + 0x5C8) as u32, (this + 0x7C) as u32);
        call2(FN_8016A150, (this + 0x5C8) as u32, (this + 0xDC) as u32);
        call2(FN_8016A1A0, (this + 0x5C8) as u32, 0);
    }

    // 4. drop the copied triad and commit the second node.
    let mut triad = crate::platform::GuestLocal::new( [
        read_f32(this + 0x988),
        read_f32(this + 0x98C),
        read_f32(this + 0x990),
    ]);
    let drop = if platform::read_u32(this + 0x9D0) == 1 {
        read_f32(crate::platform::rel(W142_F32_80B31E58)) * read_f32(this + 0xE4)
    } else {
        read_f32(crate::platform::rel(W142_F32_80B31E58))
    };
    triad[2] -= drop;
    let mut flat = crate::platform::GuestLocal::new( [0i16; 3]);
    call3(FN_80064AF0, triad.as_mut_ptr() as u32, flat.as_mut_ptr() as u32, 1);
    let _ = call4_f64x3(
        FN_801C0BD0,
        triad[0] as f64,
        triad[1] as f64,
        triad[2] as f64,
        (this + 0x7C) as u32,
    );
    let mut yaw = crate::platform::GuestLocal::new( [0u16]);
    call2(FN_8016EDD0, (this + 0x7C) as u32, yaw.as_mut_ptr() as u32);
    let mut pitch = crate::platform::GuestLocal::new( [0u16]);
    call2(FN_8016ECB0, (this + 0x7C) as u32, pitch.as_mut_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [0u16]);
    call2(FN_8016EEF0, (this + 0x7C) as u32, roll.as_mut_ptr() as u32);
    call2(FN_8016A170, (this + 0x548) as u32, (this + 0x7C) as u32);
    call2(FN_8016A150, (this + 0x548) as u32, (this + 0xDC) as u32);
    call2(FN_8016A1A0, (this + 0x548) as u32, 0);
}

/// Picks the nearest live player in front of the actor.
///
/// Each of the four slots is resolved with `0x8005F900` and must be set in the
/// alive mask `0x80429CA8`. The signed x distance is
/// `this.x - (player.x + player.+0xD0)`; side 0 keeps negative distances and
/// every other side positive ones. When `+0x9D0 == 1`, a player whose `+0x348`
/// differs from the actor's is skipped. The smallest absolute distance wins;
/// with no hit the shared target query `0x80064740` supplies the fallback.
///
/// # Original
/// - Ghidra: `FUN_80b0d380` at `0x80B0D380` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0d380_FUN_80b0d380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the searching actor; `+0xAC` the x, `+0x348` the side byte and
///   `+0x9D0` the strict-side flag.
///
/// # Returns
/// The chosen player pointer, or the `0x80064740` result (`0` when no target).
///
/// # Side effects
/// None beyond the four `0x8005F900` lookups and the fallback call.
///
/// # Safety
/// The mask global and every resolved player must be live.
///
/// # Confidence
/// high - the four-slot loop, the mask test, the side split, the strict-side
/// filter and the `1e9` seed are literal; the two constants used for the
/// compare (`0x80B31E34`, `0x80B31E88`) were read out of the image.
pub unsafe fn fn_80b0d380(this: usize) -> usize {
    let mut best = 0usize;
    let mut best_d = read_f32(crate::platform::rel(W142_F32_80B31E88));
    // `lbz r4,0x80429CA8`: the player mask is a byte.
    let mask = platform::read_u8(W142_DAT_80429CA8) as u32;
    let side = platform::read_u8(this + 0x348);
    let strict = platform::read_u32(this + 0x9D0) == 1;
    let px = read_f32(this + 0xAC);

    let mut slot = 0u32;
    while slot < 4 {
        let player = call1(FN_8005F900, slot) as usize;
        if player != 0 && (mask & ((1u64 << ((slot & 0xFF) & 63)) as u32)) != 0 {
            let d = px - (read_f32(player + 0xAC) + read_f32(player + 0xD0));
            let mut keep = false;
            if side == 0 {
                if d < read_f32(crate::platform::rel(W142_F32_80B31E34)) {
                    keep = true;
                }
            } else if d > read_f32(crate::platform::rel(W142_F32_80B31E34)) {
                keep = true;
            }
            if keep {
                // `xor. r0,r4,r5; beq` (0x7C802A79, once misprinted `xnor`): with
                // `+0x9D0 == 1` a player is kept only when its `+0x348` byte
                // equals this actor's.
                if strict && platform::read_u8(player + 0x348) != side {
                    keep = false;
                }
                if keep && d.abs() < best_d {
                    best = player;
                    best_d = d.abs();
                }
            }
        }
        slot += 1;
    }

    if best == 0 {
        // `addi r4,r1,8`: the query fills a two-float slot of this frame.
        let mut point = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
        best = call2(W142_FN_80064740, this as u32, point.as_mut_ptr() as u32) as usize;
    }
    best
}

/// Measures the x delta to the current target and stages the neighbour anchor.
///
/// The target comes from [`fn_80b0d380`]. When one exists, the output x is the
/// target's x and the output y is the target's `y + +0xD4` plus a per-`+0x9E6`
/// offset table entry, or that sum minus `8.0` when `+0x9D0 != 0`. The return
/// value is the x delta `out.x - this.x`, or `0.0` when no target was found.
///
/// # Original
/// - Ghidra: `FUN_80b0d2a0` at `0x80B0D2A0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0d2a0_FUN_80b0d2a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC` the x, `+0x9D0` the drop flag and `+0x9E6` the
///   offset-table index.
/// - `out`: a two-float destination; `out[0]` receives x and `out[1]` the anchor
///   y. `out[2]` is not written by the original.
///
/// # Returns
/// `out.x - this.x`, or `0.0` when [`fn_80b0d380`] found no target.
///
/// # Side effects
/// Writes `out[0]` and `out[1]`.
///
/// # Safety
/// `out` must have room for at least two `f32`.
///
/// # Confidence
/// medium - every store and the `{0, 8, 16, -8}` table are literal; the *role*
/// of the two words (`+0xD4` as a y bias, `+0x9E6` as a table index) is
/// inferred from the table values.
pub unsafe fn fn_80b0d2a0(this: usize, out: usize) -> f32 {
    let target = platform::in_frame(crate::platform::rel(0x80B0_D380u32), || fn_80b0d380(this));
    let mut delta = read_f32(crate::platform::rel(W142_F32_80B31E34));
    if target != 0 {
        let ty = read_f32(target + 0xB0);
        let bias = read_f32(target + 0xD4);
        write_f32(out, read_f32(target + 0xAC));
        if platform::read_u32(this + 0x9D0) == 0 {
            let idx = platform::read_u8(this + 0x9E6) as usize;
            write_f32(
                out + 4,
                ty + bias + read_f32(crate::platform::rel(W142_TABLE_80B31E68) + 4 * idx),
            );
        } else {
            write_f32(out + 4, (ty + bias) - read_f32(crate::platform::rel(W142_F32_80B31E38)));
        }
        delta = read_f32(out) - read_f32(this + 0xAC);
    }
    delta
}

/// Advances the `Wm_en_teresatail` follow step.
///
/// With a target from [`fn_80b0d380`], the body declares "arrived" when the
/// target's x equals the actor's x exactly; otherwise it asks the approach test
/// `0x80B0D6E0`, and when that says "keep moving" it re-arms the tail model
/// through vtable `+0xA0`, refreshes the base actor and, while `+0x9E2 == 1`,
/// plays cue `0x1E3`. An "arrived" answer clears both velocity words, sets
/// `+0x500 = 4` and `+0x9E2 = 0x10` and raises the `0x80B78988` message; the
/// shared tail [`fn_80b0c890`] runs in either case.
///
/// # Original
/// - Ghidra: `FUN_80b0d9a0` at `0x80B0D9A0` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0d9a0_FUN_80b0d9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the tail actor; `+0xAC` the x, `+0xE8`/`+0xEC` the velocity,
///   `+0x500` the gate, `+0x60` the message vtable, `+0x7AC` the model object
///   (slot `0xA0`), `+0x988` its argument block and `+0x9E2` the state word.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0x500` and `+0x9E2`; plays cue `0x1E3`, rebinds
/// the tail model and sends the `0x80B78988` message.
///
/// # Safety
/// The two vtables and the model object must be live; the string argument is
/// the in-image `Wm_en_teresatail`.
///
/// # Confidence
/// medium - the exact-equality "arrived" test, the cue, the three state writes
/// and the six-argument vtable call are literal; `0x80B0D6E0` has no export, so
/// only its call position is established.
pub unsafe fn fn_80b0d9a0(this: usize) {
    let mut arrived = false;
    let target = platform::in_frame(crate::platform::rel(0x80B0_D380u32), || fn_80b0d380(this));
    if target == 0 {
        return;
    }
    let tx = read_f32(target + 0xAC);
    if tx - read_f32(this + 0xAC) == read_f32(crate::platform::rel(W142_F32_80B31E34)) {
        arrived = true;
    } else if call1(crate::platform::rel(W142_FN_80B0D6E0), this as u32) == 0 {
        let object = (this + 0x7AC) as u32;
        let vtable = platform::read_u32(object as usize) as usize;
        let entry = platform::read_u32(vtable + 0xA0) as usize;
        let f = crate::platform::guest_fn!(entry, fn(u32, u32, u32, u32, u32, u32));
        f(object, crate::platform::rel(W142_STR_80B68030), 0, (this + 0x988) as u32, 0, 0);

        call1(FN_8006CD40, this as u32);
        if platform::read_u16(this + 0x9E2) == 1 {
            // `addi r3,r1,8`: the original's own slot.
            let mut pos = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
            call2(FN_8006A4B0, pos.as_mut_ptr() as u32, (this + 0xAC) as u32);
            let _ = call4(
                FN_80197F00,
                platform::read_u32(DAT_80429D5C),
                0x1E3,
                pos.as_mut_ptr() as u32,
                0,
            );
        }
    } else {
        arrived = true;
    }

    if arrived {
        let zero = read_f32(crate::platform::rel(W142_F32_80B31E34));
        write_f32(this + 0xE8, zero);
        write_f32(this + 0xEC, zero);
        platform::write_u16(this + 0x500, 4);
        platform::write_u16(this + 0x9E2, 0x10);
        // `lwz r12,0x60(r29)` / `lwz r12,0xD4(r12)` with `r3 = this`: the
        // actor's vtable is at `+0x60`, but the call's `this` is the actor.
        let vtable = platform::read_u32(this + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W142_KEY_80B78988),
        );
    }
    let _ = platform::in_frame(crate::platform::rel(0x80B0_C890u32), || fn_80b0c890(this));
}

// --- 127b.5 `0x80B0C900` `daEnTeresa_c` model binder -------------------------

/// Binds `g3d/teresa.brres` and the A, B and fog animation sets.
///
/// The body is one straight-line binder with no branch. The three characters
/// are `teresaA` (`+0x588`), `teresaB` (`+0x5C8`) and `fog` (`+0x548`, chr id
/// `0x224`). Set A binds the `wait` texture pattern at `+0x640`, the
/// `shay_teresaA` tex-srt at `+0x6B4` and the `shay_teresaA` vis at `+0x73C`;
/// set B binds `shay_teresaB` at `+0x678`/`+0x6E0`/`+0x774`; the fog set binds
/// `fog` at `+0x608` and the `fog` tex-srt at `+0x710`. Every blend uses the
/// `1.0` weight, and set A alone runs the extra `0x80166D10` step.
///
/// # Original
/// - Ghidra: `FUN_80b0c900` at `0x80B0C900` (1140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0c900_FUN_80b0c900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnTeresa_c` actor; `+0x528` the model holder,
///   `+0x544` the brres word.
///
/// # Side effects
/// Allocates the brres and writes the nine holders plus their animation
/// objects; calls the `+0x18` slot of both characters.
///
/// # Safety
/// `this` and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the binder is straight-line and all eight name strings are in the
/// image; the A-set pattern is `wait`, not `teresaA`.
pub unsafe fn fn_80b0c900(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let brres = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038).wrapping_add(4),
        crate::platform::rel(W145_STR_80B67F70),
        crate::platform::rel(W145_STR_80B67F5C),
    );
    platform::write_u32(this + 0x544, brres);

    // --- set A ---
    let mut chr_a = crate::platform::GuestLocal::new( [call2(FN_80239E30, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67F78))]);
    call6(
        FN_80169D90,
        (this + 0x588) as u32,
        chr_a.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        99,
        1,
        0,
    );
    call1(W145_FN_80064BD0, (this + 0x588) as u32);

    let mut pat_a = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67F80))]);
    call5(
        FN_801650D0,
        (this + 0x640) as u32,
        chr_a.as_ptr() as u32,
        pat_a.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
    );
    call4(
        FN_801651F0,
        (this + 0x640) as u32,
        (this + 0x588) as u32,
        pat_a.as_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x588) as u32,
        (this + 0x640) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x640) as u32,
    );

    let mut srt_a = crate::platform::GuestLocal::new( [call2(FN_8023A200, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67F88))]);
    call6(
        FN_80166830,
        (this + 0x6B4) as u32,
        chr_a.as_ptr() as u32,
        srt_a.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
        1,
    );
    call5(
        FN_80166BD0,
        (this + 0x6B4) as u32,
        (this + 0x588) as u32,
        srt_a.as_ptr() as u32,
        0,
        1,
    );
    let holder = this + 0x588;
    let vtable = platform::read_u32(holder) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        holder as u32,
        (this + 0x6B4) as u32,
    );
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x6B4) as u32,
        0,
    );
    call2(W145_FN_80166D10, (this + 0x6B4) as u32, 0);

    let mut vis_a = crate::platform::GuestLocal::new( [call2(W145_FN_8023A120, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67F88))]);
    call5(
        W145_FN_80167C40,
        (this + 0x73C) as u32,
        chr_a.as_ptr() as u32,
        vis_a.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
    );
    call4(
        W145_FN_80167D60,
        (this + 0x73C) as u32,
        (this + 0x588) as u32,
        vis_a.as_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x588) as u32,
        (this + 0x73C) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x73C) as u32,
    );

    // --- set B ---
    let mut chr_b = crate::platform::GuestLocal::new( [call2(FN_80239E30, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67F98))]);
    call6(
        FN_80169D90,
        (this + 0x5C8) as u32,
        chr_b.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        99,
        1,
        0,
    );
    call1(W145_FN_80064BD0, (this + 0x5C8) as u32);

    let mut pat_b = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67FA0))]);
    call5(
        FN_801650D0,
        (this + 0x678) as u32,
        chr_b.as_ptr() as u32,
        pat_b.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
    );
    call4(
        FN_801651F0,
        (this + 0x678) as u32,
        (this + 0x5C8) as u32,
        pat_b.as_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x5C8) as u32,
        (this + 0x678) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x678) as u32,
    );

    let mut srt_b = crate::platform::GuestLocal::new( [call2(FN_8023A200, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67FA0))]);
    call6(
        FN_80166830,
        (this + 0x6E0) as u32,
        chr_b.as_ptr() as u32,
        srt_b.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
        1,
    );
    call5(
        FN_80166BD0,
        (this + 0x6E0) as u32,
        (this + 0x5C8) as u32,
        srt_b.as_ptr() as u32,
        0,
        1,
    );
    let holder = this + 0x5C8;
    let vtable = platform::read_u32(holder) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        holder as u32,
        (this + 0x6E0) as u32,
    );
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x6E0) as u32,
        0,
    );

    let mut vis_b = crate::platform::GuestLocal::new( [call2(W145_FN_8023A120, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67FA0))]);
    call5(
        W145_FN_80167C40,
        (this + 0x774) as u32,
        chr_b.as_ptr() as u32,
        vis_b.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
    );
    call4(
        W145_FN_80167D60,
        (this + 0x774) as u32,
        (this + 0x5C8) as u32,
        vis_b.as_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x5C8) as u32,
        (this + 0x774) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x774) as u32,
    );

    // --- fog set ---
    let mut fog = crate::platform::GuestLocal::new( [call2(FN_80239E30, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67FB0))]);
    call6(
        FN_80169D90,
        (this + 0x548) as u32,
        fog.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0x224,
        1,
        0,
    );
    call1(W145_FN_80064BD0, (this + 0x548) as u32);

    let mut fog_pat = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67FB0))]);
    call5(
        FN_801650D0,
        (this + 0x608) as u32,
        fog.as_ptr() as u32,
        fog_pat.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
    );
    call4(
        FN_801651F0,
        (this + 0x608) as u32,
        (this + 0x548) as u32,
        fog_pat.as_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x548) as u32,
        (this + 0x608) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x608) as u32,
    );

    let mut fog_srt = crate::platform::GuestLocal::new( [call2(FN_8023A270, (this + 0x544) as u32, crate::platform::rel(W145_STR_80B67FB0))]);
    call6(
        FN_80167420,
        (this + 0x710) as u32,
        fog.as_ptr() as u32,
        fog_srt.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
        1,
    );
    call5(
        FN_80167800,
        (this + 0x710) as u32,
        (this + 0x548) as u32,
        fog_srt.as_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W145_F32_80B31E5C)) as f64,
        (this + 0x548) as u32,
        (this + 0x710) as u32,
    );

    call1(FN_800690E0, (this + 0x528) as u32);
}

// --- 129b.3 `0x80B0D6E0` turn-order heading/pitch governor ------------------

/// Steps the actor's side latch, tilt, vertical speed and facing angle
/// toward a turn target.
///
/// The target distance `d` and the target y come from `0x80B0D2A0`; the
/// turn-order test `0x80B0D4D0` returns `0` when it is not this actor's turn.
/// The tilt `+0xE8` and pitch speed `+0xEC` are clamped against the four
/// `0.625/1.0` and `0.0078125/0.03125/0.5` tables at `0x80B31E90..EC0`, then
/// the facing angle `+0x100` is stepped by the clamped yaw.
///
/// # Original
/// - Ghidra: `FUN_80b0d6e0` at `0x80B0D6E0` (696 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0d6e0_FUN_80b0d6e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` side byte, `+0xE8`/`+0xEC` tilt/pitch,
///   `+0x9D4` table row, `+0x9E0`/`+0x9E2` latches, `+0x500` mode word,
///   `+0x100` facing angle.
///
/// # Returns
/// `1` when the governor deferred (`0x80B0D4D0` said "not my turn"), `0`
/// when it ran.
///
/// # Side effects
/// Writes the side byte, both latches, the tilt/pitch words and `+0x100`.
///
/// # Safety
/// `this` and the two local callees must be live.
///
/// # Confidence
/// high - the tables, clamps, `0xE38` bound and call order are literal; the
/// `f31` save in the prologue is a spill, not an incoming float.
pub unsafe fn fn_80b0d6e0(this: usize) -> u32 {
    let mut target = crate::platform::GuestLocal::new( [0u32; 2]);
    let distance = platform::in_frame(crate::platform::rel(0x80B0_D2A0u32), || fn_80b0d2a0(this, target.as_mut_ptr() as usize));

    if call1(crate::platform::rel(0x80B0_D4D0), this as u32) == 0 {
        return 1;
    }
    if platform::read_u16(this + 0x9E2) != 0 {
        return 0;
    }

    let side = if distance < 0.0 { 1u32 } else { 0 };
    if platform::read_u8(this + 0x348) as u32 != side
        && platform::read_u16(this + 0x9E0) == 0
    {
        platform::write_u16(this + 0x9E0, 1);
        platform::write_u8(this + 0x348, platform::read_u8(this + 0x348) ^ 1);
    }

    if platform::read_u16(this + 0x500) == 0 && platform::read_u16(this + 0x9E0) == 0 {
        let idx = ((platform::read_i32(this + 0x9D4) * 2 + side as i32) & 0xFF) as usize;
        let limit = read_f32(crate::platform::rel(0x80B3_1E90) + idx * 4);
        let mut tilt = read_f32(this + 0xE8);
        let mut carry = false;
        if side == 0 {
            if limit < tilt {
                tilt = limit;
            } else {
                carry = true;
            }
        } else if tilt < limit {
            tilt = limit;
        } else {
            carry = true;
        }
        if carry {
            tilt += read_f32(crate::platform::rel(0x80B3_1EB0) + idx * 4);
        }
        write_f32(this + 0xE8, tilt);
    }

    let target_y = read_f32(target.as_ptr() as usize + 4);
    let dy = target_y - (read_f32(crate::platform::rel(0x80B3_1E38)) + read_f32(this + 0xB0));
    if dy.abs() >= read_f32(crate::platform::rel(0x80B3_1ED0)) {
        if platform::read_u16(this + 0x500) == 0 && platform::read_u16(this + 0x9E0) == 0 {
            let idx = ((platform::read_i32(this + 0x9D4) * 2
                + if dy < 0.0 { 1 } else { 0 })
                & 0xFF) as usize;
            let limit = read_f32(crate::platform::rel(0x80B3_1EA0) + idx * 4);
            let mut pitch = read_f32(this + 0xEC);
            let mut carry = false;
            if dy >= 0.0 {
                if limit <= pitch {
                    pitch = limit;
                } else {
                    carry = true;
                }
            } else if pitch <= limit {
                pitch = limit;
            } else {
                carry = true;
            }
            if carry {
                pitch += read_f32(crate::platform::rel(0x80B3_1EC0) + idx * 4);
            }
            write_f32(this + 0xEC, pitch);
        }
    } else {
        write_f32(this + 0xEC, read_f32(crate::platform::rel(0x80B3_1E34)));
    }

    // `addi r0,r3,-0x4000` / `+0x4000`, then `extsh`: the sum wraps to 16 bits.
    let mut yaw = if platform::read_u8(this + 0x348) == 0 {
        call2_f64_f64(FN_801611C0, distance as f64, dy as f64).wrapping_sub(0x4000) as i16 as i32
    } else {
        call2_f64_f64(FN_801611C0, distance as f64, -(dy as f64)).wrapping_add(0x4000) as i16 as i32
    };
    if yaw < -0xE37 {
        yaw = -0xE38;
    }
    if yaw > 0xE37 {
        yaw = 0xE38;
    }

    let mut angle = crate::platform::GuestLocal::new( platform::read_u16(this + 0x100) as i16);
    call3(
        FN_8015F4F0,
        ((angle.as_mut_ptr() as *mut i16)) as u32,
        yaw as u32,
        0x100,
    );
    platform::write_u16(this + 0x100, *angle as u16);
    0
}

// --- 130b.7 `0x80B0D4D0` turn-order verdict ---------------------------------

/// Reports whether the actor may act this turn.
///
/// The body scans the four player slots and measures
/// `this.x - (player.x + player.+0xD0)`. A player is "in front" when that delta
/// is negative for a side-`0` actor and positive otherwise; the effective side
/// flips when the player flag `0x35` is set. Variant A (`+0x9D0 == 0`) returns
/// `0` on the first front player that lacks flag `0x33` and whose side differs
/// from the actor's. Variant B counts the front players and returns `0` only
/// when at least one exists and every one of them has a different side.
///
/// # Original
/// - Ghidra: `FUN_80b0d4d0` at `0x80B0D4D0` (520 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0d4d0_FUN_80b0d4d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC` x, `+0x348` side byte, `+0x9D0` variant word.
///
/// # Returns
/// `0` when the actor must yield, `1` when it may act.
///
/// # Side effects
/// None; only player reads and two flag queries.
///
/// # Safety
/// `0x8005F900` and the player actors must be live.
///
/// # Confidence
/// high - both loops and all four comparisons are literal. The raw direction is
/// `dx < 0` for side `0` (`bc 4,0` at `0x80B0D574`) and `dx > 0` otherwise
/// (`bc 4,1` at `0x80B0D564`), which is what the export's `<`/`>` show; the
/// specification page's port note has those two swapped.
pub unsafe fn fn_80b0d4d0(this: usize) -> u32 {
    let zero = read_f32(crate::platform::rel(0x80B3_1E34));
    let this_x = read_f32(this + 0xAC);
    let this_side = platform::read_u8(this + 0x348);

    if platform::read_u32(this + 0x9D0) == 0 {
        for i in 0..4usize {
            let player = call1(0x8005_F900, i as u32) as usize;
            if player == 0 || (platform::read_u8(DAT_80429CA8) as u32 & (1 << i)) == 0 {
                continue;
            }
            let mut side = platform::read_u8(player + 0x348);
            let dx = this_x - (read_f32(player + 0xAC) + read_f32(player + 0xD0));
            let front = if this_side == 0 { dx < zero } else { dx > zero };
            if call2(0x8005_6CF0, player as u32, 0x35) != 0 {
                side ^= 1;
            }
            if front
                && call2(0x8005_6CF0, player as u32, 0x33) == 0
                && this_side != side
            {
                return 0;
            }
        }
        1
    } else {
        let mut count: u8 = 0;
        let mut all_diff = true;
        for i in 0..4usize {
            let player = call1(0x8005_F900, i as u32) as usize;
            if player == 0 || (platform::read_u8(DAT_80429CA8) as u32 & (1 << i)) == 0 {
                continue;
            }
            let mut side = platform::read_u8(player + 0x348);
            let dx = this_x - (read_f32(player + 0xAC) + read_f32(player + 0xD0));
            let front = if this_side == 0 { dx < zero } else { dx > zero };
            if front {
                count = count.wrapping_add(1);
                if call2(0x8005_6CF0, player as u32, 0x35) != 0 {
                    side ^= 1;
                }
                if this_side == side {
                    all_diff = false;
                }
            }
        }
        if count != 0 && all_diff {
            0
        } else {
            1
        }
    }
}

// --- 133b.14 `0x80B0CD80` `daEnTeresa_c` body binder -------------------------

/// Binds the `wait` / `shay_teresaA` body clip and its optional second holder.
///
/// The variant selects one of the two name pointers at `0x80B67FD0` and one of
/// the two flag words at `0x80B31E60` (`0`, `1`). The node is resolved under
/// `+0x544`, filed under `+0x640` with clip holder `+0x588`, blended with `1.0`
/// through `0x80169F80` and advanced through `0x801680E0` with `0.0`. Variant
/// `1` additionally resolves the same name through `0x8023A200`, applies it to
/// the second holder `+0x6B4`, calls that holder's `+0x18` virtual with the
/// holder, sets `1.0`/`0.0` on it and releases `+0x73C`; variant `0` releases
/// `+0x73C` and stops `+0x6B4`. The variant is latched at `+0x9B4`.
///
/// # Original
/// - Ghidra: `FUN_80b0cd80` at `0x80B0CD80` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0cd80_FUN_80b0cd80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Teresa actor; `+0x544` model, `+0x588` clip holder, `+0x640`
///   animation holder, `+0x6B4` second holder, `+0x73C` release node.
/// - `variant`: `0` = `wait`, `1` = `shay_teresaA`.
///
/// # Side effects
/// Binds the clip, may bind the second holder, and writes `+0x9B4`.
///
/// # Safety
/// The model and both holders must be constructed, and `variant` must be `0` or
/// `1` (the tables are not bounds-checked).
///
/// # Confidence
/// medium - every call, constant and store is literal; which of the two names
/// is the base body and which is the alternative is `// inferred:` from the
/// caller's `call2(..., 1)` / `call2(..., 0)` sites.
pub unsafe fn fn_80b0cd80(this: usize, variant: u32) {
    let name = platform::read_u32(crate::platform::rel(0x80B6_7FD0) + variant as usize * 4);
    let flag = platform::read_u32(crate::platform::rel(0x80B3_1E60) + variant as usize * 4);
    let node = call2(FN_8023A0B0, (this + 0x544) as u32, name);
    let mut descriptor = crate::platform::GuestLocal::new( [node]);
    call4(
        FN_801651F0,
        (this + 0x640) as u32,
        (this + 0x588) as u32,
        descriptor.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B3_1E5C)) as f64,
        (this + 0x588) as u32,
        (this + 0x640) as u32,
    );
    // `bl 0x80168FE0` (not `0x801680E0`).
    call2_f64(FN_80168FE0, read_f32(crate::platform::rel(0x80B3_1E34)) as f64, (this + 0x640) as u32);

    if variant == 1 {
        let second_node = call2(FN_8023A200, (this + 0x544) as u32, name);
        let mut second = crate::platform::GuestLocal::new( [second_node]);
        call5(
            FN_80166BD0,
            (this + 0x6B4) as u32,
            (this + 0x588) as u32,
            second.as_mut_ptr() as u32,
            0,
            flag,
        );
        let vtable = platform::read_u32(this + 0x588) as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (this + 0x588) as u32,
            (this + 0x6B4) as u32,
        );
        call3_f64(FN_80166F10, read_f32(crate::platform::rel(0x80B3_1E5C)) as f64, (this + 0x6B4) as u32, 0);
        call3_f64(FN_80166EF0, read_f32(crate::platform::rel(0x80B3_1E34)) as f64, (this + 0x6B4) as u32, 0);
        call2_f64(FN_80168FE0, read_f32(crate::platform::rel(0x80B3_1E34)) as f64, (this + 0x73C) as u32);
    } else {
        call2_f64(FN_80168FE0, read_f32(crate::platform::rel(0x80B3_1E34)) as f64, (this + 0x73C) as u32);
        call2(FN_80166D10, (this + 0x6B4) as u32, 0);
    }
    platform::write_u32(this + 0x9B4, variant);
}

// --- 133b.15 `0x80B0CEB0` Teresa tail binder ---------------------------------

/// Binds the `shay_teresaB` / `shay_teresaB_wait` tail clip and its second
/// holder.
///
/// The variant selects one of the two name pointers at `0x80B68000`. The node is
/// resolved under `+0x544`, filed under `+0x678` with clip holder `+0x5C8` and
/// flag `1`, blended with `1.0` and advanced with `1.0`. The same name is then
/// resolved through `0x8023A200`, applied to the second holder `+0x6E0`, whose
/// `+0x18` virtual is called with the holder, and `1.0` is set on it. The two
/// closing calls use the per-actor rate at `+0x6A0` for variant `0` and the
/// literal `0.0` for variant `1`. The variant is latched at `+0x9B8`.
///
/// # Original
/// - Ghidra: `FUN_80b0ceb0` at `0x80B0CEB0` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0ceb0_FUN_80b0ceb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Teresa actor; `+0x544` model, `+0x5C8` clip holder, `+0x678`
///   animation holder, `+0x6E0` second holder, `+0x6A0` the per-variant rate.
/// - `variant`: `0` = `shay_teresaB`, `1` = `shay_teresaB_wait`.
///
/// # Side effects
/// Binds the tail clip and the second holder and writes `+0x9B8`.
///
/// # Safety
/// The model and both holders must be constructed, and `variant` must be `0` or
/// `1`.
///
/// # Confidence
/// medium - every call, constant and store is literal; the roles of `+0x6A0`
/// (per-variant rate) and the holder numbers are `// inferred:`.
pub unsafe fn fn_80b0ceb0(this: usize, variant: u32) {
    let name = platform::read_u32(crate::platform::rel(0x80B6_8000) + variant as usize * 4);
    let node = call2(FN_8023A0B0, (this + 0x544) as u32, name);
    let mut descriptor = crate::platform::GuestLocal::new( [node]);
    call4(
        FN_801651F0,
        (this + 0x678) as u32,
        (this + 0x5C8) as u32,
        descriptor.as_mut_ptr() as u32,
        1,
    );
    call3_f64(FN_80169F80, 1.0, (this + 0x5C8) as u32, (this + 0x678) as u32);
    call2_f64(FN_801680E0, 1.0, (this + 0x678) as u32);

    let second_node = call2(FN_8023A200, (this + 0x544) as u32, name);
    let mut second = crate::platform::GuestLocal::new( [second_node]);
    call5(
        FN_80166BD0,
        (this + 0x6E0) as u32,
        (this + 0x5C8) as u32,
        second.as_mut_ptr() as u32,
        0,
        1,
    );
    let vtable = platform::read_u32(this + 0x5C8) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (this + 0x5C8) as u32,
        (this + 0x6E0) as u32,
    );
    call3_f64(FN_80166F10, 1.0, (this + 0x6E0) as u32, 0);

    let rate = if variant == 0 {
        read_f32(this + 0x6A0)
    } else {
        0.0
    };
    call2_f64(FN_80168FE0, rate as f64, (this + 0x678) as u32);
    call3_f64(FN_80166EF0, rate as f64, (this + 0x6E0) as u32, 0);
    platform::write_u32(this + 0x9B8, variant);
}
