//! `daMask_c`: 22 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DBaseActor, DCamera, DGameKeyStageFieldsS, DaMask, DaPlBase, FBase, MVec3};
use crate::game::worldmap::*;


/// Reports whether the global query and the two-button gate both succeed.
///
/// # Original
/// - Ghidra: `FUN_80125cc0` at `0x80125CC0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125cc0_FUN_80125cc0.c`
///
/// # Arguments
/// * `object` - WorldMap actor passed to `0x80125F10` and `0x80057CD0`.
///
/// # Returns
/// `1` when `0x800CD250()` is non-zero and `0x80057CD0(object)` is non-zero;
/// `0` otherwise.
///
/// # Side effects
/// Runs [`da_mask_get_player_p`], `0x800CD250` and `0x80057CD0`.
///
/// # Safety
/// `object` must be live while the input gates read it.
///
/// # Confidence
/// medium - the `countLeadingZeros` test is a boolean "value != 0"; the
/// argument of `0x80057CD0` is dropped by the export but its prototype needs
/// the same actor that the first call receives.
pub unsafe fn da_mask_is_calc_dark_mask_size(object: usize) -> u32 {
    if call0_u32(FUN_800CD250) != 0 {
        // observed 0x80125CE4/0x80125CE8: the query runs on the player that
        // `0x80125F10` returns (0x80057CD0 is an actor-state query).
        let player = crate::platform::in_frame(0x8012_5F10, || da_mask_get_player_p(object));
        if platform::call1(FUN_80057CD0, player) != 0 {
            return 1;
        }
    }
    0
}

/// Resolves a player actor from the `+0x392` player index.
///
/// # Original
/// - Ghidra: `FUN_80125f10` at `0x80125F10` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125f10_FUN_80125f10.c`
///
/// # Arguments
/// * `object` - WorldMap actor; `+0x392` selects the player slot.
///
/// # Returns
/// The player pointer for slots `0..=7`, or `0` for any other slot.
///
/// # Side effects
/// One call to `0x8005F900(index)` for slots `0..=3`, or to
/// `0x8005FB70(index - 4)` for slots `4..=7`.
///
/// # Safety
/// The result is a live actor; `object` is only read.
///
/// # Confidence
/// medium - both callees are printed with `void` prototypes while their `r3`
/// results are used; the `0x80123740` call site confirms `0x8005F900(index)`
/// returns the player actor, and `0x8005FB70` indexes the same kind of table.
pub unsafe fn da_mask_get_player_p(object: usize) -> u32 {
    let index = crate::game::layouts::RecDaMaskGetPlayerPObject::at(object as usize).unk_392() as u32;
    if index < 4 {
        platform::call1(FUN_8005F900, index)
    } else if index < 8 {
        platform::call1(FUN_8005FB70, index - 4)
    } else {
        0
    }
}

/// Gates a two-stage point probe and forwards to the `0x801260F0` handler.
///
/// # Original
/// - Ghidra: `FUN_80125ff0` at `0x80125FF0` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125ff0_FUN_80125ff0.c`
///
/// # Arguments
/// * `object` - WorldMap actor; `+0x50C` is the probe-mode byte.
/// * `probe_a`, `probe_b` - the two point words handed to `0x80075FD0`.
///
/// # Returns
/// `1` when the second probe is skipped, misses, or lands on an object whose
/// `+0x08` halfword is `0x19C`; otherwise the `0x801260F0` result or `0`.
///
/// # Side effects
/// Up to two `0x80075FD0` queries; the stack sink keeps Ghidra's 8-byte slot.
///
/// # Safety
/// Both probes must be readable; the hit record must stay live during the test.
///
/// # Confidence
/// medium - all six arguments of both queries and both branches are literal;
/// the export reserves only eight bytes for the sink, which is reproduced.
pub unsafe fn da_mask_check_wall_sub(object: usize, probe_a: u32, probe_b: u32) -> u32 {
    let mut sink = crate::platform::GuestLocal::new( [0u32; 2]);
    let hit = platform::call6(
        FUN_80075FD0,
        probe_a,
        probe_b,
        sink.as_mut_ptr() as u32,
        2,
        1,
        0,
    );
    if hit == 0 {
        return platform::call3(FUN_801260F0, object as u32, probe_a, probe_b);
    }
    if DaMask::at(object).unk_50c() != 0 {
        return 1;
    }
    let mut record = crate::platform::GuestLocal::<u32>::new( 0);
    let hit = platform::call6(
        FUN_80075FD0,
        probe_a,
        probe_b,
        sink.as_mut_ptr() as u32,
        0,
        1,
        ((record.as_mut_ptr() as *mut u32)) as u32,
    );
    if hit == 0 {
        return 1;
    }
    if *record == 0 || crate::game::layouts::RecDaMaskCheckWallSubRecord::at(*record as usize).unk_8() != 0x19C {
        0
    } else {
        1
    }
}

/// Runs the `+0x460` vtable slot when the pad mode is in the small set.
///
/// # Original
/// - Ghidra: `FUN_801250D0` at `0x801250D0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801250d0_FUN_801250d0.c`
///
/// # Arguments
/// * `object` - actor with a `+0x460` sub-object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the global pad-mode byte at `r13 - 0x56E0 -> +0x20`; when
/// `0x800CD240` returns zero and the mode is `0x10..0x12` or `0x30`, calls
/// slot `0x10` of the `+0x460` object.
///
/// # Safety
/// The global input object and the `+0x460` vtable must be live.
///
/// # Confidence
/// medium - the range test and call are literal; the pad-mode role is
/// inferred from the shared `r13 - 0x56E0` global.
pub unsafe fn da_mask_draw_cave_mask(object: usize) {
    // observed 0x801250E8/0x801250EC: the pad mode is read before the
    // 0x800CD240 call, so the callee's update is not seen here.
    let input = platform::read_u32(W91_SDA_56E0_PTR) as usize;
    let mode = DCamera::at(input as usize).mode() as u32;
    let pad = call0_u32(W91_FUN_800CD240) as u8;
    if pad == 0 && (mode.wrapping_sub(0x10) < 3 || mode == 0x30) {
        let _ = vcall0(object + DaMask::OFFSET_UNK_460, 0x10);
    }
}

/// Dispatches one of three side-dependent sub-objects and always runs `+0x4D0`.
///
/// # Original
/// - Ghidra: `FUN_80125140` at `0x80125140` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125140_FUN_80125140.c`
///
/// # Arguments
/// * `object` - actor with the `+0x47C`/`+0x4B4`/`+0x4D0`/`+0x4EC` children.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Pad mode `0x21` runs `+0x47C`, `0x20`/`0x23` run `+0x4EC`, and
/// `0x22`/`0x24`/`0x30` run `+0x4B4`, all through vtable slot `0x10`; slot
/// `0x10` of `+0x4D0` runs unconditionally.
///
/// # Safety
/// The children and their vtables must be live.
///
/// # Confidence
/// medium - the six mode cases and the four calls are literal; the mode-byte
/// meaning is inferred from [`da_mask_draw_cave_mask`].
pub unsafe fn da_mask_draw_dark_mask(object: usize) {
    let input = platform::read_u32(W91_SDA_56E0_PTR) as usize;
    let mode = DCamera::at(input as usize).mode();
    let pad = call0_u32(W91_FUN_800CD240) as u8;
    if pad == 0 {
        match mode {
            0x21 => {
                let _ = vcall0(object + DaMask::OFFSET_UNK_47C, 0x10);
            }
            0x20 | 0x23 => {
                let _ = vcall0(object + DaMask::OFFSET_UNK_4EC, 0x10);
            }
            0x22 | 0x24 | 0x30 => {
                let _ = vcall0(object + DaMask::OFFSET_UNK_4B4, 0x10);
            }
            _ => {}
        }
    }
    let _ = vcall0(object + DaMask::OFFSET_UNK_4D0, 0x10);
}

/// Copies the player/partner position into the `+0x394..+0x3A8` triple.
///
/// # Original
/// - Ghidra: `FUN_80125450` at `0x80125450` (536 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125450_FUN_80125450.c`
///
/// # Arguments
/// * `object` - actor whose `+0x394` triple receives the resolved player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `+0x392` through `0x80125F10`, copies the player's `+0xAC`/`+0xB0`
//// `+0xB4`, applies the `0.5 * +0x1030` height bias (or the `31.0` clamp), may
/// shift `+0x3A0` by `5.0` for side `1`, then runs `0x80125670`, the
/// `+0x3AC`/`+0x3B4`/`+0x3B8` epsilon tests, `0x80125830`, [`da_mask_calc_cave_mask`] and
/// [`da_mask_calc_dark_mask`].
///
/// # Safety
/// The resolved player, the `0x80162D00` handle and the height record must be
/// live.
///
/// # Confidence
/// medium - every store and call is literal; the `+0x394` triple is inferred
/// to be a cached target position.
pub unsafe fn da_mask_calculate(object: usize) {
    let mask = DaMask::at(object);
    let pad = call0_u32(W91_FUN_800CD240) as u8;
    let input = platform::read_u32(W91_SDA_56E0_PTR) as usize;
    let mode = DCamera::at(input as usize).mode();
    if pad != 1 && (pad != 0 || mode != 0) {
        let target = crate::platform::in_frame(0x8012_5F10, || da_mask_get_player_p(object)) as usize;
        if target != 0 {
            mask.set_unk_394(crate::game::layouts::RecDaMaskCalculateTarget::at(target as usize).pos());
            crate::game::layouts::RecDaMaskCalculateObject::at(object as usize).set_unk_398( crate::game::layouts::RecDaMaskCalculateTarget::at(target as usize).unk_b0());
            mask.set_unk_39c(crate::game::layouts::RecDaMaskCalculateTarget::at(target as usize).unk_b4());
            let pred = platform::call1(W91_FUN_80125F70, object as u32);
            let use_linked = pred == 0
                && platform::call2(FUN_80056CF0, target as u32, 0x4B) != 0;
            if use_linked {
                let linked = platform::call1(
                    FUN_80162D00,
                    DaPlBase::at(target as usize).unk_1008(),
                ) as usize;
                if linked == 0 || crate::game::layouts::RecDaMaskCalculateLinked::at(linked as usize).profile_name() != 0xE {
                    mask.set_unk_3a0(mask.unk_394());
                    mask.set_unk_3a8(mask.unk_39c());
                    crate::game::layouts::RecDaMaskCalculateObject::at(object as usize).set_unk_3a4(
                        mask.unk_398()
                            + read_f32(W91_R2_5988_HALF) * DaPlBase::at(target as usize).unk_1030(),
                    );
                } else {
                    mask.set_unk_3a0(crate::game::layouts::RecDaMaskCalculateLinked::at(linked as usize).pos());
                    mask.set_unk_3a8(crate::game::layouts::RecDaMaskCalculateLinked::at(linked as usize).unk_b4());
                    crate::game::layouts::RecDaMaskCalculateObject::at(object as usize).set_unk_3a4(
                        DBaseActor::at(linked as usize).pos().y()
                            + read_f32(W91_R2_5988_HALF) * DaPlBase::at(linked as usize).unk_1030(),
                    );
                }
            } else {
                let mut height = DaPlBase::at(target as usize).unk_1030();
                if read_f32(W91_R2_5984_31) < height {
                    height = read_f32(W91_R2_5984_31);
                }
                mask.set_unk_3a0(mask.unk_394());
                mask.set_unk_3a8(mask.unk_39c());
                crate::game::layouts::RecDaMaskCalculateObject::at(object as usize).set_unk_3a4(
                    mask.unk_398() + read_f32(W91_R2_5988_HALF) * height,
                );
            }
            if platform::call1(W91_FUN_80125F70, object as u32) != 0 {
                let mut shift = read_f32(W91_R2_5980_5);
                if DActor::at(target as usize).facing() == 1 {
                    shift = -shift;
                }
                crate::game::layouts::RecDaMaskCalculateObject::at(object as usize).set_unk_3a0( crate::game::layouts::RecDaMaskCalculateObject::at(object as usize).unk_3a0() + shift);
            }
            platform::call1(W91_FUN_80125670, object as u32);
            if read_f32(W91_R2_599C_EPS) < mask.unk_3ac().abs() {
                crate::platform::in_frame(0x8012_5A30, || da_mask_calc_cave_mask(object));
            }
            platform::call1(W91_FUN_80125830, object as u32);
            if read_f32(W91_R2_599C_EPS) < mask.unk_3b4().abs()
                || read_f32(W91_R2_599C_EPS) < mask.unk_3b8().abs()
            {
                crate::platform::in_frame(0x8012_5A90, || da_mask_calc_dark_mask(object));
            }
        }
    }
}

/// Runs the small record-copy helper when the pad mode matches.
///
/// # Original
/// - Ghidra: `FUN_80125A30` at `0x80125A30` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125a30_FUN_80125a30.c`
///
/// # Arguments
/// * `object` - actor whose `+0x3AC` value is passed on.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For pad mode `0x10..0x12` or `0x30` it calls `0x80125210(+0x3AC, object)`.
///
/// # Safety
/// The `0x80125210` record destination must be live.
///
/// # Confidence
/// medium - the guard and call are literal; the callee's jump table is not
/// recovered, so it is invoked by raw address.
pub unsafe fn da_mask_calc_cave_mask(object: usize) {
    // observed 0x80125A44 `bl 0x800CD240` runs before 0x80125A4C `lwz
    // r13-0x56E0` / 0x80125A50 `lbz 0x20`: the callee can re-point the slot.
    let pad = call0_u32(W91_FUN_800CD240) as u8;
    let input = platform::read_u32(W91_SDA_56E0_PTR) as usize;
    let mode = DCamera::at(input as usize).mode() as u32;
    if pad == 0 && (mode.wrapping_sub(0x10) < 3 || mode == 0x30) {
        let _ = call_f64_u32(
            W91_FUN_80125210,
            DaMask::at(object).unk_3ac() as f64,
            object as u32,
        );
    }
}

/// Dispatches the per-mode record copies for the `+0x3B4`/`+0x3B8` values.
///
/// # Original
/// - Ghidra: `FUN_80125A90` at `0x80125A90` (232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125a90_FUN_80125a90.c`
///
/// # Arguments
/// * `object` - actor whose `+0x3B4`/`+0x3B8` values are copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Pad mode `0x20`/`0x23` calls `0x801252A0` with the two `0x802F4Dxx` float
/// pairs, `0x21` calls `0x801252D0`, and `0x22`/`0x24`/`0x30` call
/// `0x80125240(+0x3B4)`; `0x80125270(+0x3B8)` always runs.
///
/// # Safety
/// The record destinations used by the raw callees must be live.
///
/// # Confidence
/// low - every constant and call is literal, but four callees have
/// unrecovered jump tables and the pad-mode grouping is inferred.
pub unsafe fn da_mask_calc_dark_mask(object: usize) {
    let mask = DaMask::at(object);
    let pad = call0_u32(W91_FUN_800CD240) as u8;
    let input = platform::read_u32(W91_SDA_56E0_PTR) as usize;
    let mode = DCamera::at(input as usize).mode();
    let _ = crate::platform::in_frame(0x8012_5F10, || da_mask_get_player_p(object));
    if pad == 0 {
        match mode {
            0x20 => call_f64_f64_u32(
                W91_FUN_801252A0,
                read_f32(W91_DATA_802F4DA8) as f64,
                read_f32(W91_DATA_802F4DAC) as f64,
                object as u32,
            ),
            0x21 => {
                let _ = platform::call1(W91_FUN_801252D0, object as u32);
            }
            0x23 => call_f64_f64_u32(
                W91_FUN_801252A0,
                read_f32(W91_DATA_802F4DE4) as f64,
                read_f32(W91_DATA_802F4DE8) as f64,
                object as u32,
            ),
            0x22 | 0x24 | 0x30 => {
                let _ = call_f64_u32(
                    W91_FUN_80125240,
                    mask.unk_3b4() as f64,
                    object as u32,
                );
            }
            _ => {}
        }
    }
    let _ = call_f64_u32(
        W91_FUN_80125270,
        mask.unk_3b8() as f64,
        object as u32,
    );
}

/// Tests the three side probes and reports whether the action is available.
///
/// # Original
/// - Ghidra: `FUN_80125B80` at `0x80125B80` (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125b80_FUN_80125b80.c`
///
/// # Arguments
/// * `object` - player actor.
///
/// # Returns
/// `1` when the three-slot probe found a contact, input `4` is clear and the
/// `0x800CD2C0` query and `0x80057CD0` gate both succeed; otherwise `0`.
///
/// # Side effects
/// Opens the `0x80077980` dispenser, runs up to three [`hash_b3515_d0_f_72_c66_ccf`] probes
/// through `0x80125FF0`/`0x801260E0`, and queries the resolved player.
///
/// # Safety
/// `object`, the dispenser and the probe buffer must be valid.
///
/// # Confidence
/// medium - the loop, the two gates and the return ladder are literal; the
/// `countLeadingZeros` pair is recorded as a boolean test.
pub unsafe fn da_mask_is_calc_cave_mask_size(object: usize) -> u32 {
    let mask = DaMask::at(object);
    let mut found = false;
    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    point[0] = mask.unk_3a0();
    point[1] = mask.unk_3a4();
    point[2] = mask.unk_3a8();
    let count = platform::call2(
        W91_FUN_80077980,
        platform::read_u32(SDA_58B0_WORD),
        2,
    );
    if count != 0 {
        let mut probe = crate::platform::GuestLocal::new( [0f32; 4]);
        for index in 0..3u32 {
            crate::platform::in_frame(0x8012_5D90, || hash_b3515_d0_f_72_c66_ccf(object, index, probe.as_mut_ptr() as usize));
            if index < 2 {
                if crate::platform::in_frame(0x8012_5FF0, || da_mask_check_wall_sub(
                    object,
                    point.as_ptr() as u32,
                    probe.as_ptr() as u32,
                )) != 0
                {
                    found = true;
                }
            } else if platform::call3(
                W91_FUN_801260E0,
                object as u32,
                point.as_ptr() as u32,
                probe.as_ptr() as u32,
            ) != 0
            {
                found = true;
            }
        }
    }
    let player = crate::platform::in_frame(0x8012_5F10, || da_mask_get_player_p(object));
    // observed 0x80125C3C..0x80125C48: `mr r3,r29` (object) feeds 0x80125F10, then
    // `mr r29,r3` and `bl 0x80057cd0` receive the returned player.
    let pad = platform::call1(FUN_80057CD0, player as u32);
    let active = platform::call1(FUN_800CD2C0, pad);
    if active != 0 {
        if platform::call2(FUN_80056CF0, player, 4) != 0 {
            return 0;
        }
        // observed 0x80125C4C..0x80125C50 `cntlzw` of the 0x80057CD0 result, then
        // 0x80125C84 `cmpi r31,0` / `bc 4,2` -> 0: returns 1 only when it is nonzero.
        if found && pad != 0 {
            return 1;
        }
    }
    0
}
// --- position publish records --------------------------------------------
/// Copies the actor's `+0x3A0` position into the `+0x464` record.
///
/// The three words at `+0x3A0`, `+0x3A4`, `+0x3A8` are copied word for word
/// to `+0x464..+0x46C`, the float argument is stored at `+0x470`, and the
/// embedded record at `+0x460` gets a call through its `+0x0C` slot.
///
/// # Original
/// - Ghidra: `FUN_80125210` at `0x80125210` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125210_FUN_80125210.c`
///
/// # Arguments
/// * `object` - WorldMap actor that owns the records.
/// * `value` - Float published with the position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four words, then calls one virtual slot on the `+0x460` record.
///
/// # Safety
/// `object + 0x460` must hold a live embedded record with a readable vtable.
///
/// # Confidence
/// medium - the copies and stores are literal; the export drops the virtual
/// call's argument list, so only the receiver is reconstructed.
pub unsafe fn da_mask_calc_cave_circle(object: usize, value: f32) {
    let mask = DaMask::at(object);
    mask.set_unk_464(mask.unk_3a0());
    mask.set_unk_468(mask.unk_3a4());
    mask.set_unk_46c(mask.unk_3a8());
    mask.set_unk_470(value);
    let _ = vcall0(object + DaMask::OFFSET_UNK_460, 0x0C);
}

/// Copies the actor's `+0x3A0` position into the `+0x4B8` record.
///
/// Same shape as [`da_mask_calc_cave_circle`] with the record at `+0x4B4` and the position
/// at `+0x4B8..+0x4C0`; the float lands at `+0x4C4`.
///
/// # Original
/// - Ghidra: `FUN_80125240` at `0x80125240` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125240_FUN_80125240.c`
///
/// # Arguments
/// * `object` - WorldMap actor that owns the records.
/// * `value` - Float published with the position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four words, then calls one virtual slot on the `+0x4B4` record.
///
/// # Safety
/// `object + 0x4B4` must hold a live embedded record with a readable vtable.
///
/// # Confidence
/// medium - the copies and stores are literal; the virtual call's argument
/// list is dropped by the export.
pub unsafe fn da_mask_calc_dark_circle(object: usize, value: f32) {
    let mask = DaMask::at(object);
    mask.set_unk_4b8(mask.unk_3a0());
    mask.set_unk_4bc(mask.unk_3a4());
    mask.set_unk_4c0(mask.unk_3a8());
    mask.set_unk_4c4(value);
    let _ = vcall0(object + DaMask::OFFSET_UNK_4B4, 0x0C);
}

/// Copies the actor's `+0x3A0` position into the `+0x4D4` record.
///
/// Same shape as [`da_mask_calc_cave_circle`] with the record at `+0x4D0` and the position
/// at `+0x4D4..+0x4DC`; the float lands at `+0x4E0`.
///
/// # Original
/// - Ghidra: `FUN_80125270` at `0x80125270` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125270_FUN_80125270.c`
///
/// # Arguments
/// * `object` - WorldMap actor that owns the records.
/// * `value` - Float published with the position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four words, then calls one virtual slot on the `+0x4D0` record.
///
/// # Safety
/// `object + 0x4D0` must hold a live embedded record with a readable vtable.
///
/// # Confidence
/// medium - the copies and stores are literal; the virtual call's argument
/// list is dropped by the export.
pub unsafe fn da_mask_calc_dark_circle_for_star(object: usize, value: f32) {
    let mask = DaMask::at(object);
    mask.set_unk_4d4(mask.unk_3a0());
    mask.set_unk_4d8(mask.unk_3a4());
    mask.set_unk_4dc(mask.unk_3a8());
    mask.set_unk_4e0(value);
    let _ = vcall0(object + DaMask::OFFSET_UNK_4D0, 0x0C);
}

/// Copies the actor's `+0x3A0` position into the `+0x4F0` record.
///
/// Same shape as [`da_mask_calc_cave_circle`] with the record at `+0x4EC`, the position at
/// `+0x4F0..+0x4F8` and two floats stored at `+0x4FC` and `+0x500`.
///
/// # Original
/// - Ghidra: `FUN_801252A0` at `0x801252A0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801252a0_FUN_801252a0.c`
///
/// # Arguments
/// * `object` - WorldMap actor that owns the records.
/// * `first` - First float published with the position.
/// * `second` - Second float published with the position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes five words, then calls one virtual slot on the `+0x4EC` record.
///
/// # Safety
/// `object + 0x4EC` must hold a live embedded record with a readable vtable.
///
/// # Confidence
/// medium - the copies and stores are literal; the virtual call's argument
/// list is dropped by the export.
pub unsafe fn da_mask_calc_dark_spline(object: usize, first: f32, second: f32) {
    let mask = DaMask::at(object);
    mask.set_unk_4f0(mask.unk_3a0());
    mask.set_unk_4f4(mask.unk_3a4());
    mask.set_unk_4f8(mask.unk_3a8());
    mask.set_unk_4fc(first);
    mask.set_unk_500(second);
    let _ = vcall0(object + DaMask::OFFSET_UNK_4EC, 0x0C);
}

/// Places `+0x3AC` on the ground with `0x8015F140` after the first call.
///
/// The `r13 - 0x5378` latch seeds the three r2 references once. The `0x3B0`
/// target is then chosen from the pad-mode byte at `r13 - 0x56E0 + 0x20`
/// (`0x802F4D6C..0x802F4D98`) with `0x80125F70`/`0x80125FA0` breaking the tie,
/// or from `0x800CD220` when the analog stick is active, and the value is
/// eased into `+0x3AC`.
///
/// # Original
/// - Ghidra: `FUN_80125670` at `0x80125670` (436 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125670_FUN_80125670.c`
///
/// # Arguments
/// * `object` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x3AC` height, may latch `r13 - 0x5378`, and calls the two pad
/// helpers.
///
/// # Safety
/// `object` must be live; `r13 - 0x56E0` must hold the pad-mode object.
///
/// # Confidence
/// medium - every branch and store is literal; the `unaff_GQR0` block's
/// `ldexpf` result is discarded and the float operands are the plain `r2`
/// loads.
pub unsafe fn da_mask_calc_cave_size(object: usize) {
    let mask = DaMask::at(object);
    let rate = read_f32(W102_R2_597C) as f64;
    let limit = read_f32(W102_R2_5978) as f64;
    let deadband = read_f32(W102_R2_598C) as f64;
    let in_water = crate::platform::call1(W102_FUN_80125B80, object as u32);
    if in_water == 0 {
        mask.set_unk_3b0(read_f32(W102_R2_59A0));
    } else {
        platform::call1(W102_FUN_80125F10, object as u32);
        let analog = call0_u32(W102_FUN_800CD240) & 0xFF;
        let pad = DGameKeyStageFieldsS::at(platform::read_u32(W102_SDA_56E0) as usize).unk_20();
        if analog == 0 {
            let target = match pad {
                0x10 | 0x30 => {
                    let idle = platform::call1(W102_FUN_80125F70, object as u32) == 0
                        && platform::call1(W102_FUN_80125FA0, object as u32) == 0;
                    Some(if idle {
                        W102_DAT_802F4D6C
                    } else {
                        W102_DAT_802F4D70
                    })
                }
                0x11 => {
                    let idle = platform::call1(W102_FUN_80125F70, object as u32) == 0
                        && platform::call1(W102_FUN_80125FA0, object as u32) == 0;
                    Some(if idle {
                        W102_DAT_802F4D80
                    } else {
                        W102_DAT_802F4D84
                    })
                }
                0x12 => {
                    let idle = platform::call1(W102_FUN_80125F70, object as u32) == 0
                        && platform::call1(W102_FUN_80125FA0, object as u32) == 0;
                    Some(if idle {
                        W102_DAT_802F4D94
                    } else {
                        W102_DAT_802F4D98
                    })
                }
                _ => None,
            };
            if let Some(addr) = target {
                mask.set_unk_3b0(read_f32(addr));
            }
        } else {
            mask.set_unk_3b0(w102_call_f64_0(W102_FUN_800CD220) as f32);
        }
    }
    let _ = w102_ease(
        mask.unk_3b0() as f64,
        rate,
        limit,
        deadband,
        object + DaMask::OFFSET_UNK_3AC,
    );
}

/// Places `+0x3B4`/`+0x3B8` on the ground and refreshes `+0x3BC`/`+0x3C0`.
///
/// The `r13 - 0x5377` latch seeds the r2 references once. Pad modes `0x22`,
/// `0x24` and `0x30` select `0x802F4DD0`/`0x802F4DF8` and, when the slot is
/// free, call `0x80126310` with the three scratch floats; the analog path
/// takes `0x800CD230`. `+0x3C0` then follows the `+0x60` slot `0x3D4` answer
/// (`0x802F59A0` or `0x802F5964`). Both heights are eased with `0x8015F140`.
///
/// # Original
/// - Ghidra: `FUN_80125830` at `0x80125830` (504 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125830_FUN_80125830.c`
///
/// # Arguments
/// * `object` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four field writes, one `0x80126310` call and two `0x8015F140` eases.
///
/// # Safety
/// `object` must be live with a readable `+0x60` vtable.
///
/// # Confidence
/// medium - the ladder and stores are literal; the `unaff_GQR0` block's
/// `ldexpf` result is discarded and `0x80126310` is called by raw address with
/// the three scratch pointers the export shows.
pub unsafe fn da_mask_calc_dark_size(object: usize) {
    let mask = DaMask::at(object);
    let mut first = crate::platform::GuestLocal::new( read_f32(W102_R2_5974));
    let mut second = crate::platform::GuestLocal::new( read_f32(W102_R2_5970));
    let mut third = crate::platform::GuestLocal::new( read_f32(W102_R2_598C));
    let rate = read_f32(W102_R2_596C) as f64;
    let mut limit = read_f32(W102_R2_5980) as f64;
    let mut deadband = read_f32(W102_R2_5968) as f64;
    let in_water = crate::platform::call1(W102_FUN_80125CC0, object as u32);
    if in_water == 0 {
        let zero = platform::read_u32(W102_R2_59A0);
        crate::game::layouts::RecDaMaskCalcDarkSizeObject::at(object as usize).set_unk_3bc( zero);
        crate::game::layouts::RecDaMaskCalcDarkSizeObject::at(object as usize).set_unk_3c0( zero);
    } else {
        let owner = platform::call1(W102_FUN_80125F10, object as u32) as usize;
        let analog = call0_u32(W102_FUN_800CD240) & 0xFF;
        let pad = DGameKeyStageFieldsS::at(platform::read_u32(W102_SDA_56E0) as usize).unk_20();
        if analog == 0 {
            match pad {
                0x22 => {
                    if platform::call1(W102_FUN_80125F70, object as u32) == 0 {
                        mask.set_unk_3bc(read_f32(W102_DAT_802F4DD0));
                        platform::call4(
                            W102_FUN_80126310,
                            object as u32,
                            ((first.as_mut_ptr() as *mut f32)) as u32,
                            ((second.as_mut_ptr() as *mut f32)) as u32,
                            ((third.as_mut_ptr() as *mut f32)) as u32,
                        );
                    } else {
                        mask.set_unk_3bc(read_f32(W102_DAT_802F4DDC));
                    }
                }
                0x24 | 0x30 => {
                    if platform::call1(W102_FUN_80125F70, object as u32) == 0 {
                        mask.set_unk_3bc(read_f32(W102_DAT_802F4DF8));
                        platform::call4(
                            W102_FUN_80126310,
                            object as u32,
                            ((first.as_mut_ptr() as *mut f32)) as u32,
                            ((second.as_mut_ptr() as *mut f32)) as u32,
                            ((third.as_mut_ptr() as *mut f32)) as u32,
                        );
                    } else {
                        mask.set_unk_3bc(read_f32(W102_DAT_802F4E04));
                    }
                }
                _ => mask.set_unk_3bc(read_f32(W102_DAT_802F4D94)),
            }
        } else {
            mask.set_unk_3bc(w102_call_f64_0(W102_FUN_800CD230) as f32);
        }
        if vcall60_0(owner, 0x3D4) == 0 {
            mask.set_unk_3c0(read_f32(W102_R2_59A0));
        } else {
            mask.set_unk_3c0(read_f32(W102_R2_5964));
            limit = read_f32(W102_R2_5960) as f64;
            deadband = read_f32(W102_R2_595C) as f64;
        }
    }
    let _ = w102_ease(
        mask.unk_3bc() as f64,
        *first as f64,
        *second as f64,
        *third as f64,
        object + DaMask::OFFSET_UNK_3B4,
    );
    let _ = w102_ease(
        mask.unk_3c0() as f64,
        rate,
        limit,
        deadband,
        object + DaMask::OFFSET_UNK_3B8,
    );
}

/// Returns whether the `+0x392` slot belongs to the low half of the table.
///
/// The original is the compiler's unsigned "slot < 4" idiom:
/// `(~((+0x392 + 0xFC) & 0xFF) | 3) - ((3 - slot) >> 1)` shifted right by 31.
/// Only the sign bit of the result is observable, so the body returns it as a
/// word exactly as the export prints it.
///
/// # Original
/// - Ghidra: `FUN_80125F70` at `0x80125F70` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125f70_FUN_80125f70.c`
///
/// # Arguments
/// * `object` - WorldMap player actor; only `+0x392` is read.
///
/// # Returns
/// `0` or `1` as the sign bit of the original expression.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object + 0x392` must be readable.
///
/// # Confidence
/// low - the instruction sequence is certain, but the export gives only the
/// branch-free bit trick without naming the predicate.
pub unsafe fn da_mask_is_yoshi(object: usize) -> u32 {
    let slot = (crate::game::layouts::RecDaMaskIsYoshiObject::at(object as usize).unk_392() as u32).wrapping_add(0xFC) & 0xFF;
    let value = (!slot | 3).wrapping_sub((3u32.wrapping_sub(slot)) >> 1);
    // observed 0x80125F90: `rlwinm r3,r0,1,31,31` keeps only bit 31 of the
    // rotate, i.e. bit 0 (the sign bit) of `value`, not bit 30.
    (value >> 31) & 1
}

/// Snapshots the player's `+0x3C4` heading into the four-word pose record at
/// `+0x480` and re-selects the pose.
///
/// On the first calls the body seeds the two static vector triples at
/// `0x80375C08` and `0x80375C14` from SDA constants. It then resolves the
/// player record, steps the `+0x3C4` halfword toward `0` or `-32767` through
/// `0x8015F200`, copies `+0x3A0..+0x3A8` and three SDA words into
/// `+0x480..+0x4A0`, stores the new heading and the remaining delta, and runs
/// virtual slot `+0x0C` of the `+0x47C` record.
///
/// # Original
/// - Ghidra: `FUN_801252D0` at `0x801252D0` (376 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801252d0_FUN_801252d0.c`
///
/// # Arguments
/// - `object`: player actor with `+0x392`, `+0x3A0..+0x3A8`, `+0x3C4` and the
///   embedded `+0x47C` pose record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds `0x80375C08..0x80375C1C`, writes the `+0x480` record, and calls slot
/// `+0x0C` of `+0x47C`.
///
/// # Safety
/// `object`, the resolved player record and the `+0x47C` vtable must be live.
///
/// # Confidence
/// medium - every store, the two static seeds and all four calls are literal;
/// the `extraout_var` halfword stored at `+0x49A` is the `0x8015F200` return
/// value, which is the remaining delta (its export returns
/// `target - *param_1`).
pub unsafe fn da_mask_calc_dark_hand_light(object: usize) {
    let mask = DaMask::at(object);
    if platform::read_u8(W102_SDA_5378) == 0 {
        platform::write_u32(W102_DAT_80375C08, platform::read_u32(W102_R2_5998));
        platform::write_u32(W102_DAT_80375C0C, platform::read_u32(W102_R2_5994));
        platform::write_u32(W102_DAT_80375C10, platform::read_u32(W102_R2_59A0));
        platform::write_u8(W102_SDA_5378, 1);
    }
    if platform::read_u8(W102_SDA_5377) == 0 {
        platform::write_u32(W102_DAT_80375C14, platform::read_u32(W102_R2_5994));
        platform::write_u32(W102_DAT_80375C1C, platform::read_u32(W102_R2_59A0));
        platform::write_u32(W102_DAT_80375C18, platform::read_u32(W102_DAT_80375C14));
        platform::write_u8(W102_SDA_5377, 1);
    }
    let high_word = platform::read_u32(W102_R2_59A0);
    let second_word = platform::read_u32(W108_R2_5990);
    let table = platform::read_u32(W92_SDA_5730) as usize;
    let player = platform::call1(W108_FUN_80125F10, object as u32) as usize;
    let pose = platform::call1(
        W108_FUN_800B5C50,
        crate::game::layouts::RecDaMaskCalcDarkHandLightTable::at(table as usize).unk_4(crate::game::layouts::RecDaMaskCalcDarkHandLightObject::at(object as usize).unk_392() as usize),
    );
    let target = if DActor::at(player as usize).facing() == 0 {
        0
    } else {
        0xFFFF_8001
    };
    platform::call5(
        W102_FUN_8015F200,
        (object + DaMask::OFFSET_UNK_3C4) as u32,
        target,
        0xE,
        0x1000,
        0x200,
    );
    let tail_word = platform::read_u32(W102_R2_598C);
    mask.set_unk_480(mask.unk_3a0());
    mask.set_unk_484(mask.unk_3a4());
    mask.set_unk_488(mask.unk_3a8());
    mask.set_unk_48c(second_word);
    mask.set_unk_490(high_word);
    mask.set_unk_494(high_word);
    mask.set_unk_498(mask.unk_3c4());
    // observed 0x8012538C `rlwinm r3,r3,16,16,31` + 0x80125390 `extsh`: the
    // pose halfword is the high half of the 0x800B5C50 result.
    mask.set_unk_49a((pose >> 16) as u16);
    mask.set_unk_49c(tail_word);
    mask.set_unk_4a0(tail_word);
    vcall0(object + DaMask::OFFSET_UNK_47C, 0xC);
}

/// Four-byte branch thunk to [`da_mask_check_cave_sub`].
///
/// # Original
/// - Ghidra: `thunk_FUN_801260f0` at `0x801260E0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801260e0_thunk_FUN_801260f0.c`
///
/// # Arguments
/// Forwarded unchanged to [`da_mask_check_cave_sub`].
///
/// # Returns
/// The [`da_mask_check_cave_sub`] result.
///
/// # Side effects
/// Same as [`da_mask_check_cave_sub`].
///
/// # Safety
/// Same as [`da_mask_check_cave_sub`].
///
/// # Confidence
/// high - the export is a single unconditional branch into `0x801260F0`.
pub unsafe fn da_mask_check_ground_sub(unused: u32, bounds: usize, point: usize) -> u32 {
    let da_mask_check_cave_sub =
        crate::platform::guest_fn!(0x8012_60F0usize, fn(u32, usize, usize) -> u32);
    da_mask_check_cave_sub(unused, bounds, point)
}

/// Queries the tile record under a point and tests it against a two-float
/// range record.
///
/// The query uses the low 16 bits of the integer part of `point[0]` and the
/// negated integer part of `point[1]`. The first query reports whether the
/// point hit a tile and the second returns the cell kind (`0x38`, `0x39`,
/// `0x3B`); the range tests use the point snapped to the 16-unit grid through
/// the `0x43300000` fixed-point-to-double idiom. When the point is below
/// `bounds[1]`, the body walks 16 units upward and accepts the first `0x3B`
/// cell found.
///
/// # Original
/// - Ghidra: `FUN_801260F0` at `0x801260F0` (544 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801260f0_FUN_801260f0.c`
///
/// # Arguments
/// - `_unused`: first word; the body never reads it.
/// - `bounds`: two readable floats (`min` and `height`) used by the tests.
/// - `point`: two readable floats (the query X/Y).
///
/// # Returns
/// `1` when a matching cell is inside the range, `0` otherwise.
///
/// # Side effects
/// Only the two tile queries; nothing is written.
///
/// # Safety
/// The world object at `r13 - 0x58B0`, `bounds` and `point` must be readable.
///
/// # Confidence
/// medium - the two queries, every comparison and the walk step are literal.
/// The fourth parameter (`bounds`) is recovered from the saved `r4` that the
/// `0x802DCD70` prologue helper exposes to Ghidra as `extraout_r4`; the two
/// prologue/epilogue helpers themselves have no semantics and are omitted.
pub unsafe fn da_mask_check_cave_sub(_unused: u32, bounds: usize, point: usize) -> u32 {
    let m_vec3 = MVec3::at(bounds);
    let world = platform::read_u32(W103_SDA_58B0);
    let x = MVec3::at(point).x();
    let y = MVec3::at(point).y();
    // `fctiwz` + `lwz`: a signed 32-bit conversion, then the low half.
    let x_cell = (x as i32 as u32) & 0xFFFF;
    let y_cell = (-(y as i32)) as u32 & 0xFFFF;
    let first = platform::call4(0x8007_76F0, world, x_cell, y_cell, 2);
    let kind = platform::call4(W108_FUN_80077700, world, x_cell, y_cell, 2);
    let x_fixed = ((x as i32) >> 4) + ((x as i32) < 0 && ((x as i32) & 0xF) != 0) as i32;
    let y_fixed = ((y as i32) >> 4) + ((y as i32) < 0 && ((y as i32) & 0xF) != 0) as i32;
    let grid_x = unsigned_to_double(x_fixed as u32) - read_f64(W108_R2_5938_BIAS);
    let grid_y = unsigned_to_double(y_fixed as u32) - read_f64(W108_R2_5938_BIAS);
    let snapped_x = read_f32(W108_R2_5940) + read_f32(W108_R2_593C) * grid_x as f32;
    let snapped_y = read_f32(W108_R2_593C) * grid_y as f32 - read_f32(W108_R2_5940);
    let min = m_vec3.x();
    if first == 0 {
        match kind {
            0x38 => {
                if min > snapped_x || x > snapped_x {
                    return 1;
                }
            }
            0x39 => {
                if min < snapped_x || x < snapped_x {
                    return 1;
                }
            }
            0x3B => {
                if m_vec3.y() > snapped_y || y > snapped_y {
                    return 1;
                }
            }
            _ => {}
        }
    }
    let top = m_vec3.y();
    if y < top {
        let mut cell_y = (-(top as i32)) as u32;
        let mut limit = top as i32;
        // observed 0x80126278 `fctiwz f2,f2` of the 8.0 word (0x8042D740) into
        // r27, then 0x801262EC `cmp r26,r27` + `bc 12,1`: loop while limit > 8,
        // decrementing r26 by 16 and advancing the cell cursor by 16.
        let stop = read_f32(W108_R2_5940) as i32;
        while limit > stop {
            let probe = platform::call4(0x8007_76F0, world, x_cell, cell_y & 0xFFFF, 2);
            let probe_kind = platform::call4(W108_FUN_80077700, world, x_cell, cell_y & 0xFFFF, 2);
            if probe == 0 && probe_kind == 0x3B {
                return 1;
            }
            cell_y = cell_y.wrapping_add(0x10);
            limit -= 0x10;
        }
    }
    0
}

/// Damps the actor's `+0x3BC` pose weight and reports two pose outputs.
///
/// The body tests the distance returned by `0x801C14C0` against the
/// `r2 - 0x599C` epsilon. Inside it either damps `+0x3BC` by the `0x800CD360`
/// or `0x800CD370` factor while the `+0x3C8`/`+0x3CC` counters run, or it
/// compares the actor speed with the `0x80057650` limit, resets the counters,
/// and writes the two pose words plus the `r2 - 0x598C` word into the
/// three output records.
///
/// # Original
/// - Ghidra: `FUN_80126310` at `0x80126310` (380 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80126310_FUN_80126310.c`
///
/// # Arguments
/// - `actor`: player actor with `+0x392`, `+0x3BC`, `+0x3C8`, `+0x3CC` and
///   `+0x10C`.
/// - `pose`: readable/writable two-float pose record; only word `0` is used.
/// - `out_x`: writable word that receives the first pose constant.
/// - `out_z`: writable word that receives the second pose constant.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3BC`, `+0x3C8`, `+0x3CC`; writes `pose` and both outputs.
///
/// # Safety
/// `actor`, the `+0x2A64` controller and `pose` must be live.
///
/// # Confidence
/// medium - every branch and store is literal. The `0x802DCD74` prologue
/// helper is the decompiler's source for the `r3:r4` pair: `r3` is the actor
/// and `r4` the pose record, which is why the body is split into those two
/// parameters; the three pose words are read from SDA slots whose values are
/// not in the export.
pub unsafe fn da_mask_calc_player_dark_mask(actor: usize, pose: usize, out_x: usize, out_z: usize) {
    let mask = DaMask::at(actor);
    // observed 0x8012633C `bl 0x80125F10` runs first, before the record read at
    // 0x80126348 and the distance probe.
    let player = platform::call1(W108_FUN_80125F10, actor as u32) as usize;
    let record = platform::call1(W108_FUN_8005FB90, crate::game::layouts::RecDaMaskCalcPlayerDarkMaskActor::at(actor as usize).unk_392() as u32) as usize;
    let distance = call_u32_f64(W102_FUN_801C14C0, (record + 0x1038) as u32) as f32;
    if distance.abs() <= read_f32(W102_R2_599C) {
        if mask.unk_3c8() > 0 {
            let factor = if mask.unk_3cc() > 0 {
                w102_call_f64_0(W108_FUN_800CD370)
            } else {
                w102_call_f64_0(W108_FUN_800CD360)
            };
            mask.set_unk_3bc((mask.unk_3bc() as f64 * factor) as f32);
            let count = mask.unk_3c8() - 1;
            crate::game::layouts::RecDaMaskCalcPlayerDarkMaskActor::at(actor as usize).set_unk_3c8( count as u32);
            if count == 0 {
                crate::game::layouts::RecDaMaskCalcPlayerDarkMaskActor::at(actor as usize).set_unk_3cc( 0);
            }
        }
    } else {
        let speed = DBaseActor::at(player as usize).forward_speed().abs() as f64;
        let limit = read_f32(platform::call1(W108_FUN_80057650, player as u32) as usize) as f64;
        if speed <= limit {
            if mask.unk_3cc() > 0 {
                let count = mask.unk_3cc() - 1;
                crate::game::layouts::RecDaMaskCalcPlayerDarkMaskActor::at(actor as usize).set_unk_3cc( count as u32);
            }
            let factor = if mask.unk_3cc() == 0 {
                w102_call_f64_0(W108_FUN_800CD360)
            } else {
                w102_call_f64_0(W108_FUN_800CD370)
            };
            mask.set_unk_3bc((mask.unk_3bc() as f64 * factor) as f32);
        } else {
            let factor = w102_call_f64_0(W108_FUN_800CD370);
            mask.set_unk_3bc((mask.unk_3bc() as f64 * factor) as f32);
            crate::game::layouts::RecDaMaskCalcPlayerDarkMaskActor::at(actor as usize).set_unk_3cc( 0x3C);
        }
        let count = call0_u32(W108_FUN_800CD380);
        crate::game::layouts::RecDaMaskCalcPlayerDarkMaskActor::at(actor as usize).set_unk_3c8( count);
        platform::write_u32(pose, platform::read_u32(W108_R2_5930));
        platform::write_u32(out_x, platform::read_u32(W108_R2_592C));
        platform::write_u32(out_z, platform::read_u32(W102_R2_598C));
    }
}

/// Reports whether the actor's player slot is present and the pad mode allows
/// player control.
///
/// In plain English: resolve the player actor from the incoming actor's
/// `+0x392` slot byte, then return `0` when the pad mode is `1`, when the mode
/// is `0` and the `r13 - 0x56E0` object's `+0x20` byte is clear, or when no
/// player actor was resolved; otherwise return `1`.
///
/// # Original
/// - Ghidra: `FUN_80125D20` at `0x80125D20` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125d20_FUN_80125d20.c`
///
/// # Arguments
/// - `object`: WorldMap actor whose `+0x392` slot byte is forwarded to
///   [`da_mask_get_player_p`].
///
/// # Returns
/// `1` when a player actor exists and the pad mode is not `0`/`1` as above;
/// otherwise `0`.
///
/// # Side effects
/// Calls `0x80125F10` and `0x800CD240`; reads the `r13 - 0x56E0` pad-mode
/// object.
///
/// # Safety
/// `object` must be live; the pad-mode object must be initialised.
///
/// # Confidence
/// medium - the mode ladder and every byte test are literal. The export
/// declares the function `void` and prints the `0x80125F10` call without an
/// operand because `r3` is forwarded untouched from this function's entry;
/// the parameter is recovered from that pass-through and from the sibling
/// [`da_mask_is_calc_dark_mask_size`], which calls the same callee with its own `object`.
pub unsafe fn da_mask_is_draw_mask(object: usize) -> u32 {
    let player = crate::platform::in_frame(0x8012_5F10, || da_mask_get_player_p(object));
    let mode = call0_u32(W91_FUN_800CD240) as u8;
    if mode == 1
        || (mode == 0
            && DGameKeyStageFieldsS::at(platform::read_u32(W102_SDA_56E0) as usize).unk_20() == 0)
    {
        return 0;
    }
    if player == 0 {
        0
    } else {
        1
    }
}

/// Asks the player actor's `+0xE0` virtual slot for its vehicle/ride state.
///
/// In plain English: resolve the player actor from the incoming actor, then
/// call the player's virtual slot `+0xE0` with the player as receiver and
/// return whether the answer is non-zero. With no player actor the answer is
/// `0` without a virtual call.
///
/// # Original
/// - Ghidra: `FUN_80125FA0` at `0x80125FA0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80125fa0_FUN_80125fa0.c`
///
/// # Arguments
/// - `object`: WorldMap actor whose `+0x392` slot byte is forwarded to
///   [`da_mask_get_player_p`].
///
/// # Returns
/// The player's `+0xE0` slot result, coerced to `0`/`1`.
///
/// # Side effects
/// Calls `0x80125F10` and the player's virtual slot `+0xE0`.
///
/// # Safety
/// `object` must be live and the resolved player must have a readable `+0x60`
/// vtable whose `+0xE0` slot accepts `(player)`.
///
/// # Confidence
/// medium - the slot offset, the null guard and the result coercion are
/// literal, and the receiver is the live `r3` left by `0x80125F10`. The
/// export prints both calls without operands because this function forwards
/// its own incoming `r3`; `0x80125670` calls it with an explicit actor, which
/// confirms the parameter.
pub unsafe fn da_mask_is_item_kinopio(object: usize) -> u32 {
    let player = crate::platform::in_frame(0x8012_5F10, || da_mask_get_player_p(object)) as usize;
    if player == 0 {
        return 0;
    }
    if vcall60_0(player, 0xE0) != 0 {
        1
    } else {
        0
    }
}
