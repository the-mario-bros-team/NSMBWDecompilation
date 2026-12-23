//! `daObjSpinParent_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8071bf20MaskA, ActUnk8071bf20MaskB, ActUnk8071bf20TagPointer};
use crate::game::layouts::{ActUnk8071bf20};
use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaObjSpinParent};
use crate::game::layouts::{DaObjSpinParentActor};
use crate::game::layouts::{DaObjSpinParentChild, DaObjSpinParentThis};


/// Loads `g3d/bolt.brres` and its single pane.
///
/// # Original
/// `FUN_8071C0D0`, `0x8071C0D0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071c0d0_FUN_8071c0d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - bolt object; accessor `+0x394`, resource `+0x3B0`, model
///   `+0x3B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/bolt.brres`, resolves the pane string at `0x8080945C`, binds it
/// with priority `0x20` and finalises it.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES name and the pane address are explicit.
pub unsafe fn load_bolt_model_8071c0d0(actor: usize) {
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
        crate::platform::rel(0x8080_945Cu32),
        crate::platform::rel(0x8080_944Cu32)
    );
    DaObjSpinParent::at(actor).set_unk_3b0(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaObjSpinParent::OFFSET_UNK_3B0, crate::platform::rel(0x8080_945Cu32));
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

// ---------------------------------------------------------------------------
// Wave 139: `0x8071` planner-bucket bodies (0x80717C10..0x8071FAA0)
//
// Two neighbouring families: a four-slot sound-channel record array at `+0x420`
// (`0x8071BF20..0x8071C6A0`) and the `NW4R` sub-object plumbing of the tall
// actor whose per-frame record array lives at `+0x434` (`0x8071F290..`).
// ---------------------------------------------------------------------------

/// Starts the sound channel of one four-byte record slot.
///
/// When the record's `+0x02` byte is clear it calls `0x800B3600(channel, 10)`
/// and sets the byte to `1`.
///
/// # Original
/// - Ghidra: `FUN_8071bf20` at `0x8071BF20` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bf20_FUN_8071bf20.c`
///
/// # Arguments
/// * `this` - four-byte record: `+0x00` enable, `+0x01` gate, `+0x02` playing,
///   `+0x03` retry counter.
/// * `channel` - channel index forwarded as the first argument of `0x800B3600`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B3600` and writes `this+0x02 = 1`.
///
/// # Safety
/// `this` must be a writable four-byte record and `0x800B3600` must accept the
/// channel index.
///
/// # Confidence
/// high - the guard, both constants and the call are literal; the register
/// carrying `channel` is forwarded untouched (`r5` is not read by the callee).
pub unsafe fn start_player_slot_effect_8071bf20(this: usize, channel: u32) {
    if DaObjSpinParentThis::at(this).unk_2() == 0 {
        // unknown: 0x800B3600 takes (channel, sound id); it reads engine state
        // through r13 and has no REL-visible contract.
        abi_call2!(0x800B_3600, channel, 10);
        DaObjSpinParentThis::at(this).set_unk_2(1);
    }
}

/// Stops the sound channel of one four-byte record slot.
///
/// When the record's `+0x02` byte is set it calls `0x800B3750(channel, 10,
/// arg3)` and clears the byte.
///
/// # Original
/// - Ghidra: `FUN_8071bf70` at `0x8071BF70` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bf70_FUN_8071bf70.c`
///
/// # Arguments
/// * `this` - the same four-byte record as [`start_player_slot_effect_8071bf20`].
/// * `channel` - channel index, forwarded to `0x800B3750`.
/// * `arg3` - third argument, forwarded untouched; this REL's callers pass
///   `0x3C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B3750` and writes `this+0x02 = 0`.
///
/// # Safety
/// `this` must be a writable four-byte record.
///
/// # Confidence
/// high - the guard, the two constants and the call are literal; `r5` is
/// forwarded untouched, which is why the third parameter is explicit.
pub unsafe fn stop_player_slot_effect_8071bf70(this: usize, channel: u32, arg3: u32) {
    if DaObjSpinParentThis::at(this).unk_2() != 0 {
        // unknown: 0x800B3750 forwards (channel, id, arg3) to 0x80157220.
        abi_call3!(0x800B_3750, channel, 10, arg3);
        DaObjSpinParentThis::at(this).set_unk_2(0);
    }
}

/// Clears one four-byte channel record.
///
/// # Original
/// - Ghidra: `FUN_8071bfc0` at `0x8071BFC0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bfc0_FUN_8071bfc0.c`
///
/// # Arguments
/// * `this` - four-byte record to clear.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four zero bytes.
///
/// # Safety
/// `this..this+4` must be writable.
///
/// # Confidence
/// high - four byte stores, nothing else.
pub unsafe fn set_unk_0_8071bfc0(this: usize) {
    ActUnk8071bf20::at(this).set_unk_0(0);
}

/// Steps one four-byte channel record from the two request bits.
///
/// Counts two failed attempts in `+0x03`, then starts or stops the channel
/// depending on the previous `+0x00` byte and `enable`, and latches both request
/// bits into `+0x00`/`+0x01`. On the second failed attempt it cancels the sound
/// through `0x800B3720(channel, 10, 0)` instead.
///
/// # Original
/// - Ghidra: `FUN_8071bfe0` at `0x8071BFE0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071bfe0_FUN_8071bfe0.c`
///
/// # Arguments
/// * `this` - four-byte record (see [`start_player_slot_effect_8071bf20`]).
/// * `channel` - channel index passed through to the sound helpers.
/// * `enable` - non-zero requests playback, zero requests a stop.
/// * `gate` - non-zero forces the state-machine path without an attempt count.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`start_player_slot_effect_8071bf20`] or [`stop_player_slot_effect_8071bf70`], or `0x800B3720` on the retry
/// overflow; writes `+0x00..+0x03`.
///
/// # Safety
/// `this` must be a writable four-byte record.
///
/// # Confidence
/// high - every branch is transcribed from the `bc` pairs, and both `!= 0`
/// latches are the stream's `neg`/`or`/`rlwinm` byte trick.
pub unsafe fn step_channel_record_8071bfe0(this: usize, channel: u32, enable: u32, gate: u32) {
    if DaObjSpinParentThis::at(this).unk_3() < 2 {
        let mut attempt = true;
        if gate != 0 && DaObjSpinParentThis::at(this).unk_1() == 0 {
            let step = DaObjSpinParentThis::at(this).unk_3().wrapping_add(1);
            DaObjSpinParentThis::at(this).set_unk_3(step);
            attempt = step < 2;
        }

        if attempt {
            if enable == 0 {
                if platform::read_u8(this + ActUnk8071bf20::OFFSET_UNK_0) != 0 {
                    crate::platform::in_frame(crate::platform::rel(0x8071_BF70u32), || stop_player_slot_effect_8071bf70(this, channel, 0x3C));
                }
            } else if platform::read_u8(this + ActUnk8071bf20::OFFSET_UNK_0) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x8071_BF20u32), || start_player_slot_effect_8071bf20(this, channel));
            }
            platform::write_u8(this + ActUnk8071bf20::OFFSET_UNK_0, (enable != 0) as u8);
            DaObjSpinParentThis::at(this).set_unk_1((gate != 0) as u8);
        } else {
            // unknown: 0x800B3720 is the cancel entry point of the same engine.
            abi_call3!(0x800B_3720, channel, 10, 0);
            DaObjSpinParentThis::at(this).set_unk_2(0);
        }
    }
}

/// Clears the four channel records at `+0x420`.
///
/// # Original
/// - Ghidra: `FUN_8071c2b0` at `0x8071C2B0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c2b0_FUN_8071c2b0.c`
///
/// # Arguments
/// * `this` - object owning the record array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`set_unk_0_8071bfc0`] four times.
///
/// # Safety
/// `this+0x420..+0x430` must be writable.
///
/// # Confidence
/// high - the loop bound is the literal `this+0x430` comparison.
pub unsafe fn reset_channel_records_8071c2b0(this: usize) {
    let mut record = this + 0x420;
    while record < this + 0x430 {
        set_unk_0_8071bfc0(record);
        record += 4;
    }
}

/// Steers the four channel records from the two request bit masks.
///
/// # Original
/// - Ghidra: `FUN_8071c300` at `0x8071C300` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c300_FUN_8071c300.c`
///
/// # Arguments
/// * `this` - object owning the record array at `+0x420`.
/// * `enable_mask` - one enable bit per slot, least significant bit first.
/// * `gate_mask` - one gate bit per slot, least significant bit first.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`step_channel_record_8071bfe0`] four times.
///
/// # Safety
/// `this+0x420..+0x430` must hold four writable records.
///
/// # Confidence
/// high - the shift loop and both `& 1` extractions are literal.
pub unsafe fn step_channel_records_8071c300(this: usize, enable_mask: u32, gate_mask: u32) {
    let mut enable = enable_mask;
    let mut gate = gate_mask;
    for slot in 0..4usize {
        crate::platform::in_frame(crate::platform::rel(0x8071_BFE0u32), || step_channel_record_8071bfe0(this + 0x420 + slot * 4, slot as u32, enable & 1, gate & 1));
        enable >>= 1;
        gate >>= 1;
    }
}

/// Stops all four channel records at `+0x420`.
///
/// # Original
/// - Ghidra: `FUN_8071c380` at `0x8071C380` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c380_FUN_8071c380.c`
///
/// # Arguments
/// * `this` - object owning the record array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`stop_player_slot_effect_8071bf70`] for each slot, with the slot index as the channel and
/// `0x3C` as the forwarded third argument.
///
/// # Safety
/// `this+0x420..+0x430` must hold four records.
///
/// # Confidence
/// high - the `mr r4,r30` / `li r5,0x3c` argument setup is literal.
pub unsafe fn stop_channel_records_8071c380(this: usize) {
    for slot in 0..4usize {
        crate::platform::in_frame(crate::platform::rel(0x8071_BF70u32), || stop_player_slot_effect_8071bf70(this + 0x420 + slot * 4, slot as u32, 0x3C));
    }
}

/// Refreshes the mount transform of the `+0x3B4` sub-object.
///
/// Places the `+0xAC` position, installs the `+0x102` halfword on the transform,
/// binds the `+0xDC` scale vector and then runs the sub-object's `+0x14`
/// virtual.
///
/// # Original
/// - Ghidra: `FUN_8071c620` at `0x8071C620` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c620_FUN_8071c620.c`
///
/// # Arguments
/// * `this` - actor with `+0x7C` transform, `+0xAC..+0xB4` position, `+0xDC`
///   scale vector, `+0x102` angle halfword and the `+0x3B4` sub-object.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Rebuilds the `+0x7C` matrix and calls `0x8016EDD0`, `0x8016A170`,
/// `0x8016A150` and the `+0x14` virtual of `this+0x3B4`.
///
/// # Safety
/// `this` must be a live actor with a live sub-object at `+0x3B4`.
///
/// # Confidence
/// high - every offset, store and call argument is literal.
pub unsafe fn update_spin_parent_model_matrix_8071c620(this: usize) -> u32 {
    let mut half = crate::platform::GuestLocal::new( [DBaseActor::at(this).angle().y() as u16]);
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z(),
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, half.as_mut_ptr() as usize);
    abi_call2!(0x8016_A170, this + 0x3B4, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0x3B4, this + DBaseActor::OFFSET_SCALE);
    vmethod0(this + 0x3B4, 0x14);
    1
}

/// Stops the channel array and resets the `+0x3C0` sound handle.
///
/// # Original
/// - Ghidra: `FUN_8071c6a0` at `0x8071C6A0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071c6a0_FUN_8071c6a0.c`
///
/// # Arguments
/// * `this` - object owning the channel array and the sound handle.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls [`stop_channel_records_8071c380`] and `0x800DAED0(this+0x3C0)`.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - Ghidra prints the first call argument-less because the helper takes no
/// declared parameters, but `r3` still holds `this` at the `bl` site.
pub unsafe fn stop_channel_array_8071c6a0(this: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x8071_C380u32), || stop_channel_records_8071c380(this));
    abi_call1!(0x800D_AED0, this + 0x3C0);
    1
}

/// Collects the four player slots that stand on a lift and returns the mode.
///
/// Walks the `+0x3D0` child list; for each child whose actor `+0x38C` byte is
/// `1`, reads the tag byte from the actor's `+0x6C` vtable slot, requires it to
/// be `0..3` and both flags `0x32`/`0x45` clear, ORs `1 << tag` into `mask_a`,
/// plays the `+0xAC` cue through `0x80128E60`, sets mode `1`, and - when flag
/// `0x2B` is set - keeps the largest-magnitude `+0x2520` halfword in
/// `best`, sets mode `2` and ORs the same bit into `mask_b`. The final `best` is
/// stored as the out halfword and the mode is returned.
///
/// # Original
/// - Ghidra: `FUN_8071c180` at `0x8071_C180` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8071c180_FUN_8071c180.c`
/// - Raw words: `bl 0x802DCD60` is `_savegpr_N`, so `r3..r6` (four live
///   arguments) survive; the list is `{+4 actor, +0xC next}` from `+0x3D0`;
///   `lwz r12,0x60(r27)` + `lwz r12,0x6C(r12)` is the actor slot; `slw r24,r26,r24`
///   is `1 << tag`; `exths`/`bl 0x802DE514` twice plus `cmp` implement the
///   magnitude comparison; `sth r23,0x0(r29)` is the out halfword.
///
/// # Arguments
/// * `this` - lift manager whose `+0x3D0` list is walked and whose `+0xAC` is
///   the cue argument.
/// * `out` - address of the `i16` receiving `best`.
/// * `mask_a` - presence bitmask, OR-ed for every accepted slot.
/// * `mask_b` - second bitmask, OR-ed for the flag-`0x2B` slots.
///
/// # Returns
/// `0` when no slot was accepted, `1` when one was, `2` when at least one
/// carried flag `0x2B`.
///
/// # Safety
/// `this`, its child list, and the four pointers must be valid.
///
/// # Confidence
/// high - the walk, the four gates, the signed tag index, the `1 << tag` mask,
/// the magnitude comparison and the three-way mode are literal. `0x802DE514`
/// is used through `abi_call1!` because its exact normalisation is not modelled
/// here (elsewhere in the crate it behaves as `abs`).
pub unsafe fn collect_lift_players_8071c180(this: usize, out: usize, mask_a: usize, mask_b: usize) -> u32 {
    let mut mode = 0u32;
    let mut best = 0i32;
    let mut child = DaObjSpinParent::at(this).unk_3d0() as usize;

    while child != 0 {
        let actor = DaObjSpinParentChild::at(child).unk_4() as usize;
        if DActor::at(actor).kind() == 1 {
            let tag_pointer = actor_method0(actor, 0x6C) as usize;
            let tag = ActUnk8071bf20TagPointer::at(tag_pointer).unk_0() as i8 as i32;

            if (tag as u32) < 4
                && abi_call2!(0x8005_6CF0, actor, 0x32) == 0
                && abi_call2!(0x8005_6CF0, actor, 0x45) == 0
            {
                let bit = 1u32 << tag;
                ActUnk8071bf20MaskA::at(mask_a).set_unk_0(ActUnk8071bf20MaskA::at(mask_a).unk_0() | bit);
                call_f32_u32(0x8012_8E60, DBaseActor::at(this).pos().x(), actor as u32);

                if abi_call2!(0x8005_6CF0, actor, 0x2B) != 0 {
                    let value = DaObjSpinParentActor::at(actor).unk_2520();
                    let current = abi_call1!(0x802D_E514, (best as i16 as i32) as u32) as i32;
                    let candidate = abi_call1!(0x802D_E514, value as i32 as u32) as i32;
                    if candidate >= current {
                        best = value as i32;
                    }
                    mode = 2;
                    ActUnk8071bf20MaskB::at(mask_b).set_unk_0(ActUnk8071bf20MaskB::at(mask_b).unk_0() | bit);
                }

                if mode == 0 {
                    mode = 1;
                }
            }
        }
        child = DaObjSpinParentChild::at(child).unk_c() as usize;
    }

    platform::write_u16(out, best as u16);
    mode
}
