//! `daBlockWindTag_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DActorStageFieldsS, DActorState, DBaseActor, DBg, DaBlockWindTag, SStageInfoS, SStageObjectS};
use crate::game::bases::*;


/// Advances the bomb's contact/explosion state machine.
///
/// Reads the `+0x3D0` handle through `0x80162D00`, mirrors its `+0x394` value
/// into `+0x3EC`, and when that value crosses `0.0` (was non-zero, previous
/// sample `0.0`) clears `+0x3E0`, rotates the four-phase word `+0x3F4` and
/// resets `+0x3F8`/`+0x3FC`. While the phase word is odd the body tests the
/// `0.1`/`0.2` thresholds, runs the `+0x3E0`/`+0x400` countdowns and calls
/// `0x806564A0(actor, falling)`.
///
/// # Original
/// - Ghidra: `FUN_806566f0` at `0x806566F0` (404 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806566f0_FUN_806566f0.c`
///
/// # Arguments
/// * `actor` - the actor; handle `+0x3D0`, state `+0x3E0`, samples
///   `+0x3EC`/`+0x3F0`, phase `+0x3F4`, flags `+0x3F8`/`+0x3FC`, counter
///   `+0x400`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The sample/phase stores and one `0x806564A0` call per eligible frame.
///
/// # Safety
/// `[actor+0x3D0]` must resolve through `0x80162D00` to a record readable at
/// `+0x394`/`+0x398`.
///
/// # Confidence
/// medium - every offset, threshold and branch is literal; `0x80162D00`'s
/// record layout (a height/nozzle pair) is inferred from the two compared
/// floats, and `0x806564A0` is called address-only.
pub unsafe fn da_block_wind_tag_execute_state_timing_move(actor: usize) {
    let record = abi_call1!(0x8016_2D00, crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3d0()) as usize;
    // observed: 0.0f is `0x807C8910`, 0.1f `0x807C8918`, 0.2f `0x807C891C`.
    let zero = platform::read_f32(crate::platform::rel(0x807C_8910));
    if record == 0 {
        return;
    }

    let sample = DActorStageFieldsS::at(record).unk_394();
    crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_3ec(sample);
    if sample != zero && crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3f0() == zero {
        crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_3e0(0);
        let phase = ((crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3f4() as i32) + 1) as u32 & 3;
        crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_3f4(phase);
        crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_3f8(0);
        if crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_400() == 0 {
            crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_3fc(0);
        }
    }
    crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_3f0(crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3ec());

    let limit = DActorStageFieldsS::at(record).unk_398();
    if crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3ec() == limit {
        crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_3f8(1);
    }
    if crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3f4() & 1 == 0 {
        return;
    }

    let mut trigger = false;
    if (crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3f8() as i32) == 0 {
        if platform::read_f32(crate::platform::rel(0x807C_8918)) <= crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3ec() {
            trigger = true;
        }
    } else if (crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3fc() as i32) != 0 {
        if crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_400() != 0 {
            let counter = crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_400() - 1;
            crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_400(counter);
        }
        if crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_400() != 0
            && crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3ec() == limit
        {
            trigger = true;
        }
    }
    if !trigger {
        return;
    }

    let falling = crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3ec() <= zero;
    if (crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3e0() as i32) != 0 {
        let timer = (crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3e0() as i32) - 1;
        crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_3e0((timer) as u32);
    }
    if (crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3e0() as i32) == 0 {
        let wait = if crate::game::layouts::DaBlockWindTag::at(actor as usize).unk_3ec() < platform::read_f32(crate::platform::rel(0x807C_891C)) {
            0x20
        } else {
            8
        };
        crate::game::layouts::DaBlockWindTag::at(actor as usize).set_unk_3e0((wait) as u32);
        // unknown: 0x806564A0 advances the explosion effect; its own export
        // ends in the out-of-range call 0x80A46F60, so it stays address-only.
        abi_call2!(crate::platform::rel(0x8065_64A0), actor, falling as u32);
    }
}

/// Binds one of two interface tags after refreshing the `0x79` handle.
///
/// # Original
/// - Ghidra: `FUN_80656570` at `0x80656570` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656570_FUN_80656570.c`
///
/// # Arguments
/// * `this` - actor; tag selector `+0x3E8`, interface object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`block_wind_tag_capture_profile_word`]; while `+0x3E8 == 1` it dispatches the `+0x394`
/// interface's virtual `+0x18` with tag `0x80828920`, otherwise with
/// `0x808288E0`.
///
/// # Safety
/// `+0x394` must hold a live interface object.
///
/// # Confidence
/// high - the guard, the `== 1` test, the `+0x18` slot and both tag addresses
/// are literal; the two tags are `// unknown:` beyond being interface
/// descriptors.
pub unsafe fn da_block_wind_tag_execute_state_search_id(this: usize) {
    if !crate::platform::in_frame(crate::platform::rel(0x8065_6500u32), || block_wind_tag_capture_profile_word(this)) {
        return;
    }

    // observed: `0x394(r31)` is the interface pointer and `0x18(r12)` its slot,
    // so the receiver is the embedded object at `this + 0x394`.
    let interface = this + DActorState::OFFSET_STATE_MGR;
    let vtable = SVtableObjectS::at(interface as usize).vtable() as usize;
    let entry = platform::read_u32(vtable + 0x18) as usize;
    let tag = if crate::game::layouts::DaBlockWindTag::at(this as usize).unk_3e8() == 1 {
        crate::platform::rel(0x8082_8920u32)
    } else {
        crate::platform::rel(0x8082_88E0u32)
    };
    abi_call2!(entry, interface as u32, tag);
}

/// Re-arms the camera-window timer while a player sits inside the window.
///
/// `0x80656080` gates the body. The `+0x3E0` countdown is then decremented when
/// non-zero and the function returns while it is still positive. At zero it
/// compares the camera height `[0x80429E00].+0x38` against the shared screen
/// base `[0x80429DD0] + 0x8FEA8`: a negative gap reloads `0x20`, otherwise `8`;
/// then `0x80656310(this, 1)` runs.
///
/// # Original
/// - Ghidra: `FUN_80656610` at `0x80656610` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80656610_FUN_80656610.c`
///
/// # Arguments
/// * `this` - owner of the `+0x3E0` countdown.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3E0` and runs `0x80656310` on the re-arm frame.
///
/// # Safety
/// `0x80429E00` and `0x80429DD0` must hold the camera and shared screen base.
///
/// # Confidence
/// high - the `addis r5,r5,9` + `-0x158` addressing resolves to
/// `[0x80429DD0] + 0x8FEA8` (same base as `da_b_gpolygon_execute_state_auto_scroll`), `0x807C8910` is
/// `0.0`, and the `8`/`0x20` arms are the two `li` at `0x8065668C`/`0x80656680`.
pub unsafe fn da_block_wind_tag_execute_state_move(this: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x8065_6080u32), || block_wind_tag_player_in_camera_window(this)) == 0 {
        return;
    }
    let timer = crate::game::layouts::DaBlockWindTag::at(this as usize).unk_3e0();
    if timer != 0 {
        crate::game::layouts::DaBlockWindTag::at(this as usize).set_unk_3e0(timer - 1);
    }
    if crate::game::layouts::DaBlockWindTag::at(this as usize).unk_3e0() != 0 {
        return;
    }

    let camera = platform::read_u32(0x8042_9E00) as usize;
    let screen = platform::read_u32(0x8042_9DD0) as usize;
    let gap = DBg::at(camera as usize).unk_38() - crate::game::layouts::RecDaBlockWindTagExecuteStateMoveScreen::at(screen as usize).unk_8fea8();
    crate::game::layouts::DaBlockWindTag::at(this as usize).set_unk_3e0(if gap < platform::read_f32(crate::platform::rel(0x807C_8910)) {
            0x20
        } else {
            8
        });
    crate::platform::in_frame(crate::platform::rel(0x8065_6310u32), || block_wind_tag_play_cue_sound(this, 1));
}


/// Allocates the `0x408`-byte object and installs the `0x807E5E90` vtable.
///
/// # Original
/// - Ghidra: `FUN_80655F20` at `0x80655F20` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655f20_FUN_80655f20.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Side effects
/// Calls `0x801628C0` and `0x80066FC0`, writes the vtable at `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - the size, both calls and the vtable word are literal; the class
/// stays `// unknown:`.
pub unsafe fn da_block_wind_tag_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x408) as usize;
    if object != 0 {
        // observed: the export drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DaBlockWindTag::OFFSET_VPTR, crate::platform::rel(0x807E_5E90));
    }
    object
}

/// Notifies the `+0x394` interface through slot `+0x10` and reports success.
///
/// # Original
/// - Ghidra: `FUN_80656040` at `0x80656040` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656040_FUN_80656040.c`
///
/// # Arguments
/// * `actor` - live actor; its `+0x394` word is the interface vtable pointer.
///
/// # Returns
/// `1` in `r3`, the C's `return 1`.
///
/// # Side effects
/// One virtual call with `this = actor + 0x394`.
///
/// # Safety
/// `actor` must be live and `+0x394` must hold a vtable whose `+0x10` slot is a
/// valid function.
///
/// # Confidence
/// high - the call and the constant return are explicit; the body is identical
/// to [`big_hana_mgr_call_iface_virtual10`].
pub unsafe fn block_wind_tag_notify_iface_394(actor: usize) -> u32 {
    vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);
    1
}

/// Accumulates an unknown timer sample into the `+0x3E4` cache, subtracting one
/// tick when the new sample equals the stored value.
///
/// # Original
/// - Ghidra: `FUN_806561b0` at `0x806561B0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806561b0_FUN_806561b0.c`
///
/// # Arguments
/// * `actor` - owner; the previous value lives at `+0x3E4`.
/// * `sample` - raw argument handed to `0x800B2EE0`.
///
/// # Returns
/// The value now stored at `+0x3E4`.
///
/// # Side effects
/// Calls `0x800B2EE0` once or twice and writes the `+0x3E4` word.
///
/// # Safety
/// `actor` must be live and writable at `+0x3E4`.
///
/// # Confidence
/// medium - the guard, the subtract and both stores are literal; the role of
/// `0x800B2EE0` (timer or frame delta) is `// unknown:`.
pub unsafe fn block_wind_tag_accumulate_timer_sample(actor: usize, sample: u32) -> i32 {
    let block_wind_tag = DaBlockWindTag::at(actor);
    // unknown: 0x800B2EE0 converts its argument into the same time base that is
    // cached at +0x3E4.
    let mut value = abi_call1!(0x800B_2EE0, sample) as i32;
    if value == block_wind_tag.unk_3e4() {
        value -= abi_call1!(0x800B_2EE0, 4) as i32;
    }
    block_wind_tag.set_unk_3e4(value);
    value
}

/// Plays one of two sample sounds for the current mini-game cue.
///
/// The sample index at `+0x3D8` (low byte) selects a record from the player-actor
/// table or falls back to `0x80656260`. The chosen record's `+4`/`+0xC` lanes are
/// differenced, quantised by `0.0625`, resolved through `0x806561B0`, and turned
/// into a time offset that shifts `16.0` per resolution step. The resulting
/// `{f, delta, 0.0}` vector is passed to `0x80064610` with cue `0x202`/`0x191`.
///
/// # Original
/// - Ghidra: `FUN_80656310` at `0x80656310` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656310_FUN_80656310.c`
///
/// # Arguments
/// * `this` - actor: sample selector `+0x3D8`, cue word `+0x3DC`, player byte
///   `+0x38F`.
/// * `kind` - cue selector forwarded to `0x80656210`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8008E890`, `0x806561B0`, `0x80656210` and one `0x80064610` cue.
///
/// # Safety
/// `this` must be a live actor and the player-actor table `[0x80429E98]` /
/// manager `[0x8042A1C8]` loaded.
///
/// # Confidence
/// medium - every branch and store is literal; the layout of the sample buffer
/// written by `0x8008E890` is not visible in this REL (only `+4` and `+0xC` are
/// read), so the buffer stays a raw word array.
pub unsafe fn block_wind_tag_play_cue_sound(this: usize, kind: u32) {
    // observed: `addi r5,r1,8`, filled by 0x8008E890; the vector at `r1 + 0x18`
    // is built in its tail once the sample has been read.
    let mut sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]); // unknown: 0x8008E890 sample layout
    let mut fallback = false;
    let sel = crate::game::layouts::DaBlockWindTag::at(this as usize).unk_3d8() & 0xFF;
    if sel == 0 {
        fallback = true;
    } else {
        let manager = platform::read_u32(0x8042_A1C8) as usize;
        let mut record = platform::read_u32(0x8042_9E98) as usize
            + (SStageInfoS::at(manager as usize).stage_index() as usize) * 0x3B0;
        if SStageObjectS::at(record as usize).valid() == 0 {
            record = 0;
        }
        if abi_call3!(
            0x8008_E890,
            record,
            sel,
            sample.as_mut_ptr() as usize
        ) == 0
        {
            fallback = true;
        }
    }

    let value;
    if fallback {
        value = call_f32_1(crate::platform::rel(0x8065_6260), this as u32);
    } else {
        let v = crate::game::layouts::RecBlockWindTagPlayCueSoundAsPtr::at(sample.as_ptr() as usize).unk_4();
        let w = crate::game::layouts::RecBlockWindTagPlayCueSoundAsPtr::at(sample.as_ptr() as usize).unk_c();
        let steps = ((((v - w) - v).abs()) * platform::read_f32(crate::platform::rel(0x807C_8900))) as i32;
        let resolved = abi_call2!(crate::platform::rel(0x8065_61B0), this, steps as u32) as i32;
        value = v - 16.0 * resolved as f32;
    }
    let cue = call_u32x2_f32(crate::platform::rel(0x8065_6210), this as u32, kind);
    let vector = crate::platform::GuestLocal::at_frame(0x18, [cue, value, 0.0]);
    let player = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    if crate::game::layouts::DaBlockWindTag::at(this as usize).unk_3dc() == 0 {
        abi_call5!(
            0x8006_4610,
            0x202,
            0x1000,
            vector.as_ptr() as usize,
            0,
            player
        );
    } else {
        abi_call5!(
            0x8006_4610,
            0x191,
            0x200000,
            vector.as_ptr() as usize,
            0,
            player
        );
    }
}

/// Returns the residual height error at a 16-unit quantised sample.
///
/// Reads the global timer object's heights `+0x3C` and `+0x44`, computes
/// `+0x3C - 16`, quantises the absolute sample offset to a 16-unit step, asks
/// [`block_wind_tag_accumulate_timer_sample`] for a correction count, and returns `error - 16 * count`.
///
/// # Original
/// - Ghidra: `FUN_80656260` at `0x80656260` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656260_FUN_80656260.c`
///
/// # Arguments
/// * `this` - actor forwarded untouched as the first argument of the call.
///
/// # Returns
/// The residual height in `f1`.
///
/// # Side effects
/// One call to [`block_wind_tag_accumulate_timer_sample`]; no writes.
///
/// # Safety
/// The BSS pointer at `0x80429E00` must point at the live timer object.
///
/// # Confidence
/// medium - the body is fully decoded and the export agrees; the timer object
/// behind `0x80429E00` is BSS (no shipped bytes), so only its two float fields
/// are modelled.
pub unsafe fn block_wind_tag_height_error(this: usize) -> f32 {
    // unknown: timer object behind 0x80429E00 (main.dol BSS); +0x3C/+0x44 are
    // f32 heights and are the only fields this caller touches.
    let timer = ptr_at(0x8042_9E00);
    let height = DBg::at(timer as usize).unk_3c();
    let other = DBg::at(timer as usize).unk_44();
    let error = height - 16.0; // observed: 0x807C88FC

    // observed: the three-instruction fold is exact in single precision and is
    // emitted in instruction order: (32.0 + (error - other)) - error.
    let mut sample = 32.0 + (error - other); // observed: 0x807C88F8
    sample -= error;
    sample = sample.abs();
    sample *= 0.0625; // observed: 0x807C8900

    // observed: `fctiwz` - round toward zero into the 32-bit GPR.
    let sample = crate::rel_fill::fctiwz(sample);
    let count = crate::platform::in_frame(crate::platform::rel(0x8065_61B0u32), || block_wind_tag_accumulate_timer_sample(this, sample));

    // observed: 0x43300000 ladder over the returned integer.
    let converted = f64::from_bits(0x4330_0000_0000_0000 | (count as u32 as u64 ^ 0x8000_0000))
        - read_f64(crate::platform::rel(0x807C_8908));
    error - 16.0 * converted as f32
}

/// Tests whether any active player actor lies inside a stored camera window.
///
/// # Original
/// - Ghidra: `FUN_80656080` at `0x80656080` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656080_FUN_80656080.c`
///
/// # Arguments
/// * `this` - owner of the `+0x3D4` window mask selector.
///
/// # Returns
/// `1` when a player from the mask is inside the window, otherwise `0`.
///
/// # Side effects
/// Reads the window through `0x8008E890` and the active-player byte at
/// `0x80429CA8`.
///
/// # Safety
/// The `0x8042A1C8`/`0x80429E98` globals and the returned window must be live.
///
/// # Confidence
/// high - the mask shift, the four inclusive window comparisons and the
/// `0x3B0` record stride are literal.
pub unsafe fn block_wind_tag_player_in_camera_window(this: usize) -> u32 {
    let mask = crate::game::layouts::DaBlockWindTag::at(this as usize).unk_3d4() as u8;
    if mask == 0 {
        return 0;
    }
    let table = platform::read_u32(0x8042_A1C8) as usize;
    let base = platform::read_u32(0x8042_9E98) as usize;
    let entry = base + SStageInfoS::at(table as usize).stage_index() as usize * 0x3B0;
    let record = if SStageObjectS::at(entry as usize).valid() == 0 {
        0
    } else {
        entry
    };
    let mut window = crate::platform::GuestLocal::new( [0f32; 4]);
    if abi_call3!(
        0x8008_E890,
        record as u32,
        mask as u32,
        window.as_mut_ptr() as u32
    ) == 0
    {
        return 0;
    }

    let mut bit = 1u8;
    for index in 0..4u32 {
        if bit & platform::read_u8(0x8042_9CA8) != 0 {
            let actor = abi_call1!(0x8005_F900, index) as usize;
            let px = DBaseActor::at(actor as usize).pos().x();
            let py = DBaseActor::at(actor as usize).pos().y();
            if window[0] <= px
                && px <= window[0] + window[2]
                && py <= window[1]
                && window[1] - window[3] <= py
            {
                return 1;
            }
        }
        bit <<= 1;
    }
    0
}

/// Returns the scene edge on the side selected by `flag`, padded by `32.0`.
///
/// # Original
/// - Ghidra: `FUN_80656210` at `0x80656210` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656210_FUN_80656210.c`
///
/// # Arguments
/// * `_this` - unused; `r3` is overwritten with the constant base in both arms.
/// * `flag` - non-zero selects the right edge, zero the left edge.
///
/// # Returns
/// `scene[+0x38] + scene[+0x40] + 32.0` for a non-zero `flag`, otherwise
/// `scene[+0x38] - 32.0`, where `scene = [0x80429E00]`. The export's `double`
/// return is the unprototyped-callee guess; both arms end in `fadds`/`fsubs`.
///
/// # Side effects
/// None; reads the scene object and `0x807C88F8` (`32.0`).
///
/// # Safety
/// `[0x80429E00]` must be a live scene object.
///
/// # Confidence
/// high - the flag test, both arithmetic orders and the `32.0` operand are
/// literal; `+0x38`/`+0x40` are the left edge and width used by
/// [`big_hana_mgr_probe_vertical_extent`] for the same scene object.
pub unsafe fn block_wind_tag_scene_edge(_this: usize, flag: u32) -> f32 {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let left = DBg::at(scene as usize).unk_38();
    if flag != 0 {
        left + DBg::at(scene as usize).unk_40() + platform::read_f32(crate::platform::rel(0x807C_88F8))
    } else {
        left - platform::read_f32(crate::platform::rel(0x807C_88F8))
    }
}

/// Submits a three-float payload built from the two scene probes.
///
/// # Original
/// - Ghidra: `FUN_806564a0` at `0x806564A0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806564a0_FUN_806564a0.c`
///
/// # Arguments
/// * `this` - the `Wm_jr_bomb` actor.
/// * `flag` - forwarded to [`block_wind_tag_scene_edge`]; the caller
///   [`da_block_wind_tag_execute_state_timing_move`] passes its `falling` result.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills the stack vector `{block_wind_tag_scene_edge(this, flag), block_wind_tag_height_error(this), 500.0}`
/// and passes it with a `0x800B2EE0(2)` selector to `0x80A46F60`.
///
/// # Safety
/// The actor must be live, and `0x80A46F60` must accept the three-word payload
/// plus the selector.
///
/// # Confidence
/// medium - the two probe calls, the `500.0` element (`0x807C8914`), the
/// two-way selector and the payload address in `r3` are literal; `0x80A46F60`
/// is outside this REL's text, so `// inferred:` it is the positional
/// sound/effect dispatch that consumes the vector and variant index.
pub unsafe fn block_wind_tag_submit_probe_payload(this: usize, flag: u32) {
    // observed 0x806564E0: `addi r3,r1,8`; the callee keeps the address in a
    // global, so the payload is the frame's own slot.
    let mut payload = crate::platform::GuestLocal::at_frame(8, [0.0f32; 3]);
    payload[0] = block_wind_tag_scene_edge(this, flag);
    // Publish the first component before the nested height probe.
    let addr = payload.as_mut_ptr() as u32;
    payload[1] = crate::platform::in_frame(crate::platform::rel(0x8065_6260u32), || block_wind_tag_height_error(this));
    payload[2] = platform::read_f32(crate::platform::rel(0x807C_8914));

    let variant = abi_call1!(0x800B_2EE0, 2);
    abi_call2!(crate::platform::rel(0x80A4_6F60), addr, variant);
}

/// Captures the leading word of the profile `0x79` actor into `+0x3D0`.
///
/// # Original
/// - Ghidra: `FUN_80656500` at `0x80656500` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656500_FUN_80656500.c`
///
/// # Arguments
/// * `this` - actor receiving the handle word.
///
/// # Returns
/// `true` when `0x80162D50(0x79, 0)` returned a record, `false` otherwise.
///
/// # Side effects
/// Writes the record's first word to `this + 0x3D0` when the lookup succeeds.
///
/// # Safety
/// The actor manager must be live and `this + 0x3D0` writable.
///
/// # Confidence
/// high - the id, the null test and the copy are literal. `// inferred:` the
/// record is the profile `0x79` actor handle consumed later by
/// `0x80162D00` in [`da_block_wind_tag_execute_state_timing_move`].
pub unsafe fn block_wind_tag_capture_profile_word(this: usize) -> bool {
    let record = abi_call2!(0x8016_2D50, 0x79, 0);
    if record == 0 {
        return false;
    }

    crate::game::layouts::DaBlockWindTag::at(this as usize).set_unk_3d0(platform::read_u32(record as usize));
    true
}

/// Destroys a callback state object and optionally frees it.
///
/// Byte-identical to [`destruct_and_free_when_flagged_806511d0`].
///
/// # Original
/// - Ghidra: `FUN_80656b70` at `0x80656B70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656b70_FUN_80656b70.c`
///
/// # Arguments
/// * `state` - state object pointer; may be null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - every word matches `0x806511D0`, including both call targets and the
/// `cmpwi cr7` free test.
pub unsafe fn block_wind_tag_destroy_callback_state(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80656c90` at `0x80656C90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656c90_FUN_80656c90.c`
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
/// - Ghidra: `FUN_80656c90` at `0x80656C90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656c90_FUN_80656c90.c`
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
pub unsafe fn call_interface_slot_18_80656c90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80656cc0` at `0x80656CC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656cc0_FUN_80656cc0.c`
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
/// - Ghidra: `FUN_80656cc0` at `0x80656CC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656cc0_FUN_80656cc0.c`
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
pub unsafe fn call_interface_slot_24_80656cc0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
