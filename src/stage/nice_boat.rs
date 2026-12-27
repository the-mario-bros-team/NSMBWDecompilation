//! `daNiceBoat_c`: 68 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SBoatGlobalS;
use crate::game::layouts::{DActor, DActorState, DBaseActor, DaNiceBoat, DaPlBase, FBase, MVec3, SActorListNodeS, SInputMaskRecordS, SNiceBoatBeamS, SNiceBoatLightS, SNiceBoatLightSlotS, SNiceBoatPaletteS, SNiceBoatSlotS, SStageInfoS};
use crate::game::bases::*;


/// Places both beams from the bone-3 position, with a half-turn yaw split.
///
/// # Original
/// - Ghidra: `FUN_80703b40` at `0x80703B40` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703b40_FUN_80703b40.c`
///
/// # Arguments
/// * `owner` - boat-light actor; beams at `+0x574`, yaw at `+0xE04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads bone 3 into a position, then for each of the two beams stores
/// `0.0` at `+0xE0`, `0x28` at `+0xE4`, calls [`nice_boat_place_beam`] and subtracts
/// `0x8000` from the yaw.
///
/// # Safety
/// `owner` must be live and the model must have a bone 3.
///
/// # Confidence
/// high - the stride, the two stores, the yaw decrement and the two calls are
/// literal; only the matrix helper is unnamed.
pub unsafe fn nice_boat_place_beams(owner: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);

    abi_call3!(
        0x8016_8180,
        owner + DaNiceBoat::OFFSET_UNK_478,
        3,
        matrix.as_mut_ptr() as u32
    );
    abi_call2!(
        0x8016_F130,
        matrix.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32
    );

    let mut yaw = crate::game::layouts::RecNiceBoatPlaceBeamsOwner::at(owner as usize).unk_e04() as i16;
    let zero = platform::read_f32(crate::platform::rel(0x807C_C594)); // 0.0f
    let mut beam = owner + DaNiceBoat::OFFSET_UNK_574;
    loop {
        SNiceBoatBeamS::at(beam as usize).set_length(zero);
        SNiceBoatBeamS::at(beam as usize).set_width(0x28);
        crate::platform::in_frame(crate::platform::rel(0x8070_2110u32), || nice_boat_place_beam(beam, position.as_ptr() as usize, yaw));
        beam += 0xE8;
        yaw = yaw.wrapping_sub(0x8000u16 as i16);
        if beam >= owner + DaNiceBoat::OFFSET_UNK_744 {
            break;
        }
    }
}

/// Releases the two beam objects.
///
/// # Original
/// - Ghidra: `FUN_80703c00` at `0x80703C00` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703c00_FUN_80703c00.c`
///
/// # Arguments
/// * `owner` - boat-light actor; beams start at `+0x574`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`nice_boat_release_beam_members`] on each `0xE8`-byte beam object.
///
/// # Safety
/// Both beams must be live.
///
/// # Confidence
/// high - the stride, the bound and the callee are literal.
pub unsafe fn nice_boat_release_beams(owner: usize) {
    let mut beam = owner + 0x574;
    loop {
        crate::platform::in_frame(crate::platform::rel(0x8070_22D0u32), || nice_boat_release_beam_members(beam));
        beam += 0xE8;
        if beam >= owner + 0x744 {
            break;
        }
    }
}

/// Resets the four two-byte player sound records.
///
/// # Original
/// - Ghidra: `FUN_80703c50` at `0x80703C50` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703c50_FUN_80703c50.c`
///
/// # Arguments
/// * `owner` - boat-light actor; records at `+0xDAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four calls to [`nice_boat_clear_switch_record`], one per record.
///
/// # Safety
/// The eight-byte record span must be writable.
///
/// # Confidence
/// high - the `2` stride, the `+0xDB4` bound and the callee are literal.
pub unsafe fn nice_boat_reset_player_sound_records(owner: usize) {
    let mut record = owner + 0xDAC;
    loop {
        nice_boat_clear_switch_record(record);
        record += 2;
        if record >= owner + 0xDB4 {
            break;
        }
    }
}

/// Updates the four per-player switch sound records from the player mask.
///
/// # Original
/// - Ghidra: `FUN_80703ca0` at `0x80703CA0` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703ca0_FUN_80703ca0.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`). It
///   returns no value; `mr r26,r3` (and `lha r4,0xE04(r3)`) right after it
///   consume the incoming owner. The `_restgpr_26` epilogue was already
///   unmodelled.
///
/// # Arguments
/// - `owner`: the player-switch owner, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Detects a yaw jump larger than `0xFF` between `+0xE04` and `+0xE06`, sets
/// the `+0xE10` direction byte, feeds each bit of the `+0xE11` player mask to
/// [`nice_boat_debounce_switch_record`], and latches the current yaw.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// high - the jump test, the bit loop, the five arguments and the latch are
/// literal.
pub unsafe fn nice_boat_update_player_sound_records(owner: usize) {
    let nice_boat = DaNiceBoat::at(owner);
    let mut mask = nice_boat.unk_e11() as u32;
    let current = crate::game::layouts::RecNiceBoatUpdatePlayerSoundRecordsOwner::at(owner as usize).unk_e04() as i16 as i32;
    let previous = nice_boat.unk_e06() as i16 as i32;
    let delta = (current - previous) as i16;

    let mut trigger = false;
    if delta < -0xFF {
        trigger = (nice_boat.unk_e10() as i8) > 0;
        nice_boat.set_unk_e10(0xFF);
    } else if delta > 0xFF {
        trigger = (nice_boat.unk_e10() as i8) < 0;
        nice_boat.set_unk_e10(1);
    }

    let selected = nice_boat.unk_430() as i8 as i32;
    let mut record = owner + DaNiceBoat::OFFSET_UNK_DAC;
    for index in 0..4u32 {
        crate::platform::in_frame(crate::platform::rel(0x8070_2520u32), || nice_boat_debounce_switch_record(record, index, selected, mask & 1, trigger as u32));
        mask >>= 1;
        record += 2;
    }
    nice_boat.set_unk_e06(crate::game::layouts::RecNiceBoatUpdatePlayerSoundRecordsOwner::at(owner as usize).unk_e04());
}

/// Prepares the four two-byte player sound records.
///
/// # Original
/// - Ghidra: `FUN_80703d70` at `0x80703D70` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703d70_FUN_80703d70.c`
///
/// # Arguments
/// * `owner` - boat-light actor; records at `+0xDAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four calls to [`nice_boat_stop_switch_sound`], one per two-byte record.
///
/// # Safety
/// The record span must be writable and the audio owner valid.
///
/// # Confidence
/// high - the `2` stride, the four iterations and the callee are literal.
pub unsafe fn nice_boat_prepare_player_sound_records(owner: usize) {
    let mut record = owner + 0xDAC;
    for index in 0..4u32 {
        crate::platform::in_frame(crate::platform::rel(0x8070_24C0u32), || nice_boat_stop_switch_sound(record, index));
        record += 2;
    }
}

/// Copies bone 3's translation into the `+0x55C` effect slot and applies it.
///
/// # Original
/// - Ghidra: `FUN_80704130` at `0x80704130` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704130_FUN_80704130.c`
///
/// # Arguments
/// * `owner` - boat-light actor; model at `+0x478`, slot at `+0x558`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three bone translation floats to `+0x55C..+0x564`, the constant
/// `80.0` to `+0x568`, then calls the `+0x558` vtable slot `+0x0C`.
///
/// # Safety
/// `owner` must be live and the model must have a bone 3.
///
/// # Confidence
/// medium - all offsets and stores are literal; `0x80168180`/`0x8016F130`
/// are NW4R matrix helpers identified by their argument shape.
pub unsafe fn nice_boat_copy_bone3_to_effect_slot(owner: usize) {
    let nice_boat = DaNiceBoat::at(owner);
    let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
    let mut translation = crate::platform::GuestLocal::new( [0f32; 3]);

    abi_call3!(
        0x8016_8180,
        owner + DaNiceBoat::OFFSET_UNK_478,
        3,
        matrix.as_mut_ptr() as u32
    );
    abi_call2!(
        0x8016_F130,
        matrix.as_mut_ptr() as u32,
        translation.as_mut_ptr() as u32
    );

    nice_boat.set_unk_55c(translation[0]);
    nice_boat.set_unk_560(translation[1]);
    nice_boat.set_unk_564(translation[2]);
    crate::game::layouts::RecNiceBoatCopyBone3ToEffectSlotOwner::at(owner as usize).set_unk_568( platform::read_f32(crate::platform::rel(0x807C_C5B4))); // 80.0f
    vmethod0(owner + DaNiceBoat::OFFSET_UNK_558, 0x0C);
}

// ---------------------------------------------------------------------------
// Wave 121: the `0x8070` sled actor and its two neighbours (0x807045B0..0x8070E1B0)
// ---------------------------------------------------------------------------
//
// The `0x5C0`-byte actor allocated by [`class_init_80708450`] owns a model archive at
// `+0x540`, the primary animation holder at `+0x544`, the primary clip at
// `+0x584` (cached model pointer `+0x5BC`) and, after the magic-body bind, a
// second holder at `+0x5F0` (cached pointer `+0x5EC`). Its state block lives at
// `+0x6DC`..`+0x798`: side index `+0x6DC`, six-way entry `+0x6E0`,
// `+0x6E4`/`+0x6E8` timers, the two ground heights `+0x6F0`/`+0x6F4`, the
// 0x48-by-0x0C per-side target table at `+0x6F8`, the cached limits
// `+0x788`/`+0x78C`, the frame timers `+0x790`/`+0x791` and the halfword
// countdown `+0x794`. The `0x8070C880..0x8070E1B0` handlers below are the
// animation-set binds and the state entry/step bodies of that actor; they all
// receive the actor in `r3`, which Ghidra drops on the internal calls.
//
// The two neighbouring objects are smaller: `0x807045B0..0x80704710` is a
// stage actor that resets `0x5C`-stride records at `+0xB84` and reports two
// interface events through `+0x394`, and `0x807078E0..0x80707E20` is the
// destructor/allocator/enter group of a third actor whose interface sits at
// `+0x394` and whose state halfwords sit at `+0x3E4`.

/// Resets the actor's four frame counters and its `0x5C`-stride records.
///
/// # Original
/// - Ghidra: `FUN_807045b0` at `0x807045B0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807045b0_FUN_807045b0.c`
///
/// # Arguments
/// * `owner` - live actor; four 2-byte counters at `+0xDAC`, record array
///   `+0xB84..+0xDAC`.
///
/// # Returns
/// `1`, matching the C's constant return.
///
/// # Side effects
/// Rewrites both record blocks through the two helpers.
///
/// # Safety
/// `owner` must be live and the record array initialised.
///
/// # Confidence
/// medium - the two calls and the constant return are literal; the role of the
/// two record blocks is `// inferred:` from their sizes.
pub unsafe fn nice_boat_reset_frame_counters(owner: usize) -> u32 {
    // observed: `FUN_80703d70()` prints no argument; it walks the four byte
    // pairs at `+0xDAC` of the same actor.
    crate::platform::in_frame(crate::platform::rel(0x8070_3D70u32), || nice_boat_prepare_player_sound_records(owner));
    crate::platform::in_frame(crate::platform::rel(0x8070_3290u32), || nice_boat_release_switch_members(owner));
    1
}

/// Reports the `0x8082F220` interface event while the global counter has reached
/// the actor's own count.
///
/// # Original
/// - Ghidra: `FUN_80704630` at `0x80704630` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704630_FUN_80704630.c`
///
/// # Arguments
/// * `owner` - live actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface's `+0x18` slot with `0x8082F220` when
/// `0x80429CA0 <= 0x80703DC0()`.
///
/// # Safety
/// `owner` must be live and the interface initialised.
///
/// # Confidence
/// medium - the compare and the virtual dispatch are literal;
/// `0x80703DC0` is printed `void` by Ghidra but used for its result, and the
/// meaning of `0x80429CA0` is `// unknown:`.
pub unsafe fn da_nice_boat_execute_state_wait(owner: usize) {
    let limit = platform::read_i32(0x8042_9CA0);
    if limit <= platform::call1(crate::platform::rel(0x8070_3DC0), owner as u32) as i32 {
        vmethod1(owner + 0x394, 0x18, crate::platform::rel(0x8082_F220));
    }
}

/// Steps the same counter and raises the actor's `+0xE8` value.
///
/// # Original
/// - Ghidra: `FUN_807046b0` at `0x807046B0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807046b0_FUN_807046b0.c`
///
/// # Arguments
/// * `owner` - live actor; `+0xE8` receives `0x807CC588` verbatim.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x80703DC0`, writes `+0xE8` and calls `0x8006CD40`.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// medium - the store and the two calls are literal; the role of `+0xE8` is
/// `// unknown:`.
pub unsafe fn da_nice_boat_execute_state_move(owner: usize) {
    platform::call1(crate::platform::rel(0x8070_3DC0), owner as u32);
    crate::game::layouts::RecDaNiceBoatExecuteStateMoveOwner::at(owner as usize).set_speed( platform::read_u32(crate::platform::rel(0x807C_C588)));
    abi_call1!(0x8006_CD40, owner);
}

/// Reports the `0x8082F2A0` interface event under the same counter gate as
/// [`da_nice_boat_execute_state_wait`].
///
/// # Original
/// - Ghidra: `FUN_80704710` at `0x80704710` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704710_FUN_80704710.c`
///
/// # Arguments
/// * `owner` - live actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface's `+0x18` slot with `0x8082F2A0`.
///
/// # Safety
/// `owner` must be live and the interface initialised.
///
/// # Confidence
/// medium - identical shape to [`da_nice_boat_execute_state_wait`]; only the event name differs.
pub unsafe fn da_nice_boat_execute_state_rail_wait(owner: usize) {
    let limit = platform::read_i32(0x8042_9CA0);
    if limit <= platform::call1(crate::platform::rel(0x8070_3DC0), owner as u32) as i32 {
        vmethod1(owner + 0x394, 0x18, crate::platform::rel(0x8082_F2A0));
    }
}

/// Same phase-to-sine quantiser as [`advance_ride_off_tilt_806d65a0`], on the `+0xE02` phase.
///
/// # Original
/// - Ghidra: `FUN_807040c0` at `0x807040C0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807040c0_FUN_807040c0.c`
///
/// # Arguments
/// * `this` - object with phase `+0xE02` and output `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x200` to the phase halfword and writes
/// `(u16)(i32)(sin(phase/256) * 128.0)` into `+0x104`.
///
/// # Safety
/// `this` must be writable over `+0xE02..+0x106`.
///
/// # Confidence
/// high - straight-line arithmetic with one sin call; only the phase slot and
/// the two float cells differ from [`advance_ride_off_tilt_806d65a0`].
pub unsafe fn nice_boat_quantise_phase_to_sine(this: usize) {
    let nice_boat = DaNiceBoat::at(this);
    let phase = nice_boat.unk_e02().wrapping_add(0x200);
    nice_boat.set_unk_e02(phase);

    let sine = f32_of_f32(
        0x8023_7BD0,
        phase as f32 * platform::read_f32(crate::platform::rel(0x807C_C5E8)),
    );
    crate::game::layouts::RecNiceBoatQuantisePhaseToSineThis::at(this as usize).set_angle(
        (sine * platform::read_f32(crate::platform::rel(0x807C_C590))) as i32 as u16,
    );
}

/// Oscillates the base height around `+0xDFC` with amplitude `2.0`.
///
/// # Original
/// - Ghidra: `FUN_80704050` at `0x80704050` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704050_FUN_80704050.c`
///
/// # Arguments
/// * `this` - object with phase `+0xE00`, centre height `+0xDFC` and height
///   output `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `0x100` from the phase halfword and writes
/// `+0xDFC + 2.0 * sin(phase/256)` into `+0xB0`.
///
/// # Safety
/// `this` must be writable over `+0xE00..+0xB4`.
///
/// # Confidence
/// high - straight-line arithmetic with one sin call.
pub unsafe fn nice_boat_oscillate_base_height(this: usize) {
    let nice_boat = DaNiceBoat::at(this);
    let phase = nice_boat.unk_e00().wrapping_sub(0x100);
    nice_boat.set_unk_e00(phase);

    let sine = f32_of_f32(
        0x8023_7BD0,
        phase as f32 * platform::read_f32(crate::platform::rel(0x807C_C5E8)),
    );
    DBaseActor::at(this).pos().set_y(nice_boat.unk_dfc() + platform::read_f32(crate::platform::rel(0x807C_C58C)) * sine);
}

/// One frame of the boat-light actor: band histogram and colour-record claim.
///
/// Ages the four per-kind claim timers, walks the six `0x5C`-byte player-switch
/// records at `+0xB84`, buckets every state-1/state-2 actor into one of five
/// distance bands around the boat's own `+0xAC` coordinate, claims one of the
/// sixteen 3-byte colour records for each close state-1 actor, copies the five
/// band counts into the five `0x90`-byte light objects at `+0x744`, stores the
/// four-bit player mask at `+0xE11`, and returns the number of set mask bits.
///
/// # Original
/// - Ghidra: `FUN_80703dc0` at `0x80703DC0` (648 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703dc0_FUN_80703dc0.c`
///
/// # Arguments
/// * `this` - the `0xE18`-byte boat-light actor (the object whose five light
///   objects start at `+0x744`).
///
/// # Returns
/// `popcount(mask & 0xF)` in `r3`. The caller `0x80704630` compares it with the
/// player count at `[0x80429CA0]`; Ghidra prototypes the body `void`.
///
/// # Side effects
/// Decrements `+0xE0A..+0xE0D`, writes the five band counts at
/// `+0x744 + i*0x90 + 0x3A`, the mask byte `+0xE11`, and may claim a colour
/// record through `0x80702EA0`.
///
/// # Safety
/// `this` must be live and every list node at `+0xB84..+0xDAC` must reach a live
/// actor with readable `+0x38C`, `+0x60` and `+0xAC`.
///
/// # Confidence
/// high - every guard, band threshold, store and call argument is literal; the
/// only `psq` words are the scalar `f31` spill pair through `qr0`.
pub unsafe fn da_nice_boat_calc_player_on_ride(this: usize) -> u32 {
    // 1. Age the four per-kind claim timers at +0xE0A..+0xE0D.
    for k in 0..4usize {
        let p = this + DaNiceBoat::OFFSET_UNK_E0A + k;
        let b = platform::read_u8(p);
        if b != 0 {
            platform::write_u8(p, b.wrapping_sub(1));
        }
    }

    // 2. Five-byte distance histogram on the stack; 0x80160AD0 is the memset
    // thunk onto main.dol's memset at 0x800046B4.
    let mut hist = crate::platform::GuestLocal::new( [0u8; 5]);
    abi_call3!(0x8016_0AD0, hist.as_mut_ptr() as u32, 0, 5);

    // 3. Constants: band width 42.0 (0x807CC5E4), first threshold -105.0
    // (0x807CC5E0), so the four thresholds are -63, -21, 21 and 63.
    let band_width = 42.0f32;
    let mut slot = this + DaNiceBoat::OFFSET_UNK_B84;
    let end = this + DaNiceBoat::OFFSET_UNK_DAC;
    let mut mask = 0u32;

    // 4. The six player-switch records, each a list head at +0x10.
    while slot < end {
        let mut node = SNiceBoatSlotS::at(slot as usize).list_head() as usize;
        while node != 0 {
            let actor = SActorListNodeS::at(node as usize).actor() as usize;
            let mut best = 0usize;
            let state = DActor::at(actor as usize).kind();
            if state == 1 {
                let kind = actor_kind_byte(actor);
                if (kind as u32) < 4 {
                    mask |= 1 << (kind as u32);
                    best = actor;
                    // unknown: 0x8012DBE0 is the ledger's wm_find_actor_state_one.
                    let other = abi_call1!(0x8012_DBE0, actor) as usize;
                    if other != 0 {
                        let other_kind = actor_kind_byte(other);
                        if (other_kind as u32) < 4 {
                            mask |= 1 << (other_kind as u32);
                        }
                    }
                }
            } else if state == 2 {
                let kind = actor_kind_byte(actor);
                if (kind as u32) < 4 {
                    mask |= 1 << (kind as u32);
                    best = actor;
                }
            }

            if best != 0 {
                let d = DBaseActor::at(best as usize).pos().x() - DBaseActor::at(this).pos().x();
                let mut band = 0usize;
                let mut threshold = -105.0f32;
                loop {
                    threshold += band_width;
                    if d < threshold {
                        hist[band] = hist[band].wrapping_add(1);
                        break;
                    }
                    band += 1;
                    if band == 4 {
                        hist[4] = hist[4].wrapping_add(1);
                        break;
                    }
                }

                // A state-1 actor claims a colour record when its own kind timer
                // has run out and it carries flag bit 0x1C.
                if state == 1 {
                    let kind = actor_kind_byte(best);
                    if (kind as u32) < 4
                        && crate::game::layouts::RecDaNiceBoatCalcPlayerOnRideThis::at(this as usize).unk_e0a(kind as usize) == 0
                        && abi_call2!(0x8005_6CF0, best, 0x1C) != 0
                    {
                        abi_call2!(crate::platform::rel(0x8070_2EA0), this, band as u32);
                        crate::game::layouts::RecDaNiceBoatCalcPlayerOnRideThis::at(this as usize).set_unk_e0a(kind as usize, 4);
                    }
                }
            }

            node = SActorListNodeS::at(node as usize).next() as usize;
        }
        slot += 0x5C;
    }

    // 5. Copy the histogram into the five light objects at +0x744 + i*0x90.
    let mut light = this + DaNiceBoat::OFFSET_UNK_744;
    for i in 0..5usize {
        SNiceBoatLightS::at(light as usize).set_hist_count(hist[i]);
        light += 0x90;
    }

    // 6. Publish the mask and count its four low bits.
    DaNiceBoat::at(this).set_unk_e11(mask as u8);
    let mut count = 0u32;
    let mut m = mask;
    for _ in 0..4 {
        count += m & 1;
        m >>= 1;
    }
    count
}

/// Creates the `boat_light_wood` light actor.
///
/// Resets the actor's position/scale bands, runs the model loader
/// [`nice_boat_load_boat_light_model`], optionally re-places the actor from the spawn flags through
/// the `0x800D9130` placement record, clears the `+0xA14` palette, draws the two
/// `0x80161460` values, runs the five `0x8070` setup bodies and pushes one of
/// two state descriptors. The return code discriminates "keep" (`1`) from
/// "discard" (`2`) using the world/mode gates at the end.
///
/// # Original
/// - Ghidra: `FUN_807041b0` at `0x807041B0` (572 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807041b0_FUN_807041b0.c`
///
/// # Arguments
/// * `actor` - the actor; spawn flags `+0x004`, position `+0x0AC`, scale
///   `+0x0DC`, velocity `+0x0E8`, tilt `+0x318..+0x324`, state interface
///   `+0x394`, model handle `+0x474`, animation block `+0x478`/`+0x53C`/`+0x558`,
///   palette `+0xA14`, placement record `+0xDBC` and the `+0xDF0..+0xE08`
///   spawn block.
///
/// # Returns
/// `1` when the actor stays, `2` when the mode gates ask the caller to discard
/// it.
///
/// # Side effects
/// The model load, the placement record, the palette clear, the five `0x8070`
/// setup bodies and one state push.
///
/// # Safety
/// `actor` must be a fresh actor; `+0x394`/`+0x558` must expose their virtual
/// slots and the `main.dol` cells `0x80315B98`, `0x80429F7C`, `0x8042A1C8`
/// must be live.
///
/// # Confidence
/// medium - every store, mask, call and gate is literal; the identification of
/// the actor as the `boat_light_wood` light and the tilt/emitter roles come from
/// the neighbouring `0x8070` bodies.
pub unsafe fn nice_boat_create_boat_light(actor: usize) -> u32 {
    let nice_boat = DaNiceBoat::at(actor);
    let base_actor = DBaseActor::at(actor);
    let actor_view = DActor::at(actor);
    // observed: 1000.0f is `0x807CC5EC`, 0.0f `0x807CC530`, 1.0f `0x807CC550`,
    // -84.0f `0x807CC5F0`, 80.0f `0x807CC5F4`, 1024.0f `0x807CC5F8`.
    let flags = FBase::at(actor).params();

    base_actor.pos().set_z(1000.0);
    base_actor.speed().set_x(0.0);
    base_actor.speed().set_y(0.0);
    base_actor.speed().set_z(0.0);
    base_actor.scale().set_x(1.0);
    base_actor.scale().set_y(1.0);
    base_actor.scale().set_z(1.0);
    actor_view.visible_offset().set_x(-84.0);
    actor_view.visible_offset().set_y(80.0);
    actor_view.visible_size().set_x(1024.0);
    actor_view.visible_size().set_y(1024.0);

    // unknown: 0x80043CA0 invalidates the byte range `+0x442..+0x449`.
    abi_call1!(0x8004_3CA0, actor);
    crate::platform::in_frame(crate::platform::rel(0x8070_2750u32), || nice_boat_load_boat_light_model(actor));
    vmethod2(actor + DaNiceBoat::OFFSET_UNK_558, 0x08, (actor + DaNiceBoat::OFFSET_UNK_53C) as u32, 2);

    if flags & 1 != 0 {
        nice_boat.set_unk_df0(crate::game::layouts::RecNiceBoatCreateBoatLightActor::at(actor as usize).pos());
        nice_boat.set_unk_df4(crate::game::layouts::RecNiceBoatCreateBoatLightActor::at(actor as usize).unk_b0());
        nice_boat.set_unk_df8(crate::game::layouts::RecNiceBoatCreateBoatLightActor::at(actor as usize).unk_b4());
        // observed: `rlwinm r4,r31,12,28,31` = `(flags >> 20) & 0xF`;
        // `rlwinm r8,r31,8,24,31` = `(flags >> 24) & 0xFF`;
        // `rlwinm r9,r31,16,31,31` = `(flags >> 16) & 1`.
        call_u32x7(
            0x800D_9130,
            (actor + DaNiceBoat::OFFSET_UNK_DBC) as u32,
            (flags >> 20) & 0xF,
            (actor + DaNiceBoat::OFFSET_UNK_DF0) as u32,
            (actor + DBaseActor::OFFSET_SPEED) as u32,
            (actor + DBaseActor::OFFSET_FORWARD_SPEED) as u32,
            (flags >> 24) & 0xFF,
            (flags >> 16) & 1,
        );
        crate::game::layouts::RecNiceBoatCreateBoatLightActor::at(actor as usize).set_pos( nice_boat.unk_df0());
        crate::game::layouts::RecNiceBoatCreateBoatLightActor::at(actor as usize).set_unk_b0( nice_boat.unk_df4());
        crate::game::layouts::RecNiceBoatCreateBoatLightActor::at(actor as usize).set_unk_b4( nice_boat.unk_df8());
    }

    nice_boat_clear_palette(actor + DaNiceBoat::OFFSET_UNK_A14);
    crate::game::layouts::RecNiceBoatCreateBoatLightActor::at(actor as usize).set_unk_dfc( crate::game::layouts::RecNiceBoatCreateBoatLightActor::at(actor as usize).unk_b0());
    // unknown: 0x800B2EE0 advances the r13 scale record and returns the draw;
    // the return value is live even though its own body declares `()`.
    nice_boat.set_unk_e00(abi_call1!(0x800B_2EE0, 0x10000) as u16);
    nice_boat.set_unk_e02(abi_call1!(0x800B_2EE0, 0x10000) as u16);

    crate::platform::in_frame(crate::platform::rel(0x8070_2AA0u32), || nice_boat_init_five_display_entries(actor));
    crate::platform::in_frame(crate::platform::rel(0x8070_2DF0u32), || nice_boat_clear_all_colour_records(actor));
    // observed: `rlwinm r4,r31,20,30,31` = `(flags >> 12) & 3`.
    crate::platform::in_frame(crate::platform::rel(0x8070_3750u32), || nice_boat_apply_player_mode(actor, (flags >> 12) & 3));
    crate::platform::in_frame(crate::platform::rel(0x8070_3C50u32), || nice_boat_reset_player_sound_records(actor));
    abi_call2!(0x8016_A000, actor + DaNiceBoat::OFFSET_UNK_478, actor + DaNiceBoat::OFFSET_UNK_DB4);

    if flags & 1 == 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_F1E0));
    } else {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_F260));
    }

    crate::platform::in_frame(crate::platform::rel(0x8070_2970u32), || nice_boat_build_beam_matrix(actor));
    // observed: the translated `nice_boat_init_switch_records` drops its receiver, but this call
    // site passes `actor` in r3, so the address is called directly.
    abi_call1!(crate::platform::rel(0x8070_2F40), actor);
    // unknown: 0x80702FD0 is the 516-byte sibling setup body (no ledger row).
    abi_call1!(crate::platform::rel(0x8070_2FD0), actor);
    crate::platform::in_frame(crate::platform::rel(0x8070_31E0u32), || nice_boat_setup_switch_records(actor));
    crate::platform::in_frame(crate::platform::rel(0x8070_2CE0u32), || nice_boat_rebuild_five_light_records(actor));

    let side = (flags >> 4) & 1;
    if platform::read_u32(0x8031_5B98) == 4
        && SStageInfoS::at(platform::read_u32(0x8042_A1C8) as usize).stage_id() == 5
        && SStageInfoS::at(platform::read_u32(0x8042_A1C8) as usize).area_id() == 5
    {
        if side == 0 {
            return 2;
        }
    } else {
        let word = SBoatGlobalS::at(platform::read_u32(0x8042_9F7C) as usize).unk_af4();
        if side != ((word >> 31) ^ 1) {
            return 2;
        }
    }
    1
}

/// Updates the boat-light player mask and the matching light animation.
///
/// # Original
/// - Ghidra: `FUN_80703a40` at `0x8070_3A40` (252 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703a40_FUN_80703a40.c`
///
/// # Arguments
/// * `this` - boat-light actor; mode `+0x430`, timer `+0xE0F`, flags `+0xE08`,
///   animation `+0xE04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Depending on the live player count, arms the timer, rebuilds the mask
/// through [`nice_boat_build_player_mask`], then selects the pad entry
/// `[0x80429F50][mode + 1]`, reads it through `0x800B_5C50` and applies the
/// signed halfword to `+0xE04`; the fallback clears the animation with
/// `0x8015_F200`.
///
/// # Safety
/// `this` must be live and the pad table at `0x8042_9F50` readable.
///
/// # Confidence
/// high - the `cntlzw(count-1)` idiom at `0x8070_3A64` selects the
/// `count == 1` path; the C's `uVar1 >> 5 == 0` is the same test. Every store,
/// table index and pad call is literal.
pub unsafe fn da_nice_boat_calc_lamp_angle(this: usize) {
    let nice_boat = DaNiceBoat::at(this);
    let player = crate::platform::in_frame(crate::platform::rel(0x8070_3840u32), || nice_boat_run_player_mode_machine(this));
    let count = call0_ret(0x8005_FFB0) as i32;

    if count != 1 {
        if (player as u32) < 4 {
            nice_boat.set_unk_e0f(0x10);
        }
        let mut selected = crate::platform::GuestLocal::<i32>::at_frame_unwritten(8, 0);
        crate::platform::in_frame(crate::platform::rel(0x8070_3940u32), || nice_boat_build_player_mask(this, (selected.as_mut_ptr() as *mut i32) as usize, player as u32));
        if nice_boat.unk_e08() != 0 {
            nice_boat.set_unk_430(*selected as u8);
        }
        let timer = nice_boat.unk_e0f();
        if timer != 0 {
            nice_boat.set_unk_e0f(timer - 1);
        }
    } else if (player as u32) < 4 {
        nice_boat.set_unk_430(player as u8);
    }

    let mode = nice_boat.unk_430() as i8 as i32;
    if (mode as u32) < 4 {
        let table = platform::read_u32(0x8042_9F50) as usize;
        let pad = platform::read_u32(table + mode as usize * 4 + 4);
        // unknown: 0x800B5C50 is a halfword query on the pad record.
        let value = (abi_call1!(0x800B_5C50, pad) >> 16) as i16;
        abi_call3!(0x8015_F4F0, this + DaNiceBoat::OFFSET_UNK_E04, value as i32 as u32, 0x800);
    } else {
        abi_call5!(0x8015_F200, this + DaNiceBoat::OFFSET_UNK_E04, 0, 8, 0x800, 8);
    }
}

/// Runs one boat-light frame: light histogram, parity snap and landed cue.
///
/// # Original
/// - Ghidra: `FUN_80704790` at `0x8070_4790` (208 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704790_FUN_80704790.c`
///
/// # Arguments
/// * `this` - boat-light actor; target `+0xDF0..+0xDF8`, previous `+0xDFC`,
///   mode halfword `+0xDDA`, flags `+0xDE2`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_nice_boat_calc_player_on_ride`], snaps `+0xAC..+0xB4` from `+0xDF0..+0xDF8`, writes
/// `+0xDFC`, and when `0x800D_9560(this + 0xDBC) != 0` scans the eight-byte
/// table at `0x807C_C600` for `+0xDDA` and raises sound `0x2AA` through
/// `0x8019_8C30` at the actor position. Clears `+0xDE2` bit `8` by calling
/// [`nice_boat_emit_boat_effect_right`].
///
/// # Safety
/// `this` must be live and the sound manager `0x8042_9D60` initialised.
///
/// # Confidence
/// high - the `rlwinm` bit-3 test, the eight-entry table bounds and the `0x2AA`
/// cue are literal; the table bytes are `[5,7,0x0D,0x16,0x1A,0x20,0x25,0x2A]`.
pub unsafe fn da_nice_boat_execute_state_rail(this: usize) {
    let nice_boat = DaNiceBoat::at(this);
    let base_actor = DBaseActor::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8070_3DC0u32), || da_nice_boat_calc_player_on_ride(this));
    let index = abi_call1!(0x800D_9560, this + DaNiceBoat::OFFSET_UNK_DBC) as i32;

    base_actor.pos().set_x(crate::game::layouts::RecDaNiceBoatExecuteStateRailThis::at(this as usize).unk_df0());
    base_actor.pos().set_y(crate::game::layouts::RecDaNiceBoatExecuteStateRailThis::at(this as usize).unk_df4());
    base_actor.pos().set_z(crate::game::layouts::RecDaNiceBoatExecuteStateRailThis::at(this as usize).unk_df8());
    nice_boat.set_unk_dfc(crate::game::layouts::RecDaNiceBoatExecuteStateRailThis::at(this as usize).unk_df4());

    if index != 0 {
        let mut byte = crate::platform::rel(0x807C_C600usize);
        let end = crate::platform::rel(0x807C_C608usize);
        while byte < end {
            if nice_boat.unk_dda() == platform::read_u8(byte) as u16 {
                let sound = platform::read_u32(0x8042_9D60);
                let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
                abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
                abi_call4!(
                    0x8019_8C30,
                    sound,
                    0x2AA,
                    position.as_ptr() as u32,
                    0
                );
                break;
            }
            byte += 1;
        }
    }

    if nice_boat.unk_de2() & 8 == 0 {
        crate::platform::in_frame(crate::platform::rel(0x8070_2A30u32), || nice_boat_emit_boat_effect_right(this));
    }
}


/// Loads `g3d/Mask_flashlight.brres` and its `flashlight` pane.
///
/// This loader uses the layout-family accessor `0x8016A7F0` (six arguments)
/// rather than the `0x800690C0` resource accessor used by most actors.
///
/// # Original
/// `FUN_80701F80`, `0x80701F80`, 308 bytes,
/// `work/ghidra/rel-d_basesNP/export/80701f80_FUN_80701f80.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - flashlight mask object; accessor `+0x54`, resource `+0x70`,
///   model `+0x74`, clip `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds the `flashlight` pane at priority `0x324`, applies
/// the `0x7F`/`0x86` layout mask, attaches the clip and refreshes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the distinct accessor and all strings are explicit.
pub unsafe fn nice_boat_load_flashlight_mask(actor: usize) {
    abi_call6!(
        0x8016_A7F0,
        actor + DaNiceBoat::OFFSET_UNK_54,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_40A0u32),
        crate::platform::rel(0x8080_4084u32)
    );
    DBaseActor::at(actor).set_actor_link_prev(resource);

    let model = abi_call2!(0x8023_9E30, actor + DBaseActor::OFFSET_ACTOR_LINK_PREV, crate::platform::rel(0x8080_40B0u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DBaseActor::OFFSET_ACTOR_LINK_NEXT,
        model_binding.as_mut_ptr() as u32,
        actor + DaNiceBoat::OFFSET_UNK_54,
        0x324,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DBaseActor::OFFSET_ACTOR_LINK_NEXT);
    abi_call3!(0x8016_A2A0, actor + DBaseActor::OFFSET_ACTOR_LINK_NEXT, 0x7F, 0x86);

    let clip = abi_call2!(0x8023_A270, actor + DBaseActor::OFFSET_ACTOR_LINK_PREV, crate::platform::rel(0x8080_40B0u32));
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + DBaseActor::OFFSET_POS + 8,
        clip_model.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + DaNiceBoat::OFFSET_UNK_54,
        0,
        1
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_7800,
        actor + DBaseActor::OFFSET_POS + 8,
        actor + DBaseActor::OFFSET_ACTOR_LINK_NEXT,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DBaseActor::OFFSET_ACTOR_LINK_NEXT, 0x18, (actor + DBaseActor::OFFSET_POS + 8) as u32);
    abi_call1!(0x8016_A8E0, actor + DaNiceBoat::OFFSET_UNK_54);
}

/// Constructs the unnamed `0xE18`-byte boat-light actor whose BRRES loader is
/// [`nice_boat_load_boat_light_model`] (`g3d/boat_light_wood.brres`).
///
/// # Original
/// `FUN_80701820`, `0x80701820`, 472 bytes,
/// `work/ghidra/rel-d_basesNP/export/80701820_FUN_80701820.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Installs five animation blocks, three callback tables and the vtables
/// `0x80804114`/`0x808041F8`.
///
/// # Safety
/// The heap, the shared base constructor and the callback-table builder must
/// be ready.
///
/// # Confidence
/// high - every vtable, table geometry and offset is explicit.
pub unsafe fn da_nice_boat_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0xE18) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, 0x8030_73C0);
        abi_call1!(0x800D_B130, actor + DaNiceBoat::OFFSET_UNK_3D0);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8080_4114));

        abi_call1!(0x8006_9020, actor + DaNiceBoat::OFFSET_UNK_458);
        DaNiceBoat::at(actor as usize).set_unk_474(0);
        abi_call1!(0x8016_9CD0, actor + DaNiceBoat::OFFSET_UNK_478);
        DaNiceBoat::at(actor as usize).set_unk_4b8(0x8032_95D8);
        DaNiceBoat::at(actor as usize).set_unk_4bc(0);
        DaNiceBoat::at(actor as usize).set_unk_4c0(0);
        abi_call1!(0x8016_A5E0, actor + DaNiceBoat::OFFSET_UNK_4C4);
        DaNiceBoat::at(actor as usize).set_unk_4b8(0x8032_9548);
        DaNiceBoat::at(actor as usize).set_unk_4e0(0);

        DaNiceBoat::at(actor as usize).set_unk_4e4(0x8032_95D8);
        DaNiceBoat::at(actor as usize).set_unk_4e8(0);
        DaNiceBoat::at(actor as usize).set_unk_4ec(0);
        abi_call1!(0x8016_A5E0, actor + DaNiceBoat::OFFSET_UNK_4F0);
        DaNiceBoat::at(actor as usize).set_unk_4e4(0x8032_9578);
        DaNiceBoat::at(actor as usize).set_unk_50c(0);

        DaNiceBoat::at(actor as usize).set_unk_510(0x8032_95D8);
        DaNiceBoat::at(actor as usize).set_unk_514(0);
        DaNiceBoat::at(actor as usize).set_unk_518(0);
        abi_call1!(0x8016_A5E0, actor + DaNiceBoat::OFFSET_UNK_51C);
        DaNiceBoat::at(actor as usize).set_unk_510(0x8032_9518);
        DaNiceBoat::at(actor as usize).set_unk_538(0);

        abi_call1!(0x8016_A740, actor + DaNiceBoat::OFFSET_UNK_53C);
        DaNiceBoat::at(actor as usize).set_unk_558(0x8031_7860);
        DaNiceBoat::at(actor as usize).set_unk_568(platform::read_u32(crate::platform::rel(0x807C_C530)));
        DaNiceBoat::at(actor as usize).set_unk_56c(0);
        DaNiceBoat::at(actor as usize).set_unk_570(0);

        abi_call5!(
            0x802D_C9A0,
            actor + DaNiceBoat::OFFSET_UNK_574,
            crate::platform::rel(0x8070_1A00u32),
            crate::platform::rel(0x8070_1A90u32),
            0xE8,
            2
        );
        abi_call5!(
            0x802D_C9A0,
            actor + DaNiceBoat::OFFSET_UNK_744,
            crate::platform::rel(0x8070_1B10u32),
            crate::platform::rel(0x8070_1B70u32),
            0x90,
            5
        );

        abi_call1!(0x802D_7AA0, actor + DaNiceBoat::OFFSET_UNK_A5C);
        DaNiceBoat::at(actor as usize).set_unk_a5c(0x8032_9958);
        DaNiceBoat::at(actor as usize).set_unk_b70(0);
        DaNiceBoat::at(actor as usize).set_unk_b74(0);
        DaNiceBoat::at(actor as usize).set_unk_b78(0);
        DaNiceBoat::at(actor as usize).set_unk_b79(0);
        DaNiceBoat::at(actor as usize).set_unk_b7c(0);
        DaNiceBoat::at(actor as usize).set_unk_b80(0);
        abi_call5!(
            0x802D_C9A0,
            actor + DaNiceBoat::OFFSET_UNK_B84,
            0x800D_B450,
            crate::platform::rel(0x8069_48F0u32),
            0x5C,
            6
        );
        DaNiceBoat::at(actor as usize).set_unk_db4(crate::platform::rel(0x8080_41F8));
        DaNiceBoat::at(actor as usize).set_unk_db8(actor as u32);
        DaNiceBoat::at(actor as usize).set_unk_dbc(0x8031_8D78);
        DaNiceBoat::at(actor as usize).set_unk_dc0(0);
        DaNiceBoat::at(actor as usize).set_unk_dec(0);
    }
    actor
}

/// Loads `g3d/boat_light_wood.brres` and its three light parts.
///
/// # Original
/// `FUN_80702750`, `0x80702750`, 540 bytes,
/// `work/ghidra/rel-d_basesNP/export/80702750_FUN_80702750.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - boat-light object from [`da_nice_boat_c_class_init`]; accessor `+0x458`,
///   resource `+0x474`, model `+0x478`, number `+0x4B8`, fog `+0x4E4`,
///   animation `+0x510`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES and binds `boat_light_wood`, `light_fog_st` and the fog
/// animation at priority `0x32F`, starting both clips at `0x807CC530`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - every string and binding is explicit.
pub unsafe fn nice_boat_load_boat_light_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaNiceBoat::OFFSET_UNK_458,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_40D8u32),
        crate::platform::rel(0x8080_40BCu32)
    );
    DaNiceBoat::at(actor).set_unk_474(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_40D8u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaNiceBoat::OFFSET_UNK_478,
        model_binding.as_mut_ptr() as u32,
        actor + DaNiceBoat::OFFSET_UNK_458,
        0x32F,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaNiceBoat::OFFSET_UNK_478);

    let number = abi_call2!(0x8023_A200, actor + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_40D8u32));
    let mut number_model = crate::platform::GuestLocal::new( [model]);
    let mut number_source = crate::platform::GuestLocal::new( [number]);
    abi_call6!(
        0x8016_6830,
        actor + DaNiceBoat::OFFSET_UNK_4B8,
        number_model.as_mut_ptr() as u32,
        number_source.as_mut_ptr() as u32,
        actor + DaNiceBoat::OFFSET_UNK_458,
        0,
        1
    );
    let mut number_slot = crate::platform::GuestLocal::new( [number]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaNiceBoat::OFFSET_UNK_4B8,
        actor + DaNiceBoat::OFFSET_UNK_478,
        number_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + DaNiceBoat::OFFSET_UNK_478, 0x18, (actor + DaNiceBoat::OFFSET_UNK_4B8) as u32);

    let fog = abi_call2!(0x8023_A270, actor + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_40E8u32));
    let mut fog_model = crate::platform::GuestLocal::new( [model]);
    let mut fog_source = crate::platform::GuestLocal::new( [fog]);
    abi_call6!(
        0x8016_7420,
        actor + DaNiceBoat::OFFSET_UNK_4E4,
        fog_model.as_mut_ptr() as u32,
        fog_source.as_mut_ptr() as u32,
        actor + DaNiceBoat::OFFSET_UNK_458,
        0,
        1
    );
    let mut fog_slot = crate::platform::GuestLocal::new( [fog]);
    abi_call5!(
        0x8016_7800,
        actor + DaNiceBoat::OFFSET_UNK_4E4,
        actor + DaNiceBoat::OFFSET_UNK_478,
        fog_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + DaNiceBoat::OFFSET_UNK_478, 0x18, (actor + DaNiceBoat::OFFSET_UNK_4E4) as u32);
    call_f32_u32x2(
        0x8016_7B20,
        platform::read_f32(crate::platform::rel(0x807C_C530)),
        (actor + DaNiceBoat::OFFSET_UNK_4E4) as u32,
        0,
    );

    let fog_animation = abi_call2!(0x8023_A190, actor + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_40E8u32));
    let mut animation_model = crate::platform::GuestLocal::new( [model]);
    let mut animation_source = crate::platform::GuestLocal::new( [fog_animation]);
    abi_call6!(
        0x8016_5C30,
        actor + DaNiceBoat::OFFSET_UNK_510,
        animation_model.as_mut_ptr() as u32,
        animation_source.as_mut_ptr() as u32,
        actor + DaNiceBoat::OFFSET_UNK_458,
        0,
        1
    );
    let mut animation_slot = crate::platform::GuestLocal::new( [fog_animation]);
    abi_call5!(
        0x8016_5FD0,
        actor + DaNiceBoat::OFFSET_UNK_510,
        actor + DaNiceBoat::OFFSET_UNK_478,
        animation_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + DaNiceBoat::OFFSET_UNK_478, 0x18, (actor + DaNiceBoat::OFFSET_UNK_510) as u32);
    call_f32_u32x2(
        0x8016_62F0,
        platform::read_f32(crate::platform::rel(0x807C_C530)),
        (actor + DaNiceBoat::OFFSET_UNK_510) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + DaNiceBoat::OFFSET_UNK_458);
}

/// Constructs one `0xE8`-byte element of the boat-light `+0x574` array.
///
/// # Original
/// - Ghidra: `FUN_80701a00` at `0x80701A00` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701a00_FUN_80701a00.c`
///
/// # Arguments
/// * `object` - storage of one element, already allocated.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// In-place constructs the NW4R members at `+0x00`, `+0x1C`, `+0x54`, `+0x74`
/// and `+0xC0`, and installs vtable `0x80329578` on the `+0xB4` member.
///
/// # Safety
/// `object` must be writable for `0xE8` bytes.
///
/// # Confidence
/// high - every offset and vtable is literal. The first `0x8016A740` call
/// prints no argument; the identical call on `object + 0x54` shows `object` is
/// its intended `this`.
pub unsafe fn nice_boat_construct_light_element_e8(object: usize) -> usize {
    // observed: Ghidra prints no argument for this 0x8016A740 call, but the
    // same inline constructor is used on object + 0x54 below.
    abi_call1!(0x8016_A740, object);
    abi_call1!(0x800C_CD90, object + DaNiceBoat::OFFSET_UNK_1C);
    abi_call1!(0x8016_A740, object + DaNiceBoat::OFFSET_UNK_54);
    DBaseActor::at(object).set_actor_link_prev(0);
    abi_call1!(0x8016_9CD0, object + DBaseActor::OFFSET_ACTOR_LINK_NEXT);
    crate::game::layouts::RecNiceBoatConstructLightElementE8Object::at(object as usize).set_prev_pos( 0);
    crate::game::layouts::RecNiceBoatConstructLightElementE8Object::at(object as usize).set_pos( 0x8032_95D8);
    crate::game::layouts::RecNiceBoatConstructLightElementE8Object::at(object as usize).set_unk_bc( 0);
    abi_call1!(0x8016_A5E0, object + DBaseActor::OFFSET_PREV_POS + 8);
    crate::game::layouts::RecNiceBoatConstructLightElementE8Object::at(object as usize).set_scale( 0);
    crate::game::layouts::RecNiceBoatConstructLightElementE8Object::at(object as usize).set_pos( 0x8032_9578);
    object
}

/// Destroys one `0xE8`-byte element of the boat-light `+0x574` array.
///
/// # Original
/// - Ghidra: `FUN_80701a90` at `0x80701A90` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701a90_FUN_80701a90.c`
///
/// # Arguments
/// * `object` - element to destroy; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Tears down the members at `+0xB4`, `+0x74`, `+0x54` and `+0x00`, then
/// optionally frees the storage.
///
/// # Safety
/// `object` must be a live element or null.
///
/// # Confidence
/// high - the guard and the four member destructors are literal.
pub unsafe fn nice_boat_destroy_light_element_e8(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8016_76A0, object + DBaseActor::OFFSET_POS + 8, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, object + DBaseActor::OFFSET_ACTOR_LINK_NEXT, 0xFFFF_FFFF);
        abi_call2!(0x8016_A780, object + DaNiceBoat::OFFSET_UNK_54, 0xFFFF_FFFF);
        abi_call2!(0x8016_A780, object, 0xFFFF_FFFF);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Constructs one `0x90`-byte element of the boat-light `+0x744` array.
///
/// # Original
/// - Ghidra: `FUN_80701b10` at `0x80701B10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701b10_FUN_80701b10.c`
///
/// # Arguments
/// * `object` - storage of one element, already allocated.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// In-place constructs the member at `+0x58`, installs the vtable
/// `0x80317860` at `+0x74` and seeds `+0x84` from `0x807CC530`.
///
/// # Safety
/// `object` must be writable for `0x90` bytes.
///
/// # Confidence
/// high - every store is literal.
pub unsafe fn nice_boat_construct_light_element_90(object: usize) -> usize {
    let nice_boat = DaNiceBoat::at(object);
    abi_call1!(0x8016_A740, object + DaNiceBoat::OFFSET_UNK_58);
    let default = platform::read_u32(crate::platform::rel(0x807C_C530));
    DBaseActor::at(object).set_actor_link_next(0x8031_7860);
    nice_boat.set_unk_84(default);
    nice_boat.set_unk_88(0);
    nice_boat.set_unk_8c(0);
    object
}

/// Destroys one `0x90`-byte element of the boat-light `+0x744` array.
///
/// # Original
/// - Ghidra: `FUN_80701b70` at `0x80701B70` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701b70_FUN_80701b70.c`
///
/// # Arguments
/// * `object` - element to destroy; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Destroys the member at `+0x58`, then optionally frees the storage.
///
/// # Safety
/// `object` must be a live element or null.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn nice_boat_destroy_light_element_90(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8016_A780, object + DaNiceBoat::OFFSET_UNK_58, 0xFFFF_FFFF);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Rebinds the `+0x74` interface to the `+0x58` member.
///
/// # Original
/// - Ghidra: `FUN_80701c10` at `0x80701C10` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701c10_FUN_80701c10.c`
///
/// # Arguments
/// * `object` - element whose `+0x74` interface is rebound.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One global call and the `+0x74` vtable slot `+0x08` with `object + 0x58`
/// and a priority of 2.
///
/// # Safety
/// `object` must be live and its `+0x74` vtable valid.
///
/// # Confidence
/// medium - the interface call is literal; `0x80088DD0` prints no argument, so
/// it is emitted as a zero-argument call rather than a guessed `this`.
pub unsafe fn nice_boat_rebind_interface_74(object: usize) {
    // r3 = object (0x80701C24).
    platform::call1(0x8008_8DD0, object as u32);
    // observed 0x80701C34: `li r5,2` before the slot-`+0x08` call.
    vmethod2(object + DBaseActor::OFFSET_ACTOR_LINK_NEXT, 0x08, (object + DaNiceBoat::OFFSET_UNK_58) as u32, 2);
}

/// Initialises the palette block to its four default colour words.
///
/// # Original
/// - Ghidra: `FUN_80701c90` at `0x80701C90` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701c90_FUN_80701c90.c`
///
/// # Arguments
/// * `palette` - `+0xA14` palette block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x00..+0x0C` (red, green, blue, alpha words) and sets the three
/// change flags at `+0x10..+0x12`.
///
/// # Safety
/// `palette` must be writable for `0x16` bytes.
///
/// # Confidence
/// high - the four stores and three flag stores are literal; the constants at
/// `0x807CC544`/`0x807CC548` are opaque colour values.
pub unsafe fn nice_boat_init_palette(palette: usize) {
    let s_nice_boat_palette_s = SNiceBoatPaletteS::at(palette);
    let colour = platform::read_u32(crate::platform::rel(0x807C_C544));
    crate::game::layouts::RecNiceBoatInitPalettePalette::at(palette as usize).set_unk_0( colour);
    s_nice_boat_palette_s.set_value_g(colour);
    s_nice_boat_palette_s.set_value_b(colour);
    crate::game::layouts::RecNiceBoatInitPalettePalette::at(palette as usize).set_speed( platform::read_u32(crate::platform::rel(0x807C_C548)));
    s_nice_boat_palette_s.set_fading(1);
    s_nice_boat_palette_s.set_ready(1);
    s_nice_boat_palette_s.set_flag_12(1);
}

/// Clears the palette block back to black and forgets both indices.
///
/// # Original
/// - Ghidra: `FUN_80701cd0` at `0x80701CD0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701cd0_FUN_80701cd0.c`
///
/// # Arguments
/// * `palette` - `+0xA14` palette block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the first three colour words, clears `+0x10..+0x13` and sets the
/// current/previous indices at `+0x14`/`+0x15` to `0xFF`.
///
/// # Safety
/// `palette` must be writable for `0x16` bytes.
///
/// # Confidence
/// high - every store is literal; `+0x0C` is deliberately not written.
pub unsafe fn nice_boat_clear_palette(palette: usize) {
    let s_nice_boat_palette_s = SNiceBoatPaletteS::at(palette);
    let colour = platform::read_u32(crate::platform::rel(0x807C_C544));
    crate::game::layouts::RecNiceBoatClearPalettePalette::at(palette as usize).set_unk_0( colour);
    s_nice_boat_palette_s.set_value_g(colour);
    s_nice_boat_palette_s.set_value_b(colour);
    s_nice_boat_palette_s.set_fading(0);
    s_nice_boat_palette_s.set_ready(0);
    s_nice_boat_palette_s.set_flag_12(0);
    s_nice_boat_palette_s.set_flag_13(0);
    s_nice_boat_palette_s.set_player_index(0xFF);
    s_nice_boat_palette_s.set_player_index_prev(0xFF);
}

/// Switches the palette to another index and advances its fade.
///
/// # Original
/// - Ghidra: `FUN_80701d10` at `0x80701D10` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701d10_FUN_80701d10.c`
///
/// # Arguments
/// * `palette` - `+0xA14` palette block.
/// * `index` - new palette index; `4` and above means "no palette".
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Updates `+0x14`/`+0x15`, may reset the block through [`nice_boat_init_palette`], and
/// applies the per-frame fade: `+0x0C` is added to the colour words until the
/// speed or the resulting value crosses the limits.
///
/// # Safety
/// `palette` must be writable for `0x16` bytes.
///
/// # Confidence
/// medium - every branch and store is literal; the roles of
/// `0x807CC530/44/48/4C/50` as baseline, colour, speed and limit are inferred
/// from the arithmetic.
pub unsafe fn nice_boat_switch_palette_index(palette: usize, index: u32) {
    let s_nice_boat_palette_s = SNiceBoatPaletteS::at(palette);
    let previous = s_nice_boat_palette_s.player_index() as i8 as i32;
    s_nice_boat_palette_s.set_player_index_prev(s_nice_boat_palette_s.player_index());
    s_nice_boat_palette_s.set_player_index(index as u8);

    let baseline = platform::read_f32(crate::platform::rel(0x807C_C544));
    // observed 0x80701D18 `cmpli r4,4` and 0x80701D48/0x80701D78 `cmpli r0,4` on the
    // sign-extended byte: both tests are unsigned.
    if index < 4 {
        if (previous as u32) < 4 {
            if index as i32 != previous {
                s_nice_boat_palette_s.set_flag_12(1);
                s_nice_boat_palette_s.set_flag_13(1);
            }
        } else {
            nice_boat_init_palette(palette);
        }
    } else if (previous as u32) < 4 {
        s_nice_boat_palette_s.set_unk_0(baseline);
        crate::game::layouts::RecNiceBoatSwitchPaletteIndexPalette::at(palette as usize).set_value_g( baseline);
        crate::game::layouts::RecNiceBoatSwitchPaletteIndexPalette::at(palette as usize).set_value_b( baseline);
        s_nice_boat_palette_s.set_fading(0);
        s_nice_boat_palette_s.set_ready(1);
        s_nice_boat_palette_s.set_flag_13(1);
    }

    if s_nice_boat_palette_s.fading() != 0 {
        let speed = s_nice_boat_palette_s.speed() + platform::read_f32(crate::platform::rel(0x807C_C54C));
        s_nice_boat_palette_s.set_speed(speed);
        let mut value = s_nice_boat_palette_s.unk_0() + speed;
        if speed <= platform::read_f32(crate::platform::rel(0x807C_C530))
            && value <= platform::read_f32(crate::platform::rel(0x807C_C550))
        {
            s_nice_boat_palette_s.set_fading(0);
            value = platform::read_f32(crate::platform::rel(0x807C_C550));
        }
        s_nice_boat_palette_s.set_unk_0(value);
        crate::game::layouts::RecNiceBoatSwitchPaletteIndexPalette::at(palette as usize).set_value_g( value);
        crate::game::layouts::RecNiceBoatSwitchPaletteIndexPalette::at(palette as usize).set_value_b( value);
    }
}

/// Spawns the `Wm_en_burst_m` burst effect at a recorded position.
///
/// # Original
/// - Ghidra: `FUN_80701e10` at `0x80701E10` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701e10_FUN_80701e10.c`
///
/// # Arguments
/// * `palette` - `+0xA14` palette block; its `+0x11` flag is cleared.
/// * `position` - 3-D position record passed to the effect spawner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the effect spawner `0x8016C890` with the `Wm_en_burst_m` name and
/// clears the palette's `+0x11` flag.
///
/// # Safety
/// `position` must be readable; the effect manager must be initialised.
///
/// # Confidence
/// high - the string, argument order and flag store are literal.
pub unsafe fn nice_boat_spawn_burst_effect(palette: usize, position: usize) {
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_4074u32), 0, position, 0, 0);
    SNiceBoatPaletteS::at(palette).set_ready(0);
}

/// Plays sound `0x2A6` for the palette's current index.
///
/// # Original
/// - Ghidra: `FUN_80701e60` at `0x80701E60` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701e60_FUN_80701e60.c`
///
/// # Arguments
/// * `palette` - `+0xA14` palette block; index read from `+0x14`.
/// * `position` - 3-D position copied into the event record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position, resolves the player handle for the palette index and
/// emits event `0x2A6`, then clears `+0x12`.
///
/// # Safety
/// `position` must be readable; the event manager at `0x80429D60` must be live.
///
/// # Confidence
/// medium - the stores and the event id are literal; `0x80069530` is inferred
/// to map a palette index to a player handle.
pub unsafe fn nice_boat_play_current_palette_sound(palette: usize, position: usize) {
    let s_nice_boat_palette_s = SNiceBoatPaletteS::at(palette);
    let player = abi_call1!(
        0x8006_9530,
        s_nice_boat_palette_s.player_index() as i8 as i32 as u32
    );
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, position);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2A6,
        record.as_mut_ptr() as u32,
        player
    );
    s_nice_boat_palette_s.set_flag_12(0);
}

/// Plays sound `0x2A7` for the palette's previous index.
///
/// # Original
/// - Ghidra: `FUN_80701ef0` at `0x80701EF0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701ef0_FUN_80701ef0.c`
///
/// # Arguments
/// * `palette` - `+0xA14` palette block; index read from `+0x15`.
/// * `position` - 3-D position copied into the event record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position, resolves the player handle and emits event `0x2A7`,
/// then clears `+0x13`.
///
/// # Safety
/// `position` must be readable; the event manager at `0x80429D60` must be live.
///
/// # Confidence
/// medium - the stores and the event id are literal; the player-handle call is
/// the same inferred helper as in [`nice_boat_play_current_palette_sound`].
pub unsafe fn nice_boat_play_previous_palette_sound(palette: usize, position: usize) {
    let s_nice_boat_palette_s = SNiceBoatPaletteS::at(palette);
    let player = abi_call1!(
        0x8006_9530,
        s_nice_boat_palette_s.player_index_prev() as i8 as i32 as u32
    );
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, position);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2A7,
        record.as_mut_ptr() as u32,
        player
    );
    s_nice_boat_palette_s.set_flag_13(0);
}

/// Rebinds the `+0x1C` interface and then runs the orbit update.
///
/// # Original
/// - Ghidra: `FUN_807020c0` at `0x807020C0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807020c0_FUN_807020c0.c`
///
/// # Arguments
/// * `object` - boat-light object; `+0x1C` is its transform interface.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x1C` vtable slot `+0x08` with `object` and priority 7, then
/// [`nice_boat_load_flashlight_mask`] (the orbit/light update).
///
/// # Safety
/// `object` must be live and its `+0x1C` vtable valid.
///
/// # Confidence
/// high - the interface call and the tail call are literal.
pub unsafe fn nice_boat_rebind_interface_1c(object: usize) {
    // observed 0x807020C8: `li r5,7` before the slot-`+0x08` call.
    vmethod2(object + DaNiceBoat::OFFSET_UNK_1C, 0x08, object as u32, 7);
    crate::platform::in_frame(crate::platform::rel(0x8070_1F80u32), || nice_boat_load_flashlight_mask(object));
}

/// Places one boat-light beam: copies the transform and builds its matrix.
///
/// # Original
/// - Ghidra: `FUN_80702110` at `0x80702110` (448 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702110_FUN_80702110.c`
///
/// # Arguments
/// * `object` - beam object; position copied to `+0x20`, height read from
///   `+0xE0`, alpha byte read from `+0xE4`.
/// * `position` - three floats (x, y, z) copied into `+0x20..+0x28`.
/// * `heading` - signed yaw, negated into the rotation matrix.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x20..+0x40`, initialises the shared light colour cache at
/// `0x8082F1C0` on first use, composes three matrices and applies them through
/// the `+0x74` NW4R member.
///
/// # Safety
/// `object` must be live and `position` readable for 12 bytes; the NW4R matrix
/// helpers must be initialised.
///
/// # Confidence
/// medium - all stores, matrix calls and the colour-cache guard are literal;
/// the NW4R entry points (`0x8016EEF0`, `0x8016A170`, `0x8016A150`,
/// `0x801685E0`) are identified only by their argument shape.
pub unsafe fn nice_boat_place_beam(object: usize, position: usize, heading: i16) {
    let m_vec3 = MVec3::at(position);
    let nice_boat = DaNiceBoat::at(object);
    let zero = platform::read_f32(crate::platform::rel(0x807C_C530));
    let full = platform::read_f32(crate::platform::rel(0x807C_C550));
    let height = DBaseActor::at(object).scale().y();
    let x = m_vec3.x();
    let y = m_vec3.y();
    let z = m_vec3.z();

    nice_boat.set_unk_20(x);
    nice_boat.set_unk_24(y);
    nice_boat.set_unk_28(z);
    nice_boat.set_unk_2c(height);
    nice_boat.set_unk_30(zero);
    nice_boat.set_unk_34(zero);
    nice_boat.set_unk_38(0);
    nice_boat.set_unk_3a(heading as u16);
    nice_boat.set_unk_3c(full);
    nice_boat.set_unk_40(full);

    // observed: both virtual calls print no argument; the interface object is
    // the same `+0x1C`/`+0xB4` `this` used by nice_boat_release_beam_members.
    vmethod0(object + DaNiceBoat::OFFSET_UNK_1C, 0x0C);
    vmethod0(object + DBaseActor::OFFSET_POS + 8, 0x14);

    if platform::read_u8(crate::platform::rel(0x8082_F1C0)) == 0 {
        let grey = platform::read_u32(crate::platform::rel(0x807C_C56C));
        platform::write_u32(crate::platform::rel(0x8082_F1C4), grey);
        platform::write_u32(crate::platform::rel(0x8082_F1C8), grey);
        platform::write_u32(crate::platform::rel(0x8082_F1CC), platform::read_u32(crate::platform::rel(0x807C_C550)));
        platform::write_u8(crate::platform::rel(0x8082_F1C0), 1);
    }

    let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
    let mut offset = crate::platform::GuestLocal::new( [0f32; 12]);
    let mut scale = crate::platform::GuestLocal::new( [0f32; 12]);

    call_f32x3_u32(
        0x801C_0BD0,
        x,
        y,
        platform::read_f32(crate::platform::rel(0x807C_C570)),
        matrix.as_mut_ptr() as u32,
    );

    // observed: only element 0 is written by the export; element 1 is
    // uninitialised stack space and is kept at zero here.
    let mut angle = crate::platform::GuestLocal::new( [0u16; 2]);
    angle[0] = (heading as i16).wrapping_neg() as u16;
    abi_call2!(
        0x8016_EEF0,
        matrix.as_mut_ptr() as u32,
        angle.as_mut_ptr() as u32
    );

    call_f32x3_u32(
        0x801C_0BD0,
        height,
        zero,
        zero,
        offset.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        matrix.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32
    );

    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(crate::platform::rel(0x807C_C574)),
        zero,
        zero,
        scale.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        matrix.as_mut_ptr() as u32,
        scale.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32
    );

    abi_call2!(0x8016_A170, object + DBaseActor::OFFSET_ACTOR_LINK_NEXT, matrix.as_mut_ptr() as u32);
    abi_call2!(0x8016_A150, object + DBaseActor::OFFSET_ACTOR_LINK_NEXT, crate::platform::rel(0x8082_F1C4u32));

    let mut colour = crate::platform::GuestLocal::new( [0u32; 1]);
    abi_call4!(0x8000_D500, colour.as_mut_ptr() as u32, object + DBaseActor::OFFSET_ACTOR_LINK_NEXT, 0, 2);
    // observed 0x80702290: `stb r0,0x13(r1)`, the word's last (low) byte.
    colour[0] = (colour[0] & 0xFFFF_FF00) | crate::game::layouts::RecNiceBoatPlaceBeamObject::at(object as usize).scale() as u32;
    abi_call5!(
        0x8016_85E0,
        object + DBaseActor::OFFSET_ACTOR_LINK_NEXT,
        0,
        2,
        colour.as_mut_ptr() as u32,
        0
    );
}

/// Releases the beam's two NW4R members.
///
/// # Original
/// - Ghidra: `FUN_807022d0` at `0x807022D0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807022d0_FUN_807022d0.c`
///
/// # Arguments
/// * `object` - beam object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x1C` slot `+0x10` and the `+0x74` slot `+0x14`.
///
/// # Safety
/// `object` must be live and both vtables valid.
///
/// # Confidence
/// high - both indirect calls are literal.
pub unsafe fn nice_boat_release_beam_members(object: usize) {
    vmethod0(object + DaNiceBoat::OFFSET_UNK_1C, 0x10);
    vmethod0(object + DBaseActor::OFFSET_ACTOR_LINK_NEXT, 0x14);
}

/// Sets both indices of a three-byte light colour record.
///
/// # Original
/// - Ghidra: `FUN_80702330` at `0x80702330` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702330_FUN_80702330.c`
///
/// # Arguments
/// * `record` - three-byte record: current index, previous index, frame timer.
/// * `index` - value written to both indices.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two index bytes and clears the timer byte.
///
/// # Safety
/// `record` must be writable for three bytes.
///
/// # Confidence
/// high - three literal byte stores.
pub unsafe fn nice_boat_set_colour_record_indices(record: usize, index: u8) {
    let s_nice_boat_light_slot_s = SNiceBoatLightSlotS::at(record);
    s_nice_boat_light_slot_s.set_unk_0(index);
    s_nice_boat_light_slot_s.set_light_previous(index);
    s_nice_boat_light_slot_s.set_fade_timer(0);
}

/// Tests whether either index of a light colour record is still in range.
///
/// # Original
/// - Ghidra: `FUN_80702350` at `0x80702350` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702350_FUN_80702350.c`
///
/// # Arguments
/// * `record` - three-byte record.
///
/// # Returns
/// 1 when the current index is below 5; otherwise `0xFFFFFFFF` when the
/// previous index is below 5, else 0.
///
/// # Side effects
/// None.
///
/// # Safety
/// `record` must be readable for three bytes.
///
/// # Confidence
/// high - the two comparisons and the arithmetic shift are literal.
pub unsafe fn nice_boat_colour_record_in_range(record: usize) -> u32 {
    if SNiceBoatLightSlotS::at(record).unk_0() < 5 {
        return 1;
    }
    // observed 0x8070236C: `rlwinm r3,r0,1,31,31` extracts the sign bit as 0/1
    // (a rotate, not an arithmetic shift), so the negative case is 1.
    (((SNiceBoatLightSlotS::at(record).light_previous() as i32 - 5) >> 31) & 1) as u32
}

/// Advances one light colour record by one frame.
///
/// # Original
/// - Ghidra: `FUN_80702380` at `0x80702380` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702380_FUN_80702380.c`
///
/// # Arguments
/// * `record` - three-byte colour record.
/// * `lights` - base of the five `0x90`-byte light objects at `+0x744`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fades the light at the current index out (or both lights when the indices
/// differ), then moves the current index up and the previous index down. The
/// timer byte is armed to 4 and decremented once.
///
/// # Safety
/// `record` must be writable and `lights` must hold five live light objects.
///
/// # Confidence
/// medium - all offsets, the `0x90` stride and the index arithmetic are
/// literal; `0x800D81D0` is an unprototyped light-set call and the first
/// `0x80702350` call omits its argument in the export.
pub unsafe fn nice_boat_advance_colour_record(record: usize, lights: usize) {
    let s_nice_boat_light_slot_s = SNiceBoatLightSlotS::at(record);
    if nice_boat_colour_record_in_range(record) != 0 {
        if s_nice_boat_light_slot_s.fade_timer() == 0 {
            let current = s_nice_boat_light_slot_s.unk_0() as usize;
            let previous = s_nice_boat_light_slot_s.light_previous() as usize;
            let step = platform::read_f32(crate::platform::rel(0x807C_C584));
            if current == previous {
                call_f32_u32(
                    0x800D_81D0,
                    step,
                    (lights + current * 0x90) as u32,
                );
            } else {
                if current < 5 {
                    call_f32_u32(0x800D_81D0, step, (lights + current * 0x90) as u32);
                }
                if previous < 5 {
                    call_f32_u32(0x800D_81D0, step, (lights + previous * 0x90) as u32);
                }
            }
            if s_nice_boat_light_slot_s.unk_0() < 5 {
                s_nice_boat_light_slot_s.set_unk_0(s_nice_boat_light_slot_s.unk_0() + 1);
            }
            if s_nice_boat_light_slot_s.light_previous() < 5 {
                s_nice_boat_light_slot_s.set_light_previous(s_nice_boat_light_slot_s.light_previous() - 1);
            }
            s_nice_boat_light_slot_s.set_fade_timer(4);
        }
        s_nice_boat_light_slot_s.set_fade_timer(s_nice_boat_light_slot_s.fade_timer() - 1);
    }
}

/// Starts the switch sound for one player record.
///
/// # Original
/// - Ghidra: `FUN_80702470` at `0x80702470` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702470_FUN_80702470.c`
///
/// # Arguments
/// * `record` - one-byte "sound on" flag.
/// * `player` - player index used as the sound owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays sound `0x15` through `0x800B3600` when the flag is clear, then sets
/// the flag.
///
/// # Safety
/// `player` must be a valid player index while audio is initialised.
///
/// # Confidence
/// high - the guard, the sound id and the flag store are literal.
pub unsafe fn nice_boat_start_switch_sound(record: usize, player: u32) {
    if platform::read_u8(record) == 0 {
        abi_call2!(0x800B_3600, player, 0x15);
        platform::write_u8(record, 1);
    }
}

/// Stops the switch sound for one player record.
///
/// # Original
/// - Ghidra: `FUN_807024c0` at `0x807024C0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807024c0_FUN_807024c0.c`
///
/// # Arguments
/// * `record` - one-byte "sound on" flag.
/// * `player` - player index used as the sound owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops sound `0x15` through `0x800B3750` when the flag is set, then clears
/// the flag.
///
/// # Safety
/// `player` must be a valid player index while audio is initialised.
///
/// # Confidence
/// high - the guard, the sound id and the flag store are literal.
pub unsafe fn nice_boat_stop_switch_sound(record: usize, player: u32) {
    if platform::read_u8(record) != 0 {
        abi_call3!(0x800B_3750, player, 0x15, 0);
        platform::write_u8(record, 0);
    }
}

/// Clears both bytes of a player switch record.
///
/// # Original
/// - Ghidra: `FUN_80702510` at `0x80702510` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702510_FUN_80702510.c`
///
/// # Arguments
/// * `record` - two-byte player record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two zero bytes.
///
/// # Safety
/// `record` must be writable for two bytes.
///
/// # Confidence
/// high - two literal stores.
pub unsafe fn nice_boat_clear_switch_record(record: usize) {
    SNiceBoatLightSlotS::at(record).set_unk_0(0);
    SNiceBoatLightSlotS::at(record).set_light_previous(0);
}

/// Debounces one player switch record against the current selection.
///
/// # Original
/// - Ghidra: `FUN_80702520` at `0x80702520` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702520_FUN_80702520.c`
///
/// # Arguments
/// * `record` - two-byte player record: sound-on flag, held-frame counter.
/// * `player` - player index this record belongs to.
/// * `selected` - currently selected player index.
/// * `enabled` - mask bit; 0 forbids starting the sound.
/// * `trigger` - non-zero while the selection is being confirmed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the counter is below 2: on a matching, triggered selection it
/// increments the counter and, when it passes 1, stops sound `0x15` and clears
/// the flag; otherwise it stops the sound when the record is not selected or
/// the mask forbids it, and starts it when the record is selected.
///
/// # Safety
/// `record` must be writable; `player` must be a valid audio owner.
///
/// # Confidence
/// medium - the branch structure and counter are literal; the two one-byte
/// helpers are called without their second argument in the export, so the
/// unchanged `player` register is forwarded explicitly.
pub unsafe fn nice_boat_debounce_switch_record(
    record: usize,
    player: u32,
    selected: i32,
    enabled: u32,
    trigger: u32,
) {
    let s_nice_boat_light_slot_s = SNiceBoatLightSlotS::at(record);
    if s_nice_boat_light_slot_s.light_previous() < 2 {
        let mut handled = false;
        if player as i32 == selected && trigger != 0 {
            let count = s_nice_boat_light_slot_s.light_previous() + 1;
            s_nice_boat_light_slot_s.set_light_previous(count);
            if count > 1 {
                abi_call3!(0x800B_3720, player, 0x15, 0);
                s_nice_boat_light_slot_s.set_unk_0(0);
                handled = true;
            }
        }
        // observed 0x8070255C: a first increment (`count < 2`) still falls
        // through to the 0x80702580 dispatch.
        if !handled {
            if enabled == 0 || player as i32 != selected {
                crate::platform::in_frame(crate::platform::rel(0x8070_24C0u32), || nice_boat_stop_switch_sound(record, player));
            } else {
                crate::platform::in_frame(crate::platform::rel(0x8070_2470u32), || nice_boat_start_switch_sound(record, player));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Wave 67: boat-light actor tail (0x80701C60..0x807053C0)
// ---------------------------------------------------------------------------
//
// This pass continues the `0xE18`-byte boat-light actor whose helper tail was
// started in wave 50. The actor owns five fixed-stride inline arrays and four
// floating-point effect slots:
//
// * `+0x574`: two `0xE8`-byte beam objects (element helpers [`nice_boat_rebind_interface_1c`],
//   [`nice_boat_place_beam`], [`nice_boat_release_beam_members`]).
// * `+0x744`: five `0x90`-byte light objects; a light adds a position at
//   `+0x78..+0x84` ([`nice_boat_set_light_position`]) and an NW4R member at `+0x74`.
// * `+0xA14`: the palette block from wave 50; its 16 three-byte colour records
//   start at `+0xA2C` and are bound to the lights by [`nice_boat_push_colour_records`].
// * `+0xB84`: six `0x5C`-byte player-switch records (init/reset/release
//   [`nice_boat_setup_switch_records`], [`nice_boat_call_switch_record_virtual`], [`nice_boat_release_switch_members`], [`nice_boat_init_switch_records`]).
// * `+0xDAC`: four two-byte per-player sound state records (helpers
//   [`nice_boat_start_switch_sound`]..[`nice_boat_debounce_switch_record`], driven by [`nice_boat_update_player_sound_records`]).
// * `+0x430` current player, `+0xE04`/`+0xE06` the previous/current yaw,
//   `+0xE08`/`+0xE09` the fog flags, `+0xE0E` the player-driven mode and
//   `+0xE10`/`+0xE11` the switch direction and player mask.
//
// The NW4R scene node at `+0x478` and the fog/EF members at `+0x4E4` and
// `+0x510` stay typed `// unknown:` because their classes are not in the REL.

/// Sets one light object's position and applies it through its vtable.
///
/// # Original
/// - Ghidra: `FUN_80701c60` at `0x80701C60` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80701c60_FUN_80701c60.c`
///
/// # Arguments
/// * `height` - fourth float stored at `+0x84`; callers pass `100.0`.
/// * `light` - `0x90`-byte light object.
/// * `position` - three floats copied verbatim to `+0x78..+0x80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four float stores and the light member's `+0x74` vtable slot `+0x0C`.
///
/// # Safety
/// `light` must be live, `light + 0x74` must hold a valid vtable, and
/// `position` must be readable for 12 bytes.
///
/// # Confidence
/// high - the three word copies, the fourth store and the indirect call are
/// literal.
pub unsafe fn nice_boat_set_light_position(height: f32, light: usize, position: usize) {
    let s_nice_boat_light_s = SNiceBoatLightS::at(light);
    s_nice_boat_light_s.set_pos_x(crate::game::layouts::RecNiceBoatSetLightPositionPosition::at(position as usize).x());
    s_nice_boat_light_s.set_pos_y(crate::game::layouts::RecNiceBoatSetLightPositionPosition::at(position as usize).y());
    s_nice_boat_light_s.set_pos_z(crate::game::layouts::RecNiceBoatSetLightPositionPosition::at(position as usize).z());
    s_nice_boat_light_s.set_height(height);
    vmethod0(light + SNiceBoatLightS::OFFSET_EFFECT_OBJECT, 0x0C);
}

/// Clears both index bytes of a three-byte light colour record.
///
/// # Original
/// - Ghidra: `FUN_80702320` at `0x80702320` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702320_FUN_80702320.c`
///
/// # Arguments
/// * `record` - three-byte colour record (current index, previous index,
///   frame timer).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0xFF` to the first two bytes, which marks both indices as invalid.
///
/// # Safety
/// `record` must be writable for two bytes.
///
/// # Confidence
/// high - two literal byte stores.
pub unsafe fn nice_boat_clear_colour_record_indices(record: usize) {
    SNiceBoatLightSlotS::at(record).set_unk_0(0xFF);
    SNiceBoatLightSlotS::at(record).set_light_previous(0xFF);
}

/// Builds the boat's beam matrix from its position and three Euler angles.
///
/// # Original
/// - Ghidra: `FUN_80702970` at `0x80702970` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702970_FUN_80702970.c`
///
/// # Arguments
/// * `owner` - boat-light actor; position at `+0xAC..+0xB4`, angles at
///   `+0x100..+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Converts the angle triple, rebuilds the `+0x7C` matrix from the position,
/// writes the third angle into a one-word rotation record, then copies the
/// matrix into the `+0x478` scene node with the `+0xDC` offset.
///
/// # Safety
/// `owner` must be live and the NW4R scene node at `+0x478` initialised.
///
/// # Confidence
/// medium - every load, store and call is literal; `0x80064AF0` is an
/// unprototyped angle-conversion helper and the angle order at
/// `+0x100..+0x104` is inferred from the call shape.
pub unsafe fn nice_boat_build_beam_matrix(owner: usize) {
    let base_actor = DBaseActor::at(owner);
    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (owner + DBaseActor::OFFSET_MATRIX) as u32,
    );
    // observed: only the third angle word is copied into the rotation record.
    let heading = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, owner + DBaseActor::OFFSET_MATRIX, heading.as_ptr() as u32);
    abi_call2!(0x8016_A170, owner + DaNiceBoat::OFFSET_UNK_478, owner + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, owner + DaNiceBoat::OFFSET_UNK_478, owner + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, owner + DaNiceBoat::OFFSET_UNK_478, 0);
}

/// Emits the `Wm_ob_boat` effect at a point 105 units to the boat's right.
///
/// # Original
/// - Ghidra: `FUN_80702a30` at `0x80702A30` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702a30_FUN_80702a30.c`
///
/// # Arguments
/// * `owner` - boat-light actor; position read from `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0xA5C` effect emitter's `+0xA0` slot with the `Wm_ob_boat`
/// name, the offset position and three zero arguments.
///
/// # Safety
/// `owner + 0xA5C` must be a live effect manager with a valid vtable.
///
/// # Confidence
/// medium - the `105.0` offset, the name pointer `0x808040F8` and the call are
/// literal; the six-argument effect prototype is inferred from the call shape.
pub unsafe fn nice_boat_emit_boat_effect_right(owner: usize) {
    let base_actor = DBaseActor::at(owner);
    let position = crate::platform::GuestLocal::new( [
        base_actor.pos().x() + 105.0,
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let function = ptr_at(ptr_at(owner + DaNiceBoat::OFFSET_UNK_A5C) + 0xA0);
    abi_call6!(
        function,
        owner + DaNiceBoat::OFFSET_UNK_A5C,
        crate::platform::rel(0x8080_40F8u32), // observed: the "Wm_ob_boat" name string
        0,
        position.as_ptr() as u32,
        0,
        0
    );
}

/// Releases the NW4R member of each of the five light objects.
///
/// # Original
/// - Ghidra: `FUN_80702d90` at `0x80702D90` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702d90_FUN_80702d90.c`
///
/// # Arguments
/// * `owner` - boat-light actor; the lights start at `+0x744`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five indirect calls through each light's `+0x74` vtable slot `+0x10`.
///
/// # Safety
/// Every one of the five lights must be live with a valid `+0x74` vtable.
///
/// # Confidence
/// high - the `0x90` stride, the five-iteration bound and the slot are
/// literal.
pub unsafe fn nice_boat_release_light_members(owner: usize) {
    let mut light = owner + 0x744;
    loop {
        vmethod0(light + 0x74, 0x10);
        light += 0x90;
        if light >= owner + 0xA14 {
            break;
        }
    }
}

/// Clears all sixteen three-byte light colour records.
///
/// # Original
/// - Ghidra: `FUN_80702df0` at `0x80702DF0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702df0_FUN_80702df0.c`
///
/// # Arguments
/// * `owner` - boat-light actor; the records start at `+0xA2C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`nice_boat_clear_colour_record_indices`] on each three-byte record, which writes two `0xFF`
/// bytes.
///
/// # Safety
/// The `0x30`-byte record span at `+0xA2C..+0xA5C` must be writable.
///
/// # Confidence
/// high - the `3` stride, the `0xA5C` bound and the callee are literal.
pub unsafe fn nice_boat_clear_all_colour_records(owner: usize) {
    let mut record = owner + 0xA2C;
    loop {
        nice_boat_clear_colour_record_indices(record);
        record += 3;
        if record >= owner + 0xA5C {
            break;
        }
    }
}

/// Pushes every colour record towards its light object.
///
/// # Original
/// - Ghidra: `FUN_80702e40` at `0x80702E40` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702e40_FUN_80702e40.c`
///
/// # Arguments
/// * `owner` - boat-light actor; records at `+0xA2C`, lights at `+0x744`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`nice_boat_advance_colour_record`] once per record; that helper fades the selected
/// light and advances the record's two indices.
///
/// # Safety
/// All sixteen records and all five lights must be live.
///
/// # Confidence
/// high - the stride, bound and constant second argument are literal. The
/// export prints the same `+0x744` base for every record, so the light is
/// deliberately not advanced.
pub unsafe fn nice_boat_push_colour_records(owner: usize) {
    let mut record = owner + 0xA2C;
    loop {
        crate::platform::in_frame(crate::platform::rel(0x8070_2380u32), || nice_boat_advance_colour_record(record, owner + 0x744));
        record += 3;
        if record >= owner + 0xA5C {
            break;
        }
    }
}

/// Claims a free colour record for a player and emits event `0x2AA`.
///
/// # Original
/// - Ghidra: `FUN_80702ea0` at `0x80702EA0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702ea0_FUN_80702ea0.c`
///
/// # Arguments
/// * `owner` - boat-light actor; records at `+0xA2C`, position at `+0xAC`.
/// * `player` - player index stored into the first free record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the record's two index bytes, then builds a two-word event record
/// from the boat position and sends it to the event manager `0x80429D60`.
///
/// # Safety
/// At least one record must be free, and the event manager must be live.
///
/// # Confidence
/// high - the search loop, [`nice_boat_colour_record_in_range`]/[`nice_boat_set_colour_record_indices`], the event id
/// `0x2AA` and the manager pointer are literal.
pub unsafe fn nice_boat_claim_colour_record(owner: usize, player: u32) {
    let mut record = owner + 0xA2C;
    loop {
        if nice_boat_colour_record_in_range(record) == 0 {
            nice_boat_set_colour_record_indices(record, player as u8);
            break;
        }
        record += 3;
        if record >= owner + 0xA5C {
            break;
        }
    }

    let mut event = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, event.as_mut_ptr() as u32, owner + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2AA,
        event.as_mut_ptr() as u32,
        0
    );
}

/// Initialises the six player-switch records to their default audio state.
///
/// # Original
/// - Ghidra: `FUN_80702f40` at `0x80702F40` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702f40_FUN_80702f40.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`). It
///   returns no value; `mr r24,r3` and `addi r26,r3,0xB84` right after it
///   consume the incoming owner. The `_restgpr_24` epilogue was already
///   unmodelled.
///
/// # Arguments
/// - `owner`: the player-switch owner, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Per record: copies the global `0x80429D28` byte to `+0x4A`, writes `3` and
/// `10` to `+0x45`/`+0x47`, calls `0x800DB530` with four zero floats, and
/// writes `4` at `+0x3C`.
///
/// # Safety
/// The six records at `+0xB84..+0xDAC` must be live.
///
/// # Confidence
/// medium - all stores and the loop are literal; the four float arguments are
/// `0.0` (constant `0x807CC530`) and `0x800DB530` is identified only by its
/// argument shape.
pub unsafe fn nice_boat_init_switch_records(owner: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_C530));
    let mut record = owner + 0xB84;
    loop {
        SNiceBoatSlotS::at(record as usize).set_flag_4a(platform::read_u8(0x8042_9D28));
        SNiceBoatSlotS::at(record as usize).set_state_45(3);
        call_f32x4_u32x2(
            0x800D_B530,
            zero,
            zero,
            zero,
            zero,
            record as u32,
            owner as u32,
        );
        SNiceBoatSlotS::at(record as usize).set_timer_47(10);
        SNiceBoatSlotS::at(record as usize).set_word_3c(4);
        record += 0x5C;
        if record >= owner + 0xDAC {
            break;
        }
    }
}

/// Runs the per-record setup helper on the six switch records.
///
/// # Original
/// - Ghidra: `FUN_807031e0` at `0x807031E0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807031e0_FUN_807031e0.c`
///
/// # Arguments
/// * `owner` - boat-light actor; records start at `+0xB84`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six calls to `0x800DAE80`, one per `0x5C`-byte record.
///
/// # Safety
/// The records at `+0xB84..+0xDAC` must be live.
///
/// # Confidence
/// medium - the loop bound and stride are literal; `0x800DAE80` is an
/// unnamed setup helper for the record's embedded member.
pub unsafe fn nice_boat_setup_switch_records(owner: usize) {
    let mut record = owner + 0xB84;
    loop {
        abi_call1!(0x800D_AE80, record);
        record += 0x5C;
        if record >= owner + 0xDAC {
            break;
        }
    }
}

/// Runs the `+0x0C` virtual of the six switch records.
///
/// # Original
/// - Ghidra: `FUN_80703230` at `0x80703230` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703230_FUN_80703230.c`
///
/// # Arguments
/// * `owner` - boat-light actor; records start at `+0xB84`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six indirect calls, each with the record as `this`.
///
/// # Safety
/// Every record's first word must be a valid vtable with a `+0x0C` slot.
///
/// # Confidence
/// high - the `0x5C` stride, the six-record bound and the slot are literal.
pub unsafe fn nice_boat_call_switch_record_virtual(owner: usize) {
    let mut record = owner + 0xB84;
    loop {
        vmethod0(record, 0x0C);
        record += 0x5C;
        if record >= owner + 0xDAC {
            break;
        }
    }
}

/// Releases the embedded member of the six switch records.
///
/// # Original
/// - Ghidra: `FUN_80703290` at `0x80703290` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703290_FUN_80703290.c`
///
/// # Arguments
/// * `owner` - boat-light actor; records start at `+0xB84`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six calls to `0x800DAED0`, the teardown counterpart of `0x800DAE80`.
///
/// # Safety
/// The records must be live and not already released.
///
/// # Confidence
/// medium - the loop is literal; `0x800DAED0` is named only as the matching
/// release helper of `0x800DAE80`.
pub unsafe fn nice_boat_release_switch_members(owner: usize) {
    let mut record = owner + 0xB84;
    loop {
        abi_call1!(0x800D_AED0, record);
        record += 0x5C;
        if record >= owner + 0xDAC {
            break;
        }
    }
}

/// Sets the current light's fade rate from the selected player's counter.
///
/// # Original
/// - Ghidra: `FUN_807032e0` at `0x807032E0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807032e0_FUN_807032e0.c`
///
/// # Arguments
/// * `owner` - boat-light actor; player slot at `+0x430`, palette at `+0xA14`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the player actor through `0x8005F900`, derives a rate of
/// `counter + 1` when the player's `+0x14D4` counter is below four, calls the
/// `+0x4B8` fade setter, and reselects the palette index.
///
/// # Safety
/// `owner` must be live and `0x8005F900` must accept the slot byte.
///
/// # Confidence
/// medium - the branch, the counter and the two calls are literal;
/// `0x80166EF0` is an unprototyped fade setter and the `+0x14D4` field role is
/// inferred from its `0..4` range.
pub unsafe fn nice_boat_set_light_fade_rate(owner: usize) {
    let mut rate = platform::read_f32(crate::platform::rel(0x807C_C530)); // 0.0f
    let slot = DaNiceBoat::at(owner).unk_430() as i8 as i32 as u32;
    if slot < 4 {
        let player = abi_call1!(0x8005_F900, slot) as usize;
        if player != 0 && DaPlBase::at(player as usize).unk_14d4() < 4 {
            rate = (DaPlBase::at(player as usize).unk_14d4() + 1) as f32;
        }
    }
    call_f32_u32x2(0x8016_6EF0, rate, (owner + DaNiceBoat::OFFSET_UNK_4B8) as u32, 0);
    crate::platform::in_frame(crate::platform::rel(0x8070_1D10u32), || nice_boat_switch_palette_index(owner + DaNiceBoat::OFFSET_UNK_A14, slot));
}

/// Copies up to three bone positions into the palette effect slots.
///
/// # Original
/// - Ghidra: `FUN_80703390` at `0x80703390` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703390_FUN_80703390.c`
///
/// # Arguments
/// * `owner` - boat-light actor; gates at `+0xA25..+0xA27`, palette at
///   `+0xA14`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each set gate byte, reads bone 2 or bone 3 of the `+0x478` model, then
/// calls [`nice_boat_spawn_burst_effect`], [`nice_boat_play_current_palette_sound`] or [`nice_boat_play_previous_palette_sound`] with the
/// extracted position.
///
/// # Safety
/// `owner` must be live and the model must have bones 2 and 3.
///
/// # Confidence
/// medium - the gate bytes, the bone indices and the three calls are literal;
/// the NW4R helpers `0x80168180`/`0x8016F130` are identified by their shape.
pub unsafe fn nice_boat_copy_bones_to_palette_slots(owner: usize) {
    let nice_boat = DaNiceBoat::at(owner);
    let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);

    if nice_boat.unk_a25() != 0 {
        abi_call3!(
            0x8016_8180,
            owner + DaNiceBoat::OFFSET_UNK_478,
            2,
            matrix.as_mut_ptr() as u32
        );
        abi_call2!(
            0x8016_F130,
            matrix.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
        crate::platform::in_frame(crate::platform::rel(0x8070_1E10u32), || nice_boat_spawn_burst_effect(owner + DaNiceBoat::OFFSET_UNK_A14, position.as_ptr() as usize));
    }
    if nice_boat.unk_a26() != 0 {
        abi_call3!(
            0x8016_8180,
            owner + DaNiceBoat::OFFSET_UNK_478,
            3,
            matrix.as_mut_ptr() as u32
        );
        abi_call2!(
            0x8016_F130,
            matrix.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
        crate::platform::in_frame(crate::platform::rel(0x8070_1E60u32), || nice_boat_play_current_palette_sound(owner + DaNiceBoat::OFFSET_UNK_A14, position.as_ptr() as usize));
    }
    if nice_boat.unk_a27() != 0 {
        abi_call3!(
            0x8016_8180,
            owner + DaNiceBoat::OFFSET_UNK_478,
            3,
            matrix.as_mut_ptr() as u32
        );
        abi_call2!(
            0x8016_F130,
            matrix.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
        crate::platform::in_frame(crate::platform::rel(0x8070_1EF0u32), || nice_boat_play_previous_palette_sound(owner + DaNiceBoat::OFFSET_UNK_A14, position.as_ptr() as usize));
    }
}

/// Creates the `light_fog_st` fog pair if it is not already present.
///
/// # Original
/// - Ghidra: `FUN_80703460` at `0x80703460` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703460_FUN_80703460.c`
///
/// # Arguments
/// * `owner` - boat-light actor; fog flag at `+0xE08`, effect handle at
///   `+0x474`, model at `+0x478`.
///
/// # Returns
/// `true` when this call created the fog pair, `false` when it was already
/// active.
///
/// # Side effects
/// Builds two effect records from the `light_fog_st` animation, binds them to
/// `+0x4E4` and `+0x510`, applies both through the `+0x478` vtable slot
/// `+0x18`, and sets `+0xE08 = 1`, `+0xE09 = 0`.
///
/// # Safety
/// `owner` must be live with a valid `+0x474` effect handle and `+0x478`
/// model.
///
/// # Confidence
/// medium - every offset, name pointer and call is literal; the two effect
/// record builders `0x8023A270`/`0x8023A190` are inferred from their shape.
pub unsafe fn nice_boat_create_fog_pair(owner: usize) -> bool {
    let nice_boat = DaNiceBoat::at(owner);
    let created = nice_boat.unk_e08() == 0;
    if created {
        let mut first = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A270, owner + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_40E8u32))]);
        abi_call5!(
            0x8016_7800,
            owner + DaNiceBoat::OFFSET_UNK_4E4,
            owner + DaNiceBoat::OFFSET_UNK_478,
            first.as_mut_ptr() as u32,
            0,
            1
        );
        vmethod1(owner + DaNiceBoat::OFFSET_UNK_478, 0x18, (owner + DaNiceBoat::OFFSET_UNK_4E4) as u32);

        let mut second = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A190, owner + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_40E8u32))]);
        abi_call5!(
            0x8016_5FD0,
            owner + DaNiceBoat::OFFSET_UNK_510,
            owner + DaNiceBoat::OFFSET_UNK_478,
            second.as_mut_ptr() as u32,
            0,
            1
        );
        vmethod1(owner + DaNiceBoat::OFFSET_UNK_478, 0x18, (owner + DaNiceBoat::OFFSET_UNK_510) as u32);

        nice_boat.set_unk_e08(1);
        nice_boat.set_unk_e09(0);
    }
    created
}

/// Releases the `light_fog_st` fog pair and clears the player index.
///
/// # Original
/// - Ghidra: `FUN_80703540` at `0x80703540` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703540_FUN_80703540.c`
///
/// # Arguments
/// * `owner` - boat-light actor; fog flag at `+0xE08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the two `light_fog_st` records with zero-time stop calls on
/// `0x80167B20`/`0x801662F0`, clears `+0xE08` and writes `0xFF` to `+0x430`.
///
/// # Safety
/// `owner` must be live and both effect members must still exist.
///
/// # Confidence
/// medium - the guards, names and calls are literal; the effect-record
/// builders are the same inferred pair as in [`nice_boat_create_fog_pair`].
pub unsafe fn nice_boat_release_fog_pair(owner: usize) {
    let nice_boat = DaNiceBoat::at(owner);
    if nice_boat.unk_e08() != 0 {
        let zero = platform::read_f32(crate::platform::rel(0x807C_C530)); // 0.0f

        let mut first = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A270, owner + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_40E8u32))]);
        abi_call5!(
            0x8016_7800,
            owner + DaNiceBoat::OFFSET_UNK_4E4,
            owner + DaNiceBoat::OFFSET_UNK_478,
            first.as_mut_ptr() as u32,
            0,
            1
        );
        vmethod1(owner + DaNiceBoat::OFFSET_UNK_478, 0x18, (owner + DaNiceBoat::OFFSET_UNK_4E4) as u32);
        call_f32_u32x2(0x8016_7B20, zero, (owner + DaNiceBoat::OFFSET_UNK_4E4) as u32, 0);

        let mut second = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A190, owner + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_40E8u32))]);
        abi_call5!(
            0x8016_5FD0,
            owner + DaNiceBoat::OFFSET_UNK_510,
            owner + DaNiceBoat::OFFSET_UNK_478,
            second.as_mut_ptr() as u32,
            0,
            1
        );
        vmethod1(owner + DaNiceBoat::OFFSET_UNK_478, 0x18, (owner + DaNiceBoat::OFFSET_UNK_510) as u32);
        call_f32_u32x2(0x8016_62F0, zero, (owner + DaNiceBoat::OFFSET_UNK_510) as u32, 0);

        nice_boat.set_unk_e08(0);
        nice_boat.set_unk_430(0xFF);
    }
}

/// Advances the released fog pair and switches to the `light_fog_wait` idle.
///
/// # Original
/// - Ghidra: `FUN_80703640` at `0x80703640` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703640_FUN_80703640.c`
///
/// # Arguments
/// * `owner` - boat-light actor; fog flag at `+0xE08`, idle flag `+0xE09`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks both effect members through their `+0x14` slots; when the first pair
/// finishes and the idle flag is clear, rebuilds both with `light_fog_wait`
/// and sets `+0xE09 = 1`.
///
/// # Safety
/// `owner` must be live and both effect members valid.
///
/// # Confidence
/// medium - the guards, name pointer and stores are literal; the first
/// `+0x14` call prints no `this` argument, which is restored explicitly.
pub unsafe fn nice_boat_advance_fog_pair(owner: usize) {
    let nice_boat = DaNiceBoat::at(owner);
    if nice_boat.unk_e08() != 0 {
        // observed: the export prints no argument for the first call; the
        // member is the receiver, as in the second call.
        vmethod0(owner + DaNiceBoat::OFFSET_UNK_4E4, 0x14);
        vmethod0(owner + DaNiceBoat::OFFSET_UNK_510, 0x14);

        if nice_boat.unk_e09() == 0
            && abi_call2!(0x8016_7B50, owner + DaNiceBoat::OFFSET_UNK_4E4, 0) != 0
        {
            let mut first = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A270, owner + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_4104u32))]);
            abi_call5!(
                0x8016_7800,
                owner + DaNiceBoat::OFFSET_UNK_4E4,
                owner + DaNiceBoat::OFFSET_UNK_478,
                first.as_mut_ptr() as u32,
                0,
                0
            );
            vmethod1(owner + DaNiceBoat::OFFSET_UNK_478, 0x18, (owner + DaNiceBoat::OFFSET_UNK_4E4) as u32);

            let mut second = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A190, owner + DaNiceBoat::OFFSET_UNK_474, crate::platform::rel(0x8080_4104u32))]);
            abi_call5!(
                0x8016_5FD0,
                owner + DaNiceBoat::OFFSET_UNK_510,
                owner + DaNiceBoat::OFFSET_UNK_478,
                second.as_mut_ptr() as u32,
                0,
                0
            );
            vmethod1(owner + DaNiceBoat::OFFSET_UNK_478, 0x18, (owner + DaNiceBoat::OFFSET_UNK_510) as u32);

            nice_boat.set_unk_e09(1);
        }
    }
}

/// Applies a new player-driven mode and resets both beams.
///
/// # Original
/// - Ghidra: `FUN_80703750` at `0x80703750` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703750_FUN_80703750.c`
///
/// # Arguments
/// * `owner` - boat-light actor.
/// * `mode` - new mode byte stored at `+0xE0E`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the selected player (`+0x430 = 0xFF`), creates or skips the fog
/// pair depending on the player masks at `0x8042A078`, then rewrites the two
/// beams' `+0xE0` height and `+0xE4` alpha and re-emits them.
///
/// # Safety
/// `owner` must be live and the global player-mask words initialised.
///
/// # Confidence
/// medium - the mode test, the two mask tests and the beam loop are literal;
/// the global masks are main.dol state and the fog decision is inferred from
/// the surrounding bodies.
pub unsafe fn nice_boat_apply_player_mode(owner: usize, mode: u32) {
    let nice_boat = DaNiceBoat::at(owner);
    nice_boat.set_unk_e0e(mode as u8);
    nice_boat.set_unk_430(0xFF);

    if mode.wrapping_sub(1) < 2 {
        let active = platform::read_u8(0x8042_9D19) != 0
            && ((SInputMaskRecordS::at(platform::read_u32(0x8042_A078) as usize).unk_4() & platform::read_u32(0x8042_9D24)) != 0
                || (SInputMaskRecordS::at(platform::read_u32(0x8042_A078) as usize).unk_0() & platform::read_u32(0x8042_9D20)) != 0);
        if active {
            crate::platform::in_frame(crate::platform::rel(0x8070_3460u32), || nice_boat_create_fog_pair(owner));
        }
    } else {
        crate::platform::in_frame(crate::platform::rel(0x8070_3460u32), || nice_boat_create_fog_pair(owner));
    }

    let zero = platform::read_f32(crate::platform::rel(0x807C_C594)); // 0.0f
    let mut beam = owner + DaNiceBoat::OFFSET_UNK_574;
    loop {
        SNiceBoatBeamS::at(beam as usize).set_length(zero);
        SNiceBoatBeamS::at(beam as usize).set_width(0x28);
        crate::platform::in_frame(crate::platform::rel(0x8070_20C0u32), || nice_boat_rebind_interface_1c(beam));
        beam += 0xE8;
        if beam >= owner + DaNiceBoat::OFFSET_UNK_744 {
            break;
        }
    }
}

/// Runs the player-mode machine and returns the selected player, or `-1`.
///
/// # Original
/// - Ghidra: `FUN_80703840` at `0x80703840` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703840_FUN_80703840.c`
///
/// # Arguments
/// * `owner` - boat-light actor; mode at `+0xE0E`, masks at `+0x358`/`+0x35C`.
///
/// # Returns
/// The current player index `0..3`, or `-1` when no player qualifies.
///
/// # Side effects
/// May create or release the fog pair, and always ticks it through
/// [`nice_boat_advance_fog_pair`].
///
/// # Safety
/// `owner` must be live and the player-mask globals initialised.
///
/// # Confidence
/// medium - every branch, mask word and call is literal; the `+0x1B2` global
/// byte is read as the current player index, which is inferred from the
/// `0..4` guard.
pub unsafe fn nice_boat_run_player_mode_machine(owner: usize) -> i32 {
    let nice_boat = DaNiceBoat::at(owner);
    let mut result: i32 = -1;
    let mode = nice_boat.unk_e0e() as i32;

    if mode == 1 {
        let mask_a = SInputMaskRecordS::at(platform::read_u32(0x8042_A078) as usize).unk_4() & nice_boat.unk_35c();
        let mask_b = SInputMaskRecordS::at(platform::read_u32(0x8042_A078) as usize).unk_0() & crate::game::layouts::RecNiceBoatRunPlayerModeMachineOwner::at(owner as usize).unk_358();
        if (mask_a != 0 || mask_b != 0) && crate::platform::in_frame(crate::platform::rel(0x8070_3460u32), || nice_boat_create_fog_pair(owner)) {
            let index = SInputMaskRecordS::at(platform::read_u32(0x8042_A078) as usize).unk_6c8() as i8 as i32;
            if (index as u32) < 4 {
                result = index;
            }
        }
    } else if mode == 2 {
        let mask_a = SInputMaskRecordS::at(platform::read_u32(0x8042_A078) as usize).unk_4() & nice_boat.unk_35c();
        let mask_b = SInputMaskRecordS::at(platform::read_u32(0x8042_A078) as usize).unk_0() & crate::game::layouts::RecNiceBoatRunPlayerModeMachineOwner::at(owner as usize).unk_358();
        if mask_a == 0 && mask_b == 0 {
            crate::platform::in_frame(crate::platform::rel(0x8070_3540u32), || nice_boat_release_fog_pair(owner));
        } else if crate::platform::in_frame(crate::platform::rel(0x8070_3460u32), || nice_boat_create_fog_pair(owner)) {
            let index = SInputMaskRecordS::at(platform::read_u32(0x8042_A078) as usize).unk_6c8() as i8 as i32;
            if (index as u32) < 4 {
                result = index;
            }
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x8070_3640u32), || nice_boat_advance_fog_pair(owner));
    result
}

/// Destroys the boat-light actor's inline arrays and embedded members.
///
/// # Original
/// - Ghidra: `FUN_80704860` at `0x80704860` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704860_FUN_80704860.c`
///
/// # Arguments
/// * `object` - boat-light actor; may be null.
/// * `free` - when positive the storage is released after teardown.
///
/// # Returns
/// `object`, so destructor chains can continue.
///
/// # Side effects
/// Destroys the six switch records, the five lights and the two beams through
/// `0x802DCA98`; resets the `+0xA5C` effect member and the NW4R members at
/// `+0x53C`, `+0x510`, `+0x4E4`, `+0x4B8`, `+0x478` and `+0x458`; calls
/// `0x800671B0` and optionally frees with `0x80162920`.
///
/// # Safety
/// `object` must be a whole live actor or null; the element destructors
/// `0x806948F0`, `0x80701B70` and `0x80701A90` must still be valid.
///
/// # Confidence
/// medium - every call, stride and count is literal; the `0x8016xxxx` resets
/// are identified only by the offsets they receive.
pub unsafe fn nice_boat_destroy_inline_arrays(object: usize, free: i32) -> usize {
    if object != 0 {
        // observed: 0x802DCA98(array, destructor, stride, count).
        abi_call4!(0x802D_CA98, object + DaNiceBoat::OFFSET_UNK_B84, crate::platform::rel(0x8069_48F0u32), 0x5C, 6);

        let member = object + DaNiceBoat::OFFSET_UNK_A5C;
        platform::write_u32(member, 0x8032_9958);
        abi_call1!(0x8016_D4B0, member);
        abi_call2!(0x802D_7B20, member, 0);

        abi_call4!(0x802D_CA98, object + DaNiceBoat::OFFSET_UNK_744, crate::platform::rel(0x8070_1B70u32), 0x90, 5);
        abi_call4!(0x802D_CA98, object + DaNiceBoat::OFFSET_UNK_574, crate::platform::rel(0x8070_1A90u32), 0xE8, 2);

        abi_call2!(0x8016_A780, object + DaNiceBoat::OFFSET_UNK_53C, 0xFFFF_FFFF);
        abi_call2!(0x8016_5E70, object + DaNiceBoat::OFFSET_UNK_510, 0xFFFF_FFFF);
        abi_call2!(0x8016_76A0, object + DaNiceBoat::OFFSET_UNK_4E4, 0xFFFF_FFFF);
        abi_call2!(0x8016_6A70, object + DaNiceBoat::OFFSET_UNK_4B8, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, object + DaNiceBoat::OFFSET_UNK_478, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, object + DaNiceBoat::OFFSET_UNK_458, 0xFFFF_FFFF);

        abi_call2!(0x800D_AE00, object + DaNiceBoat::OFFSET_UNK_3D0, 0);
        abi_call2!(0x8006_71B0, object, 0);

        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Destroys one boat-light actor and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80704ce0` at `0x80704CE0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704ce0_FUN_80704ce0.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x8015F800` and, for `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// high - the null guard, the two calls and the signed test are literal.
pub unsafe fn nice_boat_destroy_actor(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Initialises the five 144-byte display entries through `0x80701C10`.
///
/// The five entries span `this+0x744..this+0xA14` at stride `0x90`. Each gets
/// the same six floats from the `0x807CC588` pool (`0.5`, `100.0`, `1.25`,
/// `2.0`, `0.125`, `0.125`) and seven halfword immediates, then the
/// per-entry post-initialiser is called.
///
/// # Original
/// - Ghidra: `FUN_80702aa0` at `0x80702AA0` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702aa0_FUN_80702aa0.c`
///
/// # Arguments
/// * `this` - owner of the five-entry array at `+0x744`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sixty-five field writes and five `0x80701C10` calls.
///
/// # Safety
/// `this` must be live and the whole `+0x744..+0xA14` range writable.
///
/// # Confidence
/// high - the bound, the stride, the six pool floats and all seven halfwords
/// are literal; only the post-initialiser's contract is unknown.
pub unsafe fn nice_boat_init_five_display_entries(this: usize) {
    let values = [
        platform::read_f32(crate::platform::rel(0x807C_C598)), // 0.5
        platform::read_f32(crate::platform::rel(0x807C_C59C)), // 100.0
        platform::read_f32(crate::platform::rel(0x807C_C5A0)), // 1.25
        platform::read_f32(crate::platform::rel(0x807C_C5A4)), // 2.0
        platform::read_f32(crate::platform::rel(0x807C_C5A8)), // 0.125
        platform::read_f32(crate::platform::rel(0x807C_C5AC)), // 0.125
    ];
    let mut entry = this + DaNiceBoat::OFFSET_UNK_744;
    while entry < this + DaNiceBoat::OFFSET_UNK_A14 {
        SNiceBoatLightS::at(entry as usize).set_unk_3c(values[0]);
        SNiceBoatLightS::at(entry as usize).set_unk_40(values[1]);
        SNiceBoatLightS::at(entry as usize).set_unk_44(values[2]);
        SNiceBoatLightS::at(entry as usize).set_unk_48(values[3]);
        SNiceBoatLightS::at(entry as usize).set_unk_4c(values[4]);
        SNiceBoatLightS::at(entry as usize).set_unk_50(values[5]);
        SNiceBoatLightS::at(entry as usize).set_unk_54(128);
        SNiceBoatLightS::at(entry as usize).set_unk_56(768);
        SNiceBoatLightS::at(entry as usize).set_unk_26(64);
        SNiceBoatLightS::at(entry as usize).set_unk_1c(32);
        SNiceBoatLightS::at(entry as usize).set_unk_1e(2);
        SNiceBoatLightS::at(entry as usize).set_unk_22(8);
        SNiceBoatLightS::at(entry as usize).set_unk_24(128);
        // unknown: 0x80701C10(entry) is the per-entry post-initialiser.
        abi_call1!(crate::platform::rel(0x8070_1C10), entry);
        entry += 0x90;
    }
}

/// Initialises the same five display entries through `0x80088E80`.
///
/// Word-for-word the twin of [`nice_boat_init_five_display_entries`]: same `+0x744..+0xA14` range,
/// same six floats from `0x807CC588`, same seven halfword stores. The only
/// difference in the 69-word body is the per-entry callback.
///
/// # Original
/// - Ghidra: `FUN_80702bc0` at `0x80702BC0` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702bc0_FUN_80702bc0.c`
///
/// # Arguments
/// * `this` - owner of the five-entry array at `+0x744`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sixty-five field writes and five `0x80088E80` calls.
///
/// # Safety
/// `this` must be live and the whole `+0x744..+0xA14` range writable.
///
/// # Confidence
/// high - identical to [`nice_boat_init_five_display_entries`] except for the literal call target.
pub unsafe fn nice_boat_init_five_display_entries_alt(this: usize) {
    let values = [
        platform::read_f32(crate::platform::rel(0x807C_C598)), // 0.5
        platform::read_f32(crate::platform::rel(0x807C_C59C)), // 100.0
        platform::read_f32(crate::platform::rel(0x807C_C5A0)), // 1.25
        platform::read_f32(crate::platform::rel(0x807C_C5A4)), // 2.0
        platform::read_f32(crate::platform::rel(0x807C_C5A8)), // 0.125
        platform::read_f32(crate::platform::rel(0x807C_C5AC)), // 0.125
    ];
    let mut entry = this + DaNiceBoat::OFFSET_UNK_744;
    while entry < this + DaNiceBoat::OFFSET_UNK_A14 {
        SNiceBoatLightS::at(entry as usize).set_unk_3c(values[0]);
        SNiceBoatLightS::at(entry as usize).set_unk_40(values[1]);
        SNiceBoatLightS::at(entry as usize).set_unk_44(values[2]);
        SNiceBoatLightS::at(entry as usize).set_unk_48(values[3]);
        SNiceBoatLightS::at(entry as usize).set_unk_4c(values[4]);
        SNiceBoatLightS::at(entry as usize).set_unk_50(values[5]);
        SNiceBoatLightS::at(entry as usize).set_unk_54(128);
        SNiceBoatLightS::at(entry as usize).set_unk_56(768);
        SNiceBoatLightS::at(entry as usize).set_unk_26(64);
        SNiceBoatLightS::at(entry as usize).set_unk_1c(32);
        SNiceBoatLightS::at(entry as usize).set_unk_1e(2);
        SNiceBoatLightS::at(entry as usize).set_unk_22(8);
        SNiceBoatLightS::at(entry as usize).set_unk_24(128);
        // unknown: 0x80088E80(entry) is the alternate post-initialiser.
        abi_call1!(0x8008_8E80, entry);
        entry += 0x90;
    }
}

/// Rebuilds five `0x90`-byte light records from five fixed ids.
///
/// For each byte of the table `{1, 4, 5, 6, 7}` at `0x807CC57C..0x807CC581`,
/// asks `0x80168180` for a transform record keyed by that id, extracts a
/// three-float position with `0x8016F130` and hands it to [`nice_boat_set_light_position`] with
/// the height `100.0`.
///
/// # Original
/// - Ghidra: `FUN_80702ce0` at `0x80702CE0` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702ce0_FUN_80702ce0.c`
///
/// # Arguments
/// * `this` - actor: transform source at `+0x478`, five light records starting
///   at `+0x744`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five calls to each of two helpers and five [`nice_boat_set_light_position`] calls that write
/// the light records.
///
/// # Safety
/// `this` must be a live actor and the five destination records must be
/// writable.
///
/// # Confidence
/// high - all 42 words decode; the loop bound, the byte table, the `0x90` stride
/// and the three calls are literal, and the export matches.
pub unsafe fn nice_boat_rebuild_five_light_records(this: usize) {
    let height = platform::read_f32(crate::platform::rel(0x807C_C5B0)); // observed: 100.0
    let mut light = this + DaNiceBoat::OFFSET_UNK_744;
    let mut id = crate::platform::rel(0x807C_C57C);

    while id < crate::platform::rel(0x807C_C581) {
        // observed: 56-byte stack record filled by the lookup helper.
        let mut record = crate::platform::GuestLocal::new( [0u8; 56]);
        // unknown: 0x80168180(this+0x478, id, &record) fills a layout record.
        abi_call3!(
            0x8016_8180,
            this + DaNiceBoat::OFFSET_UNK_478,
            platform::read_u8(id),
            record.as_mut_ptr() as u32
        );

        let mut vec = crate::platform::GuestLocal::new( [0.0f32; 3]);
        // unknown: 0x8016F130(&record, &vec3) copies +0xC/+0x1C/+0x2C.
        abi_call2!(0x8016_F130, record.as_ptr() as u32, vec.as_mut_ptr() as u32);
        nice_boat_set_light_position(height, light, vec.as_ptr() as usize);

        id += 1;
        light += 0x90;
    }
}

/// Builds the four-player mask of nearby state-1/state-2 actors and writes the
/// mapped byte through `out`.
///
/// # Original
/// - Ghidra: `FUN_80703940` at `0x8070_3940` (248 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703940_FUN_80703940.c`
///
/// # Arguments
/// * `this` - boat-light actor; six `0x5C`-byte records at `+0xB84..+0xDAC`.
/// * `out` - destination word for the mapped byte.
/// * `mask` - incoming mask; when below `4` its bit is seeded and handed to
///   `0x8004_3F10`.
///
/// # Returns
/// The accumulated player mask (low four bits).
///
/// # Side effects
/// Calls `0x8004_3F10`/`0x8004_40C0`, notifies each qualifying actor with
/// `0x8005_6C70(actor, 0x5C)` and stores one sign-extended word at `out`.
///
/// # Safety
/// `this` must be live, every list node must reach a live actor with readable
/// `+0x38C`, `+0x60`, and `out` must be writable.
///
/// # Confidence
/// high - the `_savegpr_24` artefact hides `r4` in the C (`*(int *)uVar9`);
/// the raw `mr r25,r4` and the final `stw r0,0x0(r25)` show it is the `out`
/// pointer. Every mask shift, tag and list stride is literal.
pub unsafe fn nice_boat_build_player_mask(this: usize, out: usize, mask: u32) -> u32 {
    let mut result = 0u32;
    if mask < 4 {
        result = 1u32 << mask;
        abi_call2!(0x8004_3F10, this, mask & 0xFF);
    }

    let mut slot = this + DaNiceBoat::OFFSET_UNK_B84;
    let end = this + DaNiceBoat::OFFSET_UNK_DAC;
    while slot < end {
        let mut node = SNiceBoatSlotS::at(slot as usize).list_head() as usize;
        while node != 0 {
            let actor = SActorListNodeS::at(node as usize).actor() as usize;
            let state = DActor::at(actor as usize).kind();
            if (state == 1 || state == 2)
                && abi_call2!(0x8005_6CF0, actor, 0x45) == 0
            {
                abi_call2!(0x8005_6C70, actor, 0x5C);
                let text = actor_method0(actor, 0x6C) as usize;
                // observed: `lbz` + `extsb`, compared unsigned against 4.
                let index = platform::read_u8(text) as i8 as i32;
                if (index as u32) < 4 {
                    result |= 1u32 << index;
                }
            }
            node = SActorListNodeS::at(node as usize).next() as usize;
        }
        slot += 0x5C;
    }

    let mapped = abi_call2!(0x8004_40C0, this, result & 0xFF) as i8;
    platform::write_i32(out, mapped as i32);
    result
}

/// Lays out the six player-switch segments from the boat-light scene panes.
///
/// Reads the actor position `+0xAC/+0xB0/+0xB4` and fetches the first pane
/// (id `1`) of the `+0x478` NW4R scene node through `0x80168180` and
/// `0x8016F130`. Each pane point becomes an actor-relative `(x, y)` by
/// `x - actor.x` and `y + (8.0 - actor.y)`; `8.0` is `0x807CC5D0` and the
/// `25.0` overhang is `0x807CC5D4`. Segment 0 (`+0xB84`) runs from
/// `(x - 25, y)` to `(x, y)`. Then the byte ids at `0x807CC57D` (`4, 5, 6, 7`)
/// are fetched in turn; each new point closes a segment from the previous point
/// into `+0xBE0 + n * 0x5C`. The last segment (`+0xD50`) runs from the final
/// point to `(x + 25, y)`, closing the six-record ring. Every segment is
/// written through `0x800DB590(record, from, to)` with 2-float points.
///
/// # Original
/// - Ghidra: `FUN_80702fd0` at `0x80702FD0` (516 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80702fd0_FUN_80702fd0.c`
///
/// # Arguments
/// * `owner` - boat-light actor; position `+0xAC..+0xB4`, scene node `+0x478`,
///   six `0x5C`-byte player-switch records at `+0xB84..+0xDAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six `0x800DB590` endpoint writes; five `0x80168180`/`0x8016F130` pane
/// transform queries on `+0x478`.
///
/// # Safety
/// `owner` must be live, the scene node at `+0x478` must expose panes `1` and
/// `4..7`, and the six switch records must be writable.
///
/// # Confidence
/// medium - the prologue `bl 0x802DCD74` is `_savegpr_28`, so `r3` is `owner`;
/// every offset, the `8.0`/`25.0` constants, the pane ids and the four-id byte
/// table are literal, and the ring bounds `0xB84..0xDAC` with stride `0x5C`
/// match [`nice_boat_setup_switch_records`]/[`nice_boat_init_switch_records`]. The role of `0x800DB590` (two-point
/// segment write) is inferred from its other call sites, and the third
/// component of each transformed pane point is computed by the original but
/// never consumed, so it is dropped.
pub unsafe fn nice_boat_layout_switch_segments(owner: usize) {
    let base_actor = DBaseActor::at(owner);
    let actor_x = base_actor.pos().x();
    let actor_y = base_actor.pos().y();
    let actor_z = base_actor.pos().z();
    let lift = platform::read_f32(crate::platform::rel(0x807C_C5D0)); // observed: 8.0
    let overhang = platform::read_f32(crate::platform::rel(0x807C_C5D4)); // observed: 25.0

    // The C hands a 60-byte stack block to 0x80168180 and a 3-float point to
    // 0x8016F130.
    let mut block = crate::platform::GuestLocal::new( [0u32; 15]);
    let mut point = crate::platform::GuestLocal::new( [0f32; 3]);

    abi_call3!(0x8016_8180, owner + DaNiceBoat::OFFSET_UNK_478, 1, block.as_mut_ptr() as usize);
    abi_call2!(
        0x8016_F130,
        block.as_ptr() as usize,
        point.as_mut_ptr() as usize
    );
    // observed: the pane's z (`point[2] - actor.z`) is computed but dead.
    let _pane_z = point[2] - actor_z;
    let first_x = point[0] - actor_x;
    let first_y = point[1] + (lift - actor_y);

    let mut from = crate::platform::GuestLocal::new( [first_x - overhang, first_y]);
    let mut to = crate::platform::GuestLocal::new( [first_x, first_y]);
    abi_call3!(
        0x800D_B590,
        owner + DaNiceBoat::OFFSET_UNK_B84,
        from.as_mut_ptr() as usize,
        to.as_mut_ptr() as usize
    );

    let mut previous = [first_x, first_y];
    let mut record = owner + DaNiceBoat::OFFSET_UNK_BE0;
    let mut pane = crate::platform::rel(0x807C_C57Dusize);
    while pane < crate::platform::rel(0x807C_C581) {
        let id = platform::read_u8(pane) as u32;
        abi_call3!(0x8016_8180, owner + DaNiceBoat::OFFSET_UNK_478, id, block.as_mut_ptr() as usize);
        abi_call2!(
            0x8016_F130,
            block.as_ptr() as usize,
            point.as_mut_ptr() as usize
        );
        // observed: the pane z is computed dead here too (`point[2] - actor.z`).
        let current = [point[0] - actor_x, point[1] + (lift - actor_y)];
        let mut from = crate::platform::GuestLocal::new( previous);
        let mut to = crate::platform::GuestLocal::new( [current[0], current[1]]);
        abi_call3!(
            0x800D_B590,
            record,
            from.as_mut_ptr() as usize,
            to.as_mut_ptr() as usize
        );
        previous = *to;
        record += 0x5C;
        pane += 1;
    }

    let mut from = crate::platform::GuestLocal::new( previous);
    let mut to = crate::platform::GuestLocal::new( [previous[0] + overhang, previous[1]]);
    abi_call3!(
        0x800D_B590,
        owner + DaNiceBoat::OFFSET_UNK_D50,
        from.as_mut_ptr() as usize,
        to.as_mut_ptr() as usize
    );
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80704e00` at `0x80704E00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704e00_FUN_80704e00.c`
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
/// - Ghidra: `FUN_80704e00` at `0x80704E00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704e00_FUN_80704e00.c`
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
pub unsafe fn call_interface_slot_18_80704e00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80704e30` at `0x80704E30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704e30_FUN_80704e30.c`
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
/// - Ghidra: `FUN_80704e30` at `0x80704E30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704e30_FUN_80704e30.c`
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
pub unsafe fn call_interface_slot_24_80704e30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
