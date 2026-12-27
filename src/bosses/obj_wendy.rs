//! `daObjWendy_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec8071d1a0Param1, RecGlobal80429e00, RecResultOf8023b760ObjWendy};
use crate::game::layouts::{DBaseActor, DaObjWendy};
use crate::game::bases::*;


/// Runs the five-state "world 9 water rises" sequence of the world map.
///
/// State `0` scales the sign in and waits for the scale to reach `1.0`, state
/// `1` builds the water plane and its screen quad, state `2` raises the water
/// while the screen quad is drawn, state `3` pops the upper sign, state `4`
/// finishes the rise and plays the release sound, and state `5` tears the
/// upper sign down. A demo flag (`3`) short-circuits states `0`, `1`, `3` and
/// `5` straight into the state object's next `StateID`.
///
/// # Original
/// - Ghidra: `FUN_8071d500` at `0x8071D500` (1,748 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071d500_FUN_8071d500.c`
///
/// # Arguments
/// - `this`: world-map object; state `+0x1A59C`, sub-state `+0x1A488`,
///   horizontal `+0x1A490`, vertical `+0x1A494`, velocity `+0x1A498`, scale
///   `+0x1AC90`, draw objects `+0x1A4C0`/`+0x1A540`, name owners
///   `+0x1A5A0`/`+0x1A6C8`/`+0x1A918`/`+0x1A7F0`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live world-map object, `*(void**)0x80429E00` the camera
/// reference, and `*(void**)0x80429D60` the sound manager.
///
/// # Confidence
/// medium - all six states, thresholds, constants and call shapes are literal;
/// the `0x8080xxxx` names/ids, the `0x80429E00` reference object and the
/// `0x8082FFE4` global are documented by use only. Two wave-141 prose claims
/// are corrected in the bodies: the airship timer at `+0xB0` is
/// `f32@0x8082FFE4 + 0.0`, and the `+0x1AC94` slope is `-1.0 / 120.0`
/// (the 2^52 magic pair at `0x807CD028` subtracts `2^52 + 2^31`, not `176.0`).
pub unsafe fn da_obj_wendy_execute_state_fall(this: usize) {
    let skip = platform::read_i32(crate::platform::rel(0x8082_FFEC)) == 3;
    let state = DaObjWendy::at(this).unk_1a59c();
    match state {
        0 => {
            // observed 0x8071D550: state 0 falls straight through to the
            // `0x8082FFEC == 3` test; `+0x1A488` is only passed to the easing
            // helper, never tested here.
            if skip {
                vmethod1(this + DaObjWendy::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_0000));
            } else {
                if DaObjWendy::at(this).unk_1accc() == 0 {
                    // observed: the easing helper takes the sub-state word
                    // itself and a pointer to the integer bound 150.
                    let bound = crate::platform::GuestLocal::<u32>::new( 150);
                    let value = call_u32x3_f32(
                        crate::platform::rel(0x8066_01B0),
                        (this + DaObjWendy::OFFSET_UNK_1A488) as u32,
                        crate::platform::rel(0x8080_95C8),
                        (bound.as_ptr() as *const u32) as u32,
                    );
                    let current = DaObjWendy::at(this).unk_1ac90();
                    if current < value {
                        DaObjWendy::at(this).set_unk_1ac90(value);
                    }
                }
                if DaObjWendy::at(this).unk_1ac90() >= 1.0 {
                    DaObjWendy::at(this).set_unk_1a488(-1);
                    DaObjWendy::at(this).set_unk_1a59c(1);
                }
            }
        }
        1 => {
            if skip {
                vmethod1(this + DaObjWendy::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_0000));
            } else {
                let reference = platform::read_u32(0x8042_9E00) as usize;
                let vec = [
                    RecGlobal80429e00::at(reference).unk_48(),
                    RecGlobal80429e00::at(reference).unk_3c(),
                    -7500.0,
                ];
                worldmap_create(this + DaObjWendy::OFFSET_UNK_1A5A0, crate::platform::rel(0x8080_95D0), &vec); // "Wm_we_watersign"
                worldmap_create(this + DaObjWendy::OFFSET_UNK_1A6C8, crate::platform::rel(0x8080_95E0), &vec); // "Wm_we_water"
                play_worldmap_sound(this, 0x550);
                if DaObjWendy::at(this).unk_1a488() >= 150 {
                    // observed: the screen handle is a four-byte local the
                    // camera-pair helper receives by address.
                    let handle = abi_call2!(0x8023_A270, this + DaObjWendy::OFFSET_RES_FILE_1A4B8, crate::platform::rel(0x8080_9560u32));
                    let mut handle_slot = crate::platform::GuestLocal::new( handle);
                    call_f32x2_u32x5(
                        0x800E_7A80,
                        0.0,
                        1.0,
                        (this + DaObjWendy::OFFSET_MODEL_1A4C0) as u32,
                        (this + DaObjWendy::OFFSET_TEX_SRT_ANIM) as u32,
                        (handle_slot.as_mut_ptr() as *mut u32) as u32,
                        0,
                        0,
                    );
                    DaObjWendy::at(this).set_unk_1a59a(1);
                    // observed: the base is the BSS float at 0x8082FFE4; the
                    // addend word at 0x80809628 is zero.
                    DBaseActor::at(this as usize).pos().set_y(platform::read_f32(crate::platform::rel(0x8082_FFE4)) + platform::read_f32(crate::platform::rel(0x8080_9628)));
                    DaObjWendy::at(this).set_unk_1a498(platform::read_f32(crate::platform::rel(0x8080_9670)));
                    DaObjWendy::at(this).set_unk_1a48c(call_f32_0(0x800B_30C0));
                    DaObjWendy::at(this).set_unk_1a490(call_f32_0(0x800B_30E0) + 320.0 * 2.0);
                    DaObjWendy::at(this).set_unk_1a494(-7500.0);
                    DaObjWendy::at(this).set_unk_1a488(-1);
                    DaObjWendy::at(this).set_unk_1a59c(2);
                }
            }
        }
        2 => {
            vmethod0(this + DaObjWendy::OFFSET_MODEL_1A4C0, 0x1C);
            vmethod0(this + DaObjWendy::OFFSET_TEX_SRT_ANIM, 0x14);
            let velocity = DaObjWendy::at(this).unk_1a498() + -0.3;
            DaObjWendy::at(this).set_unk_1a498(velocity);
            if velocity < -20.0 {
                DaObjWendy::at(this).set_unk_1a498(-20.0);
            }
            DaObjWendy::at(this).set_unk_1a490(DaObjWendy::at(this).unk_1a490() + DaObjWendy::at(this).unk_1a498());
            play_worldmap_sound(this, 0x551);
            if DaObjWendy::at(this).unk_1a490() <= call_f32_0(0x800B_30E0) {
                DaObjWendy::at(this).set_unk_1a488(-1);
                DaObjWendy::at(this).set_unk_1a59c(3);
                // observed: -1.0 / (120 - (2^52 + 2^31)) with the 2^52 magic.
                DaObjWendy::at(this).set_unk_1ac94(-1.0 / 120.0);
            }
        }
        3 => {
            vmethod0(this + DaObjWendy::OFFSET_MODEL_1A4C0, 0x1C);
            vmethod0(this + DaObjWendy::OFFSET_TEX_SRT_ANIM, 0x14);
            let reference = platform::read_u32(0x8042_9E00) as usize;
            let vec = [
                call_f32_0(0x800B_30C0),
                RecGlobal80429e00::at(reference).unk_3c() - RecGlobal80429e00::at(reference).unk_44(),
                5500.0,
            ];
            worldmap_create(this + DaObjWendy::OFFSET_UNK_1A918, crate::platform::rel(0x8080_95EC), &vec); // "Wm_we_waterupsign"
            play_worldmap_sound(this, 0x551);
            if DaObjWendy::at(this).unk_1a488() >= 150 || skip {
                DaObjWendy::at(this).set_unk_1a59c(4);
            }
        }
        4 => {
            vmethod0(this + DaObjWendy::OFFSET_MODEL_1A4C0, 0x1C);
            vmethod0(this + DaObjWendy::OFFSET_TEX_SRT_ANIM, 0x14);
            DaObjWendy::at(this).set_unk_1a490(DaObjWendy::at(this).unk_1a490() + DaObjWendy::at(this).unk_1a498());
            let reference = platform::read_u32(0x8042_9E00) as usize;
            let vec = [
                call_f32_0(0x800B_30C0),
                RecGlobal80429e00::at(reference).unk_3c() - RecGlobal80429e00::at(reference).unk_44(),
                5500.0,
            ];
            worldmap_create(this + DaObjWendy::OFFSET_UNK_1A918, crate::platform::rel(0x8080_95EC), &vec); // "Wm_we_waterupsign"
            play_worldmap_sound(this, 0x551);
            if DaObjWendy::at(this).unk_1a490() <= call_f32_0(0x800B_30E0) - 320.0 * 2.0 {
                DaObjWendy::at(this).set_unk_1a59a(0);
                let mut source = crate::platform::GuestLocal::new( [call_f32_0(0x800B_30C0), call_f32_0(0x800B_30E0)]);
                let mut normalised = crate::platform::GuestLocal::new( [0.0f32; 2]);
                abi_call2!(
                    0x8006_A3F0,
                    normalised.as_mut_ptr() as u32,
                    source.as_mut_ptr() as u32
                );
                let sound = platform::read_u32(0x8042_9D60);
                abi_call4!(0x8019_8C30, sound, 0x552, normalised.as_ptr() as u32, 0);
                DaObjWendy::at(this).set_unk_1a488(-1);
                DaObjWendy::at(this).set_unk_1a59c(5);
            }
        }
        5 => {
            if skip {
                vmethod1(this + DaObjWendy::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_0000));
            } else {
                let reference = platform::read_u32(0x8042_9E00) as usize;
                let vec = [
                    RecGlobal80429e00::at(reference).unk_48(),
                    RecGlobal80429e00::at(reference).unk_3c() - RecGlobal80429e00::at(reference).unk_44(),
                    5500.0,
                ];
                worldmap_create(this + DaObjWendy::OFFSET_UNK_1A7F0, crate::platform::rel(0x8080_9600), &vec); // "Wm_we_waterup"
                if DaObjWendy::at(this).unk_1a488() >= 15 {
                    vmethod1(this + DaObjWendy::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_0080));
                }
            }
        }
        _ => {}
    }
}

/// Keeps `daObjWendy_c`'s scrolling rail height in step with the rail counters.
///
/// Each frame publishes the positional sound `0x554`, then either the mode-3
/// arm (global mode `0x8082FFEC == 3`) or the default arm. Both arms build a
/// target height from `0x8082FFE4` plus a `216.0`-scaled ramp ratio, lerp the
/// actor's `+0xB0` height toward it with [`clamp_and_lerp_floats_8065c210`], and post a scene
/// message when the player has fallen past the camera floor: `0x80830000` for
/// mode 3 and `0x80830040` (which also clears the `+0x1ACCC` latch) otherwise.
///
/// # Original
/// - Ghidra: `FUN_8071e130` at `0x8071E130` (788 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071e130_FUN_8071e130.c`
///
/// # Arguments
/// * `this` - `daObjWendy_c` rail actor; published height `+0xB0`, rail bounds
///   `+0x1A488`/`+0x1AC98`, arrived latch `+0x1ACCC`, message interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB0`, may clamp `+0x1AC98` to `+0x1A488`, may clear `+0x1ACCC`,
/// plays cue `0x554` and posts at most one state message.
///
/// # Safety
/// `this` must be a live `0x1ACD0`-byte rail object, `0x80429E00` must hold the
/// camera object and `0x80429D60` the audio manager.
///
/// # Confidence
/// high - every literal (`216.0`, `800`, `100`, `300`, `8.0`, `0.02`) was read
/// from the image and all three message blocks are static BSS words; the only
/// named-by-address callee is the ratio helper `0x806601B0`.
pub unsafe fn da_obj_wendy_execute_state_drop(this: usize) {
    let cam_y = call_f32_0(0x800B_30E0);
    let cam_x = call_f32_0(0x800B_30C0);
    let mut out = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u8; 8]);
    let mut cue = crate::platform::GuestLocal::at_frame(0x20, [cam_x, cam_y]);
    let sound = platform::read_u32(0x8042_9D60);
    let actor_id = platform::read_u32(this);
    abi_call2!(0x8006_A3F0, out.as_mut_ptr(), cue.as_mut_ptr());
    abi_call5!(
        0x8019_9390,
        sound,
        0x554u32,
        actor_id,
        out.as_mut_ptr(),
        0u32
    );

    // `800` is a stack copy of `0x8080964C` that the ratio helper reads by
    // pointer; `0x80809610`/`0x80809614`/`0x80809618` are the three curve
    // parameters, all zero in the image.
    let mut limit = crate::platform::GuestLocal::<i32>::at_frame(0x14, 800);

    if platform::read_i32(crate::platform::rel(0x8082_FFEC)) == 3 {
        let lo = DaObjWendy::at(this).unk_1a488();
        let mut cur = DaObjWendy::at(this).unk_1ac98();
        if cur >= *limit && lo <= *limit {
            cur = lo;
            DaObjWendy::at(this).set_unk_1ac98(lo);
        }

        let mut lift = 0.0f32;
        if *limit > 0 && cur < *limit {
            lift = 216.0
                * call_u32x3_f32(
                    crate::platform::rel(0x8066_01B0),
                    (this + DaObjWendy::OFFSET_UNK_1AC98) as u32,
                    (limit.as_mut_ptr() as *mut i32) as u32,
                    crate::platform::rel(0x8080_9610),
                );
        }

        let mut target = crate::platform::GuestLocal::at_frame(0x10, platform::read_f32(crate::platform::rel(0x8082_FFE4)) + platform::read_f32(crate::platform::rel(0x8080_9628)));
        let t = call_u32x3_f32(
            crate::platform::rel(0x8066_01B0),
            (this + DaObjWendy::OFFSET_UNK_1AC98) as u32,
            (limit.as_mut_ptr() as *mut i32) as u32,
            crate::platform::rel(0x8080_9614),
        );
        let step = crate::rel_fill::fctiwz(100.0f32 * t) as i32;
        let next = crate::platform::GuestLocal::at_frame(0xC, DaObjWendy::at(this).unk_1ac98().wrapping_add(step));
        if *next > 0 && DaObjWendy::at(this).unk_1a488() < *next {
            *target += lift
                * call_u32x3_f32(
                    crate::platform::rel(0x8066_01B0),
                    (this + DaObjWendy::OFFSET_UNK_1A488) as u32,
                    (next.as_ptr() as *const i32) as u32,
                    (this + DaObjWendy::OFFSET_UNK_1AC98) as u32,
                );
        }

        DBaseActor::at(this as usize).pos().set_y(clamp_and_lerp_floats_8065c210(
                platform::read_f32(crate::platform::rel(0x8080_9658)),
                this + DBaseActor::OFFSET_POS + 0x4,
                (target.as_ptr() as *const f32) as usize,
            ));
        let cam = platform::read_u32(0x8042_9E00) as usize;
        let floor = RecGlobal80429e00::at(cam).unk_3c() - RecGlobal80429e00::at(cam).unk_44();
        if platform::read_f32(crate::platform::rel(0x8080_9634)) + DBaseActor::at(this as usize).pos().y() < floor
            && DaObjWendy::at(this).unk_1a488() >= *next
        {
            vmethod1(this + DaObjWendy::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_0000));
        }
    } else {
        let lo = DaObjWendy::at(this).unk_1a488();
        let mut target = crate::platform::GuestLocal::at_frame(8, platform::read_f32(crate::platform::rel(0x8082_FFE4)) + platform::read_f32(crate::platform::rel(0x8080_9628)));
        if *limit > 0 && lo <= *limit {
            *target += 216.0
                * call_u32x3_f32(
                    crate::platform::rel(0x8066_01B0),
                    (this + DaObjWendy::OFFSET_UNK_1A488) as u32,
                    (limit.as_mut_ptr() as *mut i32) as u32,
                    crate::platform::rel(0x8080_9618),
                );
        }

        DBaseActor::at(this as usize).pos().set_y(clamp_and_lerp_floats_8065c210(
                platform::read_f32(crate::platform::rel(0x8080_9658)),
                this + DBaseActor::OFFSET_POS + 0x4,
                (target.as_ptr() as *const f32) as usize,
            ));
        let cam = platform::read_u32(0x8042_9E00) as usize;
        let floor = RecGlobal80429e00::at(cam).unk_3c() - RecGlobal80429e00::at(cam).unk_44();
        if platform::read_f32(crate::platform::rel(0x8080_9634)) + DBaseActor::at(this as usize).pos().y() < floor
            && (*limit).wrapping_add(platform::read_i32(crate::platform::rel(0x8080_9640))) <= DaObjWendy::at(this).unk_1a488()
        {
            DaObjWendy::at(this).set_unk_1accc(0);
            vmethod1(this + DaObjWendy::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_0040));
        }
    }
}

/// Advances the world-9 water object's fill/hold arm.
///
/// In phase `0` it spawns effect slot `0x1C` every 15 frames, drives the water
/// height `+0xB0` from the shared curve block `0x80809620` with a `75`-frame
/// normalised fill weight, plays the positional cue `0x553` and advances to
/// phase `1` after `75` frames. In phase `1` it either posts message
/// `0x80830100` when the global mode is `3`, or runs the hold arm: a second
/// weight from `180` frames, `max(216, w * 224)` lifted by the base height, a
/// `0.1` lerp through [`clamp_and_lerp_floats_8065c210`] and message `0x808300C0` after `180`
/// frames.
///
/// # Original
/// - Ghidra: `FUN_8071dcc0` at `0x8071DCC0` (744 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071dcc0_FUN_8071dcc0.c`
///
/// # Arguments
/// * `this` - water object; `+0xB0` driven height, rise timer `+0x1A488`,
///   phase word `+0x1A59C`, message interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB0`, `+0x1A488` and `+0x1A59C`, spawns effect `0x1C`, plays cue
/// `0x553` and posts at most one state message.
///
/// # Safety
/// `this` must be a live `0x1A5A0`-byte object, `0x80429E00` must hold the
/// camera object, `0x80429DD0` the effect manager and `0x80429D60` the audio
/// manager.
///
/// # Confidence
/// high - both phase arms, the `216.0`/`8.0`/`75`/`180`/`15`/`0.1` constants,
/// the `divw` remainder test and both BSS messages are literal; the five
/// `psq_st` saves are `qr0` scalar spills with no data-side `psq`.
pub unsafe fn da_obj_wendy_execute_state_rise(this: usize) {
    let c0 = platform::read_f32(crate::platform::rel(0x8080_9628)); // 0.0
    let c216 = platform::read_f32(crate::platform::rel(0x8080_963C)); // 216.0
    let c8 = platform::read_f32(crate::platform::rel(0x8080_969C)); // 8.0
    let span = platform::read_i32(crate::platform::rel(0x8080_9644)); // 75
    let period = platform::read_u32(crate::platform::rel(0x8080_96A8)); // 15
    let limit = platform::read_i32(crate::platform::rel(0x8080_96A0)); // 180

    let phase = DaObjWendy::at(this).unk_1a59c() as u32;
    if phase == 0 {
        let camera = platform::read_u32(0x8042_9E00) as usize;
        let cam_y = RecGlobal80429e00::at(camera).unk_38();
        let cam_x = RecGlobal80429e00::at(camera).unk_40();

        let timer = DaObjWendy::at(this).unk_1a488() as u32;
        // observed: `divw r0,r4,r3` / `mullw` / `subf` - a signed remainder;
        // `divw` by zero (or `MIN / -1`) gives -1 for a negative dividend, else 0.
        let quotient = (timer as i32)
            .checked_div(period as i32)
            .unwrap_or(if (timer as i32) < 0 { -1 } else { 0 });
        if (timer as i32).wrapping_sub(quotient.wrapping_mul(period as i32)) == 0 {
            let t = call_f32_0(0x800B_2EF0);
            call_f32x2_u32x2(
                0x8007_8410,
                cam_y + cam_x * t,
                DBaseActor::at(this as usize).pos().y(),
                platform::read_u32(0x8042_9DD0),
                0x1Cu32,
            );
        }

        let timer = DaObjWendy::at(this).unk_1a488() as u32;
        let mut weight = 1.0f32;
        if span > 0 {
            // observed: the signed 32-bit biased ladder, `xoris 0x8000`.
            let d = span.wrapping_sub(timer as i32);
            let num = d.wrapping_mul(d) as f32;
            let den = span.wrapping_mul(span) as f32;
            weight = 1.0 - num / den;
        }
        let height =
            platform::read_f32(crate::platform::rel(0x8082_FFE4)) + c0 + weight * (c216 + c8);
        DBaseActor::at(this as usize).pos().set_y(height);

        let y = call_f32_0(0x800B_30E0);
        let x = call_f32_0(0x800B_30C0);
        let mut out = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u8; 8]);
        let mut position = crate::platform::GuestLocal::at_frame(0x18, [x, y]);
        let sound = platform::read_u32(0x8042_9D60);
        let actor_id = platform::read_u32(this);
        abi_call2!(0x8006_A3F0, out.as_mut_ptr(), position.as_mut_ptr());
        abi_call5!(
            0x8019_9390,
            sound,
            0x553u32,
            actor_id,
            out.as_mut_ptr(),
            0u32
        );

        if DaObjWendy::at(this).unk_1a488() >= span {
            DaObjWendy::at(this).set_unk_1a488(0xFFFF_FFFFu32 as i32);
            DaObjWendy::at(this).set_unk_1a59c(1);
        }
    } else if phase == 1 {
        if platform::read_i32(crate::platform::rel(0x8082_FFEC)) == 3 {
            vmethod1(this + DaObjWendy::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_0100));
        } else {
            // observed: the hold arm reloads the curve block.
            let span = platform::read_i32(crate::platform::rel(0x8080_9644));
            let c216 = platform::read_f32(crate::platform::rel(0x8080_963C));
            let c8 = platform::read_f32(crate::platform::rel(0x8080_969C));

            let mut weight = 1.0f32;
            if span > 0 {
                let timer = DaObjWendy::at(this).unk_1a488() as u32;
                let num = (timer.wrapping_mul(timer) as i32) as f32;
                let den = span.wrapping_mul(span) as f32;
                weight = 1.0 - num / den;
            }

            let scaled = weight * (c216 + c8);
            let mut target = c216;
            if c216 < scaled {
                target = scaled;
            }
            let mut dst = crate::platform::GuestLocal::at_frame(8, platform::read_f32(crate::platform::rel(0x8082_FFE4))
                + platform::read_f32(crate::platform::rel(0x8080_9628))
                + target);
            DBaseActor::at(this as usize).pos().set_y(clamp_and_lerp_floats_8065c210(
                    platform::read_f32(crate::platform::rel(0x8080_96A4)),
                    this + DBaseActor::OFFSET_POS + 0x4,
                    (dst.as_mut_ptr() as *mut f32) as usize,
                ));

            if DaObjWendy::at(this).unk_1a488() >= limit {
                vmethod1(this + DaObjWendy::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_00C0));
            }
        }
    }
}

/// Zeroes the height and seeds five `0x1C`-flag effect spawns around `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_8071dbf0` at `0x8071_DBF0` (204 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071dbf0_FUN_8071dbf0.c`
///
/// # Arguments
/// * `this` - actor: height `+0xB0`, cleared words `+0x1A488`/`+0x1A59C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB0`, spawns five effects through `0x8007_8410`, and clears
/// `+0x1A488`/`+0x1A59C`.
///
/// # Safety
/// `this` must be live; `0x8042_9E00`, `0x8042_9DD0`, `0x8082_FFE4` and
/// `0x800B_2EF0` must be readable/initialised.
///
/// # Confidence
/// high - the `state[0x38] + state[0x40]*rand` draw, the five-iteration loop,
/// the `0x1C` flag and the two cleared words are literal; `0x800B_2EF0` is
/// treated as the argument-less random-float helper because the loop does not
/// reload `r3` before its `bl`.
pub unsafe fn da_obj_wendy_initialize_state_rise(this: usize) {
    DBaseActor::at(this as usize).pos().set_y(platform::read_f32(crate::platform::rel(0x8082_FFE4)) + platform::read_f32(crate::platform::rel(0x8080_9628)));

    let state = platform::read_u32(0x8042_9E00) as usize;
    let base = RecGlobal80429e00::at(state).unk_38();
    let spread = RecGlobal80429e00::at(state).unk_40();
    for _ in 0..5 {
        let draw = call_f32_0(0x800B_2EF0);
        call_f32x2_u32x2(
            0x8007_8410,
            base + spread * draw,
            DBaseActor::at(this as usize).pos().y(),
            platform::read_u32(0x8042_9DD0),
            0x1C,
        );
    }

    DaObjWendy::at(this).set_unk_1a488(0xFFFF_FFFFu32 as i32);
    DaObjWendy::at(this).set_unk_1a59c(0);
}

/// Initialises the rail-height state of the Wendy-ride actor.
///
/// Sibling of the translated [`da_obj_wendy_execute_state_drop`]: it publishes the full rail
/// height `f32@0x8082FFE4 + f32@0x80809628 + 216.0` into `+0xB0`, copies the
/// rail limit word `0x8080964C` (`800`) into `+0x1AC98`, plays the positional
/// cue `0x554` through the shared world-map sound block, and clears the
/// arrived latch `+0x1A488` to `-1`.
///
/// # Original
/// - Ghidra: `FUN_8071e060` at `0x8071_E060` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071e060_FUN_8071e060.c`
///
/// # Arguments
/// * `this` - rail actor; height `+0xB0`, limit `+0x1AC98`, latch `+0x1A488`,
///   and the sound owner word at `+0x00`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB0`, `+0x1AC98` and `+0x1A488`; calls `0x800B30E0`/`0x800B30C0`
/// once each, normalises their pair with `0x8006A3F0` and raises cue `0x554`
/// through `0x80199390`.
///
/// # Safety
/// `this` must be a live object of the `0x1ACD0`-byte rail class and
/// `*(0x80429D60)` must be the audio manager.
///
/// # Confidence
/// high - all three summands and both stored words were read from the image
/// (`0x80809628` is `0.0`, `0x8080963C` is `216.0`, `0x8080964C` is `800`); the
/// sound block reproduces the [`play_worldmap_sound`] body argument for
/// argument (`0x80199390(sound, 0x554, this[0], dst, 0)`).
pub unsafe fn da_obj_wendy_initialize_state_drop(this: usize) {
    DBaseActor::at(this as usize).pos().set_y(platform::read_f32(crate::platform::rel(0x8082_FFE4))
            + platform::read_f32(crate::platform::rel(0x8080_9628))
            + platform::read_f32(crate::platform::rel(0x8080_963C)));
    DaObjWendy::at(this).set_unk_1ac98(platform::read_u32(crate::platform::rel(0x8080_964C)) as i32);
    play_worldmap_sound(this, 0x554);
    DaObjWendy::at(this).set_unk_1a488(-1);
}


/// Destroys a registered object and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_8071eaa0` at `0x8071_EAA0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071eaa0_FUN_8071eaa0.c`
///
/// # Arguments
/// * `object` - registered object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `object` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015_F800(object, 0)` and, when `free > 0`, `0x802B_9280(object)`.
///
/// # Safety
/// `object` must be null or a live object owned by the allocator.
///
/// # Confidence
/// high - the raw words at `0x8071EAA0` match the `0x80717960` template with
/// only the `bl` displacements relocated.
pub unsafe fn destroy_registered_object_8071eaa0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8071ebc0` at `0x8071EBC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ebc0_FUN_8071ebc0.c`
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
/// - Ghidra: `FUN_8071ebc0` at `0x8071EBC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ebc0_FUN_8071ebc0.c`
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
pub unsafe fn call_interface_slot_18_8071ebc0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8071ebf0` at `0x8071EBF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ebf0_FUN_8071ebf0.c`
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
/// - Ghidra: `FUN_8071ebf0` at `0x8071EBF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ebf0_FUN_8071ebf0.c`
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
pub unsafe fn call_interface_slot_24_8071ebf0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/obj_waterscreen.brres` and `g3d/waterPlate_W4boss.brres`.
///
/// # Original
/// `FUN_8071CC00`, `0x8071CC00`, 404 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071cc00_FUN_8071cc00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - water-screen object; accessor `+0x1A49C`, screen resource
///   `+0x1A4B8`, screen model `+0x1A4C0`, screen magic `+0x1A540`, plate
///   resource `+0x1A4BC`, plate model `+0x1A500`, `mt` byte `+0x1A599`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens both BRRES files, binds `obj_waterscreen` at priority `0x224`,
/// `waterPlate_W4boss` at `0x120`, attaches the screen magic pane and copies
/// the plate's `mt` byte.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both BRRES files and all four pane strings are explicit.
pub unsafe fn load_water_screen_models_8071cc00(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaObjWendy::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let screen_resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_9560u32),
        crate::platform::rel(0x8080_9544u32)
    );
    DaObjWendy::at(actor).set_res_file_1a4b8(screen_resource);

    let screen = abi_call2!(0x8023_9E30, actor + DaObjWendy::OFFSET_RES_FILE_1A4B8, crate::platform::rel(0x8080_9560u32));
    let mut screen_binding = crate::platform::GuestLocal::new( [screen]);
    abi_call6!(
        0x8016_9D90,
        actor + DaObjWendy::OFFSET_MODEL_1A4C0,
        screen_binding.as_mut_ptr() as u32,
        actor + DaObjWendy::OFFSET_ALLOCATOR,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaObjWendy::OFFSET_MODEL_1A4C0);

    let magic = abi_call2!(0x8023_A270, actor + DaObjWendy::OFFSET_RES_FILE_1A4B8, crate::platform::rel(0x8080_9560u32));
    let mut magic_screen = crate::platform::GuestLocal::new( [screen]);
    let mut magic_source = crate::platform::GuestLocal::new( [magic]);
    abi_call6!(
        0x8016_7420,
        actor + DaObjWendy::OFFSET_TEX_SRT_ANIM,
        magic_screen.as_mut_ptr() as u32,
        magic_source.as_mut_ptr() as u32,
        actor + DaObjWendy::OFFSET_ALLOCATOR,
        0,
        1
    );

    let plate_resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_958Cu32),
        crate::platform::rel(0x8080_9570u32)
    );
    DaObjWendy::at(actor).set_res_file_1a4bc(plate_resource);

    let plate = abi_call2!(0x8023_9E30, actor + DaObjWendy::OFFSET_RES_FILE_1A4BC, crate::platform::rel(0x8080_958Cu32));
    let mut plate_binding = crate::platform::GuestLocal::new( [plate]);
    abi_call6!(
        0x8016_9D90,
        actor + DaObjWendy::OFFSET_MODEL_1A500,
        plate_binding.as_mut_ptr() as u32,
        actor + DaObjWendy::OFFSET_ALLOCATOR,
        0x120,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaObjWendy::OFFSET_MODEL_1A500);

    let mut plate_slot = crate::platform::GuestLocal::new( [plate]);
    let entry = abi_call2!(0x8023_B760, plate_slot.as_mut_ptr() as u32, crate::platform::rel(0x8080_95A0u32));
    DaObjWendy::at(actor).set_unk_1a599(RecResultOf8023b760ObjWendy::at(entry as usize).unk_c() as u8);
    abi_call1!(0x8006_90E0, actor + DaObjWendy::OFFSET_ALLOCATOR);
}

/// Rebuilds the two part transforms of the `+0x1A4xx` effect block.
///
/// When `+0x1A59A` is set, the position triple `+0x1A48C..+0x1A494` is run
/// through `0x80064AF0`, turned into a translation matrix at `+0x7C`, copied to
/// the part adapter `+0x1A4C0` and scaled by `(1.0, 2.0, 1.0)`. When `+0x1A59B`
/// is set, `(0x800B30C0(), +0xB0, -7000.0)` is used instead for the adapter at
/// `+0x1A500`, scaled by `(1.0, 1.0, 1.0)`, packed by `0x8000D500` with the mode
/// byte `+0x1A599`, patched with the `0x80809692` colour byte and submitted
/// through `0x801685E0`.
///
/// # Original
/// - Ghidra: `FUN_8071d1a0` at `0x8071D1A0` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071d1a0_FUN_8071d1a0.c`
///
/// # Arguments
/// * `param_1` - effect owner; source vectors `+0x1A48C..+0x1A494`,
///   `+0x1A490`, track height `+0xB0`, part adapters `+0x1A4C0`/`+0x1A500`,
///   enable bytes `+0x1A59A`/`+0x1A59B`, mode byte `+0x1A599`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and the two part adapters, and issues the
/// `0x801685E0` submit.
///
/// # Safety
/// `param_1` must be live and both part adapters constructed.
///
/// # Confidence
/// high - the two guards, the three position sources, the `1.0`/`2.0`/`1.0`
/// and `-7000.0` (`0x807CD020`/`0x80809668`/`0x807CD030`) scale triples, the
/// `0x80809692` byte patch on the `0x8000D500` word and the `0x80803F04`
/// no-op are literal; the `GQR0` guards in the export are compiler noise.
pub unsafe fn rebuild_part_transforms_8071d1a0(param_1: usize) {
    if Rec8071d1a0Param1::at(param_1).unk_1a59a() != 0 {
        let mut position = crate::platform::GuestLocal::new( [
            Rec8071d1a0Param1::at(param_1).unk_1a48c(),
            Rec8071d1a0Param1::at(param_1).unk_1a490(),
            Rec8071d1a0Param1::at(param_1).unk_1a494(),
        ]);
        // the second argument (angle output) is a null pointer at this site.
        abi_call3!(
            0x8006_4AF0,
            position.as_mut_ptr() as u32,
            0,
            1
        );
        call_f32x3_u32(
            0x801C_0BD0,
            position[0],
            position[1],
            position[2],
            (param_1 + Rec8071d1a0Param1::OFFSET_UNK_7C) as u32,
        );
        abi_call2!(0x8016_A170, param_1 + Rec8071d1a0Param1::OFFSET_UNK_1A4C0, param_1 + Rec8071d1a0Param1::OFFSET_UNK_7C);
        call_f32x3_u32(0x8016_A130, 1.0f32, 2.0f32, 1.0f32, (param_1 + Rec8071d1a0Param1::OFFSET_UNK_1A4C0) as u32);
        abi_call2!(0x8016_A1A0, param_1 + Rec8071d1a0Param1::OFFSET_UNK_1A4C0, 0);
    }

    if Rec8071d1a0Param1::at(param_1).unk_1a59b() != 0 {
        let mode = Rec8071d1a0Param1::at(param_1).unk_1a599();
        let mut position = crate::platform::GuestLocal::new( [
            call0_f32(0x800B_30C0),
            Rec8071d1a0Param1::at(param_1).unk_b0(),
            -7000.0f32,
        ]);
        abi_call3!(
            0x8006_4AF0,
            position.as_mut_ptr() as u32,
            0,
            1
        );
        call_f32x3_u32(
            0x801C_0BD0,
            position[0],
            position[1],
            position[2],
            (param_1 + Rec8071d1a0Param1::OFFSET_UNK_7C) as u32,
        );
        abi_call2!(0x8016_A170, param_1 + Rec8071d1a0Param1::OFFSET_UNK_1A500, param_1 + Rec8071d1a0Param1::OFFSET_UNK_7C);
        call_f32x3_u32(0x8016_A130, 1.0f32, 1.0f32, 1.0f32, (param_1 + Rec8071d1a0Param1::OFFSET_UNK_1A500) as u32);
        abi_call2!(0x8016_A1A0, param_1 + Rec8071d1a0Param1::OFFSET_UNK_1A500, 0);

        let mut packed = crate::platform::GuestLocal::<u32>::new( 0u32);
        abi_call4!(
            0x8000_D500,
            (packed.as_mut_ptr() as *mut u32) as u32,
            param_1 + Rec8071d1a0Param1::OFFSET_UNK_1A500,
            mode as u32,
            1
        );
        // observed: the `stb` at `0x8071d308` replaces the low byte.
        let word = crate::platform::GuestLocal::new( (*packed & 0xFFFF_FF00u32) | platform::read_u8(crate::platform::rel(0x8080_9692)) as u32);
        abi_call5!(
            0x8016_85E0,
            param_1 + Rec8071d1a0Param1::OFFSET_UNK_1A500,
            mode as u32,
            1,
            (word.as_ptr() as *const u32) as u32,
            0
        );
    }
}

/// Linearly interpolates one byte between two samples with clamping.
///
/// With `t < 0.0` the `from` byte is returned; with `t > 1.0` the `to` byte is
/// returned; otherwise `from + trunc(t * (to - from))` is returned modulo 256.
///
/// # Original
/// - Ghidra: `FUN_8071d120` at `0x8071_D120` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071d120_FUN_8071d120.c`
///
/// # Arguments
/// * `t` - blend factor; compared against `0x807C_D014` (0.0) and `0x807C_D020`
///   (1.0).
/// * `from` - address of the low-end `u8` sample.
/// * `to` - address of the high-end `u8` sample.
///
/// # Returns
/// The blended byte in the low 8 bits of `u32`.
///
/// # Side effects
/// None; the function is a leaf and reads only the two sample bytes.
///
/// # Safety
/// `from` and `to` must each point at one readable byte.
///
/// # Confidence
/// high - the two `fcmpo`/`bc` guards, the `subf`+`xoris`+`lfd` int-to-float
/// sequence against `0x807C_D028` (`0x4330000080000000`), the `fmuls`, the
/// `fctiwz` truncation and the final `rlwinm 0,24,31` are all literal.
/// Ghidra types `t` as `double`; the shipped body uses `lfs` constants,
/// `fcmpo`, `fmuls` and `fctiwz`, so the source parameter is `f32` and the
/// `fsubs`/`fmuls` pair relies on the Broadway FPU performing single-precision
/// ops in the double datapath (an as-if-single implementation would round the
/// `2^52` magic operands to the same value and yield 0).
pub unsafe fn lerp_byte_clamped_8071d120(t: f32, from: usize, to: usize) -> u32 {
    let from_byte = platform::read_u8(from) as u32;
    let to_byte = platform::read_u8(to) as u32;
    if t < 0.0 {
        return from_byte;
    }
    if t > 1.0 {
        return to_byte;
    }
    let diff = to_byte as i32 - from_byte as i32;
    // observed: `fsubs`+`fctiwz` truncate toward zero, so this is an `as i32`
    // cast rather than a round-to-nearest.
    let scaled = (t * diff as f32) as i32;
    (from_byte.wrapping_add(scaled as u32)) & 0xFF
}

/// Runs the two part adapters at `+0x1A4C0`/`+0x1A500`, then resets the rail
/// and the colour block.
///
/// For each of the two `0x40`-stride part adapters, whose enable bytes live at
/// `+0x1A59A + index`, the adapter's virtual `+0x14` runs with the adapter as
/// `this`. The tail calls `0x800EDE10` on `+0x514` and `0x800EAB20` on `+0x3D0`
/// with the low byte of `0x80809620`.
///
/// # Original
/// - Ghidra: `FUN_8071d340` at `0x8071D340` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071d340_FUN_8071d340.c`
///
/// # Arguments
/// * `this` - effect owner with the part adapters, the rail at `+0x514` and
///   the colour block at `+0x3D0`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// Up to two virtual calls plus the two tail calls.
///
/// # Safety
/// `this` must be live and both adapters constructed; their `+0x14` slots must
/// accept the adapter as `this`.
///
/// # Confidence
/// high - the loop bound, `0x40` stride, flag offsets and both tail calls are
/// literal; `observed:` the `addis`/`addi` pair computes
/// `this + 0x20000 - 0x5A66 = this + 0x1A59A`, and the `& 0xFF` is the
/// `rlwinm 0,24,31` mask on the `0x80809620` word.
pub unsafe fn run_part_adapters_8071d340(this: usize) -> u32 {
    for index in 0..2usize {
        if platform::read_u8(this + DaObjWendy::OFFSET_UNK_1A59A + index) != 0 {
            vmethod0(this + DaObjWendy::OFFSET_MODEL_1A4C0 + index * 0x40, 0x14);
        }
    }

    abi_call1!(0x800E_DE10, this + DaObjWendy::OFFSET_UNK_514);
    abi_call2!(0x800E_AB20, this + DaObjWendy::OFFSET_UNK_3D0, platform::read_u32(crate::platform::rel(0x8080_9620)) & 0xFF);
    1
}
