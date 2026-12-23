//! `daTarzanIvy_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DAcPyStageFieldsS, DActor, DBaseActor, DaTarzanIvy, FBase, PlrInfo2S, SIvyNodeS, SIvyPlayerSlotS, SIvyRecordS, SIvyRequestS, SResDictNodeS};
use crate::game::bases::*;


/// Marks both bytes of four 12-byte records as free.
///
/// # Original
/// - Ghidra: `FUN_80740C70` at `0x80740C70` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740c70_FUN_80740c70.c`
///
/// # Arguments
/// - `base`: first of four 12-byte records.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0xFF` at `+0x0A` and `+0x0B` of each record.
///
/// # Safety
/// `base` must reference `0x30` writable bytes.
///
/// # Confidence
/// high - the loop bound and the two stores are literal.
pub unsafe fn da_tarzan_ivy_init_plr_info2(base: usize) {
    let mut record = base;
    while record < base + 0x30 {
        PlrInfo2S::at(record as usize).set_index(0xFF);
        PlrInfo2S::at(record as usize).set_unused_b(0xFF);
        record += 0xC;
    }
}

/// Initialises the sixteen `+0x514` effect records.
///
/// Calls the NW4R colour/alpha setter `0x800DF860` with `(0, 0x200, 1, 0x200,
/// 0, 0, 0, 0)` for each 0x20-byte record, stores the `0.0f` constant at
/// `+0x14`/`+0x18`, clears `+0x1C` and sets the slot index `+0x1D` to `0xFF`.
///
/// # Original
/// - Ghidra: `FUN_80740E20` at `0x80740E20` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740e20_FUN_80740e20.c`
///
/// # Arguments
/// - `actor`: marker actor; records `+0x514..+0x714`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sixteen nine-argument calls and four stores per record.
///
/// # Safety
/// `actor` must be live and the record array must be writable.
///
/// # Confidence
/// high - the argument list, the `0.0f` constant at `0x807CE08C` and the four
/// stores are literal.
pub unsafe fn tarzan_ivy_init_effect_records(actor: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_E08C)); // observed: 0.0f
    let mut record = actor + DaTarzanIvy::OFFSET_UNK_514;
    while record < actor + DaTarzanIvy::OFFSET_UNK_714 {
        call_u32x9(
            0x800D_F860,
            record as u32,
            0,
            0x200,
            1,
            0x200,
            0,
            0,
            0,
            0,
        );
        SIvyRecordS::at(record as usize).set_value(zero);
        SIvyRecordS::at(record as usize).set_prev_value(zero);
        SIvyRecordS::at(record as usize).set_active(0);
        SIvyRecordS::at(record as usize).set_slot_kind(0xFF);
        record += 0x20;
    }
}

/// Drops effect records whose slot index no longer matches the slot table.
///
/// # Original
/// - Ghidra: `FUN_80740ED0` at `0x80740ED0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740ed0_FUN_80740ed0.c`
///
/// # Arguments
/// - `actor`: marker actor; records `+0x514..+0x714`, slot table entries at
///   `+0x4EE` (12-byte stride).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0xFF` into `+0x1D` of any stale record.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the two guards and the store are literal; the meaning of the
/// `+0x4EE` byte is `// inferred:` from the comparison shape.
pub unsafe fn tarzan_ivy_drop_stale_records(actor: usize) {
    let mut record = actor + DaTarzanIvy::OFFSET_UNK_514;
    while record < actor + DaTarzanIvy::OFFSET_UNK_714 {
        let slot = SIvyRecordS::at(record as usize).slot_kind();
        if slot < 4 && slot != crate::game::layouts::RecTarzanIvyDropStaleRecordsActor::at(actor as usize).unk_4ee(slot as usize) {
            SIvyRecordS::at(record as usize).set_slot_kind(0xFF);
        }
        record += 0x20;
    }
}

/// Returns the largest slot timer scaled into an 60..550 range.
///
/// Starts from `0.0f`, takes the maximum of the `+0x08` float of every live
/// slot record, and when that maximum is non-zero returns
/// `60 + (550 * best) / 130` clamped to `550`.
///
/// # Original
/// - Ghidra: `FUN_80740F20` at `0x80740F20` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740f20_FUN_80740f20.c`
///
/// # Arguments
/// - `actor`: marker actor; four 16-byte slot records at `+0x394`.
///
/// # Returns
/// The scaled value, or `550.0f` when no slot is live.
///
/// # Side effects
/// None; the body only reads.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every constant was re-read from the REL image: `0x807CE08C` is
/// `0.0f`, `0x807CE094` is `60.0f`, `0x807CE098` is `550.0f` and `0x807CE09C`
/// is `130.0f`; the four guards and the clamp are literal. The role of the
/// curve is `// inferred:`.
pub unsafe fn da_tarzan_ivy_get_high_flt(actor: usize) -> f32 {
    let baseline = platform::read_f32(crate::platform::rel(0x807C_E08C));
    let cap = platform::read_f32(crate::platform::rel(0x807C_E098));
    let mut best = baseline;
    for slot in 0..4 {
        let base = actor + DaTarzanIvy::OFFSET_UNK_394 + slot * 0x10;
        if crate::game::layouts::RecDaTarzanIvyGetHighFltBase::at(base as usize).unk_0() != -1
            && SIvyPlayerSlotS::at(base as usize).active() != 0
            && best < SIvyPlayerSlotS::at(base as usize).score()
        {
            best = SIvyPlayerSlotS::at(base as usize).score();
        }
    }
    if baseline == best {
        return cap;
    }
    let scaled = platform::read_f32(crate::platform::rel(0x807C_E094)) + (cap * best) / platform::read_f32(crate::platform::rel(0x807C_E09C));
    if scaled <= cap {
        scaled
    } else {
        cap
    }
}

/// Copies the previous frame's timer into the current one.
///
/// # Original
/// - Ghidra: `FUN_80741280` at `0x80741280` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80741280_FUN_80741280.c`
///
/// # Arguments
/// - `actor`: marker actor; records `+0x514..+0x714`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14` into `+0x18` of each 0x20-byte record.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - one word copy at a literal stride.
pub unsafe fn tarzan_ivy_copy_previous_timer(actor: usize) {
    let mut record = actor + DaTarzanIvy::OFFSET_UNK_514;
    while record < actor + DaTarzanIvy::OFFSET_UNK_714 {
        crate::game::layouts::RecTarzanIvyCopyPreviousTimerRecord::at(record as usize).set_prev_value( crate::game::layouts::RecTarzanIvyCopyPreviousTimerRecord::at(record as usize).value());
        record += 0x20;
    }
}

/// Steps every live effect record's timer toward zero.
///
/// Player-slot records (`+0x1D` below 4) move by `2.0f` per frame without
/// crossing zero. Non-slot records fall by `2.0f`; when the timer passes zero
/// the record is copied to `+0x4D0` and deactivated.
///
/// # Original
/// - Ghidra: `FUN_807412A0` at `0x807412A0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807412a0_FUN_807412a0.c`
///
/// # Arguments
/// - `actor`: marker actor; records `+0x514..+0x714`, snapshot `+0x4D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14` of each live record; on expiry copies 18 bytes to `+0x4D0`
/// and clears `+0x1C`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two constants were re-read from the image (`0x807CE08C` is
/// `0.0f`, `0x807CE0C8` is `2.0f`), the three branches and the 18-byte copy
/// are literal.
pub unsafe fn tarzan_ivy_step_record_timers(actor: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_E08C)); // observed: 0.0f
    let step = platform::read_f32(crate::platform::rel(0x807C_E0C8)); // observed: 2.0f
    let mut record = actor + DaTarzanIvy::OFFSET_UNK_514;
    while record < actor + DaTarzanIvy::OFFSET_UNK_714 {
        if SIvyRecordS::at(record as usize).active() != 0 {
            let value = SIvyRecordS::at(record as usize).value();
            let next = if SIvyRecordS::at(record as usize).slot_kind() < 4 {
                if value >= zero {
                    if value - step < zero {
                        zero
                    } else {
                        value - step
                    }
                } else if value + step > zero {
                    zero
                } else {
                    value + step
                }
            } else {
                let falling = value - step;
                if falling < zero {
                    for word in 0..8 {
                        crate::game::layouts::RecTarzanIvyStepRecordTimersActor::at(actor as usize).set_unk_4d0(word,
                            crate::game::layouts::RecTarzanIvyStepRecordTimersRecord::at(record as usize).unk_0(word),
                        );
                    }
                    DaTarzanIvy::at(actor).set_unk_4e0(SIvyRecordS::at(record as usize).saved_word());
                    SIvyRecordS::at(record as usize).set_active(0);
                }
                falling
            };
            SIvyRecordS::at(record as usize).set_value(next);
        }
        record += 0x20;
    }
}

/// Retires effect records that another live record already covers.
///
/// For every active record whose slot index is at least 4 the body looks for a
/// second active record with `other +0x18 <= record +0x18` and
/// `record +0x14 <= other +0x14`; when one exists the record is queued and its
/// active byte is cleared after the scan.
///
/// # Original
/// - Ghidra: `FUN_80741380` at `0x80741380` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80741380_FUN_80741380.c`
///
/// # Arguments
/// - `actor`: marker actor; records `+0x514..+0x714`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x1C` of every queued record.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the predicates and the queue are literal; the C stores the queue in
/// an 18-word stack array and unrolls the final clearing loop eight stores at a
/// time, which is reproduced here as one store per queued record because the
/// observable effect is identical.
pub unsafe fn tarzan_ivy_retire_covered_records(actor: usize) {
    // observed: the C reserves 18 words but one record can be queued only once,
    // so at most 16 entries are ever used.
    let mut collected = [0usize; 16];
    let mut count = 0usize;
    let mut record = actor + DaTarzanIvy::OFFSET_UNK_514;
    loop {
        if SIvyRecordS::at(record as usize).active() != 0 && SIvyRecordS::at(record as usize).slot_kind() >= 4 {
            let mut other = actor + DaTarzanIvy::OFFSET_UNK_514;
            loop {
                if other != record
                    && SIvyRecordS::at(other as usize).active() != 0
                    && SIvyRecordS::at(other as usize).prev_value() <= SIvyRecordS::at(record as usize).prev_value()
                    && SIvyRecordS::at(record as usize).value() <= SIvyRecordS::at(other as usize).value()
                {
                    collected[count] = record;
                    count += 1;
                    break;
                }
                other += 0x20;
                if other >= actor + DaTarzanIvy::OFFSET_UNK_714 {
                    break;
                }
            }
        }
        record += 0x20;
        if record >= actor + DaTarzanIvy::OFFSET_UNK_714 {
            break;
        }
    }
    for index in 0..count {
        crate::game::layouts::RecTarzanIvyRetireCoveredRecordsIndex::at(collected[index] as usize).set_unk_1c( 0);
    }
}

/// Mirrors the first effect record's halfword into the four slot words.
///
/// # Original
/// - Ghidra: `FUN_80741910` at `0x80741910` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80741910_FUN_80741910.c`
///
/// # Arguments
/// - `actor`: marker actor; slot records `+0x394` (16-byte stride), destination
///   words `+0x4C4..+0x4CA`, source halfword `+0x514`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears or writes one halfword per slot; the written one is `+0x514`.
///
/// # Safety
/// `actor` must be live and each live slot index must be 0..3.
///
/// # Confidence
/// high - the four identical blocks are literal.
pub unsafe fn da_tarzan_ivy_fun_808_aef90(actor: usize) {
    let source = DaTarzanIvy::at(actor).unk_514();
    for slot in 0..4 {
        let base = actor + DaTarzanIvy::OFFSET_UNK_394 + slot * 0x10;
        if SIvyPlayerSlotS::at(base as usize).active() == 0 {
            crate::game::layouts::RecDaTarzanIvyFun808Aef90Actor::at(actor as usize).set_unk_4c4(slot, 0);
        } else {
            let index = crate::game::layouts::RecDaTarzanIvyFun808Aef90Base::at(base as usize).unk_0() as usize;
            crate::game::layouts::RecDaTarzanIvyFun808Aef90Actor::at(actor as usize).set_unk_4c4(index, source);
        }
    }
}

/// Advances the first active point-token effect record of the marker actor.
///
/// The body walks the 16 `0x20`-byte records at `+0x514` and returns from inside
/// the first active one. It steps the smoothed limit `+0x3D4`, selects the
/// oscillator band from the record offset, walks the four per-player slots
/// `+0x394 + j*0x10` against the pad flags in `[0x80429F50][4*(j+1)]+0x14`,
/// runs the integer oscillator `0x800DF890` and plays `0x12A`/`0x12E` when the
/// oscillator crosses zero.
///
/// # Original
/// - Ghidra: `FUN_80741510` at `0x80741510` (1,016 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80741510_FUN_80741510.c`
///
/// # Arguments
/// * `this` - marker actor: records `+0x514..+0x714`, slots `+0x394..+0x3DC`,
///   scratch `+0x3D4..+0x3E8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites six record fields, the smoothed limit, `+0x3E4`/`+0x3E8` and
/// submits one point sound.
///
/// # Safety
/// `this` must be live and `[0x80429F50]` must hold the four player objects.
///
/// # Confidence
/// medium - all six record fields, both input arms and both sound ids are
/// literal; `0x800DF890`, `0x80198FC0`, `0x802DE514` and `0x8015F470` stay
/// address-named. The spec's `(f32)y` multiplier is the constant `10.0` in the
/// shipped words (`li r5,10` at `0x80741674`).
pub unsafe fn tarzan_ivy_advance_point_token(this: usize) {
    let tarzan_ivy = DaTarzanIvy::at(this);
    let players = platform::read_u32(0x8042_9F50) as usize;

    // observed: the loop stops at the first active record, or at +0x714.
    let mut record = this + DaTarzanIvy::OFFSET_UNK_514;
    loop {
        if SIvyRecordS::at(record as usize).active() != 0 {
            break;
        }
        record += 0x20;
        if record >= this + DaTarzanIvy::OFFSET_UNK_714 {
            return;
        }
    }

    // observed: the smoothed limit, with 1.0 while it has not reached the target.
    let target = call_u32_f64(crate::platform::rel(0x8074_0F20), this as u32);
    let step = if tarzan_ivy.unk_3d4() as f64 <= target {
        platform::read_f32(crate::platform::rel(0x807C_E090)) // observed: 1.0
    } else {
        platform::read_f32(crate::platform::rel(0x807C_E0CC)) // observed: 0.3
    };
    call_f64x2_u32(0x8015_F470, target, step as f64, (this + DaTarzanIvy::OFFSET_UNK_3D4) as u32);

    // observed: divisor 0x200 and the integer limit word.
    SIvyRecordS::at(record as usize).set_speed_base(0x200);
    let limit = tarzan_ivy.unk_3d4() as i32 as u16;
    SIvyRecordS::at(record as usize).set_limit(limit);

    // observed: band selection - selector 0 keeps the wide band.
    if tarzan_ivy.unk_3d8() == 0 {
        tarzan_ivy.set_unk_3e0(platform::read_f32(crate::platform::rel(0x807C_E0D4))); // 2.5
        SIvyRecordS::at(record as usize).set_unk_a(8);
        SIvyRecordS::at(record as usize).set_unk_c(0x20);
    } else {
        let offset = SIvyRecordS::at(record).unk_0() as i16;
        let narrow = (offset as u16) <= 0x10
            || (offset as u16).wrapping_add(0x10) <= 0xF;
        if narrow {
            tarzan_ivy.set_unk_3e0(platform::read_f32(crate::platform::rel(0x807C_E08C))); // 0.0
            SIvyRecordS::at(record as usize).set_unk_a(0);
            SIvyRecordS::at(record as usize).set_unk_c(0);
        } else {
            tarzan_ivy.set_unk_3e0(platform::read_f32(crate::platform::rel(0x807C_E0D0))); // 1.5
        }
    }
    // observed: the band word is the truncated float, written after the arms.
    SIvyRecordS::at(record as usize).set_step_out(tarzan_ivy.unk_3e0() as i32 as u16);

    // observed: four player slots; `r30` advances by four per iteration.
    let speed_scale = platform::read_f32(crate::platform::rel(0x807C_E0D8)); // observed: 135.0
    for slot in 0..4usize {
        let base = this + DaTarzanIvy::OFFSET_UNK_394 + slot * 0x10;
        if crate::game::layouts::RecTarzanIvyAdvancePointTokenBase::at(base as usize).unk_0() == -1 || SIvyPlayerSlotS::at(base as usize).active() == 0 {
            continue;
        }
        let player = platform::read_u32(players + 4 * (slot + 1)) as usize;
        let flags = DAcPyStageFieldsS::at(player).unk_14();
        let speed = SIvyPlayerSlotS::at(base as usize).score();
        let x = SIvyRecordS::at(record).unk_0() as i16;
        let y = SIvyRecordS::at(record as usize).offset_y() as i16;
        if flags & 8 != 0 {
            // observed: bit 3 - push the oscillator down while `y >= 0`.
            if x > 0 {
                SIvyRecordS::at(record as usize).set_step_out(4);
            } else if y >= 0 {
                let delta = (speed / speed_scale) * -10.0;
                let shifted = x.wrapping_add(delta as i32 as i16);
                SIvyRecordS::at(record).set_unk_0(shifted as u16);
            }
        } else if flags & 4 != 0 {
            // observed: bit 2 - push it up while `y <= 0`.
            if x < 0 {
                SIvyRecordS::at(record as usize).set_step_out(4);
            } else if y <= 0 {
                let delta = (speed / speed_scale) * 10.0;
                let shifted = x.wrapping_add(delta as i32 as i16);
                SIvyRecordS::at(record).set_unk_0(shifted as u16);
            }
        }
    }

    // observed: the band is zeroed when the direction pair agrees on the sign.
    let x = SIvyRecordS::at(record).unk_0() as i16;
    let y = SIvyRecordS::at(record as usize).offset_y() as i16;
    if y < 0 {
        if x >= 0 {
            SIvyRecordS::at(record as usize).set_step_out(0);
        }
    } else if x <= 0 {
        SIvyRecordS::at(record as usize).set_step_out(0);
    }

    // unknown: 0x800DF890 is the integer oscillator; it rewrites +0x00/+0x02/
    // +0x10 from the divisor, band, limit, range and wrap fields.
    let hit = abi_call1!(0x800D_F890, record) as u16 as i16;

    let previous = tarzan_ivy.unk_3e4();
    tarzan_ivy.set_unk_3e8(previous);
    let offset = SIvyRecordS::at(record).unk_0() as i16;
    tarzan_ivy.set_unk_3e4(offset as i32);
    let crossed = (previous > 0 && offset <= 0) || (previous < 0 && offset >= 0);

    // observed: `divw` runs unconditionally before the crossover test; the
    // divisor is the record's `0x200` field. The volume call at `0x802D_E514`
    // sits after the test, so it only runs when a crossing was detected.
    let divisor = SIvyRecordS::at(record as usize).speed_base() as i16;
    // `divw` by zero gives -1 for a negative dividend, 0 otherwise (no trap).
    let negated = (hit as i32).wrapping_neg();
    let quotient = negated
        .checked_div(divisor as i32)
        .unwrap_or(if negated < 0 { -1 } else { 0 });

    if crossed {
        let volume = abi_call1!(0x802D_E514, quotient as u32) as u16 as i16;
        let id = if FBase::at(this).params() & 1 == 0 {
            0x12Au32
        } else {
            0x12Eu32
        };
        let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr(), this + DBaseActor::OFFSET_POS);
        abi_call5!(
            0x8019_8FC0,
            platform::read_u32(0x8042_9D60),
            id,
            position.as_ptr(),
            volume as i32 as u32,
            0u32
        );
    }
}

/// Advances the four-player result tally and the shared counter wheel.
///
/// Phase 1 claims one of the sixteen `+0x514` popup slots for each of the four
/// `+0x4E4` request rows whose kind byte is `0..3` and differs from its previous
/// kind. Phase 2 walks the four `+0x394` player records, skips empty, absent or
/// suppressed ones and any record whose score is beaten by another live record,
/// then advances the `s16` wheel angle at `+0x514` by a rate-dependent step.
///
/// # Original
/// - Ghidra: `FUN_80741010` at `0x80741010` (612 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80741010_FUN_80741010.c`
///
/// # Arguments
/// * `this` - the result page; requests `+0x4E4`, slots `+0x514` (also the
///   shared wheel angle), players `+0x394`, wheel latches `+0x3D8`/`+0x3D9`.
///
/// # Returns
/// Nothing; the body is a pure leaf.
///
/// # Safety
/// `this` must be live and `+0x514` writable as both the slot base and the
/// `s16` angle.
///
/// # Confidence
/// high - both phases, all four blocked comparisons and the three rate arms are
/// literal; `0x807CE0A0` is loaded with `lfd` and is the double `64.0`
/// (`|angle| <= 64.0`), not the `3.25f` in its first word.
pub unsafe fn da_tarzan_ivy_fun_808_ae690(this: usize) {
    let tarzan_ivy = DaTarzanIvy::at(this);
    let zero = platform::read_f32(crate::platform::rel(0x807C_E08C)); // 0.0

    // Phase 1: claim a popup slot per changed request row.
    for i in 0..4usize {
        let request = this + DaTarzanIvy::OFFSET_UNK_4E4 + i * 0x0C;
        let kind = SIvyRequestS::at(request as usize).kind();
        if (kind as u32) < 4 && kind != SIvyRequestS::at(request as usize).prev_kind() {
            for j in 0..16usize {
                let slot = this + DaTarzanIvy::OFFSET_UNK_514 + j * 0x20;
                if SIvyRecordS::at(slot as usize).active() == 0 {
                    SIvyRecordS::at(slot as usize).set_active(1);
                    SIvyRecordS::at(slot as usize).set_slot_kind(kind);
                    SIvyRecordS::at(slot as usize).set_value(zero);
                    SIvyRecordS::at(slot as usize).set_prev_value(zero);
                    break;
                }
            }
        }
    }

    let upper = platform::read_f32(crate::platform::rel(0x807C_E0A8)); // 0.1
    let lower = platform::read_f32(crate::platform::rel(0x807C_E0AC)); // -0.1
    let divisor = platform::read_f32(crate::platform::rel(0x807C_E0B0)); // 100.0
    let gain = platform::read_f32(crate::platform::rel(0x807C_E0B4)); // 160.0
    let clamp = platform::read_f32(crate::platform::rel(0x807C_E0B8)); // 480.0

    // Phase 2: advance the wheel once per live, leading player record.
    for k in 0..4usize {
        let record = this + k * 0x10;
        let id = SIvyPlayerSlotS::at(record as usize).unk_394();
        if id == -1
            || SIvyPlayerSlotS::at(record as usize).unk_398() == 0
            || SIvyPlayerSlotS::at(record as usize).unk_399() != 0
        {
            continue;
        }

        let score = SIvyPlayerSlotS::at(record as usize).unk_39c();
        let mut blocked = false;
        for j in 0..4usize {
            if j == k {
                continue;
            }
            let other = this + j * 0x10;
            let other_id = SIvyPlayerSlotS::at(other as usize).unk_394();
            if other_id != -1
                && other_id != id
                && score < SIvyPlayerSlotS::at(other as usize).unk_39c()
            {
                blocked = true;
            }
        }
        if blocked {
            continue;
        }

        if tarzan_ivy.unk_3d8() != 0 && tarzan_ivy.unk_3d9() == 0 {
            let angle = tarzan_ivy.unk_514() as i16 as f64;
            if angle.abs() <= 64.0 {
                tarzan_ivy.set_unk_3dc(4);
            }
        }

        let rate = SIvyPlayerSlotS::at(record as usize).unk_3a0();
        let delta: i32;
        if rate < 0.0 || upper < rate {
            if rate >= 0.0 || rate < lower {
                let mut step = rate * (score / divisor) * gain;
                if clamp < step {
                    step = clamp;
                }
                delta = step as i32;
            } else {
                delta = -16;
            }
        } else {
            delta = 16;
        }
        let angle = tarzan_ivy.unk_514() as i16;
        tarzan_ivy.set_unk_514((angle as i32 + delta) as u16);
    }
}

/// Harvests the current enemy records into the four marker slots.
///
/// Every slot record (`+0x394`, four of them, stride `0x10`) keeps one frame of
/// history: its `+0x04` byte shifts into `+0x05`, `+0x04` is cleared and both
/// floats are zeroed. The same shift runs once for the `+0x3D8` "any slot live"
/// byte into `+0x3D9`. Then every node of the intrusive list at `+0x4A0` whose
/// object is alive (`+0x38C == 1`) and whose type virtual (`+0x60` vtable slot
/// `+0x6C`) returns an index `0..3` refreshes that slot: the `0xC`-byte output
/// record passed by the caller gets the id, the list node's `+0x24` float and
/// the `0x800D2270` halfword, and the object's slot record becomes live with the
/// node's `+0x1C`/`+0x24` floats.
///
/// # Original
/// - Ghidra: `FUN_80740c90` at `0x80740C90` (388 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740c90_FUN_80740c90.c`
///
/// # Arguments
/// * `this` - the wave-64 marker actor; slot records `+0x394` (stride `0x10`),
///   live byte `+0x3D8`, history byte `+0x3D9`, list head `+0x4A0`.
/// * `records` - the caller's four `0xC`-byte output records: float `+0x00`,
///   float `+0x04`, halfword `+0x08`, index byte `+0x0A`.
///
/// # Returns
/// Nothing. The export's `void` is the `_savegpr` artefact; `r3`/`r4` survive.
///
/// # Side effects
/// Shifts four slot records plus the `+0x3D8` latch, then rewrites the matching
/// output record and slot record for every live list node.
///
/// # Safety
/// `this` must be live, `records` must cover four entries, and each list node's
/// `+0x04` object must expose the `+0x60` vtable with a `+0x6C` entry.
///
/// # Confidence
/// high - the four `+0x394` blocks, the `0x807CE08C` (= `0.0f`) stores, the
/// `0x3C`/`0x10` strides, the `0xFFFFFEFF` mask and the `0x4A0` list walk are
/// literal; the `+0x60` vtable slot `+0x6C` is the same type virtual that
/// [`dismount_rider_806a3960`]'s neighbours read as the character/type byte.
pub unsafe fn da_tarzan_ivy_execute_plr_info(this: usize, records: usize) {
    let tarzan_ivy = DaTarzanIvy::at(this);
    // observed: 0x807CE08C is 0.0f.
    let zero = platform::read_f32(crate::platform::rel(0x807C_E08C));

    tarzan_ivy.set_unk_3d9(tarzan_ivy.unk_3d8());
    tarzan_ivy.set_unk_3d8(0);

    for slot in 0..4usize {
        let base = this + DaTarzanIvy::OFFSET_UNK_394 + slot * 0x10;
        if SIvyPlayerSlotS::at(base).unk_0() != 0xFFFF_FFFF {
            SIvyPlayerSlotS::at(base as usize).set_prev_active(SIvyPlayerSlotS::at(base as usize).active());
            SIvyPlayerSlotS::at(base as usize).set_active(0);
            SIvyPlayerSlotS::at(base as usize).set_score(zero);
            SIvyPlayerSlotS::at(base as usize).set_rate(zero);
        }
    }

    let mut node = tarzan_ivy.unk_4a0() as usize;
    while node != 0 {
        let object = SIvyNodeS::at(node as usize).actor() as usize;
        if object != 0 && DActor::at(object as usize).kind() == 1 {
            let index = platform::read_u8(actor_method0(object, 0x6C) as usize) as i8;
            if (index as u32) < 4 {
                let out = records + index as usize * 0xC;
                PlrInfo2S::at(out).set_unk_0(zero);
                PlrInfo2S::at(out as usize).set_value(SIvyNodeS::at(node as usize).rate());
                // unknown: 0x800D2270 returns a halfword id for the list node.
                PlrInfo2S::at(out as usize).set_angle(abi_call1!(0x800D_2270, node) as u16);
                PlrInfo2S::at(out as usize).set_index(index as u8);

                let slot = this + index as usize * 0x10;
                SIvyPlayerSlotS::at(slot as usize).set_unk_398(1);
                SIvyPlayerSlotS::at(slot as usize).set_unk_39c(SIvyNodeS::at(node as usize).score());
                SIvyPlayerSlotS::at(slot as usize).set_unk_3a0(SIvyNodeS::at(node as usize).rate());
                tarzan_ivy.set_unk_3d8(1);
            }
        }
        node = SIvyNodeS::at(node as usize).next() as usize;
    }
}

/// [`rotate_tsuta_node_8073f810`] specialised for the second `nodeNN` table.
///
/// Identical body: the same `0x8023B300`/`+0x8` resolution, the same
/// sixteen-name scan (now `0x807CDFF0`), the same `sth` delta and the same
/// `0x801C0500` copy pair, but the halfword table sits at `blob + 0x7E0`.
///
/// # Original
/// - Ghidra: `FUN_80740a60` at `0x80740A60` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80740a60_FUN_80740a60.c`
///
/// # Arguments
/// * `this` - holder whose `+0x4` word points at the halfword table block.
/// * `_unused` - `r4` in the export; never read.
/// * `out` - word holding the transform that receives the angle delta.
/// * `key` - resource handle forwarded to `0x8023B300`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same copy-out/copy-back of the `0x50`-byte transform as [`rotate_tsuta_node_8073f810`].
///
/// # Safety
/// `this + 4` must point at a block with a sixteen-halfword table at `+0x7E0`;
/// `out` must be a live transform word.
///
/// # Confidence
/// high - the body matches [`rotate_tsuta_node_8073f810`] opcode for opcode; only the table
/// base `0x807CDFF0` and the `+0x7E0` displacement differ, and both are read
/// out of the raw words.
pub unsafe fn da_tarzan_ivy_node_callback_timing_b(this: usize, _unused: u32, out: *mut u32, key: u32) {
    let base = FBase::at(this).params() as usize;
    let resolved = abi_call1!(0x8023_B300, key) as usize;
    let offset = SResDictNodeS::at(resolved as usize).name_offset();

    let mut previous = 0i16;
    let mut matched = None;
    for index in 0..16usize {
        let entry = crate::game::layouts::RecDaTarzanIvyNodeCallbackTimingBBase::at(base as usize).unk_7e0(index) as i16;
        let name = if offset == 0 {
            0
        } else {
            resolved + offset as usize
        };
        let wanted = crate::game::layouts::RecDaTarzanIvyNodeCallbackTimingBBlock::at(crate::platform::rel(0x807C_DFF0)).unk_0(index) as usize;
        if abi_call2!(0x802E_1AB4, name as u32, wanted as u32) == 0 {
            matched = Some(entry.wrapping_sub(previous));
            break;
        }
        previous = entry;
    }

    if let Some(delta) = matched {
        let mut transform = crate::platform::GuestLocal::new( [0u32; 20]); // observed: 0x50-byte stack transform
        let target = platform::read_u32(out as usize);
        abi_call2!(0x801C_0500, target, transform.as_mut_ptr() as u32);
        let mut angle = crate::platform::GuestLocal::new( delta);
        abi_call2!(
            0x8016_EEF0,
            transform.as_mut_ptr() as u32,
            (angle.as_mut_ptr() as *mut i16) as u32
        );
        abi_call2!(0x801C_0500, transform.as_mut_ptr() as u32, target);
    }
}


/// Runs one frame of the marker actor's effect pipeline.
///
/// # Original
/// - Ghidra: `FUN_807419C0` at `0x807419C0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807419c0_FUN_807419c0.c`
///
/// # Arguments
/// - `actor`: marker actor advanced by one frame.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the stale-slot prune, the record resets, the collect step and writes
/// the new `+0x881` count.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call order and the count store are literal, but two callees
/// (`0x80741010`, `0x80741510`) are not reconstructed this pass and stay
/// address-only calls with `// unknown:` notes.
pub unsafe fn tarzan_ivy_run_effect_pipeline(actor: usize) {
    tarzan_ivy_drop_stale_records(actor);
    // unknown: 0x80741010 records the live slots into the 0x514 records.
    abi_call1!(crate::platform::rel(0x8074_1010), actor);
    tarzan_ivy_copy_previous_timer(actor);
    tarzan_ivy_step_record_timers(actor);
    tarzan_ivy_retire_covered_records(actor);
    let count = tarzan_ivy_collect_active_records(actor, actor + DaTarzanIvy::OFFSET_UNK_714);
    DaTarzanIvy::at(actor).set_unk_881(count as u8);
    // unknown: 0x80741510 is the per-frame record driver paired with +0x881.
    abi_call1!(crate::platform::rel(0x8074_1510), actor);
    da_tarzan_ivy_fun_808_aef90(actor);
}

/// Collects the active `+0x514` records into a pointer array.
///
/// # Original
/// - Ghidra: `FUN_80741A30` at `0x80741A30` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80741a30_FUN_80741a30.c`
///
/// # Arguments
/// - `actor`: marker actor; records `+0x514..+0x714`.
/// - `out`: 16-word array receiving the record addresses.
///
/// # Returns
/// The number of collected records.
///
/// # Side effects
/// Writes up to 16 words at `out`.
///
/// # Safety
/// `out` must have room for one word per record (16).
///
/// # Confidence
/// high - the body is the same collect loop as [`collect_active_tsuta_records_80740250`] with the
/// `+0x514` base.
pub unsafe fn tarzan_ivy_collect_active_records(actor: usize, out: usize) -> usize {
    let mut count = 0usize;
    let mut record = actor + DaTarzanIvy::OFFSET_UNK_514;
    while record < actor + DaTarzanIvy::OFFSET_UNK_714 {
        if SIvyRecordS::at(record as usize).active() != 0 {
            crate::game::layouts::RecTarzanIvyCollectActiveRecordsOut::at(out as usize).set_unk_0(count, record as u32);
            count += 1;
        }
        record += 0x20;
    }
    count
}

/// Writes the actor's world transform from its position and three angles.
///
/// # Original
/// - Ghidra: `FUN_80742010` at `0x80742010` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742010_FUN_80742010.c`
///
/// # Arguments
/// - `actor`: marker actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, scale `+0xDC`, model/sub-object `+0x450`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix at `+0x7C` and copies it into `+0x450`.
///
/// # Safety
/// `actor` must be live and its sub-objects constructed.
///
/// # Confidence
/// high - the position/angle reads, the four matrix calls and the two copies
/// are literal; `0x80064AF0` is the same angle normaliser used by
/// [`waki_wood_box_place_model_8074e7d0`]. The call order here is Y, X, Z and is preserved.
pub unsafe fn tarzan_ivy_write_world_transform(actor: usize) {
    let base_actor = DBaseActor::at(actor);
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

    // unknown: 0x80064AF0 normalises a position/angle pair; the third argument
    // is the literal 1 in the export.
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
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaTarzanIvy::OFFSET_UNK_450, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaTarzanIvy::OFFSET_UNK_450, actor + DBaseActor::OFFSET_SCALE);
}

/// Advances the marker actor's 16-slot angle tape and its 64-entry history
/// ring.
///
/// The body walks the `+0x714` record-pointer array (count at `+0x881`). Each
/// record's `+2` is a target `s16` and its `+0x14` a due time; while the running
/// tape clock has reached the due time it steps the next `+0x7E0` slot toward
/// the target with `0x8015F4F0`, up to sixteen slots per call. It then appends
/// the last value to the ring at `+0x800` and replays older ring entries into
/// the remaining slots.
///
/// # Original
/// - Ghidra: `FUN_80741a70` at `0x80741A70` (552 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80741a70_FUN_80741a70.c`
///
/// # Arguments
/// * `this` - marker actor; current angle `+0x4D2`, record pointers `+0x714`
///   (count `+0x881`), 16-slot tape `+0x7E0`, ring index `+0x880` and the
///   64-halfword ring `+0x800`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps up to sixteen tape slots (0x200 per step), advances the ring index,
/// stores the current value and copies the remaining slots out of the ring.
///
/// # Safety
/// `this` must be live with the record array and the tape initialised; every
/// record pointer must be readable at `+2` and `+0x14`.
///
/// # Confidence
/// high - the loop bounds, the two floats, the ring mask and both strides are
/// literal, and the only `psq` words in the body are the `f29`/`f30`/`f31`
/// save bracket.
pub unsafe fn tarzan_ivy_advance_angle_tape(this: usize) {
    let tarzan_ivy = DaTarzanIvy::at(this);
    // observed: 0x807CE08C is 0.0f (the tape clock) and 0x807CE0DC is 8.0f.
    let mut current = tarzan_ivy.unk_4d2() as i16;
    let mut clock = 0.0f32;
    let step = 8.0f32;
    let mut emitted = 0usize;

    let records = tarzan_ivy.unk_881() as usize;
    for index in 0..records {
        let record = crate::game::layouts::RecTarzanIvyAdvanceAngleTapeThis::at(this as usize).unk_714(index) as usize;
        let target = SIvyRecordS::at(record as usize).offset_y() as i16;
        let due = SIvyRecordS::at(record as usize).value();
        while due >= clock && emitted != 16 {
            let mut value = crate::platform::GuestLocal::new( crate::game::layouts::RecTarzanIvyAdvanceAngleTapeThis::at(this as usize).unk_7e0(emitted) as i16);
            // unknown: 0x8015F4F0 steps an `s16` angle toward a target by 0x200.
            abi_call3!(
                0x8015_F4F0,
                ((value.as_mut_ptr() as *mut i16)) as u32,
                (target as i32) as u32,
                0x200
            );
            clock += step;
            crate::game::layouts::RecTarzanIvyAdvanceAngleTapeThis::at(this as usize).set_unk_7e0(emitted, *value as u16);
            current = *value;
            emitted += 1;
        }
    }

    let next = tarzan_ivy.unk_880().wrapping_add(1);
    tarzan_ivy.set_unk_880(next);
    let ring = (next & 0x3F) as usize;
    crate::game::layouts::RecTarzanIvyAdvanceAngleTapeThis::at(this as usize).set_unk_800(ring, current as u16);

    if emitted < 16 {
        let remaining = 16 - emitted;
        let mut dst = this + DaTarzanIvy::OFFSET_UNK_7E0 + emitted * 2;
        // observed: as shipped the source index moves two halfwords per step
        // while the destination advances one, so the replay reverses the tape.
        let mut source = ring.wrapping_sub(1);
        for _ in 0..(remaining >> 3) {
            for _ in 0..8 {
                source = source.wrapping_sub(2) & 0x3F;
                platform::write_u16(dst, crate::game::layouts::RecTarzanIvyAdvanceAngleTapeThis::at(this as usize).unk_800(source));
                dst += 2;
            }
        }
        let mut rest = remaining & 7;
        while rest != 0 {
            source = source.wrapping_sub(2) & 0x3F;
            platform::write_u16(dst, crate::game::layouts::RecTarzanIvyAdvanceAngleTapeThis::at(this as usize).unk_800(source));
            dst += 2;
            rest -= 1;
        }
    }
}

/// Tail-branches to [`tarzan_ivy_advance_angle_tape`].
///
/// # Original
/// - Ghidra: `FUN_80741ca0` at `0x80741CA0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80741ca0_thunk_FUN_80741a70.c`
///
/// # Arguments
/// * `this` - forwarded unchanged in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the body is the single tail branch `b 0x80741A70`.
pub unsafe fn tarzan_ivy_advance_angle_tape_thunk_80741ca0(this: usize) {
    tarzan_ivy_advance_angle_tape(this)
}
