//! `daEnKuribo_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Advances the actor's heading and runs the base frame steps.
///
/// # Original
/// - Ghidra: `FUN_80ab3ae0` at `0x80AB3AE0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3ae0_FUN_80ab3ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x878`-byte actor.
///
/// # Side effects
/// Adds `0x800` (45 degrees) to `+0x100`, runs `0x8006CDE0` and `0x800955F0`,
/// and calls [`fn_80ab4510`] when the global mode word at `0x80429CA0` is `1`.
///
/// # Safety
/// `this` must be live and its physics object at `+0x1EC` initialised.
///
/// # Confidence
/// high - the angle add, both base calls and the global test are literal.
pub unsafe fn fn_80ab3ae0(this: usize) {
    let heading = ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16).wrapping_add(0x800);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((heading as u16) as i16);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    if platform::read_u32(EN81_DAT_80429CA0) == 1 {
        fn_80ab4510(this);
    }
}

/// First variant binder: builds the two-entry speed table and binds `walk`.
///
/// # Original
/// - Ghidra: `FUN_80ab3b40` at `0x80AB3B40` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3b40_FUN_80ab3b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; spawn flags are at `+0x4`.
///
/// # Side effects
/// Lazily fills the four-word table at `0x80B75308` (`0.5`, `3.0`, `-0.5`,
/// `3.0`), looks up the clip `walk` on the model at `+0x540`, attaches it to
/// `+0x584`, blends `2.0` and `4.0`, then selects the speed pair from bits
/// `21..24` of the spawn flags and seeds the heading table.
///
/// # Safety
/// `this` and its model holder must be valid; the lookup and attach helpers
/// expect a live animation node.
///
/// # Confidence
/// medium - every call, offset and table value is literal; the `&DAT_80b75308
/// + (flags >> 21 & 0x78)` index means the export addresses a sixteen-entry
/// table while only the first two entries are ever written, which is recorded
/// rather than "fixed".
pub unsafe fn fn_80ab3b40(this: usize) {
    if platform::read_u8(crate::platform::rel(EN86_DAT_80B75300)) == 0 {
        write_f32(crate::platform::rel(EN86_TABLE_80B75308), read_f32(crate::platform::rel(EN86_FLOAT_80B2FC00)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75308) + 4, read_f32(crate::platform::rel(EN86_FLOAT_80B2FC04)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75308) + 8, read_f32(crate::platform::rel(EN86_FLOAT_80B2FC08)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75308) + 12, read_f32(crate::platform::rel(EN86_FLOAT_80B2FC04)));
        platform::write_u8(crate::platform::rel(EN86_DAT_80B75300), 1);
    }
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN86_STR_80B5513C) as u32);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        record.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FBF8)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FC0C)) as f64,
        (this + 0x584) as u32,
    );
    let zero = read_f32(crate::platform::rel(EN86_FLOAT_80B2FBDC));
    let index = (platform::read_u32(this + 4) >> 0x15 & 0x78) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    let speed_x = read_f32(crate::platform::rel(EN86_TABLE_80B75308) + index);
    let speed_y = platform::read_u32(crate::platform::rel(EN86_TABLE_80B75308) + index + 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed_x);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(speed_y));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed_x);
    crate::game::layouts::DActor::at(this as usize).set_facing((speed_x < zero) as u8);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    let side = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(EN86_DAT_8042C1A4 + side as usize * 2)) as i16);
}

/// Second variant binder: the eight-word speed table variant.
///
/// # Original
/// - Ghidra: `FUN_80ab3c90` at `0x80AB3C90` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3c90_FUN_80ab3c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Lazily fills the eight-word table at `0x80B75320`, binds `walk`, blends
/// `2.0` and `4.0`, selects the speed pair from the same spawn bits, sets
/// `+0x871`, seeds the heading, resets the `+0x148` animation record and sets
/// the `+0x360` state to `1`.
///
/// # Safety
/// `this` and its model holder must be valid.
///
/// # Confidence
/// medium - as [`fn_80ab3b40`]: the literal stores and calls are exact, the
/// table's nominal sixteen-entry indexing is recorded, not corrected.
pub unsafe fn fn_80ab3c90(this: usize) {
    if platform::read_u8(crate::platform::rel(EN86_DAT_80B75318)) == 0 {
        write_f32(crate::platform::rel(EN86_TABLE_80B75320), read_f32(crate::platform::rel(EN86_FLOAT_80B2FC00)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75320) + 4, read_f32(crate::platform::rel(EN86_FLOAT_80B2FC10)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75320) + 8, read_f32(crate::platform::rel(EN86_FLOAT_80B2FC08)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75320) + 12, read_f32(crate::platform::rel(EN86_FLOAT_80B2FC10)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75320) + 16, read_f32(crate::platform::rel(EN86_FLOAT_80B2FBD8)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75320) + 20, read_f32(crate::platform::rel(EN86_FLOAT_80B2FC0C)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75320) + 24, read_f32(crate::platform::rel(EN86_FLOAT_80B2FC14)));
        write_f32(crate::platform::rel(EN86_TABLE_80B75320) + 28, read_f32(crate::platform::rel(EN86_FLOAT_80B2FC0C)));
        platform::write_u8(crate::platform::rel(EN86_DAT_80B75318), 1);
    }
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN86_STR_80B5513C) as u32);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        record.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FBF8)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FC0C)) as f64,
        (this + 0x584) as u32,
    );
    let zero = read_f32(crate::platform::rel(EN86_FLOAT_80B2FBDC));
    let index = (platform::read_u32(this + 4) >> 0x15 & 0x78) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    let speed_x = read_f32(crate::platform::rel(EN86_TABLE_80B75320) + index);
    let speed_y = platform::read_u32(crate::platform::rel(EN86_TABLE_80B75320) + index + 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed_x);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(speed_y));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed_x);
    crate::game::layouts::DActor::at(this as usize).set_facing((speed_x < zero) as u8);
    platform::write_u8(this + 0x871, 1);
    let side = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(EN86_DAT_8042C1A4 + side as usize * 2)) as i16);
    call1(FN_8008C380, (this + 0x148) as u32);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Runs the actor's four-state fall-and-bounce machine.
///
/// # Original
/// - Ghidra: `FUN_80ab3e00` at `0x80AB3E00` (504 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab3e00_FUN_80ab3e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x878`-byte actor (`+0x360` state, `+0xEC` vertical speed).
///
/// # Side effects
/// Runs the holder slot `+0x1C`, the three base steps, the two `+0x1EC`
/// contact responders (each of which may mirror a speed component), then one
/// state step. State `1` damps the fall by `-0.75`; state `2` zeroes the
/// vertical speed and derives `+0x11C` from `|X speed| / 10.0`; state `3`
/// swaps the side byte once `+0x500` expires; state `4` turns the heading back
/// to the side table and dispatches `0x803534EC` on arrival.
///
/// # Safety
/// `this`, its holder at `+0x544` and its physics object at `+0x1EC` must be
/// live.
///
/// # Confidence
/// medium - every branch, constant and call is literal; the state numbering
/// and the `+0x11C` role are inferred from this body alone.
pub unsafe fn fn_80ab3e00(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    let slot = platform::read_u32(vtable + 0x1C) as usize;
    call1(slot, holder as u32);
    call1(FN_8006CD90, this as u32);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    if call2(FN_8006EF40, (this + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    }
    if call2(FN_8006FA40, (this + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
    let zero = read_f32(crate::platform::rel(EN86_FLOAT_80B2FBDC));
    let state = crate::game::layouts::DActor::at(this as usize).action_state() as i32;
    if state == 1 {
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < zero {
            call1(FN_8008C330, (this + 0x148) as u32);
            platform::write_u8(this + 0x871, 0);
            if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN86_FLOAT_80B2FC18)) * crate::game::layouts::DBaseActor::at(this as usize).speed().y());
            }
        }
    } else if state == 2 {
        if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
            crate::game::layouts::DEn::at(this as usize).set_timer_0(10);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(zero);
            crate::game::layouts::DActor::at(this as usize).set_action_state(3);
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(crate::game::layouts::DBaseActor::at(this as usize).speed().x().abs() / read_f32(crate::platform::rel(EN86_FLOAT_80B2FC1C)));
        }
    } else if state == 3 {
        if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
        }
        if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
            crate::game::layouts::DActor::at(this as usize).set_action_state(4);
            let side = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
            crate::game::layouts::DActor::at(this as usize).set_facing(side);
        }
    } else if state == 4 {
        if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
        }
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let target = platform::read_u16(EN86_DAT_8042C1A4 + side * 2) as i16 as i32;
        let arrived = call3(
            FN_8015F4F0,
            (this + 0x102) as u32,
            target as u32,
            0x400,
        );
        if arrived != 0 {
            let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            let dispatch = platform::read_u32(vtable + 0xD4) as usize;
            call2(dispatch, this as u32, EN86_WORD_803534EC as u32);
        }
    }
}

/// Switches to the `+0x36C = 4` state and dispatches `0x80358104` when the
/// actor carries a live push record at `+0x368`.
///
/// # Original
/// - Ghidra: `FUN_80ab4070` at `0x80AB4070` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab4070_FUN_80ab4070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0x36C`, resets the `+0x148` animation record, zeroes one of the
/// two `+0x504`/`+0x50A` counters and dispatches `0x80358104`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the guard, the store and the dispatch are literal; the counter
/// selected by bits `19..20` of the spawn flags is inferred to be the per-side
/// timer that [`fn_80ab3e00`] reads at `+0x500`.
pub unsafe fn fn_80ab4070(this: usize) {
    if (crate::game::layouts::DActor::at(this as usize).unk_368() as i32) == 0 {
        return;
    }
    crate::game::layouts::DActor::at(this as usize).set_unk_36c(4);
    call1(FN_8008C330, (this + 0x148) as u32);
    let index = (platform::read_u32(this + 4) >> 0x13 & 6) as usize;
    platform::write_u16(this + 0x504 + index, 0x10);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let dispatch = platform::read_u32(vtable + 0xD4) as usize;
    call2(dispatch, this as u32, EN86_WORD_80358104 as u32);
}

/// Clears the five speed words and immediately rebinds the `walk` clip.
///
/// # Original
/// - Ghidra: `FUN_80ab40f0` at `0x80AB40F0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab40f0_FUN_80ab40f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF4` and `+0xFC` with `0.0`, copies the word at
/// `0x8042B4D0` into `+0xF8`, then performs the same lookup/attach/blend as
/// [`fn_80ab3b40`] with rate `2.0`.
///
/// # Safety
/// `this` and its model holder must be valid.
///
/// # Confidence
/// high - all six stores, the lookup, the attach and both blends are literal.
pub unsafe fn fn_80ab40f0(this: usize) {
    let zero = read_f32(crate::platform::rel(EN86_FLOAT_80B2FBDC));
    let extra = platform::read_u32(EN86_WORD_8042B4D0);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(extra));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(zero);
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN86_STR_80B5513C) as u32);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        record.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FBF8)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FBF8)) as f64,
        (this + 0x584) as u32,
    );
}

/// Lifts the actor to `1500.0` and dispatches the touch-down state when the
/// contact query sets bit 0.
///
/// # Original
/// - Ghidra: `FUN_80ab41a0` at `0x80AB41A0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab41a0_FUN_80ab41a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Runs the holder slot `+0x1C`, `0x8006CDE0` and `0x800955F0`; when
/// `0x80096E60` returns an odd value it writes `+0xB4`, clears bit 16 of
/// `+0x4FC` and dispatches `0x803534EC`. Finally applies the `1.0` ground
/// step through `0x80097170`.
///
/// # Safety
/// `this` and its physics object must be live.
///
/// # Confidence
/// high - the bit test, the constant, the mask and the three calls are
/// literal; `0x80096E60` is used as a contact/status query here and in
/// [`fn_80ab1ec0`].
pub unsafe fn fn_80ab41a0(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    let slot = platform::read_u32(vtable + 0x1C) as usize;
    call1(slot, holder as u32);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    if call1(FN_80096E60, this as u32) & 1 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(crate::platform::rel(EN86_FLOAT_80B2FC20)));
        platform::write_u32(this + 0x4FC, platform::read_u32(this + 0x4FC) & 0xFFFE_FFFF);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let dispatch = platform::read_u32(vtable + 0xD4) as usize;
        call2(dispatch, this as u32, EN86_WORD_803534EC as u32);
    }
    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FBD8)) as f64,
        this as u32,
        (this + 0xAC) as u32,
    );
}

/// Binds `walk` and seeds the four variant limit/speed pairs.
///
/// # Original
/// - Ghidra: `FUN_80ab4250` at `0x80AB4250` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab4250_FUN_80ab4250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the variant index is the halfword at `+0x872`.
///
/// # Side effects
/// Binds `walk`, then for variants `0..3` stores the horizontal/vertical
/// speed from the `0x80B2FC28`/`0x80B2FC38` tables, the two travel limits from
/// `0x80B2FC48`/`0x80B2FC58` at `+0x868`/`+0x86C`, the side byte (`1` for
/// variant 2, `0` for 3, otherwise `0x80096240`) and the matching heading
/// halfword.
///
/// # Safety
/// `this` and its model holder must be valid; the variant index must be below
/// `4`.
///
/// # Confidence
/// high - the four table reads, the two limit stores and the side selection
/// are literal. The tables were read from the REL image: they are
/// `{0, 0, -0.5, 0.5}`, `{0.5, -0.5, 0, 0}`, `{0, 0, -16, 16}` and
/// `{16, -16, 0, 0}`.
pub unsafe fn fn_80ab4250(this: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN86_STR_80B5513C) as u32);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        record.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FBF8)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN86_FLOAT_80B2FBF8)) as f64,
        (this + 0x584) as u32,
    );
    let zero = read_f32(crate::platform::rel(EN86_FLOAT_80B2FBDC));
    let variant = platform::read_u16(this + 0x872) as usize;
    let offset = variant * 4;
    let bound_x = read_f32(crate::platform::rel(EN86_TABLE_80B2FC48) + offset);
    let bound_y = read_f32(crate::platform::rel(EN86_TABLE_80B2FC58) + offset);
    let speed_y = platform::read_u32(crate::platform::rel(EN86_TABLE_80B2FC38) + offset);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN86_TABLE_80B2FC28) + offset)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(speed_y));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    write_f32(this + 0x868, crate::game::layouts::DBaseActor::at(this as usize).pos().x() + bound_x);
    write_f32(this + 0x86C, crate::game::layouts::DBaseActor::at(this as usize).pos().y() + bound_y);
    let side = if variant == 2 {
        1
    } else if variant == 3 {
        0
    } else {
        call2(FN_80096240, this as u32, (this + 0xAC) as u32) as u8
    };
    crate::game::layouts::DActor::at(this as usize).set_facing(side);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(EN86_DAT_8042C1A4 + side as usize * 2)) as i16);
}

/// Snaps the actor to its variant's travel limit when it has reached it.
///
/// # Original
/// - Ghidra: `FUN_80ab4380` at `0x80AB4380` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab4380_FUN_80ab4380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the variant index is the halfword at `+0x872`.
///
/// # Side effects
/// Runs the holder slot `+0x1C` and `0x800955F0`, then for variants `0`/`1`
/// compares the height against `+0x86C` and for `2`/`3` the X coordinate
/// against `+0x868`. On a hit it sets bit 3 of `+0x178`, raises `+0xB4` by
/// `1500.0 + 16.0 * ((flags >> 24) & 0xF)` and dispatches `0x80B75290` for
/// variant 1 or `0x803534EC` otherwise (also clearing bit 16 of `+0x4FC`).
///
/// # Safety
/// `this` and its holder at `+0x544` must be live; the variant index must be
/// below `4`.
///
/// # Confidence
/// high - the four limit tests, the flag update, the height formula and both
/// dispatches are literal.
pub unsafe fn fn_80ab4380(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    let slot = platform::read_u32(vtable + 0x1C) as usize;
    call1(slot, holder as u32);
    call1(FN_800955F0, this as u32);
    let variant = platform::read_u16(this + 0x872) as i16;
    let mut hit = false;
    if variant == 0 {
        if read_f32(this + 0x86C) <= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(read_f32(this + 0x86C));
            hit = true;
        }
    } else if variant == 1 {
        if crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= read_f32(this + 0x86C) {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(read_f32(this + 0x86C));
            hit = true;
        }
    } else if variant == 2 {
        if crate::game::layouts::DBaseActor::at(this as usize).pos().x() <= read_f32(this + 0x868) {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(read_f32(this + 0x868));
            hit = true;
        }
    } else if read_f32(this + 0x868) <= crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(read_f32(this + 0x868));
        hit = true;
    }
    if !hit {
        return;
    }
    let steps = (platform::read_u32(this + 4) >> 0x18 & 0xF) as f32;
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_30(crate::game::layouts::DActor::at(this as usize).cc().unk_30() | 8);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(crate::platform::rel(EN86_FLOAT_80B2FC20)) + read_f32(crate::platform::rel(EN86_FLOAT_80B2FBE4)) * steps);
    let dispatch = {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        platform::read_u32(vtable + 0xD4) as usize
    };
    if platform::read_u16(this + 0x872) == 1 {
        call2(dispatch, this as u32, crate::platform::rel(EN86_DAT_80B75290) as u32);
    } else {
        platform::write_u32(this + 0x4FC, platform::read_u32(this + 0x4FC) & 0xFFFE_FFFF);
        call2(dispatch, this as u32, EN86_WORD_803534EC as u32);
    }
}
